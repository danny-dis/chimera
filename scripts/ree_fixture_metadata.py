"""Small independent PE/CLI reader for the authored qualification fixture only.

Reads ECMA-335 Module/TypeDef/MethodDef identity and actual method headers from
bytes. It does not load a CLR, decompile code, or claim arbitrary managed support.
Pointer-table metadata is deliberately rejected; the controlled C# compiler does
not emit it. This checker must not reuse REA's parser or its claimed offsets.
"""
import hashlib
import uuid


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def read_fixture_methods(data):
    require(len(data) <= 67108864, 'fixture exceeds byte budget')

    def span(start, size):
        require(type(start) is int and type(size) is int and 0 <= start <= len(data)
                and 0 <= size <= len(data) - start, 'fixture byte range outside file')
        return data[start:start + size]

    def number(start, width):
        require(width in (1, 2, 4, 8), 'unsupported integer width')
        return int.from_bytes(span(start, width), 'little')

    require(span(0, 2) == b'MZ', 'fixture lacks MZ header')
    pe = number(0x3c, 4)
    require(span(pe, 4) == b'PE\0\0', 'fixture lacks PE signature')
    section_count = number(pe + 6, 2)
    optional_bytes = number(pe + 20, 2)
    optional = pe + 24
    magic = number(optional, 2)
    require(magic in (0x10b, 0x20b), 'unsupported fixture PE optional header')
    directory = optional + (96 if magic == 0x10b else 112)
    require(directory + 15 * 8 <= optional + optional_bytes, 'missing CLI directory')
    section_start = optional + optional_bytes
    require(0 < section_count <= 96, 'fixture section count out of range')
    sections = []
    for index in range(section_count):
        s = section_start + index * 40
        span(s, 40)
        sections.append((number(s + 12, 4), number(s + 16, 4), number(s + 20, 4)))

    def file_offset(rva, size):
        matches = [(base, length, offset) for base, length, offset in sections
                   if base <= rva and rva - base <= length and size <= length - (rva - base)]
        require(len(matches) == 1, 'fixture RVA is absent or ambiguous')
        base, _, offset = matches[0]
        result = offset + rva - base
        span(result, size)
        return result

    cli = file_offset(number(directory + 14 * 8, 4), 72)
    meta = file_offset(number(cli + 8, 4), number(cli + 12, 4))
    metadata_size = number(cli + 12, 4)
    require(span(meta, 4) == b'BSJB', 'fixture lacks metadata signature')
    version_size = number(meta + 12, 4)
    require(version_size <= metadata_size - 16, 'invalid metadata version range')
    cursor = meta + ((16 + version_size + 3) & ~3)
    stream_count = number(cursor + 2, 2)
    require(stream_count <= 16, 'fixture stream budget exceeded')
    cursor += 4
    streams = {}
    for _ in range(stream_count):
        offset, length = number(cursor, 4), number(cursor + 4, 4)
        name_start = cursor + 8
        end = name_start
        while end < min(name_start + 32, meta + metadata_size) and number(end, 1) != 0:
            end += 1
        require(end < min(name_start + 32, meta + metadata_size), 'invalid metadata stream name')
        try:
            name = bytes(span(name_start, end - name_start)).decode('ascii')
        except UnicodeDecodeError as exc:
            raise RuntimeError('non-ASCII metadata stream name') from exc
        require(name not in streams and offset <= metadata_size and length <= metadata_size - offset,
                'duplicate/out-of-range metadata stream')
        streams[name] = (meta + offset, length)
        cursor = name_start + ((end - name_start + 1 + 3) & ~3)
    require('#~' in streams and '#Strings' in streams and '#GUID' in streams, 'fixture streams missing')
    table, table_size = streams['#~']
    require(table_size >= 24, 'truncated metadata table header')
    heap_flags = number(table + 6, 1)
    valid = number(table + 8, 8)
    rows = {}
    cursor = table + 24
    for index in range(64):
        if valid & (1 << index):
            rows[index] = number(cursor, 4)
            require(rows[index] <= 65535, 'qualification fixture row budget exceeded')
            cursor += 4
    require(rows.get(0) == 1 and rows.get(2, 0) > 0 and rows.get(6, 0) > 0,
            'fixture lacks module/type/method definitions')
    require(rows.get(3, 0) == 0 and rows.get(5, 0) == 0, 'pointer tables outside fixture profile')
    strings_width, guid_width, blob_width = [4 if heap_flags & mask else 2 for mask in (1, 2, 4)]

    def index_width(table_index):
        return 4 if rows.get(table_index, 0) >= 65536 else 2

    def coded_width(indices, bits):
        return 4 if max(rows.get(i, 0) for i in indices) >= (1 << (16 - bits)) else 2

    sizes = {0: 2 + strings_width + 3 * guid_width,
             1: coded_width([0, 26, 35, 1], 2) + 2 * strings_width,
             2: 4 + 2 * strings_width + coded_width([2, 1, 27], 2) + index_width(4) + index_width(6),
             3: index_width(4), 4: 2 + strings_width + blob_width, 5: index_width(6),
             6: 8 + strings_width + blob_width + index_width(8)}
    starts = {}
    for index in range(7):
        starts[index] = cursor
        cursor += rows.get(index, 0) * sizes[index]
    require(cursor <= table + table_size, 'metadata rows exceed table stream')
    strings_start, strings_size = streams['#Strings']

    def string(index):
        require(index < strings_size, 'string heap index outside fixture')
        start = strings_start + index
        end = start
        while end < strings_start + strings_size and number(end, 1):
            end += 1
        require(end < strings_start + strings_size, 'unterminated metadata string')
        try:
            return bytes(span(start, end - start)).decode('utf-8')
        except UnicodeDecodeError as exc:
            raise RuntimeError('invalid metadata string') from exc

    mvid_index = number(starts[0] + 2 + strings_width, guid_width)
    guid_start, guid_size = streams['#GUID']
    require(mvid_index > 0 and mvid_index * 16 <= guid_size, 'fixture has no admitted module MVID')
    mvid = str(uuid.UUID(bytes_le=bytes(span(guid_start + (mvid_index - 1) * 16, 16))))
    types = []
    for index in range(rows[2]):
        start = starts[2] + index * sizes[2]
        name = string(number(start + 4, strings_width))
        namespace = string(number(start + 4 + strings_width, strings_width))
        first = number(start + sizes[2] - index_width(6), index_width(6))
        require(1 <= first <= rows[6] + 1 and (not types or types[-1][1] <= first), 'invalid TypeDef method ownership')
        types.append(((namespace + '.' if namespace else '') + name, first))
    result = {}
    for index in range(rows[6]):
        row = index + 1
        owners = [name for i, (name, first) in enumerate(types)
                  if first <= row < (types[i + 1][1] if i + 1 < len(types) else rows[6] + 1)]
        require(len(owners) == 1, 'method has no unique declaring type')
        start = starts[6] + index * sizes[6]
        rva = number(start, 4)
        method = {'token': f'0x{0x06000000 + row:08x}', 'declaring_type': owners[0],
                  'name': string(number(start + 8, strings_width)), 'rva': rva, 'mvid': mvid}
        if rva:
            offset = file_offset(rva, 1)
            flags = number(offset, 1)
            if flags & 3 == 2:
                header, length, kind = 1, flags >> 2, 'tiny'
            else:
                require(flags & 3 == 3, 'invalid method body header kind')
                header = (number(offset, 2) >> 12) * 4
                require(header >= 12, 'invalid fat method body header size')
                file_offset(rva, header)
                length, kind = number(offset + 4, 4), 'fat'
            file_offset(rva, header + length)
            method.update(file_offset=offset, header_format=kind, il_size=length,
                          il_sha256=hashlib.sha256(span(offset + header, length)).hexdigest())
        result[method['token']] = method
    return result

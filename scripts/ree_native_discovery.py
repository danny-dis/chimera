"""Independent facts for the authored native discovery fixture, not general parity."""
import struct


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def pe_sections(data):
    """Read PE64 section virtual extents, independently of REA/Ghidra."""
    require(len(data) >= 64 and data[:2] == b'MZ', 'missing fixture DOS header')
    pe = struct.unpack_from('<I', data, 60)[0]
    require(pe + 24 <= len(data) and data[pe:pe+4] == b'PE\0\0', 'missing fixture PE header')
    machine, count = struct.unpack_from('<HH', data, pe + 4)
    optional_size = struct.unpack_from('<H', data, pe + 20)[0]
    optional = pe + 24
    require(machine == 0x8664 and optional_size >= 32 and optional + optional_size <= len(data),
            'authored oracle requires PE64')
    require(struct.unpack_from('<H', data, optional)[0] == 0x20b, 'wrong fixture PE64 magic')
    base = struct.unpack_from('<Q', data, optional + 24)[0]
    table = optional + optional_size
    require(1 <= count <= 96 and table + count * 40 <= len(data), 'short fixture section table')
    sections = {}
    for index in range(count):
        at = table + index * 40
        name = data[at:at+8].rstrip(b'\0').decode('ascii', errors='strict')
        length, rva = struct.unpack_from('<II', data, at + 8)
        require(name not in sections, 'duplicate fixture section name')
        sections[name] = {'start': base+rva, 'end': base+rva+length, 'length': length}
    return sections


def pe_ghidra_sections(data):
    """Predict pinned Ghidra 12.1.4 loaded extents for the authored PE64 fixture.

    Keep header VirtualSize observations separate. FileHeader.processSections
    expands aligned sections to include raw padding, bounded by SectionAlignment;
    PeLoader then maps that adjusted virtual size. This is not a general PE loader.
    """
    sections = pe_sections(data)
    pe = struct.unpack_from('<I', data, 60)[0]
    optional = pe + 24
    optional_size = struct.unpack_from('<H', data, pe + 20)[0]
    require(optional_size >= 40, 'fixture optional header lacks alignment fields')
    alignment, file_alignment = struct.unpack_from('<II', data, optional + 32)
    require(0 < alignment < 2**31 and 0 < file_alignment < 2**31,
            'fixture loader mapping requires positive supported alignments')
    table = optional + optional_size
    mapped = {}
    for index, (name, section) in enumerate(sections.items()):
        virtual, rva, raw, pointer = struct.unpack_from('<IIII', data, table + index * 40 + 8)
        require(all(value < 2**31 for value in (virtual, rva, raw, pointer)),
                'fixture section exceeds supported signed loader coordinates')
        require(raw == 0 or (pointer > 0 and pointer + raw <= len(data)),
                'fixture raw section must be fully backed by file bytes')
        require(rva % alignment == 0, 'fixture loader oracle requires aligned section RVAs')
        length = virtual or raw  # SectionHeader.getVirtualSize fallback.
        if raw > length:
            boundary = ((length + alignment - 1) // alignment) * alignment
            length = min(raw, boundary)
        require(length > 0 and section['start'] + length <= 2**64,
                'fixture loaded section must have a bounded positive extent')
        mapped[name] = {'start': section['start'], 'end': section['start'] + length, 'length': length}
    return mapped


def validate_search(result, facts):
    require(isinstance(result, list), 'search is not an inventory')
    actual = []
    for item in result:
        require(isinstance(item, dict) and isinstance(item.get('value'), str)
                and isinstance(item.get('address'), str), 'missing discovery identity')
        try:
            address = int(item['address'], 16)
        except ValueError as exc:
            raise RuntimeError('invalid discovered address') from exc
        actual.append((item['value'], address))
    expected = [(name, fact['address']) for name, fact in facts.items()]
    require(sorted(actual) == sorted(expected), 'discovered symbols differ from authored GNU facts')
    return {'symbols': len(expected), 'oracle': 'authored GNU objdump symbol identities'}


def validate_overview(result, sections, procedure_count):
    require(isinstance(result, dict) and result.get('procedure_count') == procedure_count,
            'overview procedure count differs from authored functions')
    segments = result.get('segments')
    require(isinstance(segments, list) and result.get('segment_count') == len(segments),
            'overview segment count differs')
    matches = [item for item in segments if item.get('name') == '.text']
    require(len(matches) == 1 and '.text' in sections, 'authored text segment missing/ambiguous')
    actual = matches[0]
    expected = sections['.text']
    for key in ('start', 'end'):
        require(isinstance(actual.get(key), str) and int(actual[key], 16) == expected[key],
                'overview text mapping differs from independent PE section')
    require(actual.get('length') == expected['length'], 'overview text length differs')
    return {'procedure_count': procedure_count, 'text_section': expected,
            'other_segments_and_strings': 'not independently compared', 'target_execution': False}

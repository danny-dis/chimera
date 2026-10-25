"""Two bounded filesystem tools for an isolated Factory coding process."""
from pathlib import Path
import hashlib
import json
import os
import stat
import threading


class FileScope:
    def __init__(self, workspace, owned, extra_reads=()):
        self.root = Path(workspace).resolve()
        self.owned = owned
        self.extra_reads = set(extra_reads)
        self.records = []
        self.lock = threading.Lock()

    def target(self, value, writing=False):
        if not isinstance(value, str) or not value or '\x00' in value:
            raise ValueError('Invalid path')
        if value.startswith(('\\\\', '//')) or ':' in value:
            raise ValueError('Only relative workspace paths permitted')
        relative = Path(value)
        if relative.anchor or any(p == '..' or p.rstrip(' .').casefold() == '.git' for p in relative.parts):
            raise ValueError('Outside file scope')
        name = relative.as_posix()
        if writing and name != self.owned:
            raise ValueError('Outside write assignment')
        if not writing and name not in self.extra_reads and name not in ('go.mod', 'go.sum') and not name.endswith('.go'):
            raise ValueError('Outside read assignment')
        target = self.root / relative
        cursor = self.root
        for part in relative.parts:
            cursor = cursor / part
            try:
                info = cursor.lstat()
            except FileNotFoundError:
                continue
            if stat.S_ISLNK(info.st_mode) or getattr(info, 'st_file_attributes', 0) & 0x400:
                raise ValueError('Linked paths prohibited')
            if stat.S_ISREG(info.st_mode) and info.st_nlink > 1:
                raise ValueError('Hardlinks prohibited')
            if not (stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode)):
                raise ValueError('Special files prohibited')
        if not target.is_relative_to(self.root):
            raise ValueError('Outside workspace')
        return target, name

    def execute(self, function_name, function_args, *args, **kwargs):
        with self.lock:
            item = {'tool': function_name, 'outcome': 'rejected'}
            try:
                fields = {'read_file': {'path'}, 'write_file': {'path', 'content'}}
                if function_name not in fields or not isinstance(function_args, dict) or set(function_args) != fields[function_name]:
                    raise ValueError('Unexpected tool fields')
                writing = function_name == 'write_file'
                target, name = self.target(function_args['path'], writing)
                item['path'] = name
                if writing:
                    text = function_args['content']
                    if not isinstance(text, str):
                        raise ValueError('String source required')
                    raw = text.encode('utf-8')
                    if len(raw) > 1048576:
                        raise ValueError('Source quota exceeded')
                    target.parent.mkdir(parents=True, exist_ok=True)
                    target.write_bytes(raw)
                    item.update(outcome='written', sha256=hashlib.sha256(raw).hexdigest(), bytes=len(raw))
                    result = {'success': True, **item}
                else:
                    with target.open('rb') as stream:
                        raw = stream.read(1048577)
                    if len(raw) > 1048576:
                        raise ValueError('Read quota exceeded')
                    item.update(outcome='read', sha256=hashlib.sha256(raw).hexdigest())
                    result = {'success': True, 'content': raw.decode('utf-8')}
            except Exception:
                result = {'success': False, 'error': 'Bounded file request rejected'}
            self.records.append(item)
            return json.dumps(result)

    def schemas(self):
        return [{'type': 'function', 'function': {'name': name,
            'description': description, 'parameters': {'type': 'object', 'properties': properties,
                'required': list(properties), 'additionalProperties': False}}}
            for name, description, properties in [
                ('read_file', 'Read a relative Go source file inside this task workspace only.',
                 {'path': {'type': 'string'}}),
                ('write_file', 'Write the complete source of the sole assigned relative file.',
                 {'path': {'type': 'string', 'enum': [self.owned]}, 'content': {'type': 'string'}})]]

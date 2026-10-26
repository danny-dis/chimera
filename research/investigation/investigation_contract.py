"""Exact request contract and native argv; no generic command passthrough.

Sample request creation (all paths must be ordinary absolute local paths):
    request = {
        'schema_version': 1,
        'binary': file_pin('C:/tools/ghost-ree-native.exe'),
        'node': file_pin('C:/tools/node.exe'),
        'rea': file_pin('C:/tools/rea/dist/cli/index.js'),
        'ghidra': 'C:/tools/ghidra_12.1.4',
        'java_home': 'C:/tools/jdk',
        'allowed_root': 'C:/targets',
        'target': file_pin('C:/targets/example.exe'),
        'queries': [{'operation': 'overview', 'selector': ''},
                    {'operation': 'function', 'selector': 'main'},
                    {'operation': 'read-bytes', 'selector': '0x140001000', 'length': 16}],
        'limits': {'max_steps': 3, 'total_timeout_secs': 300,
                   'stdout_bytes': 8388608, 'stderr_bytes': 1048576},
        'output': 'C:/evidence/new-investigation'
    }
    new_json('C:/evidence/request.json', request)

Pins have exactly path, sha256 ('sha256:' plus 64 lowercase hex digits), byte_len.
The binary pin is executable identity, NOT a Cargo/source-build proof. Source
binding is parent-supplied and independently verified outside this helper; it
establishes no engine/model qualification here. Node and
REA plus the native adapter's selected Ghidra/Java files are pinned; neither
installation nor REA dependency tree is fully attested. Trusted cooperative host
only: no egress containment, hostile-process isolation, or descendant-stop proof.
Output must be outside allowed_root and tool directories. Queries are serial,
predetermined, max eight; no inference/model calls or target execution.
"""
from pathlib import Path
import re
import sys
import unicodedata

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'research/factory-bridge'))
from bridge_common import check_pin, file_pin, require, safe_path

OPERATIONS = {'overview': 'binary_overview', 'search-procedures': 'search_procedures',
              'function': 'analyze_function', 'instructions': 'read_function_instructions',
              'xrefs': 'xrefs', 'read-bytes': 'read_bytes'}
PIN_KEYS = ('binary', 'node', 'rea', 'target')
TOOL_SCOPE = 'selected-files-only-not-full-tool-tree-attestation'


def fields(value, expected, label):
    require(type(value) is dict and set(value) == set(expected), label + ': invalid fields')


def integer(value, low, high, label):
    require(type(value) is int and low <= value <= high, label + ': invalid integer')


def query(value):
    require(type(value) is dict and type(value.get('operation')) is str
            and value['operation'] in OPERATIONS, 'unsupported typed operation')
    op = value['operation']
    fields(value, {'operation', 'selector', 'length'} if op == 'read-bytes'
           else {'operation', 'selector'}, 'query')
    text = value['selector']
    require(type(text) is str and len(text) <= 256 and
            not any(unicodedata.category(c) == 'Cc' for c in text), 'invalid selector')
    require(text == '' if op == 'overview' else bool(text.strip()), 'selector required/forbidden')
    if op == 'read-bytes':
        integer(value['length'], 1, 65536, 'length')
        require(re.fullmatch(r'(?:[A-Za-z0-9._~%\-]+:)?0x[0-9a-fA-F]+', text),
                'read-bytes requires explicit hexadecimal coordinate')
    return value


def parameters(value):
    op, text = value['operation'], value['selector']
    if op == 'overview':
        return {}
    if op == 'search-procedures':
        return {'pattern': text, 'mode': 'literal', 'case_sensitive': False}
    if op == 'read-bytes':
        return {'address': text, 'length': value['length']}
    return {'address' if op == 'xrefs' else 'procedure': text}


def request(value):
    fields(value, {'schema_version', *PIN_KEYS, 'ghidra', 'java_home', 'allowed_root',
                   'queries', 'limits', 'output'}, 'request')
    integer(value['schema_version'], 1, 1, 'schema_version')
    paths = {name: check_pin(value[name]) for name in PIN_KEYS}
    for name in ('binary', 'node'):
        require(paths[name].suffix.lower() not in ('.bat', '.cmd', '.ps1', '.py', '.js'),
                'absolute native executable required')
    require(paths['rea'].suffix.lower() in ('.js', '.mjs', '.cjs'), 'REA dispatcher script required')
    require(len({(p.stat().st_dev, p.stat().st_ino) for p in paths.values()}) == len(paths),
            'target/tools must be separate file identities')
    roots = {name: safe_path(value[name], must_exist=True)
             for name in ('allowed_root', 'ghidra', 'java_home')}
    require(all(p.is_dir() for p in roots.values()), 'ordinary directories required')
    require(paths['target'].is_relative_to(roots['allowed_root']), 'target outside allowed_root')
    output = safe_path(value['output'])
    require(output.parent.is_dir(), 'existing output parent required')
    for protected in (*roots.values(), *(p.parent for p in paths.values())):
        require(not output.is_relative_to(protected) and not protected.is_relative_to(output),
                'output overlaps protected input/tool directory')
    for name in ('ghidra', 'java_home'):
        require(not paths['target'].is_relative_to(roots[name]), 'target overlaps engine')
    limits = value['limits']
    fields(limits, {'max_steps', 'total_timeout_secs', 'stdout_bytes', 'stderr_bytes'}, 'limits')
    integer(limits['max_steps'], 1, 8, 'max_steps')
    integer(limits['total_timeout_secs'], 1, 300, 'total_timeout_secs')
    for name in ('stdout_bytes', 'stderr_bytes'):
        integer(limits[name], 4, 24 * 1024 * 1024, name)
    require(type(value['queries']) is list and 1 <= len(value['queries']) <= limits['max_steps'],
            'query count exceeds step budget')
    for item in value['queries']:
        query(item)
    return value


def selected_tools(value):
    """Deliberately selected files, not complete installation inventories."""
    g, j = Path(value['ghidra']), Path(value['java_home'])
    paths = [g / 'Ghidra/application.properties', g / 'support/LaunchSupport.jar',
             g / 'Ghidra/Framework/Utility/lib/Utility.jar', j / 'bin/java.exe',
             j / 'bin/javac.exe', j / 'release']
    pins = [value[key] for key in PIN_KEYS] + [file_pin(p) for p in paths]
    identities = []
    for pin in pins:
        info = safe_path(pin['path'], must_exist=True).stat()
        identities.append((info.st_dev, info.st_ino))
    require(len(set(identities)) == len(identities), 'rebound selected tool/target identity')
    return pins


def check_inputs(value, pins):
    request(value)  # Rehashes every explicit request pin.
    require(selected_tools(value) == pins, 'selected tool set/bytes changed')


def command(value, item, native_output, deadline_ms, stdout_cap, stderr_cap):
    args = [value['binary']['path'], '--operation=' + item['operation'],
            '--selector=' + item['selector']]
    for key in ('node', 'rea', 'target'):
        args += ['--' + key.replace('_', '-') + '=' + value[key]['path']]
    for key in ('ghidra', 'java_home', 'allowed_root'):
        args += ['--' + key.replace('_', '-') + '=' + value[key]]
    args += ['--output=' + str(native_output), '--deadline-ms=' + str(deadline_ms),
             '--stdout-bytes=' + str(stdout_cap), '--stderr-bytes=' + str(stderr_cap),
             '--jvm-heap-mb=512', '--trusted-local', '--allow-engine-execution',
             '--allow-loopback-ipc']
    if item['operation'] == 'read-bytes':
        args += ['--length=' + str(item['length'])]
    return args

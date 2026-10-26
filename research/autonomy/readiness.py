"""Read-only prerequisite checks, never model or native runtime qualification.

Thresholds are frozen by the caller, not guessed from model size. Injected
observations replace resource counters only; file facts are always read locally.
No directory traversal, process discovery, network, installs or inference occurs.
"""
import ctypes
from datetime import datetime, timezone
import os
from pathlib import Path
import re
import shutil
import stat
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'factory-bridge'))
from bridge_common import (BridgeError, MAX_PIN_BYTES, canonical, check_pin,
                           require, safe_path)

REQUEST_FIELDS = {'schema_version', 'purpose', 'required_available_memory_bytes',
                  'required_free_disk_bytes', 'workspace', 'assets', 'qualification'}
PURPOSES = {'factory', 'research-model', 'ree-native'}
ROLES = {'worker', 'model', 'runtime', 'engine'}


def _counter(value):
    return value if type(value) is int and value >= 0 else None


def _psutil_memory():
    try:
        import psutil
        memory = psutil.virtual_memory()
        return int(memory.available), int(memory.total), 'psutil.virtual_memory'
    except (ImportError, OSError, AttributeError, RuntimeError, ValueError):
        return None


def _native_memory():
    try:
        if os.name == 'nt':
            class MemoryStatus(ctypes.Structure):
                _fields_ = [('length', ctypes.c_uint32), ('load', ctypes.c_uint32)] + [
                    (name, ctypes.c_uint64) for name in
                    ('total', 'available', 'page_total', 'page_available',
                     'virtual_total', 'virtual_available', 'extended_available')]
            value = MemoryStatus()
            value.length = ctypes.sizeof(value)
            call = ctypes.WinDLL('kernel32', use_last_error=True).GlobalMemoryStatusEx
            call.argtypes = [ctypes.POINTER(MemoryStatus)]
            call.restype = ctypes.c_int
            if call(ctypes.byref(value)):
                return int(value.available), int(value.total), 'GlobalMemoryStatusEx'
        else:
            page = os.sysconf('SC_PAGE_SIZE')
            available = os.sysconf('SC_AVPHYS_PAGES')
            total = os.sysconf('SC_PHYS_PAGES')
            if page > 0 and available >= 0 and total > 0:
                return page * available, page * total, 'sysconf-available-pages'
    except (OSError, AttributeError, ValueError, TypeError):
        pass
    return None


def _disk(path):
    try:
        usage = shutil.disk_usage(path)
        return {'free_disk_bytes': usage.free, 'total_disk_bytes': usage.total,
                'disk_path': str(path)}
    except OSError:
        return {'free_disk_bytes': None, 'total_disk_bytes': None, 'disk_path': str(path)}


def observe() -> dict:
    """Observe host memory and current-directory volume; assess rechecks workspace disk."""
    memory = _psutil_memory() or _native_memory()
    available, total, source = memory or (None, None, 'unavailable')
    result = {'available_memory_bytes': _counter(available),
              'total_memory_bytes': _counter(total), 'memory_source': source,
              'observed_at': datetime.now(timezone.utc).isoformat(),
              'cpu_capability': None, 'gpu_capability': None}
    try:
        result.update(_disk(Path.cwd()))
    except OSError:
        result.update({'free_disk_bytes': None, 'total_disk_bytes': None, 'disk_path': None})
    return result


def _path(value):
    require(type(value) is str, 'literal absolute path required')
    return safe_path(value)


def _validate(request):
    require(type(request) is dict and set(request) == REQUEST_FIELDS, 'invalid request fields')
    canonical(request)
    require(type(request['schema_version']) is int and request['schema_version'] == 1,
            'unsupported readiness schema')
    require(type(request['purpose']) is str and request['purpose'] in PURPOSES, 'invalid purpose')
    for key in ('required_available_memory_bytes', 'required_free_disk_bytes'):
        require(type(request[key]) is int and request[key] > 0, key + ' must be a positive integer')
    workspace = _path(request['workspace'])
    assets = request['assets']
    require(type(assets) is list and 1 <= len(assets) <= 128, 'assets must contain 1..128 entries')
    seen, paths = set(), []
    for asset in assets:
        require(type(asset) is dict and set(asset) == {'role', 'path'}, 'invalid asset fields')
        require(type(asset['role']) is str and asset['role'] in ROLES, 'invalid asset role')
        path = _path(asset['path'])
        identity = os.path.normcase(str(path))
        require(identity not in seen, 'duplicate asset path')
        seen.add(identity)
        paths.append(path)
    pin = request['qualification']
    if pin is not None:
        require(type(pin) is dict and set(pin) == {'path', 'sha256', 'byte_len'}, 'invalid qualification pin fields')
        _path(pin['path'])
        require(type(pin['sha256']) is str and re.fullmatch(r'sha256:[0-9a-f]{64}', pin['sha256']),
                'invalid qualification digest')
        require(type(pin['byte_len']) is int and 0 <= pin['byte_len'] <= MAX_PIN_BYTES,
                'invalid qualification byte length')
    return workspace, paths


def _asset(asset, path):
    result = dict(asset, exists=False, kind=None, byte_len=None)
    try:
        info = path.stat()
        if stat.S_ISREG(info.st_mode):
            result.update(exists=True, kind='file', byte_len=info.st_size)
        elif stat.S_ISDIR(info.st_mode):
            result.update(exists=True, kind='directory')
    except OSError:
        pass
    return result


def assess(request: dict, observed: dict | None = None) -> dict:
    """Pass means only resource/file prerequisites, never operational conformance.

    Supplied qualification files are identity-checked using bridge_common. Their
    content is not interpreted as authority, regardless of any claimed pass flag.
    """
    workspace, paths = _validate(request)
    injected = observed is not None
    require(not injected or type(observed) is dict, 'observed must be a dictionary')
    snapshot = dict(observed) if injected else observe()
    blockers = []
    if not workspace.is_dir():
        blockers.append('workspace-not-directory')
    if not injected:
        snapshot.update(_disk(workspace) if workspace.is_dir() else
                        {'free_disk_bytes': None, 'total_disk_bytes': None, 'disk_path': str(workspace)})
    available = _counter(snapshot.get('available_memory_bytes'))
    free = _counter(snapshot.get('free_disk_bytes'))
    resource_blockers = []
    for actual, required, unknown, insufficient in (
            (available, request['required_available_memory_bytes'],
             'available-memory-unknown', 'insufficient-available-memory'),
            (free, request['required_free_disk_bytes'],
             'free-disk-unknown', 'insufficient-free-disk')):
        if actual is None:
            resource_blockers.append(unknown)
        elif actual < required:
            resource_blockers.append(insufficient)
    blockers.extend(resource_blockers)
    assets = [_asset(asset, path) for asset, path in zip(request['assets'], paths)]
    for index, asset in enumerate(assets):
        if not asset['exists']:
            blockers.append('asset-unavailable:' + str(index))
    pin = request['qualification']
    qualification = {'pin': dict(pin) if pin is not None else None,
                     'identity_verified': False, 'scope': 'caller-report-identity-only'}
    if pin is not None:
        try:
            check_pin(pin)
            qualification['identity_verified'] = True
        except BridgeError:
            blockers.append('qualification-pin-unverified')
    return {
        'schema_version': 1, 'purpose': request['purpose'], 'workspace': request['workspace'],
        'passed': not blockers, 'readiness': 'prerequisites-only',
        'qualified': False, 'recommended': False, 'model_call_performed': False,
        'observation_source': 'injected' if injected else 'host',
        'observed_at': snapshot.get('observed_at'),
        'resources': {
            'available_memory_bytes': available,
            'total_memory_bytes': _counter(snapshot.get('total_memory_bytes')),
            'memory_source': snapshot.get('memory_source', 'injected' if injected else 'unavailable'),
            'free_disk_bytes': free, 'total_disk_bytes': _counter(snapshot.get('total_disk_bytes')),
            'disk_path': snapshot.get('disk_path', str(workspace)),
            'required_available_memory_bytes': request['required_available_memory_bytes'],
            'required_free_disk_bytes': request['required_free_disk_bytes'],
        },
        'assets': assets, 'qualification_report': qualification, 'blockers': blockers,
        'capabilities': {'resource_prerequisites': not resource_blockers,
                         'file_prerequisites': workspace.is_dir() and all(a['exists'] for a in assets),
                         'model_conformance': False, 'native_binding': False,
                         'cpu_capability': None, 'gpu_capability': None},
        'operational_blockers': ['operational-conformance-not-assessed',
                                 'no-active-endpoint-qualification'],
    }

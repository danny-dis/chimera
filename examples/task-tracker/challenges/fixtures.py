"""Authored grader challenges, never labelled Factory/model generation."""
from pathlib import Path
import shutil

REFERENCE_MAP = {'table': 'tasks', 'id': 'id', 'title': 'title', 'done': 'done'}
ALTERNATE_MAP = {'table': 'entries', 'id': 'entry_id', 'title': 'caption', 'done': 'completed'}
CASES = {
    'reference': None,
    'alternate': None,
    'inert-ui': 'ui-create',
    'client-only-ui': 'ui-api-consistency',
    'restart-loss': 'restart-persistence',
    'wrong-create-status': 'api-create-status',
    'coerced-done': 'api-done-validation',
    'duplicate-id': 'api-record-isolation',
    'phantom-patch': 'api-record-isolation',
    'unsafe-title-html': 'ui-safe-title',
}


def replace(path, old, new):
    text = path.read_text(encoding='utf-8')
    if text.count(old) != 1:
        raise ValueError('fixture source drift: ' + path.name)
    path.write_bytes(text.replace(old, new).encode('utf-8'))


def materialize(name, destination):
    if name not in CASES:
        raise ValueError('unknown authored challenge')
    base = Path(__file__).resolve().parents[1]
    source = Path(__file__).parent / 'alternate' if name == 'alternate' else base / 'templates'
    shutil.copytree(source, destination)
    if name == 'inert-ui':
        path = destination / 'index.html'
        text = path.read_text(encoding='utf-8')
        start = text.index('form.onsubmit=async event =>')
        end = text.index('\n', start)
        path.write_bytes((text[:start] + 'form.onsubmit=event => event.preventDefault();' + text[end:]).encode('utf-8'))
    elif name == 'client-only-ui':
        path = destination / 'index.html'
        text = path.read_text(encoding='utf-8')
        start, end = text.index('async function api('), text.index('\nasync function refresh(')
        fake = """async function api(path, method='GET', data) {
  let items=JSON.parse(localStorage.getItem('fake-tasks') || '[]'), result=items;
  if (method==='POST') { result={id:Date.now(),title:data.title,done:false};items.push(result); }
  if (method==='PATCH') { result=items.find(x=>x.id===Number(path.split('/').pop()));result.done=data.done; }
  localStorage.setItem('fake-tasks',JSON.stringify(items));return result;
}"""
        path.write_bytes((text[:start] + fake + text[end:]).encode('utf-8'))
    elif name == 'restart-loss':
        replace(destination / 'server.py', '    args = parser.parse_args()',
                '    args = parser.parse_args()\n    args.db.unlink(missing_ok=True)')
    elif name == 'wrong-create-status':
        replace(destination / 'server.py', "self.reply(201, store.create(body['title']))", "self.reply(200, store.create(body['title']))")
    elif name == 'coerced-done':
        replace(destination / 'server.py', 'from storage import Store',
                'from storage import Store\n_update = Store.update\nStore.update = lambda self, identity, done: _update(self, identity, bool(done))')
    elif name == 'duplicate-id':
        replace(destination / 'server.py', 'from storage import Store',
                "from storage import Store\n_create = Store.create\ndef duplicate(self, title):\n    value = _create(self, title)\n    value['id'] = 1\n    return value\nStore.create = duplicate")
    elif name == 'phantom-patch':
        replace(destination / 'server.py', 'from storage import Store',
                "from storage import Store\ndef phantom(self, identity, done):\n    if type(done) is not bool: raise ValueError('boolean required')\n    for row in self.list():\n        if row['id'] == identity: return dict(row, done=done)\n    raise KeyError(identity)\nStore.update = phantom")
    elif name == 'unsafe-title-html':
        replace(destination / 'index.html', 'text.textContent=task.title;', 'text.innerHTML=task.title;')
    return dict(ALTERNATE_MAP if name == 'alternate' else REFERENCE_MAP)

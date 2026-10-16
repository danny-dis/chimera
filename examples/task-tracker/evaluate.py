"""Independent trusted-local task-tracker evaluator, not a worker success claim."""
import argparse
import contextlib
import importlib.util
import json
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading
import urllib.error
import urllib.request


def request(url, method='GET', body=None, expected=200):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(url, data=data, method=method,
                                 headers={'Content-Type': 'application/json'})
    try:
        response = urllib.request.urlopen(req, timeout=8)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        assert response.status == expected, (method, url, response.status, expected)
        payload = response.read()
        return json.loads(payload) if payload else None


@contextlib.contextmanager
def server(repo, db):
    with tempfile.TemporaryFile(mode='w+t', encoding='utf-8') as errors:
        child = subprocess.Popen([sys.executable, '-B', str(repo / 'server.py'), '--port', '0', '--db', str(db)],
                                 cwd=repo, stdout=subprocess.PIPE, stderr=errors,
                                 text=True, encoding='utf-8')
        lines = queue.Queue()
        threading.Thread(target=lambda: lines.put(child.stdout.readline()), daemon=True).start()
        try:
            line = lines.get(timeout=12)
            assert line, 'application exited before publishing its bound port'
            address = json.loads(line)
            assert address['host'] == '127.0.0.1'
            yield f"http://127.0.0.1:{address['port']}"
        finally:
            child.terminate()
            try:
                child.wait(timeout=8)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=8)
            child.stdout.close()
            errors.seek(0)
            text = errors.read()
            assert 'Traceback' not in text, text


def evaluate(repo, mode):
    if mode == 'storage':
        spec = importlib.util.spec_from_file_location('candidate_storage', repo / 'storage.py')
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        with tempfile.TemporaryDirectory() as temp:
            store = module.Store(Path(temp) / 'tasks.db')
            task = store.create('first task')
            assert task['title'] == 'first task' and task['done'] is False
            assert store.update(task['id'], True)['done'] is True
            assert module.Store(Path(temp) / 'tasks.db').list()[0]['done'] is True
            try:
                store.create('  ')
                raise AssertionError('blank title accepted')
            except ValueError:
                pass
        return ['storage-create-update-reopen', 'storage-invalid-title']
    checks = []
    with tempfile.TemporaryDirectory() as temp:
        db = Path(temp) / 'tasks.db'
        with server(repo, db) as url:
            assert request(url + '/api/tasks') == []
            task = request(url + '/api/tasks', 'POST', {'title': 'prove persistence'}, 201)
            assert task['title'] == 'prove persistence' and task['done'] is False
            task = request(url + '/api/tasks/' + str(task['id']), 'PATCH', {'done': True})
            assert task['done'] is True
            request(url + '/api/tasks', 'POST', {'title': '  '}, 422)
            request(url + '/api/tasks/999999', 'PATCH', {'done': True}, 404)
            request(url + '/api/tasks/' + str(task['id']), 'PATCH', {'done': 'yes'}, 422)
            checks += ['api-create-list-update', 'api-invalid-title', 'api-missing-record', 'api-invalid-done']
            if mode == 'full':
                with urllib.request.urlopen(url + '/', timeout=8) as response:
                    html = response.read().decode()
                    assert '<form' in html and 'fetch(' in html and 'Task Tracker' in html
                checks.append('ui-document-served')
        with server(repo, db) as url:
            items = request(url + '/api/tasks')
            assert len(items) == 1 and items[0]['title'] == 'prove persistence' and items[0]['done'] is True
            checks.append('database-survives-process-restart')
    return checks


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('mode', choices=['storage', 'api', 'full'])
    parser.add_argument('--repo', type=Path, default=Path.cwd())
    args = parser.parse_args()
    print(json.dumps({'passed': evaluate(args.repo.resolve(), args.mode)}))

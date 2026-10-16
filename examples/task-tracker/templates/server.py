"""Loopback-only HTTP service for the task-tracker acceptance fixture."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from storage import Store


def handler(store):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def reply(self, status, payload):
            data = json.dumps(payload).encode()
            self.send_response(status)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def body(self):
            length = int(self.headers.get('Content-Length', '0'))
            if length < 0 or length > 4096:
                raise ValueError('request body exceeds limit')
            value = json.loads(self.rfile.read(length))
            if not isinstance(value, dict):
                raise ValueError('JSON object required')
            return value

        def do_GET(self):
            if self.path == '/api/tasks':
                return self.reply(200, store.list())
            if self.path == '/' and Path('index.html').is_file():
                data = Path('index.html').read_bytes()
                self.send_response(200)
                self.send_header('Content-Type', 'text/html; charset=utf-8')
                self.send_header('Content-Length', str(len(data)))
                self.end_headers()
                self.wfile.write(data)
                return
            self.reply(404, {'error': 'not found'})

        def do_POST(self):
            if self.path != '/api/tasks':
                return self.reply(404, {'error': 'not found'})
            try:
                body = self.body()
                if set(body) != {'title'}:
                    raise ValueError('title required')
                self.reply(201, store.create(body['title']))
            except (ValueError, json.JSONDecodeError) as error:
                self.reply(422, {'error': str(error)})

        def do_PATCH(self):
            prefix = '/api/tasks/'
            if not self.path.startswith(prefix) or not self.path[len(prefix):].isdigit():
                return self.reply(404, {'error': 'not found'})
            try:
                body = self.body()
                if set(body) != {'done'}:
                    raise ValueError('done required')
                self.reply(200, store.update(int(self.path[len(prefix):]), body['done']))
            except KeyError:
                self.reply(404, {'error': 'not found'})
            except (ValueError, json.JSONDecodeError) as error:
                self.reply(422, {'error': str(error)})
    return Handler


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--port', type=int, default=8080)
    parser.add_argument('--db', type=Path, required=True)
    args = parser.parse_args()
    server = ThreadingHTTPServer(('127.0.0.1', args.port), handler(Store(args.db)))
    print(json.dumps({'host': '127.0.0.1', 'port': server.server_port}), flush=True)
    try:
        server.serve_forever()
    finally:
        server.server_close()
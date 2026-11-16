"""Local HTTP entrypoint for an authored evaluator fixture, not a generated product."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import sqlite3
from urllib.parse import urlsplit

from storage import APIError, Storage


def invalid_constant(value):
    raise ValueError('Invalid JSON constant: ' + value)


def handle_api(storage, method, path, raw=b''):
    try:
        if method == 'GET' and path == '/api/items':
            return 200, storage.list_items()
        if method == 'GET' and path == '/api/reservations':
            return 200, storage.list_reservations()
        release = re.fullmatch(r'/api/reservations/([1-9][0-9]*)', path) if method == 'PATCH' else None
        if not (method == 'POST' and path in ('/api/items', '/api/reservations') or release):
            raise APIError(404, 'Not found')
        try:
            body = json.loads(raw, parse_constant=invalid_constant)
        except (ValueError, UnicodeError, RecursionError):
            raise APIError(400, 'Malformed JSON') from None
        if release:
            identity = int(release[1]) if len(release[1]) <= 19 else 2**63
            return 200, storage.release(identity, body)
        if path == '/api/items':
            return 201, storage.create_item(body)
        return 201, storage.reserve(body)
    except APIError as error:
        return error.status, {'error': str(error)}
    except sqlite3.Error:
        return 500, {'error': 'Storage unavailable'}


def handler_for(storage, app_directory):
    index = Path(app_directory) / 'index.html'

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def reply(self, status, payload, content_type='application/json; charset=utf-8'):
            if not isinstance(payload, bytes):
                payload = json.dumps(payload, ensure_ascii=True, allow_nan=False).encode('utf-8')
            self.send_response(status)
            self.send_header('Content-Type', content_type)
            self.send_header('Content-Length', str(len(payload)))
            self.send_header('Connection', 'close')
            self.end_headers()
            self.close_connection = True
            if self.command != 'HEAD':
                self.wfile.write(payload)

        def send_error(self, code, message=None, explain=None):
            self.reply(code, {'error': message or 'Invalid request'})

        def handle_request(self):
            try:
                path = urlsplit(self.path).path
            except ValueError:
                self.reply(400, {'error': 'Invalid request path'})
                return
            if self.command == 'GET' and path == '/':
                try:
                    payload = index.read_bytes()
                except OSError:
                    self.reply(500, {'error': 'Index unavailable'})
                    return
                self.reply(200, payload, 'text/html; charset=utf-8')
                return
            if self.headers.get('Transfer-Encoding'):
                self.reply(400, {'error': 'Unsupported transfer encoding'})
                return
            try:
                length = int(self.headers.get('Content-Length', '0'))
                if length < 0:
                    raise ValueError
            except ValueError:
                self.reply(400, {'error': 'Invalid content length'})
                return
            status, body = handle_api(storage, self.command, path, self.rfile.read(length))
            self.reply(status, body)

        do_GET = handle_request
        do_POST = handle_request
        do_PATCH = handle_request
        do_DELETE = handle_request
        do_PUT = handle_request
        do_OPTIONS = handle_request
        do_HEAD = handle_request
        do_TRACE = handle_request
        do_CONNECT = handle_request

    return Handler


def port_number(value):
    try:
        port = int(value)
    except ValueError:
        raise argparse.ArgumentTypeError('Port must be an integer from 0 to 65535') from None
    if not 0 <= port <= 65535:
        raise argparse.ArgumentTypeError('Port must be an integer from 0 to 65535')
    return port


def main():
    parser = argparse.ArgumentParser(description='Authored inventory evaluator fixture')
    parser.add_argument('--port', required=True, type=port_number)
    parser.add_argument('--db', required=True)
    args = parser.parse_args()
    storage = Storage(args.db)
    handler = handler_for(storage, Path(__file__).resolve().parent)
    with ThreadingHTTPServer(('127.0.0.1', args.port), handler) as server:
        print(json.dumps({'host': '127.0.0.1', 'port': server.server_port}), flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == '__main__':
    main()

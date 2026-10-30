import argparse
import json
import re
import sqlite3
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit


def query(database, statement, parameters=(), write=False):
    connection = sqlite3.connect(database, timeout=5)
    try:
        cursor = connection.execute(statement, parameters)
        rows = cursor.fetchall()
        if write:
            connection.commit()
        return rows, cursor.lastrowid, cursor.rowcount
    finally:
        connection.close()


def task_record(row):
    return dict(id=int(row[0]), title=row[1], done=bool(row[2]))


class TaskHTTP(BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

    def reply(self, status, payload, media="application/json; charset=utf-8"):
        data = json.dumps(payload, ensure_ascii=True).encode() if isinstance(payload, (dict, list)) else payload
        self.send_response(status)
        self.send_header("Content-Type", media)
        self.send_header("Content-Length", str(len(data)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(data)

    def send_error(self, code, message=None, explain=None):
        self.reply(code, {"error": "Request not supported"})

    def body_object(self):
        if self.headers.get("Transfer-Encoding"):
            raise ValueError("Unsupported request body")
        lengths = self.headers.get_all("Content-Length", [])
        if len(lengths) != 1 or not re.fullmatch(r"[0-9]{1,8}", lengths[0]):
            raise ValueError("Invalid body length")
        length = int(lengths[0])
        if not 0 < length <= 4096:
            raise ValueError("Body must contain 1 to 4096 bytes")
        self.connection.settimeout(3)
        raw = self.rfile.read(length)
        if len(raw) != length:
            raise ValueError("Incomplete body")
        try:
            payload = json.loads(raw.decode("utf-8"))
        except (UnicodeError, json.JSONDecodeError, RecursionError):
            raise ValueError("Invalid JSON") from None
        if type(payload) is not dict:
            raise ValueError("Expected a JSON object")
        return payload

    def dispatch(self):
        try:
            self.route()
        except ValueError as error:
            self.close_connection = True
            self.reply(422, {"error": str(error)})
        except (sqlite3.Error, OSError):
            self.close_connection = True
            self.reply(500, {"error": "Storage or request unavailable"})

    def route(self):
        path = urlsplit(self.path).path
        database = self.server.database
        if self.command == "GET" and path == "/":
            self.reply(200, Path(__file__).with_name("index.html").read_bytes(), "text/html; charset=utf-8")
            return
        if self.command == "GET" and path == "/api/tasks":
            rows, _, _ = query(database, "SELECT entry_id, caption, completed FROM entries ORDER BY entry_id")
            self.reply(200, [task_record(row) for row in rows])
            return
        if self.command == "POST" and path == "/api/tasks":
            payload = self.body_object()
            if set(payload) != {"title"} or type(payload["title"]) is not str:
                raise ValueError("Provide only a string title")
            title = payload["title"].strip()
            if not title or len(title) > 200:
                raise ValueError("Title must contain 1 to 200 characters")
            _, identifier, _ = query(database, "INSERT INTO entries(caption, completed) VALUES (?, 0)", (title,), True)
            self.reply(201, task_record((identifier, title, 0)))
            return
        match = re.fullmatch(r"/api/tasks/([0-9]+)", path)
        if self.command == "PATCH" and match:
            payload = self.body_object()
            if set(payload) != {"done"} or type(payload["done"]) is not bool:
                raise ValueError("Provide only a boolean done")
            digits = match[1].lstrip("0") or "0"
            if len(digits) > 19 or int(digits) > 9223372036854775807:
                self.reply(404, {"error": "Task not found"})
                return
            identifier = int(digits)
            rows, _, _ = query(database, "UPDATE entries SET completed=? WHERE entry_id=? RETURNING entry_id, caption, completed", (int(payload["done"]), identifier), True)
            if not rows:
                self.reply(404, {"error": "Task not found"})
                return
            self.reply(200, task_record(rows[0]))
            return
        self.close_connection = True
        self.reply(404, {"error": "Not found"})

    do_GET = dispatch
    do_POST = dispatch
    do_PATCH = dispatch
    do_PUT = dispatch
    do_DELETE = dispatch
    do_HEAD = dispatch
    do_OPTIONS = dispatch


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=0)
    parser.add_argument("--db", required=True)
    options = parser.parse_args()
    query(options.db, "CREATE TABLE IF NOT EXISTS entries (entry_id INTEGER PRIMARY KEY AUTOINCREMENT, caption TEXT NOT NULL, completed INTEGER NOT NULL CHECK(completed IN (0,1)))", write=True)
    server = ThreadingHTTPServer(("127.0.0.1", options.port), TaskHTTP)
    server.database = options.db
    print(json.dumps({"host": "127.0.0.1", "port": server.server_address[1]}), flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()

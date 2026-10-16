"""Small SQLite store used by the deterministic app acceptance fixture."""
from contextlib import contextmanager
import sqlite3


class Store:
    def __init__(self, path):
        self.path = str(path)
        with self.connect() as db:
            db.execute('CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0)')

    @contextmanager
    def connect(self):
        db = sqlite3.connect(self.path, timeout=5)
        db.row_factory = sqlite3.Row
        try:
            with db:
                yield db
        finally:
            db.close()

    @staticmethod
    def item(row):
        return {'id': row['id'], 'title': row['title'], 'done': bool(row['done'])}

    def list(self):
        with self.connect() as db:
            return [self.item(row) for row in db.execute('SELECT * FROM tasks ORDER BY id')]

    def create(self, title):
        if not isinstance(title, str) or not title.strip() or len(title.strip()) > 200:
            raise ValueError('title must contain 1..200 characters')
        with self.connect() as db:
            cursor = db.execute('INSERT INTO tasks(title) VALUES (?)', (title.strip(),))
            return self.item(db.execute('SELECT * FROM tasks WHERE id=?', (cursor.lastrowid,)).fetchone())

    def update(self, task_id, done):
        if not isinstance(done, bool):
            raise ValueError('done must be boolean')
        with self.connect() as db:
            cursor = db.execute('UPDATE tasks SET done=? WHERE id=?', (int(done), task_id))
            if cursor.rowcount != 1:
                raise KeyError(task_id)
            return self.item(db.execute('SELECT * FROM tasks WHERE id=?', (task_id,)).fetchone())
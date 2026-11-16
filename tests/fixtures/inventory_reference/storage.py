"""SQLite persistence for an independently authored evaluator fixture, not a product."""
from contextlib import contextmanager
import sqlite3


class APIError(Exception):
    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def fields(body, expected):
    if type(body) is not dict or set(body) != set(expected):
        raise APIError(422, 'Invalid input')


def integer(value, minimum, maximum=None):
    if type(value) is not int or value < minimum or maximum is not None and value > maximum:
        raise APIError(422, 'Invalid input')
    return value


class Storage:
    def __init__(self, path):
        self.path = str(path)
        with self.connection() as db:
            db.executescript('''
                CREATE TABLE IF NOT EXISTS items (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    total INTEGER NOT NULL CHECK(total BETWEEN 0 AND 100000)
                );
                CREATE TABLE IF NOT EXISTS reservations (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    item_id INTEGER NOT NULL REFERENCES items(id),
                    quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 100000),
                    status TEXT NOT NULL CHECK(status IN ('active', 'released'))
                );
            ''')

    @contextmanager
    def connection(self, *, write=False):
        db = sqlite3.connect(self.path, timeout=5, isolation_level=None)
        db.row_factory = sqlite3.Row
        try:
            db.execute('PRAGMA foreign_keys = ON')
            if write:
                db.execute('BEGIN IMMEDIATE')
            yield db
            if write:
                db.commit()
        except BaseException:
            db.rollback()
            raise
        finally:
            db.close()

    def list_items(self):
        with self.connection() as db:
            return [dict(row) for row in db.execute('''
                SELECT i.id, i.name, i.total,
                       COALESCE(SUM(r.quantity), 0) AS reserved,
                       i.total - COALESCE(SUM(r.quantity), 0) AS available
                FROM items AS i
                LEFT JOIN reservations AS r ON r.item_id = i.id AND r.status = 'active'
                GROUP BY i.id
                ORDER BY i.id
            ''')]

    def list_reservations(self):
        with self.connection() as db:
            return [dict(row) for row in db.execute(
                'SELECT id, item_id, quantity, status FROM reservations ORDER BY id')]

    def create_item(self, body):
        fields(body, ('name', 'quantity'))
        name = body['name']
        if type(name) is not str or not 1 <= len(name.strip()) <= 200:
            raise APIError(422, 'Invalid input')
        name = name.strip()
        quantity = integer(body['quantity'], 0, 100000)
        with self.connection(write=True) as db:
            identity = db.execute('INSERT INTO items(name, total) VALUES (?, ?)',
                                  (name, quantity)).lastrowid
        return dict(id=identity, name=name, total=quantity, reserved=0, available=quantity)

    def reserve(self, body):
        fields(body, ('item_id', 'quantity'))
        item_id = integer(body['item_id'], 1)
        quantity = integer(body['quantity'], 1, 100000)
        if item_id > 2**63 - 1:
            raise APIError(404, 'Item not found')
        with self.connection(write=True) as db:
            item = db.execute('SELECT total FROM items WHERE id = ?', (item_id,)).fetchone()
            if item is None:
                raise APIError(404, 'Item not found')
            reserved = db.execute('''
                SELECT COALESCE(SUM(quantity), 0) FROM reservations
                WHERE item_id = ? AND status = 'active'
            ''', (item_id,)).fetchone()[0]
            if item['total'] - reserved < quantity:
                raise APIError(409, 'Insufficient available stock.')
            identity = db.execute('''
                INSERT INTO reservations(item_id, quantity, status) VALUES (?, ?, 'active')
            ''', (item_id, quantity)).lastrowid
        return dict(id=identity, item_id=item_id, quantity=quantity, status='active')

    def release(self, identity, body):
        fields(body, ('status',))
        if type(body['status']) is not str or body['status'] != 'released':
            raise APIError(422, 'Invalid input')
        integer(identity, 1)
        if identity > 2**63 - 1:
            raise APIError(404, 'Reservation not found')
        with self.connection(write=True) as db:
            row = db.execute('''
                SELECT id, item_id, quantity, status FROM reservations WHERE id = ?
            ''', (identity,)).fetchone()
            if row is None:
                raise APIError(404, 'Reservation not found')
            if row['status'] == 'active':
                db.execute("UPDATE reservations SET status = 'released' WHERE id = ?", (identity,))
            return dict(row, status='released')

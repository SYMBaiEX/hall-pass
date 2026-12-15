"""Offline design experiment. Fictional records only, no accounts or network."""
from itertools import permutations
import sqlite3


def submit(db, attempt, work):
    existing = db.execute("SELECT work FROM receipts WHERE attempt=?", (attempt,)).fetchone()
    if existing and existing[0] != work:
        raise ValueError("Use a new attempt for changed work")
    db.execute("INSERT OR IGNORE INTO receipts VALUES (?,?)", (attempt, work))


def status(db, attempt):
    row = db.execute("""
        SELECT coalesce(decision, 'received') FROM receipts
        LEFT JOIN reviews USING(attempt) WHERE attempt=?
        ORDER BY sequence DESC LIMIT 1
    """, (attempt,)).fetchone()
    return row[0] if row else "saved locally"


def replay(order):
    db = sqlite3.connect(":memory:")
    try:
        db.executescript("""
            PRAGMA foreign_keys = ON;
            CREATE TABLE receipts(attempt INTEGER PRIMARY KEY, work TEXT NOT NULL);
            CREATE TABLE reviews(sequence INTEGER PRIMARY KEY, attempt INTEGER REFERENCES receipts,
                                 decision TEXT NOT NULL);
        """)
        assert status(db, 1) == "saved locally"
        submit(db, 1, "first draft")  # Server committed, but the reply was lost.
        for event in order:
            last_write = event
            if event == "received":
                submit(db, 1, "first draft")
            elif event == "returned":
                db.execute("INSERT INTO reviews VALUES (1,1,'returned')")
            # Self-reported practice remains local.
        assert db.execute("SELECT count(*) FROM receipts").fetchone() == (1,)
        try:
            submit(db, 1, "revision")
        except ValueError:
            pass
        else:
            raise AssertionError("Reused attempt silently replaced reviewed work")
        submit(db, 2, "revision")
        assert status(db, 2) == "received"
        return last_write == "returned", status(db, 1) == "returned"
    finally:
        db.close()


if __name__ == "__main__":
    results = [replay(order) for order in permutations(["practiced", "received", "returned"])]
    latest, separate = map(sum, zip(*results))
    print(f"Return visible after replay with last write {latest}/6, separate decisions {separate}/6")
    assert (latest, separate) == (2, 6)

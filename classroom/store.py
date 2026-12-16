"""SQLite-backed classroom domain store for the fictional loopback pilot."""

from contextlib import contextmanager
from datetime import datetime, timedelta, timezone
import hashlib
import sqlite3
import uuid


WORK_LIMIT = 32_000
FEEDBACK_LIMIT = 4_000
LESSON_FIELDS = ("id", "title", "body", "task", "starter", "version")
SECTION = "demo"
ROSTER = (
    ("teacher", "teacher", SECTION),
    ("alex", "student", SECTION),
    ("sam", "student", SECTION),
    ("guest", "outsider", ""),
)


class StoreError(Exception):
    """Domain error with an HTTP-style status and a message safe to show clients."""

    def __init__(self, status, message):
        self.status = int(status)
        super().__init__(message)


def _utcnow():
    return datetime.now(timezone.utc).isoformat().replace("+00:00", "Z")


def _digest(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def _uuid_text(value, label):
    if not isinstance(value, str):
        raise StoreError(400, f"{label} must be a UUID string")
    try:
        return str(uuid.UUID(value))
    except (ValueError, AttributeError, TypeError):
        raise StoreError(400, f"{label} must be a UUID string") from None


def _id_text(value, label):
    if not isinstance(value, str) or not value:
        raise StoreError(400, f"{label} must be a nonempty string")
    return value


def _iso_utc(value, label):
    if not isinstance(value, str) or not value:
        raise StoreError(400, f"{label} must be an ISO UTC string")
    try:
        parsed = datetime.fromisoformat(value[:-1] + "+00:00" if value.endswith("Z") else value)
    except ValueError:
        raise StoreError(400, f"{label} must be an ISO UTC string") from None
    if parsed.tzinfo is None or parsed.utcoffset() != timedelta(0):
        raise StoreError(400, f"{label} must be an ISO UTC string")
    return parsed.astimezone(timezone.utc).isoformat().replace("+00:00", "Z")


class Store:
    """One request-scoped classroom store backed by a local SQLite database."""

    def __init__(self, path):
        self.db = sqlite3.connect(str(path), isolation_level=None)
        self.db.row_factory = sqlite3.Row
        self.db.execute("PRAGMA foreign_keys = ON")
        self.db.execute("PRAGMA busy_timeout = 5000")
        self._initialize()

    def close(self):
        self.db.close()

    @contextmanager
    def _write(self):
        self.db.execute("BEGIN IMMEDIATE")
        try:
            yield
        except Exception:
            if self.db.in_transaction:
                self.db.execute("ROLLBACK")
            raise
        try:
            self.db.execute("COMMIT")
        except Exception:
            if self.db.in_transaction:
                self.db.execute("ROLLBACK")
            raise

    def _initialize(self):
        with self._write():
            self.db.execute(
                """
                CREATE TABLE IF NOT EXISTS roster(
                    actor TEXT PRIMARY KEY,
                    role TEXT NOT NULL CHECK(role IN ('teacher', 'student', 'outsider')),
                    section TEXT NOT NULL
                )
                """
            )
            self.db.execute(
                """
                CREATE TABLE IF NOT EXISTS assignments(
                    seq INTEGER PRIMARY KEY AUTOINCREMENT,
                    id TEXT NOT NULL UNIQUE,
                    section TEXT NOT NULL,
                    lesson_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    body TEXT NOT NULL,
                    task TEXT NOT NULL,
                    starter TEXT NOT NULL,
                    version TEXT NOT NULL,
                    criterion TEXT NOT NULL,
                    due TEXT NOT NULL
                )
                """
            )
            self.db.execute(
                """
                CREATE TABLE IF NOT EXISTS deadlines(
                    assignment_id TEXT NOT NULL REFERENCES assignments(id),
                    student TEXT NOT NULL REFERENCES roster(actor),
                    due TEXT NOT NULL,
                    PRIMARY KEY(assignment_id, student)
                )
                """
            )
            self.db.execute(
                """
                CREATE TABLE IF NOT EXISTS attempts(
                    seq INTEGER PRIMARY KEY AUTOINCREMENT,
                    id TEXT NOT NULL UNIQUE,
                    assignment_id TEXT NOT NULL REFERENCES assignments(id) ON DELETE CASCADE,
                    student TEXT NOT NULL REFERENCES roster(actor),
                    work TEXT NOT NULL,
                    received TEXT NOT NULL,
                    digest TEXT NOT NULL,
                    feedback TEXT NOT NULL DEFAULT '',
                    previous TEXT NOT NULL DEFAULT ''
                )
                """
            )
            self.db.execute(
                """
                CREATE INDEX IF NOT EXISTS attempts_assignment_student
                    ON attempts(assignment_id, student, seq)
                """
            )
            self.db.executemany(
                "INSERT OR IGNORE INTO roster(actor, role, section) VALUES (?, ?, ?)", ROSTER
            )

    def _actor(self, actor):
        if not isinstance(actor, str):
            raise StoreError(403, "actor is not enrolled")
        row = self.db.execute("SELECT role, section FROM roster WHERE actor = ?", (actor,)).fetchone()
        if row is None or row["role"] == "outsider" or not row["section"]:
            raise StoreError(403, "actor is not enrolled")
        return dict(row)

    @staticmethod
    def _lesson(row):
        return {
            "id": row["lesson_id"],
            "title": row["title"],
            "body": row["body"],
            "task": row["task"],
            "starter": row["starter"],
            "version": row["version"],
        }

    @staticmethod
    def _attempt(row):
        return {
            "id": row["id"],
            "student": row["student"],
            "work": row["work"],
            "received": row["received"],
            "digest": row["digest"],
            "feedback": row["feedback"],
            "previous": row["previous"],
        }

    @staticmethod
    def _assignment(row, attempts=None):
        return {
            "id": row["id"],
            "lesson": Store._lesson(row),
            "criterion": row["criterion"],
            "due": row["due"],
            "attempts": list(attempts or []),
        }

    def _assignment_row(self, assignment_id):
        row = self.db.execute("SELECT * FROM assignments WHERE id = ?", (assignment_id,)).fetchone()
        if row is None:
            raise StoreError(404, "assignment not found")
        return row

    def create(self, actor, lesson, criterion, due):
        member = self._actor(actor)
        if member["role"] != "teacher":
            raise StoreError(403, "only a teacher can create assignments")
        if not isinstance(lesson, dict) or set(lesson) != set(LESSON_FIELDS):
            raise StoreError(400, "lesson must contain exactly the bundled fields")
        if any(not isinstance(lesson[field], str) for field in LESSON_FIELDS):
            raise StoreError(400, "lesson fields must be strings")
        if not isinstance(criterion, str) or not criterion.strip() or len(criterion) > 4000:
            raise StoreError(400, "Describe the criterion in 1 to 4000 characters.")
        if not isinstance(due, str):
            raise StoreError(400, "due must be an ISO UTC string or empty")
        due_text = "" if due == "" else _iso_utc(due, "due")

        assignment_id = str(uuid.uuid4())
        try:
            with self._write():
                self.db.execute(
                    """
                    INSERT INTO assignments(
                        id, section, lesson_id, title, body, task, starter, version, criterion, due
                    ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                    """,
                    (
                        assignment_id,
                        member["section"],
                        lesson["id"],
                        lesson["title"],
                        lesson["body"],
                        lesson["task"],
                        lesson["starter"],
                        lesson["version"],
                        criterion,
                        due_text,
                    ),
                )
                row = self.db.execute(
                    "SELECT * FROM assignments WHERE id = ?", (assignment_id,)
                ).fetchone()
        except StoreError:
            raise
        except sqlite3.Error:
            raise StoreError(500, "assignment could not be created") from None
        item = self._assignment(row)
        item["deadlines"] = self._deadlines(assignment_id, member["section"])
        return item

    def _deadlines(self, assignment_id, section):
        return dict(self.db.execute(
        """SELECT r.actor, COALESCE(d.due, '') FROM roster r
           LEFT JOIN deadlines d ON d.student=r.actor AND d.assignment_id=?
           WHERE r.section=? AND r.role='student' ORDER BY r.actor""",
        (assignment_id, section)))

    def set_deadline(self, actor, assignment_id, student, due):
        member = self._actor(actor)
        if member["role"] != "teacher":
            raise StoreError(403, "Only a teacher can change a deadline.")
        learner = self._actor(student)
        assignment = self._assignment_row(_uuid_text(assignment_id, "assignment_id"))
        if (learner["role"] != "student" or learner["section"] != member["section"]
                or assignment["section"] != member["section"]):
            raise StoreError(404, "Check the class and the learner.")
        if due:
            value = _iso_utc(due, "due")
            self.db.execute("INSERT OR REPLACE INTO deadlines VALUES(?, ?, ?)",
                            (assignment["id"], student, value))
        else:
            self.db.execute("DELETE FROM deadlines WHERE assignment_id=? AND student=?",
                            (assignment["id"], student))
        return {"due": value if due else assignment["due"]}

    def list_assignments(self, actor):
        member = self._actor(actor)
        rows = self.db.execute(
            "SELECT * FROM assignments WHERE section = ? ORDER BY seq DESC", (member["section"],)
        ).fetchall()
        result = []
        for row in rows:
            if member["role"] == "teacher":
                attempt_rows = self.db.execute(
                    "SELECT * FROM attempts WHERE assignment_id = ? ORDER BY seq ASC", (row["id"],)
                ).fetchall()
            else:
                attempt_rows = self.db.execute(
                    """
                    SELECT * FROM attempts
                    WHERE assignment_id = ? AND student = ?
                    ORDER BY seq ASC
                    """,
                    (row["id"], actor),
                ).fetchall()
            item = self._assignment(row, [self._attempt(a) for a in attempt_rows])
            if member["role"] == "teacher":
                item["deadlines"] = self._deadlines(row["id"], member["section"])
            else:
                personal = self.db.execute(
                    "SELECT due FROM deadlines WHERE assignment_id=? AND student=?",
                    (row["id"], actor)).fetchone()
                if personal:
                    item["due"] = personal["due"]
            result.append(item)
        return result

    def submit(self, actor, assignment_id, attempt_id, work, previous):
        member = self._actor(actor)
        if member["role"] != "student":
            raise StoreError(403, "only a student can submit work")
        if not isinstance(work, str) or not work.strip():
            raise StoreError(400, "work must be nonempty")
        if len(work) > WORK_LIMIT:
            raise StoreError(400, "work is too long")
        assignment_key = _id_text(assignment_id, "assignment_id")
        attempt_key = _uuid_text(attempt_id, "attempt_id")
        previous_key = "" if previous == "" else _uuid_text(previous, "previous")

        try:
            with self._write():
                assignment = self._assignment_row(assignment_key)
                if assignment["section"] != member["section"]:
                    raise StoreError(404, "assignment not found")
                existing = self.db.execute(
                    "SELECT * FROM attempts WHERE id = ?", (attempt_key,)
                ).fetchone()
                if existing is not None:
                    identical = (
                        existing["assignment_id"] == assignment_key
                        and existing["student"] == actor
                        and existing["work"] == work
                        and existing["previous"] == previous_key
                    )
                    if not identical:
                        raise StoreError(409, "attempt id already exists")
                    result = self._attempt(existing)
                else:
                    if work.strip() == assignment["starter"].strip():
                        raise StoreError(400, "work must differ from the starter")
                    latest = self.db.execute(
                        """
                        SELECT * FROM attempts
                        WHERE assignment_id = ? AND student = ?
                        ORDER BY seq DESC LIMIT 1
                        """,
                        (assignment_key, actor),
                    ).fetchone()
                    if previous_key == "":
                        if latest is not None:
                            raise StoreError(409, "revision must link to the latest attempt")
                    else:
                        if latest is None or latest["id"] != previous_key:
                            raise StoreError(409, "revision must link to the latest attempt")
                        if latest["feedback"] == "":
                            raise StoreError(409, "feedback is required before revision")

                    self.db.execute(
                        """
                        INSERT INTO attempts(
                            id, assignment_id, student, work, received, digest, feedback, previous
                        ) VALUES (?, ?, ?, ?, ?, ?, '', ?)
                        """,
                        (
                            attempt_key,
                            assignment_key,
                            actor,
                            work,
                            _utcnow(),
                            _digest(work),
                            previous_key,
                        ),
                    )
                    row = self.db.execute(
                        "SELECT * FROM attempts WHERE id = ?", (attempt_key,)
                    ).fetchone()
                    result = self._attempt(row)
        except StoreError:
            raise
        except sqlite3.IntegrityError:
            raise StoreError(409, "attempt id already exists") from None
        except sqlite3.Error:
            raise StoreError(500, "work could not be submitted") from None
        return result

    def review(self, actor, assignment_id, attempt_id, feedback):
        member = self._actor(actor)
        if member["role"] != "teacher":
            raise StoreError(403, "only a teacher can review work")
        if not isinstance(feedback, str) or not feedback.strip():
            raise StoreError(400, "feedback must be nonempty")
        if len(feedback) > FEEDBACK_LIMIT:
            raise StoreError(400, "feedback is too long")
        assignment_key = _id_text(assignment_id, "assignment_id")
        attempt_key = _uuid_text(attempt_id, "attempt_id")

        try:
            with self._write():
                assignment = self._assignment_row(assignment_key)
                if assignment["section"] != member["section"]:
                    raise StoreError(404, "assignment not found")
                row = self.db.execute(
                    "SELECT * FROM attempts WHERE id = ? AND assignment_id = ?",
                    (attempt_key, assignment_key),
                ).fetchone()
                if row is None:
                    raise StoreError(404, "attempt not found")
                if row["feedback"]:
                    if row["feedback"] == feedback:
                        result = self._attempt(row)
                    else:
                        raise StoreError(409, "feedback is already released")
                else:
                    updated = self.db.execute(
                        """
                        UPDATE attempts SET feedback = ?
                        WHERE id = ? AND assignment_id = ? AND feedback = ''
                        """,
                        (feedback, attempt_key, assignment_key),
                    )
                    if updated.rowcount != 1:
                        raise StoreError(409, "feedback is already released")
                    row = self.db.execute(
                        "SELECT * FROM attempts WHERE id = ? AND assignment_id = ?",
                        (attempt_key, assignment_key),
                    ).fetchone()
                    result = self._attempt(row)
        except StoreError:
            raise
        except sqlite3.Error:
            raise StoreError(500, "feedback could not be released") from None
        return result

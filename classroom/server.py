"""Loopback-only teaching demo. Run with python3 -B -m classroom.server."""
import argparse
import hashlib
import json
import secrets
import sqlite3
from contextlib import closing
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from .store import Store, StoreError

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
ASSETS = {
    "/": ("text/html; charset=utf-8", HERE / "index.html"),
    "/HallPass.svg": ("image/svg+xml", ROOT / "Art" / "Brand" / "HallPass.svg"),
    "/AppIcon.svg": ("image/svg+xml", ROOT / "Art" / "AppIcon.svg"),
    "/app.js": ("text/javascript; charset=utf-8", HERE / "app.js"),
    "/app.css": ("text/css; charset=utf-8", HERE / "app.css"),
    "/Alegreya.ttf": ("font/ttf", ROOT / "Vendor" / "Alegreya" / "Alegreya.ttf"),
    **{f"/Geist-{weight}.ttf": ("font/ttf", ROOT / "Vendor" / "Geist" / f"Geist-{weight}.ttf")
       for weight in ("Regular", "SemiBold")},
}
ROUTES = {
    "/api/preview": {"lessonId"},
    "/api/deadlines": {"assignmentId", "student", "due"},
    "/api/assignments": {"lessonId", "criterion", "due"},
    "/api/attempts": {"assignmentId", "attemptId", "work", "previous"},
    "/api/reviews": {"assignmentId", "attemptId", "feedback"},
}


def catalog():
    """Only tasks whose response can be captured as plain text without lab files."""
    lessons, index = {}, []
    for path in sorted((ROOT / "marketplace/packages").glob("*.json"), reverse=True):
        module = json.loads(path.read_text(encoding="utf8"))
        for course in module["courses"]:
            for chapter in course["chapters"]:
                for lesson in chapter["lessons"]:
                    ex = lesson["exercise"]
                    if ex["kind"] not in {"answer", "portfolio", "py", "js", "ts"} or ex.get("files"):
                        continue
                    key = lesson["id"]
                    if key in lessons:
                        raise ValueError(f"Duplicate lesson {key}")
                    snapshot = {k: lesson[k] for k in ("id", "title", "body")}
                    snapshot.update(task=ex["task"], starter=ex.get("starter", ""))
                    encoded = json.dumps(snapshot, sort_keys=True, ensure_ascii=False).encode()
                    snapshot["version"] = hashlib.sha256(encoded).hexdigest()
                    lessons[key] = snapshot
                    index.append(dict(id=key, title=lesson["title"], course=course["title"]))
    return lessons, index


def classroom_id(path):
    # Distinguish browser drafts even when a different demo reuses the same port.
    with closing(sqlite3.connect(path)) as db, db:
        db.execute("CREATE TABLE IF NOT EXISTS pilot_identity (id INTEGER PRIMARY KEY, value TEXT)")
        db.execute("INSERT OR IGNORE INTO pilot_identity VALUES (1, ?)", (secrets.token_hex(16),))
        return db.execute("SELECT value FROM pilot_identity WHERE id=1").fetchone()[0]


class Classroom(ThreadingHTTPServer):
    def __init__(self, path, port=0):
        self.db = path
        self.class_id = classroom_id(path)
        self.lessons, self.index = catalog()
        self.sessions = {secrets.token_urlsafe(32): role for role in ("teacher", "alex", "sam")}
        super().__init__(("127.0.0.1", port), Handler)
        self.host = f"127.0.0.1:{self.server_port}"
        self.origin = f"http://{self.host}"


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass  # Keep URLs and work out of logs.

    def send(self, status, payload, media="application/json"):
        if not isinstance(payload, bytes):
            payload = json.dumps(payload).encode()
        self.send_response(status)
        self.send_header("Content-Type", media)
        self.send_header("Content-Length", str(len(payload)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Security-Policy",
                         "default-src 'self'; object-src 'none'; frame-ancestors 'none'; "
                         "base-uri 'none'; form-action 'none'; worker-src 'none'")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.end_headers()
        self.wfile.write(payload)

    def handle_request(self):
        server = self.server
        if self.headers.get("Host") != server.host or self.headers.get("Origin", server.origin) != server.origin:
            return self.send(403, {"error": "Open the local classroom link."})
        if self.command == "GET" and self.path in ASSETS:
            media, path = ASSETS[self.path]
            return self.send(200, path.read_bytes(), media)
        actor = server.sessions.get(self.headers.get("Authorization", "").removeprefix("Bearer "))
        if not actor or not self.headers.get("Authorization", "").startswith("Bearer "):
            return self.send(401, {"error": "Reopen your role link from the current demo."})
        try:
            with closing(Store(server.db)) as store:
                if self.command == "GET" and self.path == "/api/state":
                    result = dict(actor=actor, classroomId=server.class_id,
                                  assignments=store.list_assignments(actor),
                                  lessons=server.index if actor == "teacher" else [])
                elif self.command == "POST" and self.path in ROUTES:
                    size = int(self.headers.get("Content-Length", "-1"))
                    if not 0 < size <= 400000 or self.headers.get_content_type() != "application/json":
                        return self.send(400, {"error": "Expected a small JSON request."})
                    data = json.loads(self.rfile.read(size).decode())
                    if (not isinstance(data, dict) or set(data) != ROUTES[self.path]
                            or not all(isinstance(v, str) for v in data.values())):
                        return self.send(400, {"error": "Check the fields and try again."})
                    for value in data.values():
                        value.encode("utf-8")
                    if self.path in ("/api/preview", "/api/assignments"):
                        if actor != "teacher":
                            return self.send(403, {"error": "Only the teacher can choose a lesson."})
                        lesson = server.lessons.get(data["lessonId"])
                        if not lesson:
                            return self.send(400, {"error": "Choose a task from the catalog."})
                        if self.path == "/api/preview":
                            result = lesson
                        else:
                            result = store.create(actor, lesson, data["criterion"], data["due"])
                    elif self.path == "/api/deadlines":
                        result = store.set_deadline(actor, data["assignmentId"], data["student"], data["due"])
                    elif self.path == "/api/attempts":
                        result = store.submit(actor, data["assignmentId"], data["attemptId"],
                                              data["work"], data["previous"])
                    else:
                        result = store.review(actor, data["assignmentId"], data["attemptId"], data["feedback"])
                else:
                    return self.send(404, {"error": "Unknown classroom action."})
        except StoreError as error:
            return self.send(error.status, {"error": str(error)})
        except (ValueError, RecursionError):
            return self.send(400, {"error": "Check the request and try again."})
        except sqlite3.Error:
            return self.send(503, {"error": "Could not confirm the save. Retry with the same work."})
        self.send(200, result)

    do_GET = do_POST = handle_request


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--db", type=Path, default=ROOT / ".build/classroom/demo.sqlite3")
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()
    args.db.parent.mkdir(parents=True, exist_ok=True)
    with Classroom(args.db, args.port) as server:
        print("Local classroom demo · use fictional work only. Open each link in its own tab.")
        for token, role in server.sessions.items():
            print(f"{role}: {server.origin}/#{token}", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()

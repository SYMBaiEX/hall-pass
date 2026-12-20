"""End-to-end tests over a real loopback socket with disposable demo identities."""
import json
import tempfile
import threading
import unittest
import uuid
from concurrent.futures import ThreadPoolExecutor
from http.client import HTTPConnection
from pathlib import Path

from .server import Classroom


class Pilot(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.db = Path(temp.name) / "test.sqlite"
        self.start()

    def start(self):
        self.server = Classroom(self.db)
        self.tokens = {v: k for k, v in self.server.sessions.items()}
        threading.Thread(target=self.server.serve_forever, args=(0.02,), daemon=True).start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)

    def call(self, actor, resource="state", data=None, status=200, **headers):
        conn = HTTPConnection(self.server.host, timeout=5)
        try:
            headers["Authorization"] = "Bearer " + self.tokens.get(actor, actor)
            headers["Content-Type"] = "application/json"
            conn.request("GET" if data is None else "POST", "/api/" + resource,
                         None if data is None else json.dumps(data), headers)
            response = conn.getresponse()
            result = json.load(response)
            self.assertEqual(response.status, status, str(result)[:200])
            return result
        finally:
            conn.close()

    def assign(self):
        form = dict(lessonId="ge01-arithmetic-with-meaning", criterion="Show the calculation.",
                    due="2025-01-01T12:00:00Z")
        return self.call("teacher", "assignments", form)

    def test_preview_is_teacher_only_and_does_not_assign(self):
        choice = {"lessonId": "ge01-arithmetic-with-meaning"}
        self.call("sam", "preview", choice, 403)
        self.call("teacher", "preview", {"lessonId": "absent"}, 400)
        preview = self.call("teacher", "preview", choice)
        self.assertFalse(self.call("teacher")["assignments"])
        self.assertFalse(self.call("alex")["assignments"])
        self.assertEqual(preview, self.assign()["lesson"])

    def test_lost_reply_and_revised_response(self):
        assignment = self.assign()
        self.assertEqual(assignment["lesson"]["starter"], "")
        self.assertEqual(set(assignment["lesson"]), {"id", "title", "task", "starter", "version", "body"})
        self.server.lessons[assignment["lesson"]["id"]]["task"] = "Updated task"
        alex = self.call("alex")
        self.assertEqual(alex["assignments"][0]["lesson"], assignment["lesson"])
        self.assertFalse(alex["lessons"])
        send = dict(assignmentId=assignment["id"], attemptId=str(uuid.uuid4()), work="900", previous="")
        with ThreadPoolExecutor(max_workers=3) as pool:
            receipts = list(pool.map(lambda _: self.call("alex", "attempts", send), range(3)))
        receipt = receipts[0]
        self.assertEqual(receipts, [receipt] * 3)
        self.assertEqual(len(self.call("teacher")["assignments"][0]["attempts"]), 1)
        self.assertFalse(self.call("sam")["assignments"][0]["attempts"])
        self.call("alex", "attempts", dict(send, work="910"), 409)
        feedback = dict(assignmentId=assignment["id"], attemptId=receipt["id"], feedback="Show your steps.")
        self.call("sam", "reviews", feedback, 403)
        self.call("teacher", "reviews", feedback)
        old = self.tokens["alex"]
        self.server.shutdown()
        self.start()
        self.call(old, status=401)
        self.assertEqual(self.call("alex")["classroomId"], alex["classroomId"])
        retried = self.call("alex", "attempts", send)
        self.assertEqual(retried, dict(receipt, feedback=feedback["feedback"]))
        revise = dict(send, work="1280 - 45 × 12 + 160 = 900", previous=receipt["id"], attemptId=str(uuid.uuid4()))
        new = self.call("alex", "attempts", revise)
        self.assertEqual(self.call("teacher")["assignments"][0]["attempts"], [retried, new])
        self.assertFalse(self.call("sam")["assignments"][0]["attempts"])

    def test_boundaries(self):
        self.call("missing", status=401)
        self.call("teacher", status=403, Host="other.example")
        self.call("alex", status=403, Origin="https://other.example")
        form = dict(lessonId="ge01-arithmetic-with-meaning", criterion="Show your work.", due="")
        self.call("alex", "assignments", form, 403)
        self.call("teacher", "assignments", dict(form, actor="alex"), 400)
        self.call("teacher", "assignments", dict(form, lessonId="absent"), 400)
        self.call("teacher", "assignments", dict(form, criterion=["unknown"]), 400)
        self.call("teacher", "assignments", dict(form, grade=100), 400)
        self.assertEqual(self.call("alex")["assignments"], [])

    def test_private_deadline(self):
        task = self.assign()
        self.assertEqual(task.pop("deadlines"), {"alex": "", "sam": ""})
        form = dict(assignmentId=task["id"], student="alex", due="2027-01-10T00:00:00Z")
        self.call("sam", "deadlines", form, 403)
        self.call("teacher", "deadlines", form)
        self.assertEqual(self.call("teacher")["assignments"][0]["deadlines"], {"alex": form["due"], "sam": ""})
        self.assertEqual(self.call("alex")["assignments"][0], dict(task, due=form["due"]))
        self.assertEqual(self.call("sam")["assignments"][0], task)
        self.call("teacher", "deadlines", dict(form, due=""))
        self.assertEqual(self.call("alex")["assignments"][0], task)

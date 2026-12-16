import hashlib
import json
from pathlib import Path
import tempfile
import unittest
import uuid

from classroom.store import Store, StoreError


def lesson():
    return {
        "id": "org.hallpass.demo.binary",
        "title": "Binary nibble",
        "body": "Read each bit from left to right.",
        "task": "Correct the place-value calculation.",
        "starter": "def nibble_value(bits):\n    return 0",
        "version": hashlib.sha256(b"bundled-lesson").hexdigest(),
    }


class StoreTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = Path(self.tmp.name) / "classroom.db"
        self.store = Store(self.path)

    def tearDown(self):
        self.store.close()
        self.tmp.cleanup()

    def create_assignment(self, due=""):
        return self.store.create("teacher", lesson(), "Explain the correction clearly.", due)

    def submit(self, student="alex", assignment=None, work="corrected work", previous=""):
        assignment = assignment or self.create_assignment()
        return self.store.submit(student, assignment["id"], str(uuid.uuid4()), work, previous)

    def assert_error(self, status, func, *args):
        with self.assertRaises(StoreError) as raised:
            func(*args)
        self.assertEqual(status, raised.exception.status)
        self.assertIsInstance(raised.exception.status, int)
        self.assertTrue(str(raised.exception))
        return raised.exception

    def test_create_pins_lesson_snapshot_and_orders_newest_first(self):
        first_lesson = lesson()
        first = self.store.create("teacher", first_lesson, "First criterion", "")
        first_lesson["title"] = "mutated after creation"
        second = self.store.create(
            "teacher", lesson(), "Second criterion", "2027-01-02T03:04:05+00:00"
        )

        self.assertNotEqual(first["id"], second["id"])
        self.assertEqual(first["attempts"], [])
        self.assertEqual(
            set(first), {"id", "lesson", "criterion", "due", "attempts", "deadlines"}
        )
        self.assertEqual(
            set(first["lesson"]), {"id", "title", "body", "task", "starter", "version"}
        )

        listed = self.store.list_assignments("teacher")
        self.assertEqual([item["id"] for item in listed], [second["id"], first["id"]])
        self.assertEqual(
            set(listed[0]), {"id", "lesson", "criterion", "due", "attempts", "deadlines"}
        )
        self.assertEqual(listed[0]["due"], "2027-01-02T03:04:05Z")
        self.assertEqual(listed[1]["lesson"], lesson())
        json.dumps(listed)

    def test_create_validates_membership_role_lesson_criterion_and_due(self):
        for actor in ("alex", "sam", "guest", "mallory"):
            self.assert_error(403, self.store.create, actor, lesson(), "criterion", "")
        self.assert_error(400, self.store.create, "teacher", lesson(), "", "")

        missing = lesson()
        del missing["task"]
        self.assert_error(400, self.store.create, "teacher", missing, "criterion", "")
        extra = dict(lesson(), answer="spoiler")
        self.assert_error(400, self.store.create, "teacher", extra, "criterion", "")
        wrong_type = dict(lesson(), starter=None)
        self.assert_error(400, self.store.create, "teacher", wrong_type, "criterion", "")

        assignment = self.create_assignment()
        self.assert_error(
            400, self.store.create, "teacher", lesson(), "criterion", "not-a-date"
        )
        self.assert_error(
            400, self.store.create, "teacher", lesson(), "criterion", "2027-01-02T03:04:05"
        )
        self.assert_error(
            400,
            self.store.create,
            "teacher",
            lesson(),
            "criterion",
            "2027-01-02T03:04:05+02:00",
        )
        self.assertEqual(assignment["due"], "")

    def test_submit_validation_digest_and_late_acceptance(self):
        assignment = self.create_assignment(due="2000-01-01T00:00:00Z")
        blank_id = str(uuid.uuid4())
        self.assert_error(400, self.store.submit, "alex", assignment["id"], blank_id, "", "")
        self.assert_error(400, self.store.submit, "alex", assignment["id"], blank_id, "   ", "")
        self.assert_error(
            400, self.store.submit, "alex", assignment["id"], blank_id, "x" * 32_001, ""
        )
        self.assert_error(
            400,
            self.store.submit,
            "alex",
            assignment["id"],
            blank_id,
            lesson()["starter"],
            "",
        )
        self.assert_error(
            400, self.store.submit, "alex", assignment["id"], "not-a-uuid", "valid work", ""
        )
        self.assert_error(
            404, self.store.submit, "alex", "missing", str(uuid.uuid4()), "valid work", ""
        )
        self.assert_error(
            403, self.store.submit, "teacher", assignment["id"], str(uuid.uuid4()), "valid work", ""
        )
        self.assert_error(
            403, self.store.submit, "guest", assignment["id"], str(uuid.uuid4()), "valid work", ""
        )

        work = "x" * 32_000
        attempt_id = str(uuid.uuid4())
        attempt = self.store.submit("alex", assignment["id"], attempt_id, work, "")
        self.assertEqual(
            set(attempt),
            {"id", "student", "work", "received", "digest", "feedback", "previous"},
        )
        self.assertEqual(attempt["id"], attempt_id)
        self.assertEqual(attempt["student"], "alex")
        self.assertEqual(attempt["digest"], hashlib.sha256(work.encode("utf-8")).hexdigest())
        self.assertEqual(attempt["feedback"], "")
        self.assertEqual(attempt["previous"], "")
        self.assertTrue(attempt["received"].endswith("Z"))
        json.dumps(attempt)

    def test_students_see_only_their_own_attempts_and_no_extra_profile_data(self):
        assignment = self.create_assignment()
        alex_attempt = self.submit("alex", assignment, "alex work")
        sam_attempt = self.submit("sam", assignment, "sam work")

        teacher_attempts = self.store.list_assignments("teacher")[0]["attempts"]
        self.assertEqual(
            [item["id"] for item in teacher_attempts], [alex_attempt["id"], sam_attempt["id"]]
        )
        self.assertEqual(
            [item["student"] for item in teacher_attempts], ["alex", "sam"]
        )

        alex_attempts = self.store.list_assignments("alex")[0]["attempts"]
        sam_attempts = self.store.list_assignments("sam")[0]["attempts"]
        self.assertEqual([item["student"] for item in alex_attempts], ["alex"])
        self.assertEqual([item["work"] for item in alex_attempts], ["alex work"])
        self.assertEqual([item["student"] for item in sam_attempts], ["sam"])
        self.assertEqual([item["work"] for item in sam_attempts], ["sam work"])
        for attempt in teacher_attempts + alex_attempts + sam_attempts:
            self.assertEqual(
                set(attempt),
                {"id", "student", "work", "received", "digest", "feedback", "previous"},
            )
        self.assert_error(403, self.store.list_assignments, "guest")

    def test_identical_retry_returns_original_even_after_review_and_conflicts(self):
        assignment = self.create_assignment()
        attempt_id = str(uuid.uuid4())
        original = self.store.submit("alex", assignment["id"], attempt_id, "first work", "")
        retry = self.store.submit("alex", assignment["id"], attempt_id, "first work", "")
        self.assertEqual(retry, original)
        self.assertEqual(len(self.store.list_assignments("teacher")[0]["attempts"]), 1)

        self.store.review("teacher", assignment["id"], attempt_id, "Please tighten the explanation.")
        after_review = self.store.submit("alex", assignment["id"], attempt_id, "first work", "")
        self.assertEqual(after_review["feedback"], "Please tighten the explanation.")
        self.assertEqual(after_review["received"], original["received"])
        self.assertEqual(len(self.store.list_assignments("teacher")[0]["attempts"]), 1)

        self.assert_error(
            409, self.store.submit, "alex", assignment["id"], attempt_id, "changed work", ""
        )
        self.assert_error(
            409, self.store.submit, "sam", assignment["id"], attempt_id, "first work", ""
        )
        other_assignment = self.create_assignment()
        self.assert_error(
            409, self.store.submit, "alex", other_assignment["id"], attempt_id, "first work", ""
        )

    def test_revision_requires_feedback_and_latest_attempt(self):
        assignment = self.create_assignment()
        first = self.submit("alex", assignment, "first work")

        self.assert_error(
            409,
            self.store.submit,
            "alex",
            assignment["id"],
            str(uuid.uuid4()),
            "revision work",
            first["id"],
        )
        self.store.review("teacher", assignment["id"], first["id"], "Revise the weighting.")
        self.assert_error(
            409,
            self.store.submit,
            "alex",
            assignment["id"],
            str(uuid.uuid4()),
            "revision work",
            "",
        )
        self.assert_error(
            409,
            self.store.submit,
            "alex",
            assignment["id"],
            str(uuid.uuid4()),
            "revision work",
            str(uuid.uuid4()),
        )

        revision = self.store.submit(
            "alex", assignment["id"], str(uuid.uuid4()), "revision work", first["id"]
        )
        self.assertEqual(revision["previous"], first["id"])

        self.assert_error(
            409,
            self.store.submit,
            "alex",
            assignment["id"],
            str(uuid.uuid4()),
            "third work",
            first["id"],
        )
        self.assert_error(
            409,
            self.store.submit,
            "alex",
            assignment["id"],
            str(uuid.uuid4()),
            "third work",
            revision["id"],
        )
        self.store.review("teacher", assignment["id"], revision["id"], "Ready for one more pass.")
        third = self.store.submit(
            "alex", assignment["id"], str(uuid.uuid4()), "third work", revision["id"]
        )
        self.assertEqual(third["previous"], revision["id"])

        attempts = self.store.list_assignments("alex")[0]["attempts"]
        self.assertEqual(
            [item["id"] for item in attempts], [first["id"], revision["id"], third["id"]]
        )
        self.assertEqual(
            [item["previous"] for item in attempts], ["", first["id"], revision["id"]]
        )

    def test_revision_cannot_use_another_students_attempt(self):
        assignment = self.create_assignment()
        alex_attempt = self.submit("alex", assignment, "alex work")
        self.store.review("teacher", assignment["id"], alex_attempt["id"], "Revise this.")
        self.assert_error(
            409,
            self.store.submit,
            "sam",
            assignment["id"],
            str(uuid.uuid4()),
            "sam work",
            alex_attempt["id"],
        )

    def test_review_validation_immutability_and_identical_retry(self):
        assignment = self.create_assignment()
        attempt = self.submit("alex", assignment, "student work")

        self.assert_error(
            403, self.store.review, "alex", assignment["id"], attempt["id"], "feedback"
        )
        self.assert_error(
            403, self.store.review, "guest", assignment["id"], attempt["id"], "feedback"
        )
        self.assert_error(
            400, self.store.review, "teacher", assignment["id"], attempt["id"], ""
        )
        self.assert_error(
            400, self.store.review, "teacher", assignment["id"], attempt["id"], "   "
        )
        self.assert_error(
            400, self.store.review, "teacher", assignment["id"], attempt["id"], "x" * 4_001
        )
        self.assert_error(
            404, self.store.review, "teacher", assignment["id"], str(uuid.uuid4()), "feedback"
        )
        self.assert_error(
            404, self.store.review, "teacher", "missing", attempt["id"], "feedback"
        )

        feedback = "x" * 4_000
        reviewed = self.store.review("teacher", assignment["id"], attempt["id"], feedback)
        self.assertEqual(reviewed["feedback"], feedback)
        retry = self.store.review("teacher", assignment["id"], attempt["id"], feedback)
        self.assertEqual(retry, reviewed)
        self.assert_error(
            409, self.store.review, "teacher", assignment["id"], attempt["id"], "different"
        )
        self.assertEqual(
            self.store.list_assignments("teacher")[0]["attempts"][0]["feedback"], feedback
        )
        json.dumps(reviewed)

    def test_reopening_same_database_is_idempotent_and_preserves_records(self):
        assignment = self.create_assignment()
        attempt = self.submit("alex", assignment, "persistent work")

        other = Store(self.path)
        try:
            listed = other.list_assignments("teacher")
            self.assertEqual(len(listed), 1)
            self.assertEqual(listed[0]["id"], assignment["id"])
            self.assertEqual(listed[0]["attempts"][0]["id"], attempt["id"])
        finally:
            other.close()


if __name__ == "__main__":
    unittest.main()

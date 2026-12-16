# Try a classroom handoff

This local rehearsal lets one person play the teacher and two learners in separate tabs. Use fictional work only. The demo runs from a source checkout with Python 3.9 or later.

```sh
python3 -B -m classroom.server
```

Open each link printed in the terminal in its own tab. The links give access to that role until the server stops. Keep them private. Use the same browser and port to revisit a local draft. If you restart the server, open the new links.

1. **Teacher** — Choose “Arithmetic as a Model of Change” in General Education. Set the criterion to “Show the pump calculation and the refill in one equation.” Add a due date if helpful. Under **Class progress and private dates**, you can adjust one learner’s deadline or clear the field to restore the class date.
2. **Alex** — Refresh the assignment list. Read the criterion, type a response and preview it before sending. Check the receipt. It confirms delivery only.
3. **Sam** — Check the same assignment. Alex’s work and feedback are private to Alex and the teacher.
4. **Teacher** — Refresh, read Alex’s exact response and return a specific suggestion. For example, “Show how the pumping time changes the total.”
5. **Alex** — Refresh and make a revision. The original version keeps its receipt and feedback. The revision gets a new receipt. Use **Compare with previous version** to see both responses and the earlier feedback.

## What persists

The default database is `.build/classroom/demo.sqlite3`. It holds the fictional roster, frozen task text and starter, criteria, deadlines, submitted versions and feedback. For a fresh rehearsal use a separate path, for example `--db .build/classroom/second.sqlite3`. Stop with Control-C. To erase the rehearsal, delete its database after stopping and clear site data for the local origin in the browser. A restart rotates the role links and preserves the database.

The server binds to 127.0.0.1 only. It never opens the desktop profile, fetches a playlist, imports local practice marks or executes submitted code. The browser sends a work sample only through the hand-in flow. The assignment freezes the published reading, question and starter with a content digest. Learners may consult the public solutions elsewhere. Only tasks suitable for a text response are listed, and the teacher should preview any task that relies on diagrams or a coding environment.

Late work remains reviewable. The server uses its own receipt time and accepts an identical retry under the same submission ID. Replacing the work under that ID fails. A revision must point to the learner’s latest returned version. Neither a receipt nor a teacher comment changes XP or issues a certificate.

## Scope and checks

This is a repository-only pilot. Keep it off public networks. A role link is a temporary local capability. There is no identity verification, production sign-in, district roster, device isolation, grade authority or retention policy. A person using the same browser profile can inspect local storage. The static website and packaged desktop app remain independent.

```sh
python3 -B -m unittest discover -s classroom -t .
```

For the full handoff in Chrome with Playwright installed, run `node scripts/test-classroom.cjs`. It uses a temporary database and simulates a lost reply.

See the [academic roadmap](../docs/ACADEMIC-EXPERIENCE.md) for the next pilot decisions.

# Try a classroom handoff

Start with the [water tank demonstration](https://hallpasslabs.com/teachers) on the public Teachers page. Ask which number repeats and which appears only once. Show the two teacher comments and compare how Alex revises the answer. No learner sign-in or student records are needed for this demonstration.

For a private rehearsal, one person plays the teacher and two learners in separate tabs on one computer. **Use fictional work only.** Keep role links and the terminal off the projector. There are no student invitation links or hosted classes.

## Prepare the computer

Use a separate browser profile and a Hall Pass source checkout with Python 3.9 or later. On a fresh checkout, fetch the pinned lessons once with Git and an internet connection.

```sh
python3 -B scripts/marketplace.py setup
```

If the checkout already has a populated `marketplace/packages` folder, skip setup. Then run this from the project root. The local server and lessons can run without internet.

```sh
python3 -B -m classroom.server
```

Open each link printed in the terminal in its own tab. The links give access to that role until the server stops. Keep them private. Use the same browser and port to revisit a local draft. If you restart the server, open the new links.

## Practice a handoff

1. In **Teacher**, choose **Try the water tank example**. Read the question, inspect the original practice task and check **What to include**. Edit the directions if needed. Choose **Create assignment**. Under **Class progress and private dates** adjust one deadline or clear the field to restore the class date.
2. In **Alex**, choose **Refresh**. The only assignment opens directly. Try an incomplete first draft of `900`, choose **Preview response**, then **Send to teacher**. Check the receipt. It confirms delivery only.
3. Open **Sam** to check the same assignment. Alex’s work and feedback should be absent from Sam’s view.
4. In **Teacher**, choose **Refresh**, then **Review next response**. Return one question Alex can act on, such as “What does the pump remove in 12 minutes?”
5. In **Alex**, refresh and send `1280 − (45 × 12) + 160 = 900 L`. Choose **Compare with previous version** to see the earlier response and feedback beside the revision.

For another lesson, narrow by course or search by title. Open the preview and check whether the reading and starter make sense in a text-only environment. The classroom shows the original practice directions for reference. The teacher decides what to send. Learners cannot run code here. The pilot accepts one bundled task per assignment. [Author and import a module](../docs/AUTHORING.md) separately in the desktop app.

## If the rehearsal stops responding

Keep the tab open. Check that the local server is running and choose **Refresh**. **Saved here** means this browser has a draft. If you see **Unsaved**, copy your changes before refreshing or leaving. **Waiting for a receipt** means the teacher may already have the response. Keep the tab open for automatic retries or choose **Retry now**. Both resend the same copy with the same ID. **Restore to draft** stops retries here and cannot recall work that already arrived. Check for a receipt before sending anything new.

If the role link expires, this tab pauses retries. Copy unsaved edits before leaving the tab. Open the current link for the same role in the same browser profile at the same port with the same database. The classroom checks existing receipts before retrying a waiting response. Check existing assignments before creating another copy.

## What persists

The default database is `.build/classroom/demo.sqlite3`. It holds the fictional roster, frozen task text and starter, criteria, deadlines, submitted versions and feedback. For a fresh rehearsal use a separate path, for example `--db .build/classroom/second.sqlite3`. Stop with Control-C. To erase the rehearsal, delete its database after stopping and clear site data for the local origin in the browser. A restart rotates the role links and preserves the database.

The server binds to 127.0.0.1 only. It never opens the desktop profile, fetches a playlist, imports local practice marks or executes submitted code. The browser sends a work sample only through the hand-in flow. The assignment freezes the published reading, question and starter with a content digest. Learners may consult the public solutions elsewhere. The list filters by exercise type and excludes file-based labs. A teacher still needs to check suitability.

Late work remains reviewable. The server uses its own receipt time and accepts an identical retry under the same submission ID. Replacing the work under that ID fails. A revision must point to the learner’s latest returned version. Neither a receipt nor a teacher comment changes XP or issues a certificate.

## Scope and checks

This is a repository-only pilot. Keep it off public networks. A role link is a temporary local capability. There is no identity verification, production sign-in, district roster, device isolation, grade authority or retention policy. A person using the same browser profile can inspect local storage. The static website and packaged desktop app remain independent.

```sh
python3 -B -m unittest discover -s classroom -t .
```

For the full handoff in Chrome with Playwright installed, run `node scripts/test-classroom.cjs`. It uses a temporary database, checks keyboard focus and doubled text, and simulates a failed preview and a lost reply. Set `HALL_PASS_CLASSROOM_CAPTURES` to an output directory to record the screens.

See the [academic roadmap](../docs/ACADEMIC-EXPERIENCE.md) for the next pilot decisions.

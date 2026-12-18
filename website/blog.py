"""Publish the journal as ordinary, directly linkable pages alongside the public site."""
from html import escape
from pathlib import Path
import sys

out = Path(sys.argv[1])
repo = 'https://github.com/SYMBaiEX/hall-pass/blob/main'
posts = [
    ('signals', 'What a wrong answer can tell you', '/films/ask-wisp.jpg',
     'Wisp asks how many degrees make a full turn. A 72° gap remains between the petals.',
     'A Python loop draws 24 circles, but the flower won’t close. Follow Wisp’s hint and see what the gap tells you.',
     f"""<p>Open the <a href="/sample-lesson">Python drawing lesson</a>. The pen turns 12 degrees after each circle. What will the picture look like after 24 circles?</p>
     <p>Before you draw, sketch where you expect the last circle to land. Then compare your sketch to the output. Look for the gap where the pen stopped short of a full turn.</p>
     <h2>Choose an informative mistake</h2>
     <p>Keep the angle at 12 degrees and add one circle. The gap shrinks by exactly 12 degrees. You now have a rule you can test with any loop length.</p>
     <p>The original loop turned through 288 degrees, leaving 72 degrees to go. Six more turns will close the gap. What could you change if you had to keep the original 24 circles?</p>
     <h2>Bring the habit into a lesson</h2>
     <p>In the Mac app, open a programming exercise and compare Expected with Actual. Find the first place they disagree. Before changing your code, write a sentence in My notes explaining which single change you think will move the result closer.</p>
     <p>Keep one failed attempt and its prediction. Tomorrow, cover the result and try to explain it from the code alone. The <a href="https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/curriculum/STUDY.md">study guide</a> has a first-hour routine you can use for this.</p>""",
     '<a href="/sample-lesson">Try the free Python lesson</a> and see if you can close the flower in 24 turns.'),
    ('offline', 'What travels with an offline lesson?', '/showcase/code.png',
     'A Python exercise and its editor side by side in Hall Pass for Mac.',
     'The train loses Wi-Fi halfway through your lesson. Here’s how your Mac still runs your code and saves your work.',
     f"""<p><a href="https://github.com/SYMBaiEX/hall-pass/releases/latest/download/Hall-Pass-macOS-arm64.dmg">Download Hall Pass for Apple silicon</a>, open the DMG and drag Hall Pass to Applications. Eject the disk and launch the app from Applications. Install Full-Stack Development in Marketplace. Turn off Wi-Fi, open a Python lesson, change a line and run it. Then close Hall Pass and open it again. Three quite different things have to work for that short session to feel ordinary.</p>
     <h2>The lesson has to be there</h2>
     <p>Each path installs as a single package with its own lessons, exercises and artwork. Open the <a href="{repo}/scripts/package.sh">packaging script</a> and look for the archive digest and the Marketplace solution checks. A release build verifies the Python archive and runs the supplied answers against the packaged app.</p>
     <h2>The exercise needs a runtime</h2>
     <p>A Python example in a document is just text. For a learner to try a different expression and see its output, a Python interpreter has to run somewhere. The Mac edition ships one with the app. You can inspect the <a href="{repo}/src/grade/runner.rs">runner</a> to see how Hall Pass starts a local process.</p>
     <h2>Your next session needs a starting point</h2>
     <p>On your Mac, progress and drafts live under <code>~/Library/Application Support/Hall Pass</code>. Back up that folder before moving to a new computer. Starting with Hall Pass 0.1.18, you can sync compatible drafts and passed exercises when you reconnect. Use the same account and sign-in method on your Mac and <a href="/sign-in">in your browser</a>. Choose <strong>Stay local</strong> if you want to keep your work on this Mac.</p>
     <p>When you reconnect, try a community module. Bringing in a new course and running one you already have are separate operations. That distinction is why you can keep working on a train.</p>""",
     'When you’re back online, choose <strong>Sync now</strong> in Hall Pass Cloud on your Mac. <a href="/sync">See how to continue in your browser</a>.'),
    ('field-notes', 'Turn a field observation into a lesson', '/showcase/market.png',
     'The Mac Marketplace shows the Field Notes course and a New module button.',
     'Three buses pull up at the same stop. Use their arrival times to write a lesson a friend can try offline.',
     f"""<p>Pick a familiar place, such as a bus stop. Write down three arrival times, leaving out any information about passengers. For a practice run, use 8:02, 8:12 and 8:27.</p>
     <h2>Start with the question</h2>
     <p>“What is the longest gap between buses?” has a checkable answer. “Does this route usually run late?” needs more evidence, including a schedule. Putting the two questions side by side makes the limits of the data visible.</p>
     <p>In the Mac marketplace, install Field Notes to see how a small community course fits into the library. Choose New module to create a starter. Keep the first version short enough that someone else can finish it over coffee.</p>
     <h2>Write feedback for a plausible answer</h2>
     <p>A learner who says 25 minutes has calculated the whole observation window. Ask them to draw two intervals, one between each pair of consecutive arrivals. The gaps are ten and fifteen minutes. That hint points directly to the difference between elapsed time and the longest gap.</p>
     <h2>Try it with another person</h2>
     <p>Share the JSON package and ask a friend to use Import module. Watch where they pause. If they need you to explain the table, fix the table before adding another exercise. The <a href="{repo}/templates/starter.json">starter file</a> and <a href="https://github.com/SYMBaiEX/hall-pass-marketplace/blob/main/CONTRIBUTING.md">contribution guide</a> show how to prepare a module for others.</p>""",
     'What have you noticed on your own route? <a href="/create-course">Build a course</a> around that question.')
]

template = Path(__file__).with_name('page.html').read_text(encoding='utf-8')


def publish(path, title, description, body):
    html = template.format(title=escape(title), description=escape(description), slug=path,
                           body_attrs=' class="journal"', content=body)
    (out / (path + '.html')).write_text(html, encoding='utf-8')


(out / 'blog').mkdir()
links = []
for i, (slug, title, picture, alt, summary, body, action) in enumerate(posts):
    cover = 'field' if slug == 'field-notes' else slug
    links.append(f"""<a href="/blog/{slug}">
        <img src="/orbit/{cover}.webp" alt="">
        <div><h2>{escape(title)}</h2><p>{escape(summary)}</p></div>
        <span aria-hidden="true">→</span>
    </a>""")
    next_slug, next_title = posts[(i + 1) % len(posts)][:2]
    publish('blog/' + slug, title, summary, f"""<article>
        <h1>{escape(title)}</h1>
        <p>{escape(summary)}</p>
        <img src="{picture}" alt="{escape(alt)}">
        {body}
        <p>{action}</p>
        <aside>Read next<br><a href="/blog/{next_slug}">{escape(next_title)} →</a></aside>
    </article>""")

intro = 'A lesson can start with a gap in a drawing, a train ride without Wi-Fi or the wait between two buses.'
publish('blog', 'Field notes', intro, f"""<h1>Field <em>notes</em></h1>
    <p>{intro}</p>
    <div class="notes-list">{''.join(links)}</div>""")

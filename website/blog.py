"""Publish the journal as ordinary, directly linkable pages alongside the public site."""
from pathlib import Path
import sys

out = Path(sys.argv[1])
repo = 'https://github.com/SYMBaiEX/hall-pass/blob/main'
posts = [
    ('signals', 'Practice', 'What a wrong answer can tell you', 'web-gpui',
     'A three-second radio signal is enough to test a surprisingly useful programming habit.',
     f"""<p>Imagine a transmitter that takes three seconds to send a signal. You have one minute before the moon slips out of range. How many signals fit?</p>
     <p>Start the <a href="/#demo">signal demo</a> with the default five. Before you press Run, write down the number you expect to see. Fifteen seconds is a useful answer even though the target is sixty. The transmitter is doing exactly what you told it to do.</p>
     <h2>Choose an informative mistake</h2>
     <p>Try six next. If the readout changes by three, you have evidence for a rule. Each extra signal adds three seconds. Going straight to the correct answer would have skipped that little experiment.</p>
     <p>Now put in 21. The readout says 63 seconds. One extra transmission accounts for the entire gap. You can explain both the mistake and the fix without touching the editor again.</p>
     <h2>Bring the habit into a lesson</h2>
     <p>In the Mac app, open a programming exercise and compare Expected with Actual. Find the first place they disagree. Before changing your code, write a sentence in My notes explaining which single change you think will move the result closer.</p>
     <p>Keep one failed attempt and its prediction. Tomorrow, cover the result and try to explain it from the code alone. The <a href="{repo}/curriculum/STUDY.md">study guide</a> has a first-hour routine you can use for this.</p>"""),
    ('offline', 'Engineering', 'What travels with an offline lesson?', 'awards',
     'Follow a Python exercise from the Mac app bundle to a local result and a saved draft.',
     f"""<p><a href="https://github.com/SYMBaiEX/hall-pass/releases/latest/download/Hall-Pass-macOS-arm64.dmg">Download Hall Pass for Apple silicon</a>, open the DMG and drag Hall Pass to Applications. Eject the disk and launch the app from Applications. Turn off Wi-Fi, open a Python lesson, change a line and run it. Then close Hall Pass and open it again. Three quite different things have to work for that short session to feel ordinary.</p>
     <h2>The lesson has to be there</h2>
     <p>The desktop bundle carries its library and artwork. Open the <a href="{repo}/scripts/package.sh">packaging script</a> and look for the archive digest and the built-in solution checks. A release build verifies the Python archive and runs the supplied answers against the packaged app.</p>
     <h2>The exercise needs a runtime</h2>
     <p>A Python example in a document is just text. For a learner to try a different expression and see its output, a Python interpreter has to run somewhere. The Mac edition ships one with the app. You can inspect the <a href="{repo}/src/grade/runner.rs">runner</a> to see how Hall Pass starts a local process.</p>
     <h2>Your next session needs a starting point</h2>
     <p>On your Mac, progress and drafts live under <code>~/Library/Application Support/Hall Pass</code>. Back up that folder before moving to a new computer. Starting with Hall Pass 0.1.18, you can sync compatible drafts and passed exercises when you reconnect. Use the same account and sign-in method on your Mac and <a href="/sign-in">in your browser</a>. Choose <strong>Stay local</strong> if you want to keep your work on this Mac.</p>
     <p>When you reconnect, try a community module. Bringing in a new course and running one you already have are separate operations. That distinction is why you can keep working on a train.</p>"""),
    ('field-notes', 'Course design', 'Turn a field observation into a lesson', 'market',
     'Use the course marketplace to build a short assignment another learner can open offline.',
     f"""<p>Pick a familiar place, such as a bus stop. Write down three arrival times, leaving out any information about passengers. For a practice run, use 8:02, 8:12 and 8:27.</p>
     <h2>Start with the question</h2>
     <p>“What is the longest gap between buses?” has a checkable answer. “Does this route usually run late?” needs more evidence, including a schedule. Putting the two questions side by side makes the limits of the data visible.</p>
     <p>In the Mac marketplace, install Field Notes to see how a small community course fits into the library. Choose New module to create a starter. Keep the first version short enough that someone else can finish it over coffee.</p>
     <h2>Write feedback for a plausible answer</h2>
     <p>A learner who says 25 minutes has calculated the whole observation window. Ask them to draw two intervals, one between each pair of consecutive arrivals. The gaps are ten and fifteen minutes. That hint points directly to the difference between elapsed time and the longest gap.</p>
     <h2>Try it with another person</h2>
     <p>Share the JSON package and ask a friend to use Import module. Watch where they pause. If they need you to explain the table, fix the table before adding another exercise. The <a href="{repo}/templates/starter.json">starter file</a> and <a href="{repo}/registry/CONTRIBUTING.md">contribution guide</a> show how to prepare a module for others.</p>""")
]

def publish(path, title, body):
    (out / (path + '.html')).write_text(f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} — Hall Pass Labs</title><link rel="canonical" href="https://hallpasslabs.com/{path}">
<link rel="icon" href="/media/AppIcon.svg"><link rel="stylesheet" href="/base.css"><link rel="stylesheet" href="/landing.css"><script src="/access.js" defer></script><link rel="stylesheet" href="/site.css"></head>
<body class="journal"><header class="topbar">
      <a href="/" class="mast"><img src="/media/HallPass.svg" width="35" height="35" alt="">Hall Pass</a>
      <nav aria-label="Main"><a href="/#practice">Workspace</a><a href="/desktop">Mac app</a><a href="/pricing">Pricing</a><a href="/blog">Field notes</a></nav>
      <a class="signin-link" href="/sign-in">Sign in <span aria-hidden="true">↗</span></a>
    </header>
<main>{body}</main><footer class="endbar"><a class="mast" href="/"><img src="/media/HallPass.svg" width="30" height="30" alt="">Hall Pass</a><nav><a href="/#demo">Try the demo</a><a href="/desktop">Mac app</a><a href="/blog">Field notes</a><a href="/pricing">Pricing</a><a href="/privacy">Privacy</a></nav></footer></body></html>""", encoding='utf-8')

(out/'blog').mkdir()
links = ''
for i,(slug, category, title, picture, summary, body) in enumerate(posts):
    links += f'<a href="/blog/{slug}"><img src="/orbit/{slug.replace("field-notes","field")}.webp" alt=""/><div><h2>{title}</h2><p>{summary}</p></div><span>↗</span></a>'
    following = posts[(i+1)%len(posts)]
    publish('blog/'+slug, title, f'<article><h1>{title}</h1><p>{summary}</p><img src="/showcase/{picture}.png" alt="Hall Pass {picture.replace("-", " ")}">{body}<aside>Read next<br><a href="/blog/{following[0]}">{following[2]} →</a></aside></article>')
publish('blog','Field notes',f'<h1>Field <em>notes</em></h1><p>Lessons from building and using Hall Pass.</p><div class="notes-list">{links}</div>')

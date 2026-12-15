# Can a beginner finish a lesson independently?

**Recommendation.** Make the first mistake safe. Let a learner check an answer, understand what went wrong, get help and try again without losing their work. Keep the same learning goal across ages. Offer extra guidance by choice, without asking for a birth date.

## Evidence and limits

Baseline at `2f0b86f`. This is a walkthrough of committed [compact](screens/narrow-answer.png), [failed submission](screens/failed-submission.png) and [practice](screens/practice.png) captures, desktop Rust and the web implementation. The captures show particular states. Findings about the web come from source and generated data. Keyboard and assistive technology behavior, reading comprehension and success rates still need live observation. No children were studied and no accessibility conformance is claimed.

The desktop already offers reading controls, drafts, retry scheduling, keyboard shortcuts, examples and optional hints. The web pump exercise has labeled controls and a live numeric output. Preserve these when comparing alternatives.

## Ranked interventions

| Priority | What happens today and why it matters | Change to prototype and pass condition |
| --- | --- | --- |
| 1 · Protect work | In [Reset](../src/ui/actions.rs), writing gets a second confirmation. Code and other entries return immediately to the starter and [changed](../src/ui/mod.rs) saves the replacement. On the [web](../website/learn.js), the saved state records the last lesson and practiced IDs. Returning to a lesson can lose the response. | Extend the existing confirmation to changed code. Keep focus on Cancel by default. On web, warn before leaving changed work or offer an explicit device draft with a clear-delete action for shared computers. Test edit → reset → cancel → reopen. Content must survive exactly, including indentation. A deliberate clear must stay cleared. |
| 2 · Put the next step beside the mistake | The [compact task](screens/narrow-answer.png) presents Submit, Run, Reset and Solution. The explanation of recording credit continues below the visible area. In [lesson.rs](../src/ui/lesson.rs), a failed submission adds the hint, while an unsuccessful Run can leave the learner comparing unfamiliar values. The [full-width example](screens/failed-submission.png) puts Get a hint across the split. | Compare the current controls with **Check answer** for short responses, **Run code** for code, and **Submit for credit** as a distinct action. Give failed checks an adjacent **Show hint** and **Edit answer**. Keep Solution available in a separate disclosure. Confirm the first check changes neither credit nor review history and the first valid submission awards credit once. Preserve direct submission for confident users. |
| 3 · Make correction operable without a mouse | [Shared buttons](../src/ui/components.rs) have roles, names and focus rings. Explicit Enter and Space handling there is limited to music. [Workspace shortcuts](../src/ui/mod.rs) exist. The [lesson report](../src/ui/lesson.rs) has no explicit live status equivalent to the [web result](../website/learn.js). Framework defaults could supply some behavior. | Test Tab, Shift-Tab, Enter and Space before adding handlers. Require exactly one activation per press, no accidental submit in multiline text, one spoken result with the next action, reachable comparison details, and return to the same answer after a hint. Verify with VoiceOver and keyboard separately. |
| 4 · Keep practice connected to the lesson | The [practice capture](screens/practice.png) has General Education selected in the sidebar but starts with Blockchain Foundations in a 919-item list. [Queue ordering](../src/practice.rs) prioritizes due items then preserves input order for ties. [Practice filters](../src/ui/library.rs) offer browsing without explaining which task to start. | Above the unchanged searchable list, recommend one due item with a reason, then an unfinished task in the active course, then that course’s first incomplete lesson. Respect explicit filters. With no history in General Education the first offer should be arithmetic. With an overdue task it should explain why that task returned. Back must preserve search and page. |
| 5 · Distinguish practice from assessment | [Web checking](../website/learn.js) compares exact strings. The introduction uses a worked pump model with different quantities from the practice question. Entering 900 L instead of 900 gets advice about multiplication despite correct arithmetic. Self-review allows the unchanged starter to reach Mark as practiced. | Label the model **Example with smaller numbers**. For explicitly numeric tasks detect a correct number with extra units and explain the requested format before offering conceptual help. Retain exact checks where representation matters. Distinguish viewed, attempted, self-reviewed and checked in progress displays. Never infer verified achievement from browser storage. |
| 6 · Provide a readable alternative | [Desktop prose](../src/ui/lesson.rs) recognizes formula and diagram fences. [Browser prose](../website/learn.js) emits a preformatted block. A learner can encounter diagram source instead of the relationship it illustrates. The [compact layout](../website/learn.css) places the entire article before the task. | Offer a text description or accessible table alongside each visual, keep source optional, and provide a task jump and return link. Test at 320 CSS pixels and 200% zoom with keyboard and a screen reader. Require equivalent information and no whole-page horizontal scrolling. |

## Reproducible checks

I compared each bundled exercise with the browser dispatch rules. **550 of 919** use a direct answer check (270 multiple choice, 201 short answers, 79 sequences). All 270 pick solutions matched options and all 79 order solutions matched the option multiset. **369** use self-review. Of those, **315** supply nonempty starter text that satisfies a required textarea without typing. Of the 201 short answers, 147 have digit-only solutions. Use that count to identify candidates for format feedback. Preserve exact matching for codes and leading zeroes.

Run from the checkout root with Python 3 against [the files used to build the site](../website/generate.py).

```python
from collections import Counter
from pathlib import Path
import json, re

lessons = [lesson for file in Path("modules").glob("*.json")
           for course in json.loads(file.read_text())["courses"]
           for chapter in course["chapters"] for lesson in chapter["lessons"]]
items = [lesson["exercise"] for lesson in lessons]
review = [e for e in items if e["kind"] not in {"pick", "order", "answer"}]
print(Counter(e["kind"] for e in items))
print(len(review), sum(bool(e.get("starter", "").strip()) for e in review))
print(sum(e["kind"] == "answer" and e["solution"].isdigit() for e in items))
assert all(e["solution"] in e["options"] for e in items if e["kind"] == "pick")
assert all(sorted(e["solution"].split("~")) == sorted(e["options"])
           for e in items if e["kind"] == "order")
print([l["id"] for l in lessons if re.search(r"^`{3}(?:tex|latex|math|mermaid)", l["body"], re.M)])
```

## Pilot before changing defaults

Use synthetic profiles for the first pass. On desktop try the compact exercise and a wide split editor with ordinary and larger text, Default, Blue and high contrast. On the web try a narrow phone and a laptop, including a browser with storage disabled. Use the existing arithmetic and code tasks, without adding coursework.

1. Start on a fresh profile. Ask the learner to find a first task, explain the goal and identify what records progress.
2. Try a wrong answer, then a correct answer with extra units. Ask the learner to get help, correct it and tell which attempt counted.
3. Edit starter code, cancel a reset, navigate away and return. Recover the draft and resume the task through Practice.
4. Repeat without a pointer. Record where focus lands, whether the result is spoken once and whether the learner can describe the next step.

Compare current and proposed controls in opposite orders with equivalent existing tasks. Track independent completion, unintended submissions, lost edits, requests for help and time from a mistake to the next meaningful edit. Use adult novices first. For a younger cohort, arrange appropriate permission, assent and educator supervision. Use fictional profiles and record task outcomes without names, recordings or answer text. Analyze each group separately. Prefer the change only if independent recovery improves without more unintended submissions. Any lost work or keyboard dead end blocks rollout. Keep the choice of target age range and school assessment policy with the product owner.

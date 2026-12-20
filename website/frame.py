"""Compose the public pages at build time so links work without JavaScript."""
from pathlib import Path
import re
import sys
import json
from html import escape

public = Path(sys.argv[1])
repo = 'https://github.com/SYMBaiEX/hall-pass'
source = repo + '/blob/main'
menus = {
    'Learn': [
        ('desk', 'Study desk', '/study-desk', 'See a lesson in progress'),
        ('terminal', 'Try a free lesson', '/sample-lesson', 'Turn a circle into a flower'),
        ('layers', 'Learning paths', '/paths', 'Try a subject or find a course'),
        ('book', 'Study guide', '/study-guide', 'Plan your first hour'),
        ('class', 'For teachers', '/teachers', 'Review a sample answer'),
    ],
    'Resources': [
        ('book', 'Field notes', '/blog', 'Stories behind the lessons'),
        ('sync', 'Sync and backup', '/sync', 'Take your progress with you'),
        ('download', 'Installation', '/install', 'Set up your desktop'),
        ('code', 'Create a course', '/create-course', 'Teach a subject you know'),
        ('history', 'Release notes', '/releases', 'See what changed'),
        ('help', 'Common questions', '/faq', 'Accounts, pricing and updates'),
    ],
}
groups = {
    'Product': [('Study desk', '/study-desk'), ('Desktop app', '/desktop'), ('Sync and backup', '/sync'), ('Pricing', '/pricing'), ('Cloud plan', '/billing')],
    'Learn': [('Free lesson', '/sample-lesson'), ('Learning paths', '/paths'), ('Companions', '/companions'), ('Create a course', '/create-course'), ('For teachers', '/teachers')],
    'Resources': [('Field notes', '/blog'), ('Study guide', '/study-guide'), ('Desktop downloads', '/install'), ('FAQ', '/faq'), ('Get help', '/help')],
    'Open source': [('GitHub ↗', repo), ('Connect via MCP', '/connect-mcp'), ('Releases', '/releases'), ('Architecture ↗', source + '/docs/ARCHITECTURE.md')],
}


def menu_items(items, hints=True):
    links = []
    for glyph, label, url, hint in items:
        icon = f'<svg class="hp-icon" aria-hidden="true"><use href="#i-{glyph}"/></svg>'
        detail = f'<small>{hint}</small>' if hints else ''
        links.append(f'<a href="{url}">{icon}<span>{label}{detail}</span></a>')
    return ''.join(links)


def menu(title, items):
    links = menu_items(items)
    return f"""<div class="nav-set">
      <button aria-expanded="false" aria-controls="menu-{title}">{title}</button>
      <div class="drop" id="menu-{title}" hidden>{links}</div>
    </div>"""


def column(title, items):
    links = ''.join(f'<a href="{url}">{label}</a>' for label, url in items)
    return f'<nav aria-label="Footer {title}"><strong>{title}</strong>{links}</nav>'


# Give learners the same topic words they see in the film. Only public titles,
# editorial labels and aggregate counts appear in the public search index.
topics = {
    'ge02-physical-living-world': 'Biology',
    'ge06-seminar': 'Physics',
    'ge08-seminar': 'History',
    'ge09-seminar': 'Poetry and prose',
    'ge11-seminar': 'Music',
}


def course_row(course):
    label = 'Project' if course['project'] else 'Course'
    topic = topics.get(course['id'])
    title = escape(course['title'])
    if topic:
        title = f'<b>{topic}</b> · {title}'
    return f'<li><span>{title}</span><small>{label}</small></li>'


catalog = {p['slug']: p for p in json.loads(Path('.study/data/catalog.json').read_text())}
lesson_count = sum(len(h['lessons']) for p in catalog.values() for c in p['courses'] for h in c['chapters'])


def path_plates():
    motifs = {
        'web': ('full-stack', 'code-xml'), 'cs': ('computing', 'cpu'),
        'ai': ('ai', 'brain'), 'agentic-engineering': ('agents', 'bot'),
        'general': ('general', 'globe'), 'vibe-coding': ('vibe', 'wand-sparkles'),
        'chain': ('blockchain', 'blocks'), 'quantum': ('quantum', 'atom'),
    }
    for slug in catalog:
        motifs.setdefault(slug, ('market-' + slug, 'rainfall'))
    cards = []
    for slug, (anchor, motif) in motifs.items():
        path = catalog[slug]
        items = path['courses']
        projects = sum(bool(c['project']) for c in items)
        courses = len(items) - projects
        lessons = sum(len(ch['lessons']) for c in items for ch in c['chapters'])
        stats = ' · '.join(f'{n} {label}{"s" if n != 1 else ""}' for n, label in
                           [(courses, 'course'), (projects, 'project'), (lessons, 'lesson')])
        titles = ''.join(course_row(c) for c in items)
        # Many directory tags repeat course titles already rendered below.
        course_titles = {c['title'] for c in items}
        tags = [tag for tag in path['tags'] if tag not in course_titles]
        metadata = ' '.join([path['category'], path['description'], *tags])
        cards.append(f"""<details class="path-plate" id="{anchor}" name="path" data-slug="{escape(slug)}" data-search="{escape(metadata)}">
          <summary style="--glyph: url('/orbit/paths/{motif}.svg')">
            <img src="/orbit/paths/{motif}.svg" width="280" height="140" alt="">
            <strong>{escape(path['title'])}</strong><span>{stats}</span>
            <span class="path-start">Start with {escape(items[0]['title'])}</span>
            <svg class="hp-icon" aria-hidden="true"><use href="#arrow"/></svg>
          </summary>
          <div class="course-map">
            <ol tabindex="0" aria-label="{escape(path['title'])} course order">{titles}</ol>
            <div class="path-actions">
              <a class="path-desktop" href="/install?path={escape(slug)}">Study free on desktop</a>
              <a class="path-cloud" href="/curriculum?path={escape(slug)}">View in Hall Pass Cloud</a>
            </div>
          </div>
        </details>""")
    return ''.join(cards)


def film_transcript():
    # Ship one timed script as both native closed captions and readable text.
    srt = Path('../launch-film/Hall-Pass-Launch.en.srt').read_text().strip()
    vtt = re.sub(r'(\d\d:\d\d:\d\d),(\d{3})', r'\1.\2', srt)
    (public / 'films/learn-with-wisp.en.vtt').write_text('WEBVTT\n\n' + vtt + '\n')
    # Paragraphs follow the six scenes of the film. Keep the words in the SRT.
    paragraphs = []
    for cue in srt.split('\n\n'):
        number, _, *text = cue.splitlines()
        if number in {'1', '3', '7', '12', '16', '20'}:
            paragraphs.append([])
        paragraphs[-1].extend(text)
    return ''.join('<p>' + escape(' '.join(p)) + '</p>' for p in paragraphs)


def include(match):
    fragment = Path('components', match[1] + '.html').read_text()
    if match[1] == 'try-subject':
        # Keep shared questions reachable if the interactive script never loads.
        questions = []
        for item in json.loads(Path('../src/samples.json').read_text()):
            answer = item['correct']
            choices = ''.join(f'<li>{escape(label)}</li>' for label in item['choices'])
            questions.append(f"""<details id="try-{escape(item['topic'].lower())}">
              <summary>{escape(item['topic'])} · {escape(item['title'])}</summary>
              <p>{escape(item['prompt'])}</p><ul>{choices}</ul>
              <details><summary>Check your answer</summary>
                <p><strong>{escape(item['choices'][answer])}.</strong> {escape(item['replies'][answer])}</p>
              </details>
            </details>""")
        fragment = fragment.replace('<!-- starter-questions -->', ''.join(questions))
    if match[1] == 'subjects':
        fragment = fragment.replace('<!-- plates -->', path_plates())
    if match[1] == 'launch-film':
        fragment = fragment.replace('<!-- narration -->', film_transcript())
    return fragment


component_assets = {
    'demo': ('landing.css', 'orbit/drawing.css', 'orbit/drawing.js'),
    'films': ('landing.css', 'activities.js'),
    'guides': ('landing.css',),
    'installer': ('installer.css', 'installer.js'),
    'launch-film': ('orbit/film.js',),
    'practice': ('landing.css', 'activities.js'),
    'questions': (),
    'schools': ('landing.css', 'orbit/review.css', 'orbit/review.js'),
    'subjects': ('landing.css', 'orbit/paths.css', 'orbit/paths.js'),
    'try-subject': ('landing.css', 'orbit/try-subject.css', 'orbit/try-subject.js'),
}
component_pattern = re.compile(r'<!-- include:([a-z-]+) -->')


def assets(content):
    files = dict.fromkeys(name for key in component_pattern.findall(content)
                          for name in component_assets[key])
    if 'class="manual"' in content or 'data-switch=' in content:
        files['orbit/manual.css'] = files['orbit/manual.js'] = None
    return '\n'.join(f'<link rel="stylesheet" href="/{name}"/>' if name.endswith('.css')
                     else f'<script defer src="/{name}"></script>' for name in files
                     if f'"/{name}"' not in content)


# Only pages in a header dropdown get a directory. Nested articles belong
# to Field notes but the collection link is not the current article.
sections = {url: (title, label) for title, items in menus.items()
            for _, label, url, _ in items}


def reading_layout(content, title, label):
    links = menu_items(menus[title], hints=False)
    return (f'<div class="manual"><div class="directory">'
            f'<button type="button" aria-expanded="false" aria-controls="site-directory">'
            f'<svg class="hp-icon" aria-hidden="true"><use href="#i-layers"/></svg>'
            f'{title}<span>{label}</span></button>'
            f'<nav id="site-directory" aria-label="{title}"><strong>{title}</strong>{links}</nav></div>'
            f'<div class="document">{content}</div></div>')


def mark_current(markup, route, section):
    link = f'href="{route}"'
    markup = markup.replace(link, link + ' aria-current="page"')
    if section != route:
        parent = f'href="{section}"'
        markup = markup.replace(parent, parent + ' aria-current="location"')
    return markup


def share_tags(html, route):
    """Use each public page's own title and summary when its link is shared."""
    title = re.search(r'<title>(.*?)</title>', html)[1].replace('"', '&quot;')
    description = re.search(r'<meta\s+name="description"\s+content="([^"]*)"', html)
    if not description:
        return ''
    props = {
        'site_name': 'Hall Pass',
        'type': 'article' if route.startswith('/blog/') else 'website',
        'title': title,
        'description': description[1],
        'url': 'https://hallpasslabs.com' + route,
    }
    if 'property="og:image"' not in html:
        props.update({
            'image': 'https://hallpasslabs.com/films/learn-with-wisp.jpg',
            'image:alt': 'Wisp on a Hall Pass above Earth. What will you learn today?',
            'image:width': '1280',
            'image:height': '720',
        })
    return '\n'.join(f'<meta property="og:{key}" content="{value}"/>' for key, value in props.items())


template = Path('page.html').read_text()
for path in Path('pages').glob('*.html'):
    content = path.read_text()
    title = re.search(r'<h1>(.*?)</h1>', content, re.S)[1]
    lead = re.search(r'<p class="lead">(.*?)</p>', content, re.S)[1]
    description = ' '.join(re.sub('<[^>]+>', '', lead).split()).replace('"', '&quot;')
    if path.stem != 'companions':
        if path.stem in {'study-desk', 'study-guide', 'install', 'connect-mcp'}:
            art = 'dawn'
        elif path.stem in {'paths', 'teachers', 'create-course', 'help'}:
            art = 'daybreak'
        elif path.stem in {'sync', 'releases'}:
            art = 'earth'
        else:
            art = 'luna'
        content = re.sub(r'(<h1>.*?</p>)', rf'<div class="page-intro {art}">\1</div>', content, count=1, flags=re.S)
    output = public / path.name
    assert not output.exists(), output
    output.write_text(template.format(title=title, description=description, slug=path.stem,
                                      content=content, body_attrs=' class="companions-page"' if path.stem == 'companions' else ''))


frame = Path('frame.html').read_text()
header, footer = frame.replace('<!-- menus -->', ''.join(menu(*m) for m in menus.items())).replace(
    '<!-- columns -->', ''.join(column(*g) for g in groups.items())).split('<!-- content -->')
# Only switch between documents built with this public shell. Auth callbacks,
# signed-in workspaces and downloads still use normal browser navigation.
pages = {p: html for p in public.rglob('*.html') if '<!-- header -->' in (html := p.read_text())}
routes = {p: '/' + p.relative_to(public).with_suffix('').as_posix() for p in pages}
routes[public / 'index.html'] = '/'
shell = '<script defer src="/orbit/shell.js" data-routes="' + ' '.join(sorted(routes.values())) + '"></script>'
guide = Path('components/guides.html').read_text()
for page, html in pages.items():
    route = routes[page]
    section = '/blog' if route.startswith('/blog/') else route
    if section in sections:
        html, changed = re.subn(r'(<main\b[^>]*>)(.*?)(</main>)',
                                lambda m: m[1] + reading_layout(m[2], *sections[section]) + m[3],
                                html, count=1, flags=re.S)
        assert changed, route
        # Skip both the global header and the section directory.
        html = html.replace('class="hp-skip" href="#main"', 'class="hp-skip" href="#page-title"', 1)
        html = html.replace('<h1>', '<h1 id="page-title" tabindex="-1">', 1)
    extra = '<link rel="stylesheet" href="/orbit/font.css"/><link rel="stylesheet" href="/orbit/components.css"/>' + assets(html)
    if route in {'/', '/pricing', '/companions'}:
        extra += f'<link rel="stylesheet" href="/orbit/{route[1:] or "home"}.css"/>'
    if route == '/companions':
        extra += '<script defer src="/orbit/companions.js"></script>'
    extra += '<link rel="stylesheet" href="/orbit/chrome.css"/>'
    extra += share_tags(html, route)
    html = html.replace('<script ', shell + '\n<script ', 1).replace('</head>', extra + '</head>')
    html = component_pattern.sub(include, html)
    if 'id="guides"' not in html:
        html = html.replace('</main>', '<div hidden>' + guide + '</div></main>')
    assert '<!-- include:' not in html
    assert html.count('<!-- footer -->') == 1
    html = html.replace('<!-- header -->', header).replace('<!-- footer -->', footer)
    html = html.replace('<!-- lesson-count -->', str(lesson_count)).replace('<!-- path-count -->', str(len(catalog)))
    if route == '/install':
        starts = [{'slug': slug, 'title': item['title'], 'course': item['courses'][0]['title']}
                  for slug, item in catalog.items()]
        html = html.replace('<!-- path-starts -->', escape(json.dumps(starts, ensure_ascii=False)))
    page.write_text(mark_current(html, route, section))

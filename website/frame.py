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
        ('desk', 'Study desk', '/study-desk', 'Explore the editor'),
        ('terminal', 'Try a lesson', '/sample-lesson', 'Draw with a Python loop'),
        ('layers', 'Learning paths', '/paths', 'Explore the eight subjects'),
        ('book', 'Study guide', '/study-guide', 'Plan your first hour'),
        ('class', 'For teachers', '/teachers', 'Preview classroom review'),
    ],
    'Resources': [
        ('book', 'Field notes', '/blog', 'Read the journal'),
        ('sync', 'Sync and backup', '/sync', 'Move between Mac and web'),
        ('download', 'Installation', '/install', 'Set up your Mac'),
        ('code', 'Build a course', '/create-course', 'Share a community module'),
        ('history', 'Release notes', '/releases', 'See what changed'),
        ('help', 'Common questions', '/faq', 'Accounts, pricing and updates'),
    ],
}
groups = {
    'Product': [('Workspace', '/study-desk'), ('Mac app', '/desktop'), ('Sync and backup', '/sync'), ('Pricing', '/pricing')],
    'Study': [('Sample lesson', '/sample-lesson'), ('Learning paths', '/paths'), ('Companions', '/companions'), ('Classroom pilot', '/teachers')],
    'Resources': [('Field notes', '/blog'), ('Study guide', '/study-guide'), ('Install on Mac', '/install'), ('FAQ', '/faq'), ('Get help', '/help')],
    'Open source': [('GitHub ↗', repo), ('Releases', '/releases'), ('Architecture ↗', source + '/docs/ARCHITECTURE.md'), ('Write a module', '/create-course')],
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


# Only public titles and aggregate counts leave the catalog. Keep old fragment IDs linkable.
def path_plates():
    motifs = {
        'web': ('full-stack', 'code-xml'), 'cs': ('computing', 'cpu'),
        'ai': ('ai', 'brain'), 'agentic-engineering': ('agents', 'bot'),
        'general': ('general', 'globe'), 'vibe-coding': ('vibe', 'wand-sparkles'),
        'chain': ('blockchain', 'blocks'), 'quantum': ('quantum', 'atom'),
    }
    catalog = {p['slug']: p for p in json.loads(Path('../cloud/catalog.json').read_text())}
    cards = []
    for slug, (anchor, motif) in motifs.items():
        path = catalog[slug]
        items = path['courses']
        projects = sum(bool(c['project']) for c in items)
        courses = len(items) - projects
        lessons = sum(len(ch['lessons']) for c in items for ch in c['chapters'])
        stats = ' · '.join(f'{n} {label}{"s" if n != 1 else ""}' for n, label in
                           [(courses, 'course'), (projects, 'project'), (lessons, 'lesson')])
        titles = ''.join(f'<li><span>{escape(c["title"])}</span><small>{"Project" if c["project"] else "Course"}</small></li>' for c in items)
        cards.append(f"""<details class="path-plate" id="{anchor}" name="path">
          <summary>
            <img src="/orbit/paths/{motif}.svg" width="280" height="140" alt="">
            <strong>{escape(path['title'])}</strong><span>{stats}</span>
            <span class="path-start">Start with {escape(items[0]['title'])}</span>
            <svg class="hp-icon" aria-hidden="true"><use href="#arrow"/></svg>
          </summary>
          <div class="course-map">
            <ol tabindex="0" aria-label="{escape(path['title'])} course order">{titles}</ol>
            <a href="/sign-in">Open the study desk →</a>
          </div>
        </details>""")
    return ''.join(cards)


def include(match):
    fragment = Path('components', match[1] + '.html').read_text()
    if match[1] == 'subjects':
        fragment = fragment.replace('<!-- plates -->', path_plates())
    return fragment


component_assets = {
    'demo': ('landing.css', 'orbit/drawing.css', 'orbit/drawing.js'),
    'films': ('landing.css', 'activities.js'),
    'guides': ('landing.css',),
    'installer': ('installer.css', 'installer.js'),
    'practice': ('landing.css', 'activities.js'),
    'questions': ('landing.css',),
    'schools': ('landing.css', 'orbit/review.css', 'orbit/review.js'),
    'subjects': ('landing.css', 'orbit/paths.css', 'orbit/paths.js'),
}
component_pattern = re.compile(r'<!-- include:([a-z-]+) -->')


def assets(content):
    files = dict.fromkeys(name for key in component_pattern.findall(content)
                          for name in component_assets[key])
    if 'class="manual"' in content:
        files['orbit/manual.css'] = files['orbit/manual.js'] = None
    return '\n'.join(f'<link rel="stylesheet" href="/{name}"/>' if name.endswith('.css')
                     else f'<script defer src="/{name}"></script>' for name in files
                     if f'"/{name}"' not in content)


# The header, directory and client router share the generated routes. Nested
# articles select the parent collection without assigning it page ownership.
directory = {
    'Product': [
        ('desk', 'Study desk', '/study-desk', ''),
        ('orbit', 'Companions', '/companions', ''),
        ('monitor', 'Mac app', '/desktop', ''),
        ('class', 'For teachers', '/teachers', ''),
        ('layers', 'Pricing', '/pricing', ''),
    ],
    'Learn': [item for item in menus['Learn'] if item[2] not in {'/study-desk', '/teachers'}],
    'Resources': menus['Resources'] + [
        ('help', 'Get help', '/help', ''),
        ('book', 'Study guidelines', '/terms', ''),
        ('sync', 'Privacy', '/privacy', ''),
        ('history', 'Delete account', '/delete-account', ''),
    ],
}


def reading_layout(content, route):
    sections = ''.join(f'<strong>{title}</strong>{menu_items(items, hints=False)}'
                       for title, items in directory.items())
    if route.startswith('/blog/'):
        sections = sections.replace('href="/blog"', 'href="/blog" aria-current="location"')
    label = next((item[1] for items in directory.values() for item in items
                  if item[2] == route), 'Field notes')
    return (f'<div class="manual"><div class="directory">'
            f'<button type="button" aria-expanded="false" aria-controls="site-directory">'
            f'<svg class="hp-icon" aria-hidden="true"><use href="#i-layers"/></svg>'
            f'Browse<span>{label}</span></button>'
            f'<nav id="site-directory" aria-label="Guides">{sections}</nav></div>'
            f'<div class="document">{content}</div></div>')


def mark_current(markup, route):
    link = f'href="{route}"'
    return markup.replace(link, link + ' aria-current="page"')


template = Path('page.html').read_text()
for path in Path('pages').glob('*.html'):
    content = path.read_text()
    title = re.search(r'<h1>(.*?)</h1>', content, re.S)[1]
    lead = re.search(r'<p class="lead">(.*?)</p>', content, re.S)[1]
    description = ' '.join(re.sub('<[^>]+>', '', lead).split()).replace('"', '&quot;')
    if path.stem != 'companions':
        art = 'earth' if path.stem in {'paths', 'study-guide', 'teachers', 'create-course', 'install'} else 'luna'
        content = re.sub(r'(<h1>.*?</p>)', rf'<div class="page-intro {art}">\1</div>', content, count=1, flags=re.S)
    output = public / path.name
    assert not output.exists(), output
    output.write_text(template.format(title=title, description=description, slug=path.stem,
                                      content=content))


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
    if route not in {'/', '/sign-in'}:
        html, changed = re.subn(r'(<main\b[^>]*>)(.*?)(</main>)',
                                lambda m: m[1] + reading_layout(m[2], route) + m[3],
                                html, count=1, flags=re.S)
        assert changed, route
    extra = '<link rel="stylesheet" href="/orbit/components.css"/>' + assets(html) + '<link rel="stylesheet" href="/orbit/chrome.css"/>'
    if route == '/':
        extra += '<link rel="stylesheet" href="/orbit/font.css"/><link rel="stylesheet" href="/orbit/home.css"/>'
    html = html.replace('<script ', shell + '\n<script ', 1).replace('</head>', extra + '</head>')
    html = component_pattern.sub(include, html)
    if 'id="guides"' not in html:
        html = html.replace('</main>', '<div hidden>' + guide + '</div></main>')
    assert '<!-- include:' not in html
    assert html.count('<!-- footer -->') == 1
    html = html.replace('<!-- header -->', header).replace('<!-- footer -->', footer)
    page.write_text(mark_current(html, route))

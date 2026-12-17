"""Compose the public pages at build time so links work without JavaScript."""
from pathlib import Path
import re
import sys

public = Path(sys.argv[1])
repo = 'https://github.com/SYMBaiEX/hall-pass'
source = repo + '/blob/main'
menus = {
    'Learn': [
        ('desk', 'Study desk', '/study-desk', 'Explore the editor'),
        ('terminal', 'Try a lesson', '/sample-lesson', 'Send a signal to the moon'),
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
    'Resources': [('Field notes', '/blog'), ('Study guide', '/study-guide'), ('Install on Mac', '/install'), ('FAQ', '/faq')],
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


def include(match):
    return Path('components', match[1] + '.html').read_text()


component_assets = {
    'demo': ('landing.css', 'activities.js'),
    'films': ('landing.css', 'activities.js'),
    'guides': ('landing.css', 'activities.js', 'orbit/stage.js', 'sky.js'),
    'installer': ('installer.css', 'installer.js'),
    'practice': ('landing.css', 'activities.js'),
    'questions': ('landing.css',),
    'schools': ('landing.css',),
    'subjects': ('landing.css', 'activities.js'),
}
component_pattern = re.compile(r'<!-- include:([a-z-]+) -->')


def assets(content):
    files = dict.fromkeys(name for key in component_pattern.findall(content)
                          for name in component_assets[key])
    return '\n'.join(f'<link rel="stylesheet" href="/{name}"/>' if name.endswith('.css')
                     else f'<script defer src="/{name}"></script>' for name in files)


def reading_layout(content):
    sections = ''.join(f'<strong>{title}</strong>{menu_items(items, hints=False)}'
                       for title, items in menus.items())
    return (f'<div class="manual"><nav aria-label="Guides">{sections}</nav>'
            f'{content}</div>')


def mark_current(markup, route):
    link = f'href="{route}"'
    return markup.replace(link, link + ' aria-current="page"')


template = Path('page.html').read_text()
for path in Path('pages').glob('*.html'):
    content = path.read_text()
    title = re.search(r'<h1>(.*?)</h1>', content, re.S)[1]
    lead = re.search(r'<p class="lead">(.*?)</p>', content, re.S)[1]
    description = ' '.join(re.sub('<[^>]+>', '', lead).split()).replace('"', '&quot;')
    if path.stem not in {'companions', 'study-desk', 'sample-lesson', 'teachers'}:
        content = reading_layout(content)
    output = public / path.name
    assert not output.exists(), output
    output.write_text(template.format(title=title, description=description, slug=path.stem,
                                      assets=assets(content), content=content))


frame = Path('frame.html').read_text()
header, footer = frame.replace('<!-- menus -->', ''.join(menu(*m) for m in menus.items())).replace(
    '<!-- columns -->', ''.join(column(*g) for g in groups.items())).split('<!-- content -->')
for page in public.rglob('*.html'):
    html = page.read_text()
    if '<!-- header -->' in html:
        html = component_pattern.sub(include, html)
        assert '<!-- include:' not in html
        assert html.count('<!-- footer -->') == 1
        route = '/' + page.relative_to(public).with_suffix('').as_posix()
        html = html.replace('<!-- header -->', header).replace('<!-- footer -->', footer)
        page.write_text(mark_current(html, route))

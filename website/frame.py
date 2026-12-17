"""Compose the public pages at build time so links work without JavaScript."""
from pathlib import Path
import sys

public = Path(sys.argv[1])
repo = 'https://github.com/SYMBaiEX/hall-pass'
source = repo + '/blob/main'
menus = {
    'Product': [
        ('desk', 'Study desk', '/#practice', 'See a lesson in the editor'),
        ('monitor', 'Hall Pass for Mac', '/desktop', 'Take all 919 lessons offline'),
        ('orbit', 'Study companions', '/#guides', 'Meet Wisp and friends'),
        ('sync', 'Cloud sync', '/desktop#backup', 'Move between Mac and web'),
    ],
    'Learn': [
        ('terminal', 'Try a lesson', '/#demo', 'Send a signal to the moon'),
        ('layers', 'Learning paths', '/#paths', 'Explore the eight subjects'),
        ('book', 'Study guide', source + '/curriculum/STUDY.md', 'Plan your first hour'),
        ('class', 'For teachers', '/#schools', 'Preview classroom review'),
    ],
    'Resources': [
        ('book', 'Field notes', '/blog', 'Read the journal'),
        ('download', 'Installation', '/desktop#install', 'Set up your Mac'),
        ('code', 'Build a course', source + '/registry/CONTRIBUTING.md', 'Share a community module'),
        ('history', 'Release notes', repo + '/releases', 'See what changed'),
        ('help', 'Common questions', '/#faq', 'Accounts, pricing and updates'),
    ],
}
groups = {
    'Product': [('Workspace', '/#practice'), ('Mac app', '/desktop'), ('Sync and backup', '/desktop#backup'), ('Pricing', '/pricing')],
    'Study': [('Sample lesson', '/#demo'), ('Learning paths', '/#paths'), ('Companions', '/#guides'), ('Classroom pilot', '/#schools')],
    'Resources': [('Field notes', '/blog'), ('Study guide', source + '/curriculum/STUDY.md'), ('Install on Mac', '/desktop#install'), ('FAQ', '/#faq')],
    'Open source': [('GitHub ↗', repo), ('Releases ↗', repo + '/releases'), ('Architecture ↗', source + '/docs/ARCHITECTURE.md'), ('Write a module ↗', source + '/registry/CONTRIBUTING.md')],
}


def menu(title, items):
    links = ''.join(f'<a href="{url}"><span class="tile-icon"><svg class="hp-icon" aria-hidden="true"><use href="#i-{glyph}"/></svg></span><span>{label}<small>{hint}</small></span></a>'
                    for glyph, label, url, hint in items)
    return f"""<div class="nav-set">
      <button aria-expanded="false" aria-controls="menu-{title}">{title}</button>
      <div class="drop" id="menu-{title}" hidden>{links}</div>
    </div>"""


def column(title, items):
    links = ''.join(f'<a href="{url}">{label}</a>' for label, url in items)
    return f'<nav aria-label="Footer {title}"><strong>{title}</strong>{links}</nav>'


frame = Path('frame.html').read_text()
header, footer = frame.replace('<!-- menus -->', ''.join(menu(*m) for m in menus.items())).replace(
    '<!-- columns -->', ''.join(column(*g) for g in groups.items())).split('<!-- content -->')
for page in public.rglob('*.html'):
    html = page.read_text()
    if '<!-- header -->' in html:
        assert html.count('<!-- footer -->') == 1
        page.write_text(html.replace('<!-- header -->', header).replace('<!-- footer -->', footer))

"""Sign the final, stapled ZIP and a single-release Sparkle feed."""
import argparse
import hashlib
import plistlib
import re
import subprocess
import tempfile
import tomllib
import xml.etree.ElementTree as ET
from pathlib import Path

REPO = 'https://github.com/SYMBaiEX/hall-pass/releases'
NS = 'http://www.andymatuschak.org/xml-namespaces/sparkle'
BUNDLE = 'org.hallpass.desktop'
ROOT = Path('dist/notarized')
ZIP = ROOT / 'Hall-Pass-macOS-arm64.zip'
FEED = ROOT / 'appcast.xml'


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def key_matches(sdk):
    actual = subprocess.check_output(
        [sdk / 'bin/generate_keys', '--account', BUNDLE, '-p'], text=True
    ).strip()
    check(actual == Path('scripts/sparkle-public-key.txt').read_text().strip(),
          'The Sparkle signing key does not match the pinned public key')
    return actual


def check_release(sdk, verify=False):
    key = key_matches(sdk)
    for suffix in ['.zip', '.dmg']:
        asset = ZIP.with_suffix(suffix)
        name = asset.name
        with asset.open('rb') as stream:
            digest = hashlib.file_digest(stream, 'sha256').hexdigest()
        check((ROOT / (name + '.sha256')).read_text().strip() == f'{digest}  {name}',
              f'Checksum mismatch for {name}')
    with tempfile.TemporaryDirectory() as directory:
        subprocess.run(['ditto', '-x', '-k', ZIP, directory], check=True)
        app = Path(directory) / 'Hall Pass.app'
        with (app / 'Contents/Info.plist').open('rb') as stream:
            info = plistlib.load(stream)
        subprocess.run(['xcrun', 'stapler', 'validate', app], check=True)
        subprocess.run(['codesign', '--verify', '--strict', '--deep', app], check=True)
    check(info['CFBundleIdentifier'] == BUNDLE and info['SUPublicEDKey'] == key
          and info['SUFeedURL'] == f'{REPO}/latest/download/appcast.xml', 'Unexpected update identity')
    source = subprocess.check_output(['git', 'rev-parse', '--verify', 'HEAD'], text=True).strip()
    check(info.get('HallPassSourceRevision') == source,
          'The signed Mac application was not built from this commit')
    version = info['CFBundleShortVersionString']
    build = info['CFBundleVersion']
    check(re.fullmatch(r'\d+\.\d+\.\d+', version) and build.isdecimal(), 'Invalid release version')
    check(tomllib.loads(Path('Cargo.toml').read_text())['package']['version'] == version,
          'Release ZIP does not match Cargo.toml')
    url = f'{REPO}/download/v{version}/{ZIP.name}'
    sign = [sdk / 'bin/sign_update', '--account', BUNDLE]
    ET.register_namespace('sparkle', NS)
    if not verify:
        signature = subprocess.check_output([*sign, '-p', ZIP], text=True).strip()
        rss = ET.Element('rss', version='2.0')
        channel = ET.SubElement(rss, 'channel')
        ET.SubElement(channel, 'title').text = 'Hall Pass for Mac'
        ET.SubElement(channel, f'{{{NS}}}bundleIdentifier').text = BUNDLE
        item = ET.SubElement(channel, 'item')
        ET.SubElement(item, 'title').text = f'Hall Pass {version}'
        ET.SubElement(item, 'link').text = f'{REPO}/tag/v{version}'
        for field, value in [('version', build), ('shortVersionString', version),
                             ('minimumSystemVersion', '12.0')]:
            ET.SubElement(item, f'{{{NS}}}{field}').text = value
        ET.SubElement(item, 'enclosure', {f'{{{NS}}}edSignature': signature},
                      url=url, length=str(ZIP.stat().st_size), type='application/octet-stream')
        ET.indent(rss)
        ET.ElementTree(rss).write(FEED, encoding='utf-8', xml_declaration=True)
        subprocess.run([*sign, FEED], check=True)
    subprocess.run([*sign, '--verify', FEED], check=True)
    channel = ET.parse(FEED).find('channel')
    item = channel.find('item')
    enclosure = item.find('enclosure')
    check(channel.findtext(f'{{{NS}}}bundleIdentifier') == BUNDLE
          and item.findtext(f'{{{NS}}}version') == build
          and item.findtext(f'{{{NS}}}shortVersionString') == version
          and enclosure.get('url') == url
          and enclosure.get('length') == str(ZIP.stat().st_size), 'Feed and ZIP do not match')
    subprocess.run([*sign, '--verify', ZIP, enclosure.attrib[f'{{{NS}}}edSignature']], check=True)
    print(f'Verified Hall Pass {version} ({build}) update and signed feed')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('sdk', type=Path)
    parser.add_argument('mode', choices=['sign', 'verify'])
    args = parser.parse_args()
    check_release(args.sdk, args.mode == 'verify')

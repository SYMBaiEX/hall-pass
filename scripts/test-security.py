"""Exercise delivery failures using entirely synthetic client artifacts."""
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch
from zipfile import ZipFile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'website/server'))
from delivery import POLICY, DeliveryError, check_mac, check_site


def put(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return path


class Delivery(unittest.TestCase):
    def setUp(self):
        temp = TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.config = self.root / 'vercel.json'
        self.config.write_bytes((Path(__file__).resolve().parents[1] / 'website/vercel.json').read_bytes())
        self.public = self.root / 'public'
        self.study = self.root / '.study'
        self.app = self.root / 'Hall Pass.app'
        self.binary = put(self.app / 'Contents/MacOS/Hall Pass', b'Mac')
        put(self.public / 'index.html', b'home')
        put(self.public / 'desktop.html', b'guide')
        put(self.study / 'desktop.html', b'guide')
        for name in [*POLICY['assets'], 'data/catalog.json', 'data/lessons/practice.json']:
            put(self.study / name, name.encode())
        for route in POLICY['pages']:
            if route != '/dashboard':
                put(self.study / (route[1:] + '.html'), route.encode())

    def test_shared_guide_and_named_showcase_images_do_not_override_private_entries(self):
        put(self.public / 'showcase/home.png', b'media/home.png')
        members = check_site(self.root)
        self.assertIn('media/home.png', members)
        self.assertIn('workspace.html', members)
        self.assertNotIn('index.html', members)
        self.assertNotIn('dashboard.html', members)
        self.assertNotIn('desktop.html', members)
        self.assertEqual(check_mac(self.app), 1)

    def test_static_root_and_authenticated_rewrites_are_required(self):
        config = json.loads(self.config.read_text())
        self.config.write_text(json.dumps({**config, 'outputDirectory':'.'}))
        with self.assertRaisesRegex(DeliveryError, 'static output'):
            check_site(self.root)
        config['rewrites'] = [r for r in config['rewrites'] if r['source'] != '/data/:path*']
        self.config.write_text(json.dumps(config))
        with self.assertRaisesRegex(DeliveryError, 'portal rewrite'):
            check_site(self.root)

    def test_public_copies_stop_the_build_before_a_private_member_can_be_skipped(self):
        for name in ('workspace.html', 'profile/index.html', 'cloud.js', 'data/catalog.json',
                     'server/content.bin', 'api/portal.js', '.env.local', 'media/read.js.map'):
            with self.subTest(name=name):
                bad = put(self.public / name, b'copy')
                with self.assertRaises(DeliveryError):
                    check_site(self.root)
                bad.unlink()
        put(self.public / 'assets/new.txt', b'data/lessons/practice.json')
        with self.assertRaisesRegex(DeliveryError, 'copied'):
            check_site(self.root)

    def test_new_or_missing_workspace_files_require_an_explicit_decision(self):
        extra = put(self.study / 'new.js', b'unknown')
        with self.assertRaisesRegex(DeliveryError, 'Unclassified'):
            check_site(self.root)
        extra.unlink()
        (self.study / 'account.js').unlink()
        with self.assertRaisesRegex(DeliveryError, 'Missing'):
            check_site(self.root)

    def test_secret_canaries_are_blocked_without_logging_the_match(self):
        marker = 'fixture-only-RC0ec1Fd'
        with patch.dict('os.environ', {'HP_DB_TOKEN': marker}):
            for path, check, root in ((self.public / 'orbit/guide.wasm', check_site, self.root),
                                      (self.study / 'cloud.js', check_site, self.root),
                                      (self.binary, check_mac, self.app)):
                with self.subTest(path=path):
                    put(path, b'\x00' + marker.encode() + b'\x00')
                    with self.assertRaisesRegex(DeliveryError, 'Private material') as caught:
                        check(root)
                    self.assertNotIn(marker, str(caught.exception))
                    path.unlink()
                    if path.is_relative_to(self.study):
                        put(path, b'restored')

    def test_archive_members_and_key_material_are_checked(self):
        runtime = self.public / 'runtime'
        runtime.mkdir()
        with ZipFile(runtime / 'python_stdlib.zip', 'w') as archive:
            archive.writestr('fixture.py', b'HP_DB_TOKEN')
        with self.assertRaisesRegex(DeliveryError, 'Server configuration'):
            check_site(self.root)
        self.binary.write_bytes(b'-----BEGIN ' + b'PRIVATE KEY-----')
        with self.assertRaisesRegex(DeliveryError, 'Private material'):
            check_mac(self.app)

    def test_artifact_links_must_stay_inside_the_mac_bundle(self):
        (self.binary.parent / 'alias').symlink_to('Hall Pass')
        check_mac(self.app)
        (self.app / 'escape').symlink_to('../public/index.html')
        with self.assertRaisesRegex(DeliveryError, 'link'):
            check_mac(self.app)
        (self.public / 'alias').symlink_to('../.study/workspace.html')
        with self.assertRaisesRegex(DeliveryError, 'link'):
            check_site(self.root)


if __name__ == '__main__':
    unittest.main()

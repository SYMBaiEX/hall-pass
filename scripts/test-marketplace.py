"""Check the isolation boundary between the application and its pinned package data."""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import marketplace as market


class Marketplace(unittest.TestCase):
    def test_protocol_and_server_agree_without_shipping_lessons(self):
        paths = market.packages()
        sync = market.protocol(paths)
        received = json.loads((market.ROOT / 'website/.study/data/catalog.json').read_bytes())
        self.assertEqual([m['id'] for m in paths], [m['id'] for m in received])
        credits = {}
        for module, public in zip(sync, received):
            self.assertEqual(set(module), {'id','title','certificate','version','courses'})
            self.assertEqual(len(module['courses']), len(public['courses']))
            for course, web_course in zip(module['courses'], public['courses']):
                self.assertEqual(set(course), {'id','title','project','chapters'})
                self.assertEqual(len(course['chapters']), len(web_course['chapters']))
                for chapter, web_chapter in zip(course['chapters'], web_course['chapters']):
                    self.assertEqual(set(chapter), {'id','lessons'})
                    self.assertEqual(len(chapter['lessons']), len(web_chapter['lessons']))
                    for item, web in zip(chapter['lessons'], web_chapter['lessons']):
                        self.assertEqual(set(item), {'id','exerciseId','revision','kind','xp'})
                        self.assertEqual(item, {k:web[k] for k in item})
                        self.assertNotIn(item['id'], credits)
                        credits[item['id']] = module['id']
        self.assertGreaterEqual(len(credits), 927)
        self.assertEqual(credits['coverage'], 'edu.fieldnotes')

    def test_no_embedded_course_trees(self):
        for path in ('registry', 'modules', 'Courses', 'curriculum', 'cloud/catalog.json'):
            self.assertFalse((market.ROOT / path).exists(), path)

    def test_remote_build_matches_local_and_rejects_modified_artifacts(self):
        def fetch(rev, name):
            self.assertEqual(rev, market.pin()['revision'])
            return (market.LINK / name).read_bytes()
        with patch.object(market, "fetch", fetch):
            self.assertEqual(market.packages(remote=True), market.packages())
        for altered in ['catalog.json', 'packages/edu.fieldnotes.json']:
            def corrupt(rev, name):
                return fetch(rev, name) + (b' ' if name == altered else b'')
            with patch.object(market, "fetch", corrupt):
                with self.assertRaises(ValueError):
                    market.packages(remote=True)

    def test_link_refuses_to_replace_a_real_directory(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            directory = root / 'marketplace'
            directory.mkdir()
            checkout = market.LINK
            with patch.object(market, 'ROOT', root), patch.object(market, 'LINK', directory):
                with self.assertRaises(ValueError):
                    market.link(checkout)
                self.assertTrue(directory.is_dir())
                directory.rmdir()
                market.link(checkout)
                market.link(checkout)
                self.assertTrue(directory.is_symlink())
                self.assertEqual(directory.resolve(), checkout.resolve())
                broken = root / 'broken'
                (broken / 'packages').mkdir(parents=True)
                (broken / 'catalog.json').write_text('{"format":1,"entries":[]}')
                with self.assertRaises(ValueError):
                    market.link(broken)
                self.assertEqual(directory.resolve(), checkout.resolve())


if __name__ == '__main__':
    unittest.main()

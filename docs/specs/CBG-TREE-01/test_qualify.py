import os
import tempfile
import unittest
from pathlib import Path

import qualify as q


class Qualification(unittest.TestCase):
    def test_pairs(self):
        self.assertEqual([q.order(i) for i in range(3)],
                         [('control','syntax'), ('syntax','control'), ('control','syntax')])

    def test_allocated_including_deleted(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / 'a'
            with path.open('wb') as handle:
                handle.write(b'a' * 8192)
                handle.flush()
                total = path.stat().st_blocks * 512
                os.link(path, root / 'b')
                self.assertEqual(q.allocated(root, [os.getpid()]), total)
                path.unlink()
                (root / 'b').unlink()
                self.assertEqual(q.allocated(root, [os.getpid()]), total)
            self.assertEqual(q.allocated(root, []), 0)

    def test_failure(self):
        with tempfile.TemporaryDirectory() as tmp:
            record = q.measure(Path(tmp), ['/bin/sh','-c','echo bad >&2; exit 7'])
            self.assertEqual(record['exit'], 7)
            self.assertEqual(record['stderr'], 'bad\n')

    def test_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            q.fixture(root, 'whole')
            self.assertEqual(len(list(root.rglob('*.rs'))), 8)
            self.assertTrue((root / 'README.md').exists())

    def test_unobservable_descriptor_is_a_recorded_gap(self):
        from unittest.mock import patch
        gaps = []
        with tempfile.TemporaryDirectory() as tmp, patch.object(
                Path, 'iterdir', side_effect=PermissionError):
            self.assertEqual(q.allocated(Path(tmp), [123], gaps), 0)
        self.assertEqual(gaps, [123])

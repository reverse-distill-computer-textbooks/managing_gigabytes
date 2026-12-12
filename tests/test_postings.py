from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples" / "python"))
from postings import decode, encode, intersect


class PostingsTests(unittest.TestCase):
    def test_all_pairs(self):
        universe = (1, 2, 128, 129, 16384, 2097152, 2**32 - 1)
        sets = [{x for i, x in enumerate(universe) if mask & (1 << i)}
                for mask in range(128)]
        frames = [encode(sorted(x)) for x in sets]
        for a, fa in zip(sets, frames):
            self.assertEqual(list(decode(fa)), sorted(a))
            for b, fb in zip(sets, frames):
                self.assertEqual(intersect(fa, fb), sorted(a & b))

    def test_malformed_and_wire_format(self):
        valid = encode([1, 129])
        self.assertEqual(valid, bytes([0, 0, 0, 2, 1, 128, 1]))
        empty = encode([])
        bad = [valid[:i] for i in range(len(valid))] + [
            bytes([0, 0, 0, 0, 0]), bytes([0, 0, 0, 1, 0]),
            bytes([0, 0, 0, 1, 129, 0]),
            bytes([0, 0, 0, 1, 128, 128, 128, 128, 128, 1]),
            bytes([0, 0, 0, 2, 255, 255, 255, 255, 15, 1]),
        ]
        for frame in bad:
            with self.assertRaises(ValueError):
                intersect(empty, frame)
            with self.assertRaises(ValueError):
                intersect(frame, empty)
        for ids in ([0], [3, 3], [5, 2], [2**32]):
            with self.assertRaises(ValueError):
                encode(ids)

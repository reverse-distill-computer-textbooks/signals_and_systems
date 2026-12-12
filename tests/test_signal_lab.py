import itertools
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples" / "python"))
from signal_lab import fold, linear, sample_cosine, spectral


def torus(x, h, n):
    """Output-index oracle: direct translate and reverse on the n-torus."""
    a = x + (0,) * (n - len(x))
    b = h + (0,) * (n - len(h))
    return [sum(a[j] * b[(k - j) % n] for j in range(n)) for k in range(n)]


class SignalLabTests(unittest.TestCase):
    def test_exhaustive_torus_and_padding(self):
        inputs = [s for length in (1, 2, 3)
                  for s in itertools.product((-1, 0, 1), repeat=length)]
        fixtures = 0
        for x in inputs:
            for h in inputs:
                y = linear(x, h)
                size = len(x) + len(h) - 1
                self.assertEqual(y, torus(x, h, size))
                for n in range(max(len(x), len(h)), size + 2):
                    target = torus(x, h, n)
                    self.assertEqual(fold(y, n), target)
                    self.assertLess(max(abs(a - b)
                                        for a, b in zip(spectral(x, h, n), target)), 1e-10)
                    fixtures += 1
        self.assertEqual(fixtures, 5067)

    def test_aliasing(self):
        a, b, c = (sample_cosine(f, 8, 12) for f in (1, 9, 2))
        self.assertLess(max(abs(u - v) for u, v in zip(a, b)), 1e-12)
        self.assertGreater(max(abs(u - v) for u, v in zip(a, c)), 0.5)


if __name__ == "__main__":
    unittest.main()

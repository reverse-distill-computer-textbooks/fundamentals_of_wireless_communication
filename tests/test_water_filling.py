import itertools
import math
import sys
from pathlib import Path
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from water_filling import allocate, rate


class WaterFilling(unittest.TestCase):
    def test_product_oracle(self):
        # Logs are monotone, so for fixed floors compare an integer product.
        # Allocations are multiples of 1/6, an exact grid here: integer floors
        # and budgets, with at most three active modes (all divisors of six).
        fixtures = candidates = 0
        for a, b, c in itertools.product(range(1, 7), repeat=3):
            for budget in range(9):
                quanta = 6 * budget
                best = max((6 * a + i) * (6 * b + j) * (6 * c + quanta - i - j)
                           for i in range(quanta + 1) for j in range(quanta - i + 1))
                p = allocate([a, b, c], budget)
                self.assertTrue(all(v >= 0 for v in p))
                self.assertAlmostEqual(sum(p), budget, places=12)
                self.assertAlmostEqual(rate([a, b, c], p),
                                       math.log2(best / (216 * a * b * c)), places=12)
                fixtures += 1
                candidates += (quanta + 1) * (quanta + 2) // 2
        self.assertEqual((fixtures, candidates), (1944, 865080))

    def test_boundaries_and_validation(self):
        self.assertEqual(allocate([1, 2, 8], 13), [7, 6, 0])
        self.assertEqual(allocate([1e100, 1e100], 1), [.5, .5])
        self.assertEqual(allocate([2, 1, 1], 0), [0, 0, 0])
        self.assertGreater(rate([1e-300], [1e300]), 1000)
        for floors, budget in [([], 0), ([1, 0], 1), ([math.inf], 1),
                               ([1], -1), ([1], math.nan)]:
            with self.assertRaises(ValueError):
                allocate(floors, budget)
        for floors, p in [([], []), ([1, 2], [1]), ([0], [1]), ([1], [-1])]:
            with self.assertRaises(ValueError):
                rate(floors, p)

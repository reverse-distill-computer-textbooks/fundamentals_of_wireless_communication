import itertools
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from prefix_channel import dft, max_tone_error, receive


class PrefixChannelTests(unittest.TestCase):
    def test_sufficient_prefix_against_circulant_impulse_superposition(self):
        checks = 0
        for n in range(2, 8):
            for m in range(1, n + 1):
                taps = [((-1)**i) / (1 << i) for i in range(m)]
                pulse = taps + [0] * (n-m)
                for index, phase, cp in itertools.product(range(n), [1,-1,1j,-1j], range(m-1,n+1)):
                    x = [0] * n
                    x[index] = phase
                    previous = [4j - 2] * n
                    got = receive(previous, x, taps, cp)
                    want = [phase*z for z in pulse[n-index:] + pulse[:n-index]]
                    self.assertEqual(got, want)
                    self.assertLess(max_tone_error(got,x,taps), 1e-10)
                    checks += 1
        self.assertEqual(checks, 2400)

    def test_independent_sign_and_dc_reference(self):
        self.assertEqual(dft([3]), [3+0j])
        spectrum = dft([3, 4, 1, 0])
        for observed, expected in zip(spectrum, [8, 2-4j, 0, 2+4j]):
            self.assertLess(abs(observed-expected), 1e-12)

    def test_short_prefix_and_invalid_inputs(self):
        block, taps = [1,0,2,3], [1,0,0.5]
        y = receive([0,0,0,4], block, taps, 1)
        self.assertEqual(y, [3,1.5,2.5,3])
        self.assertAlmostEqual(max_tone_error(y,block,taps), 1)
        self.assertEqual(receive([0,0,0,4],block,taps,2), [2,1.5,2.5,3])
        with self.assertRaises(ValueError):
            receive([0], block, taps, 2)
        with self.assertRaises(ValueError):
            receive(block, block, taps, 8)


if __name__ == "__main__":
    unittest.main()

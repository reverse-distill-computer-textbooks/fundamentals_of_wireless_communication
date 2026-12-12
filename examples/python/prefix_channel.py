"""Illustrate when a cyclic prefix makes a finite channel diagonal in the DFT."""
from cmath import exp
from math import tau


def receive(prev, block, taps, cp):
    n = len(block)
    if not n or len(prev) != n or not 1 <= len(taps) <= n or not 0 <= cp <= n:
        raise ValueError("equal nonempty blocks, 1..N taps, and a prefix in 0..N required")
    stream = [*prev, *block[n-cp:], *block]
    origin = n + cp
    return [sum(g * stream[origin+i-j] for j, g in enumerate(taps)) for i in range(n)]


def dft(samples):
    n = len(samples)
    return [sum(x * exp(-1j*tau*k*j/n) for j, x in enumerate(samples))
            for k in range(n)]


def max_tone_error(received, block, taps):
    h_f = dft([*taps, *([0] * (len(block) - len(taps)))])
    return max(abs(y - h*x) for y, h, x in zip(dft(received), h_f, dft(block)))


def main():
    prev, block, taps = [0,0,0,4], [1,0,2,3], [1,0,0.5]
    for cp in [1, 2]:
        y = receive(prev, block, taps, cp)
        print(f"prefix {cp}: first sample {y[0]:.1f}; max tone mismatch {max_tone_error(y, block, taps):.6f}")


if __name__ == '__main__':
    main()

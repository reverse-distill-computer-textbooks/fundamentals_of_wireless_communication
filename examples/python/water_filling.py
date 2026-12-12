"""Allocate total power across parallel Gaussian modes (offline model)."""
import math


def allocate(floors, budget):
    """Return powers in original order; unused modes get zero."""
    b = list(floors)
    if not b or any(not math.isfinite(v) or v <= 0 for v in b):
        raise ValueError("floors must be nonempty, positive, and finite")
    if not math.isfinite(budget) or budget < 0:
        raise ValueError("budget must be finite and nonnegative")
    order = sorted(range(len(b)), key=b.__getitem__)
    remaining, active = budget, 1
    for k in range(1, len(b)):
        gap = b[order[k]] - b[order[k - 1]]
        if gap >= remaining / k:
            break
        remaining -= k * gap
        active += 1
    highest = b[order[active - 1]]
    rise = remaining / active
    powers = [0.0] * len(b)
    for i in order[:active]:
        powers[i] = (highest - b[i]) + rise
    return powers


def rate(floors, powers):
    """Total bits per parallel complex channel use."""
    b, p = list(floors), list(powers)
    if not b or len(b) != len(p):
        raise ValueError("floors and powers must have matching positive length")
    total = 0.0
    for v, w in zip(b, p):
        if not math.isfinite(v) or v <= 0 or not math.isfinite(w) or w < 0:
            raise ValueError("invalid floor or power")
        snr = w / v
        total += (math.log1p(snr) / math.log(2) if math.isfinite(snr)
                  else math.log2(w) - math.log2(v))
    return total


def main():
    floors = [1.0, 2.0, 8.0]
    for budget in [3.0, 13.0, 15.0]:
        p = allocate(floors, budget)
        print(f"P={budget:.0f} allocation=" + ",".join(f"{v:.6f}" for v in p)
              + f" rate={rate(floors, p):.6f}"
              + f" equal={rate(floors, [budget / 3] * 3):.6f}")


if __name__ == "__main__":
    main()

"""Finite convolution lab; positive DFT lengths must fit both inputs."""

from cmath import exp
from math import cos, tau


def linear(x, h):
    """Full, zero-extended integer convolution."""
    if not x or not h:
        raise ValueError("both sequences must be nonempty")
    out = [0] * (len(x) + len(h) - 1)
    for i, a in enumerate(x):
        for j, b in enumerate(h):
            out[i + j] += a * b
    return out


def dft(x, inverse=False):
    n = len(x)
    sign = 1 if inverse else -1
    scale = n if inverse else 1
    return [sum(v * exp(sign * 1j * tau * k * j / n)
                for j, v in enumerate(x)) / scale
            for k in range(n)]


def spectral(x, h, n):
    """Compute n-point periodic convolution by direct DFT multiplication."""
    if not x or not h or n < max(len(x), len(h)):
        raise ValueError("n must fit two nonempty input sequences")
    a = dft(list(x) + [0] * (n - len(x)))
    b = dft(list(h) + [0] * (n - len(h)))
    return dft([u * v for u, v in zip(a, b)], inverse=True)


def fold(x, n):
    """Add every linear-output coefficient sharing a residue."""
    if n < 1:
        raise ValueError("n must be positive")
    out = [0] * n
    for j, v in enumerate(x):
        out[j % n] += v
    return out


def sample_cosine(frequency, sample_rate, count):
    return [cos(tau * frequency * i / sample_rate) for i in range(count)]


def demo():
    x, h = [1, 2, -1], [1, 3]
    y = linear(x, h)
    render = lambda seq: ", ".join(str(v) for v in seq)
    print("Linear: " + render(y))
    for n in (3, 4):
        print(f"DFT N={n}: " + render(round(v.real) for v in spectral(x, h, n)))
    # Frequencies separated by exactly fs have the same samples.
    a, b = (sample_cosine(f, 8, 12) for f in (1, 9))
    print("At fs=8 Hz, tones 1 Hz and 9 Hz alias: "
          + str(max(abs(u - v) for u, v in zip(a, b)) < 1e-12).lower())


if __name__ == "__main__":
    demo()

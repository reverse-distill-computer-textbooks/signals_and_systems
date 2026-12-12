# Start here

Start by deciding whether your independent variable is continuous or discrete, whether the signal is periodic, and whether a system is linear and time invariant. Those decisions tell you which model or transform to use.

## Build the mental map

- [Chapter 2](chapters/02-signals-and-systems.md) describes signals and system properties; [Chapter 3](chapters/03-lti-systems.md) explains why one impulse response characterizes an LTI system.
- [Chapters 4](chapters/04-continuous-fourier.md) and [5](chapters/05-discrete-fourier.md) use exponential modes to replace convolution by multiplication. In discrete time, frequency repeats every `2π`; that does not make a generic sequence periodic in time.
- [Chapters 6](chapters/06-filtering.md), [7](chapters/07-modulation.md) and [8](chapters/08-sampling.md) work through what that frequency model lets you design.
- [Chapters 9](chapters/09-laplace.md) and [10](chapters/10-z-transform.md) add a region of convergence. [Chapter 11](chapters/11-feedback.md) applies the model to closed loops, where a correct external transfer does not excuse an unstable hidden mode.

## DFT convolution lab

Compare [Python](examples/python/signal_lab.py), [Rust](examples/rust/signal_lab.rs), and [the independent oracle tests](tests/test_signal_lab.py). The direct linear result is `[1, 5, 5, −3]`. Multiplying DFTs of length 3 forces the final `−3` into slot 0, producing `[−2, 5, 5]`. Length 4 is sufficient to preserve all four output samples. For finite sequences of lengths `L` and `M`, pad **both** inputs to a common transform length at least `L+M−1` when you want ordinary linear convolution. An intentionally periodic model can instead make circular convolution the right answer.

**Try it:** Predict the wrapped result if you reverse the sign of the last nonzero output. Then check whether zero-padding only one input defines the common transform you need.

## Sampling alias lab

![At 8 samples per second, cosine waves of 1 Hz and 9 Hz share every sample despite different continuous waveforms](images/sampling-alias.svg)

The two continuous-time cosines at 1 Hz and 9 Hz are different between samples, but at the sample instants `t=n/8` their angles differ by `2πn`. No algorithm fed only those samples can distinguish them without additional assumptions. The demo checks the equality numerically; the identity explains why it holds for every integer sample index. Apply anti-alias filtering before sampling when out-of-band content is possible.

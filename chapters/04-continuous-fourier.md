# 4. Continuous waveforms in the frequency domain

## 4.0 Choosing a frequency representation

A periodic actuator has a line spectrum; a single actuation pulse generally has a continuous spectrum. Choose the representation by how the waveform behaves over all time, not by whether a finite recording looks smooth. Throughout this chapter, angular frequency ω is in radians per second and j² = −1.

## 4.1 What an LTI system does to one tone

For a continuous-time LTI system with an integrable impulse response h, putting x(t) = exp(jωt) into the convolution integral factors out exp(jωt). What remains is H(jω) = ∫ h(s) exp(−jωs) ds. Thus a system delays and attenuates individual components without changing their frequencies. For h(t) = 2 exp(−2t)u(t), H(jω) = 2/(2+jω); at ω = 2, the gain is 1/√2 and phase is −π/4. A real cosine obtains the same gain and phase shift by pairing conjugate lines.

## 4.2 Measuring periodic harmonics over a single cycle

With period T and ω₀ = 2π/T, the analysis coefficient aₖ is (1/T) times the integral of x(t) exp(−jkω₀t) over any full period. Synthesis weights exp(jkω₀t) by aₖ and sums. Cross terms integrate to zero because the integration window fits an integer number of cycles. For 2 + 3 sin(2ω₀t), only a₀ = 2 and a₂ = −3j/2, a₋₂ = 3j/2 are nonzero. A wrong reference period can make direct interpretation of harmonic indices misleading.

## 4.3 Truncate according to error, not eye appeal

Keeping the coefficients with |k| ≤ K gives the least mean-square error over a period among combinations of those harmonics. Pointwise convergence is a separate question: for piecewise smooth bounded signals, at a jump the series takes the midpoint of the two side limits. As more terms are added, the ringing zone narrows, but its peak overshoot relative to the jump does not vanish (Gibbs phenomenon). A switching waveform can therefore have a good RMS approximation yet still violate a local overshoot limit.

## 4.4 A continuous spectrum for a one-off event

Here X(jω) = ∫ x(t) exp(−jωt) dt and the inverse is (1/2π)∫ X(jω) exp(jωt) dω with the appropriate convergence interpretation. A pulse of height 1 over [−b,b] has transform 2 sin(ωb)/ω with limiting value 2b at DC. Doubling b doubles the area but moves the first zeros closer to DC, to half their former frequencies. Think of the transform as the limit of increasingly spaced replicas in time: the harmonic grid in frequency becomes denser as the replica period grows.

## 4.5 Represent periodic signals by weighted spectral impulses

The transform of a periodic waveform is distributional: 2π ∑ aₖ δ(ω−kω₀). The weight is an area, not a finite peak. For 4cos(3t), the impulses at ±3 each have area 4π; the inverse factor 1/(2π) restores a coefficient of two at each frequency. Do not integrate the squared magnitude of this impulse train to obtain energy; for a periodic waveform compute mean power from its Fourier series coefficients.

## 4.6 Apply transform rules as unit and sign checks

Delaying by t₀ multiplies the spectrum by exp(−jωt₀); a time derivative multiplies by jω when the ordinary or distributional derivative is valid. If x(at) is formed with a ≠ 0, its transform is X(jω/a)/|a|. For real x, X(−jω) is the conjugate of X(jω); real x does not imply a real spectrum. Test a proposed shift result by checking that a positive delay produces negative phase slope.

## 4.7 Multiply responses instead of repeating convolution

For integrable signals, the Fourier transform of x*h is XH. In a cascade this gives the product of the stages’ responses, making notches or gain changes easy to track. Example: convolving two unit-height pulses on [0,1] produces a triangle rising from zero on [0,1] and descending to zero on [1,2]. The convolution area is 1, which equals the product of their DC values. Multiplication in time instead corresponds to frequency convolution with a 1/(2π) factor.

## 4.8 Shift a spectrum by multiplying by a carrier

Multiplying by exp(jω_ct) moves the spectrum by +ω_c. A real cosine creates two half-weight copies, centered at ±ω_c. A baseband supported on |ω| ≤ 3 multiplied by cos(10t) occupies [7,13] and [−13,−7], so the copies do not overlap. Make the spectral supports explicit before assuming a receiver can isolate a copy.

## 4.9 Build a transform lookup with a fixed convention

Use rectangles with sinc-shaped spectra, decaying causal exponentials with rational spectra, and impulse shifts as anchors. Verify an amplitude by checking X(0) against the signal integral when integrable. A table using frequency in hertz places 2π in the forward exponential, so its coefficients and impulse weights cannot be mixed unchanged with the angular-frequency convention used here.

## 4.10 Separate gain distortion from phase distortion

Write H = |H|exp(jφ) where H is nonzero. A delay has flat magnitude and linear phase; arbitrary phase can change the shape of a sum of tones even if every magnitude is preserved. Group delay is −dφ/dω for a continuous unwrapped phase on the band of interest. At a response zero the phase is undefined, so do not infer a delay from its jump there.

## 4.11 Get a frequency response from an equation

For a linear constant-coefficient differential equation under zero-state conditions, send each derivative to multiplication by jω and form the input/output polynomial ratio. For 3ẏ+y=2x this gives H=2/(1+3jω), so DC gain is 2 and the half-power point relative to DC is at 1/3 rad/s. An unstable causal differential equation may still give a formal ratio on the imaginary axis, but that ratio does not guarantee an ordinary Fourier transform of its causal impulse response.

## 4.12 Read characteristic time scales from low-order models

The first-order example above has a time constant of 3 seconds. By contrast, a normalized second-order denominator s²+2ζωₙs+ωₙ² can ring when 0<ζ<1. A resonant magnitude peak for the usual constant-numerator low-pass requires ζ<1/√2, stricter than the condition for complex poles. Choose ζ according to both transient tolerance and frequency-selective behavior rather than treating every damped oscillation as a resonance peak.

## 4.13 Pick the right tool for the next problem

Use series to enumerate repeated components, a transform to reason about a pulse or an integrable response, and the convolution rule to combine cascaded LTI stages. Check units, signs, DC, phase continuity, and initial conditions.

## Original practice

- **Question:** The phases of two transmitted tones at 4 and 8 rad/s are −0.4 and −0.8 rad. What common delay fits both? **Answer:** 0.1 s fits the unwrapped phases; two measurements alone do not establish linear phase between them.
- **Question:** A unit square pulse has area 2, and a smoothing kernel has integral 1. What is the integral of their convolution? **Answer:** 2, regardless of how broadly the kernel spreads the waveform.

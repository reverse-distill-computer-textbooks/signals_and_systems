# 5. Spectra of sequences and discrete-time systems

## 5.0 Set the frequency scale

Use radians per sample, denoted Ω. Sequences indexed by integers cannot distinguish exp(jΩn) and exp(j(Ω+2πℓ)n) for integer ℓ. The frequency axis is therefore a circle with period 2π, not the unbounded nonrepeating axis of the ordinary continuous-time transform.

## 5.1 Find a sequence’s gain on a complex tone

For an absolutely summable impulse response h[n], feeding exp(jΩn) to the convolution gives the same tone multiplied by H(eʲΩ)=∑ h[m]exp(−jΩm). For a two-point average with taps 1/2, 1/2, H=(1+exp(−jΩ))/2: constant input passes unchanged, while the alternating sequence at Ω=π cancels. This prediction follows without simulating startup behavior.

## 5.2 Use one period to obtain every distinct harmonic

For a period-N sequence, aₖ=(1/N)∑ over one period of x[n]exp(−j2πkn/N). Reconstruct by summing aₖexp(j2πkn/N) over any N consecutive harmonic indices; aₖ is periodic in k. For the repeating samples [1,0,−1,0], a₁=a₃=1/2 and the other two coefficients vanish. The N-point DFT of one period equals N times these coefficients under the common unscaled forward DFT convention.

## 5.3 Use the DTFT when the sequence is not assumed to repeat

The DTFT X(eʲΩ)=∑ x[n]exp(−jΩn) is a function of continuous, periodic frequency. Recover x[n] by integrating over one full frequency period with the factor 1/(2π). For x[n]=rⁿu[n], |r|<1, the geometric sum gives 1/(1−r exp(−jΩ)). Contrast this with a finite DFT, which lists frequency samples, not all values between its bins.

## 5.4 Put periodic sequence spectra on the frequency circle

A period-N sequence transforms to spectral impulses at 2πk/N, weighted 2πaₖ, with periodic repetitions. For the alternating sequence (−1)ⁿ there is one line per period at π modulo 2π. If integrating over [−π,π), count it at −π only; counting both endpoints doubles the reconstructed amplitude.

## 5.5 Check shifts, symmetry, and Parseval scaling

A shift x[n−n₀] contributes exp(−jΩn₀). For real x, conjugate symmetry makes magnitude even, not necessarily phase zero. For a square-summable sequence, energy ∑ |x[n]|² equals (1/2π)∫ over one period of |X(eʲΩ)|² dΩ. For x=[1,−1], the integrand is 2−2cos Ω, whose normalized integral is exactly 2. An index scaling like x[2n] is not the continuous-time scaling rule: it drops samples.

## 5.6 Distinguish linear convolution from circular wraparound

The ordinary sum y[n]=∑ x[m]h[n−m] corresponds to pointwise multiplication of DTFTs. For x=[1,2] and h=[1,−1], linear convolution gives [1,1,−2]. If computing the product through an inverse DFT, pad to at least 3 samples. A length-2 DFT product produces the circular result [−1,1] because the final coefficient wraps into index zero.

## 5.7 Shift bands modulo 2π

Multiplying x[n] by exp(jΩ_cn) produces X at Ω−Ω_c. Multiplying by (−1)ⁿ shifts by π, exchanging DC with the alternating component. This is a cheap high-pass/low-pass transformation for a filter’s impulse response. A shift crossing the chosen plot boundary does not lose that portion of the spectrum; it reappears at the other end.

## 5.8 Identify a few pairs that catch convention errors

The unit impulse has transform 1; δ[n−m] has exp(−jΩm); the causal geometric sequence gives a one-pole rational response. These cases catch missed phase factors, incorrect transform signs and invalid convergence assumptions. When sketching a finite moving average, first check H(0)=1 for normalized taps, then inspect cancellations as the rotating tap phases spread around the circle.

## 5.9 Relate timed repetition and sampled frequency by duality

The DTFT maps an integer-index sequence to a continuous periodic function, while a Fourier series describes a continuous periodic function using integer-index coefficients. Specifically, if you write X(eʲΩ)=∑ cₖ exp(jkΩ), then cₖ=x[−k] with this chapter’s sign convention. This relationship is not the same as simply swapping x and X in the same DTFT formula. An application: a rectangular periodic spectrum equal to 1 at |Ω|<B and zero otherwise has inverse B/π at n=0 and sin(Bn)/(πn) elsewhere.

## 5.10 Interpret magnitude, phase, and group delay together

For the symmetric FIR h=[1,2,1]/4, H=exp(−jΩ)(1+cos Ω)/2; the bracket is nonnegative, so the response has one sample of group delay away from its zeros. An asymmetric filter can introduce frequency-dependent arrival times. Judge waveform preservation by both the gain and phase within the useful band.

## 5.11 Convert delays in a difference equation into factors

Under zero-state conditions each unit delay contributes exp(−jΩ). For y[n]−0.6y[n−1]=x[n]+0.2x[n−1], H=(1+0.2exp(−jΩ))/(1−0.6exp(−jΩ)). At DC its gain is 3; at π it is 0.5. The recurrence has a stable causal response because the pole magnitude is below one; merely evaluating a formal ratio on the unit circle is not enough to establish causality or stability for arbitrary equations.

## 5.12 Use poles to separate ringing from decay

For a causal first-order system with real pole p, the impulse response is proportional to pⁿu[n] if the transfer function has just a constant numerator; negative p flips signs, and |p| determines the decay. A pair re±jθ gives a contribution with envelope rⁿ and oscillation near θ. At r=0.9, the envelope reaches half after about ln(0.5)/ln(0.9)=6.58 samples. Pole proximity to the unit circle lengthens settling; zeros can substantially change what frequencies are amplified.

## 5.13 Summarize the three sequence representations

Use discrete Fourier series for repetition, DTFT for a continuous frequency curve, and the DFT to compute samples or circular operations under an explicit length convention. Keep factors of N and 2π with the representation that introduced them.

## Original practice

- **Question:** What is the minimum transform length for linear convolution of lengths 10 and 7 by DFT multiplication? **Answer:** 16 unless special known zeros safely shorten the result.
- **Question:** Is a filter with constant magnitude necessarily good at retaining pulse shape? **Answer:** No. A frequency-dependent group delay can spread or reshape a pulse even with unity gain.

**Try it:** [DFT convolution lab](../start.md#dft-convolution-lab).

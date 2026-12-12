# 6. Select frequencies without losing the signal you want

## 6.0 Turn desired behavior into a response

For an LTI system, each Fourier component passes through with complex multiplier H. The design question isn't just what should get quieter: it is also whether the passed components must retain their relative phase. For pulses, phase can be the difference between a recognizable shape and a dispersed one.

## 6.1 Use an abrupt spectral mask as a reference

An ideal low-pass passes |Ω| < Ωc and blocks larger |Ω|. Its inverse CT Fourier transform is h(t)=sin(Ωc t)/(πt), with limiting value Ωc/π at zero. The tail extends both ways forever: a fixed delay cannot turn it into an exact causal filter. High-pass and band-pass masks can be built by complementing or shifting the low-pass mask. Use the ideal mask as a theoretical reference, not as a real-time implementation.

**Worked example:** For Ωc=500 rad/s, a sum of sinusoids at 200 and 800 rad/s leaves only the 200 rad/s component. The same cutoff specified in Hz is about 79.6, not 500.

## 6.2 Specify tolerances a realizable filter can meet

Specify distinct passband and stopband edges, peak ripple or minimum gain in the former, and maximum gain in the latter. The gap is the transition band. If you halve that gap without changing attenuation, expect added order, cost, or latency. For waveform fidelity, measure group delay, −d arg H/dΩ (using unwrapped phase), over the useful band. An FIR with symmetric coefficients can provide exact linear phase where its real amplitude factor does not change sign, but its delay can be too large for a control loop.

## 6.3 See the tradeoffs directly in an analog equation

The initially resting system τdy/dt+y=x gives H(jΩ)=1/(1+jΩτ). At Ω=1/τ the gain is 1/√2 and the phase is −π/4. Its squared gain falls smoothly, not abruptly. An RC-like pole is useful for inexpensive smoothing; it is a poor choice if a nearby interferer must be strongly rejected. Subtracting its output from the input gives the complementary high-pass, Hhp= jΩτ/(1+jΩτ). The two outputs add exactly even though their individual magnitudes do not generally add to unity.

## 6.4 Use a difference equation for sampled filtering

The three-coefficient FIR y[n]=(x[n]+2x[n−1]+x[n−2])/4 gives H(eʲω)=e⁻ʲω cos²(ω/2). It passes a constant, delays passband components by one sample away from the null, and cancels a sequence that alternates +1 and −1. Its coefficient sum is one. An exponential smoother y[n]=(1−a)x[n]+a y[n−1], 0<a<1, uses one state while retaining an infinite decaying response; its phase is not generally linear. Pick the first when delay shape or finite memory matters, the second for a cheap tunable smoother.

## 6.5 Trade order for sharper Butterworth selectivity

For an order-N analog low-pass, the normalized Butterworth squared gain is 1/(1+(Ω/Ωc)^(2N)). Flatness near DC is its advantage; it does not imply flat phase or the smallest transition band for a given order. Realize the causal stable response using left-half-plane poles. At Ω=2Ωc, increasing N from 2 to 4 changes squared gain from 1/17 to 1/257: approximately −12.3 to −24.1 dB. Ωc remains the −3 dB point in both designs. Use this family when avoiding passband ripple is more important than minimizing order.

## 6.6 Work from requirements to implementation

Start with the signal and interference bands, choose allowable deformation and delay, then decide the analog or sampled implementation. Check the proposed response with a swept tone, a step, and a representative finite pulse. A correct stopband number alone doesn't certify an acceptable pulse response.

## Original practice

**Question:** Why can't a constant delay rescue the ideal brick-wall response? **Answer:** The symmetric sinc has nonzero values arbitrarily far before time zero; a finite shift can't move that entire tail to nonnegative time.

**Question:** Linear phase means constant phase. True? **Answer:** No. A pure delay has phase −ΩD and constant group delay D, not constant phase.

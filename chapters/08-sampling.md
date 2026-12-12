# 8. Know which information survives converting between rates

## 8.0 Start by asking whether the samples uniquely determine the source

Sampling chooses when to observe; quantization chooses which amplitude values are representable. The ideal sampling theorem assumes exact observed amplitudes and time instants, so it does not predict ADC resolution, jitter, or clipping. Start by specifying the source bandwidth and the intended reconstruction.

## 8.1 Check whether repeated spectra overlap

The impulse train with period T has lines at multiples of Ωs=2π/T. Multiplying by that train yields xₛ(t)=Σₙx(nT)δ(t−nT), so Xₛ(jΩ)=T⁻¹ΣₖX(j(Ω−kΩs)). For baseband support within ±ΩB, strict Ωs>2ΩB keeps copies separate. Equality needs special care, particularly for tones at the boundary. The theorem permits reconstruction; it does not remove signal content already folded by an inadequately filtered input.

## 8.2 Reconstruct with a scaled interpolation kernel

Pass the center spectrum through an ideal low-pass with gain T and cutoff π/T, assuming no overlap. With sinc(u)=sin(πu)/(πu), the result is Σₙx(nT)sinc(t/T−n). The sinc is 1 at its own sample time and 0 at every other grid point. A zero-order hold is a useful practical baseline: it keeps the last sample until the next and contributes frequency-response droop. Reconstruction filtering must handle that distortion and the remaining sampled images.

## 8.3 Detect aliases before digitizing

At fs=8 kHz, samples of a real 6 kHz cosine are identical to samples of a 2 kHz cosine when both start at zero phase because the frequencies are negatives modulo fs. A low-pass reconstruction then returns the 2 kHz interpretation. There is no digital setting that identifies which input produced those samples. Increase fs or reject out-of-band energy with an analog anti-alias filter before the sampler.

## 8.4 Combine analog sampling and digital processing

A practical chain is analog anti-alias filter → sampler → discrete-time block → analog reconstruction. In the nonoverlapping baseband, digital normalized frequency ω corresponds to analog ΩT. For fs=24 kHz, a digital cutoff ω=π/3 corresponds to 4 kHz. If an external input has energy outside the protected band, it can already overlap the desired baseband before the digital block. Judge the overall chain including the converter filters, not just its digital transfer function.

## 8.5 Understand what frequency samples do in time

Sampling a CT spectrum uniformly at kΔΩ and synthesizing from those values using weights ΔΩ/(2π) gives a time-domain repetition of x(t) with period T₀=2π/ΔΩ. This is the dual picture of time sampling. A nonoverlapping, time-limited pulse can be recovered from one period of the repetition under ideal assumptions; overlapping repeats produce time aliasing. In numerical spectral work, choose enough frequency-grid density to give the time region of interest room before the next repeat, and treat finite bandwidth truncation separately.

## 8.6 Downsample a sequence without confusing it with CT sampling

Keeping every Mth value of x gives y[n]=x[Mn]. Its DTFT is Y(eʲω)=M⁻¹Σᵣ₌₀ᴹ⁻¹X(eʲ⁽ω⁻²πʳ⁾/ᴹ). Each of the M terms is a stretched spectral piece that can fold into the output. For M=2, an input at 0.7π maps to 1.4π, equivalent to −0.6π. Prefilter to |ω|<π/M when preserving a baseband signal; alias-free special bands require separate arguments.

## 8.7 Distinguish rate change from the associated filters

In a decimator, first suppress frequencies that would alias, then keep every Mth value. In an interpolator, insert L−1 zeros between original samples and then remove the resulting images with a low-pass having ideal DC gain L. Zero insertion alone does not estimate intermediate values. For 48 → 32 kHz, interpolation by 2 and decimation by 3 gives the desired ratio; at the 96 kHz intermediate grid the shared filter preserves the permitted signal up to below 16 kHz and rejects energy before folding at the output. A polyphase implementation avoids calculating samples that will be discarded, without changing the intended filter.

## 8.8 Use spectral copies as the common reasoning tool

Sketch support before and after a rate change. Label Hz, rad/s, and rad/sample explicitly. Find where copies touch, decide whether filtering precedes a loss of information or follows a creation of images, and leave a transition band in a practical design.

## Original practice

**Question:** The source has useful content through 9 kHz and an analog low-pass reaches adequate stopband attenuation only at 12 kHz. Why is 18 kHz a poor sample-rate choice? **Answer:** It leaves no transition between the useful edge and Nyquist; nearby energy can alias back into the desired band. A sample rate such as 24 kHz leaves the 9–12 kHz transition, provided remaining aliases meet the actual specification.

**Question:** Does upsampling after a bad decimator undo aliasing? **Answer:** No. Upsampling creates spectral images of the already folded result. It cannot separate inputs that gave identical decimated values.

**Try it:** [Sampling alias lab](../start.md#sampling-alias-lab).

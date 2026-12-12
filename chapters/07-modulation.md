# 7. Move information to frequencies or slots that can carry it

## 7.0 Separate the waveform carrying information from the carrier

Baseband describes the information before translation; a carrier places it in a band suitable for propagation or sharing. Decide whether neighboring messages are separated in frequency, in time, or both. Modulation is ordinarily not an LTI operation on the message: the explicit carrier changes with time.

## 7.1 Translate a baseband band using a sinusoid

If s(t)=m(t)cos(Ωct), then S(Ω)=[M(Ω−Ωc)+M(Ω+Ωc)]/2. Multiply s by the synchronized cosine again: m(t)cos²(Ωct)=m(t)[1+cos(2Ωct)]/2. Reject the doubled-frequency term and scale by two to recover m. A constant carrier phase mismatch φ scales the desired result by cos φ; a frequency error gives a time-varying beat instead. Envelope detection can avoid a coherent oscillator when a transmitted carrier makes the envelope proportional to A+m(t) and A+m(t) never becomes negative.

## 7.2 Plan spacing and isolate one channel before demodulating

When messages share a channel, add their translated waveforms and select the desired band with a band-pass filter before returning it to baseband. For real messages each supported within ±3 kHz and translated by cosine, each positive-frequency channel occupies 6 kHz. Centers 10 kHz apart leave 4 kHz of guard space, which a practical receiver needs for finite filter roll-off. A mixer also helps move a selected band to a frequency where stable, selective filtering is economical.

## 7.3 Keep only the sideband needed to recover a real message

For real m, negative-frequency values are conjugates of the positive-frequency ones. Single-sideband modulation avoids duplicating that information within the positive-frequency allocation. With Hilbert transform m̂, the signal m cos(Ωct)−m̂ sin(Ωct) keeps the upper sideband. For m(t)=cos(Ωmt), its Hilbert transform is sin(Ωmt) and the combination becomes cos((Ωc+Ωm)t). Single-sideband buys spectrum at the cost of sideband generation and receiver tuning accuracy.

## 7.4 Assign pulse amplitudes and time slots

Pulse-amplitude modulation maps each sample to the height of a known pulse; pulse shape affects occupied bandwidth and overlap at the receiver. Time-division multiplexing assigns interleaved slots to independent streams. For three sensor streams at 2,000 samples/s each, a fixed three-slot frame needs 6,000 slots/s before synchronization and overhead. The receiver needs correct timing and frame alignment; an error of one entire slot may swap channel identities even if every measured voltage is correct.

## 7.5 Translate digital frequencies on a circle

Multiplying x[n] by eʲω₀ⁿ shifts its DTFT by ω₀ modulo 2π. A real cosine produces two shifted images. Multiplying by (−1)ⁿ shifts by π and can move a low-pass response to the vicinity of Nyquist, or back. A band translated past π appears at the negative edge; design the anti-image and selection filters on the periodic frequency axis before interpreting that wrap.

## 7.6 Encode a message in instantaneous frequency

For s(t)=A cos(φ(t)), instantaneous angular frequency is dφ/dt; setting φ(t)=Ωct+kf∫₀ᵗm(u)du makes it Ωc+kf m(t). A sine message in frequency modulation produces a phase modulation index β=Δf/fm. Unlike a two-copy AM spectrum, even a single-tone FM message generally gives many sidebands. Larger peak deviation often increases useful occupied bandwidth; a constant-amplitude waveform can suit a nonlinear power stage, but signal recovery still depends on bandwidth, noise and a discriminator.

## 7.7 Match the modulation to the constraint

Choose coherent AM when a shared or recovered reference is practical, single-sideband when spectrum cost dominates, time slots when timing can be shared, and FM when its deviation and receiver tradeoffs suit the channel. Compare the transmitter and receiver together, not only the transmitted waveform.

## Original practice

**Question:** What does a 90° mismatch do in the ideal coherent double-sideband amplitude receiver? **Answer:** The baseband factor cos 90° is zero. This is a carrier reference problem, not a reason to raise low-pass gain.

**Question:** Could you recover two messages mixed into exactly the same time slots and spectral band by filtering alone? **Answer:** Not in general. The receiver has their sum and needs another distinguishing signal property or prior constraint.

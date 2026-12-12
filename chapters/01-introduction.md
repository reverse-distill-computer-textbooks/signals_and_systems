# 1. Signals carry information; systems transform it

A signal assigns a value to an independent variable: displacement to time, intensity to image coordinates, voltage to sample index. A system maps one signal into another. This distinction keeps three design choices separate: what you observe, what behavior you want, and what mechanism can produce it.

## Build a model from an engineering question

Suppose a temperature readout flickers while the underlying object is heating slowly. Let x[n] denote the n-th reading, one per second. The causal three-sample average y[n]=(x[n]+x[n−1]+x[n−2])/3 reduces an alternating disturbance without waiting for future readings. For a slope of 2 degrees per second the average reads 2 degrees below the current noiseless value. Smoothing and responsiveness are distinct specifications; changing sample rate changes the physical delay even when the formula is unchanged.

Represent continuous time as x(t) when timing between readings matters. Represent discrete time as x[n] when an algorithm acts on an indexed sequence. Calling a signal discrete does not imply integer amplitudes: a simulated sequence may hold real values, while a quantizer changes the possible amplitudes as a separate operation.

## Choose the representation that answers the question

Time-domain descriptions show when an impulse enters and where the response appears. Frequency-domain descriptions distinguish changes to fast oscillations from changes to slow trends. For example, y[n]=x[n]−x[n−1] sends a constant sequence to zero but doubles an alternating sequence of ±1. You can discover this by substituting the waveforms; later tools turn this into one expression valid for every sinusoidal frequency.

Look for structure before reaching for transforms. A linear, time-invariant model lets you test one impulse and predict every zero-state input from that response. A limiter cannot be characterized that way because large and small inputs obey different gain. An algorithm that switches its coefficients by schedule cannot be explained by a single shifted impulse template.

## Check your reasoning

**Why not average after recording only two samples per minute?** A slow update rate changes what disturbances are observable in the first place. A downstream average cannot distinguish two analog inputs that produce exactly the same stored sequence.

**Can the same operation be a feature or a defect?** Yes. A one-sample difference can detect transitions and reject a constant offset, but it also amplifies alternating noise. Evaluate a model against the intended function rather than naming an output “good” because it looks cleaner.

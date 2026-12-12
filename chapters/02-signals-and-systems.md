# 2. Represent waveforms and test system properties

## 2.0 Decide what time and amplitude mean

Write down time units, whether the index is continuous, and whether negative times are meaningful. Then distinguish properties of a given input from properties that must hold for every admissible input. An amplifier looking linear on one waveform does not establish its linearity.

## 2.1 Describe basic waveform structure

A periodic continuous signal satisfies x(t+T)=x(t) for a positive T. A discrete one must repeat after a positive integer N. Thus cos(2πn/7) repeats every seven samples, but cos(n) does not repeat exactly. Do not judge periodicity from a finite plot.

Even and odd components are x_e(t)=(x(t)+x(−t))/2 and x_o(t)=(x(t)−x(−t))/2, with the same formulas for n. This split isolates symmetry that later simplifies Fourier analysis. For a nonperiodic transient, energy measures the integral or sum of |x|², while long-run average power divides by the observation duration. A finite pulse ordinarily has positive energy and zero long-run average power; a nonzero recurring tone ordinarily has the opposite finite/infinite pattern.

## 2.2 Change the time coordinate deliberately

For x(2t−6), factor first: x(2(t−3)). A feature originally at time 4 now occurs at time 5 because 2(t−3)=4. A negative multiplier reverses time; solve for feature positions rather than relying on a mental order of operations. On the integer grid, x[2n] picks even-indexed values and may discard information; replacing n by n/2 requires a convention for odd indices. This distinction matters in sampled-data conversion.

## 2.3 Build continuous waveforms from a few models

Exponential modes e^{st} separate growth or decay (real part of s) from oscillation (imaginary part). With a unit step u(t), the expression u(t−1)−u(t−4) is a unit-height window from time 1 to 4, up to endpoint conventions. Use steps to encode switches and rectangles; their endpoints usually do not affect integrals.

A Dirac impulse has unit area and acts by sifting: integrating x(t)δ(t−t₀) over an interval containing t₀ gives x(t₀) for a signal continuous there. It is a distribution, not a finite value at one time. The derivative of a step is an impulse in the distribution sense. If a rectangular pulse of duration ε has height 3/ε, its area stays 3 as it narrows: the idealized limit is 3δ(t), not a zero signal.

## 2.4 Use sample-index counterparts carefully

The sequence δ[n] equals 1 at n=0 and 0 elsewhere. The step u[n] equals 1 for n≥0 and 0 otherwise. Then δ[n]=u[n]−u[n−1] exactly; summation recovers the step. The sequence r^n u[n] is a causal decay for |r|<1 and alternates if r<0. Digital complex exponential frequencies separated by any multiple of 2π describe the same sequence. Unlike the continuous impulse, the discrete impulse is a perfectly ordinary sequence.

## 2.5 Read systems as maps and compositions

A cascade means applying one map to the result of another. The intermediate signal can matter: clip before adding a bias and you may get a different output from adding the bias before clipping. Two parallel branches may be combined by addition, but they need not have the same latency. Write the defining operators and trace one input through them before drawing shortcuts in a block diagram.

## 2.6 Classify systems using counterexamples and bounds

- **Memoryless:** y[n] depends only on x[n]. The formula x[n−1] is causal but has memory.
- **Invertible:** distinct admissible inputs must yield distinct outputs. Squaring loses sign on real inputs, but is invertible on nonnegative inputs.
- **Causal:** if two inputs agree up to n, outputs agree up to n. A centered moving average uses future values and is noncausal as written, though a fixed output delay can make an implementation possible.
- **BIBO stable:** every bounded admissible input yields a bounded output. The map y[n]=n·x[n] fails for x[n]=1.
- **Time invariant:** delaying the input delays its output by the same amount. y[n]=x[n]+(-1)^n is not invariant under odd shifts.
- **Linear:** both scaling and addition must be preserved. A zero input producing nonzero output disproves linearity immediately; a zero input producing zero is necessary but not sufficient.

## 2.7 Choose the property that answers your design question

Real-time implementation requires a causal description or an explicit delay. Reconstruction requires injectivity on the specified input class. Prediction from one impulse requires both linearity and time invariance. For y[n]=x[n]+x[n−1], the same formula can be BIBO stable and nevertheless fail to be invertible on all bounded two-sided sequences: x[n]=(-1)^n yields zero.

## Original practice

**Is y[n]=x[n]² stable?** Yes, if |x[n]|≤M then |y[n]|≤M². It is nonlinear despite being causal, memoryless, and time invariant.

**What period does cos(3πn/4) have?** The minimum positive N with (3π/4)N a multiple of 2π is 8.

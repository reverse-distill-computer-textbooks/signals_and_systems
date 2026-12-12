# 3. Predict an entire LTI system from one response

## 3.0 Why the impulse response is enough

Linear time invariance lets one template describe a system: linearity says contributions add and scale, and time invariance says a delayed impulse gives a delayed copy of that template. Confirm those assumptions and specify zero initial state before trusting the result.

## 3.1 Expand a signal into weighted impulses

For a sequence, x[n]=Σ_k x[k]δ[n−k]; only k=n contributes to the sum at each n. The continuous sifting form is x(t)=∫x(τ)δ(t−τ)dτ, interpreted in the appropriate distributional sense. This reconstruction is useful because shifted impulses all have the same response shape in an LTI system. Finite sequences give a finite expansion directly; infinite expansions require the appropriate convergence to justify passing a limit through the system.

## 3.2 Compute the discrete convolution sum

With h[n] the response to δ[n], y[n]=Σ_k x[k]h[n−k]. To avoid sign slips, for each desired n list k where both factors are nonzero. For x=[2,−1] and h=[1,3,−2] starting at index zero, you get [2,5,−7,2]. The first and last values have one contributing product, the middle two have two. A software array contains no absolute time until you state where its first sample lies: starting the inputs at −2 and 3 shifts the output start to 1 without changing the resulting values.

## 3.3 Compute overlap in continuous time

Use y(t)=∫x(τ)h(t−τ)dτ. With x(t) a unit rectangle supported on [0,2] and h(t) one on [0,1], the output is the length of the overlap of [0,2] and [t−1,t]. It rises from 0 to 1 for 0<t<1, stays at 1 for 1≤t≤2, and falls to 0 by t=3. Bounding the integration interval first makes the piecewise result apparent.

## 3.4 Read structure from the response

For ordinary continuous impulse responses, BIBO stability corresponds to absolute integrability; for sequences it corresponds to absolute summability. The sequence h[n]=(-1)^n u[n] is bounded pointwise but not absolutely summable, so boundedness of the impulse response alone is not a stability test. Causality corresponds to zero response for negative time. The identity impulse response is δ; a cascade combines responses by convolution and parallel addition combines them by summation. Commutativity of convolution concerns compatible zero-state LTI cascades, not arbitrary physical blocks with incompatible interfaces or independent initial states.

## 3.5 Connect constant-coefficient equations to response

For y[n]−0.5y[n−1]=x[n], assume initial rest and substitute the impulse to get h[n]=(0.5)^n u[n]. If instead y[−1]=4 and x[n]=0 for n≥0, the output starts at 2 and decays independently of the input. This is a zero-input response and is not part of the convolution. In continuous time y′+ay=x, a positive a and initial rest give h(t)=e^{−at}u(t); the unit-area input forces a unit jump in y. A recurrence or differential equation without the state or boundary convention is not, by itself, a unique input-output specification.

## 3.6 Draw the flow of a continuous equation

For y′+2y=x, a subtractor forms x−2y and an integrator produces y. The capacitor- or integrator-like state carries the initial value. The feedback branch changes the denominator and thus the homogeneous dynamics; reversing the sign makes the homogeneous term grow rather than decay. This representation avoids differentiating a potentially noisy input and reveals where initial conditions are applied.

## 3.7 Use generalized waveforms for jumps

The derivatives of the ramp t·u(t) and the step u(t) are u(t) and δ(t), respectively, in the distribution sense. In a smooth segment, differentiate normally. At a jump, add an impulse weighted by the jump: for x(t)=u(t−2)−u(t−5), x′=δ(t−2)−δ(t−5). For a causal LTI system under initial rest the step response integrates h; recovering h by differentiation must retain any impulse from an instantaneous jump.

## 3.8 Choose the simplest valid calculation

Use finite support and overlap to compute short convolutions; use causal recurrences to update a state in real time. Before concluding anything from the impulse response, confirm whether the model is linear and time invariant, which initial state is assumed, and whether generalized direct terms are included. To sanity-check a computed convolution, verify support, the impulse identity, and the sum/integral product when the sequences or functions are absolutely summable/integrable.

## Original practice

**A cascade has h₁=[1,−1] and h₂=[1,1], both starting at zero. What is the combined response?** It is [1,0,−1], a two-sample difference. Interior cancellation shortens computation but does not turn the cascade into the identity.

**Can a causal LTI system fail BIBO stability?** Yes. The accumulator h[n]=u[n] is causal but a unit-step input produces an ever-growing ramp sequence.

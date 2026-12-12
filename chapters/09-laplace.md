# 9. Laplace analysis with convergence

## 9.0 Why add a real component to frequency?

Fourier analysis tests a signal against oscillations. A Laplace transform also applies an exponential weight, allowing the integral to exist even for some signals that grow. This makes the transform useful for diagnosing transients and identifying which rational system description corresponds to an actual impulse response.

## 9.1 From an exponentially weighted signal to a function of s

Write s = σ + jω. The bilateral transform X(s) = ∫ x(t)e^(−st) dt runs over all real t. For any allowed σ, X(σ+jω) is the Fourier transform of x(t)e^(−σt). For x(t) = e^(2t)u(t), the integral is 1/(s−2) only when σ > 2. The pole at 2 and the lack of convergence on the imaginary axis are different observations.

## 9.2 Read the convergence region before reading the poles

Right-sided rational transforms have a region to the right of the rightmost pole, and left-sided ones a region to the left of the leftmost pole. Two-sided rational signals may converge in a vertical strip. Poles are excluded. For example, 1/(s+3) denotes e^(−3t)u(t) when Re(s)>−3, but −e^(−3t)u(−t) when Re(s)<−3. Specifying the expression without the region loses information.

## 9.3 Invert by matching elementary modes

The inversion integral uses a vertical contour inside the region. For rational expressions, partial fractions and the region usually give a simpler route. Consider 1/[(s+1)(s+4)] = (1/3)[1/(s+1)−1/(s+4)]. For −4<Re(s)<−1, the first fraction needs a left-sided mode and the second a right-sided mode. The inverse is −[e^(−t)u(−t)+e^(−4t)u(t)]/3. Both pieces are integrable over their indicated sides only after the same exponential weighting.

## 9.4 Predict the frequency response from distances and angles

For a rational transform with the imaginary axis in its region, substitute s=jω. Its magnitude is the constant gain magnitude times the product of distances from zeros to jω divided by the product of distances from poles. Its phase is the corresponding signed sum of angles plus the gain phase. For H(s)=3/(s+3), H(j3) has magnitude 1/√2 and phase −π/4. Pole geometry shows where attenuation or resonant peaks might appear before numerical plotting; an excluded axis means the same algebraic evaluation does not establish an ordinary Fourier response.

## 9.5 Use identities with their conditions attached

A delay τ multiplies X(s) by e^(−sτ); multiplication by e^(at) maps it to X(s−a) and shifts the convergence region. Differentiation gives sX(s) under suitable boundary conditions and with distributional impulses included where needed. Convolution gives multiplication, with convergence at least on a shared region under the usual absolute-convergence hypotheses; cancellations can enlarge the actual region. Test the resulting region rather than carrying it over mechanically.

## 9.6 Build a small library of transform pairs

The right-sided constant u(t) maps to 1/s for Re(s)>0. The impulse δ(t−τ) maps to e^(−sτ) for finite s. For a positive integer m, t^(m−1)e^(−at)u(t)/(m−1)! maps to 1/(s+a)^m for Re(s)>−a. These forms explain why repeated poles produce polynomial factors in time. Check each table entry against the time support required by the problem.

## 9.7 Diagnose a system without confusing response and implementation

With zero initial state, y′+4y=2x gives H(s)=2/(s+4). For a causal implementation the region lies to the right of −4, so the imaginary axis is included and the system is BIBO stable. A noncausal rational impulse response can be stable with poles on both sides of the imaginary axis if its region contains that axis. A cancelled unstable pole in an input-output expression does not certify internal stability of a particular realization.

## 9.8 Handle initial conditions with a one-sided transform

For an ordinary solution on t≥0 with no impulse at the initial boundary, transforming y′ gives sY₊(s)−y(0⁺). If an impulse acts at t=0, adopt the 0⁻ convention and account explicitly for the jump. With y′+4y=0 and y(0⁺)=3, Y₊=3/(s+4), illustrating a response caused entirely by stored state. Unlike a bilateral transform, this calculation does not specify the negative-time signal.

## 9.9 Choose the time support, then carry out the algebra

A transform solution is not finished until convergence and support are recorded. Use the bilateral version when causality or sidedness is in question and the unilateral version when solving a specified initial-value problem. Use the Fourier axis for frequency response only after verifying convergence there.

## Original practice

**Q:** What changes if the same function 1/(s+3) is given a region to the left of −3? **A:** The inverse becomes left-sided and not absolutely integrable without the exponential weighting. The pole has not moved.

**Q:** Why can an impulse response be stable even if its rational formula has a right-half-plane pole? **A:** A noncausal impulse response can use a left-sided decaying mode for that pole; BIBO stability concerns absolute integrability, not causality by itself.

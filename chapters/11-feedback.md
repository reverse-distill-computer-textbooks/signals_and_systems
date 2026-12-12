# 11. Feedback as an interconnection

## 11.0 Feedback changes system dynamics

Feeding a measured output back to a summing node can improve regulation, but it alters the characteristic equation. Track the sign and injection point of every signal; a block diagram that solves one reference-tracking problem may respond differently to sensor noise and disturbances.

## 11.1 Derive each closed-loop path

For negative feedback with forward path G and sensor path F, let y=G(r−Fy). Then y/r=G/(1+GF), provided the interconnection is well posed. For unity negative feedback with controller C, plant P, and an additive output disturbance d, L=PC gives y=(L/(1+L))r + (1/(1+L))d. Positive feedback changes the sign in the denominator. State where the disturbance enters before choosing which transfer function to analyze.

## 11.2 Identify what feedback buys and what it costs

For a stable unity-feedback loop with |L| large and safely separated from −1, the output sensitivity to a disturbance added there is small. The complementary sensitivity T=L/(1+L), however, approaches one, so measurement noise entering before the subtraction can still pass to the output with gain near −1. This explains the usefulness of setting high loop gain only in the band that needs regulation. Saturation and delay can invalidate conclusions from the linear model alone.

## 11.3 Follow closed-loop poles as gain changes

For 1+K L₀(s)=0 and K≥0, candidate root-locus points satisfy angle L₀(s)=(2m+1)π and K=1/|L₀(s)|. For L₀=1/[(s+1)(s+3)], the characteristic equation is s²+4s+3+K=0; roots are −2±√(1−K). They start at −1 and −3, merge at −2 for K=1, then leave the real axis while keeping real part −2. This is a reminder that higher gain can make transient behavior more oscillatory without making it unstable.

## 11.4 Count encirclements without ignoring open-loop instability

Apply the argument principle to 1+L along a contour enclosing the right half-plane. With a clockwise enclosing contour, let N count net clockwise encirclements of −1 by L, P count open-loop right-half-plane poles, and Z count unstable closed-loop characteristic zeros. Provided the contour avoids poles and zeros, N=Z−P. Stability requires N=−P, not always zero. If L has a pole on the imaginary axis, use a consistently indented contour and account for its image. Check separately for hidden unstable internal modes and boundary poles.

## 11.5 Interpret gain and phase margins at the right crossings

At a unity-gain crossover, the phase margin is the angular distance to the −180° condition, using the appropriate unwrapped branch. At a −180° phase crossover, the usual gain-margin factor is 1/|L|. For an ordinary stable loop with one crossover, a phase of −145° at unity gain gives 35° of phase margin; a phase crossover with magnitude 0.4 gives a gain factor 2.5, about 8 dB. Multiple crossings or unstable open-loop poles require checking the full Nyquist count, not a single convenient margin.

## 11.6 Bring the tests together

Use the closed-loop algebra to define the problem, root locus to see where gain moves the poles, Nyquist to count stability changes from a frequency response, and margins to summarize local tolerance to changes. None of these replaces checking internal signals or confirming that a physically useful model remains valid under large excursions.

## Original practice

**Q:** The open-loop system has one right-half-plane pole and the Nyquist plot makes no encirclements. Is the closed loop stable? **A:** No. With the stated sign convention, Z=P+N=1.

**Q:** What does increasing K above 1 in the two-pole example change? **A:** The imaginary magnitude grows while the decay rate stays fixed at 2, so the damping ratio decreases. An actual overshoot claim also requires the closed-loop zeros and the input.

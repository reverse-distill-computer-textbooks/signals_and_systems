# 10. z-domain analysis for sequences

## 10.0 Move beyond the unit circle

A discrete-time Fourier transform varies the angle of an exponential. The z-transform also varies its radius, which can attenuate a slowly decaying or growing sequence long enough for its sum to converge. The resulting pole and region picture is especially useful for recursions.

## 10.1 Define the weighted sum and its radial variable

The bilateral transform is X(z)=Σ x[n]z^(−n), summed over every integer n. At z = re^(jω), this is the DTFT of x[n]r^(−n). For x[n]=2^n u[n], the sum has ratio 2/z, so the transform is 1/(1−2z⁻¹) for |z|>2. In discrete time a unit delay has transfer z⁻¹, not z.

## 10.2 Record the annulus and check the endpoints

Absolute convergence depends on |z|, hence the usual region is an annulus, possibly extending inward to zero or outward to infinity. Poles are excluded. A right-sided rational sequence has an exterior region, a left-sided one an interior region, and a two-sided one may have a nonempty annulus. A finite sequence with negative-index samples can diverge at infinity, while positive-index samples can create a pole at zero. A unity-radius boundary is not itself evidence of DTFT convergence.

## 10.3 Recover the sequence as a Laurent expansion

The coefficient of z^(−n) is x[n]; equivalently integrate X(z)z^(n−1) around a circle in the region and divide by 2πj. For 1/(1−az⁻¹) and |z|>|a|, use the series in z⁻¹ to obtain a^n u[n]. For |z|<|a|, expand in positive powers of z to obtain −a^n u[−n−1] (a≠0). For a long calculation expand only after choosing the correct side.

## 10.4 Evaluate magnitude and phase by pole-zero geometry

When the unit circle lies inside the region, use z=e^(jω). Distances to zeros multiply the magnitude; distances to poles divide it. For the moving average H(z)=(1+z⁻¹)/2, the zero at −1 rejects ω=π and the DC gain at z=1 is one. A pure delay has no magnitude change on the unit circle, though it rotates the phase.

## 10.5 Apply shift, convolution and multiplication identities

Delay by k multiplies the bilateral transform by z^(−k); multiplying samples by a^n, a≠0, maps X(z) to X(z/a). Convolution becomes multiplication where absolute convergence allows rearranging the sums. Multiplying the sequence by n corresponds to −z dX/dz wherever termwise differentiation holds. A transform product may have a larger region after cancellation than the common region used to justify it.

## 10.6 Reuse common sequence pairs

The transform of δ[n−k] is z^(−k). The finite length-L constant pulse on 0…L−1 maps to 1+z⁻¹+⋯+z^(−(L−1)); rewriting it as a quotient does not produce a real pole at z=1, because the numerator also vanishes there and the finite sum is L. The right-sided step maps to 1/(1−z⁻¹) for |z|>1. Use finite sums to check removable poles.

## 10.7 Characterize difference-equation systems

For y[n]−0.6y[n−1]=x[n], the zero-state rational description is 1/(1−0.6z⁻¹). Causality selects the exterior region, and BIBO stability follows because the unit circle is included. A two-sided stable rational response can have poles with magnitude above and below one, as long as the chosen annulus contains one. The recurrence alone does not specify the boundary condition.

## 10.8 Convert an analog model only after picking what to preserve

Sampling a continuous mode e^(pt) gives (e^(pT))^n. Decaying modes therefore map into the unit disk, but analog frequencies separated by 2π/T map to the same digital angle. Impulse invariance uses such sampled modes, with scaling determined by the sampling convention, and can suffer spectral aliasing. The bilinear substitution s=(2/T)(1−z⁻¹)/(1+z⁻¹) maps the left half-plane inside the unit circle without wrapping, but it warps frequencies: Ω=(2/T)tan(ω/2). Prewarp when a specific cutoff must match.

## 10.9 Carry previous samples with the one-sided sum

In the one-sided transform over n≥0, the delay y[n−1] maps to y[−1]+z⁻¹Y₊(z). For y[n]=0.6y[n−1]+x[n] with x=0 and y[−1]=5, the result is Y₊=3/(1−0.6z⁻¹), hence y[0]=3. Applying the bilateral shift rule to this one-sided calculation would erase the stored state.

## 10.10 Separate algebra, support, and stability

Use the region and poles together, check the unit circle before interpreting a frequency response, and carry initial conditions separately from the zero-state transfer. In analog-to-digital conversion first choose which behavior to match: sampled modes, a frequency landmark, or another design constraint.

## Original practice

**Q:** Does the substitution z=1 show a valid DC frequency response for the causal sequence 2^n u[n]? **A:** No. z=1 is outside the region even though the algebraic formula can be evaluated there.

**Q:** Where does an analog mode p=−1+j3 map when T=0.2? **A:** Radius e^(−0.2) and angle 0.6 radians/sample modulo 2π. A different analog frequency can map to the same angle.

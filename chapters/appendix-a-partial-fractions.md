# Appendix A. Split a rational transform into modes

## A.0 What decomposition does and does not tell you

Divide out any polynomial part first, then expand the strictly proper rational remainder using terms for each pole and its multiplicity. This exposes inverse transform pairs. It does not determine which way a mode extends in time: use the region of convergence for that.

## A.1 Separate continuous-time poles and repeated modes

For distinct simple poles, the coefficient at p is the limit of (s−p)X(s) as s approaches p. With repeated poles use coefficient matching or derivatives. For example, (s+5)/[(s+2)²(s+4)] splits as −1/[4(s+2)] + 3/[2(s+2)²] + 1/[4(s+4)]. Under the causal region Re(s)>−2, the inverse is u(t)[−e^(−2t)/4 + 3te^(−2t)/2 + e^(−4t)/4]. Multiplying through by the denominator verifies the coefficients. A polynomial term in s corresponds to impulses or their derivatives in the distributional inverse.

## A.2 Match discrete-time poles in the delay variable

It is often convenient to use q=z⁻¹ and factors 1−aq. For X=1/[(1−q/2)(1−q/4)], decomposition gives 2/(1−q/2)−1/(1−q/4). In |z|>1/2 this yields u[n][2(1/2)^n−(1/4)^n]. In 1/4<|z|<1/2 the first term instead is left-sided; its coefficient also picks up the minus sign of the inner-region pair. A polynomial in q contributes finitely many delayed impulses rather than derivatives of an impulse.

**Check:** The exterior-region example has x[0]=1, as do the product of the two geometric series and the partial-fraction solution. This check catches some arithmetic mistakes, though not an incorrect region.

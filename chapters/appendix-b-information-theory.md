# Appendix B. Information limits from channel models

## B.1 A memoryless law for discrete signals

A discrete memoryless channel is a stochastic matrix W(y|x), with independent conditional outputs over uses given the transmitted sequence. The binary symmetric channel flips a bit with probability p, so the receiver cannot tell which outputs flipped. The binary erasure channel outputs an explicit erasure with probability ε, so the receiver knows which positions are missing. Both corrupt information, but their likelihood calculations and capacities are different.

## B.2 Entropy separates uncertainty from dependence

In bits, H(X)=−Σp(x)log₂p(x) and I(X;Y)=H(X)−H(X|Y). For a Bernoulli variable, entropy h₂(p) peaks at one bit for p=1/2. For X a fair bit and Y a copy with crossover 1/4, H(Y)=1 but I(X;Y)=1−h₂(1/4)≈0.189. A uniform output need not tell us much about the input.

## B.3 Reliable coding below a capacity threshold

The coding theorem for a discrete memoryless channel makes capacity an operational rather than a purely probabilistic quantity: with increasing block length, all rates below C=max over input distributions of I(X;Y) are achievable with vanishing block error. This omits practical latency and finite-length constraints.

### B.3.1 Small error implies small residual uncertainty per symbol

For a uniform message M and block estimate with error probability Pₑ, Fano's bound gives H(M|Yⁿ)≤h₂(Pₑ)+Pₑlog₂(|M|−1). Dividing by n and using |M|≈2ⁿᴿ explains why a reliable code transfers nearly all nR bits of message information. A small absolute posterior uncertainty is not necessary; only the uncertainty per channel use must approach zero in this step.

### B.3.2 An upper bound via data processing

The Markov chain M→Xⁿ→Yⁿ gives I(M;Yⁿ)≤I(Xⁿ;Yⁿ). The chain rule and memorylessness yield I(Xⁿ;Yⁿ)≤Σ I(Xᵢ;Yᵢ)≤nC even when the code symbols are correlated. Combine with Fano for the weak converse; this argument alone does not show that Pₑ must approach one above capacity.

### B.3.3 Achieve the bound with random coding

Choose codewords independently according to a product input distribution, and decode by joint typicality or information density. A wrong independent codeword meets a typicality threshold with probability roughly 2⁻ⁿᴵ; combining about 2ⁿᴿ such events then vanishes when R<I. For a BSC at p=1/4, fair input gives about 0.189 bits/use; for erasure probability 1/4, fair input gives 0.75. No claim is made that the randomly sampled codebook is easy to store or decode.

### B.3.4 Convert an asymptotic statement into a design check

A target that exceeds capacity under an exact model needs a changed model, rate, resource budget or error objective. A target below capacity is not a promise that a particular short code will work. When comparing proposals, first harmonize whether the rate counts payload or coded channel symbols and whether errors are per bit or per block.

## B.4 Derive capacity for additive white Gaussian noise

With a power-constrained real input X, independent Z∼N(0,N), and Y=X+Z, the maximum information is ½log₂(1+P/N) bits per real dimension. A complex dimension consisting of two equally powered real dimensions, with P and N total complex powers, drops the factor ½.

### B.4.1 Densities and the analog law

For an analog memoryless channel replace the output mass function by a density, keeping mutual information as divergence between joint and product laws. Differential entropy can be negative and changes under rescaling, whereas I(aX;bY)=I(X;Y) for nonzero scalar scales a,b. This is why an absolute differential entropy is not a count of transmitted bits.

### B.4.2 Gaussian signaling meets the upper bound

I(X;Y)=h(Y)−h(Z). At fixed variance, the Gaussian distribution maximizes h(Y); using a Gaussian input independent of Z attains that output distribution. For P/N=3, the real formula gives 1 bit/use and the complex formula gives 2 at the same ratio. A different peak-power constraint can invalidate the Gaussian-optimality claim.

## B.5 View the limit as packing typical noise volumes

A long Gaussian noise vector puts most of its probability near a radius √(nN), and a typical received vector has squared radius about n(P+N). The ratio of representative n-dimensional volumes grows as ((P+N)/N)^(n/2). This intuition explains the log ratio; it is not literally a requirement that every equal-radius sphere fit without overlap.

### B.5.1 Typical noise volume limits concentration of codewords

Each codeword needs a disjoint decoding region carrying nearly all conditional noise probability. Such regions consume volume on the scale of the typical noise set; most probability remains inside a typical output region for power-controlled coding. If P=N, a received-to-noise squared-radius ratio of 2 corresponds to roughly 2^(n/2) distinguishable messages, not 2ⁿ. Use entropy plus data processing for the formal bound.

### B.5.2 Random geometry supports reliable decoding

Most independently drawn power-normalized codewords do not land in the small conditional typical volume around a given received vector. A probabilistic packing argument controls average error with a vanishing overlap probability rather than requiring a worst-case disjoint ball around every message. If operations must tolerate bounded adversarial noise, this average Gaussian argument is the wrong guarantee.

## B.6 Fixed parallel modes and the common water level

[Check the parallel-channel calculation in Python or Rust](../start.md#water-filling-lab).

After reducing independent complex modes to normalized noise floors bᵢ=Nᵢ/|hᵢ|², maximize Σlog₂(1+pᵢ/bᵢ) subject to pᵢ≥0 and Σpᵢ≤P. The active marginal values 1/((bᵢ+pᵢ)ln2) equalize; inactive floors above the water level get zero. For b=(1,2,8) and P=3, the optimum is p=(2,1,0), giving log₂(4.5)≈2.170 bits per vector use. This presumes known static modes and a common budget, not independent per-mode caps.

## B.7 Average information when fading is fast

Eventual reliability can follow ergodic averages if a codeword spans many compatible realizations and the receiver tracks them. The receiver then computes likelihoods conditional on the observed channel. Averages over hypothetical draws are inappropriate when a user's entire block stays in one state.

### B.7.1 One fading coefficient

With receiver CSI, no transmitter CSI and fixed power P, average log₂(1+P|H|²/N) across states for a complex scalar channel. For equiprobable gains 1 and 9 at P/N=1, the average is ½log₂20≈2.161, below log₂6≈2.585 computed using the mean gain. If transmitter CSI permits, power may be adapted subject to its average constraint.

### B.7.2 Fading matrix channels

For a fixed covariance Q and coherent white noise, I(H)=log₂det(I+HQHᴴ/N). Optimize E[I(H)] over valid Q; a symmetry argument supports isotropic Q for iid Rayleigh fading with only CSIR, not for every correlated or line-of-sight matrix law. Two channels can have identical average Frobenius norm yet different rank and capacity.

## B.8 Outage when a block cannot average

In a slow-fading coherent channel, for a given input design report P[I(H)<R] for rate R under the assumed state and constraints. In the ideal conditional-capacity argument this is the fraction of channel states that do not support the target rate, not a finite-length equality for measured block error. State-dependent rate control changes the question; this formulation treats R as fixed across draws.

## B.9 Multiple independently encoded messages

The multiple-access region is a set of joint service points, with each subset constrained by the information in its signals conditional on the rest. Use it to distinguish a capacity gain from redistribution of rate between users.

### B.9.1 Subset bounds extend the coding theorem

For independent user codebooks and fixed memoryless law, rates satisfy Σᵢ∈S Rᵢ≤I(X_S;Y|X_{Sᶜ}) for all nonempty S under a specified independent input law, with optimization and possible time sharing for the general channel. If a sum is infeasible, improving only the decoder for one user cannot make the same sum fit.

### B.9.2 Reach corner rates with cancellation order

In a scalar complex Gaussian two-user channel with equal received SNRs 3, decode user 1 first treating user 2 as noise to get log₂(1+3/4)≈0.807; after known-correct cancellation, user 2 can get log₂4=2. The reverse order swaps the rates. Both reach the log₂7 sum boundary. An actual decoding error can propagate; this calculation assumes the first stage meets its reliability target.

### B.9.3 Fast fading uplink regions

Long codes see the expected conditional information for each subset under the chosen input/state policy. Each subset retains its own bound even if one change in policy improves the largest group's sum. Before optimizing adaptation, say who knows the current state and what power and service constraints each transmitter must obey.

## B.10 Original checks

**Why is the all-zero code compatible with a zero error rate but irrelevant to capacity?** It sends no information; operational capacity concerns the exponential growth of distinguishable messages with length while error goes to zero.

**For an erasure channel with ε=0.1, what happens if the receiver replaces erasures with fair random bits and hides their positions?** This produces a BSC with p=0.05. Capacity drops from 0.9 to about 0.714 bits/use; concealing the mask throws away useful information.

**Can a fixed nonadaptive rate exceed average instantaneous capacity and still be reliable in a coherent ergodic channel?** Not under that fixed input policy and its power constraints; change the policy or resources before applying a different bound.

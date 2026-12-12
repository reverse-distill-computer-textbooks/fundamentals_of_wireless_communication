# 9. MIMO III: reliability, rate growth, and robust codes

## 9.1 Measure rate and error on comparable scales

Slow fading means a codeword may see only one random channel draw. Averaging the instantaneous capacity can therefore predict a rate that fails on a material fraction of blocks. The diversity–multiplexing tradeoff (DMT) compares high-SNR outage or error exponents while increasing the target rate. Use it to compare mechanisms; use finite-SNR outage to size an actual margin.

### 9.1.1 Define multiplexing and diversity gains

Let ρ denote SNR, r = lim R(ρ)/log₂ρ, and d = −lim log Pₑ(ρ)/log ρ. For an outage-limited optimal design replace error by outage. If rate grows by half a bit per doubling of ρ, r=1/2. If errors fall like ρ⁻², d=2 regardless of the log base. At r=0, the endpoint describes fixed positive rate or suitably defined limiting rate families, not the identically zero-rate link.

### 9.1.2 One Rayleigh gain

For unit-average power gain G∼Exp(1), outage at R is P[G<(2ᴿ−1)/ρ]. At r between zero and one, the threshold shrinks as ρ^(r−1), so d=1−r. At fixed R=2 bits/use and ρ=100, outage is 1−exp(−0.03)≈0.0296. The approximation 0.03 is good because the threshold is small, not because Rayleigh fading is itself small.

### 9.1.3 Independent parallel Rayleigh branches

With L independent modes and rate per vector use, normalized capacity scales like Σᵢ(1−αᵢ)⁺ log₂ρ if Gᵢ scales as ρ⁻ᵅⁱ. The joint small-gain event costs exponent Σᵢαᵢ. Minimizing that cost subject to the outage constraint gives d=L−r for 0≤r≤L. If the rate is measured per scalar subchannel use instead, substitute r_vector=L r_scalar. Perfectly repeated gains invalidate the independence calculation.

### 9.1.4 Many transmit antennas, one receive antenna

With nᵗ independent Rayleigh paths, isotropic transmission gives capacity log₂(1+ρ‖h‖²/nᵗ). The sum of independent exponential powers has a near-zero CDF of order xⁿᵗ, giving d=nᵗ(1−r). With three transmit antennas at r=1/2, d=1.5: three paths improve reliability but cannot create three independent observations at a single receiver.

### 9.1.5 Two transmit and two receive dimensions

Two squared singular values contribute separate logs, but they are not independent exponentials. A small determinant can mean one weak singular mode while total matrix energy stays high. The 2×2 curve connects (0,4), (1,1), and (2,0). Example: d=2.5 at r=0.5, not 3 as would result from drawing a line directly between the endpoints.

### 9.1.6 General independent Rayleigh arrays

The coherent iid Rayleigh DMT passes through (k,(nᵗ−k)(nᵣ−k)) for integer 0≤k≤min(nᵗ,nᵣ), with straight segments in between under the usual long-enough-block assumptions for code achievability. A 3×2 link has points (0,6), (1,2), (2,0). Use this as a benchmark for independent rich scattering; a permanently rank-one channel cannot support r>1 even if it uses the same antenna counts.

## 9.2 Protect all channels that are not in outage

An approximately universal code achieves the outage-limited high-SNR exponent without being custom tuned to the fading law, under the criterion's channel model and power normalization. Think in terms of pairwise separations on the modes the receiver can actually see, not unconditional minimum distance alone. This is not a guarantee of uniform finite-SNR error for arbitrary receivers.

### 9.2.1 Scalar QAM as a robust rate-growing family

At average normalized symbol energy of order one, square QAM with M points has squared spacing proportional to 1/M. If M grows like ρʳ, the squared received separation scales like ρ¹⁻ʳG. Whenever the scalar gain exceeds the outage-scale threshold by a positive exponent margin, nearest-neighbor confusion vanishes rapidly. Quadrupling M at a fixed energy budget halves the distance scale; changing the labeling alone cannot prevent that.

### 9.2.2 Product distance across parallel branches

Differences occupying only one coordinate can disappear during a single fade. For L scalar branches, ensure that the product of squared differences across branches is sufficiently large after power normalization; this makes it harder for the channel to erase all usable distinctions outside outage. Toy two-branch comparison: an axis-aligned difference (1,0) has the same Euclidean norm as (1/√2,1/√2), but their squared product distances are 0 and 1/4 respectively. Over a growing constellation, test every nonzero pair; a rotation helpful for one pair may be poor for another.

### 9.2.3 Space–time separation for a single receive dimension

For one receive dimension, control the smallest singular value of each codeword difference matrix; a receiver direction aligned with a null mode otherwise sees no separation. Compare two unnormalized 2×2 differences Δ₁=diag(1,1) and Δ₂=diag(√2,0): both have energy 2, but Δ₁ preserves separation in every transmit direction. Orthogonal space–time constructions can supply this geometry, though their symbol rate and constraints matter.

### 9.2.4 Singular-value products for general MIMO

Let m=min(nᵗ,nᵣ). For normalized differences, a standard sufficient high-SNR criterion requires the product of the smallest m squared singular values to be at least 2⁻ᴿ up to factors whose logarithm is o(log ρ) (for the matching rate and normalization). Full rank for every finite constellation is not enough if the product decays too quickly as the rate grows. In square full-rank designs, a determinant bound makes the product test practical. In a downlink, a robust point-to-point inner code can address uncertainty conditional on the effective user channel, but it does not create transmitter CSI or eliminate inter-user interference.

## 9.3 Further reading route

Read the original diversity–multiplexing result for its iid exponent argument, then work through the approximate-universality condition separating code geometry from fading law. Track the power normalization and units of rate before comparing two formulations.

## 9.4 Original checks

**Why is a zero fixed-rate exponent possible even though instantaneous SNR grows?** A channel with a nonzero probability mass at an all-zero gain has a positive outage floor for every ρ.

**Which mode count is relevant if a 4×4 matrix has singular values (3,2,0,0) in every realization?** Two, not four. Its high-SNR rate slope is two for fixed nonzero singular values and equal power across all transmit coordinates.

**What is lost by reporting only the DMT at r=1?** The leading exponent says nothing about multiplicative constants, implementation latency, and the error difference at a particular finite SNR.

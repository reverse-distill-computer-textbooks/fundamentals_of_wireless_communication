# 7. How an antenna channel acquires independent spatial modes

A matrix with many entries does not necessarily carry many streams. Begin with the geometry of the observed columns, then ask how propagation produced it. All numerical examples below use abstract baseband channels.

## 7.1 Count usable modes in a fixed matrix

The input–output model is y=Hx+z, with white unit covariance for z in what follows. Merely increasing the dimension of x or y does not guarantee the receiver can distinguish independent variations in x.

### 7.1.1 Rotate into parallel channels with the SVD

Write H=UΣVᴴ. Rotate input by V and observation by Uᴴ; orthonormal rotation preserves total power and white noise statistics. Every nonzero singular value σᵢ gives an independent Gaussian mode with power gain σᵢ². With transmitter CSI and a total power constraint, choose nonnegative powers using water filling. For H=diag(2,1), equal powers (1,1) give log₂5+log₂2≈3.322 bits/use; perfectly aligned rank-one H has at most one nonzero term however many antennas appear.

### 7.1.2 Rank is asymptotic; conditioning is practical

Rank determines the high-SNR capacity slope when positive gains stay fixed. A small singular value can still be unusable at practical power. H=diag(1,0.01) is full rank, yet a unit of power on the weaker mode yields under 0.00015 bit/use. A condition number of 100 flags disparate gains, not a universal SNR threshold. Use singular values with the actual noise and budget, not rank alone.

## 7.2 How physical paths form the matrix

For an isolated far-field plane wave, the receiver's array response and the transmitter's response factorize into an outer product. Near-field curvature or paths with distinguishable spatial signatures can break the rank-one restriction. Never apply a plane-wave approximation to an aperture whose relative path differences need the curved-wave model.

### 7.2.1 One transmitter and several line-of-sight observations

An isolated source yields y=hx+z. Correlating with h produces the sufficient scalar in spatially white Gaussian noise; normalize by its norm to get effective power gain ‖h‖². For h=(1,j) and unit source power, combining gives SNR 2; there is still only one input dimension. Phase alignment matters even when magnitudes match.

### 7.2.2 Several transmitters serving one observed dimension

For y=hᴴx+z, transmitter CSI permits power to concentrate along h by Cauchy–Schwarz. If h=(1,1), weights (1,1)/√2 give power gain 2 for one watt of input under normalized units. Weights (1,−1)/√2 are a null. Without reliable transmitter CSI, assume a covariance policy instead of inferring a beam after observing the result.

### 7.2.3 A pair of compact far-field arrays can still have rank one

If inter-element distance variation separates into a receiver-only phase and a transmitter-only phase, then H=αaᵣaₜᴴ and all columns are collinear. One might measure array gain but not spatial multiplexing. Compare all-ones 2×2 H, whose singular values are (2,0), with an identity matrix, whose two modes are equally strong.

### 7.2.4 Widely separated elements can change the phase relation

For separated arrays, exact pairwise distances may not share the far-field factorization. This can create a well-conditioned line-of-sight matrix even with no rich scattering. An abstract normalized phase table with rows (1,1) and (1,−1) divided by √2 has orthogonal columns: it shows the needed phase relation, not a deployment or antenna-spacing recipe. Comparing this with nearly identical phases is a direct way to explain why geographic separation sometimes helps.

### 7.2.5 Two distinct routes can give two dimensions

A direct and reflected route can contribute H=αu₁v₁ᴴ+βu₂v₂ᴴ. A second useful mode requires nonnegligible β and sufficient distinction at both ends. With orthogonal u's and v's and α=1, β=0.2, the power gains are 1 and 0.04; at low power most value remains in the first mode. If v₁=v₂, there is only one input direction regardless of receiver-side separation.

**Spatial-mode checklist.** Distinguish coherent energy combining from independently controllable input–output dimensions. Ask for angular or geometric separation at both ends, then inspect effective singular values at the target SNR.

## 7.3 A fading model that preserves spatial structure

An independent Gaussian entry model is a useful benchmark, not the definition of fading. Represent the path or beam structure before deciding what can be treated as independent.

### 7.3.1 Start from geometry, then randomize what remains unknown

Condition on large-scale propagation quantities first, then model fine-scale coefficients. Arrays with similar power at every element can nevertheless see strongly correlated fades if most energy comes from a narrow directional cluster. Comparing modeled and measured covariance or effective ranks is more informative than checking each element's amplitude histogram independently.

### 7.3.2 Delays and array signatures act together

A discrete wideband model has matrices H[ℓ] per delay: y[t]=Σℓ H[ℓ]x[t−ℓ]+z[t]. Each tap describes directions as well as delay, and the Fourier transform gives frequency-dependent matrix responses. If H[0]=I and H[1]=0.5I, then every mode sees the same frequency-dependent scalar; adding a tap has not created new spatial directions.

### 7.3.3 Change coordinates to spatial frequencies

A regular line array sampled uniformly admits a discrete Fourier beam basis. A wave close to a grid point concentrates near one bin; an off-grid wave leaks among neighboring bins. In a four-element abstract model, steering [1,j,−1,−j]/2 matches exactly one normalized DFT vector. Shift its spatial phase increment off grid and the magnitudes spread. A beam bin is an analysis coordinate, not necessarily a separately resolvable physical path.

### 7.3.4 Express transmit–receive coupling in beam coordinates

If Aₜ and Aᵣ are unitary beam transforms, Hₐ=AᵣᴴHAₜ presents the same map in angular coordinates. It preserves rank and singular values exactly. One bright cell in a beam-domain power map indicates one strong pair of directions; it does not imply every element of H has small power. Sparsity can simplify attribution without modifying channel capacity by itself.

### 7.3.5 Statistical gains need not fill every beam pair

Take a model with many weak, random-phase contributions per resolvable pair; their sum may be approximately complex Gaussian, with pair-dependent variance. Zero-mean Gaussian gains are independent only if the relevant joint covariance is diagonal (assuming jointly proper Gaussian). A single physical path that leaks into two beam bins creates correlated bins; fitting independent Gaussians merely to their marginal variances would conceal this.

### 7.3.6 Separate number of streams from independent fades

Consider a 2×2 beam-domain matrix with entries diag(a,b): it offers two modes almost surely when both random gains are nonzero, but only two independent fading variables in this model. A single stream that can combine many independent fades can be robust without matching the spatial throughput of two simultaneous streams. State whether the measurement is rank, error slope at a fixed rate, or high-SNR rate slope.

**Clustered example.** A four-by-four beam map with two nonzero entries in one row has rank one. Move one entry to an otherwise unoccupied row and column, preserving their magnitudes, and the rank becomes two. A power map's count of occupied bins is not a rank calculation.

### 7.3.7 Spacing is a problem in correlation and directional ambiguity

Closely spaced samples can see nearly identical spatial phases over a narrow spread, keeping correlations high. An enlarged aperture can resolve finer directional differences, but coarse spatial sampling can create aliases, and aperture or angular spread alone does not guarantee independent paths. Work with the modeled spatial covariance; do not substitute a universal spacing threshold.

### 7.3.8 Use iid Rayleigh only when it fits the scenario

The standard rich-scattering model uses independent proper complex Gaussian H entries; each magnitude is Rayleigh. It gives full rank almost surely up to min(nₜ,nᵣ) because rank deficiency requires exact algebraic coincidences on a continuous distribution. A clustered low-rank model is a useful counterexample for experiments. Normalize entry variance and total transmit power before comparing capacities across matrix dimensions.

**Chapter takeaway.** An SVD diagnoses what a matrix can do, while a propagation model explains whether such matrices are plausible.

## 7.4 Where to read next

Use an SVD reference for the algebra and a propagation text for far-field approximations, spatial correlation and angular spectral estimates. Compare beam-domain representations to learned low-rank models only after checking that both preserve the physical power normalization.

## 7.5 Original checks

- **Does a second path imply a second singular mode?** No. It must add a new direction on both sides and not cancel or align with prior contributions.
- **Why can full rank still be nearly rank one for communication?** A mode with very small σ² has negligible SNR at available power.
- **Can an exact unitary angular transform improve conditioning?** No; it preserves all singular values. An approximate truncation may remove modes and changes the problem.

# Appendix A. Decisions and estimates under Gaussian noise

## A.1 Choose a Gaussian representation

Gaussian models let means and second moments determine distributions, but only if joint Gaussianity is justified. They also let orthogonal projections convert a waveform into finite sufficient coordinates under appropriate white-noise assumptions. Start with the real/complex convention and the definition of variance before choosing a likelihood.

### A.1.1 One real Gaussian coordinate

A real N(μ,σ²) variable standardizes to (X−μ)/σ. Its upper tail at μ+a is Q(a/σ), where Q is the standard normal upper tail. If variance is 4 and a=3, the argument is 1.5, not 0.75 and not 3; detector formulas that divide by a variance rather than a standard deviation often have wrong units.

### A.1.2 Real vectors, covariance and whitening

A jointly Gaussian vector with nonsingular covariance K has log density equal, up to constants, to −½(x−μ)ᵀK⁻¹(x−μ). Use a factor K=LLᵀ and solve Lw=x−μ rather than computing an inverse; in whitened coordinates the noise is standard normal. A zero eigenvalue implies deterministic structure, not a singularity to fix by pretending the support is unconstrained.

### A.1.3 Complex vectors and circular symmetry

Use K=E[(X−μ)(X−μ)ᴴ] and complementary covariance E[(X−μ)(X−μ)ᵀ] in the general complex Gaussian model. A proper centered Gaussian has zero complementary covariance and is circular. For Z∼CN(0,N₀), the real and imaginary parts each have variance N₀/2, and E|Z|²=N₀. For a nonproper vector, ordinary complex covariance by itself may omit relevant information: use an augmented or stacked-real representation.

## A.2 Decide among candidate signals

ML chooses the largest conditional density given a signal; MAP adds the log prior to minimize probability of error under equal costs. With correlated common noise, whiten both the observation and every candidate; unequal noise covariance instead changes the quadratic shapes and normalization.

### A.2.1 Real scalar decisions and thresholds

Equal-variance, equal-prior scalar means −1 and +1 have decision boundary zero. With noise standard deviation σ, error is Q(1/σ). For priors p₊ and p₋, the boundary shifts to (σ²/2) ln(p₋/p₊). This is valuable when rare symbols are systematically over-selected by an ML rule; it presumes priors that describe the deployment.

### A.2.2 Vector signal geometry

With equal priors and a common Gaussian covariance, the boundary is a perpendicular bisector in whitened space; pairwise error is Q(d/2), where d is whitened distance. For means (0,0) and (2,0) and covariance diag(4,1), d=1 and pairwise error is Q(0.5). Coordinates orthogonal to the whitened signal subspace carry no further likelihood information in this white Gaussian model.

### A.2.3 Complex signal decisions

For proper circular Gaussian noise with covariance N₀I, a candidate s has log likelihood −‖y−s‖²/N₀ plus constants. With means ±1 on the real axis, only Re y matters and its noise standard deviation is √(N₀/2). Using the full complex variance as the variance of the real projection loses a factor √2 in the Q argument.

## A.3 Estimate a hidden value instead of a class

For squared error, the conditional expectation minimizes average error, whereas MAP maximizes posterior density. An optimal linear estimator is the orthogonal projection onto the linear span of the observations. For jointly Gaussian variables with ordinary real linear estimates or their proper complex counterparts, these methods for mean-square error coincide.

### A.3.1 Noisy scalar observation

For independent X∼N(0,4), Z∼N(0,1), and Y=X+Z, the optimal estimator is 4Y/5 and residual variance is 4/5. When observation noise increases, the estimate moves toward the prior mean rather than blindly following data. The formula depends on modeling X as random; a deterministic unknown may motivate a different estimator and performance metric.

### A.3.2 Vector linear minimum mean-square error

For centered vectors, use X̂=K_XY K_YY⁻¹Y, where the cross covariance gives the dimensions and direction of the mapping. The residual covariance is K_XX−K_XY K_YY⁻¹K_YX. If two observations are exact duplicates, remove redundancy or use a pseudoinverse on their supported subspace rather than interpreting duplicated evidence as independent.

### A.3.3 Proper complex estimation and limits

For jointly proper complex Gaussian X,Y, the same covariance identity holds with Hermitian covariance and cross covariance; the error is orthogonal to every observed coordinate. For complex X, Y improper, the estimator may need conjugated observations too. For example, if Y is proper and X=Y* deterministically, the ordinary covariance E[XY*] vanishes although the stacked-real estimate is exact.

## A.4 Original checks

**What does a singular noise covariance mean for detection?** It indicates noise-free linear relations; candidate means that differ along them may be distinguished perfectly. A naive all-coordinate Gaussian density is not valid.

**Can Gaussian marginals make zero correlation equivalent to independence?** Not by themselves. The implication requires joint Gaussianity.

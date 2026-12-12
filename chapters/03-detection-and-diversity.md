# 3. Detecting one link when its gain fluctuates

Use y=hx+w as the starting point: x is the symbol, h the complex channel, and w proper Gaussian noise with variance N₀. Before decoding, decide whether h is known, estimated, or integrated out. Reliability depends on how many independently faded coordinates distinguish the competing codewords.

## 3.1 Learn what the receiver knows in a Rayleigh channel

For normalized Rayleigh fading, |h|² is exponential with mean one. Conditional and unconditional error probabilities answer different questions: the first depends on one observed gain, the second averages over gains. Rare small gains often determine average error at high SNR.

### 3.1.1 Detect without a phase reference

If h is zero-mean circular Gaussian and unknown to both ends, the distribution of a single y conditional on x depends on |x| only. Two antipodal symbols of equal magnitude then have identical likelihoods. Orthogonal signaling can preserve information without phase: place energy in one of two coordinates, then compare squared magnitudes if their noise levels and priors match.

**Example.** For equal priors and two candidate orthogonal coordinates with received complex values 0.2+0.3j and −0.5+0.4j, compare 0.13 with 0.41 and select the second. Rotating both by an unknown common phase leaves those magnitudes unchanged. Unequal noise or variance requires the actual likelihood rather than an unweighted rule.

### 3.1.2 Detect with a known complex gain

With h known and equal priors, choose x that minimizes |y−hx|². For BPSK this compares the sign of Re{h*y}; multiplying by h* aligns the signal with its known reference. For x=±√Eₛ, conditional BER is Q(√(2Eₛ|h|²/N₀)). Average this function over h rather than inserting mean SNR inside Q.

**Example.** For h=j, x=+1, and y=0.7j+0.2, the raw real projection is 0.2, but the phase-aligned real projection is 0.7. If h=−j for the same observed y, the phase-aligned real projection is −0.7. The orientation is part of the evidence.

### 3.1.3 Use both real dimensions with QPSK

QPSK carries two bits per complex coordinate by choosing signs in both quadratures. Conditional on known h, rotating to the signal reference yields two independent real AWGN decision coordinates. For Gray labeling at fixed energy per bit, coherent QPSK and BPSK have the same conditional bit error in the ideal model; at fixed energy per symbol QPSK has only half the energy available per bit.

**Why / when:** Use the comparison to keep throughput and energy accounting separate. Claiming a free error reduction from packing more bits ignores the normalization.

### 3.1.4 Gain reliability with independent fade evidence

If each of L independent fades must be weak for an event, then near zero the joint probability can scale as εᴸ. For regular Rayleigh cases this leads to diversity order L, the negative log–log slope of error or outage versus SNR at high SNR. Multiple observations driven by the same h may improve effective SNR while leaving the slope unchanged.

**Example.** Two independent normalized powers each below ε have probability (1−exp(−ε))², approximately ε². If the powers are identical copies, the probability is approximately ε. Count independent evidence, not signal copies.

## 3.2 Spread codeword differences in time

If one transmission interval fits within a coherence block, add diversity by making relevant codeword differences persist across independently faded blocks. The available delay budget determines whether time diversity can actually be obtained.

### 3.2.1 Repetition trades rate for simplicity

Send the same information symbol in L intervals and, when the complex gains are known, combine the received copies with conjugate weights. For total energy E over L equal symbols, the resulting SNR is E/(LN₀) times Σᵢ|hᵢ|². This avoids double counting energy while comparing with the uncoded single-use link. Fully correlated copies do not provide the independent-sum tail.

**Worked check.** For L=2 and powers 0.1 and 1.9, the combined SNR at fixed total E is E/N₀. For two copies both stuck at the first gain it is 0.1E/N₀, no matter how well the receiver phase aligns them.

### 3.2.2 Select codeword differences, not copies

For each pair of distinct codewords, note which independent fades multiply nonzero coordinate differences. Maximize the smallest number of such fades to improve the slope; among equally diverse pairs, avoid tiny products of nonzero coordinate distances, which can weaken the coding gain. Repetition achieves diversity but spends all coordinates on one scalar decision. Rotated multidimensional constellations or other codes can increase rate while managing the difference pattern.

**Worked check.** On two fades, codewords (0,0) and (1,0) differ only in the first coordinate and can collide when that fade is small. Codewords (0,0) and (1,2) differ in both coordinates. This pair is protected by both fades, but an entire code is judged by its worst pair.

**Case study: interleaving in a slotted design.** The chapter's GSM example illustrates spreading code symbols among bursts so a short loss affects part of several codewords, rather than all of one. Wider spacing increases the chance of distinct fades and consumes buffering and latency. Interleaving does not itself add redundancy and cannot fix a fade lasting throughout the entire spread.

## 3.3 Make antenna paths useful

Resolve what extra antennas provide in a model: independent observation noise, distinct fade realizations, independent matrix modes, or some combination. Physical antenna count alone distinguishes none of these.

### 3.3.1 Combine receive branches coherently

For yᵢ=hᵢx+wᵢ and independent branch noises of equal variance, maximum-ratio combining forms Σᵢhᵢ*yᵢ, giving output SNR EₛΣᵢ|hᵢ|²/N₀. The gain weights suppress noisy weak paths rather than dividing every branch by a nearly zero coefficient. With correlated or unequal noise use the inverse noise covariance in the weights instead.

**Example.** h=(1,j) and y=(1.2,0.8j) give combined numerator 2.0; an unweighted complex average leaves both quadratures. After amplitude normalization by Σ|hᵢ|²=2 the decision statistic is 1.0.

### 3.3.2 Code across transmit antennas without phase feedback

Two antennas can emit an orthogonal space–time block: the first time uses (s₁,s₂); the next uses (−s₂*,s₁*). If both path coefficients stay fixed during the two slots, conjugating the second observation turns the effective columns into orthogonal vectors of equal norm. Each symbol can then be decoded by a separate scalar metric. For equal total transmit power, scale each slot's pair compared with a single-antenna launch.

**Why / when:** This is a diversity strategy when the receiver knows both gains but the transmitter does not. It sends two symbols across two slots, not two independent streams per slot. Channel variation across the pair breaks exact orthogonality.

### 3.3.3 Compare two-antenna multiplexing with diversity

A 2×2 channel H maps two transmit coordinates into two receive coordinates. A full-rank H with adequate singular values supports separating two independent inputs, but the weak singular direction in a near-rank-one H may amplify noise. An orthogonal transmit code with two receive branches can instead use all four path powers for diversity when these paths fade independently.

**Worked check.** For H=diag(1,0.1), sending an independent symbol through each direction yields a 100-fold power-SNR ratio between them at equal energy. Noise amplification under linear inversion cannot be judged by matrix rank alone. Here full rank says the modes exist; their strengths say whether using both is prudent.

## 3.4 Turn echo dependence into frequency diversity

A wide signal can see different gains across its bandwidth. Diversity is earned only if a data decision depends on multiple distinct channel features; occupying a wide band with independent unprotected symbols does not ensure that.

### 3.4.1 Depend on more than one fade

Delay taps cause spectral selectivity, so bands separated by enough frequency may not fade together. A code spanning separated tones can avoid depending on a single notch; neighboring tones within the coherence bandwidth often give correlated evidence.

**Example.** For h=[1,1], H(0)=2 and H(π)=0 in normalized radians/sample. Those tones see very different gains, but for general random h their joint statistics depend on the joint law of the same two taps.

### 3.4.2 Equalize a single carrier with channel memory

When delayed replicas overlap, a sampled observation is a weighted sum of current and previous symbols. A sequence detector can search a trellis indexed by the relevant previous symbols; a linear equalizer is cheaper but inverting a spectral notch boosts noise. MMSE filtering trades residual interference against noise, rather than insisting on exact inversion.

**Worked check.** In y[k]=x[k]+0.6x[k−1]+w[k], possible previous BPSK values shift the current noiseless mean by ±0.6. A correct joint detector evaluates plausible sequences, not independent threshold decisions as if every mean were exactly ±1.

### 3.4.3 Distinguish delayed replicas of a spread symbol

Multiplying one symbol by a known chip waveform produces several delayed receiver signatures over a dispersive channel. A bank of correlators can resolve well-separated replicas and coherently combine their evidence, often called RAKE combining. Correlated chip shifts, channel-estimation error, and shared interference change the optimal combining rule.

**Why / when:** Use the signature view when paths are resolvable at the chip scale and the chip sequence has useful autocorrelation. A processing-gain budget is not the same as an increase in independently faded paths.

### 3.4.4 Diagonalize a block with a cyclic prefix

[Run the cyclic-prefix and DFT lab](../start.md#prefix-and-tones-lab).

Prepend the final ν samples of a block as a cyclic prefix. If ν covers channel memory and coefficients stay essentially fixed through the block, dropping the prefix makes the remaining finite-block convolution circular. Its DFT is multiplication by the gain on each tone. Per-tone equalization is straightforward under these assumptions, but collecting frequency diversity still requires coding across tones.

**Example.** A 64-sample useful block with 8 prefix samples spends 8/72≈11.1% of transmitted sample time on the prefix; this protects delays through 8 samples in the ideal synchronized model. Motion and imperfect alignment can also break the diagonal model.

**Compare methods.** A trellis equalizer handles ISI jointly in the time domain; a correlator bank gathers resolvable replicas; a cyclic prefix and DFT convert a block into scalar tone channels. Choose based on delay spread, channel tracking, allowed overhead, and decoding complexity.

## 3.5 Subtract the cost of knowing the channel

Diversity schemes often assume tap gains that a detector must actually estimate. Every independently unknown coefficient consumes observations; increasing the number of paths does not guarantee a net gain under fixed pilot energy and coherence duration.

### 3.5.1 Compare energies of spread candidate waveforms

For an unknown complex gain and equal-energy candidate signatures, noncoherent testing can compare matched-filter energies under isotropic noise. With several independently unknown resolvable equal-statistics paths, sum the appropriately normalized projection energies; if tap powers or covariances differ use the likelihood for that model. Treat overlapping signatures jointly to avoid counting correlated noise as independent evidence.

**Why / when:** Useful when the phase reference cannot be learned reliably but transmitted alternatives produce different observable energy patterns. It cannot recover an isolated phase-only change erased by a circular unknown gain.

### 3.5.2 Spend pilot energy where estimation will help

For known pilot vector p within a flat block, least-squares solves ĥ=pᴴy/‖p‖². Its error variance under independent Gaussian samples is N₀/‖p‖². Under a Gaussian prior, MMSE estimation shrinks the least-squares estimate toward the prior mean. Even a good pilot estimate at the start of a block may decay in relevance as t advances.

**Example.** Four unit-energy pilots at N₀=0.2 give LS variance 0.05 if the gain is fixed and noise samples are independent. With one unit-energy pilot it is 0.2. Holding total pilot energy fixed would erase this particular four-versus-one advantage.

### 3.5.3 Count observations per unknown parameter

Receive branches learn separate gains from simultaneous observations; transmit antennas need distinguishing pilot patterns so their contributions can be separated at each receiver. A frequency-selective model may estimate a small number of delay taps and infer frequency gains jointly. Learn the channel where needed for the detector, not independently in every subcarrier if a short-tap model is accurate.

**Worked check.** If two transmitters send the identical pilot sequence, a single receiving branch sees their summed gain, not each one. Two linearly independent pilot sequences make the two gains identifiable in the noiseless model; noise then sets the conditioning requirement.

## 3.6 Read the references by assumption

Coherent versus noncoherent detection changes what is conditioned on; interleaving and spatial coding change the distribution of codeword differences across fades; equalization and OFDM change where channel memory appears. Before comparing historical receivers, identify which assumptions are theoretical conveniences and which are implementation constraints.

## 3.7 Try original exam checks

- **Why does averaging x's error at E|h|²=1 exaggerate reliability?** It discards deep-fade realizations; conditional error is nonlinear in the gain. Numerically integrate over |h|² or analyze the tail.
- **Two receive branches have independent noise but h₂=h₁. Does ideal combining still help?** Yes, there is array/SNR gain, but not a second independently faded branch. Their low-SNR events are common.
- **All OFDM symbols are uncoded and one tone lies in a persistent notch. Are packets diverse because there are many tones?** No. Each symbol still depends on its own tone. Coding across well-separated tones can move a data decision onto multiple fades.
- **A two-slot transmit code loses orthogonality after its gain drifts. Is equalizing by the old gain sufficient?** No. Its effective channel matrix must reflect both slots, with a joint detector or a code/estimator adapted to changing gains.

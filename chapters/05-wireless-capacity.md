# 5. What rate can the wireless channel support?

A capacity number is meaningful only with a channel model, a power convention, a statement of channel knowledge, and a delay scale. Write those beside every rate. We count one complex symbol as one use, put the total complex-noise variance at N₀ per use in the discrete model, and use log₂ unless stated otherwise.

## 5.1 Reliable transmission in white Gaussian noise

For y=x+w, with independent circular complex Gaussian noise of variance N₀ and average symbol energy P, the capacity is C=log₂(1+P/N₀) bits per complex use. Rates less than C permit vanishing block error for a sequence of sufficiently long codes under the model. This neither promises zero error at a fixed length nor says an arbitrary code can operate at C. For one *real* Gaussian coordinate with power P and noise variance σ², the analogous expression is ½log₂(1+P/σ²) bits per real use.

**Why / when:** Use this as a reference when impairments really are well approximated as additive white noise. When quoted SNRs come from different noise bandwidths, first normalize them to the same dimension convention.

### 5.1.1 Repeating protects one symbol but leaves dimensions unused

Sending the same symbol over n independent Gaussian noise observations lets a coherent receiver sum them, increasing the effective SNR n-fold at fixed per-use power. It does not send n independent symbols. If the symbol is one binary choice, its rate is 1/n bit per use, even while error shrinks. A long code can instead choose from exponentially many full-dimensional waveforms while still keeping decision regions apart.

**Try it.** Four repetitions of a binary symbol initially at −3 dB per use yield a total combined SNR of about 2 in linear units. The resulting scheme still carries 0.25 bit/use. It provides a robust baseline, not evidence of Gaussian capacity.

### 5.1.2 Why volume ratios give the logarithm

For a long n-dimensional complex block, the noise norm concentrates near √(nN₀); received vectors under an independent zero-mean Gaussian input concentrate near √(n(P+N₀)). Since there are 2n real coordinates, the rough volume ratio of those two balls is [(P+N₀)/N₀]ⁿ. Taking log₂ and dividing by n gives log₂(1+P/N₀). This is geometric intuition, not a proof that arbitrary equal balls tile space. A proof handles probabilistic decoding and the tails separately.

**Try it.** At P=N₀, the characteristic received radius is √2 times the noise radius. Doubling the block from n=10 to n=20 squares the volume ratio in this idealized reasoning; the predicted rate per dimension grouping remains one bit per complex use.

**Code design and reliability:** A finite alphabet, effective error-correction code, and feasible decoder may approach the Gaussian bound at a useful SNR; real coding gains depend jointly on rate, length, modulation and target error. To compare implementations, fix delay and decoding resources as well as the target error. An asymptotic C does not compare frame-error rates at a single block length.

## 5.2 Power and bandwidth are different resources

A continuous-time channel has a budget in watts and hertz, not just a per-symbol noise number. If signal power is fixed, adding degrees of freedom makes each one weaker. Whether bandwidth or power limits throughput depends on where the system lies on that trade.

### 5.2.1 Count a bandlimited channel's dimensions

Under the convention of W complex uses per second and in-band noise power N₀W, the ideal rate is C=W log₂[1+P/(N₀W)] bit/s. It follows from sampling a suitably bandlimited representation into normalized coordinates. Real passband counting gives the same result when pairs of real dimensions and the noise-density convention are kept consistent.

**Try it.** At W=2 MHz and P/(N₀W)=3, the rate is 4 Mbit/s. If fixed received power and noise density are spread over 4 MHz, SNR falls to 1.5 and the bound becomes 4 log₂(2.5) ≈ 5.288 Mbit/s, not 8 Mbit/s.

### 5.2.2 Distinguish the wideband and narrowband regimes

At low SNR per dimension, log₂(1+x) ≈ x/ln(2). More spectrum with fixed power gives diminishing gains and the AWGN rate approaches P/[N₀ ln(2)]. At high SNR per dimension, doubling power adds only about one bit per use, so extra dimensions may have greater value. The asymptotic AWGN minimum E_b/N₀ is ln(2), about −1.59 dB; that limit does not include packet overhead, synchronization, channel uncertainty or decoding energy.

**Why / when:** Compare derivatives, not just peak nominal rates, when deciding whether bandwidth or signal power is scarce. Doubling P in the wideband regime nearly doubles rate; doubling P at SNR=31 moves efficiency only from 5 to log₂(63)≈5.98.

**Reuse as a resource trade:** A reuse fraction f replaces W by fW and changes both the in-band interference and noise. A two-design classroom example, at the same total W: full reuse with SINR 3 yields 2W bit/s; one-half reuse must reach SINR 15 just to tie. Compare edge rates, not average interference alone; at light load wide reuse can pay because noise dominates, while different loading can reverse the result.

## 5.3 Turn fixed linear channels into Gaussian coordinates

A fixed known linear map can be diagonalized, or its useful component extracted, before applying the scalar bound. This requires tracking the noise covariance. If the transform is unitary and the noise white, its coordinates remain independent. In a colored-noise model, whitening precedes the relevant projection.

### 5.3.1 One transmit stream and several observations

For vector y=hx+w with white noise, the normalized projection onto h is sufficient for x because the perpendicular components are independent noise. Maximal-ratio combining weights each branch by the conjugate of its gain when noises have identical variance. The resulting SNR is P‖h‖²/N₀.

**Try it.** With gains (1, 2i) and P/N₀=2, the combined SNR is 10 and the capacity is log₂(11). This is an array gain for one transmit stream, not two separately transmitted streams.

### 5.3.2 Several transmit coordinates and one observation

For y=hᴴx+w and a known nonzero h at the transmitter, choosing x parallel to h concentrates all energy into the only direction observed by the receiver. Cauchy–Schwarz bounds the effective gain by ‖h‖, with equality for that beam. The same scalar capacity formula follows under a single total power constraint; separately limited transmit coordinates change the optimization.

**Try it.** With h=(1,−1), the equal-weight vector (1,1)/√2 lies in the receiver's nullspace. Using (1,−1)/√2 instead gives gain √2. Equal per-branch powers alone do not guarantee coherent gain; phase matters.

### 5.3.3 A dispersive channel and power allocation across tones

[Run the parallel Gaussian water-filling lab](../start.md#water-filling-lab).

In a long FFT block (or a cyclic-prefix model with its overhead accounted separately), a time-invariant convolution becomes scalar subchannels indexed by frequency. On equal-use tones with gains gᵢ and equal noise variance N₀, set bᵢ=N₀/|gᵢ|². Maximize Σ log₂(1+pᵢ/bᵢ), subject to pᵢ≥0 and Σpᵢ=P. Each occupied tone has the same marginal rate gain 1/[(bᵢ+pᵢ)ln(2)]. Thus pᵢ=max(0,ν−bᵢ), where the common level ν spends the budget. A zero-gain tone has infinite effective floor and gives no rate benefit.

**Why / when:** Use water filling for known deterministic gains and a single total power budget. Per-tone masks, discrete modulation orders, or unknown gains change the answer. This allocates **power**, not new dimensions, and assumes sufficiently long codes; a summed capacity must be normalized by time or total uses before comparing to a per-Hz number.

**Try it.** For floors (1,3,5) and budget 4, only the first two tones activate with level 4 and powers (3,1,0). The total is log₂(4)+log₂(4/3)≈2.415 bits per parallel use. At budget 6, their common level just hits 5; the third gets strictly positive power only above that budget.

## 5.4 Choose a rate criterion for a changing channel

Let G=|h|² be random. A code trapped in one state has a different reliability criterion from a long code interleaved across many independently varying states. Receiver knowledge permits coherent decoding; transmitter knowledge permits adaptation. Neither implies the other.

### 5.4.1 Slow fading produces an outage probability

If h is fixed throughout a codeword and the transmitter chooses one rate without knowing h, the random supported rate is log₂(1+ρG). For target R, outage is Pr(G < (2ᴿ−1)/ρ), with equality convention immaterial for a continuous gain. In unit-mean Rayleigh fading G is exponential: outage is 1−exp[−(2ᴿ−1)/ρ]. If the distribution reaches arbitrarily near zero, no positive fixed rate has vanishing outage at finite ρ in this model.

**Try it.** At rate 2 bits/use and ρ=10, the threshold is G=0.3 and outage is about 25.9%. A perfect code in a fixed state with G=0.25 cannot make the outage disappear; noise realizations alone are not the limiting randomness.

### 5.4.2 Independent receivers reduce the chance of a simultaneous fade

With white branch noise, perfect receiver channel knowledge and MRC, the supported rate uses G_sum=Σ|hᵢ|². For L independent unit-mean exponential gains, G_sum is gamma distributed with shape L. At a fixed target R>0 and high ρ, the small-threshold outage scales as [(2ᴿ−1)/ρ]ᴸ/L!, giving slope L on a high-SNR log–log plot. Correlated gains can reduce the effective diversity; the count of antennas is not itself the exponent.

**Try it.** For threshold 0.3, two independent equal-quality branches give outage 1−exp(−0.3)(1+0.3)≈3.69%, compared with 25.9% for one branch. This comparison holds transmit power and per-branch noise fixed, so it includes array effects as well as diversity.

### 5.4.3 With unknown gains at transmit, spread energy instead of phasing it

For an isotropic slow-fading MISO channel with receiver-only channel knowledge, an equal-power covariance across L transmit coordinates is a standard transmit-diversity choice. The instantaneous Gaussian benchmark for that covariance uses effective SNR (ρ/L)Σ|hᵢ|². A space–time code makes the receiver combine independent paths; a suitable two-transmit orthogonal design can illustrate this without channel feedback. With transmitter CSI, coherent beamforming instead uses ρΣ|hᵢ|². Both share the fade-order gain in the independent model but have different effective SNR constants.

**Try it.** Under the same normalized total transmit power, L=2, G_sum=2, and ρ=4 gives effective SNR 4 for isotropic transmit covariance but 8 for perfect transmit beamforming. This factor is not an extra diversity order. Choice of covariance at a specified outage operating point is a separate optimization; symmetry alone does not make every objective identical.

**Receive versus transmit diversity:** Adding receive branches in the ideal SIMO model does not divide the original emitted energy. Adding transmitters without CSI usually divides a fixed power budget. Compare the slope of outage and the horizontal SNR shift separately.

### 5.4.4 Code across time or frequency to average independent fades

If one codeword spans L independent state blocks or tone groups of equal duration, a fixed-power Gaussian benchmark supports the mean of log₂(1+ρGᵢ) across the groups, not the log of their mean power. One code can redistribute decodable information over the dimensions seen by the receiver. Separately coding each group at an identical fixed rate instead makes failure of any group potentially fatal to the message.

**Try it.** Suppose two groups support 0.5 and 3.5 bits/use and each gets half the uses. A joint code targeting 1.5 bits/use is below the average 2. Separate rate-1.5 pieces fail on the first group, regardless of the second's surplus. If fades are entirely correlated, spreading a codeword across nominal groups buys no independent diversity.

**Parallel outage rule:** Use the probability that the resource-weighted average support falls below the target. It is neither the mean component outage nor, in general, the probability any component falls below the full target.

### 5.4.5 Fast fading can make the average rate operational

When the code spans many realizations of a stationary ergodic channel, independent noise, receiver CSI and constant transmit power give C=E[log₂(1+ρG)]. Long interleaving is an assumption, not something inferred from a site measurement averaged over many disjoint packets. Jensen's inequality gives C≤log₂(1+ρE[G]); computing at mean SNR usually overpredicts.

**Try it.** Let G be 0 or 2 with equal probability and ρ=1. The coherent ergodic rate is ½log₂(3)≈0.792 bit/use; the mean-gain shortcut predicts 1. A short code trapped in G=0 still fails at every positive rate. A larger mean gain alone is not sufficient to choose the better serving model.

### 5.4.6 Gain knowledge at transmit allows state-dependent choices

Under an average-power constraint with current transmitter and receiver CSI, maximize E[log₂(1+G p(G)/N₀)] while E[p(G)]≤P. The same equal-marginal-gain argument gives p(G)=(ν−N₀/G)⁺ on nonzero gains: spend energy in good states, possibly stay silent in poor ones. If a delay-limited target requires the same instantaneous rate in every state, channel inversion instead asks for p(G)∝1/G and may need unbounded average power. With exponential G, E[1/G] diverges near zero. Truncated inversion accepts an explicit outage; delayed or noisy feedback also changes the usable strategy.

**Try it.** For equiprobable gains 0.5 and 2, N₀=1 and average P=0.5, effective floors are 2 and 0.5. The latter can use p=1 while the lower gain uses zero: average rate ½log₂(3)≈0.792. Constant p=0.5 instead gives [log₂(1.25)+log₂(2)]/2≈0.661. This ignores variation limits and feedback costs.

**Historical case: IS-856.** The book contrasts raising transmit power to preserve a fixed rate with selecting a rate from a discrete menu under fairly steady transmit-power use on the historical downlink. Mobiles estimate conditions using a pilot and feed back a requested rate; scheduling decides whose request can be served. Stale reports or coarse menus make continuous-state capacity a benchmark rather than a measured throughput prediction. See the [author-hosted chapter](https://web.stanford.edu/~dntse/Chapters_PDF/Fundamentals_Wireless_Communication_chapter5.pdf) for the historical protocol details.

### 5.4.7 Handle selectivity in frequency and time together

Treat an adequately guarded FFT symbol as a bank of tones with state hᵢ(t). At fixed power per tone, a code spanning many tones and long time averages their log-support; state-informed allocation can use both time and frequency under the budget. Over a short block, use the distribution of the sum instead. Adjacent tones may share the same random taps, so independence cannot be inferred merely by counting FFT outputs.

**Try it.** If two tones each support 0 or 3 bits/use equiprobably, independently for the whole block, the average is below 1 bit/use only when both are weak, probability 1/4. If their states are perfectly correlated, the marginal histogram is unchanged but outage rises to 1/2.

### 5.4.8 Reframe fading from defect to resource

If a packet cannot wait and the transmitter cannot adapt, fades mostly create outage. If coding spans independent states, the packet can use stronger dimensions to carry information that weaker ones lose. If rate, time or power choices have timely feedback, favorable states become opportunities. This reframing is useful only after specifying whose delay or fairness might deteriorate as service is deferred.

**Chapter takeaway:** Identify the resource being constrained (energy, power, Hz, time); write the supported rate conditioned on channel knowledge; and decide whether to compare a worst-side quantile (outage), a long-code expectation (ergodic capacity), or a fixed channel's deterministic bound. Optimizing one of these does not necessarily improve the others.

## 5.5 Where to read next

Use Appendix B for the information-theoretic basis of the Gaussian capacity expression and the reliability criterion; use Chapter 3 for receiver error curves and Chapter 6 for rate choices shared across users. Correlate any historical numerical comparison in the original chapter with its own fading and load model: an interference-aware rate, an ideal AWGN rate, and an application throughput are three different quantities.

## 5.6 Original exam checks

**A team reports that 20% outage and 20% raw bit error are interchangeable. What is wrong?** Outage measures the fraction of channel blocks whose support falls below a target under an asymptotic coding model. It says nothing about how many bits are wrong in those blocks, nor what errors remain in decodable blocks at finite length.

**A narrow tone has a floor of 9 and the other has a floor of 2. With budget 5 does the weak tone receive power?** No. All 5 goes to the strong tone, which reaches level 7, below floor 9. At total power 7 the weak tone is exactly at activation threshold; only larger budgets allocate positive power to it.

**Why can adding 32 nearby FFT tones fail to buy independent diversity?** They may all lie within one coherence band and share one effective fade. Dimensionality counts distinct symbol opportunities; diversity counts independently variable channel conditions.

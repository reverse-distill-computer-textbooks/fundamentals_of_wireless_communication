# 2. From physical paths to sampled channels

Follow each transformation: distance becomes delay and carrier phase, the received sum becomes complex lowpass data, and measurable time/frequency scales tell you when channel coefficients can be reused.

## 2.1 Model the paths before picking a distribution

For a classroom propagation model, associate path i with delay τᵢ(t)=dᵢ(t)/c and real or complex amplitude aᵢ(t), including path loss and reflection effects. Summing delayed replicas is linear in the transmitted signal even though the delays can vary with observation time. Knowing the exact geometry is rarely necessary, but the sketch predicts relationships a statistical model should respect.

### 2.1.1 One fixed path in free space

In the far field with fixed antennas, the Friis received-power ratio is GₜGᵣ(λ/(4πd))². Antenna gains here are power gains, and field amplitude falls roughly as 1/d. The associated delay is d/c. Use the relation as a reference case when there is a clear isolated path and the antennas are in the far field, not as a universal indoor propagation law.

**Example.** Doubling d gives one quarter the power (about −6 dB), one half the field amplitude, and twice the propagation delay under this model. Neither path loss nor delay is entered as an independent random fade in this example.

### 2.1.2 Movement along a single path

As distance changes, carrier phase −2πf_c d(t)/c changes. Its rate contributes Doppler f_D=−(f_c/c)d′(t), with a positive shift for approach under this sign convention. Transverse motion can have almost zero instantaneous radial speed even when the total motion is substantial.

**Example.** At wavelength 0.25 m, closing at 1 m/s gives +4 Hz. At the instant the same motion is orthogonal to the path, it gives 0 Hz. Use the instantaneous derivative for short intervals; curved trajectories need not produce a single fixed offset.

### 2.1.3 An echo off a stationary wall

A specular reflection can be sketched as a path from an image source. At a given frequency, addition is complex: H(f)=a₀e⁻ʲ²πᶠτ⁰+a₁e⁻ʲ²πᶠτ¹. A modest reflection can create a pronounced notch when it is out of phase and comparable in amplitude. Incorporate any reflection coefficient phase in aᵢ rather than assuming that all reflections invert the signal.

**Example.** After factoring out common phase, equal amplitudes with relative phase π sum to zero. At relative phase zero they sum to twice the amplitude (four times the single-ray power). Adding the powers without phase would predict neither result.

### 2.1.4 A wall echo while the receiver moves

Changing locations changes both direct and reflected path lengths; their radial rates generally differ. After factoring out the first path, the relative phase rotates at their Doppler difference. This produces time-varying received power even on a narrowband link with constant component magnitudes over the measurement window.

**Example.** For two equal terms with residual Dopplers 0 and 5 Hz, the envelope repeats every 0.2 s. It is not a channel with a single 2.5 Hz oscillator shift, since the envelope also rises and falls. Use multiple rates when trajectories of different rays diverge.

### 2.1.5 Near-ground direct and reflected paths

At long horizontal range d, with heights hₜ and hᵣ above an ideal planar reflector, the reflected path exceeds the direct path by approximately 2hₜhᵣ/d. If the signed reflected amplitude approaches the negative of the direct amplitude, then the combined amplitude has a further factor proportional to that small phase difference. This gives an approximate d⁻⁴ power regime rather than d⁻² under the ideal assumptions.

**Why / when:** Use this as a check on when destructive interference can dominate a range trend, not as a universal terrain rule. Rough ground, different reflection coefficients, or another dominant path can change both the crossover and the slope.

### 2.1.6 Separate average path loss from shadow and small-scale fading

An empirical model writes mean received power proportional to d⁻ⁿ over a fitted region, multiplies it by a slow obstruction factor, then models fast local fluctuations separately. Gaussian variation in dB corresponds to lognormal variation in linear power. Specify which quantity is averaged, since averaging dB and converting back does not generally give the arithmetic mean power.

**Example.** With n=3, doubling distance changes the nominal budget by −10·3 log₁₀2 ≈ −9.0 dB. An added 6 dB obstruction is a separate factor; neither tells whether the instantaneous multipath sum is near a local null.

### 2.1.7 Multiple moving relative geometries

An ensemble of rays has joint delay, angle, and Doppler structure. Observing at one time primarily reveals a delay profile, while observing over time reveals changing path phases and coherence. One reflector can change many neighboring spectral samples together; do not assign independent gains to all bins by default.

**Example.** Three components arrive at delays of 0, 0.15, and 0.9 μs with Dopplers −10, −10, and +10 Hz. There are three delays, but only two distinct Doppler frequencies here. Geometry can create such shared motion even if the delays are distinct.

## 2.2 Choose an equivalent input–output model

The aim is to preserve statistics seen at the receiver while discarding unnecessary carrier oscillation. Use the same normalization for pulse energy, coefficients, and noise throughout the transition to discrete samples.

### 2.2.1 Time-varying convolution

Write y(t)=∫h(t,τ)x(t−τ)dτ+w(t) with h(t,τ)=Σᵢaᵢ(t)δ(τ−τᵢ(t)) for idealized paths. The first argument is observation time and the second is delay. When coefficients and delays remain fixed, the model reduces to ordinary convolution; slow movement lets you approximate it as fixed within a short interval. Instantaneous Fourier response in delay is not an overall frequency-domain multiplier for an arbitrarily fast time-varying system.

### 2.2.2 Keep I and Q, not the carrier cycles

Use a complex envelope u(t) so the real passband signal is Re{u(t)eʲ²πᶠᶜᵗ}, optionally rescaled for unit energy. Applying path delay τ gives envelope u(t−τ)e⁻ʲ²πᶠᶜτ. That phase can vary sharply even when the envelope delay is too short to resolve. In a narrowband single-tap approximation you may ignore relative delays inside u but cannot generally ignore their carrier phases.

**Worked check.** If f_cτ=1/4 and u(t−τ) is locally constant, a path rotates the envelope by −90°, sending 1+j to 1−j. No carrier samples are required to model that rotation.

### 2.2.3 Pulse shaping and sampled delay taps

Transmit symbols on a pulse basis, pass shifted pulses through the analog channel, then project onto the receive basis. In a blockwise static model the result is y[m]=Σₗhₗx[m−l]+w[m]. A path at a fractional symbol delay generally contributes to several taps, according to the combined pulse response; it is not rounded to the nearest index. Tap values also depend on how transmitter and receiver filters are chosen.

**Discussion: count dimensions, not ADC readings.** Roughly WT complex degrees of freedom fit in a complex-baseband bandwidth W over interval T, with edge effects. A real passband representation has the corresponding roughly 2WT real dimensions. Oversampling may ease implementation, but doubling ADC samples does not double independent signal dimensions. Compare dimensions only after checking whether W denotes full complex bandwidth or a one-sided real lowpass limit.

### 2.2.4 Project noise along with the signal

Proper white complex Gaussian noise with variance N₀ per orthonormal complex coordinate has independent real and imaginary parts of variance N₀/2. In discrete projections onto nonorthogonal or oversampled functions, even white analog noise can produce a nondiagonal covariance. A receiver can whiten that covariance or fit a detector using it directly.

**Example.** Two real unit-norm filters with inner product 0.4 applied to white Gaussian noise yield output correlation coefficient 0.4. The two outputs are Gaussian but not independent; calling each output “white noise” does not make the pair independent.

## 2.3 Determine where one estimate stops applying

Delay and Doppler imply different limitations. Test frequency flatness by comparing signal bandwidth with coherence bandwidth; test whether gains stay fixed by comparing processing time with coherence time.

### 2.3.1 Motion limits coherent time

Doppler spread measures the separation among path Dopplers, not the maximum common shift. Coherence time is on the order of the inverse spread, with constants depending on the correlation cutoff and model. A common frequency offset can be tracked, while differential Doppler changes the pattern being tracked.

**Example.** A 40 Hz spread gives an order-of-magnitude scale around 25 ms. A 0.5 ms estimation-and-detection interval is short relative to this figure; a 150 ms block should not casually assume the same tap value throughout.

### 2.3.2 Echo span limits coherent bandwidth

Two frequencies separated by Δf accumulate different relative ray phases by 2πΔf·Δτ for delay separation Δτ. Thus coherence bandwidth is on the order of 1/delay spread, with a threshold and a power-delay-profile convention needed for a numerical rule. Larger bandwidth makes it easier to resolve distinct echoes and harder to justify a single flat coefficient.

**Example.** A 1 μs echo separation produces π extra relative phase across 0.5 MHz. A 10 kHz subband changes that phase by only 0.063 radians. This sketches why narrow subbands can be individually flat even if the whole channel is selective.

## 2.4 Use statistics to represent unknown details

A statistically useful model predicts ensembles such as received-power distributions, correlation times, and fade coincidences. No one fading distribution automatically supplies the tap correlations or the channel knowledge available to the receiver.

### 2.4.1 Choose the ensemble deliberately

A model can condition on location, motion, obstacles, or a measured power delay profile and randomize only unresolved ray phases. Do not pool environments indiscriminately: the mixture may not obey the assumptions of any single component. Use repeatable measurements and name the spatial, temporal, and bandwidth averaging scales.

**Check.** If indoor and clear outdoor measurements differ mostly in mean received power, fit or condition on that difference before interpreting the residual as fast fading. Fitting one broad Rayleigh law to the entire pooled power histogram obscures the distinction.

### 2.4.2 Rayleigh when no mean term dominates, Rician when one does

Many small, independently oriented phasors can yield h approximately proper complex Gaussian with zero mean. Its envelope is Rayleigh and its squared magnitude exponential. Adding a deterministic or conditioned dominant term μ yields a Rician envelope. A common parameter is K=|μ|²/E|h−μ|². These describe the marginal envelope, not how quickly it changes.

**Example.** For normalized Rayleigh power E|h|²=1, the probability below one tenth of mean is 1−exp(−0.1)≈9.5%. Replacing gain by its mean erases such events entirely. Rician does not mean immune to fades; it changes their distribution.

### 2.4.3 Measure tap autocorrelation, not just variance

A tap correlation is Rₕ(Δ)=E[h(t+Δ)h(t)*] for wide-sense stationarity; remove deterministic mean when modeling the fluctuation separately. Its Fourier transform describes the Doppler spectrum. The same variance Rₕ(0) can occur for channels that demand very different tracking rates.

**Example: isotropic-scattering idealization.** If horizontal ray directions are distributed uniformly and the maximum Doppler magnitude is f_m, averaging eʲ²πᶠᵐΔᶜᵒˢθ over directions gives normalized J₀(2πf_mΔ). If arrivals concentrate along one direction, the uniform-angle average and its Doppler shape no longer describe the data.

## 2.5 Connect the models to the literature

Read the chapter's bibliography by model layer: geometric ray models predict delay and Doppler from motion; statistical fading models describe distributions of unresolved paths; sampled channel models translate either kind into detector inputs. When comparing data across sources, check complex versus real noise variance, Doppler-offset versus Doppler-spread notation, and definitions of coherence thresholds before aligning numbers.

## 2.6 Practice with original checks

- **The noise variance per complex coordinate is 0.6. What is the variance of each real quadrature?** Under proper circular Gaussian noise and this convention, 0.3.
- **Do all 64 FFT bins of a two-tap channel represent independent fades?** No. Each frequency response is a linear combination of the same two complex taps; a fade can correlate multiple bins.
- **A pilot remains accurate in each 1 ms slot but not over 100 ms. Does that tell whether equalization is needed?** No. Time coherence does not determine delay spread or frequency flatness.

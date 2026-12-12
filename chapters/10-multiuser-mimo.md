# 10. MIMO IV: several users share antenna dimensions

## 10.1 Many single-antenna transmitters, one receive array

The uplink is a multiple-access channel: transmitters know their own messages, while one base station receives their superposition and can decode jointly. Contrast this with the downlink, where receivers are generally separated. Use the distinction to decide whether an interference term is decodable, known at the transmitter, or simply noise.

### 10.1.1 Spatial multiple access

For y=h₁x₁+h₂x₂+z, independence of h₁ and h₂ can give two spatial degrees of freedom. With h₁=(1,0) and h₂=(0,1), matched projections separate users exactly. If both columns are (1,0), the receiver still has a valid scalar multiple-access channel, but it does not have two independent spatial pipes.

### 10.1.2 Rate regions rather than a single sum

For white unit noise and users with fixed powers Pᵢ, every subset S obeys Σᵢ∈S Rᵢ≤log₂det(I+Σᵢ∈S Pᵢhᵢhᵢᴴ). Under Gaussian signaling this describes the capacity region for the fixed coherent channel. For collinear unit columns and P₁=P₂=3, both individual limits are 2 bits/use, but the sum limit is log₂7≈2.807. The point (2,2) is not feasible.

### 10.1.3 When spatial sharing pays off

Orthogonal scheduling protects weak users from strong same-resource signals and simplifies decoding. Simultaneous access can use spatial dimensions that would otherwise sit idle. Compare the actual time-bandwidth and energy budgets: for orthogonal unit columns at instantaneous power 3 per user, simultaneous operation gives two individual rates of 2; alternating at that same instantaneous power gives one bit/use per user over the shared timeline.

### 10.1.4 Outage belongs to subsets

For fixed target rates in a slow-fading uplink, outage occurs when any subset constraint fails. A scheduled pair can have a large sum capacity yet leave one user's link too weak to meet its target. To reason about reliability, classify which constraints dominate, and do not silently exchange joint outage for average per-user throughput.

### 10.1.5 Averaging on the right time scale

In fast fading, sufficiently long coding can span many channel draws. With receiver CSI and fixed transmit powers, the subset bounds average the log-determinants; with permitted transmitter state adaptation, the covariance or power policy must honor the stated long-term budget. For a user alternately seeing gains 0 and 2 with ρ=3, the average rate is ½log₂7, not log₂4 from the average gain.

### 10.1.6 Select compatibility as well as gain

Opportunistic scheduling with multiple receive antennas can favor groups that have both strong norms and different directions. Two nearly parallel strong users may provide less sum benefit than a strong user paired with a slightly weaker orthogonal one. For a toy example at unit transmit power, norm-2 collinear columns give log₂9, while norm-2 and norm-√2 orthogonal columns give log₂15. Opportunity improves with a pool of channel draws, but measurement cost and fairness constrain its use.

## 10.2 Uplink when users also have arrays

Each user now chooses a positive semidefinite transmit covariance Qᵢ; HᵢQᵢHᵢᴴ is its contribution in the receiver's space. The user has exclusive control only of its own streams and covariance, not the other users' messages.

### 10.2.1 Allocate dimensions across transmitters

Extend the subset region by substituting HᵢQᵢHᵢᴴ for the single-column contribution. For a given S, sum rate is governed by eigenvalues of the sum, not by the sum of per-user log-determinants in isolation. This model helps ask whether to add another stream from one user or to admit a new user whose subspace adds a useful direction.

### 10.2.2 Limits beyond antenna count

If the base station has two receive dimensions, three independent users each with two transmit antennas still cannot collectively obtain six high-SNR spatial degrees of freedom in one resource. Covariance choices may improve conditioning, array gain, or diversity within the receive limit. Joint decoding, channel estimation, and user fairness remain system-level constraints.

### 10.2.3 Average covariance and scheduling policy

Fast fading lets the achievable region average instantaneous subset bounds for a chosen policy; optimize over policies and budgets rather than optimizing each slot in isolation. As a sanity check, an opportunistic policy can spend its energy rarely while meeting an average-power budget, but might fail a simultaneous peak constraint. Adding CSI at the transmitters can change the set of admissible policies, not merely improve a decoder.

## 10.3 Downlink with a transmit array

One base station knows the messages it sends to all users. This makes transmitter-side processing possible, but different users observe separate noisy projections. Consequently a technique that depends on jointly observing all samples cannot be copied verbatim from the uplink.

### 10.3.1 Count independently addressable destinations

Under transmit CSI, linearly independent user rows can support several distinct streams. Two orthogonal rows of unit norm can each receive a private beam; two identical rows cannot be separated by linear zero forcing. Zero forcing is a useful degrees-of-freedom argument, not necessarily a rate-maximizing strategy when rows are nearly parallel or CSI is noisy.

### 10.3.2 Uplink–downlink duality

Under matching Gaussian broadcast and multiple-access models with a common total transmit power budget, the downlink capacity region with dirty-paper coding is expressible using the dual uplink with appropriate power optimization. Linear beamforming also has related SINR duality formulations. Do not treat this as a claim that the physical links have identical observations or that per-antenna and total budgets are interchangeable.

### 10.3.3 A known additive state at the encoder

For the ideal Gaussian model Y=X+S+Z, noncausal encoder knowledge of independent Gaussian S can remove its capacity penalty even when the decoder does not know S. Costa's construction uses an auxiliary U=X+αS with α=P/(P+N) and optimizes I(U;Y)−I(U;S). Naively transmitting X=message−S instead spends power canceling S and can be infeasible. Use the distinction for a thought experiment about encoder knowledge, not as an assertion that every practical waveform precoder attains the result.

### 10.3.4 Convert already planned streams into known state

In an ordered broadcast precoder, the encoder can account for signals it has already chosen when designing the later streams. The ordering changes which interference is known, which remains and which user gets which rate. Ideal dirty-paper coding is a capacity benchmark. Linear precoding can be much easier to implement, but inherits conditioning and transmit-CSI limitations.

### 10.3.5 Fast fading changes who can be served together

When transmitter state is available in time, adapt user groups or covariances across draws; otherwise one cannot choose beams using unrealized current observations. Even perfect CSIR alone does not tell the transmitter which two users happen to be orthogonal in a given slot. Optimization of system rate must specify feedback delay, feedback accuracy, and per-user service objectives.

## 10.4 Users with receive arrays too

The broadcast channel can give each user a matrix output with its own receiver combiner. This can increase the useful subspace or permit local interference suppression; it does not supply cooperation among users. Use the dual multiple-access characterization for an ideal Gaussian benchmark, but remember that an achievable implementation still needs precoding, receiver processing and quality channel information appropriate to its model.

## 10.5 Network design rather than a best-case link

Single-cell capacity results treat interference and cooperation in a specific way. Antenna gains can be consumed matching a weaker desired user or reducing the effect of inter-cell energy rather than adding a stream. Separate the desired gain, intra-cell spatial separation, and out-of-cell load before predicting a network benefit.

### 10.5.1 Interference across cells

An adjacent cell's waveform is usually not a jointly encoded message in the local downlink. A receiver may model it through its spatial covariance, allowing whitening or rejection when local dimension permits. Covariance estimation can fail if traffic or interferer directions change within the estimation window; ideal known-interference capacity is not a plug-in network prediction.

### 10.5.2 Receive arrays at the base station

With multiple base-station antennas, receive filters can trade desired-array gain for suppression of spatially distinct undesired users. In a two-dimensional example, nulling hᵢ=(1,0) forces a filter along (0,1). Desired h_d=(ε,1) survives, but h_d=(1,ε) becomes weak as ε shrinks. Do not count nulls without checking desired-signal geometry.

### 10.5.3 Uplink multi-antenna terminals

A user's extra transmit directions can repeat information for reliability or carry more streams when its channel and group permit. If the receiver already uses most dimensions to separate existing users, giving one user another stream can reduce opportunities for others. Compare total rates and tails of user service, not only peak single-user throughput.

### 10.5.4 Receive arrays in handsets

Extra receive chains can improve combining and suppress unwanted spatial components without requiring the base station to know their instantaneous directions. Practical gains trade against number of chains, calibration and power. For identical desired and interfering directions, a beam that nulls the interferer also nulls the desired signal; processing or scheduling outside that spatial model is needed.

### 10.5.5 Base-station transmit precoding in cellular operation

Spatial sharing with several users requires sufficiently informative and timely state. If two measured channel rows appear separated but change before transmission, leakage can erase an idealized multiplexing gain. Treat commercial spatial separation examples as illustrations of the conditioning and channel-estimation problem, not proof that every deployment realizes the ideal capacity region.

## 10.6 Further reading route

Start by deriving the Gaussian multiple-access subset bounds, then study Gaussian uplink–downlink duality and Costa's known-state result separately. Check whether the reference keeps a sum-power budget, per-user constraints, or a different real/complex convention.

## 10.7 Original checks

**Why does a two-user uplink have three nontrivial subset constraints?** Each individual rate must be decodable with the other message given, and the joint messages must fit the full output.

**Two user channels are orthogonal but one has 25 dB less received power. Does orthogonality alone guarantee equal rates?** No. It makes separation easy but does not equalize signal quality.

**When is dirty-paper coding the wrong analogy?** When the interference comes from an uncoordinated encoder whose actual transmitted waveform is not known to the local transmitter.

# 6. Capacity when many users share a channel

A link budget gives one number for one link, but simultaneous communication needs a **rate region**. A scheduler or code can move the operating point along its boundary. Use complex channel uses, unit noise power, and C(s)=log₂(1+s) unless otherwise specified.

## 6.1 An additive Gaussian multiple-access link

For a receiver observing y=x₁+x₂+z with independent users and noise z, the receiver must account for the signal powers both together and separately. Individual rates are bounded by the rate each user could get if the other were revealed, but correlation at a common receiver also creates a sum bound.

### 6.1.1 Reach corner rates by decoding in sequence

Decode user 1 while treating user 2 as Gaussian noise, subtract the reconstructed codeword after successful decoding, then decode user 2 without that interference. If received SNRs are 3 and 1, this order yields (log₂2.5, log₂2)=(1.322,1). The alternate order gives (2, log₂1.25)=(2,0.322). Both sum to log₂5. Use a convex mixture to obtain intermediate boundary pairs when time-sharing is allowed.

### 6.1.2 Why a conventional shared-code receiver falls short

A receiver that separately matches each spreading signature can leave other users' signals in its output. Orthogonal signatures remove this at the price of dedicating signal-space dimensions. A joint or successive receiver can use overlapping transmissions rather than pretending that their interference is irreducible. If two equal-power users both have SNR 1 in a scalar observation, separately treating the other as noise gives a sum of 2log₂1.5≈1.170 instead of log₂3≈1.585.

### 6.1.3 What splitting the resource can and cannot match

If user i transmits for time fraction αᵢ, preserving average power Sᵢ makes its active SNR Sᵢ/αᵢ. Its average rate is αᵢC(Sᵢ/αᵢ). With SNRs 3 and 1, choose α=(0.75,0.25) and both active SNRs equal 4, reaching the maximum sum, but not the corner that assigns the second user one full bit. Per-slot peak constraints can invalidate the power scaling.

### 6.1.4 Check every subset, not just the total

A K-user scalar Gaussian MAC with Gaussian codebooks has constraints Σᵢ∈S Rᵢ≤C(Σᵢ∈S SNRᵢ) for every nonempty S. The constraints form a polymatroid; successive cancellation gives a corner for each decoding permutation, and time-sharing fills the region. For three users of SNR 1, (1,1,0) obeys the total bound of 2 but violates the first pair's log₂3 bound. The subset test catches it immediately.

## 6.2 One transmitter, several Gaussian receivers

A broadcast channel is not a MAC with arrows reversed. The same waveform goes to different receivers and link quality establishes an ordering in the scalar Gaussian model. Normalize unit noise at each receiver; let gᵢ denote received SNR per unit input power.

### 6.2.1 Two ways to share an equal-quality broadcast link

When both receivers have the same local channel law, their separate messages must collectively fit the same point-to-point bound. One code can carry both via concatenated message indices; alternatively, divide time between codewords at the same power. With common received SNR 3 the symmetric point (1,1) requires half the time at 2 bits/use per user. Common time-sharing reaches the simplex without a weak/strong distinction.

### 6.2.2 Reserve distinct power layers for unequal links

For gₛ≥g𝑤 and total power P, assign Pₛ to the strong receiver's private layer. The weak receiver decodes its layer treating the other as noise, at C(g𝑤(P−Pₛ)/(1+g𝑤Pₛ)). The strong receiver can decode the weak layer too, cancel it, then decode at C(gₛPₛ). For gains (4,1), P=2 and Pₛ=0.5, the useful rates are log₂3 and log₂2, respectively. The strong receiver's ability to decode the weak code is due to the ordered channels; it isn't permission to read someone else's plaintext.

**Synthesis and implementation.** Uplink subtraction happens at the common receiver, while downlink subtraction happens at a receiver that can support another layer's rate. Good analytic cancellation assumes accurately estimated channels and reliable preceding decisions. Finite-length decoding failures and reconstruction errors propagate; cancellation order and error detection matter in practice.

## 6.3 A fading multiple-access channel

The receiver's channel state information (CSI) tells it the instantaneous feasible region. The transmitter's knowledge, codeword duration, and available averaging across states determine what the theoretical guarantee means.

### 6.3.1 A short link session needs outage accounting

If the receiver sees one fading state per codeword, a target rate vector can violate one or more subset bounds for that realization. Gaussian codebooks with joint decoding motivate an outage event equal to the union of such violations. For received SNRs (3,0.25), rates (1,0.5) fail the second user's single-user inequality even though the sum 1.5 is below C(3.25). If partial delivery is acceptable, track partial versus joint outage separately.

### 6.3.2 Long codes average Gaussian subset bounds

With stationary ergodic fading, receiver CSI and no instantaneous transmitter CSI, fixed-power coding across many states replaces each subset's instantaneous C(sum SNR) by its expectation. Average the logarithms, not the powers. If a user's SNR is equally likely 0 and 8 then its rate bound is 0.5log₂9≈1.585, not log₂5≈2.322.

### 6.3.3 Adapt power and access to the joint state

With instantaneous CSI at all endpoints and only average power constraints, power policies can depend on the fading vector. For scalar sum rate, weighted instantaneous marginal benefit is gain divided by one plus current total received power; unequal marginal power prices determine which user is worth activating. For iid continuous users with symmetric average budgets, sum-optimal opportunities favor the strongest current gain and avoid ties almost surely. Different fairness weights, peak limits and feedback change the conclusion.

**Uplink comparison.** Operationally, first choose between outage and long-run reliability, then ask which endpoints know which state and whether their power can adapt.

## 6.4 Broadcast service under fading

Downlink scheduling trades immediate rate against every user's longer-term share. The strongest user can change over time, so a channel that is degraded with one fixed gain ordering need not preserve that ordering in all states.

### 6.4.1 Receiver observations alone do not enable scheduling

A receiver that tracks its gain can decode with a channel-aware metric, but the transmitter cannot select the currently strongest recipient without state information. Statistical ordering can still help: with statistically identical receiver channels and receiver-only CSI, any receiver can use the same decoding argument for both independent messages, so their sum is constrained by the corresponding single-user ergodic bound. Merely taking a maximum over receivers would assume information unavailable at the transmitter.

### 6.4.2 Known instantaneous state enables rate-region scheduling

For scalar downlink sum throughput, give the current link use to the strongest user and, under an average-only power budget, consider power adaptation over the best instantaneous gain. More general weighted objectives need not choose everybody's maximum-sum corner; layer power allocation within a state can favor service to a weaker user. In a two-state toy channel where users alternate gains (4,0) and (0,4), serving the good user in each state has .5C(4) rate per user at unit active power.

## 6.5 A bank of fading frequency resources

A frequency-selective link can often be modeled as parallel channels over a block; frequency-dependent allocations let different users prefer different bins. Use a shared power budget, not a separate copy of the full budget per bin. If two users' gain patterns are [5,1] and [1,5], assigning each equal-power bin to its stronger user makes both effective gains 5. Compare this with forcing a single user across both bins; with fixed equal per-bin powers, sum the two different logs. Feedback overhead increases with the resolution at which frequency and time are tracked.

## 6.6 Selection gain across users

Even when each link fluctuates, the largest current gain across a pool can be good. This is a scheduling gain, not a promise that every user enjoys that instantaneous gain.

### 6.6.1 Quantify the order statistic

With K iid unit exponential power gains, the maximum has CDF (1−e⁻ˣ)ᴷ on x≥0. At threshold 1, the chance some user exceeds it is 0.368 for K=1 and about 0.840 for K=4. The expected maximum is the harmonic sum, which grows slowly; rate grows even more slowly through the logarithm. Independence and correlation assumptions matter much more than adding a nominal user count.

### 6.6.2 Do not confuse selection with robust reception

Classical diversity combines branches carrying the same message to improve reliability for that message. Multiuser diversity chooses a recipient whose channel is currently good. Scheduling users with perfectly correlated fades gives no iid order-statistic gain; combining multiple receiver observations can still change noise power if noises are independent.

## 6.7 Service policies, feedback and system cost

A useful scheduler optimizes delivered traffic under delay, overhead and fairness constraints, not a single ideal rate number. Report average and tail metrics separately.

### 6.7.1 Balance instantaneous rate against accumulated service

Proportional-fair scheduling picks the largest feasible instantaneous rate divided by a running average throughput. This is related, under suitable stationarity and update assumptions, to maximizing the sum of log throughputs. If instantaneous rates are (6,4) and averages (3,1), the normalized scores are (2,4): it picks the second user even though the first could send more this slot. The averaging horizon sets a responsiveness and delay tradeoff.

### 6.7.2 Age and cost of channel information

Describe feedback by latency, error and resolution, not merely its presence. If gains decorrelate before a scheduling decision takes effect, maximizing stale estimates can approach random selection. An offline check: compare a policy that observes current values with the same policy given values from a previous independent draw; any gap is attributable to CSI age in this simple model.

### 6.7.3 Create useful temporal variation without per-user precoding

Artificially varying the transmit weights can induce changing effective link qualities even when the physical link is static. In the simplest normalized two-coordinate model, a fixed receiver vector (1,1) sees squared gain ranging from 0 to 2 as the relative phase varies. The average gain need not increase; a scheduler extracts value by selecting users when their effective gains peak. This requires sufficiently diverse user responses and timely scalar quality feedback.

### 6.7.4 Several cells change the scheduling problem

The relevant observable near a cell boundary is signal-to-interference-plus-noise ratio. Opportunities can come from low competing interference as well as large desired gain. In a synthetic single-slot comparison, desired power 4 with background interference 3 plus noise 1 gives SINR 1; desired power 3 with no added interference gives SINR 3. Coordinated policies may change correlations and opportunities, so compare across consistent load and fairness conditions.

### 6.7.5 Count what the application receives

Evaluate adaptation together with estimator quality, feedback budget, queue dynamics and arrival patterns. Tiny flows and stringent deadlines may not survive waiting for good channel states. A fair offline comparison logs effective service after overhead, e.g. 100 symbols at 2 bits/use with 20 overhead symbols delivers 160 bits rather than 200. 

**Chapter takeaway.** The achievable region depends on receiver structure and CSI; a scheduler converts it into a service distribution. Neither a sum-rate curve nor a fairness score describes both.

## 6.8 Where to read next

Compare a source deriving the scalar MAC polymatroid with one deriving the physically degraded Gaussian broadcast channel. Both use mutual information constraints, but the receiver structure and coding argument differ. Then look for scheduling studies reporting delay and CSI overhead, not only spectral efficiency.

## 6.9 Original checks

- **Does total rate 2 guarantee feasibility for three users of unit SNR?** No. The pair rate (1,1,0) already exceeds log₂3.
- **Why does proportional fairness not mean equal airtime?** It balances multiplicative gains in long-term rates. Users' relative opportunities and current throughputs vary; tie-breaking and constraints matter.
- **Can a stale-CSI scheduler guarantee a best-user gain?** No. With independent current and previous states, the selected user's current marginal gain is that of an ordinary user, not the current maximum.

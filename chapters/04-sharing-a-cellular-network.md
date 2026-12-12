# 4. Sharing a cellular network

A useful cellular model counts three things separately: the number of dimensions a user gets, the signal-to-interference-plus-noise ratio (SINR) on each dimension, and the fraction of time it can rely on that SINR. Allocating more dimensions or reusing a channel more aggressively can hurt one of the other two.

## 4.1 Why sharing changes a link budget

In a cellular network, a base station serves mobiles within one region, while nearby stations can reuse the same finite band. On the uplink, several mobiles are received at a base station; on the downlink, mobiles receive from the station. Time, frequency, and spreading signatures are alternative labels for the dimensions that users occupy, but different cells do not generally coordinate to make their transmissions mutually orthogonal.

**Why / when:** Use SINR = S/(I+N), not S/N, for a dense or heavily loaded system. If wanted power S=8, independent noise power N=1, and other-cell power I=3, SNR is 8 but SINR is 2. Increasing *all* transmit powers by the same fourfold factor makes SINR 32/13, not 8 or 32. Increasing power together eventually reaches an interference floor.

## 4.2 Divide the band into narrower channels

Frequency division assigns users distinct spectral slices; time division admits distinct users to the same slice in distinct slots. Both avoid same-cell collisions in the idealized model without requiring one receiver to decode all users. The cost is giving any particular transmission only a piece of the time–frequency plane.

**Why / when:** Orthogonality makes receiver and resource accounting simple where synchronism, frequency separation, and explicit scheduling are feasible. The actual cost includes gaps, filters, synchronization, and idle capacity, not just a share of spectrum on a diagram.

### 4.2.1 GSM as a narrow-carrier illustration

GSM illustrates a two-level allocation: select a narrow carrier, then associate a call with periodically recurring slots on it. Coherent equalization can deal with multipath that spans several symbols, and burst structure supports acquisition without keeping the transmitter on continuously.

**Try it.** In a toy frame with four frequency slices and eight slots per slice, there are 32 slice–slot positions before reservations. Giving one stream two recurring positions gives it 1/16 of the aggregate dimension count. Its usable bit rate still depends on bits per symbol, coding and overhead. Counting slots as if they were data symbols overestimates delivered throughput.

### 4.2.2 How fixed partitions shape the network

If sites are assigned different channel sets, the network plan separates co-channel transmitters geographically. At a quiet site, unused voice or data positions cannot automatically help a crowded neighbor whose resource pool is fixed. Handovers must find a free position in the target cell; guard time and control positions also consume what looked like available capacity.

**Why / when:** This organization helps when calls have steady rates and users benefit from a predictable interference environment. For bursty traffic, shared queues and more flexible assignments may obtain better use of the same average load. For example, cells with 8 positions each and instantaneous demands 3 and 11 can carry only 11 of 14 demands under hard local limits, despite having 16 positions total.

### 4.2.3 Price paid for quieter reuse

If a reuse group has K cells, each cell gets roughly W/K of total band W. Increasing K lets co-channel cells be farther apart and can raise edge SINR. That does not imply a capacity increase: the per-cell user gave up a factor K in bandwidth. Irregular site geometry, sector overlap and nonuniform load can also break a nominal reuse prediction.

**Try it.** With equal assigned bandwidth across users, compare universal reuse at SINR 1 with reuse-one-third at SINR 7. Idealized per-cell rates divided by W are log₂(2)=1 and log₂(8)/3=1, respectively. One configuration delivers three times as many ideal bits per *assigned* Hz but not one extra bit per *system* Hz.

**Narrowband lesson:** At a fixed bandwidth partition, controlling interference by geographic isolation trades spectral reuse for more dependable link quality. Choose the metric before judging the trade.

## 4.3 Let users overlap with different signatures

Wideband code division multiple access (CDMA) associates a user symbol with a multi-chip signature. A receiver correlates with the signature to accumulate desired energy; other users contribute according to cross-correlation and power. Spreading alone does not make unwanted power disappear. Time-offset replicas especially matter on real multipath channels.

**Why / when:** Use a spreading model to compare many overlapping users whose activity varies and whose powers can be managed. It is not a source of unlimited degrees of freedom: processing gain spends chips for each information symbol.

### 4.3.1 Uplink CDMA and the near–far effect

For normalized signatures s₀ and sⱼ, a simple matched correlator sees interference power Pⱼ|s₀ᴴsⱼ|² from user j under independent symbols. Mobiles at different ranges have very different received powers if launched with equal transmit power. A receiver can combine resolvable multipath components with a RAKE-style bank of correlators; modern multiuser detectors can model other users explicitly rather than treating all residuals as noise.

**Try it.** Suppose the desired received power is 1 and a stronger user's is 20, with squared signature overlap 0.1 and correlator noise power 0.1. SINR is 1/(2+0.1) ≈ 0.476. If the two received powers are balanced, the ratio becomes 1/(0.1+0.1)=5 in this toy. The assumption is balance at the receiving base station, not equal power emitted by every mobile.

### 4.3.2 Downlink CDMA and loss of orthogonality

Symbols from one base station share a clock and, at a given mobile, its within-cell transmissions pass through the same multipath channel. Orthogonal spreading codes can suppress same-station interference in an ideal synchronized, nondispersive channel. Filtering by multiple delayed paths can destroy their orthogonality at the mobile; transmissions from different stations need not share aligned codes in the first place.

**Why / when:** Treat uplink and downlink separately: power balancing across mobiles is an uplink challenge; on the downlink the station instead divides one transmit budget among users. If a channel applies matrix H, s₀ᴴs₁=0 does not imply (Hs₀)ᴴHs₁=0 unless HᴴH has the needed structure. A diagonal H=diag(2,1) makes normalized signatures (1,1)/√2 and (1,−1)/√2 have overlap inner product 1.5 after the transform.

### 4.3.3 How traffic and control determine CDMA capacity

A new active stream raises the interference load and may require other users' powers to increase to maintain their target SINR. Each mobile and each base station has a limited power budget; the resulting admission limit is often soft and load-dependent, rather than a fixed count of labeled channels. In borderline cases feedback latency and local-versus-neighbor effects matter.

**Try it.** In an ideal same-cell model with equal received powers s, constant cross-coupling α, and N>0, a target τ requires s = τN/[1−τα(K−1)] for K simultaneous users. With τ=2 and α=0.1, K=5 requires 10N; K=6 makes the denominator zero and no finite s works. This is a toy feasibility screen, not a coverage forecast.

**CDMA lesson:** Reuse can be aggressive while many users overlap. The limiting currencies are received power, signature correlation, and system loading, not simply reserved slices.

## 4.4 Allocate OFDM dimensions across users

In orthogonal frequency division multiplexing (OFDM), the tones of one symbol interval form a Fourier basis. Giving different users disjoint subsets of those tones and times makes a multiple-access design, commonly called OFDMA. When synchronization and the cyclic prefix are adequate, same-cell tone orthogonality removes most direct same-cell collisions from the ideal model. Other cells can still assign the same tone.

**Why / when:** OFDM creates small scheduling units. You can spread one user's codeword across fades or prefer the user whose channel is currently good on a particular tone set. The former helps reliability with little feedback; the latter can trade feedback, prediction error, and fairness for better aggregate rates.

### 4.4.1 Decide whether to disperse or concentrate allocations

Dispersed assignments cover frequencies likely to fade independently, reducing the odds that all portions of a codeword see an unusually weak link. A concentrated assignment can be chosen where the user currently has high gain; it pays if the state report remains useful by transmission time. Stable rules must also give users with persistently weak channels some service.

**Try it.** Suppose two equal-width tone groups give achievable rate pairs A=(3,0) and B=(0,2) bits per use. Assigning the first to A and second to B gives sum 5, while giving each user half of both groups gives sum 2.5. If those rate pairs swap before transmission, the stale assignment achieves zero, while equal sharing still gives 2.5.

### 4.4.2 Permute logical tones across time

A time-varying one-to-one map from logical assignments to physical tones can preserve orthogonality within a cell while rotating frequency fades and other-cell pairings over a codeword. A collision at one instant does not need to be catastrophic if a decoder has information from other instants. Hopping does not remove aggregate interfering energy.

**Try it.** Offline, take two logical positions A and B, and two symbols. Swap the physical positions on the second symbol. A stationary notch on tone 1 then affects each logical stream once, not the same stream twice. If both tones fall inside the same wide correlated notch, the swap delivers essentially no diversity.

### 4.4.3 Signal assumptions the receiver pays for

With sufficiently precise timing, a channel delay shorter than the prefix, and modest variation within an OFDM symbol, the FFT sees approximately one complex gain per tone. Equalization and soft detection can then work tone by tone. An offset or delay beyond those assumptions couples tones. Longer useful symbols mitigate prefix fractions but are more exposed to time variation. Summed tones can also produce high peaks at a given average power.

**Try it.** A 64-sample useful block with an 8-sample prefix spends 8/72 ≈ 11.1% of its samples on the prefix. If the channel memory exceeds 8 samples, you cannot simply keep the one-tap-per-tone calculation while attributing all error to AWGN. Longer guard overhead may be worth paying, or a different waveform may fit the channel better.

### 4.4.4 Sectors improve some users' geometry but add boundaries

Directional sectors can redistribute desired and interfering received powers. A user well inside a sector may gain strong local signal and weak adjacent-sector leakage; a user near a sector boundary may see two strong sites or sectors. Inter-cell problems often show up near cell boundaries, whereas an inter-sector boundary may also pass close to the serving site.

**Why / when:** Look at distributions, especially edge-user rates, before committing resources to finer geographic partitions. For two toy users with the same desired signal 4 and noise 1, other-sector powers 0.2 and 3 give SINRs 3.33 and 1 respectively. A single mean can hide the latter service problem.

**Historical case: Flash-OFDM.** The textbook's historical example combines logical tone-to-physical-tone permutations with scheduling and coding across assigned resources. The useful abstraction is a logical channel whose tone positions move while the scheduler changes how many of those channels a user receives. These are different knobs: hopping averages changing conditions; scheduling chooses who bears or benefits from them. See the [author-hosted chapter](https://web.stanford.edu/~dntse/Chapters_PDF/Fundamentals_Wireless_Communication_chapter4.pdf) for the system-specific account.

**Chapter takeaway:** GSM-like narrow channels buy simple isolation at the cost of partitioning. CDMA combines shared wideband use with signature-based interference management. OFDMA allows within-cell orthogonal sharing and granular scheduling while leaving cross-cell geometry and coexistence to be managed.

## 4.5 A reading path through multiple access

Read the textbook's source trail when comparing these historically different standards; its descriptions refer to the systems of the book’s publication era. Then read Chapter 5 for an explicit rate-versus-bandwidth trade and Chapter 6 for multiuser criteria. When evaluating any claim, label uplink versus downlink, per-assigned versus per-system Hz, and the treatment of interference. A claim mixing different definitions is not a comparison.

## 4.6 Original exam checks

**If users are orthogonal inside every cell, does a network need no interference management?** No. Two cells can still assign the same frequency–time resource. Their clocks, receiver locations, and channel gains do not make those transmissions orthogonal at that receiver.

**An engineer can double the bandwidth assigned to an edge user but its SINR falls from 3 to 1. Does the idealized rate improve?** It is equal: W log₂(4)=2W and 2W log₂(2)=2W. The arithmetic fixes SINR separately for each design and ignores implementation overhead.

**Why does a four-chip signature not guarantee a fourfold payload increase?** It consumes four chip intervals per symbol in this simple model. Its correlator may improve the useful-to-interference ratio, but its rate per chip falls unless the now-achievable constellation, coding, or sharing offsets that cost.

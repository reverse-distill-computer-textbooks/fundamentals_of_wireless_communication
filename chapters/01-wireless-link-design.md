# 1. What makes a wireless link different?

A wire carries a signal mainly along a planned route. A wireless receiver adds many delayed copies, each rotated and scaled, plus noise and other users. The essential design problem is to decide which variations to estimate, code across, or exploit.

## 1.1 Build reusable models rather than memorizing standards

This companion separates three questions: what the propagation medium does, what information is available to the parties, and what performance counts as success. When comparing two proposals, hold the bandwidth, energy, delay, and channel information fixed before interpreting the result. For example, averaging one million simulated bit decisions across independently faded symbols does not predict the probability that one short file transfer fails during a prolonged fade. The former is a mean over symbols and channel draws; the latter is an outage or block-level event conditioned on one draw.

**Why / when:** Use a separate channel model and performance metric whenever changing the receiver, code, or traffic. A design that improves uncoded BER may not improve tail latency at the same average power. Start with a model that explains the dominant effect, not the one with the most parameters.

## 1.2 Wireless systems make different bargains

Mobility changes the channel while a receiver is learning it. The available spectrum is shared, and variability across users and locations means that signal power alone says little about what each can transfer. Cellular systems trade coverage, reuse, and coordination; local links can favor short range and simpler operation; a fixed link can often favor stable estimation. In frequency-division access, users are separated by spectral slots; in time-division access, they alternate turns; code and spatial access can overlap contributions physically while providing distinguishing structure.

**Worked example.** Two classroom links each report a desired received power of 10 units. One has unit noise and no cochannel energy; the other has unit noise and 4 units of independent cochannel energy. A simple receiver that treats the other signal as noise sees SINRs of 10 and 2. Equal received signal power was not equal link quality. Do not use the treatment-as-noise model to predict what a receiver that decodes both signals could achieve.

## 1.3 A map from propagation to shared networks

First turn an electromagnetic propagation sketch into a sampled linear channel; then design detection and diversity for one link. A cellular model adds competing resource demands. Capacity bounds separate guarantees from particular modems. Multiple antennas can add useful directions (multiplexing), improve reception by coherent combination (array gain), or make bad simultaneous fades less likely (diversity). The final step is allocating those directions and other resources across users with different channels.

**Why / when:** Diagnose a low rate before adding code or antennas. A stable but rank-one matrix does not gain a second independent stream merely by adding two transmit RF chains; independent receiver noise might still leave a combining gain.

**Check yourself.** A simulator shows poorer performance after users move faster. Is the result necessarily due to lower mean received power? No. Faster channel evolution can make channel estimates outdated while leaving mean power unchanged.

**Check yourself.** Why isn't shorter apparent path length a complete performance predictor? A second, longer path can reinforce or cancel the first, and other-user energy changes effective noise for a detector that cannot separate it.

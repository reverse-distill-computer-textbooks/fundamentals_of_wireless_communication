# Start here

This guide follows David Tse and Pramod Viswanath’s *Fundamentals of Wireless Communication* (Cambridge, 2005). The book’s recurring question is which degrees of freedom you can actually use: across time, frequency, antennas, or users. More choices are useful only when the channel and receiver let you distinguish them.

![Parallel channels that share a power budget: quieter floors receive more power; the highest floor remains dry.](diagrams/tone-power.svg)

## Reading path

1. In Chapters 1–3, start with a physical path model, reduce it to a discrete channel, and ask what fades independently. Distinguish the slopes of outage curves from constant power gains.
2. In Chapters 4–6, compare resource sharing, outage, and long-run achievable rates. Write down who knows the channel and how long a codeword spans before selecting a capacity formula.
3. In Chapters 7–10, ask when multiple antennas add independently usable streams rather than one stronger stream. Check the channel matrix rank and distinguish single-user decoding from a multiuser rate region.
4. Use Appendix A for Gaussian geometry and estimation; use Appendix B for derivations and assumptions behind capacity results.

## Prefix and tones lab

A cyclic prefix copies the end of a block in front of it. In a synchronized, time-invariant channel with L taps, a prefix of at least L−1 samples lets the receiver discard the prefix and see circular convolution over the useful block. A DFT then gives independent scalar products Y[k]=H[k]X[k], before noise. This is the **circulant impulse check** in the tests: rotate the padded impulse response without running the stream simulator.

For preceding block [0,0,0,4], current [1,0,2,3], and taps [1,0,0.5], a one-sample prefix produces first output 3 rather than 2 and a maximum DFT-bin mismatch of 1. Two samples remove that mismatch to floating-point precision. A sufficient prefix costs useful time; it does not remove frequency nulls or compensate for a changing channel. The short-prefix mismatch here is a deterministic counterexample, not a modem or measured link error rate.

- [Python | cyclic prefix and DFT](examples/python/prefix_channel.py)
- [Rust | cyclic prefix and DFT](examples/rust/prefix_channel.rs)
- [Rotated impulse-response oracle | Python](tests/test_prefix_channel.py)

## Water filling lab

For independent scalar channels with input-referred noise floors bᵢ>0 and a total power budget P, the rate objective is Σ log₂(1+pᵢ/bᵢ). With full knowledge of those floors and ideal coding, the optimal policy gives equal marginal returns on active tones. For floors [1,2,8] and P=3, the allocation is [2,1,0] and the sum rate is 2.169925 bits per parallel use, versus 1.754888 for equal allocation. At P=13 the third tone is still dry but exactly at the water level. At P=15 it receives 2/3 power units.

This is a joint optimization under one total budget; it does not model per-tone limits, channel-estimation error, finite modulation alphabets, or usable payload throughput. To check the algorithm on small integer floors, the tests enumerate all feasible three-tone allocations at sixth-unit increments and compare the objective with exact integer products.

- [Python | water filling](examples/python/water_filling.py)
- [Rust | water filling](examples/rust/water_filling.rs)
- [Independent integer-grid oracle | Python](tests/test_water_filling.py)

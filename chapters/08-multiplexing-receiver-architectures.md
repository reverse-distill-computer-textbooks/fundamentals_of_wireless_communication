# 8. Turning spatial modes into usable link rates

A capacity calculation says what rates are possible under a channel model. A receiver architecture specifies how to separate streams, what the feedback must know, and when a code falls short. Every example here is an offline matrix observation with Gaussian noise.

## 8.1 Parallel codewords in a vertical array architecture

V-BLAST sends different codewords on different transmit coordinates. The received vector is their superposition, and the receiver separates and decodes the layers. Its appeal is modularity: use ordinary scalar codes and a spatial front end. This framing alone does not specify equal rates, successive detection order, or whether the rates can adapt to H; different choices give different reliability. In H=I, two unit-power layers see independent unit-SNR observations and each may carry 1 bit/use; a nondiagonal H forces joint processing.

## 8.2 Ergodic rates for fast MIMO fading

Long codewords span many draws from a stationary ergodic matrix model. The receiver can decode using the realization on each use, while transmitter CSI determines whether the covariance can adapt per realization.

### 8.2.1 Optimize a fixed input covariance with receiver CSI

For unit noise, Gaussian input covariance Q and instantaneous H, mutual information is log₂det(I+HQHᴴ). With receiver-only CSI optimize its expectation over fixed Q≽0 and tr(Q)≤P. If the channel law is isotropic on the transmit side, concavity and symmetry give Q=(P/nₜ)I. If statistics favor a direction, that argument fails. In a channel that is always rank one along the first transmit coordinate, distributing half the power to the second yields no receive benefit.

### 8.2.2 Identify whether gain comes from energy, reliability or multiplexing

At low SNR log₂det(I+A)≈tr(A)/ln 2, so total captured signal energy controls first-order benefit. At high SNR, each fixed nonzero eigenmode adds a log₂P term; that count controls the slope. For H=diag(1,1) and H=diag(√2,0), both have the same squared Frobenius norm. At equal isotropic power allocation their low-SNR first-order rates coincide, but high-SNR slopes differ. Diversity means lower error/outage, not automatically an additional term in the rate slope.

### 8.2.3 Allocate power over both state and mode when full CSI is known

With instantaneous transmitter and receiver CSI and a long-term average power budget, rotate into each state’s right singular vectors. Choose power for every state and mode using a common water level, subject to the average constraint. If each state has an additional hard power cap, the per-state feasible set changes and one fixed global level need not suffice. Opening a weak mode while a stronger active mode has larger marginal benefit cannot be optimal under the unconstrained average-power model.

**Performance synthesis.** At low SNR power is scarce; high-SNR rate is often dimension-limited; slow fading introduces a different question about the unlucky tail. Name the operating regime before labeling an improvement.

## 8.3 Ways to separate superposed layers

An additive model is useful because it lets one compare filters on the same H and noise. Compare output SINR, code assumptions and computation together; a matrix inversion that works in exact arithmetic may still magnify noise sharply.

### 8.3.1 Zero forcing removes cross-talk and can amplify noise

For full column rank, multiplying by H⁺=(HᴴH)⁻¹Hᴴ makes the signal exactly x; output noise covariance becomes (HᴴH)⁻¹. For H=diag(1,0.1), the second output has noise variance 100, not one. The filter is meaningful when performing subspace separation and the projected columns remain strong; ill-conditioning is the caution, not a reason to invert more precisely and ignore the variance.

### 8.3.2 Decoding before subtraction is different from an algebraic elimination

In successive cancellation the receiver decodes one layer and subtracts the waveform associated with the resulting codeword, then re-estimates the remaining layers without that contribution. Ordering can help finite codes by choosing an easier first layer. An incorrect decoded codeword makes the residual worse, so the ideal rate analysis assumes successful cancellations; reporting error propagation makes practical comparisons honest.

### 8.3.3 Regularization trades residual cross-talk against noisy inversion

For unit input covariance and noise variance νI, linear MMSE uses W=(HᴴH+νI)⁻¹Hᴴ. In the scalar mode of magnitude 0.1 with ν=1, the factor is 0.1/1.01≈0.099 rather than the zero-forcing factor 10. At high SNR and full rank the filter tends to zero forcing; at low SNR, it tends up to scale toward correlation with the known channel. Rate calculations must account for any residual desired-channel scale and interference.

### 8.3.4 Successive MMSE can attain the mutual-information sum

For independent Gaussian layers and known H, decode layers at their successive conditional mutual informations. Each undecoded set has a white-noise-plus-interference covariance K; adding one layer of power p and column h changes its determinant by the factor 1+p hᴴK⁻¹h. The resulting scalar rate terms log₂ of these factors telescope to log₂det(I+HQHᴴ). The result assumes reliable codes, matched conditional metrics, and layer rates compatible with the order; a hard-sliced linear receiver alone is not a capacity proof.

**Connection.** A similar linear model describes signatures in multiuser detection and shifted pulses in equalization. The same tradeoff between nulling other columns and amplifying noise appears; what constitutes a layer changes between the settings.

## 8.4 Fading that stays fixed within a codeword

With receiver CSI but no realization at the sender, compute P(log₂det(I+HQHᴴ)<R) under the fading distribution and chosen Q. When H is almost constant over the codeword, a large average rate does not rescue a packet stuck in a poor state. In a toy equally likely pair with instantaneous mutual informations 1 and 5, target 2 gives outage probability 1/2 even though the mean is 3. At target exactly 1, ideal strict-less-than outage in this discrete toy is zero; a practical implementation should leave rate margin and account for finite-block errors.

## 8.5 Diagonal layering to distribute exposure across modes

The challenge in slow fading is that one poorly conditioned layer can fail even when total mutual information is adequate. Send codewords across transmit directions over time to avoid locking one message layer to one direction for the entire packet.

### 8.5.1 A fixed vertical rate split can fail unnecessarily

Take two independent diagonal subchannels supporting 0.6 and 3.4 bits/use. A fixed vertical split of rate (1.5,1.5) fails on the weak layer at total 3, though a joint code across both dimensions can use total capacity 4. This illustrates the distinction without claiming all vertical schemes fail: if the transmitter knows both gains it might choose a different rate split, and some vertical implementations jointly encode or adapt.

### 8.5.2 Shift codewords across spatial coordinates

D-BLAST arranges codeword fragments along diagonals of space–time rather than on fixed transmit coordinates. Under an architecture with successive interference cancellation, each sufficiently interior layer is exposed to the different successive subchannel qualities, so rate decisions need not rely on one single weak spatial coordinate. In the two-mode example, division into equal-sized parts offers average per active layer exposure (0.6+3.4)/2=2 bits/use in the simplified parallel-channel view. A sequence of many interior layers pushes startup and shutdown losses toward zero under the ideal model.

### 8.5.3 Assess the tradeoff before choosing diagonal coding

Diagonal layouts introduce startup/termination waste, buffering and strict assumptions about correctly removed earlier layers. A direct code spanning coordinates is another way to share the channel realization, but may need more complex detection. No outage-optimal claim by itself guarantees short-packet performance, limited estimation overhead, or cheap hardware.

**Chapter takeaway.** A fixed channel's rank, the ergodic mutual information, and the slow-fading outage probability are different properties. A receiver algorithm and its code architecture must target the one the link actually needs.

## 8.6 Where to read next

Compare the original BLAST architectural literature with sources on linear estimation and log-determinant identities. Test claims using a matched mutual-information model and the actual decoder's success criterion; report a decoder’s finite-block performance separately.

## 8.7 Original checks

- **If one singular value shrinks by a factor of 10, what happens to zero-forcing noise variance on that mode?** It grows by a factor of 100.
- **Can MMSE-SIC be information-theoretically optimal and still make more mistakes on a short packet than a joint detector?** Yes. The sum identity describes an ideal asymptotic coding scheme. Actual decoding errors can propagate through later cancellation stages.
- **Why is average mutual information insufficient for a slow-fading service guarantee?** A packet remains in one channel realization. Threshold probabilities, not an average over packets, determine outage for a given target rate.

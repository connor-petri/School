## Chapter 1 — Delay, loss, throughput

Nodal delay (the big one):
$d_{nodal} = d_{proc} + d_{queue} + d_{trans} + d_{prop}$

Transmission delay: $d_{trans} = \dfrac{L}{R}$ — $L$ = packet length in bits, $R$ = link rate in bps
Propagation delay: $d_{prop} = \dfrac{d}{s}$ — $d$ = link length, $s$ ≈ $2 \times 10^8$ m/s
Processing and queueing delays have no formula; processing is typically < 1 ms, queueing depends on congestion

Store-and-forward end-to-end delay over $N$ links of rate $R$ (ignoring prop/queue): $N \cdot \dfrac{L}{R}$

Traffic intensity: $\dfrac{L \cdot a}{R}$ — $a$ = average packet arrival rate. Greater than 1 → queue grows without bound; near 0 → little queueing delay.

Throughput: bottleneck link — $\text{throughput} = \min(R_1, R_2, \ldots, R_N)$. File transfer time ≈ $F / \text{throughput}$.

Circuit vs. packet switching: circuit supports $R / r_{user}$ users (e.g. 1 Gbps / 100 Mbps = 10). Packet switching uses the binomial probability that more than $k$ of $n$ users are active at once.

## Chapter 2 — HTTP timing

With $O$ = object transmission time:

Non-persistent HTTP: $2 \cdot RTT + O$ per object (one RTT for the TCP handshake, one for request/response)
Persistent HTTP: $2 \cdot RTT$ for the first object, then $RTT + O$ for each additional one
Persistent + pipelined: roughly $2 \cdot RTT$ total plus transmission times, since all requests go out at once

A page with a base HTML file and $n$ referenced objects: non-persistent ≈ $2(n+1) \cdot RTT$; persistent ≈ $(n+2) \cdot RTT$.

## Chapter 3 — Transport layer

Checksum: one’s-complement of the sum of all 16-bit words (wrap carry-outs back into the low bit).

Stop-and-wait utilization:
$U = \dfrac{L/R}{RTT + L/R}$

Pipelined utilization with window of $N$ packets:
$U = \dfrac{N \cdot (L/R)}{RTT + L/R}$ (capped at 1)

RTT estimation and timeout:

$EstimatedRTT = (1-\alpha) \cdot EstimatedRTT + \alpha \cdot SampleRTT$, with $\alpha = 0.125$
$DevRTT = (1-\beta) \cdot DevRTT + \beta \cdot |SampleRTT - EstimatedRTT|$, with $\beta = 0.25$
$TimeoutInterval = EstimatedRTT + 4 \cdot DevRTT$

Sequence / ACK numbers:

Seq # = byte-stream number of the first byte in the segment
ACK # = seq # of the next byte expected = last received seq + number of bytes received
SYN and FIN each consume one sequence number (so SYN with seq 1000 → ACK 1001)

Flow control:

$rwnd = RcvBuffer - (LastByteRcvd - LastByteRead)$
Sender must keep $LastByteSent - LastByteAcked \le rwnd$

Congestion control (TCP Reno):

Sender may have at most $\min(cwnd, rwnd)$ bytes unacknowledged
Sending rate ≈ $\dfrac{cwnd}{RTT}$
Slow start: cwnd doubles each RTT, so at round $k$ it’s $2^{k-1}$ MSS
Congestion avoidance: cwnd += 1 MSS per RTT (each ACK adds $MSS \cdot \dfrac{MSS}{cwnd}$)
Triple duplicate ACK: $ssthresh = cwnd/2$, $cwnd = ssthresh + 3\,MSS$, enter fast recovery
Timeout: $ssthresh = cwnd/2$, $cwnd = 1\,MSS$, enter slow start
Slow start ends and congestion avoidance begins when $cwnd \ge ssthresh$
Average AIMD throughput: $\approx \dfrac{3}{4} \cdot \dfrac{W \cdot MSS}{RTT}$, where $W$ is the window size when loss occurs
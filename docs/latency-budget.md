# Latency Budget (<8 ms aspirational)

- Sampling @120 Hz: 8.33 ms period (coalesced to sub-frame deltas).
- UDP send + LAN transit: 0.5-2.0 ms typical.
- Daemon decode + jitter/smoothing + injection: 0.5-1.5 ms target.
- Display pipeline response overlap and prediction reduce perceived lag.

For Sprint-0 PoC, measured one-way estimate from sample run is ~2.9-3.2 ms on local setup (`benchmarks/latency-test/sample-results.csv`).

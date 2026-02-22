# Latency Test

1. Start daemon: `./target/release/desktop-daemon --listen-port 55555`
2. Run sender: `python3 phone_sender.py --host <daemon_ip> --port 55555 --hz 120 --samples 300`
3. Inspect `latency_results.csv` for one-way estimate and median.

Method: timestamps on sender, daemon echoes packet; sender computes RTT and estimates one-way latency as RTT/2.

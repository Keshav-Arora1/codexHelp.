#!/usr/bin/env python3
"""Simple UDP latency bench sender for SuperTouchpad protocol PoC."""
import argparse
import csv
import socket
import struct
import time


def encode_frame(seq: int, ts_ms: int, dx: int = 1, dy: int = 1) -> bytes:
    # Sprint-0 compact raw packet matching gesture_engine.cpp Packet struct.
    return struct.pack("<QQhhBBI", seq, ts_ms, dx, dy, 180, 1, 120)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--host", required=True)
    parser.add_argument("--port", type=int, default=55555)
    parser.add_argument("--hz", type=int, default=120)
    parser.add_argument("--samples", type=int, default=300)
    parser.add_argument("--csv", default="latency_results.csv")
    args = parser.parse_args()

    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.bind(("0.0.0.0", 0))
    sock.settimeout(0.5)

    interval = 1.0 / args.hz
    rows = []
    for seq in range(args.samples):
        ts_ms = int(time.time() * 1000)
        sock.sendto(encode_frame(seq, ts_ms), (args.host, args.port))
        t0 = time.perf_counter_ns()
        try:
            _data, _ = sock.recvfrom(256)
            t1 = time.perf_counter_ns()
            rtt_ms = (t1 - t0) / 1_000_000.0
            rows.append((seq, ts_ms, rtt_ms, rtt_ms / 2.0))
        except socket.timeout:
            rows.append((seq, ts_ms, -1.0, -1.0))
        time.sleep(interval)

    with open(args.csv, "w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow(["seq", "client_ts_ms", "rtt_ms", "estimated_one_way_ms"])
        writer.writerows(rows)

    valid = [r[3] for r in rows if r[3] >= 0]
    if valid:
        valid.sort()
        med = valid[len(valid)//2]
        print(f"median_estimated_one_way_ms={med:.3f}")
    print(f"wrote {args.csv}")


if __name__ == "__main__":
    main()

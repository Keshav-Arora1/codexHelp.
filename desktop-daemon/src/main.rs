//! SuperTouchpad desktop daemon Sprint-0 PoC.

use desktop_daemon::hid_inject;
use desktop_daemon::jitter_buffer::JitterBuffer;
use desktop_daemon::protocol;
use desktop_daemon::protocol::pb::BenchEcho;
use desktop_daemon::smoothing::AdaptiveSmoother;

use anyhow::{Context, Result};
use clap::Parser;
use hid_inject::HidInjector;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::UdpSocket;
use tokio::time::interval;
use tracing::info;

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value_t = 55555)]
    listen_port: u16,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_millis() as u64
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();

    let socket = UdpSocket::bind(("0.0.0.0", args.listen_port))
        .await
        .with_context(|| format!("failed to bind UDP port {}", args.listen_port))?;
    info!("listening on udp://0.0.0.0:{}", args.listen_port);

    #[cfg(target_os = "linux")]
    let mut injector = hid_inject::platform::LinuxUInput::create()?;

    #[cfg(target_os = "windows")]
    let mut injector = hid_inject::platform::WindowsInjector::create()?;

    #[cfg(target_os = "macos")]
    let mut injector = hid_inject::platform::MacInjector::create()?;

    let mut smoother = AdaptiveSmoother::new();
    let mut jitter = JitterBuffer::new(64);
    let mut buf = [0u8; 2048];
    let mut stats_tick = interval(Duration::from_secs(1));
    let mut packets = 0u64;

    loop {
        tokio::select! {
            recv = socket.recv_from(&mut buf) => {
                let (len, src) = recv?;
                if let Ok(frame) = protocol::decode_frame(&buf[..len]) {
                    packets += 1;
                    for m in frame.moves {
                        jitter.push((m.dx, m.dy));
                    }
                    while let Some((dx,dy)) = jitter.pop() {
                        let (sx, sy) = smoother.apply(dx, dy);
                        injector.inject_relative(sx, sy)?;
                    }
                    let echo = BenchEcho { seq: frame.seq, client_ts_ms: frame.ts_ms, server_rx_ts_ms: now_ms(), server_tx_ts_ms: now_ms() };
                    let mut out = Vec::with_capacity(48);
                    prost::Message::encode(&echo, &mut out)?;
                    let _ = socket.send_to(&out, src).await;
                }
            }
            _ = stats_tick.tick() => {
                info!(packets_per_sec = packets, jitter_depth = jitter.len(), "daemon_stats");
                packets = 0;
            }
        }
    }
}

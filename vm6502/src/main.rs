// sovereign 6502 VM — control plane for dual runtime
// Implements the sovereign heartbeat (T0-T10) + MMIO doorbell interface
// Author: Ahmad Ali Parr
// Trust: Bel Esprit D'Accord Irrevocable Trust · EIN 42-697643

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

mod cpu;
mod memory;
mod mmio;
mod heartbeat;
mod worm;

use heartbeat::HeartbeatLattice;
use mmio::DoorbellMMIO;
use worm::WormChain;

#[tokio::main]
async fn main() {
    println!("[6502] Sovereign VM starting...");
    println!("[6502] θ = 89/2462");

    let worm = WormChain::new("/sovereign/worm/chain.jsonl");
    let doorbell = DoorbellMMIO::new("/sovereign/doorbell/mmio.sock");
    let mut lattice = HeartbeatLattice::new();

    // Boot sequence: T0 → T10
    for tick in 0..=10 {
        let phase = lattice.advance(tick);
        println!("[6502] {phase}");
        worm.seal("6502", &format!("tick={tick}"), &phase).await;
        tokio::time::sleep(Duration::from_millis(12)).await; // 12ps per gate tick
    }

    println!("[6502] SOVEREIGN_ACTIVE  QED");
    println!("[6502] Steady-state heartbeat loop starting...");

    // Steady-state: emit telemetry, service doorbell
    let mut cycle: u64 = 0;
    loop {
        cycle += 1;
        lattice.tick();

        // Emit telemetry on port 9090 every 100 cycles
        if cycle % 100 == 0 {
            let status = serde_json::json!({
                "agent": "6502",
                "cycle": cycle,
                "phase": lattice.current_phase(),
                "entropy": lattice.entropy(),
                "theta": 89.0_f64 / 2462.0_f64,
                "status": "SOVEREIGN_ACTIVE",
            });
            println!("[6502] {}", status);
        }

        // Service doorbell (check for pending MMIO kicks)
        if let Some(descriptor) = doorbell.poll() {
            println!("[6502] Doorbell kick received: descriptor={descriptor:#x}");
            worm.seal("6502", "doorbell_kick", &format!("desc={descriptor:#x}")).await;
        }

        tokio::time::sleep(Duration::from_micros(220)).await; // 220 cycle budget
    }
}

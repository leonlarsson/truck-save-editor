//! A stand-in for the game with the editor's plugin: sends invented snapshots on the plugin's
//! port, ten a second, exactly as the plugin does (`live::serve`), so Live can be tried and timed
//! on Windows without the game. The truck drives in a circle near Bremen at 80 km/h. Nothing in it
//! is from a real save.
//!
//! ```text
//! cargo run --release -p live --example fake_game            # until stopped (Ctrl+C)
//! cargo run --release -p live --example fake_game -- 300     # for 300 seconds
//! ```

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use live::{Job, Snapshot};

/// The circle: its middle (east, south, in the game's metres), its radius, and the speed.
const MIDDLE: (f64, f64) = (-3400.0, -12500.0);
const RADIUS: f64 = 1500.0;
const METRES_A_SECOND: f64 = 22.2;
/// How often the snapshot changes: as often as the plugin sends it.
const STEP: Duration = Duration::from_millis(100);

fn main() {
    let seconds: Option<u64> = std::env::args().nth(1).and_then(|text| text.parse().ok());
    let snapshot = Arc::new(Mutex::new(invented()));
    // Kept for as long as it runs: dropping it stops sending.
    let server = match live::serve(snapshot.clone()) {
        Ok(server) => server,
        Err(error) => {
            eprintln!(
                "Couldn't take the plugin's port {} ({error}). Is the game running?",
                live::PORT
            );
            std::process::exit(1);
        }
    };
    println!("Sending as the game would, on port {}.", server.port());
    let started = Instant::now();
    loop {
        let elapsed = started.elapsed();
        if seconds.is_some_and(|seconds| elapsed.as_secs() >= seconds) {
            break;
        }
        // Round the circle, counterclockwise as seen on the map.
        let angle = elapsed.as_secs_f64() * METRES_A_SECOND / RADIUS;
        {
            let mut now = snapshot.lock().unwrap_or_else(PoisonError::into_inner);
            now.x = MIDDLE.0 + RADIUS * angle.cos();
            now.z = MIDDLE.1 - RADIUS * angle.sin();
            // Heading: 0 to 1 counterclockwise from north; going round, the truck faces along
            // the circle.
            now.heading = ((angle / std::f64::consts::TAU + 0.25).rem_euclid(1.0)) as f32;
            now.session_km = (elapsed.as_secs_f64() * METRES_A_SECOND / 1000.0) as f32;
        }
        std::thread::sleep(STEP);
    }
}

/// A drive in progress, with a job: invented values only.
fn invented() -> Snapshot {
    Snapshot {
        plugin_version: live::PLUGIN_VERSION,
        game: "eut2".to_string(),
        game_minutes: 3 * 1440 + 14 * 60 + 25,
        rest_stop_minutes: 312,
        has_position: true,
        x: MIDDLE.0 + RADIUS,
        z: MIDDLE.1,
        speed: METRES_A_SECOND as f32,
        rpm: 1250.0,
        gear: 11,
        speed_limit: 25.0,
        fuel: 612.0,
        fuel_capacity: 1000.0,
        fuel_range_km: 1840.0,
        odometer_km: 48_210.0,
        is_trailer_connected: true,
        truck_brand: "Scania".to_string(),
        truck_name: "S".to_string(),
        job: Some(Job {
            cargo_id: "apples".to_string(),
            cargo: "Apples".to_string(),
            source_city_id: "hamburg".to_string(),
            source_city: "Hamburg".to_string(),
            source_company: "Tradeaux".to_string(),
            destination_city_id: "berlin".to_string(),
            destination_city: "Berlin".to_string(),
            destination_company: "Posped".to_string(),
            income: 18_400,
            planned_distance_km: 480,
            cargo_mass_kg: 18_000.0,
            is_cargo_loaded: true,
            ..Job::default()
        }),
        ..Snapshot::default()
    }
}

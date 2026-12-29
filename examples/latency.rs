//! The same service measured with more and more requests. See how the limits get closer.
//!
//! ```sh
//! cargo run --example latency
//! ```
use percentile::{Error, Percentile};
use rand::{RngExt, SeedableRng, rngs::SmallRng};
use std::time::Duration;

fn main() -> Result<(), Error> {
    let mut rng = SmallRng::seed_from_u64(1);
    // A few requests take much longer than the rest. The real p99 is 200 ms.
    let mut request = || Duration::from_secs_f64(0.02 / rng.random_range(0.0..1.0_f64).sqrt());

    let p99 = Percentile::new(0.99);
    println!("samples needed: {}", p99.samples_needed()?);
    for requests in [100, 1000, 10_000, 100_000] {
        let mut latencies: Vec<_> = (0..requests).map(|_| request()).collect();
        println!("{:.0}", p99.of(&mut latencies)?);
    }
    Ok(())
}

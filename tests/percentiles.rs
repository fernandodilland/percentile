//! Known positions, real probabilities, and what cannot be calculated.
#![allow(clippy::cast_precision_loss, clippy::float_cmp)]
use percentile::{Error, Percentile, Ranks};
use proptest::prelude::*;
use std::time::Duration;

/// Calculated apart in `ranks.py`, with exact fractions and with `SciPy`.
#[test]
fn the_same_positions() {
    let mut count = 0;
    for line in include_str!("data/ranks.txt").lines() {
        let fields: Vec<_> = line.split(' ').collect();
        let (fraction, confidence) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
        let [samples, low, high]: [u64; 3] = [0, 3, 4].map(|i| fields[i].parse().unwrap());
        let ranks = Percentile::new(fraction)
            .confidence(confidence)
            .ranks(samples)
            .unwrap();
        assert_eq!(ranks.low.unwrap_or(0), low, "{line}");
        assert_eq!(ranks.high.unwrap_or(samples + 1), high, "{line}");
        count += 1;
    }
    assert_eq!(count, 1463);
}

#[test]
fn from_samples() {
    let mut samples: Vec<u32> = (1..=1000).map(|i| i * 7 % 1009).collect();
    samples.sort_unstable();
    let expected = [983, 990, 997].map(|rank| samples[rank - 1]);
    samples.sort_unstable_by_key(|sample| sample.reverse_bits());
    let p99 = Percentile::new(0.99).of(&mut samples).unwrap();
    assert_eq!([p99.low.unwrap(), p99.value, p99.high.unwrap()], expected);
    assert_eq!((p99.samples, p99.confidence), (1000, 0.95));

    let mut equal = [2.5; 400];
    let median = Percentile::new(0.5).of(&mut equal).unwrap();
    assert_eq!(
        (median.low, median.value, median.high),
        (Some(2.5), 2.5, Some(2.5))
    );
    let alone = Percentile::new(0.5).of(&mut [3]).unwrap();
    assert_eq!((alone.low, alone.value, alone.high), (None, 3, None));
}

#[test]
fn how_many_samples() {
    let needed = |fraction| Percentile::new(fraction).samples_needed();
    assert_eq!(
        [0.5, 0.9, 0.95, 0.99, 0.999].map(|p| needed(p).unwrap()),
        [6, 36, 72, 368, 3688]
    );
    for fraction in [0.0001, 0.02, 0.3, 0.5, 0.75, 0.9, 0.99, 0.999, 0.99999] {
        for confidence in [0.01, 0.5, 0.9, 0.95, 0.99, 0.999_999] {
            let percentile = Percentile::new(fraction).confidence(confidence);
            let needed = percentile.samples_needed().unwrap();
            let both = |samples| {
                let ranks = percentile.ranks(samples).unwrap();
                ranks.low.is_some() && ranks.high.is_some()
            };
            assert!(both(needed), "{fraction} {confidence}");
            assert!(needed == 1 || !both(needed - 1), "{fraction} {confidence}");
        }
    }
    assert_eq!(needed(1e-300), Ok(u64::MAX));
}

/// 0.07 * 100 is 7.000000000000001 with floating point numbers.
#[test]
fn the_rank_of_round_percentiles() {
    for samples in [100, 1000, 100_000] {
        for part in 1..samples {
            let ranks = Percentile::new(part as f64 / samples as f64)
                .ranks(samples)
                .unwrap();
            assert_eq!(ranks.value, part);
        }
    }
    let value = |fraction, samples| Percentile::new(fraction).ranks(samples).unwrap().value;
    assert_eq!(
        [
            value(0.5, 5),
            value(0.5, 4),
            value(0.99, 101),
            value(1e-9, 5)
        ],
        [3, 2, 100, 1]
    );
}

/// How often the limits have the real percentile, in 4,000 repetitions.
#[test]
fn the_confidence_is_real() {
    use rand::{RngExt, SeedableRng, rngs::SmallRng};
    let mut rng = SmallRng::seed_from_u64(1);
    // Very uneven, as latencies are. The percentile `p` of 1 / u is 1 / (1 - p).
    let mut found = 0;
    for _ in 0..4000 {
        let mut samples: Vec<f64> = (0..500).map(|_| 1.0 / rng.random::<f64>()).collect();
        let p99 = Percentile::new(0.99).of(&mut samples).unwrap();
        found += i32::from(p99.low.unwrap() <= 100.0 && 100.0 <= p99.high.unwrap());
    }
    // The exact probability is 98.0 %, and the deviation is 9.
    assert!((3885..=3955).contains(&found), "{found}");
    // With many ties: the 0.3 of a dice is a 2.
    let mut found = 0;
    for _ in 0..4000 {
        let mut samples: Vec<u8> = (0..30).map(|_| rng.random_range(1..=6)).collect();
        let estimate = Percentile::new(0.3).of(&mut samples).unwrap();
        found += i32::from(estimate.low.unwrap() <= 2 && 2 <= estimate.high.unwrap());
    }
    assert!(found >= 3800, "{found}");
}

#[test]
fn messages() {
    let mut samples: Vec<_> = (1..=1000).map(Duration::from_millis).collect();
    let p99 = Percentile::new(0.99);
    let text = p99.of(&mut samples).unwrap().to_string();
    assert_eq!(text, "990ms (983ms to 997ms, 95% confidence, 1000 samples)");
    let text = p99
        .confidence(0.999)
        .of(&mut samples[..300])
        .unwrap()
        .to_string();
    assert!(
        text.ends_with(" to ?, 99.9% confidence, 300 samples)"),
        "{text}"
    );
    // 0.57 * 100 is 56.99999999999999 with floating point numbers.
    let text = p99.confidence(0.57).of(&mut [1; 9]).unwrap().to_string();
    assert_eq!(text, "1 (1 to ?, 57% confidence, 9 samples)");
    let thirds = |i: i32| f64::from(i) / 3.0;
    let median = Percentile::new(0.5)
        .of(&mut [1, 2, 3, 4, 5, 6].map(thirds))
        .unwrap();
    assert_eq!(
        format!("{median:.2}"),
        "1.00 (0.33 to 2.00, 95% confidence, 6 samples)"
    );
}

#[test]
fn what_cannot_be_calculated() {
    let p99 = Percentile::new(0.99);
    assert_eq!(p99.of::<u8>(&mut []), Err(Error::Empty));
    assert_eq!(p99.ranks(0), Err(Error::Empty));
    assert_eq!(p99.of(&mut [1.0, f64::NAN, 2.0]), Err(Error::NotComparable));
    assert_eq!(
        Percentile::new(99.0).samples_needed(),
        Err(Error::Fraction(99.0))
    );
    for wrong in [0.0, 1.0, -0.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            Percentile::new(wrong).ranks(9),
            Err(Error::Fraction(_))
        ));
        assert!(matches!(
            p99.confidence(wrong).ranks(9),
            Err(Error::Confidence(_))
        ));
    }
    let message = Percentile::new(99.0).ranks(9).unwrap_err().to_string();
    assert_eq!(
        message,
        "the percentile has to be between 0 and 1, such as 0.99, not 99"
    );
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn any_samples(
        samples in proptest::collection::vec(-50..50_i32, 1..200),
        fraction in 0.000_001..0.999_999, confidence in 0.000_001..0.999_999,
    ) {
        let percentile = Percentile::new(fraction).confidence(confidence);
        let Ranks { low, value, high, .. } = percentile.ranks(samples.len() as u64).unwrap();
        prop_assert!(low.unwrap_or(1) <= value && value <= high.unwrap_or(u64::MAX));

        let mut sorted = samples.clone();
        sorted.sort_unstable();
        let at = |rank: u64| sorted[usize::try_from(rank).unwrap() - 1];
        let mut samples = samples;
        let estimate = percentile.of(&mut samples).unwrap();
        prop_assert_eq!(estimate.value, at(value));
        prop_assert_eq!((estimate.low, estimate.high), (low.map(at), high.map(at)));
        samples.sort_unstable();
        prop_assert_eq!(samples, sorted);
    }

    /// Neither the smallest nor the largest numbers panic or take long.
    #[test]
    fn any_ranks(samples in 1..=u64::MAX, shift in 14..64_u32, tiny in -300..-1_i32, side: bool) {
        let samples = (samples >> shift).max(1);
        let tiny = 10_f64.powi(tiny);
        let percentile = Percentile::new(if side { tiny } else { 1.0 - tiny.max(1e-16) });
        let ranks = percentile.ranks(samples).unwrap();
        prop_assert!((1..=samples).contains(&ranks.value));
        prop_assert!(ranks.low.unwrap_or(1) <= ranks.value);
        prop_assert!(ranks.high.unwrap_or(samples) >= ranks.value);
    }
}

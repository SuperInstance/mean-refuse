//! Refuse a reported mean that the samples cannot support.
//!
//! A mean must lie between the sample minimum and maximum. A reported `f32`
//! is accepted only when it equals the `f32` rounding of the `f64` recompute,
//! or when the reported value promoted to `f64` equals that recompute exactly.

/// Why a reported mean was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum MeanError {
    Empty,
    NonFinite,
    OutsideRange { reported: f64, min: f64, max: f64 },
    Disagrees { reported: f64, recomputed: f64 },
}

/// The accepted mean, recomputed in f64.
#[derive(Debug, Clone, PartialEq)]
pub struct AcceptedMean {
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

/// Recompute the mean of `samples` in f64 and refuse `reported` when it
/// falls outside the sample range, or when it is neither the `f32` rounding
/// of that recompute nor an exact `f64` match of the recompute.
pub fn check_mean(samples: &[f32], reported: f32) -> Result<AcceptedMean, MeanError> {
    if samples.is_empty() {
        return Err(MeanError::Empty);
    }
    if !reported.is_finite() || samples.iter().any(|sample| !sample.is_finite()) {
        return Err(MeanError::NonFinite);
    }
    let mut min = f64::from(samples[0]);
    let mut max = min;
    let mut sum = 0.0f64;
    for sample in samples {
        let value = f64::from(*sample);
        min = min.min(value);
        max = max.max(value);
        sum += value;
    }
    let recomputed = sum / samples.len() as f64;
    let reported_f64 = f64::from(reported);
    if reported_f64 < min || reported_f64 > max {
        return Err(MeanError::OutsideRange {
            reported: reported_f64,
            min,
            max,
        });
    }
    let rounded = recomputed as f32;
    if reported != rounded && reported_f64 != recomputed {
        return Err(MeanError::Disagrees {
            reported: reported_f64,
            recomputed,
        });
    }
    Ok(AcceptedMean {
        mean: recomputed,
        min,
        max,
        count: samples.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equal_sample() -> f32 {
        0.184790775_f64 as f32
    }

    #[test]
    fn lab_float_average_above_the_maximum_is_refused() {
        let samples = vec![equal_sample(); 8];
        let err = check_mean(&samples, 0.186376).unwrap_err();
        match err {
            MeanError::OutsideRange { reported, max, .. } => {
                assert!(reported > max);
            }
            other => panic!("expected outside range, got {other:?}"),
        }
    }

    #[test]
    fn matching_mean_is_accepted() {
        let accepted = check_mean(&[1.0, 3.0], 2.0).unwrap();
        assert_eq!(accepted.mean, 2.0);
        assert_eq!(accepted.count, 2);
    }

    #[test]
    fn empty_samples_are_refused() {
        assert_eq!(check_mean(&[], 0.0), Err(MeanError::Empty));
    }

    #[test]
    fn nan_sample_is_refused() {
        assert_eq!(check_mean(&[1.0, f32::NAN], 1.0), Err(MeanError::NonFinite));
    }

    #[test]
    fn one_ulp_above_half_on_zero_one_is_disagrees() {
        let one_ulp = f32::from_bits(0x3f00_0001);
        assert_eq!(one_ulp.to_bits(), 0.5f32.to_bits() + 1);
        let err = check_mean(&[0.0, 1.0], one_ulp).unwrap_err();
        match err {
            MeanError::Disagrees {
                reported,
                recomputed,
            } => {
                assert_eq!(reported, f64::from(one_ulp));
                assert_eq!(recomputed, 0.5);
            }
            other => panic!("expected disagrees, got {other:?}"),
        }
    }

    #[test]
    fn in_range_point_four_on_zero_one_is_disagrees() {
        let err = check_mean(&[0.0, 1.0], 0.4).unwrap_err();
        match err {
            MeanError::Disagrees {
                reported,
                recomputed,
            } => {
                assert_eq!(reported, f64::from(0.4f32));
                assert_eq!(recomputed, 0.5);
            }
            other => panic!("expected disagrees, got {other:?}"),
        }
    }

    #[test]
    fn eight_equal_lab_samples_accept_the_same_reported_mean() {
        let sample = equal_sample();
        let samples = vec![sample; 8];
        let accepted = check_mean(&samples, sample).unwrap();
        assert_eq!(accepted.mean, f64::from(sample));
        assert_eq!(accepted.count, 8);
    }

    #[test]
    fn million_equal_lab_samples_accept_the_same_reported_mean() {
        let sample = equal_sample();
        let samples = vec![sample; 1_000_000];
        let accepted = check_mean(&samples, sample).unwrap();
        assert_eq!(accepted.mean, f64::from(sample));
        assert_eq!(accepted.count, 1_000_000);
    }

    #[test]
    fn million_equal_lab_samples_refuse_the_printed_average() {
        let samples = vec![equal_sample(); 1_000_000];
        let err = check_mean(&samples, 0.186376).unwrap_err();
        match err {
            MeanError::OutsideRange { reported, max, .. } => {
                assert!(reported > max);
            }
            other => panic!("expected outside range, got {other:?}"),
        }
    }

    #[test]
    fn rounded_third_is_accepted_when_recompute_is_not_an_f32() {
        let samples = [1.0f32, 2.0, 2.0];
        let recomputed = (1.0f64 + 2.0 + 2.0) / 3.0;
        let rounded = recomputed as f32;
        assert_ne!(f64::from(rounded), recomputed);
        let accepted = check_mean(&samples, rounded).unwrap();
        assert_eq!(accepted.mean, recomputed);
    }
}

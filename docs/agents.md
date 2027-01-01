# mean-refuse agent contract

## Call

- `check_mean(samples: &[f32], reported: f32) -> Result<AcceptedMean, MeanError>`
- `AcceptedMean { mean, min, max, count }`
- `MeanError`: `Empty`, `NonFinite`, `OutsideRange { reported, min, max }`, `Disagrees { reported, recomputed }`

## Success

`Ok(AcceptedMean)` when samples are non-empty and finite, `reported` is finite, `reported` lies in `[min, max]`, and `reported` equals the `f32` rounding of the f64 recompute, or the reported value promoted to f64 equals that recompute exactly. The returned `mean` is the recompute.

`[1.0, 3.0]` reported `2.0` is accepted. Eight equal samples of `(0.184790775_f64 as f32)`, or a million of them, accept when the reported mean is that same `f32`.

## Failure

- Empty samples: `Empty`.
- NaN or infinite sample or reported mean: `NonFinite`.
- Reported mean outside the sample range: `OutsideRange`. Samples all equal to `(0.184790775_f64 as f32)` with reported `0.186376` refuse this way, including a million of those samples.
- Reported mean inside the range that equals neither the `f32` rounding of the f64 recompute nor the recompute exactly: `Disagrees`. `[0.0, 1.0]` reported `0.4` refuses this way. One ulp above `0.5` on `[0.0, 1.0]` (bits `0x3f000001`) also refuses this way.

## Invariants

- Min, max, and the sum are computed in f64 from the f32 samples.
- The range test runs before the disagreement test.
- The accepted mean is the recompute, not the reported print.
- A reported `f32` is accepted only when it equals the `f32` rounding of the f64 recompute, or when `f64(reported)` equals the f64 recompute exactly.

## Out of scope

Sample collection, print formatting, medians, variances, and confidence intervals.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. An accepted mean does not prove the samples are true measurements. A refusal does not prove the caller's accumulator was f32. Matching the `f32` rounding of the recompute does not prove the printed digits were gathered without error.

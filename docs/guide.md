# mean-refuse guide

## Why the printed mean is checked

A reported mean must lie between the sample minimum and maximum. It must also match a wider recompute of the same samples. Equal `f32` samples can still print an average above the maximum when a narrower accumulator drifts. This crate recomputes in `f64` and refuses that print.

The lab case is samples all equal to `(0.184790775_f64 as f32)` with reported mean `0.186376`. That reported value sits above the sample, so the crate refuses it.

## Call

```rust
use mean_refuse::check_mean;

let samples = [0.184790775_f64 as f32; 8];
assert!(check_mean(&samples, 0.186376).is_err());
assert!(check_mean(&[1.0, 3.0], 2.0).is_ok());
```

`check_mean(samples, reported)` takes `f32` samples and an `f32` reported mean.

## Success

`Ok(AcceptedMean { mean, min, max, count })`. `mean` is the f64 recompute, not the reported print. A matching mean such as `[1.0, 3.0]` reported `2.0` is accepted.

A reported `f32` is accepted only when it equals the `f32` rounding of the f64 recompute, or when the reported value promoted to f64 equals that recompute exactly. Eight equal lab samples, or a million of them, accept when the reported mean is that same `f32`.

When the recompute is not itself an `f32`, the correctly rounded `f32` is still accepted. `[1.0, 2.0, 2.0]` recomputes to `5/3`, and the `f32` rounding of that value is accepted.

## Failure

| `MeanError` | Meaning |
|---|---|
| `Empty` | no samples |
| `NonFinite` | a sample or the reported mean is NaN or infinite |
| `OutsideRange { reported, min, max }` | the reported mean is below the minimum or above the maximum |
| `Disagrees { reported, recomputed }` | the reported mean is inside the range and matches neither the `f32` rounding of the f64 recompute nor the recompute exactly |

A mean inside the range that disagrees with the f64 recompute is refused. `[0.0, 1.0]` recomputes to `0.5`. Reported `0.4` is inside `[0.0, 1.0]` and returns `Disagrees`. One ulp above `0.5` (bits `0x3f000001`, value `0.50000005960464478`) is also inside `[0.0, 1.0]` and returns `Disagrees`.

Reported `0.186376` on eight equal lab samples, or on a million of them, returns `OutsideRange`.

## Invariants

- Empty samples refuse.
- NaN or infinite samples refuse.
- NaN or infinite reported means refuse.
- The range check uses the samples promoted to f64.
- The recompute sums those f64 values and divides by the sample count.
- The range test runs before the disagreement test.
- The accepted `mean` is the recompute.
- Acceptance requires the reported `f32` to equal the `f32` rounding of the recompute, or the promoted reported value to equal the recompute exactly.

## Out of scope

Collecting samples, choosing a print format, computing a median, and checking a reported variance or confidence interval.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. An accepted mean does not prove the samples were measured correctly. Refusal of `0.186376` does not prove a later printer used f64. Matching the `f32` rounding of the recompute does not prove the samples were gathered without error.

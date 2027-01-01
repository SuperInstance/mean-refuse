# mean-refuse

Refuse a reported mean that falls outside the sample range, or that disagrees with an f64 recompute of the same samples.

A million equal `f32` samples can still print an average above the maximum when the sum is accumulated in `f32`. This crate recomputes in `f64` and refuses that print.

A reported `f32` is accepted only when it equals the `f32` rounding of the `f64` recompute, or when the reported value promoted to `f64` equals that recompute exactly. A value inside `[min, max]` that misses both checks is refused, including one ulp above `0.5` on `[0.0, 1.0]`.

```rust
use mean_refuse::check_mean;

let samples = [0.184790775_f64 as f32; 8];
assert!(check_mean(&samples, 0.186376).is_err());
assert!(check_mean(&[1.0, 3.0], 2.0).is_ok());
```

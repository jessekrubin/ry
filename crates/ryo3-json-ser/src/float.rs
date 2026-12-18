//! float shortcuts
//!
//! integral floats are written as `<int>.0`, like V8's integer path
//! (<https://v8.dev/blog/json-stringify>); `-0.0` and fractions go to zmij

/// what the writer needs from a float
pub(crate) trait JsonFloat: zmij::Float + Copy {
    /// `Some(self as i64)` if `self` is integral and `1 <= |self| < 2^MANTISSA_DIGITS`
    ///
    /// every integer below that is exact, so zmij writes its digits + `.0`;
    /// above it zmij writes the shortest repr (`123456790f32` is `123456792`)
    fn integral(self) -> Option<i64>;

    fn is_finite(self) -> bool;
}

impl JsonFloat for f64 {
    #[inline]
    #[expect(
        clippy::float_cmp,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "exact (2^n is exact too)"
    )]
    fn integral(self) -> Option<i64> {
        const MAX: f64 = (1u64 << f64::MANTISSA_DIGITS) as f64;
        // `&` not `&&`: one branch
        ((1.0..MAX).contains(&self.abs()) & (self.trunc() == self)).then_some(self as i64)
    }

    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

impl JsonFloat for f32 {
    #[inline]
    #[expect(
        clippy::float_cmp,
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        reason = "exact (2^n is exact too)"
    )]
    fn integral(self) -> Option<i64> {
        const MAX: f32 = (1u32 << f32::MANTISSA_DIGITS) as f32;
        ((1.0..MAX).contains(&self.abs()) & (self.trunc() == self)).then_some(self as i64)
    }

    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test values")]
    fn f64_integral_matches_zmij() {
        let mut vs = vec![
            0.0,
            -0.0,
            0.5,
            1.0,
            -1.0,
            1.5,
            2f64.powi(52),
            2f64.powi(53),
            -2f64.powi(53),
        ];
        for e in -5..=60 {
            let p = 2f64.powi(e);
            for d in -3i64..=3 {
                vs.push(f64::from_bits(p.to_bits().wrapping_add_signed(d)));
            }
        }
        for i in (-100_000i64..100_000).step_by(7) {
            vs.extend([i as f64, i as f64 + 0.25, i as f64 * 1e9]);
        }
        for v in vs {
            if let Some(i) = v.integral() {
                assert_eq!(format!("{i}.0"), zmij::Buffer::new().format(v), "{v:e}");
            } else {
                assert!(
                    v.fract() != 0.0 || v.abs() >= 2f64.powi(53) || v.abs() < 1.0,
                    "missed {v:e}"
                );
            }
        }
    }

    #[test]
    #[expect(clippy::cast_precision_loss, reason = "test values")]
    fn f32_integral_matches_zmij() {
        let mut vs = vec![0.0, -0.0, 0.5, 1.0, -1.0, 1.5, 123_456_790.0, 1e10];
        for e in -5..=40 {
            let p = 2f32.powi(e);
            for d in -3i32..=3 {
                vs.push(f32::from_bits(p.to_bits().wrapping_add_signed(d)));
            }
        }
        for i in (-(1i64 << 24)..(1 << 24)).step_by(997) {
            vs.extend([i as f32, i as f32 + 0.25]);
        }
        for v in vs {
            if let Some(i) = v.integral() {
                assert_eq!(format!("{i}.0"), zmij::Buffer::new().format(v), "{v:e}");
            } else {
                assert!(
                    v.fract() != 0.0 || v.abs() >= 2f32.powi(24) || v.abs() < 1.0,
                    "missed {v:e}"
                );
            }
        }
    }
}

//! Pure-Rust IEEE 754 binary16 (`f16`) conversion for ONNX Runtime float16 tensors.

/// Convert an `f32` to IEEE 754 binary16 bits (round-to-nearest-even).
pub fn from_f32(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff).cast_signed();
    let frac = bits & 0x007f_ffff;

    if exp == 0xff {
        // Inf or NaN.
        if frac == 0 {
            return sign | 0x7c00;
        }
        let payload = ((frac >> 13) as u16).max(1);
        return sign | 0x7c00 | payload;
    }

    let unbiased = exp - 127;
    if unbiased > 15 {
        // Overflow to infinity.
        return sign | 0x7c00;
    }
    if unbiased < -24 {
        // Underflow to signed zero.
        return sign;
    }
    if unbiased < -14 {
        // Subnormal binary16.
        let sig = frac | 0x0080_0000;
        let shift = (-14 - unbiased + 13).cast_unsigned();
        let half = 1u32 << (shift - 1);
        let mask = (1u32 << shift) - 1;
        let mut mant = sig >> shift;
        let rem = sig & mask;
        if rem > half || (rem == half && (mant & 1) != 0) {
            mant += 1;
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "subnormal mantissa fits in 11 bits (rounding may carry into exponent 1)"
        )]
        return sign | (mant as u16);
    }

    // Normal binary16 with round-to-nearest-even.
    #[expect(
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        reason = "unbiased is in -14..=15, so unbiased + 15 is in 1..=30"
    )]
    let h_exp = (unbiased + 15) as u16;
    let round_bit = 0x1000u32;
    let rem = frac & 0x1fff;
    let mut h_mant = (frac >> 13) as u16;
    if rem > round_bit || (rem == round_bit && (h_mant & 1) != 0) {
        h_mant += 1;
        if h_mant == 0x0400 {
            let next_exp = h_exp + 1;
            if next_exp >= 31 {
                return sign | 0x7c00;
            }
            return sign | (next_exp << 10);
        }
    }
    sign | (h_exp << 10) | h_mant
}

/// Convert IEEE 754 binary16 bits to `f32`.
pub fn to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits & 0x8000) << 16;
    let exp = u32::from((bits >> 10) & 0x1f);
    let frac = u32::from(bits & 0x03ff);

    let out = if exp == 0 {
        if frac == 0 {
            sign
        } else {
            // Normalise subnormal binary16.
            let mut m = frac;
            let mut e = 127 - 14;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03ff;
            sign | (e << 23) | (m << 13)
        }
    } else if exp == 31 {
        if frac == 0 {
            sign | 0x7f80_0000
        } else {
            sign | 0x7fc0_0000 | (frac << 13)
        }
    } else {
        sign | ((exp + (127 - 15)) << 23) | (frac << 13)
    };
    f32::from_bits(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_exact_values_and_special_cases() {
        for value in [0.0_f32, -0.0, 1.0, -1.0, 0.5, -100.0, 65504.0, -65504.0] {
            let bits = from_f32(value);
            let back = to_f32(bits);
            assert_eq!(back.to_bits(), value.to_bits(), "value={value}");
        }
        assert_eq!(from_f32(-100.0), 0xd640);
        assert!(to_f32(from_f32(f32::INFINITY)).is_infinite());
        assert!(to_f32(from_f32(f32::NEG_INFINITY)).is_infinite());
        assert!(to_f32(from_f32(f32::NAN)).is_nan());
        // Overflow saturates to +/- infinity.
        assert_eq!(to_f32(from_f32(100_000.0)), f32::INFINITY);
        assert_eq!(to_f32(from_f32(-100_000.0)), f32::NEG_INFINITY);
        // Smallest positive subnormal: 2^-24.
        let tiny = 2.0_f32.powi(-24);
        assert_eq!(from_f32(tiny), 0x0001);
        assert_eq!(to_f32(0x0001), tiny);
    }

    #[test]
    fn preserves_typical_mel_and_logit_precision() {
        for i in -200_i16..=200 {
            let v = f32::from(i) * 0.05;
            let back = to_f32(from_f32(v));
            assert!((back - v).abs() <= 0.01, "v={v} back={back}");
        }
    }
}

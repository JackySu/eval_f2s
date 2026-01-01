use std::{ffi::c_char, mem::MaybeUninit};

unsafe extern "C" {
    fn xjb_f64(value: f64, buffer: *mut c_char) -> i32;
    fn xjb_f32(value: f32, buffer: *mut c_char) -> i32;
}

pub const XJB_DOUBLE_BUFFER_SIZE: usize = 33;
pub const XJB_FLOAT_BUFFER_SIZE: usize = 24;

pub struct XjbBuffer {
    buf: [MaybeUninit<u8>; XJB_DOUBLE_BUFFER_SIZE],
}

impl XjbBuffer {
    #[inline]
    pub const fn new() -> Self {
        Self {
            buf: [MaybeUninit::uninit(); XJB_DOUBLE_BUFFER_SIZE],
        }
    }

    #[inline]
    pub fn format_f64(&mut self, value: f64) -> &str {
        let len = unsafe { xjb_f64(value, self.buf.as_mut_ptr().cast()) };
        unsafe {
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                self.buf.as_ptr().cast(),
                len as usize,
            ))
        }
    }

    #[inline]
    pub fn format_f32(&mut self, value: f32) -> &str {
        let len = unsafe { xjb_f32(value, self.buf.as_mut_ptr().cast()) };
        unsafe {
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                self.buf.as_ptr().cast(),
                len as usize,
            ))
        }
    }
}

impl Default for XjbBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xjb_f64() {
        let mut buf = XjbBuffer::new();
        assert_eq!(buf.format_f64(123.45), "123.45");
        // xjb outputs "1000.0" for round numbers
        assert_eq!(buf.format_f64(1000.0), "1000.0");
        assert_eq!(buf.format_f64(0.0), "0.0");
        assert_eq!(buf.format_f64(-123.45), "-123.45");
        // Verify exponential notation works
        let result = buf.format_f64(1e100);
        assert!(result.contains("e") || result.contains("E"));
        let result = buf.format_f64(1e-100);
        assert!(result.contains("e") || result.contains("E"));
    }

    #[test]
    fn test_xjb_f32() {
        let mut buf = XjbBuffer::new();
        assert_eq!(buf.format_f32(123.45f32), "123.45");
        // xjb outputs "1000.0" for round numbers
        assert_eq!(buf.format_f32(1000.0f32), "1000.0");
        assert_eq!(buf.format_f32(0.0f32), "0.0");
        assert_eq!(buf.format_f32(-123.45f32), "-123.45");
    }

    #[test]
    fn test_subnormal_f64() {
        let mut buf = XjbBuffer::new();
        // Smallest positive subnormal
        let result = buf.format_f64(5e-324);
        assert!(!result.is_empty());
        // Another subnormal
        let result = buf.format_f64(1.23e-315);
        assert!(!result.is_empty());
    }

    #[test]
    fn test_subnormal_f32() {
        let mut buf = XjbBuffer::new();
        // Smallest positive subnormal for f32
        let result = buf.format_f32(1e-45f32);
        assert!(!result.is_empty());
    }

    /// Helper to compare xjb and zmij f64 outputs
    /// Returns true if both produce the same numeric value when parsed back
    fn equiv_f64(value: f64) -> bool {
        let mut xjb_buf = XjbBuffer::new();
        let mut zmij_buf = zmij::Buffer::new();

        let xjb_str = xjb_buf.format_f64(value);
        let zmij_str = zmij_buf.format(value);
        dbg!(value, xjb_str, zmij_str);

        // For NaN/Inf, compare string representations (case-insensitive)
        if value.is_nan() {
            return xjb_str.eq_ignore_ascii_case(zmij_str);
        }
        if value.is_infinite() {
            return xjb_str.eq_ignore_ascii_case(zmij_str);
        }

        // For finite numbers, parse back and compare
        let xjb_parsed: f64 = xjb_str.parse().unwrap();
        let zmij_parsed: f64 = zmij_str.parse().unwrap();
        xjb_parsed == zmij_parsed
    }

    /// Helper to compare xjb and zmij f32 outputs
    fn equiv_f32(value: f32) -> bool {
        let mut xjb_buf = XjbBuffer::new();
        let mut zmij_buf = zmij::Buffer::new();

        let xjb_str = xjb_buf.format_f32(value);
        let zmij_str = zmij_buf.format(value);

        // For NaN/Inf, compare string representations (case-insensitive)
        if value.is_nan() {
            return xjb_str.eq_ignore_ascii_case(zmij_str);
        }
        if value.is_infinite() {
            return xjb_str.eq_ignore_ascii_case(zmij_str);
        }

        // For finite numbers, parse back and compare
        let xjb_parsed: f32 = xjb_str.parse().unwrap();
        let zmij_parsed: f32 = zmij_str.parse().unwrap();
        xjb_parsed == zmij_parsed
    }

    #[test]
    fn test_equivalence_f64_basic() {
        // Basic values
        assert!(equiv_f64(0.0), "0.0");
        assert!(equiv_f64(-0.0), "-0.0");
        assert!(equiv_f64(1.0), "1.0");
        assert!(equiv_f64(-1.0), "-1.0");
        assert!(equiv_f64(123.45), "123.45");
        assert!(equiv_f64(-123.45), "-123.45");
        assert!(equiv_f64(0.001), "0.001");
        assert!(equiv_f64(1000.0), "1000.0");
        assert!(equiv_f64(123456789.0), "123456789.0");
    }

    #[test]
    fn test_equivalence_f64_special() {
        // Special values
        assert!(equiv_f64(f64::INFINITY), "inf");
        assert!(equiv_f64(f64::NEG_INFINITY), "-inf");
        assert!(equiv_f64(f64::NAN), "nan");
    }

    #[test]
    fn test_equivalence_f64_exponential() {
        // Large/small exponential values
        assert!(equiv_f64(1e10), "1e10");
        assert!(equiv_f64(1e-10), "1e-10");
        assert!(equiv_f64(1e100), "1e100");
        assert!(equiv_f64(1e-100), "1e-100");
        assert!(equiv_f64(1.7976931348623157e308), "max f64");
        assert!(equiv_f64(2.2250738585072014e-308), "min normal f64");
    }

    #[test]
    fn test_equivalence_f64_constants() {
        // Mathematical constants
        assert!(equiv_f64(std::f64::consts::PI), "PI");
        assert!(equiv_f64(std::f64::consts::E), "E");
        assert!(equiv_f64(std::f64::consts::SQRT_2), "SQRT_2");
        assert!(equiv_f64(std::f64::consts::LN_2), "LN_2");
    }

    #[test]
    fn test_equivalence_f64_subnormal() {
        // Subnormal values
        assert!(equiv_f64(5e-324), "smallest subnormal");
        assert!(equiv_f64(1e-323), "subnormal 1e-323");
        assert!(equiv_f64(1e-320), "subnormal 1e-320");
        assert!(equiv_f64(1e-310), "subnormal 1e-310");
    }

    #[test]
    fn test_equivalence_f32_basic() {
        // Basic values
        assert!(equiv_f32(0.0f32), "0.0");
        assert!(equiv_f32(-0.0f32), "-0.0");
        assert!(equiv_f32(1.0f32), "1.0");
        assert!(equiv_f32(-1.0f32), "-1.0");
        assert!(equiv_f32(123.45f32), "123.45");
        assert!(equiv_f32(-123.45f32), "-123.45");
        assert!(equiv_f32(0.001f32), "0.001");
        assert!(equiv_f32(1000.0f32), "1000.0");
    }

    #[test]
    fn test_equivalence_f32_special() {
        // Special values
        assert!(equiv_f32(f32::INFINITY), "inf");
        assert!(equiv_f32(f32::NEG_INFINITY), "-inf");
        assert!(equiv_f32(f32::NAN), "nan");
    }

    #[test]
    fn test_equivalence_f32_exponential() {
        // Large/small exponential values
        assert!(equiv_f32(1e10f32), "1e10");
        assert!(equiv_f32(1e-10f32), "1e-10");
        assert!(equiv_f32(3.4028235e38f32), "max f32");
        assert!(equiv_f32(1.17549435e-38f32), "min normal f32");
    }

    #[test]
    fn test_equivalence_f32_constants() {
        // Mathematical constants
        assert!(equiv_f32(std::f32::consts::PI), "PI");
        assert!(equiv_f32(std::f32::consts::E), "E");
        assert!(equiv_f32(std::f32::consts::SQRT_2), "SQRT_2");
    }

    #[test]
    fn test_equivalence_f32_subnormal() {
        // Subnormal values
        assert!(equiv_f32(1e-45f32), "smallest subnormal");
        assert!(equiv_f32(1e-44f32), "subnormal 1e-44");
        assert!(equiv_f32(1e-40f32), "subnormal 1e-40");
    }
}

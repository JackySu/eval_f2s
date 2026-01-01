// C wrapper for xjb float-to-string conversion
// Exports xjb::xjb64 and xjb::xjb32 with C linkage for Rust FFI

#include <stdint.h>

// Architecture detection for SIMD
#if defined(__x86_64__) || defined(_M_X64)
#define HAS_SSE2 1
#define HAS_NEON 0
#define HAS_NEON_OR_SSE2 1
#include <emmintrin.h>
#elif defined(__aarch64__) || defined(_M_ARM64)
#define HAS_SSE2 0
#define HAS_NEON 1
#define HAS_NEON_OR_SSE2 1
#include <arm_neon.h>
#else
#define HAS_SSE2 0
#define HAS_NEON 0
#define HAS_NEON_OR_SSE2 0
#endif

// GCC detection
#if defined(__GNUC__) && !defined(__clang__) && !defined(__INTEL_COMPILER)
#define is_real_gcc 1
#else
#define is_real_gcc 0
#endif

// Include the xjb implementation,
// TODO: the structure of xjb can vary by version
// adjust the path as necessary
#include "../xjb/bench/xjb/xjb.cpp"

extern "C" {

// Convert double to string, returns length written
int xjb_f64(double value, char *buffer) {
  char *end = xjb::xjb64(value, buffer);
  *end = '\0';
  return (int)(end - buffer);
}

// Convert float to string, returns length written
int xjb_f32(float value, char *buffer) {
  char *end = xjb::xjb32(value, buffer);
  *end = '\0';
  return (int)(end - buffer);
}

} // extern "C"

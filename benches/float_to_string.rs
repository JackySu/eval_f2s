use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use evf2s::XjbBuffer;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

const SAMPLE_SIZE: usize = 10000;

fn generate_random_f64(rng: &mut ChaCha8Rng) -> Vec<f64> {
    (0..SAMPLE_SIZE)
        .map(|_| {
            let bits: u64 = rng.random();
            // Avoid NaN and Inf for fair comparison
            let exp = (bits >> 52) & 0x7FF;
            if exp == 0x7FF {
                // Replace with a normal number
                f64::from_bits(bits & !(0x7FFu64 << 52) | (0x3FFu64 << 52))
            } else {
                f64::from_bits(bits)
            }
        })
        .collect()
}

fn generate_random_f32(rng: &mut ChaCha8Rng) -> Vec<f32> {
    (0..SAMPLE_SIZE)
        .map(|_| {
            let bits: u32 = rng.random();
            // Avoid NaN and Inf for fair comparison
            let exp = (bits >> 23) & 0xFF;
            if exp == 0xFF {
                // Replace with a normal number
                f32::from_bits(bits & !(0xFFu32 << 23) | (0x7Fu32 << 23))
            } else {
                f32::from_bits(bits)
            }
        })
        .collect()
}

fn generate_subnormal_f64() -> Vec<f64> {
    let mut result = Vec::with_capacity(SAMPLE_SIZE);
    let mut rng = ChaCha8Rng::seed_from_u64(42);

    // Add specific subnormal values
    result.push(5e-324);      // Smallest positive subnormal
    result.push(1e-323);
    result.push(1e-320);
    result.push(1e-315);
    result.push(1e-310);
    result.push(2.2250738585072014e-308); // Largest subnormal (near min normal)

    // Generate random subnormals (exponent = 0, significand != 0)
    while result.len() < SAMPLE_SIZE {
        let significand: u64 = rng.random::<u64>() & ((1u64 << 52) - 1);
        if significand != 0 {
            let sign: u64 = if rng.random::<bool>() { 1 << 63 } else { 0 };
            result.push(f64::from_bits(sign | significand));
        }
    }
    result
}

fn generate_subnormal_f32() -> Vec<f32> {
    let mut result = Vec::with_capacity(SAMPLE_SIZE);
    let mut rng = ChaCha8Rng::seed_from_u64(42);

    // Add specific subnormal values
    result.push(1e-45f32);     // Smallest positive subnormal
    result.push(1e-44f32);
    result.push(1e-42f32);
    result.push(1e-40f32);
    result.push(1.17549435e-38f32); // Near min normal

    // Generate random subnormals (exponent = 0, significand != 0)
    while result.len() < SAMPLE_SIZE {
        let significand: u32 = rng.random::<u32>() & ((1u32 << 23) - 1);
        if significand != 0 {
            let sign: u32 = if rng.random::<bool>() { 1 << 31 } else { 0 };
            result.push(f32::from_bits(sign | significand));
        }
    }
    result
}

fn generate_typical_f64() -> Vec<f64> {
    vec![
        0.0,
        1.0,
        -1.0,
        123.456,
        -123.456,
        0.001,
        1000.0,
        1e10,
        1e-10,
        std::f64::consts::PI,
        std::f64::consts::E,
        std::f64::consts::SQRT_2,
        1.7976931348623157e308, // max f64
        2.2250738585072014e-308, // min normal f64
    ]
}

fn generate_typical_f32() -> Vec<f32> {
    vec![
        0.0f32,
        1.0f32,
        -1.0f32,
        123.456f32,
        -123.456f32,
        0.001f32,
        1000.0f32,
        1e10f32,
        1e-10f32,
        std::f32::consts::PI,
        std::f32::consts::E,
        std::f32::consts::SQRT_2,
        3.4028235e38f32, // max f32
        1.17549435e-38f32, // min normal f32
    ]
}

fn bench_f64_random(c: &mut Criterion) {
    let mut rng = ChaCha8Rng::seed_from_u64(12345);
    let data = generate_random_f64(&mut rng);

    let mut group = c.benchmark_group("f64_random");
    group.throughput(Throughput::Elements(SAMPLE_SIZE as u64));

    group.bench_function("xjb", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(xjb_buf.format_f64(black_box(val)));
            }
        })
    });

    group.bench_function("zmij", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(zmij_buf.format(black_box(val)));
            }
        })
    });

    group.finish();
}

fn bench_f32_random(c: &mut Criterion) {
    let mut rng = ChaCha8Rng::seed_from_u64(12345);
    let data = generate_random_f32(&mut rng);

    let mut group = c.benchmark_group("f32_random");
    group.throughput(Throughput::Elements(SAMPLE_SIZE as u64));

    group.bench_function("xjb", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(xjb_buf.format_f32(black_box(val)));
            }
        })
    });

    group.bench_function("zmij", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(zmij_buf.format(black_box(val)));
            }
        })
    });

    group.finish();
}

fn bench_f64_subnormal(c: &mut Criterion) {
    let data = generate_subnormal_f64();

    let mut group = c.benchmark_group("f64_subnormal");
    group.throughput(Throughput::Elements(SAMPLE_SIZE as u64));

    group.bench_function("xjb", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(xjb_buf.format_f64(black_box(val)));
            }
        })
    });

    group.bench_function("zmij", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(zmij_buf.format(black_box(val)));
            }
        })
    });

    group.finish();
}

fn bench_f32_subnormal(c: &mut Criterion) {
    let data = generate_subnormal_f32();

    let mut group = c.benchmark_group("f32_subnormal");
    group.throughput(Throughput::Elements(SAMPLE_SIZE as u64));

    group.bench_function("xjb", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(xjb_buf.format_f32(black_box(val)));
            }
        })
    });

    group.bench_function("zmij", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            for &val in &data {
                black_box(zmij_buf.format(black_box(val)));
            }
        })
    });

    group.finish();
}

fn bench_f64_typical(c: &mut Criterion) {
    let data = generate_typical_f64();

    let mut group = c.benchmark_group("f64_typical");

    for &val in data.iter() {
        let name = format!("{}", val);

        group.bench_with_input(BenchmarkId::new("xjb", &name), &val, |b, &val| {
            let mut xjb_buf = XjbBuffer::new();
            b.iter(|| {
                let s = xjb_buf.format_f64(black_box(val));
                black_box(s.len())
            })
        });

        group.bench_with_input(BenchmarkId::new("zmij", &name), &val, |b, &val| {
            let mut zmij_buf = zmij::Buffer::new();
            b.iter(|| {
                let s = zmij_buf.format(black_box(val));
                black_box(s.len())
            })
        });
    }

    group.finish();
}

fn bench_f32_typical(c: &mut Criterion) {
    let data = generate_typical_f32();

    let mut group = c.benchmark_group("f32_typical");

    for &val in data.iter() {
        let name = format!("{}", val);

        group.bench_with_input(BenchmarkId::new("xjb", &name), &val, |b, &val| {
            let mut xjb_buf = XjbBuffer::new();
            b.iter(|| {
                let s = xjb_buf.format_f32(black_box(val));
                black_box(s.len())
            })
        });

        group.bench_with_input(BenchmarkId::new("zmij", &name), &val, |b, &val| {
            let mut zmij_buf = zmij::Buffer::new();
            b.iter(|| {
                let s = zmij_buf.format(black_box(val));
                black_box(s.len())
            })
        });
    }

    group.finish();
}

fn bench_single_value(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_value");

    // Test a few specific values individually
    let test_val_f64 = std::f64::consts::PI;
    let test_val_f32 = std::f32::consts::PI;

    group.bench_function("xjb_f64_pi", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            let s = xjb_buf.format_f64(black_box(test_val_f64));
            black_box(s.len())
        })
    });

    group.bench_function("zmij_f64_pi", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            let s = zmij_buf.format(black_box(test_val_f64));
            black_box(s.len())
        })
    });

    group.bench_function("xjb_f32_pi", |b| {
        let mut xjb_buf = XjbBuffer::new();
        b.iter(|| {
            let s = xjb_buf.format_f32(black_box(test_val_f32));
            black_box(s.len())
        })
    });

    group.bench_function("zmij_f32_pi", |b| {
        let mut zmij_buf = zmij::Buffer::new();
        b.iter(|| {
            let s = zmij_buf.format(black_box(test_val_f32));
            black_box(s.len())
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_f64_random,
    bench_f32_random,
    bench_f64_subnormal,
    bench_f32_subnormal,
    bench_f64_typical,
    bench_f32_typical,
    bench_single_value,
);

criterion_main!(benches);

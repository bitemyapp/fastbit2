use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use std::hint::black_box as bh;

// Import all the libraries we're comparing
use fastbit::{BitVec as FastBitVec, BitRead, BitWrite};
use bitvec::prelude::*;
use bv::BitVec as BvBitVec;
use fixedbitset::FixedBitSet;

const SIZES: &[usize] = &[100, 1_000, 10_000, 100_000];

fn bench_set_sequential(c: &mut Criterion) {
    let mut group = c.benchmark_group("set_sequential");

    for size in SIZES {
        group.bench_with_input(BenchmarkId::new("fastbit_u64", size), size, |b, &size| {
            b.iter(|| {
                let mut bv = FastBitVec::<u64>::new(size);
                for i in 0..size {
                    bv.set(bh(i));
                }
                bh(bv)
            });
        });

        group.bench_with_input(BenchmarkId::new("fastbit_u8", size), size, |b, &size| {
            b.iter(|| {
                let mut bv = FastBitVec::<u8>::new(size);
                for i in 0..size {
                    bv.set(bh(i));
                }
                bh(bv)
            });
        });

        group.bench_with_input(BenchmarkId::new("bitvec", size), size, |b, &size| {
            b.iter(|| {
                let mut bv = bitvec![0; size];
                for i in 0..size {
                    bv.set(bh(i), true);
                }
                bh(bv)
            });
        });

        group.bench_with_input(BenchmarkId::new("bv", size), size, |b, &size| {
            b.iter(|| {
                let mut bv: BvBitVec<u64> = BvBitVec::new_fill(false, size as u64);
                for i in 0..size {
                    bv.set(bh(i as u64), true);
                }
                bh(bv)
            });
        });

        group.bench_with_input(BenchmarkId::new("fixedbitset", size), size, |b, &size| {
            b.iter(|| {
                let mut bv = FixedBitSet::with_capacity(size);
                for i in 0..size {
                    bv.insert(bh(i));
                }
                bh(bv)
            });
        });
    }

    group.finish();
}

fn bench_test_sequential(c: &mut Criterion) {
    let mut group = c.benchmark_group("test_sequential");

    for size in SIZES {
        let mut fastbit_u64 = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8 = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv = bitvec![0; *size];
        let mut bv_bv: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv = FixedBitSet::with_capacity(*size);

        // Set every other bit
        for i in (0..*size).step_by(2) {
            fastbit_u64.set(i);
            fastbit_u8.set(i);
            bitvec_bv.set(i, true);
            bv_bv.set(i as u64, true);
            fixedbitset_bv.insert(i);
        }

        group.bench_with_input(BenchmarkId::new("fastbit_u64", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size {
                    if fastbit_u64.test(bh(i)) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fastbit_u8", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size {
                    if fastbit_u8.test(bh(i)) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bitvec", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size {
                    if bitvec_bv[bh(i)] {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bv", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size {
                    if bv_bv.get(bh(i as u64)) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fixedbitset", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size {
                    if fixedbitset_bv.contains(bh(i)) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });
    }

    group.finish();
}

fn bench_count_ones(c: &mut Criterion) {
    let mut group = c.benchmark_group("count_ones");

    for size in SIZES {
        let mut fastbit_u64 = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8 = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv = bitvec![0; *size];
        let mut bv_bv: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv = FixedBitSet::with_capacity(*size);

        // Set every other bit
        for i in (0..*size).step_by(2) {
            fastbit_u64.set(i);
            fastbit_u8.set(i);
            bitvec_bv.set(i, true);
            bv_bv.set(i as u64, true);
            fixedbitset_bv.insert(i);
        }

        group.bench_with_input(BenchmarkId::new("fastbit_u64", size), size, |b, _| {
            b.iter(|| bh(fastbit_u64.count_ones()));
        });

        group.bench_with_input(BenchmarkId::new("fastbit_u8", size), size, |b, _| {
            b.iter(|| bh(fastbit_u8.count_ones()));
        });

        group.bench_with_input(BenchmarkId::new("bitvec", size), size, |b, _| {
            b.iter(|| bh(bitvec_bv.count_ones()));
        });

        group.bench_with_input(BenchmarkId::new("bv", size), size, |b, _| {
            b.iter(|| {
                let mut count = 0u64;
                for i in 0..*size as u64 {
                    if bv_bv.get(i) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fixedbitset", size), size, |b, _| {
            b.iter(|| bh(fixedbitset_bv.count_ones(..)));
        });
    }

    group.finish();
}

fn bench_iteration_dense(c: &mut Criterion) {
    let mut group = c.benchmark_group("iteration_dense");

    for size in SIZES {
        let mut fastbit_u64 = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8 = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv = bitvec![0; *size];
        let mut bv_bv: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv = FixedBitSet::with_capacity(*size);

        // Set every bit
        for i in 0..*size {
            fastbit_u64.set(i);
            fastbit_u8.set(i);
            bitvec_bv.set(i, true);
            bv_bv.set(i as u64, true);
            fixedbitset_bv.insert(i);
        }

        group.bench_with_input(BenchmarkId::new("fastbit_u64", size), size, |b, _| {
            b.iter(|| {
                let count = fastbit_u64.iter().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fastbit_u8", size), size, |b, _| {
            b.iter(|| {
                let count = fastbit_u8.iter().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bitvec", size), size, |b, _| {
            b.iter(|| {
                let count = bitvec_bv.iter_ones().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bv", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size as u64 {
                    if bv_bv.get(i) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fixedbitset", size), size, |b, _| {
            b.iter(|| {
                let count = fixedbitset_bv.ones().count();
                bh(count)
            });
        });
    }

    group.finish();
}

fn bench_iteration_sparse(c: &mut Criterion) {
    let mut group = c.benchmark_group("iteration_sparse");

    for size in SIZES {
        let mut fastbit_u64 = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8 = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv = bitvec![0; *size];
        let mut bv_bv: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv = FixedBitSet::with_capacity(*size);

        // Set every 10th bit (10% density)
        for i in (0..*size).step_by(10) {
            fastbit_u64.set(i);
            fastbit_u8.set(i);
            bitvec_bv.set(i, true);
            bv_bv.set(i as u64, true);
            fixedbitset_bv.insert(i);
        }

        group.bench_with_input(BenchmarkId::new("fastbit_u64", size), size, |b, _| {
            b.iter(|| {
                let count = fastbit_u64.iter().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fastbit_u8", size), size, |b, _| {
            b.iter(|| {
                let count = fastbit_u8.iter().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bitvec", size), size, |b, _| {
            b.iter(|| {
                let count = bitvec_bv.iter_ones().count();
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("bv", size), size, |b, &size| {
            b.iter(|| {
                let mut count = 0;
                for i in 0..size as u64 {
                    if bv_bv.get(i) {
                        count += 1;
                    }
                }
                bh(count)
            });
        });

        group.bench_with_input(BenchmarkId::new("fixedbitset", size), size, |b, _| {
            b.iter(|| {
                let count = fixedbitset_bv.ones().count();
                bh(count)
            });
        });
    }

    group.finish();
}

fn bench_all_any(c: &mut Criterion) {
    let mut group = c.benchmark_group("all_any_checks");

    for size in SIZES {
        let mut fastbit_u64_all = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8_all = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv_all = bitvec![0; *size];
        let mut bv_bv_all: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv_all = FixedBitSet::with_capacity(*size);

        let mut fastbit_u64_any = FastBitVec::<u64>::new(*size);
        let mut fastbit_u8_any = FastBitVec::<u8>::new(*size);
        let mut bitvec_bv_any = bitvec![0; *size];
        let mut bv_bv_any: BvBitVec<u64> = BvBitVec::new_fill(false, *size as u64);
        let mut fixedbitset_bv_any = FixedBitSet::with_capacity(*size);

        // Fill 'all' variants completely
        for i in 0..*size {
            fastbit_u64_all.set(i);
            fastbit_u8_all.set(i);
            bitvec_bv_all.set(i, true);
            bv_bv_all.set(i as u64, true);
            fixedbitset_bv_all.insert(i);
        }

        // Set one bit in 'any' variants
        fastbit_u64_any.set(size / 2);
        fastbit_u8_any.set(size / 2);
        bitvec_bv_any.set(size / 2, true);
        bv_bv_any.set((size / 2) as u64, true);
        fixedbitset_bv_any.insert(size / 2);

        // All checks
        group.bench_with_input(BenchmarkId::new("all_fastbit_u64", size), size, |b, _| {
            b.iter(|| bh(fastbit_u64_all.all()));
        });

        group.bench_with_input(BenchmarkId::new("all_fastbit_u8", size), size, |b, _| {
            b.iter(|| bh(fastbit_u8_all.all()));
        });

        group.bench_with_input(BenchmarkId::new("all_bitvec", size), size, |b, _| {
            b.iter(|| bh(bitvec_bv_all.all()));
        });

        group.bench_with_input(BenchmarkId::new("all_bv", size), size, |b, &size| {
            b.iter(|| {
                let mut all = true;
                for i in 0..size as u64 {
                    if !bv_bv_all.get(i) {
                        all = false;
                        break;
                    }
                }
                bh(all)
            });
        });

        group.bench_with_input(BenchmarkId::new("all_fixedbitset", size), size, |b, _| {
            b.iter(|| bh(fixedbitset_bv_all.count_ones(..) == *size));
        });

        // Any checks
        group.bench_with_input(BenchmarkId::new("any_fastbit_u64", size), size, |b, _| {
            b.iter(|| bh(fastbit_u64_any.any()));
        });

        group.bench_with_input(BenchmarkId::new("any_fastbit_u8", size), size, |b, _| {
            b.iter(|| bh(fastbit_u8_any.any()));
        });

        group.bench_with_input(BenchmarkId::new("any_bitvec", size), size, |b, _| {
            b.iter(|| bh(bitvec_bv_any.any()));
        });

        group.bench_with_input(BenchmarkId::new("any_bv", size), size, |b, &size| {
            b.iter(|| {
                let mut any = false;
                for i in 0..size as u64 {
                    if bv_bv_any.get(i) {
                        any = true;
                        break;
                    }
                }
                bh(any)
            });
        });

        group.bench_with_input(BenchmarkId::new("any_fixedbitset", size), size, |b, _| {
            b.iter(|| bh(fixedbitset_bv_any.count_ones(..) > 0));
        });
    }

    group.finish();
}

fn bench_clear_fill(c: &mut Criterion) {
    let mut group = c.benchmark_group("clear_fill");

    for size in SIZES {
        group.bench_with_input(BenchmarkId::new("clear_fastbit_u64", size), size, |b, &size| {
            let mut bv = FastBitVec::<u64>::new(size);
            bv.fill();
            b.iter(|| {
                bv.clear();
                bh(&bv);
                bv.fill();
            });
        });

        group.bench_with_input(BenchmarkId::new("clear_fastbit_u8", size), size, |b, &size| {
            let mut bv = FastBitVec::<u8>::new(size);
            bv.fill();
            b.iter(|| {
                bv.clear();
                bh(&bv);
                bv.fill();
            });
        });

        group.bench_with_input(BenchmarkId::new("clear_bitvec", size), size, |b, &size| {
            let mut bv = bitvec![1; size];
            b.iter(|| {
                bv.fill(false);
                bh(&bv);
                bv.fill(true);
            });
        });

        group.bench_with_input(BenchmarkId::new("clear_bv", size), size, |b, &size| {
            let mut bv: BvBitVec<u64> = BvBitVec::new_fill(true, size as u64);
            b.iter(|| {
                for i in 0..size as u64 {
                    bv.set(i, false);
                }
                bh(&bv);
                for i in 0..size as u64 {
                    bv.set(i, true);
                }
            });
        });

        group.bench_with_input(BenchmarkId::new("clear_fixedbitset", size), size, |b, &size| {
            let mut bv = FixedBitSet::with_capacity(size);
            for i in 0..size {
                bv.insert(i);
            }
            b.iter(|| {
                bv.clear();
                bh(&bv);
                for i in 0..size {
                    bv.insert(i);
                }
            });
        });

        group.bench_with_input(BenchmarkId::new("fill_fastbit_u64", size), size, |b, &size| {
            let mut bv = FastBitVec::<u64>::new(size);
            b.iter(|| {
                bv.fill();
                bh(&bv);
                bv.clear();
            });
        });

        group.bench_with_input(BenchmarkId::new("fill_fastbit_u8", size), size, |b, &size| {
            let mut bv = FastBitVec::<u8>::new(size);
            b.iter(|| {
                bv.fill();
                bh(&bv);
                bv.clear();
            });
        });

        group.bench_with_input(BenchmarkId::new("fill_bitvec", size), size, |b, &size| {
            let mut bv = bitvec![0; size];
            b.iter(|| {
                bv.fill(true);
                bh(&bv);
                bv.fill(false);
            });
        });

        group.bench_with_input(BenchmarkId::new("fill_bv", size), size, |b, &size| {
            let mut bv: BvBitVec<u64> = BvBitVec::new_fill(false, size as u64);
            b.iter(|| {
                for i in 0..size as u64 {
                    bv.set(i, true);
                }
                bh(&bv);
                for i in 0..size as u64 {
                    bv.set(i, false);
                }
            });
        });

        group.bench_with_input(BenchmarkId::new("fill_fixedbitset", size), size, |b, &size| {
            let mut bv = FixedBitSet::with_capacity(size);
            b.iter(|| {
                for i in 0..size {
                    bv.insert(i);
                }
                bh(&bv);
                bv.clear();
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_set_sequential,
    bench_test_sequential,
    bench_count_ones,
    bench_iteration_dense,
    bench_iteration_sparse,
    bench_all_any,
    bench_clear_fill
);
criterion_main!(benches);
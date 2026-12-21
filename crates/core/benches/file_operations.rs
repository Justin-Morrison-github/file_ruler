
use criterion::{
    criterion_group, criterion_main,
    BatchSize, BenchmarkId, Criterion, Throughput,
};
use std::fs;
use tempfile::tempdir;

fn benchmark_file_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("file_operations");

    let sizes = [
        ("1KB", 1024),
        ("100KB", 100 * 1024),
        ("1MB", 1024 * 1024),
        ("10MB", 10 * 1024 * 1024),
    ];

    for (name, size) in sizes {
        let data = vec![42u8; size];

        // READ
        let dir = tempdir().unwrap();
        let src = dir.path().join("source.bin");
        fs::write(&src, &data).unwrap();

        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(
            BenchmarkId::new("read", name),
            &src,
            |b, src| {
                b.iter(|| {
                    let contents = fs::read(std::hint::black_box(src)).unwrap();
                    std::hint::black_box(contents);
                });
            },
        );

        // WRITE
        group.bench_with_input(
            BenchmarkId::new("write", name),
            &data,
            |b, data| {
                b.iter_batched(
                    || tempdir().unwrap(),
                    |dir| {
                        let dst = dir.path().join("output.bin");
                        fs::write(dst, std::hint::black_box(data)).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        // COPY
        group.bench_with_input(
            BenchmarkId::new("copy", name),
            &data,
            |b, data| {
                b.iter_batched(
                    || {
                        let dir = tempdir().unwrap();
                        let src = dir.path().join("source.bin");
                        let dst = dir.path().join("destination.bin");

                        fs::write(&src, data).unwrap();

                        (dir, src, dst)
                    },
                    |(_dir, src, dst)| {
                        fs::copy(src, dst).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );

        // MOVE (rename)
        group.bench_with_input(
            BenchmarkId::new("move", name),
            &data,
            |b, data| {
                b.iter_batched(
                    || {
                        let dir = tempdir().unwrap();
                        let src = dir.path().join("source.bin");
                        let dst = dir.path().join("destination.bin");

                        fs::write(&src, data).unwrap();

                        (dir, src, dst)
                    },
                    |(_dir, src, dst)| {
                        fs::rename(src, dst).unwrap();
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

criterion_group!(benches, benchmark_file_operations);
criterion_main!(benches);

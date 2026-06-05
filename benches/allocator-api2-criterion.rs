// Criterion suite for the allocator-api2 workloads that correspond to
// stumpalo_criterion.rs.
//
// Each Criterion iteration runs the same 100k-operation workload as the native
// stumpalo benchmark, but goes through allocator-api2's Allocator interface.

use allocator_api2::alloc::{Allocator, Layout};
use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, criterion_group, criterion_main};
use mimalloc::MiMalloc;
use std::hint::black_box;
use std::ptr;
use std::time::Duration;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

const NUM_ALLOCS: usize = 100_000;
const SAMPLES: usize = 60;

const SLICE_LIT_U8_8: [u8; 8] = [0u8; 8];
const SLICE_LIT_U8_32: [u8; 32] = [0u8; 32];
const SLICE_LIT_U8_64: [u8; 64] = [0u8; 64];
const SLICE_LIT_U8_128: [u8; 128] = [0u8; 128];

const STR_LIT_8: &[u8; 8] = b"aaaaaaaa";
const STR_LIT_16: &[u8; 16] = b"aaaaaaaaaaaaaaaa";
const STR_LIT_32: &[u8; 32] = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_40: &[u8; 40] = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_48: &[u8; 48] = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_64: &[u8; 64] = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_72: &[u8; 72] =
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_80: &[u8; 80] =
    b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const STR_LIT_128: &[u8; 128] = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn bench_allocator_api2(c: &mut Criterion) {
    let mut group = c.benchmark_group("allocator-api2");

    bench_alloc::<u8>(&mut group, "alloc_u8");
    bench_alloc::<u16>(&mut group, "alloc_u16");
    bench_alloc::<u32>(&mut group, "alloc_u32");
    bench_alloc::<u64>(&mut group, "alloc_u64");
    bench_alloc::<u128>(&mut group, "alloc_u128");

    bench_alloc_multiple::<u8>(&mut group, "alloc_multiple_u8");
    bench_alloc_multiple::<u16>(&mut group, "alloc_multiple_u16");
    bench_alloc_multiple::<u32>(&mut group, "alloc_multiple_u32");
    bench_alloc_multiple::<u64>(&mut group, "alloc_multiple_u64");
    bench_alloc_multiple::<u128>(&mut group, "alloc_multiple_u128");

    bench_alloc_array::<u8, 8>(&mut group, "alloc_array_u8_8");
    bench_alloc_array::<u8, 32>(&mut group, "alloc_array_u8_32");
    bench_alloc_array::<u8, 64>(&mut group, "alloc_array_u8_64");
    bench_alloc_array::<u8, 128>(&mut group, "alloc_array_u8_128");

    bench_alloc_slice::<u8, 8>(&mut group, "alloc_slice_u8_8");
    bench_alloc_slice::<u8, 32>(&mut group, "alloc_slice_u8_32");
    bench_alloc_slice::<u8, 64>(&mut group, "alloc_slice_u8_64");
    bench_alloc_slice::<u8, 128>(&mut group, "alloc_slice_u8_128");

    bench_alloc_slice::<u16, 8>(&mut group, "alloc_slice_u16_8");
    bench_alloc_slice::<u16, 32>(&mut group, "alloc_slice_u16_32");
    bench_alloc_slice::<u16, 64>(&mut group, "alloc_slice_u16_64");
    bench_alloc_slice::<u16, 128>(&mut group, "alloc_slice_u16_128");

    bench_alloc_slice::<u32, 8>(&mut group, "alloc_slice_u32_8");
    bench_alloc_slice::<u32, 32>(&mut group, "alloc_slice_u32_32");
    bench_alloc_slice::<u32, 64>(&mut group, "alloc_slice_u32_64");
    bench_alloc_slice::<u32, 128>(&mut group, "alloc_slice_u32_128");

    bench_alloc_slice::<u64, 8>(&mut group, "alloc_slice_u64_8");
    bench_alloc_slice::<u64, 32>(&mut group, "alloc_slice_u64_32");
    bench_alloc_slice::<u64, 64>(&mut group, "alloc_slice_u64_64");
    bench_alloc_slice::<u64, 128>(&mut group, "alloc_slice_u64_128");

    bench_alloc_slice::<u128, 8>(&mut group, "alloc_slice_u128_8");
    bench_alloc_slice::<u128, 32>(&mut group, "alloc_slice_u128_32");
    bench_alloc_slice::<u128, 64>(&mut group, "alloc_slice_u128_64");
    bench_alloc_slice::<u128, 128>(&mut group, "alloc_slice_u128_128");

    bench_alloc_sized_slice::<u8, 8>(&mut group, "alloc_sized_slice_u8_8");
    bench_alloc_sized_slice::<u8, 32>(&mut group, "alloc_sized_slice_u8_32");
    bench_alloc_sized_slice::<u8, 64>(&mut group, "alloc_sized_slice_u8_64");
    bench_alloc_sized_slice::<u8, 128>(&mut group, "alloc_sized_slice_u8_128");

    bench_alloc_sized_slice::<u16, 8>(&mut group, "alloc_sized_slice_u16_8");
    bench_alloc_sized_slice::<u16, 32>(&mut group, "alloc_sized_slice_u16_32");
    bench_alloc_sized_slice::<u16, 64>(&mut group, "alloc_sized_slice_u16_64");
    bench_alloc_sized_slice::<u16, 128>(&mut group, "alloc_sized_slice_u16_128");

    bench_alloc_sized_slice::<u32, 8>(&mut group, "alloc_sized_slice_u32_8");
    bench_alloc_sized_slice::<u32, 32>(&mut group, "alloc_sized_slice_u32_32");
    bench_alloc_sized_slice::<u32, 64>(&mut group, "alloc_sized_slice_u32_64");
    bench_alloc_sized_slice::<u32, 128>(&mut group, "alloc_sized_slice_u32_128");

    bench_alloc_sized_slice::<u64, 8>(&mut group, "alloc_sized_slice_u64_8");
    bench_alloc_sized_slice::<u64, 32>(&mut group, "alloc_sized_slice_u64_32");
    bench_alloc_sized_slice::<u64, 64>(&mut group, "alloc_sized_slice_u64_64");
    bench_alloc_sized_slice::<u64, 128>(&mut group, "alloc_sized_slice_u64_128");

    bench_alloc_sized_slice::<u128, 8>(&mut group, "alloc_sized_slice_u128_8");
    bench_alloc_sized_slice::<u128, 32>(&mut group, "alloc_sized_slice_u128_32");
    bench_alloc_sized_slice::<u128, 64>(&mut group, "alloc_sized_slice_u128_64");
    bench_alloc_sized_slice::<u128, 128>(&mut group, "alloc_sized_slice_u128_128");

    bench_alloc_struct::<13>(&mut group, "alloc_struct_13");
    bench_alloc_struct::<24>(&mut group, "alloc_struct_24");
    bench_alloc_struct::<26>(&mut group, "alloc_struct_26");
    bench_alloc_struct::<30>(&mut group, "alloc_struct_30");
    bench_alloc_struct::<32>(&mut group, "alloc_struct_32");
    bench_alloc_struct::<64>(&mut group, "alloc_struct_64");
    bench_alloc_struct::<96>(&mut group, "alloc_struct_96");
    bench_alloc_struct::<128>(&mut group, "alloc_struct_128");
    bench_alloc_struct::<192>(&mut group, "alloc_struct_192");
    bench_alloc_struct::<256>(&mut group, "alloc_struct_256");
    bench_alloc_struct::<512>(&mut group, "alloc_struct_512");
    bench_alloc_struct::<1024>(&mut group, "alloc_struct_1k");
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY / 2 - 1 }>(
        &mut group,
        "alloc_struct_half_chunk_minus_1",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY / 2 }>(
        &mut group,
        "alloc_struct_half_chunk",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY / 2 + 1 }>(
        &mut group,
        "alloc_struct_half_chunk_plus_1",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY - 1 }>(
        &mut group,
        "alloc_struct_one_chunk_minus_1",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY }>(
        &mut group,
        "alloc_struct_one_chunk",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY + 1 }>(
        &mut group,
        "alloc_struct_one_chunk_plus_1",
    );
    bench_alloc_struct::<{ stumpalo::INITIAL_CHUNK_CAPACITY * 2 }>(
        &mut group,
        "alloc_struct_two_chunks",
    );

    bench_alloc_str(&mut group, "alloc_str_8", STR_LIT_8);
    bench_alloc_str(&mut group, "alloc_str_16", STR_LIT_16);
    bench_alloc_str(&mut group, "alloc_str_32", STR_LIT_32);
    bench_alloc_str(&mut group, "alloc_str_40", STR_LIT_40);
    bench_alloc_str(&mut group, "alloc_str_48", STR_LIT_48);
    bench_alloc_str(&mut group, "alloc_str_64", STR_LIT_64);
    bench_alloc_str(&mut group, "alloc_str_72", STR_LIT_72);
    bench_alloc_str(&mut group, "alloc_str_80", STR_LIT_80);
    bench_alloc_str(&mut group, "alloc_str_128", STR_LIT_128);

    bench_alloc_slice_lit::<8>(&mut group, "alloc_slice_lit_u8_8", &SLICE_LIT_U8_8);
    bench_alloc_slice_lit::<32>(&mut group, "alloc_slice_lit_u8_32", &SLICE_LIT_U8_32);
    bench_alloc_slice_lit::<64>(&mut group, "alloc_slice_lit_u8_64", &SLICE_LIT_U8_64);
    bench_alloc_slice_lit::<128>(&mut group, "alloc_slice_lit_u8_128", &SLICE_LIT_U8_128);

    bench_alloc_str_lit::<8>(&mut group, "alloc_str_lit_8", STR_LIT_8);
    bench_alloc_str_lit::<16>(&mut group, "alloc_str_lit_16", STR_LIT_16);
    bench_alloc_str_lit::<32>(&mut group, "alloc_str_lit_32", STR_LIT_32);
    bench_alloc_str_lit::<40>(&mut group, "alloc_str_lit_40", STR_LIT_40);
    bench_alloc_str_lit::<48>(&mut group, "alloc_str_lit_48", STR_LIT_48);
    bench_alloc_str_lit::<64>(&mut group, "alloc_str_lit_64", STR_LIT_64);
    bench_alloc_str_lit::<72>(&mut group, "alloc_str_lit_72", STR_LIT_72);
    bench_alloc_str_lit::<80>(&mut group, "alloc_str_lit_80", STR_LIT_80);
    bench_alloc_str_lit::<128>(&mut group, "alloc_str_lit_128", STR_LIT_128);

    group.bench_function("clear", |b| b.iter(run_clear));
    group.bench_function("clear_and_reuse", |b| b.iter(run_clear_and_reuse));

    group.finish();
}

fn bench_alloc<T: Default + 'static>(group: &mut BenchmarkGroup<'_, WallTime>, name: &'static str) {
    group.bench_function(name, |b| b.iter(run_alloc::<T>));
}

fn bench_alloc_multiple<T: Default + 'static>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
) {
    group.bench_function(name, |b| b.iter(run_alloc_multiple::<T>));
}

fn bench_alloc_array<T: Default + Copy + 'static, const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
) {
    group.bench_function(name, |b| b.iter(run_alloc_array::<T, N>));
}

fn bench_alloc_slice<T: Copy + Default + 'static, const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
) {
    group.bench_function(name, |b| b.iter(run_alloc_slice::<T, N>));
}

fn bench_alloc_sized_slice<T: Copy + Default + 'static, const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
) {
    group.bench_function(name, |b| b.iter(run_alloc_sized_slice::<T, N>));
}

fn bench_alloc_struct<const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
) {
    group.bench_function(name, |b| b.iter(run_alloc_struct::<N>));
}

fn bench_alloc_str(group: &mut BenchmarkGroup<'_, WallTime>, name: &'static str, s: &'static [u8]) {
    let s = unsafe { std::str::from_utf8_unchecked(s) };
    group.bench_function(name, |b| b.iter(|| run_alloc_str(s)));
}

fn bench_alloc_slice_lit<const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
    data: &'static [u8; N],
) {
    group.bench_function(name, |b| b.iter(|| run_alloc_slice_lit::<N>(data)));
}

fn bench_alloc_str_lit<const N: usize>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &'static str,
    data: &'static [u8; N],
) {
    group.bench_function(name, |b| b.iter(|| run_alloc_str_lit::<N>(data)));
}

fn alloc_one<T: Default>(a: &stumpalo::Arena) -> ptr::NonNull<T> {
    let layout = Layout::new::<T>();
    let block = a.allocate(layout).unwrap();
    let ptr = block.cast::<T>();
    unsafe {
        ptr.as_ptr().write(T::default());
    }
    ptr
}

fn alloc_array<T: Default + Copy, const N: usize>(a: &stumpalo::Arena) -> ptr::NonNull<[T; N]> {
    let layout = Layout::new::<[T; N]>();
    let block = a.allocate(layout).unwrap();
    let ptr = block.cast::<[T; N]>();
    unsafe {
        ptr.as_ptr().write([T::default(); N]);
    }
    ptr
}

fn alloc_slice_copy<T: Copy>(a: &stumpalo::Arena, data: &[T]) -> ptr::NonNull<[T]> {
    let layout = Layout::array::<T>(data.len()).unwrap();
    let block = a.allocate(layout).unwrap();
    let ptr = block.cast::<T>();
    unsafe {
        ptr::copy_nonoverlapping(data.as_ptr(), ptr.as_ptr(), data.len());
    }
    ptr::NonNull::slice_from_raw_parts(ptr, data.len())
}

fn alloc_sized_slice_copy<T: Copy, const N: usize>(
    a: &stumpalo::Arena,
    data: &[T; N],
) -> ptr::NonNull<[T; N]> {
    let layout = Layout::new::<[T; N]>();
    let block = a.allocate(layout).unwrap();
    let ptr = block.cast::<T>();
    unsafe {
        ptr::copy_nonoverlapping(data.as_ptr(), ptr.as_ptr(), N);
    }
    ptr.cast::<[T; N]>()
}

fn alloc_str(a: &stumpalo::Arena, s: &str) -> ptr::NonNull<[u8]> {
    alloc_slice_copy(a, s.as_bytes())
}

fn alloc_str_lit<const N: usize>(
    a: &stumpalo::Arena,
    data: &'static [u8; N],
) -> ptr::NonNull<[u8; N]> {
    alloc_sized_slice_copy(a, data)
}

fn black_box_one<T: Default>(a: &stumpalo::Arena) {
    let mut ptr = alloc_one::<T>(a);
    black_box(unsafe { ptr.as_mut() });
}

fn black_box_array<T: Default + Copy, const N: usize>(a: &stumpalo::Arena) {
    let mut ptr = alloc_array::<T, N>(a);
    black_box(unsafe { ptr.as_mut() });
}

fn black_box_slice<T: Copy>(a: &stumpalo::Arena, data: &[T]) {
    let mut ptr = alloc_slice_copy(a, data);
    black_box(unsafe { ptr.as_mut() });
}

fn black_box_sized_slice<T: Copy, const N: usize>(a: &stumpalo::Arena, data: &[T; N]) {
    let mut ptr = alloc_sized_slice_copy(a, data);
    black_box(unsafe { ptr.as_mut() });
}

fn black_box_str(a: &stumpalo::Arena, s: &str) {
    let mut ptr = alloc_str(a, s);
    let bytes = unsafe { ptr.as_mut() };
    black_box(unsafe { core::str::from_utf8_unchecked_mut(bytes) });
}

fn black_box_str_lit<const N: usize>(a: &stumpalo::Arena, data: &'static [u8; N]) {
    let mut ptr = alloc_str_lit(a, data);
    let bytes = unsafe { ptr.as_mut() };
    black_box(unsafe { core::str::from_utf8_unchecked_mut(&mut bytes[..]) });
}

fn run_alloc<T: Default>() {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_one::<T>(&a);
    }
}

fn run_alloc_multiple<T: Default>() {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
        black_box_one::<T>(&a);
    }
}

fn run_alloc_array<T: Default + Copy, const N: usize>() {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_sized_slice(&a, &[T::default(); N]);
    }
}

fn run_alloc_slice<T: Copy + Default, const N: usize>() {
    let data: &[T] = &[T::default(); N];
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_slice(&a, data);
    }
}

fn run_alloc_sized_slice<T: Copy + Default, const N: usize>() {
    let data: &[T; N] = &[T::default(); N];
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_sized_slice(&a, data);
    }
}

fn run_alloc_struct<const N: usize>() {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_array::<u8, N>(&a);
    }
}

fn run_alloc_str(s: &str) {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_str(&a, s);
    }
}

fn run_alloc_slice_lit<const N: usize>(data: &'static [u8; N]) {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_sized_slice(&a, data);
    }
}

fn run_alloc_str_lit<const N: usize>(data: &'static [u8; N]) {
    let a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_str_lit(&a, data);
    }
}

fn run_clear() {
    let mut a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_one::<u64>(&a);
    }
    a.clear();
    black_box(a.chunk_capacity());
}

fn run_clear_and_reuse() {
    let mut a = stumpalo::Arena::new();
    for _ in 0..NUM_ALLOCS {
        black_box_one::<u64>(&a);
    }
    a.clear();
    black_box_one::<u64>(&a);
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(SAMPLES)
        .warm_up_time(Duration::from_millis(200))
        .measurement_time(Duration::from_secs(1));
    targets = bench_allocator_api2
}
criterion_main!(benches);

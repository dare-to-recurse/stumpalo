use allocator_api2::{
    alloc::{Allocator, Layout},
    boxed::Box as ABox,
    vec::Vec as AVec,
};
use core::ptr::NonNull;
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    vec::Vec as StdVec,
};
use stumpalo::{Arena, ArenaRef, INITIAL_CHUNK_CAPACITY};

#[repr(align(64))]
#[allow(dead_code)]
struct Align64(u8);

#[repr(C)]
struct BigAlloc<const N: usize>([u8; N]);

fn allocate_value<T, A>(alloc: A, value: T) -> NonNull<T>
where
    A: Allocator,
{
    let layout = Layout::new::<T>();
    let block = alloc.allocate(layout).expect("allocation should succeed");
    let ptr = block.cast::<T>();
    unsafe { ptr.as_ptr().write(value) };
    ptr
}

fn assert_aligned<T>(ptr: NonNull<T>, align: usize) {
    assert_eq!(ptr.as_ptr().addr() % align, 0);
}

#[test]
fn arena_layout_is_unchanged() {
    assert_eq!(std::mem::size_of::<Arena>(), 32);
}

#[test]
fn raw_allocate_creates_valid_arena() {
    let arena = Arena::new();
    assert_eq!(arena.chunk_capacity(), 0);

    let x = allocate_value(&arena, 42u32);

    assert_eq!(unsafe { *x.as_ptr() }, 42);
    assert!(arena.chunk_capacity() > 0);
    assert!(arena.allocated_bytes() >= INITIAL_CHUNK_CAPACITY);
}

#[test]
fn raw_allocate_scalars_tuples_and_arrays() {
    let arena = Arena::new();

    let a = allocate_value(&arena, true);
    let b = allocate_value(&arena, 255u8);
    let c = allocate_value(&arena, -123i32);
    let d = allocate_value(&arena, std::f64::consts::PI);
    let e = allocate_value(&arena, (42u16, -7i8, std::f32::consts::PI));
    let f = allocate_value(&arena, [1u64, 2, 3, 4, 5]);

    assert!(unsafe { *a.as_ptr() });
    assert_eq!(unsafe { *b.as_ptr() }, 255);
    assert_eq!(unsafe { *c.as_ptr() }, -123);
    assert!((unsafe { *d.as_ptr() } - std::f64::consts::PI).abs() < f64::EPSILON);
    assert_eq!(unsafe { (*e.as_ptr()).0 }, 42);
    assert_eq!(unsafe { (*e.as_ptr()).1 }, -7);
    assert!((unsafe { (*e.as_ptr()).2 } - std::f32::consts::PI).abs() < f32::EPSILON);
    assert_eq!(unsafe { *f.as_ptr() }, [1, 2, 3, 4, 5]);
}

#[test]
fn raw_allocate_respects_alignment() {
    let arena = Arena::new();
    let _pad = allocate_value(&arena, 1u8);

    assert_aligned(allocate_value(&arena, 0u16), 2);
    assert_aligned(allocate_value(&arena, 0u32), 4);
    assert_aligned(allocate_value(&arena, 0u64), 8);
    let aligned = allocate_value(&arena, Align64(42));
    assert_aligned(aligned, 64);
    assert_eq!(unsafe { (*aligned.as_ptr()).0 }, 42);
}

#[test]
fn raw_allocate_respects_alignment_when_size_is_not_alignment_multiple() {
    let arena = Arena::new();
    let _pad = (&arena).allocate(Layout::from_size_align(1, 1).unwrap());

    let layout = Layout::from_size_align(12, 8).unwrap();
    let block = (&arena).allocate(layout).unwrap();
    let ptr = block.cast::<u64>();

    assert_aligned(ptr, 8);
    unsafe { ptr.as_ptr().write(0xDEADBEEF_DEADBEEF) };
    assert_eq!(unsafe { *ptr.as_ptr() }, 0xDEADBEEF_DEADBEEF);
}

#[test]
fn raw_allocate_many_values_crosses_chunks() {
    let arena = Arena::new();
    let mut ptrs = StdVec::new();

    for i in 0..10_000u64 {
        let ptr = allocate_value(&arena, i);
        ptrs.push(ptr);
    }

    for (i, ptr) in ptrs.into_iter().enumerate() {
        assert_eq!(unsafe { *ptr.as_ptr() }, i as u64);
    }
}

#[test]
fn api2_vec_grows_and_preserves_contents() {
    let arena = Arena::new();
    let mut values = AVec::with_capacity_in(4, &arena);

    for i in 0..600u64 {
        values.push(i);
    }

    assert_eq!(values.len(), 600);
    for (index, value) in values.iter().enumerate() {
        assert_eq!(*value, index as u64);
    }

    values.reserve(1_000);
    assert!(values.capacity() >= 1_600);
    for (index, value) in values.iter().enumerate() {
        assert_eq!(*value, index as u64);
    }

    values.shrink_to_fit();
    assert_eq!(values.len(), 600);
    for (index, value) in values.iter().enumerate() {
        assert_eq!(*value, index as u64);
    }
}

#[test]
fn api2_box_allocates_and_drops_value() {
    static DROPS: AtomicUsize = AtomicUsize::new(0);

    struct DropCounted(u32);
    impl Drop for DropCounted {
        fn drop(&mut self) {
            DROPS.fetch_add(1, Ordering::Relaxed);
        }
    }

    let arena = Arena::new();
    {
        let value = ABox::new_in(DropCounted(99), &arena);
        assert_eq!(value.0, 99);
    }

    assert_eq!(DROPS.load(Ordering::Relaxed), 1);
}

#[test]
fn large_raw_allocation_uses_a_new_chunk() {
    let arena = Arena::new();

    for _ in 0..(INITIAL_CHUNK_CAPACITY / std::mem::size_of::<u64>() - 1) {
        let _ = allocate_value(&arena, 0u64);
    }

    const BIG: usize = INITIAL_CHUNK_CAPACITY / 2 + 100;
    let large = allocate_value(&arena, BigAlloc::<BIG>([0xAB; BIG]));

    for byte in unsafe { &(*large.as_ptr()).0 } {
        assert_eq!(*byte, 0xAB);
    }
    assert!(arena.chunk_capacity() > 0);
}

#[test]
fn clear_and_reuse_work_after_raw_allocator_calls() {
    let mut arena = Arena::new();

    for i in 0..600u64 {
        let ptr = allocate_value(&arena, i);
        assert_eq!(unsafe { *ptr.as_ptr() }, i);
    }

    arena.clear();
    assert!(arena.has_fresh_chunks());

    let x = allocate_value(&arena, 42u32);
    let y = allocate_value(&arena, 99u32);
    assert_eq!(unsafe { *x.as_ptr() }, 42);
    assert_eq!(unsafe { *y.as_ptr() }, 99);
}

#[test]
fn zero_sized_allocations_are_non_null_and_aligned() {
    #[repr(align(128))]
    struct Align128Zst;

    let arena = Arena::new();
    let unit = (&arena).allocate(Layout::new::<()>()).unwrap();
    let aligned = (&arena).allocate(Layout::new::<Align128Zst>()).unwrap();

    assert_eq!(unit.len(), 0);
    assert_eq!(aligned.len(), 0);
    assert_eq!(aligned.cast::<u8>().as_ptr().addr() % 128, 0);
    assert_eq!(arena.chunk_capacity(), 0);
}

#[test]
fn allocate_zeroed_returns_zero_filled_memory() {
    let arena = Arena::new();
    let layout = Layout::array::<u32>(64).unwrap();
    let block = (&arena).allocate_zeroed(layout).unwrap();
    let ptr = block.cast::<u32>();

    for index in 0..64 {
        assert_eq!(unsafe { *ptr.as_ptr().add(index) }, 0);
    }
}

#[test]
fn direct_grow_grow_zeroed_and_shrink_preserve_contents() {
    let arena = Arena::new();
    let alloc = &arena;

    let old_layout = Layout::array::<u8>(8).unwrap();
    let block = alloc.allocate(old_layout).unwrap();
    let ptr = block.cast::<u8>();
    for index in 0..8 {
        unsafe { ptr.as_ptr().add(index).write(index as u8) };
    }

    let grown_layout = Layout::array::<u8>(32).unwrap();
    let grown = unsafe { alloc.grow(ptr, old_layout, grown_layout).unwrap() };
    let grown_ptr = grown.cast::<u8>();
    for index in 0..8 {
        assert_eq!(unsafe { *grown_ptr.as_ptr().add(index) }, index as u8);
    }
    for index in 8..32 {
        unsafe { grown_ptr.as_ptr().add(index).write(index as u8) };
    }

    let zeroed_layout = Layout::array::<u8>(64).unwrap();
    let zeroed = unsafe {
        alloc
            .grow_zeroed(grown_ptr, grown_layout, zeroed_layout)
            .unwrap()
    };
    let zeroed_ptr = zeroed.cast::<u8>();
    for index in 0..32 {
        assert_eq!(unsafe { *zeroed_ptr.as_ptr().add(index) }, index as u8);
    }
    for index in 32..64 {
        assert_eq!(unsafe { *zeroed_ptr.as_ptr().add(index) }, 0);
    }

    let shrunk_layout = Layout::array::<u8>(16).unwrap();
    let shrunk = unsafe {
        alloc
            .shrink(zeroed_ptr, zeroed_layout, shrunk_layout)
            .unwrap()
    };
    let shrunk_ptr = shrunk.cast::<u8>();
    for index in 0..16 {
        assert_eq!(unsafe { *shrunk_ptr.as_ptr().add(index) }, index as u8);
    }
}

#[test]
fn deallocating_last_raw_block_reclaims_current_chunk_space() {
    let arena = Arena::new();
    let layout = Layout::new::<u64>();
    let block = (&arena).allocate(layout).unwrap();
    let ptr = block.cast::<u8>();
    let cap_after_alloc = arena.chunk_capacity();

    unsafe { (&arena).deallocate(ptr, layout) };

    assert!(arena.chunk_capacity() > cap_after_alloc);
}

#[test]
fn pointer_stability_matches_arena_allocations() {
    let arena = Arena::new();
    let a = allocate_value(&arena, 1u64);
    let b = allocate_value(&arena, 2u64);

    for i in 0..5_000u64 {
        let _ = allocate_value(&arena, i);
    }

    assert_eq!(unsafe { *a.as_ptr() }, 1);
    assert_eq!(unsafe { *b.as_ptr() }, 2);
}

#[test]
fn generic_values_work_in_api2_containers() {
    #[derive(Debug, PartialEq)]
    struct Pair<T, U>(T, U);

    let arena = Arena::new();
    let mut values = AVec::new_in(&arena);
    values.push(Pair(42u32, "hello"));
    values.push(Pair(7u32, "world"));

    assert_eq!(values[0], Pair(42, "hello"));
    assert_eq!(values[1], Pair(7, "world"));

    let boxed = ABox::new_in(Some(Pair(std::f64::consts::PI, true)), &arena);
    assert_eq!(*boxed, Some(Pair(std::f64::consts::PI, true)));
}

#[test]
fn arena_ref_allocator_works_inside_scope() {
    let mut arena = Arena::new();
    let outer = allocate_value(&arena, 10u32);
    let cap = arena.chunk_capacity();

    arena.with_scope(|scope| {
        let alloc: &ArenaRef<'_> = &*scope;
        let mut values = AVec::new_in(alloc);
        for i in 0..100u32 {
            values.push(i);
        }
        assert_eq!(values.len(), 100);
        for (index, value) in values.iter().enumerate() {
            assert_eq!(*value, index as u32);
        }
    });

    assert_eq!(unsafe { *outer.as_ptr() }, 10);
    assert_eq!(arena.chunk_capacity(), cap);
}

#[test]
fn nested_scope_allocator_reuses_chunks() {
    let mut arena = Arena::new();
    let _ = allocate_value(&arena, 1u32);
    let cap_after_first = arena.chunk_capacity();

    arena.with_scope(|outer| {
        let outer_ptr = {
            let outer_alloc: &ArenaRef<'_> = &*outer;
            allocate_value(outer_alloc, 10u64)
        };

        outer.with_scope(|inner| {
            let inner_alloc: &ArenaRef<'_> = &*inner;
            let mut inner_values = AVec::new_in(inner_alloc);
            inner_values.extend(0..500u64);
            assert_eq!(inner_values.len(), 500);
        });

        assert_eq!(unsafe { *outer_ptr.as_ptr() }, 10);
        let outer_alloc: &ArenaRef<'_> = &*outer;
        let mut outer_values = AVec::new_in(outer_alloc);
        outer_values.extend(0..50u64);
        assert_eq!(outer_values[10], 10);
    });

    assert_eq!(arena.chunk_capacity(), cap_after_first);
    assert!(arena.has_fresh_chunks());
}

#[test]
fn oversized_layout_returns_alloc_error() {
    let arena = Arena::new();
    let layout = Layout::from_size_align(isize::MAX as usize, 1).unwrap();

    assert!((&arena).allocate(layout).is_err());
}

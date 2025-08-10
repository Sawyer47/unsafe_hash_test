#![feature(default_field_values, hasher_prefixfree_extras)]
#![allow(unused_imports)]
use ahash::AHasher;
use foldhash::fast::FoldHasher;
use rapidhash::RapidHasher;
use rustc_hash::FxHasher;
use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher, Hash, Hasher};
use xxhash_rust::xxh3::Xxh3Default;

pub type FooBuildHasher = BuildHasherDefault<DefaultHasher>;

#[inline]
pub unsafe fn obj_as_bytes<T>(obj: &T) -> &[u8] {
    let byte_ptr = std::ptr::from_ref(obj).cast::<u8>();
    let byte_len = std::mem::size_of_val(obj);
    unsafe { std::slice::from_raw_parts(byte_ptr, byte_len) }
}

#[inline]
pub unsafe fn obj_slice_as_bytes<T>(obj_slice: &[T]) -> &[u8] {
    let byte_ptr = obj_slice.as_ptr().cast::<u8>();
    let byte_len = std::mem::size_of_val(obj_slice);
    unsafe { std::slice::from_raw_parts(byte_ptr, byte_len) }
}

#[derive(PartialEq, PartialOrd, Eq, Ord, Hash, Default, Debug, Clone, Copy)]
pub struct Data {
    a: u16 = 1,
    b: u16 = 2,
    c: u32 = 3,
    d: u32 = 4,
}

type Repr = Data;

#[derive(PartialEq, PartialOrd, Eq, Ord, Hash, Default, Debug, Clone, Copy)]
#[repr(transparent)]
pub struct Foo(Repr);

#[derive(PartialEq, Eq, PartialOrd, Ord, Default, Debug, Clone, Copy)]
#[repr(transparent)]
pub struct Foo2(pub Foo);

impl Hash for Foo2 {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write(unsafe { obj_as_bytes(&self.0) });
    }

    fn hash_slice<H: Hasher>(data: &[Self], state: &mut H)
    where
        Self: Sized,
    {
        state.write(unsafe { obj_slice_as_bytes(data) });
    }
}

#[derive(Default)]
pub struct SliceWrapper<'a, T>(pub &'a [T]);

impl<'a, T: Hash> Hash for SliceWrapper<'a, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_length_prefix(self.0.len());
        state.write(unsafe { obj_slice_as_bytes(self.0) });
    }
}

pub fn calculate_hash<BH: BuildHasher, T: Hash>(bh: &BH, t: &T) -> u64 {
    bh.hash_one(t)
}
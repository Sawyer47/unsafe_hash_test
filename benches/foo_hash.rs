#![feature(test)]
extern crate test;
use test::Bencher;
use test::black_box;

use foo::{Foo, Foo2, FooBuildHasher, calculate_hash};

#[bench]
fn foo_hash_one_derived(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = Foo::default();
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

#[bench]
fn foo_hash_one_custom_unsafe(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = Foo2::default();
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

fn foo_hash_slice_derived_n(b: &mut Bencher, n: usize) {
    let bh = FooBuildHasher::default();
    let foo = vec![Foo::default(); n];
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

fn foo_hash_slice_custom_n(b: &mut Bencher, n: usize) {
    let bh = FooBuildHasher::default();
    let foo = vec![Foo2::default(); n];
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

#[bench]
fn foo_hash_slice_1_derived(b: &mut Bencher) {
    foo_hash_slice_derived_n(b, 1)
}

#[bench]
fn foo_hash_slice_2_derived(b: &mut Bencher) {
    foo_hash_slice_derived_n(b, 2)
}

#[bench]
fn foo_hash_slice_4_derived(b: &mut Bencher) {
    foo_hash_slice_derived_n(b, 4)
}

#[bench]
fn foo_hash_slice_8_derived(b: &mut Bencher) {
    foo_hash_slice_derived_n(b, 8)
}

#[bench]
fn foo_hash_slice_1_custom_unsafe(b: &mut Bencher) {
    foo_hash_slice_custom_n(b, 1)
}

#[bench]
fn foo_hash_slice_2_custom_unsafe(b: &mut Bencher) {
    foo_hash_slice_custom_n(b, 2)
}

#[bench]
fn foo_hash_slice_4_custom_unsafe(b: &mut Bencher) {
    foo_hash_slice_custom_n(b, 4)
}

#[bench]
fn foo_hash_slice_8_custom_unsafe(b: &mut Bencher) {
    foo_hash_slice_custom_n(b, 8)
}

const VEC_SIZE: usize = 8;

#[bench]
fn bool_hash_slice_derived(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = vec![true; VEC_SIZE];
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

#[bench]
fn bool_hash_slice_custom_unsafe(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = vec![true; VEC_SIZE];
    let foo = foo::SliceWrapper(&foo);

    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

#[bench]
fn char_hash_slice_derived(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = vec!['a'; VEC_SIZE];
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

#[bench]
fn char_hash_slice_custom_unsafe(b: &mut Bencher) {
    let bh = FooBuildHasher::default();
    let foo = vec!['a'; VEC_SIZE];
    let foo = foo::SliceWrapper(&foo);
    b.iter(|| calculate_hash(&bh, black_box(&foo)));
}

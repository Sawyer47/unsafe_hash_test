#![feature(default_field_values)]
use foo::{Foo, Foo2, FooBuildHasher, calculate_hash};

fn dbg_hashes(label: &str, h1: u64, h2: u64) {
    println!("{label} 1: {h1:x}");
    println!("{label} 2: {h2:x}");
}

fn test_foo_hash(foo1: &Foo) {
    let bh = FooBuildHasher::default();

    let foo2 = Foo2(*foo1);
    let foo1_hash = calculate_hash(&bh, &foo1);
    let foo2_hash = calculate_hash(&bh, &foo2);
    dbg_hashes("foo", foo1_hash, foo2_hash);

    let foo1_vec = vec![foo1; 32];
    let foo2_vec = vec![foo2; 32];

    let foo1_hash = calculate_hash(&bh, &foo1_vec);
    let foo2_hash = calculate_hash(&bh, &foo2_vec);
    dbg_hashes("foo slice", foo1_hash, foo2_hash);
}

fn main() {
    let foo1 = Foo::default();
    test_foo_hash(&foo1)
}

#![allow(
    overflowing_literals,
    unexpected_cfgs,
    confusable_idents,
    uncommon_codepoints,
    non_upper_case_globals,
    internal_features,
    mixed_script_confusables,
    static_mut_refs,
    incomplete_features,
    unused_imports,
    unsafe_op_in_unsafe_fn,
    redundant_semicolons
)]
#![feature(
    const_index,
    maybe_uninit_slice,
    int_lowest_highest_one,
    const_cmp,
    int_roundings,
    type_alias_impl_trait,
    iter_from_coroutine,
    iterator_try_reduce,
    step_trait,
    cmp_minmax,
    custom_inner_attributes,
    pattern_types,
    pattern_type_macro,
    extend_one,
    impl_trait_in_bindings,
    coroutines,
    stmt_expr_attributes,
    pattern_type_range_trait,
    const_trait_impl,
    coroutine_trait,
    iter_partition_in_place,
    slice_swap_unchecked,
    generic_const_exprs,
    iter_array_chunks,
    slice_from_ptr_range,
    if_let_guard,
    once_cell_get_mut,
    iter_collect_into,
    anonymous_lifetime_in_impl_trait,
    array_windows,
    try_blocks,
    portable_simd,
    test,
    slice_split_once,
    import_trait_associated_functions,
    core_intrinsics,
    gen_blocks
)]
extern crate test;
pub mod util;

use atools::Split;
// pub use atools::prelude::*;
use lower::apply;
use memchr::memmem;
// use regex::bytes::Regex;
use rustc_hash::FxBuildHasher;
use std::{
    // arch::x86_64::*,
    cmp::{Reverse, minmax},
    collections::HashMap,
    hash::Hash,
    hint::{assert_unchecked, unreachable_unchecked},
    mem::{MaybeUninit, take, zeroed},
    ops::{Coroutine, Deref, RangeInclusive},
    pin::Pin,
    simd::prelude::*,
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};
use swizzle::array;
pub use util::prelude::*;
// use z3::ast::Int;
mod rah;
use atools::prelude::*;

use crate::util::UnionFind;

#[unsafe(no_mangle)]
#[implicit_fn::implicit_fn]
pub unsafe fn p1(x: &'static [u8; ISIZE]) -> impl Debug {
    // let g = util::nail::<{FNL}>(x.as_chunks_unchecked::<{ FNL+1}>());
    let g = x.行().collect::<Vec<_>>();

    (&*g)
        .find_iter(b'#')
        .map(|(x, y)| {
            let cap = FNL - x;
            ((y + 1..(g.len().min(y + cap)))
                .filter(|&y| g[y][x] == b'#')
                .filter(|&y_| g[(y_)][(x + (y_ - y))] == b'#')
                .filter(|&y_| g[(y)][(x + (y_ - y))] == b'#')
                .count())
        })
        .sum::<usize>()
}

pub unsafe fn p2(x: &'static [u8; ISIZE]) -> impl Debug {
    let g = x.行().collect::<Vec<_>>();
    let mut c = 0;
    (&*g).find_iter(b'#').for_each(|(x, y)| {
        for s in 1..g.len() - y {
            for o in 0..s {
                let (x, y) = (x as i32, y as i32);
                let o = o as i32;
                let s = s as i32;
                let tl = (x, y);
                let tr = (x + s - o, y + o);
                let bl = (x - o, y + s - o);
                let br = (x + s - o - o, y + s);
                if [tl, tr, bl, br].into_iter().all(|(x, y)| {
                    if let Some(ro) = g.get(y as usize)
                        && let Some(b'#') = ro.get(x as usize)
                    {
                        true
                    } else {
                        false
                    }
                }) {
                    c += 1
                };
            }
        }
    });

    c
}
pub(crate) const ISIZE: usize = include_bytes!("inp.txt").len();
const FNL: usize = {
    let l = include_bytes!("inp.txt");
    let mut i = 0;
    while let Some(&lem) = l.get(i)
        && lem != b'\n'
    {
        i += 1
    }
    i
};
pub(crate) fn main() {
    // unsafe { MASKS = (rahh()) };
    // unsafe { println!("{MASKS:?}") };
    // dbg!(sq([75262, 24842, 97390], [69492, 23068, 98918]));
    use atools::prelude::*;
    // unsafe { println!("{:?}", p1(b"obbvb")) }; // 1550760868
    unsafe { println!("{:?}", p2(include_bytes!("inp.txt"))) }; // 1550760868
    //
    // unsafe { println!("{:?}", p1(include_bytes!("../1"))) };
    // unsafe { println!("{:?}", p1(include_bytes!("../2"))) };
    // unsafe { println!("{:?}", p1(include_bytes!("../3"))) };

    // unsafe { println!("{:?}", rah::run(include_bytes!("../1")) == 1644094530) }; // 1644094530
    // unsafe { println!("{:?}", rah::run(include_bytes!("../2")) == 1501292304) }; // 1501292304
    // unsafe { println!("{:?}", rah::run(include_bytes!("../3")) == 1429075575) }; // 1429075575
}

#[bench]
pub(crate) fn benc(b: &mut test::Bencher) {
    let i = boxd(include_bytes!("inp.txt"));
    b.iter(|| unsafe { p1(i) });
}

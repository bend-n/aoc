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
    closure_track_caller,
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
    once_cell_get_mut,
    iter_collect_into,
    anonymous_lifetime_in_impl_trait,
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
use num::FromPrimitive;
// use regex::bytes::Regex;
use rustc_hash::FxBuildHasher;
use std::{
    // arch::x86_64::*,
    cmp::{Reverse, minmax},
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
use test::NamePadding::PadNone;
pub use util::prelude::*;
// use z3::ast::Int;
mod rah;
use atools::prelude::*;

#[unsafe(no_mangle)]
#[implicit_fn::implicit_fn]
pub unsafe fn p1(x: &'static [u8; ISIZE]) -> impl Debug {
    #[derive(Debug, Clone, Copy)]
    enum Thing {
        Const(i64),
        Acc,
    }
    #[derive(Debug, Clone, Copy)]
    enum Op {
        Add,
        Sub,
    }
    #[derive(Debug, Clone, Copy)]
    enum Compare {
        Lt,
        Gt,
    }
    #[derive(Debug, Clone, Copy)]
    struct Change {
        a: Thing,
        op: Op,
        b: Thing,
    }
    #[derive(Debug, Clone, Copy)]
    struct Do {
        change: Change,
        when: Option<(Compare, i64)>,
    }
    let mut avail = vec![[2026; 2]];
    for l in x.行().rev().map(|l| {
        let mut l = &l[b"acc = ".len()..];
        let a = if l[0] == b'a' {
            l = &l[b"acc ".len()..];
            Thing::Acc
        } else {
            Thing::Const(reading::負迄(&mut l, b' '))
        };
        let op = if l[0] == b'+' { Op::Add } else { Op::Sub };
        l = &l[2..];
        let b = if l[0] == b'a' {
            if l.contains(&b'i') {
                l = &l[b"acc ".len()..];
            }
            Thing::Acc
        } else {
            Thing::Const(reading::負迄(&mut l, b' '))
        };

        Do {
            change: Change { a, op, b },
            when: (l.contains(&b'i')).then(|| {
                l = &l[b"if acc ".len()..];
                let cmp = match l[0] {
                    b'<' => Compare::Lt,
                    b'>' => Compare::Gt,
                    _ => unreachable!(),
                };
                l = &l[b"< ".len()..];
                let to = reading::負迄(&mut l, b'\n');
                (cmp, to)
            }),
        }
    }) {
        let apply = |avail: [i64; 2]| match l.change {
            Change {
                a: Thing::Const(x),
                op: Op::Sub,
                b: Thing::Acc,
            } => avail.map(|avail| x - avail).rev(),
            Change {
                a: Thing::Acc,
                op: Op::Add,
                b: Thing::Const(x),
            } => avail.map(|avail| avail - x),
            _ => panic!("{avail:?}"),
        };
        let mut nr = vec![];
        let r = #[track_caller]
        |[start, end]: [i64; 2]| (start <= end).then_some([start, end]);
        match l.when {
            Some((Compare::Lt, x)) => {
                for &avail in avail.iter() {
                    {
                        // in order to fail acc < x, acc must be >= x,
                        let [start, end] = avail;
                        // if start > x, start prevails, and if end < x, end prevails
                        nr.extend(r([start.max(x), end]));
                    };
                    {
                        // true case, x must not be included, x - 1
                        let [start, end] = apply(avail);
                        nr.extend(r([start, end.min(x - 1)]))
                    }
                }
            }
            Some((Compare::Gt, x)) => {
                for &avail in avail.iter() {
                    {
                        // in order to fail acc > x, acc must be <= x,
                        let [start, end] = avail;
                        nr.extend(r([start, end.min(x)]));
                    };
                    {
                        // true case
                        let [start, end] = apply(avail);
                        nr.extend(r([start.max(x + 1), end]))
                    }
                }
            }
            None => {
                for avail in &mut avail {
                    *avail = apply(*avail);
                }
                continue;
            }
        }
        nr.sort_unstable_by_key(|x| x[0]);
        nr.dedup_by(|[xs, xe], [_, ye]| {
            if *xs <= (*ye + 1) {
                *ye = (*xe).max(*ye);
                true
            } else {
                false
            }
        });
        avail = nr;
    }
    avail.into_iter().map(|[s, e]| e + 1 - s).sum::<i64>()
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
    unsafe { println!("{:?}", p1(include_bytes!("inp.txt"))) }; // 1550760868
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

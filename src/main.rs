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
    cmp::{Reverse, minmax},
    collections::{BTreeSet, HashMap},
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

#[unsafe(no_mangle)]
#[implicit_fn::implicit_fn]
pub unsafe fn p1(x: &'static [u8; ISIZE]) -> impl Debug {
    let l = x.str().split("\n\n");
    let mut instr = vec![];
    for g in l {
        let g = g.as_bytes().μₙ(b'\n').collect::<Vec<_>>();
        let goals = (&*g).find_iter(b'S').collect::<Vec<_>>();
        let mut sum = 0;
        for robot in (&*g).find_iter(b'@') {
            let n = util::steps_astar(
                robot,
                |p| {
                    Dir::ALL
                        .into_iter()
                        .filter_map(move |x| x + p)
                        .filter(|&(x, y)| matches!(g[y][x], b'.' | b'S'))
                        .map(|x| (x, 0))
                },
                |&(x2, y2)| {
                    goals
                        .iter()
                        .map(|&(x1, y1)| manhattan((x1 as _, y1 as _), (x2 as _, y2 as _)))
                        .min()
                        .unwrap() as _
                },
                |&(x, y)| g[y][x] == b'S',
            );
            sum += n.unwrap().1.1;
            // dbg!(n);
        }
        instr.push(sum as usize);
    }
    instr.into_iter().product::<usize>()
}

fn p2(x: &'static [u8; ISIZE]) -> impl Debug {
    let l = x.str().split("\n\n");
    let mut instr = vec![];
    for g in l {
        let g = g.as_bytes().μₙ(b'\n').collect::<Vec<_>>();
        #[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
        struct G<T>(T);
        let n = util::astar(
            (&*g)
                .find_iter(b'@')
                .collect::<Vec<_>>()
                .iter()
                .map(|robot| {
                    let goal = G(util::bfs(
                        *robot,
                        |p| {
                            Dir::ALL
                                .into_iter()
                                .filter_map(move |x| x + p)
                                .filter(|&(x, y)| matches!(g[y][x], b'.' | b'S'))
                        },
                        |&(x, y)| g[y][x] == b'S',
                    )
                    .unwrap());
                    (*robot, goal)
                })
                .collect::<Vec<_>>(),
            |ps| {
                let g = g.clone();
                use Dir::*;
                Dir::ALL
                    .into_iter()
                    .filter_map(move |dir| {
                        let nps = ps
                            .clone()
                            .into_iter()
                            .map_l(|x| {
                                let new = dir + x;
                                new.filter(|&(x, y)| matches!(g[y][x], b'.' | b'@' | b'S'))
                                    .unwrap_or(x)
                            })
                            .collect::<Vec<_>>();
                        // println!("robots are @ {ps:?}, move {dir:?}, robots are @ {nps:?};");
                        (nps != ps).then_some(nps)
                    })
                    .map(|x| (x, 1)) // cost is always 1
            },
            |ps| {
                ps.iter()
                    .map(|&((x2, y2), G((x1, y1)))| {
                        manhattan((x1 as _, y1 as _), (x2 as _, y2 as _))
                    })
                    .max()
                    .unwrap() as i16
            },
            |ps| ps.iter().all(|&(p, g)| p == g.0),
        );

        let x = n.unwrap().0;
        instr.push(x as usize);
    }
    instr.into_iter().product::<usize>()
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

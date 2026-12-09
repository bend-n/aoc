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

use crate::util::UnionFind;

#[unsafe(no_mangle)]
#[implicit_fn::implicit_fn]
pub unsafe fn p1(x: &'static [u8; ISIZE]) -> impl Debug {
    let mut grid = x.行().map(|x| x.to_vec()).collect::<Vec<_>>();

    #[derive(Debug)]
    enum T {
        D,
        C,
    }
    use Dir::*;
    use T::*;
    let mut changes = -1;
    while changes != 0 {
        changes = 0;
        for (x, y) in (&*grid).find_iter(b'.').collect::<Vec<_>>() {
            let nb = Dir::ALL //NESW
                .map(|d| (d, d + (x, y)))
                .map(|(d, x)| {
                    x.and_then(|(nx, ny)| {
                        grid.get(ny)?.get(nx).and_then(|&x| match (x, d) {
                            (b'7' | b'F' | b'|', N) => Some(C),
                            (b'7' | b'J' | b'-', E) => Some(C),
                            (b'L' | b'J' | b'|', S) => Some(C),
                            (b'L' | b'F' | b'-', W) => Some(C),
                            (b'.', _) => Some(D),
                            _ => None,
                        })
                    })
                });
            grid[y][x] = match nb {
                [_, _, Some(C), Some(C)] | [None, None, _, _] => b'7',
                [Some(C), Some(C), _, _] | [_, _, None, None] => b'L',
                [Some(C), _, _, Some(C)] | [_, None, None, _] => b'J',
                [_, Some(C), Some(C), _] | [None, _, _, None] => b'F',

                [Some(D | C), None, Some(C | D), None] | [Some(C), _, Some(C), _] => b'|',
                [None, Some(C | D), None, Some(D | C)] | [_, Some(C), _, Some(C)] => b'-',
                _ => b'.',
            };
            if grid[y][x] != b'.' {
                changes += 1;
            }
        }
    }
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base = match grid[y][x] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            sum += base * (1 + y + x * 1000);
        }
    }
    for lem in grid {
        println!("{}", lem.str());
    }
    sum
}

fn p2(x: &'static [u8; ISIZE]) -> impl Debug {
    let grid = x.行().map(|x| x.to_vec()).collect::<Vec<_>>();

    #[derive(Debug)]
    enum T {
        D,
        C,
    }
    use Dir::*;
    use T::*;
    fn follow(grid: &Vec<Vec<u8>>) -> (usize, usize) {
        let w = grid[0].len();
        let h = grid.len();
        let i = |(x, y)| x * w + y;

        let mut dsu = UnionFind::new(h * w);

        let mut c = Vec::new();

        let mut close = 0usize;

        for y in 0..h {
            for x in 0..w {
                let t = grid[y][x];
                if !matches!(t, b'|' | b'-' | b'L' | b'J' | b'7' | b'F') {
                    continue;
                }
                c.push((x, y));
                let nb = Dir::ALL //NESW
                    .map(|d| (d, d + (x, y)))
                    .map(|(d, x)| {
                        x.and_then(|(nx, ny)| {
                            grid.get(ny)?
                                .get(nx)
                                .and_then(|&x| match (x, d) {
                                    (b'7' | b'F' | b'|', N) => Some(C),
                                    (b'7' | b'J' | b'-', E) => Some(C),
                                    (b'L' | b'J' | b'|', S) => Some(C),
                                    (b'L' | b'F' | b'-', W) => Some(C),
                                    (b'.', _) => Some(D),
                                    _ => None,
                                })
                                .zip(Some((nx, ny, d)))
                        })
                    });
                for nb in nb {
                    if let Some((T::C, (nx, ny, d))) = nb
                        && let E | S = d
                        && !dsu.union(i((nx, ny)), i((x, y)))
                    {
                        close += 1;
                    }
                }
            }
        }
        (
            c.iter()
                .map(|&p| dsu.find(i(p)))
                .collect::<HashSet<usize>>()
                .len(),
            close,
        )
    }

    fn dfs<'a>(mut grid: Vec<Vec<u8>>) -> Option<Vec<Vec<u8>>> {
        let mut changes = -1;
        while changes != 0 {
            changes = 0;
            for (x, y) in (&*grid).find_iter(b'.').collect::<Vec<_>>() {
                let nb = Dir::ALL //NESW
                    .map(|d| (d, d + (x, y)))
                    .map(|(d, x)| {
                        x.and_then(|(nx, ny)| {
                            grid.get(ny)?.get(nx).and_then(|&x| match (x, d) {
                                (b'7' | b'F' | b'|', N) => Some(C),
                                (b'7' | b'J' | b'-', E) => Some(C),
                                (b'L' | b'J' | b'|', S) => Some(C),
                                (b'L' | b'F' | b'-', W) => Some(C),
                                (b'.', _) => Some(D),
                                _ => None,
                            })
                        })
                    });
                grid[y][x] = match nb {
                    [None, None, Some(_), Some(_)]
                    | [Some(D) | None, Some(D) | None, Some(C), Some(C)] => b'7',
                    [Some(_), Some(_), None, None]
                    | [Some(C), Some(C), None | Some(D), None | Some(D)] => b'L',
                    [Some(C), Some(D) | None, Some(D) | None, Some(C)]
                    | [Some(_), None, None, Some(_)] => b'J',
                    [Some(D) | None, Some(C), Some(C), Some(D) | None]
                    | [None, Some(_), Some(_), None] => b'F',
                    [Some(_), None, Some(_), None]
                    | [Some(C), None | Some(D), Some(C), None | Some(D)] => b'|',
                    [None, Some(_), None, Some(_)]
                    | [None | Some(D), Some(C), None | Some(D), Some(C)] => b'-',
                    _ => b'.',
                };
                if grid[y][x] != b'.' {
                    changes += 1;
                }
            }
        }

        // for lem in &grid {
        //     println!(
        //         "{}",
        //         lem.str()
        //             .replace("-", "─")
        //             .replace("7", "┐")
        //             .replace("F", "┌")
        //             .replace("J", "┘")
        //             .replace("L", "└")
        //     );
        // }
        // println!("--");

        let dots = (&*grid).find_iter(b'.').count();
        let (cc, closed) = follow(&grid);

        if dots == 0 {
            return (cc == 1).then_some(grid.to_vec());
        }
        if closed > 0 {
            return None;
        }
        let mut best: Option<((usize, usize), Vec<u8>)> = None;
        for (x, y) in (&*grid).find_iter(b'.').collect::<Vec<_>>() {
            let nb = Dir::ALL //NESW
                .map(|d| (d, d + (x, y)))
                .map(|(d, x)| {
                    x.and_then(|(nx, ny)| {
                        grid.get(ny)?.get(nx).and_then(|&x| match (x, d) {
                            (b'7' | b'F' | b'|', N) => Some(C),
                            (b'7' | b'J' | b'-', E) => Some(C),
                            (b'L' | b'J' | b'|', S) => Some(C),
                            (b'L' | b'F' | b'-', W) => Some(C),
                            (b'.', _) => Some(D),
                            _ => None,
                        })
                    })
                });
            let opts = [
                matches!(nb, [Some(_), Some(D) | None, Some(_), Some(D) | None]).then_some(b'|'),
                matches!(nb, [Some(D) | None, Some(_), Some(D) | None, Some(_)]).then_some(b'-'),
                matches!(nb, [Some(_), Some(_), Some(D) | None, Some(D) | None]).then_some(b'L'),
                matches!(nb, [Some(D) | None, Some(_), Some(_), Some(D) | None]).then_some(b'F'),
                matches!(nb, [Some(D) | None, Some(D) | None, Some(_), Some(_)]).then_some(b'7'),
                matches!(nb, [Some(_), Some(D) | None, Some(D) | None, Some(_)]).then_some(b'J'),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
            if opts.is_empty() {
                return None;
            }
            assert!(opts.len() >= 2);
            match best {
                Some((_, ref n)) if n.len() < opts.len() => continue,
                _ => best = Some(((x, y), opts)),
            }
        }
        let ((x, y), opts) = best.unwrap();
        for opt in opts {
            let mut grid = grid.clone();
            grid[y][x] = opt;
            if let Some(x) = dfs(grid) {
                return Some(x);
            }
        }
        None
    }
    let grid = dfs(grid).unwrap();
    let mut sum = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            let base = match grid[y][x] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => continue,
            };
            sum += base * (1 + y + x * 1000);
        }
    }
    // for lem in &grid {
    //     println!("{}", lem.str());
    // }
    // for lem in &grid {
    //     println!(
    //         "{}",
    //         lem.str()
    //             .replace("-", "─")
    //             .replace("7", "┐")
    //             .replace("F", "┌")
    //             .replace("J", "┘")
    //             .replace("L", "└")
    //     );
    // }
    // println!("--");
    sum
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

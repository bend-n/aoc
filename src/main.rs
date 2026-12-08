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
    let c = regex::bytes::Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let relatives =
        regex::bytes::Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
    let betweens = regex::bytes::Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    #[derive(Debug, Copy, Clone)]
    enum Ty<'a> {
        Between(&'a [u8], &'a [u8]),
        Offset((i64, i64), &'a [u8]),
        Const(i64, i64),
    }
    use Ty::*;
    let mut p = HashMap::new();
    for c in c.captures_iter(x) {
        let (_, [name, x, y]) = c.extract();
        p.insert(name, Const(x.λ(), y.λ()));
    }
    for r in relatives.captures_iter(x) {
        let (_, [name, offset_x, offset_y, of]) = r.extract();
        p.insert(name, Offset((offset_x.λ(), offset_y.λ()), of));
    }
    for b in betweens.captures_iter(x) {
        let (_, [name, a, b]) = b.extract();
        p.insert(name, Between(a, b));
    }
    fn resolve<'a, 'm>(n: Ty<'a>, m: &'m HashMap<&'a [u8], Ty<'a>>) -> Option<(i64, i64)> {
        Some(match n {
            Const(x, y) => (x, y),
            Offset((x, y), o) => {
                let (x_, y_) = resolve(*m.get(o)?, m)?;
                (x_ + x, y_ + y)
            }
            Between(a, b) => {
                let (x1, y1) = resolve(*m.get(a)?, m)?;
                let (x2, y2) = resolve(*m.get(b)?, m)?;
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        })
    }
    fn unresolver<'a, 'm>(n: Ty<'a>, m: &'m HashMap<&'a [u8], Ty<'a>>) -> Option<(i64, i64)> {
        Some(match n {
            Const(x, y) => (x, y),
            Offset((x, y), o) => {
                let (x_, y_) = resolve(*m.get(o)?, m)?;
                (x_ + x, y_ + y)
            }
            Between(a, b) => {
                let (x1, y1) = resolve(*m.get(a)?, m)?;
                let (x2, y2) = resolve(*m.get(b)?, m)?;
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        })
    }

    // .collect::<HashMap<_, _>>();
    // let mut i = fimg::Image::<_, 1>::alloc(20000, 20000);
    // for (n, (x, y)) in p.iter().map(|(k, v)| (*k, resolve(*v, &p))) {
    // let x = x + 500;
    // let y = y + 500;
    // let y = util::nb((x, y));
    // i.filled_box((x as u32 - 5, y as u32 - 5), 10, 10, [255]);
    // for (x, y) in y {
    //     i.get_pixel_mut(x as u32, y as u32);
    // }
    // }
    // i.show();

    resolve(p[&b"SHOVEL"[..]], &p)
}

pub unsafe fn p2(x: &'static [u8; ISIZE]) -> impl Debug {
    let c = regex::bytes::Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let relatives =
        regex::bytes::Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
    let betweens = regex::bytes::Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    #[derive(Debug, Copy, Clone)]
    enum Ty<'a> {
        Between(&'a [u8], &'a [u8]),
        Offset((i64, i64), &'a [u8]),
        Const(i64, i64),
    }
    use Ty::*;
    fn realize(x: i64) -> Real {
        Real::from_big_rational(&num::BigRational::from_i64(x).unwrap())
    }
    let s = Solver::new();
    for c in c.captures_iter(x) {
        let (_, [name, x, y]) = c.extract();
        let n = v(name);
        s.assert(n.x.eq(realize(x.λ::<i64>())));
        s.assert(n.y.eq(realize(y.λ::<i64>())));
    }
    for r in relatives.captures_iter(x) {
        let (_, [name, offset_x, offset_y, of]) = r.extract();
        let b = v(of);
        s.assert(veq(
            v(name),
            Vec2 {
                x: b.x + realize(offset_x.λ::<i64>()),
                y: b.y + realize(offset_y.λ::<i64>()),
            },
        ));
        // p.push((name, Offset((offset_x.λ(), offset_y.λ()), of)));
    }
    for b in betweens.captures_iter(x) {
        let (_, [name, a, b]) = b.extract();
        s.assert(veq(v(name), vhalf(vadd(v(a), v(b)))));
        // p.push((name, Between(a, b)));
    }

    use z3::{Solver, ast::Real};
    struct Vec2 {
        x: Real,
        y: Real,
    }

    fn v(name: &[u8]) -> Vec2 {
        Vec2 {
            x: Real::new_const(format!("{}_x", name.str())),
            y: Real::new_const(format!("{}_y", name.str())),
        }
    }

    fn resolve<'a, 'm>(n: Ty<'a>, m: &'m Vec<(&'a [u8], Ty<'a>)>) -> Option<(i64, i64)> {
        Some(match n {
            Const(x, y) => (x, y),
            Offset((x, y), o) => {
                let (x_, y_) = resolve(m.iter().find(|x| x.0 == o)?.1, m)?;
                (x_ + x, y_ + y)
            }
            Between(a, b) => {
                let (x1, y1) = resolve(m.iter().find(|x| x.0 == a)?.1, m)?;
                let (x2, y2) = resolve(m.iter().find(|x| x.0 == b)?.1, m)?;
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        })
    }
    fn vadd(a: Vec2, b: Vec2) -> Vec2 {
        Vec2 {
            x: &a.x + &b.x,
            y: &a.y + &b.y,
        }
    }

    fn veq(a: Vec2, b: Vec2) -> z3::ast::Bool {
        a.x.eq(&b.x) & a.y.eq(&b.y)
    }
    fn vhalf(a: Vec2) -> Vec2 {
        Vec2 {
            x: &a.x / realize(2),
            y: &a.y / realize(2),
        }
    }
    /*
    // fn backwards<'a, 'm>()
    fn knowledge<'a>(
        about: &'a [u8],
        m: &Vec<(&'a [u8], Ty<'a>)>,
        c: &HashMap<&[u8], (i64, i64)>,
        s: &mut HashSet<&'a [u8]>,
        solver: &mut Solver,
    ) {
        if let Some(&(cx, cy)) = c.get(about) {
            // println!("{} = {:?}", about.str(), x);
            let Vec2 { x, y } = v(about);
            solver.assert(x.eq(cx) & y.eq(cy));
            return;
        }
        if !s.insert(about) {
            return;
        }
        eprintln!("searching {}", about.str());
        for &(n, x) in m {
            if n == about {
                match x {
                    Between(a, b) => {
                        solver.assert(veq(v(n), vhalf(vadd(v(a), v(b)))));
                        println!("{} = {} + {} / 2", n.str(), a.str(), b.str());
                        knowledge(a, m, c, s, solver);
                        knowledge(b, m, c, s, solver);
                    }
                    Offset((ox, oy), from) => {
                        let b = v(from);
                        solver.assert(veq(
                            v(n),
                            Vec2 {
                                x: b.x + ox,
                                y: b.y + oy,
                            },
                        ));
                        println!("{} = {:?} + {}", n.str(), (ox, oy), from.str());
                        knowledge(from, m, c, s, solver);
                    }
                    Const(cx, cy) => {
                        let Vec2 { x, y } = v(about);
                        solver.assert(x.eq(cx) & y.eq(cy));
                        return;
                    }
                }
            }

            match x {
                Between(a, b) if a == about => {
                    solver.assert(veq(v(n), vhalf(vadd(v(a), v(b)))));
                    println!("{} = {} + {} / 2", n.str(), a.str(), b.str());
                    knowledge(b, m, c, s, solver);
                    knowledge(n, m, c, s, solver);
                }
                Between(a, b) if b == about => {
                    solver.assert(veq(v(n), vhalf(vadd(v(a), v(b)))));
                    println!("{} = {} + {} / 2", n.str(), a.str(), b.str());
                    knowledge(a, m, c, s, solver);
                    knowledge(n, m, c, s, solver);
                }
                Offset((ox, oy), from) if from == about => {
                    let b = v(from);
                    solver.assert(veq(
                        v(n),
                        Vec2 {
                            x: b.x + ox,
                            y: b.y + oy,
                        },
                    ));
                    println!("{} + ({}, {}) = {}", n.str(), -ox, -oy, from.str());
                    knowledge(n, m, c, s, solver);
                }
                _ => {}
            }
        }
    }*/
    // knowledge(b"X", &p, &consts, &mut default(), &mut s);
    s.check();
    let v2 = v(b"X");
    // println!("{}", s.to_smt2());
    s.into_solutions([v2.x, v2.y], true).collect::<Vec<_>>()
    // dbg!(s.get_proof());
    // s.get_model()
    // s.get_model()

    // knwledge(p[&b"MSMWW"[..]], &p)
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

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn smooth_0(mut p: Ptr<i32>, mut n: i32) {
    {
        let mut j: i32 = 1;
        'loop_: while (j < n) {
            'for_body: {
                elem!(p, j).write((((elem!(p, j).read()) + (elem!(p, (j - 1)).read())) % 1000));
            }
            j.prefix_inc();
        }
    }
}
pub fn sum_1(mut p: Ptr<i32>, mut end: Ptr<i32>) -> i64 {
    let mut s: i64 = 0_i64;
    'loop_: while ({ (p).clone() } != { (end).clone() }) {
        s += ((p.postfix_inc().read()) as i64);
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 2000;
    object!(grid, (CxxVector<CxxVector<i32>>), |grid| {
        DefaultConstructible::default_constructor((grid.clone()))
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                {
                    temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back_rvalue(
                        (grid.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_0,
                            Constructor::constructor((__tmp_0.as_pointer()), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < N) {
                        'for_body: {
                            CxxVector::element(
                                (CxxVector::element(
                                    (grid.as_pointer()).bind_lvalue(),
                                    (i as usize),
                                ))
                                .bind_lvalue(),
                                (j as usize),
                            )
                            .write(((i * j) % 7));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let mut out: i64 = 0_i64;
    {
        let mut r: i32 = 0;
        'loop_: while (r < 10) {
            'for_body: {
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            let mut p: Ptr<i32> = (CxxVector::element(
                                (CxxVector::element(
                                    (grid.as_pointer()).bind_lvalue(),
                                    (i as usize),
                                ))
                                .bind_lvalue(),
                                (0_usize),
                            ));
                            ({ smooth_0((p).clone(), N) });
                            out += ({ sum_1((p).clone(), p.offset((N) as isize)) });
                        }
                        i.prefix_inc();
                    }
                }
            }
            r.prefix_inc();
        }
    }
    write!(libcc2rs::cout(), "{:}\n", out,);
    return 0;
}
pub fn __cpp2rust_init_globals() {}

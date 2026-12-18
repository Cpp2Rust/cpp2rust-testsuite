#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn smooth_0(mut p: *mut i32, mut n: i32) {
    {
        let mut j: i32 = 1;
        'loop_: while ((j) < (n)) {
            'for_body: {
                (*p.offset((j) as isize)) =
                    (((*p.offset((j) as isize)) + (*p.offset(((j) - (1)) as isize))) % (1000));
            }
            j.prefix_inc();
        }
    }
}
pub unsafe fn sum_1(mut p: *const i32, mut end: *const i32) -> i64 {
    let mut s: i64 = 0_i64;
    'loop_: while ((p) != (end)) {
        s += ((*p.postfix_inc()) as i64);
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 2000;
    object!(grid, (CxxVector<CxxVector<i32>>), |grid| {
        DefaultConstructible::default_constructor((grid))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                {
                    temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
                    CxxVector::push_back_rvalue(
                        (&mut grid).bind_lvalue(),
                        (temporary!(
                            __tmp_0,
                            Constructor::constructor((&raw mut __tmp_0), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (N)) {
                        'for_body: {
                            (*CxxVector::element(
                                (&mut *CxxVector::element((&mut grid).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (j as usize),
                            )) = (((i) * (j)) % (7));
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
        'loop_: while ((r) < (10)) {
            'for_body: {
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            let mut p: *mut i32 = (&mut (*CxxVector::element(
                                (&mut *CxxVector::element((&mut grid).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (0_usize),
                            )) as *mut i32);
                            smooth_0(p, N);
                            out += ({
                                let _p: *const i32 = (p).cast_const();
                                let _end: *const i32 = (p.offset((N) as isize)).cast_const();
                                sum_1(_p, _end)
                            });
                        }
                        i.prefix_inc();
                    }
                }
            }
            r.prefix_inc();
        }
    }
    write!((*libcc2rs::cout_unsafe()), "{:}\n", out,);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

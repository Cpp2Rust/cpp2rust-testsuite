#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn matmul_0(
    a: LvalueRef<Const<CxxVector<CxxVector<i32>>>>,
    b: LvalueRef<Const<CxxVector<CxxVector<i32>>>>,
    c: LvalueRef<CxxVector<CxxVector<i32>>>,
    mut n: i32,
) {
    let a = (a.as_ptr() as *const CxxVector<CxxVector<i32>>);
    let b = (b.as_ptr() as *const CxxVector<CxxVector<i32>>);
    let c = (c.as_ptr() as *mut CxxVector<CxxVector<i32>>);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k) < (n)) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while ((j) < (n)) {
                                    'for_body: {
                                        (*CxxVector::element(
                                            (&mut *CxxVector::element(
                                                (c).bind_lvalue(),
                                                (i as usize),
                                            ))
                                                .bind_lvalue(),
                                            (j as usize),
                                        )) += ((*CxxVector::element_const(
                                            (&*CxxVector::element_const(
                                                (a).bind_lvalue_const(),
                                                (i as usize),
                                            ))
                                                .bind_lvalue_const(),
                                            (k as usize),
                                        )) * (*CxxVector::element_const(
                                            (&*CxxVector::element_const(
                                                (b).bind_lvalue_const(),
                                                (k as usize),
                                            ))
                                                .bind_lvalue_const(),
                                            (j as usize),
                                        )));
                                    }
                                    j.prefix_inc();
                                }
                            }
                        }
                        k.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 400;
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        DefaultConstructible::default_constructor((a))
    });
    object!(b, (CxxVector<CxxVector<i32>>), |b| {
        DefaultConstructible::default_constructor((b))
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                {
                    temporary!(__tmp_0: CxxVector<i32> = ZeroInitialization::zero_init());
                    CxxVector::push_back_rvalue(
                        (&mut a).bind_lvalue(),
                        (temporary!(
                            __tmp_0,
                            Constructor::constructor((&raw mut __tmp_0), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    temporary!(__tmp_1: CxxVector<i32> = ZeroInitialization::zero_init());
                    CxxVector::push_back_rvalue(
                        (&mut b).bind_lvalue(),
                        (temporary!(
                            __tmp_1,
                            Constructor::constructor((&raw mut __tmp_1), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (N)) {
                        'for_body: {
                            (*CxxVector::element(
                                (&mut *CxxVector::element((&mut a).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (j as usize),
                            )) = (((i) + (j)) % (7));
                            (*CxxVector::element(
                                (&mut *CxxVector::element((&mut b).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (j as usize),
                            )) = (((i) * (j)) % (5));
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let mut sum: i64 = 0_i64;
    {
        let mut r: i32 = 0;
        'loop_: while ((r) < (5)) {
            'for_body: {
                object!(c, (CxxVector<CxxVector<i32>>), |c| {
                    DefaultConstructible::default_constructor((c))
                });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            {
                                temporary!(__tmp_2: CxxVector<i32> = ZeroInitialization::zero_init());
                                CxxVector::push_back_rvalue(
                                    (&mut c).bind_lvalue(),
                                    (temporary!(
                                        __tmp_2,
                                        Constructor::constructor(
                                            (&raw mut __tmp_2),
                                            ((N as usize),)
                                        )
                                    ))
                                    .bind_rvalue(),
                                )
                            };
                        }
                        i.prefix_inc();
                    }
                }
                matmul_0(
                    LvalueRef::bind(&a),
                    LvalueRef::bind(&b),
                    LvalueRef::bind(&mut c),
                    N,
                );
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while ((j) < (N)) {
                                    'for_body: {
                                        sum += ((*CxxVector::element(
                                            (&mut *CxxVector::element(
                                                (&mut c).bind_lvalue(),
                                                (i as usize),
                                            ))
                                                .bind_lvalue(),
                                            (j as usize),
                                        )) as i64);
                                    }
                                    j.prefix_inc();
                                }
                            }
                        }
                        i.prefix_inc();
                    }
                }
            }
            r.prefix_inc();
        }
    }
    write!((*libcc2rs::cout_unsafe()), "{:}\n", sum,);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

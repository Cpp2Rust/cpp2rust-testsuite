extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn matmul_0(
    a: LvalueRef<Const<CxxVector<CxxVector<i32>>>>,
    b: LvalueRef<Const<CxxVector<CxxVector<i32>>>>,
    c: LvalueRef<CxxVector<CxxVector<i32>>>,
    mut n: i32,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    let c = c.as_pointer();
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                {
                    let mut k: i32 = 0;
                    'loop_: while (k < n) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while (j < n) {
                                    'for_body: {
                                        {
                                            let __rhs = ({
                                                (CxxVector::element_const(
                                                    (CxxVector::element_const(
                                                        ((a).clone()).bind_lvalue_const(),
                                                        (i as usize),
                                                    ))
                                                    .bind_lvalue_const(),
                                                    (k as usize),
                                                )
                                                .read())
                                            } * {
                                                (CxxVector::element_const(
                                                    (CxxVector::element_const(
                                                        ((b).clone()).bind_lvalue_const(),
                                                        (k as usize),
                                                    ))
                                                    .bind_lvalue_const(),
                                                    (j as usize),
                                                )
                                                .read())
                                            });
                                            CxxVector::element(
                                                (CxxVector::element(
                                                    ((c).clone()).bind_lvalue(),
                                                    (i as usize),
                                                ))
                                                .bind_lvalue(),
                                                (j as usize),
                                            )
                                            .with_mut(|__v| *__v = *__v + __rhs)
                                        };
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
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 400;
    object!(a, (CxxVector<CxxVector<i32>>), |a| {
        DefaultConstructible::default_constructor((a.clone()))
    });
    object!(b, (CxxVector<CxxVector<i32>>), |b| {
        DefaultConstructible::default_constructor((b.clone()))
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                {
                    temporary!(__tmp_0: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back_rvalue(
                        (a.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_0,
                            Constructor::constructor((__tmp_0.as_pointer()), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    temporary!(__tmp_1: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back_rvalue(
                        (b.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_1,
                            Constructor::constructor((__tmp_1.as_pointer()), ((N as usize),))
                        ))
                        .bind_rvalue(),
                    )
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < N) {
                        'for_body: {
                            CxxVector::element(
                                (CxxVector::element((a.as_pointer()).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (j as usize),
                            )
                            .write(((i + j) % 7));
                            CxxVector::element(
                                (CxxVector::element((b.as_pointer()).bind_lvalue(), (i as usize)))
                                    .bind_lvalue(),
                                (j as usize),
                            )
                            .write(((i * j) % 5));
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
        'loop_: while (r < 5) {
            'for_body: {
                object!(c, (CxxVector<CxxVector<i32>>), |c| {
                    DefaultConstructible::default_constructor((c.clone()))
                });
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            {
                                temporary!(__tmp_2: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                CxxVector::push_back_rvalue(
                                    (c.as_pointer()).bind_lvalue(),
                                    (temporary!(
                                        __tmp_2,
                                        Constructor::constructor(
                                            (__tmp_2.as_pointer()),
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
                ({
                    matmul_0(
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                        LvalueRef::bind(c.as_pointer()),
                        N,
                    )
                });
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while (j < N) {
                                    'for_body: {
                                        sum += ((CxxVector::element(
                                            (CxxVector::element(
                                                (c.as_pointer()).bind_lvalue(),
                                                (i as usize),
                                            ))
                                            .bind_lvalue(),
                                            (j as usize),
                                        )
                                        .read())
                                            as i64);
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
    write!(libcc2rs::cout(), "{:}\n", sum,);
    return 0;
}
pub fn __cpp2rust_init_globals() {}

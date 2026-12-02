extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn matmul_0(a: Ptr<Vec<Vec<i32>>>, b: Ptr<Vec<Vec<i32>>>, c: Ptr<Vec<Vec<i32>>>, mut n: i32) {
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
                                                (index!(index!(a, (i as usize)), (k as usize))
                                                    .read())
                                            } * {
                                                (index!(index!(b, (k as usize)), (j as usize))
                                                    .read())
                                            });
                                            index!(index!(c, (i as usize)), (j as usize))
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
    let a: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    let b: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                match (Rc::new(RefCell::new(Vec::from_fn((N as usize), |_| 0_i32))).as_pointer(),) {
                    (__tmp_0,) => MoveConstructible::push_moved(&a.as_pointer(), (__tmp_0).clone()),
                };
                match (Rc::new(RefCell::new(Vec::from_fn((N as usize), |_| 0_i32))).as_pointer(),) {
                    (__tmp_1,) => MoveConstructible::push_moved(&b.as_pointer(), (__tmp_1).clone()),
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < N) {
                        'for_body: {
                            index!(elem!(a.decay(), (i as usize)), (j as usize))
                                .write(((i + j) % 7));
                            index!(elem!(b.decay(), (i as usize)), (j as usize))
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
                let c: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            match (Rc::new(RefCell::new(Vec::from_fn((N as usize), |_| 0_i32)))
                                .as_pointer(),)
                            {
                                (__tmp_2,) => MoveConstructible::push_moved(
                                    &c.as_pointer(),
                                    (__tmp_2).clone(),
                                ),
                            };
                        }
                        i.prefix_inc();
                    }
                }
                ({ matmul_0(a.as_pointer(), b.as_pointer(), c.as_pointer(), N) });
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while (j < N) {
                                    'for_body: {
                                        sum +=
                                            ((index!(elem!(c.decay(), (i as usize)), (j as usize))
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

extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn matmul_0(
    a: *const Vec<Vec<i32>>,
    b: *const Vec<Vec<i32>>,
    c: *mut Vec<Vec<i32>>,
    mut n: i32,
) {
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
                                        (&mut (*c))[(i as usize)][(j as usize)] +=
                                            (((&(*a))[(i as usize)][(k as usize)])
                                                * ((&(*b))[(k as usize)][(j as usize)]));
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
    let mut a: Vec<Vec<i32>> = Vec::new();
    let mut b: Vec<Vec<i32>> = Vec::new();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (N)) {
            'for_body: {
                match ((&mut Vec::from_fn((N as usize), |_| 0_i32) as *mut Vec<i32>),) {
                    (__tmp_0,) => a.push_moved(__tmp_0),
                };
                match ((&mut Vec::from_fn((N as usize), |_| 0_i32) as *mut Vec<i32>),) {
                    (__tmp_1,) => b.push_moved(__tmp_1),
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (N)) {
                        'for_body: {
                            a[(i as usize)][(j as usize)] = (((i) + (j)) % (7));
                            b[(i as usize)][(j as usize)] = (((i) * (j)) % (5));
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
                let mut c: Vec<Vec<i32>> = Vec::new();
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            match ((&mut Vec::from_fn((N as usize), |_| 0_i32) as *mut Vec<i32>),) {
                                (__tmp_2,) => c.push_moved(__tmp_2),
                            };
                        }
                        i.prefix_inc();
                    }
                }
                (unsafe { matmul_0(&a, &b, &mut c, N) });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            {
                                let mut j: i32 = 0;
                                'loop_: while ((j) < (N)) {
                                    'for_body: {
                                        sum += (c[(i as usize)][(j as usize)] as i64);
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

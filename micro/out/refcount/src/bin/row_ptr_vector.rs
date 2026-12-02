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
    let grid: Value<Vec<Vec<i32>>> = Rc::new(RefCell::new(Vec::new()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                match (Rc::new(RefCell::new(Vec::from_fn((N as usize), |_| 0_i32))).as_pointer(),) {
                    (__tmp_0,) => {
                        MoveConstructible::push_moved(&grid.as_pointer(), (__tmp_0).clone())
                    }
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < N) {
                        'for_body: {
                            index!(elem!(grid.decay(), (i as usize)), (j as usize))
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
                            let mut p: Ptr<i32> =
                                (grid.decay().offset((i as usize)).decay().offset(0_usize));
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

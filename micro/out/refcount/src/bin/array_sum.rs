extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 100000000;
    let mut sum: i64 = 0_i64;
    {
        let mut k: i32 = 0;
        'loop_: while (k < 35) {
            'for_body: {
                let array: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(Some(Rc::new(
                    RefCell::new((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>()),
                ))));
                let _dtor_array = std::mem::DropGuard::new(array.clone(), |__p| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
                });
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            ({ (*array.borrow()).decay().offset((i as usize)) }).write(i);
                        }
                        i.prefix_inc();
                    }
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while (i < N) {
                        'for_body: {
                            sum += ((({ (*array.borrow()).decay().offset((i as usize)) }).read())
                                as i64);
                        }
                        i.prefix_inc();
                    }
                }
            }
            k.prefix_inc();
        }
    }
    write!(libcc2rs::cout(), "{:}\n", sum,);
    return 0;
}
pub fn __cpp2rust_init_globals() {}

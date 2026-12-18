#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 100000000;
    let mut sum: i64 = 0_i64;
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (35)) {
            'for_body: {
                let mut array: Option<Box<[i32]>> =
                    Some((0..(N as usize)).map(|_| 0_i32).collect::<Box<[_]>>());
                let _dtor_array = std::mem::DropGuard::new(&raw mut array, |__p| unsafe {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
                });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            (*(array)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                                .add((i as usize))) = i;
                        }
                        i.prefix_inc();
                    }
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i) < (N)) {
                        'for_body: {
                            sum += ((*(array)
                                .as_deref()
                                .map_or(::std::ptr::null_mut(), |s| s.as_ptr() as *mut i32)
                                .add((i as usize))) as i64);
                        }
                        i.prefix_inc();
                    }
                }
            }
            k.prefix_inc();
        }
    }
    write!((*libcc2rs::cout_unsafe()), "{:}\n", sum,);
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

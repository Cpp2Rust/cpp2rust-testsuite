#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn is_prime_0(mut x: i32) -> bool {
    {
        let mut i: i32 = 2;
        'loop_: while ((i) < (x)) {
            'for_body: {
                if (((x) % (i)) == (0)) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn largest_prime_1(mut n: i32) -> i32 {
    let mut max: i32 = -1_i32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                if is_prime_0(i) {
                    max = i;
                }
            }
            i.prefix_inc();
        }
    }
    return max;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut N: i32 = 270000;
    let mut largest: i32 = largest_prime_1(N);
    write!(
        (*libcc2rs::cout_unsafe()),
        "The largest prime < {:} is: {:}\n",
        N,
        largest,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}

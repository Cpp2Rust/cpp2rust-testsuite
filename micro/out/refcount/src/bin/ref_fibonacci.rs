extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn fib_0(n: LvalueRef<u64>) {
    let n = n.as_pointer();
    if ((n.read()) == 0_u64) || ((n.read()) == 1_u64) {
        return;
    }
    let n_1: Value<u64> = Rc::new(RefCell::new((n.read()).wrapping_sub(1_u64)));
    let n_2: Value<u64> = Rc::new(RefCell::new((n.read()).wrapping_sub(2_u64)));
    ({ fib_0(LvalueRef::bind(n_1.as_pointer())) });
    ({ fib_0(LvalueRef::bind(n_2.as_pointer())) });
    n.write({ (*n_1.borrow()).wrapping_add((*n_2.borrow())) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<u64> = Rc::new(RefCell::new(45_u64));
    ({ fib_0(LvalueRef::bind(n.as_pointer())) });
    write!(libcc2rs::cout(), "Fibonacci number: {:}\n", (*n.borrow()),);
    return 0;
}
pub fn __cpp2rust_init_globals() {}

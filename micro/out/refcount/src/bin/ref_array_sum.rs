extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn initialize_0(array: LvalueRef<Option<Value<Box<[i32]>>>>, mut N: i32) {
    let array = array.as_pointer();
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                ({ (*array.upgrade().deref()).decay().offset((i as usize)) }).write(i);
            }
            i.prefix_inc();
        }
    }
}
pub fn sum_1(mut array: Ptr<Option<Value<Box<[i32]>>>>, mut N: i32) -> i64 {
    let mut sum: i64 = 0_i64;
    {
        let mut i: i32 = 0;
        'loop_: while (i < N) {
            'for_body: {
                sum +=
                    ((({ (*array.upgrade().deref()).decay().offset((i as usize)) }).read()) as i64);
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut N: i32 = 100000000;
    let mut out: i64 = 0_i64;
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
                ({ initialize_0(LvalueRef::bind(array.as_pointer()), N) });
                out += ({ sum_1((array.as_pointer()), N) });
            }
            k.prefix_inc();
        }
    }
    write!(libcc2rs::cout(), "Sum: {:}\n", out,);
    return 0;
}
pub fn __cpp2rust_init_globals() {}

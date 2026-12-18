#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut kGlyfTableTag_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1735162214_u32 });
pub static mut kHeadTableTag_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1751474532_u32 });
pub static mut kLocaTableTag_2: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1819239265_u32 });
pub static mut kDsigTableTag_3: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1146308935_u32 });
pub static mut kCffTableTag_4: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1128678944_u32 });
pub static mut kHmtxTableTag_5: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1752003704_u32 });
pub static mut kHheaTableTag_6: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1751672161_u32 });
pub static mut kMaxpTableTag_7: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1835104368_u32 });
pub static mut kKnownTags_8: std::cell::LazyCell<[u32; 63]> = std::cell::LazyCell::new(|| unsafe {
    [
        ((((((('c' as libc::c_char) as i32) << (24)) | ((('m' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('p' as libc::c_char) as i32)) as u32),
        ((((((('h' as libc::c_char) as i32) << (24)) | ((('e' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('d' as libc::c_char) as i32)) as u32),
        ((((((('h' as libc::c_char) as i32) << (24)) | ((('h' as libc::c_char) as i32) << (16)))
            | ((('e' as libc::c_char) as i32) << (8)))
            | (('a' as libc::c_char) as i32)) as u32),
        ((((((('h' as libc::c_char) as i32) << (24)) | ((('m' as libc::c_char) as i32) << (16)))
            | ((('t' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('m' as libc::c_char) as i32) << (24)) | ((('a' as libc::c_char) as i32) << (16)))
            | ((('x' as libc::c_char) as i32) << (8)))
            | (('p' as libc::c_char) as i32)) as u32),
        ((((((('n' as libc::c_char) as i32) << (24)) | ((('a' as libc::c_char) as i32) << (16)))
            | ((('m' as libc::c_char) as i32) << (8)))
            | (('e' as libc::c_char) as i32)) as u32),
        ((((((('O' as libc::c_char) as i32) << (24)) | ((('S' as libc::c_char) as i32) << (16)))
            | ((('/' as libc::c_char) as i32) << (8)))
            | (('2' as libc::c_char) as i32)) as u32),
        ((((((('p' as libc::c_char) as i32) << (24)) | ((('o' as libc::c_char) as i32) << (16)))
            | ((('s' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('c' as libc::c_char) as i32) << (24)) | ((('v' as libc::c_char) as i32) << (16)))
            | ((('t' as libc::c_char) as i32) << (8)))
            | ((' ' as libc::c_char) as i32)) as u32),
        ((((((('f' as libc::c_char) as i32) << (24)) | ((('p' as libc::c_char) as i32) << (16)))
            | ((('g' as libc::c_char) as i32) << (8)))
            | (('m' as libc::c_char) as i32)) as u32),
        ((((((('g' as libc::c_char) as i32) << (24)) | ((('l' as libc::c_char) as i32) << (16)))
            | ((('y' as libc::c_char) as i32) << (8)))
            | (('f' as libc::c_char) as i32)) as u32),
        ((((((('l' as libc::c_char) as i32) << (24)) | ((('o' as libc::c_char) as i32) << (16)))
            | ((('c' as libc::c_char) as i32) << (8)))
            | (('a' as libc::c_char) as i32)) as u32),
        ((((((('p' as libc::c_char) as i32) << (24)) | ((('r' as libc::c_char) as i32) << (16)))
            | ((('e' as libc::c_char) as i32) << (8)))
            | (('p' as libc::c_char) as i32)) as u32),
        ((((((('C' as libc::c_char) as i32) << (24)) | ((('F' as libc::c_char) as i32) << (16)))
            | ((('F' as libc::c_char) as i32) << (8)))
            | ((' ' as libc::c_char) as i32)) as u32),
        ((((((('V' as libc::c_char) as i32) << (24)) | ((('O' as libc::c_char) as i32) << (16)))
            | ((('R' as libc::c_char) as i32) << (8)))
            | (('G' as libc::c_char) as i32)) as u32),
        ((((((('E' as libc::c_char) as i32) << (24)) | ((('B' as libc::c_char) as i32) << (16)))
            | ((('D' as libc::c_char) as i32) << (8)))
            | (('T' as libc::c_char) as i32)) as u32),
        ((((((('E' as libc::c_char) as i32) << (24)) | ((('B' as libc::c_char) as i32) << (16)))
            | ((('L' as libc::c_char) as i32) << (8)))
            | (('C' as libc::c_char) as i32)) as u32),
        ((((((('g' as libc::c_char) as i32) << (24)) | ((('a' as libc::c_char) as i32) << (16)))
            | ((('s' as libc::c_char) as i32) << (8)))
            | (('p' as libc::c_char) as i32)) as u32),
        ((((((('h' as libc::c_char) as i32) << (24)) | ((('d' as libc::c_char) as i32) << (16)))
            | ((('m' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('k' as libc::c_char) as i32) << (24)) | ((('e' as libc::c_char) as i32) << (16)))
            | ((('r' as libc::c_char) as i32) << (8)))
            | (('n' as libc::c_char) as i32)) as u32),
        ((((((('L' as libc::c_char) as i32) << (24)) | ((('T' as libc::c_char) as i32) << (16)))
            | ((('S' as libc::c_char) as i32) << (8)))
            | (('H' as libc::c_char) as i32)) as u32),
        ((((((('P' as libc::c_char) as i32) << (24)) | ((('C' as libc::c_char) as i32) << (16)))
            | ((('L' as libc::c_char) as i32) << (8)))
            | (('T' as libc::c_char) as i32)) as u32),
        ((((((('V' as libc::c_char) as i32) << (24)) | ((('D' as libc::c_char) as i32) << (16)))
            | ((('M' as libc::c_char) as i32) << (8)))
            | (('X' as libc::c_char) as i32)) as u32),
        ((((((('v' as libc::c_char) as i32) << (24)) | ((('h' as libc::c_char) as i32) << (16)))
            | ((('e' as libc::c_char) as i32) << (8)))
            | (('a' as libc::c_char) as i32)) as u32),
        ((((((('v' as libc::c_char) as i32) << (24)) | ((('m' as libc::c_char) as i32) << (16)))
            | ((('t' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('B' as libc::c_char) as i32) << (24)) | ((('A' as libc::c_char) as i32) << (16)))
            | ((('S' as libc::c_char) as i32) << (8)))
            | (('E' as libc::c_char) as i32)) as u32),
        ((((((('G' as libc::c_char) as i32) << (24)) | ((('D' as libc::c_char) as i32) << (16)))
            | ((('E' as libc::c_char) as i32) << (8)))
            | (('F' as libc::c_char) as i32)) as u32),
        ((((((('G' as libc::c_char) as i32) << (24)) | ((('P' as libc::c_char) as i32) << (16)))
            | ((('O' as libc::c_char) as i32) << (8)))
            | (('S' as libc::c_char) as i32)) as u32),
        ((((((('G' as libc::c_char) as i32) << (24)) | ((('S' as libc::c_char) as i32) << (16)))
            | ((('U' as libc::c_char) as i32) << (8)))
            | (('B' as libc::c_char) as i32)) as u32),
        ((((((('E' as libc::c_char) as i32) << (24)) | ((('B' as libc::c_char) as i32) << (16)))
            | ((('S' as libc::c_char) as i32) << (8)))
            | (('C' as libc::c_char) as i32)) as u32),
        ((((((('J' as libc::c_char) as i32) << (24)) | ((('S' as libc::c_char) as i32) << (16)))
            | ((('T' as libc::c_char) as i32) << (8)))
            | (('F' as libc::c_char) as i32)) as u32),
        ((((((('M' as libc::c_char) as i32) << (24)) | ((('A' as libc::c_char) as i32) << (16)))
            | ((('T' as libc::c_char) as i32) << (8)))
            | (('H' as libc::c_char) as i32)) as u32),
        ((((((('C' as libc::c_char) as i32) << (24)) | ((('B' as libc::c_char) as i32) << (16)))
            | ((('D' as libc::c_char) as i32) << (8)))
            | (('T' as libc::c_char) as i32)) as u32),
        ((((((('C' as libc::c_char) as i32) << (24)) | ((('B' as libc::c_char) as i32) << (16)))
            | ((('L' as libc::c_char) as i32) << (8)))
            | (('C' as libc::c_char) as i32)) as u32),
        ((((((('C' as libc::c_char) as i32) << (24)) | ((('O' as libc::c_char) as i32) << (16)))
            | ((('L' as libc::c_char) as i32) << (8)))
            | (('R' as libc::c_char) as i32)) as u32),
        ((((((('C' as libc::c_char) as i32) << (24)) | ((('P' as libc::c_char) as i32) << (16)))
            | ((('A' as libc::c_char) as i32) << (8)))
            | (('L' as libc::c_char) as i32)) as u32),
        ((((((('S' as libc::c_char) as i32) << (24)) | ((('V' as libc::c_char) as i32) << (16)))
            | ((('G' as libc::c_char) as i32) << (8)))
            | ((' ' as libc::c_char) as i32)) as u32),
        ((((((('s' as libc::c_char) as i32) << (24)) | ((('b' as libc::c_char) as i32) << (16)))
            | ((('i' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('a' as libc::c_char) as i32) << (24)) | ((('c' as libc::c_char) as i32) << (16)))
            | ((('n' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('a' as libc::c_char) as i32) << (24)) | ((('v' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('r' as libc::c_char) as i32)) as u32),
        ((((((('b' as libc::c_char) as i32) << (24)) | ((('d' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('b' as libc::c_char) as i32) << (24)) | ((('l' as libc::c_char) as i32) << (16)))
            | ((('o' as libc::c_char) as i32) << (8)))
            | (('c' as libc::c_char) as i32)) as u32),
        ((((((('b' as libc::c_char) as i32) << (24)) | ((('s' as libc::c_char) as i32) << (16)))
            | ((('l' as libc::c_char) as i32) << (8)))
            | (('n' as libc::c_char) as i32)) as u32),
        ((((((('c' as libc::c_char) as i32) << (24)) | ((('v' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('r' as libc::c_char) as i32)) as u32),
        ((((((('f' as libc::c_char) as i32) << (24)) | ((('d' as libc::c_char) as i32) << (16)))
            | ((('s' as libc::c_char) as i32) << (8)))
            | (('c' as libc::c_char) as i32)) as u32),
        ((((((('f' as libc::c_char) as i32) << (24)) | ((('e' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('f' as libc::c_char) as i32) << (24)) | ((('m' as libc::c_char) as i32) << (16)))
            | ((('t' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('f' as libc::c_char) as i32) << (24)) | ((('v' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('r' as libc::c_char) as i32)) as u32),
        ((((((('g' as libc::c_char) as i32) << (24)) | ((('v' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('r' as libc::c_char) as i32)) as u32),
        ((((((('h' as libc::c_char) as i32) << (24)) | ((('s' as libc::c_char) as i32) << (16)))
            | ((('t' as libc::c_char) as i32) << (8)))
            | (('y' as libc::c_char) as i32)) as u32),
        ((((((('j' as libc::c_char) as i32) << (24)) | ((('u' as libc::c_char) as i32) << (16)))
            | ((('s' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('l' as libc::c_char) as i32) << (24)) | ((('c' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('r' as libc::c_char) as i32)) as u32),
        ((((((('m' as libc::c_char) as i32) << (24)) | ((('o' as libc::c_char) as i32) << (16)))
            | ((('r' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('m' as libc::c_char) as i32) << (24)) | ((('o' as libc::c_char) as i32) << (16)))
            | ((('r' as libc::c_char) as i32) << (8)))
            | (('x' as libc::c_char) as i32)) as u32),
        ((((((('o' as libc::c_char) as i32) << (24)) | ((('p' as libc::c_char) as i32) << (16)))
            | ((('b' as libc::c_char) as i32) << (8)))
            | (('d' as libc::c_char) as i32)) as u32),
        ((((((('p' as libc::c_char) as i32) << (24)) | ((('r' as libc::c_char) as i32) << (16)))
            | ((('o' as libc::c_char) as i32) << (8)))
            | (('p' as libc::c_char) as i32)) as u32),
        ((((((('t' as libc::c_char) as i32) << (24)) | ((('r' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('k' as libc::c_char) as i32)) as u32),
        ((((((('Z' as libc::c_char) as i32) << (24)) | ((('a' as libc::c_char) as i32) << (16)))
            | ((('p' as libc::c_char) as i32) << (8)))
            | (('f' as libc::c_char) as i32)) as u32),
        ((((((('S' as libc::c_char) as i32) << (24)) | ((('i' as libc::c_char) as i32) << (16)))
            | ((('l' as libc::c_char) as i32) << (8)))
            | (('f' as libc::c_char) as i32)) as u32),
        ((((((('G' as libc::c_char) as i32) << (24)) | ((('l' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('G' as libc::c_char) as i32) << (24)) | ((('l' as libc::c_char) as i32) << (16)))
            | ((('o' as libc::c_char) as i32) << (8)))
            | (('c' as libc::c_char) as i32)) as u32),
        ((((((('F' as libc::c_char) as i32) << (24)) | ((('e' as libc::c_char) as i32) << (16)))
            | ((('a' as libc::c_char) as i32) << (8)))
            | (('t' as libc::c_char) as i32)) as u32),
        ((((((('S' as libc::c_char) as i32) << (24)) | ((('i' as libc::c_char) as i32) << (16)))
            | ((('l' as libc::c_char) as i32) << (8)))
            | (('l' as libc::c_char) as i32)) as u32),
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, *const u8 , usize )]
pub struct woff2_Buffer {
    buffer_: *const u8,
    length_: usize,
    offset_: usize,
}
impl woff2_Buffer {
    pub unsafe fn constructor_1(this: *mut Self, mut data: *const u8, mut len: usize) {
        (&raw mut (*this).buffer_).write(data);
        (&raw mut (*this).length_).write(len);
        (&raw mut (*this).offset_).write(0_usize);
    }
    pub unsafe fn Skip(this: LvalueRef<Self>, mut n_bytes: usize) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        return woff2_Buffer::Read(LvalueRef::bind(this), std::ptr::null_mut(), n_bytes);
    }
    pub unsafe fn Read(this: LvalueRef<Self>, mut data: *mut u8, mut n_bytes: usize) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if ((n_bytes) > ((((1024) * (1024)) * (1024)) as usize)) {
            return false;
        }
        if ((((*this).offset_).wrapping_add(n_bytes)) > ((*this).length_))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(n_bytes)))
        {
            return false;
        }
        if !(data).is_null() {
            {
                let mut __tmp_0 = { (data as *mut ::libc::c_void) };
                let mut __tmp_1 = {
                    ((*this).buffer_.offset(((*this).offset_) as isize) as *const ::libc::c_void)
                };
                if (n_bytes) != 0 {
                    ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (n_bytes))
                }
                (__tmp_0)
            };
        }
        (*this).offset_ = ((*this).offset_).wrapping_add(n_bytes);
        return true;
    }
    pub unsafe fn ReadU8(this: LvalueRef<Self>, mut value: *mut u8) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (1_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(1_usize)))
        {
            return false;
        }
        (*value) = (*(*this).buffer_.offset(((*this).offset_) as isize));
        (*this).offset_.prefix_inc();
        return true;
    }
    pub unsafe fn ReadU16(this: LvalueRef<Self>, mut value: *mut u16) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (2_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(2_usize)))
        {
            return false;
        }
        {
            let mut __tmp_2 = { (value as *mut ::libc::c_void) };
            let mut __tmp_3 =
                { ((*this).buffer_.offset(((*this).offset_) as isize) as *const ::libc::c_void) };
            if (::std::mem::size_of::<u16>()) != 0 {
                ::std::ptr::copy_nonoverlapping(
                    (__tmp_3),
                    (__tmp_2),
                    (::std::mem::size_of::<u16>()),
                )
            }
            (__tmp_2)
        };
        (*value) = u16::from_be((*value));
        (*this).offset_ = ((*this).offset_).wrapping_add(2_usize);
        return true;
    }
    pub unsafe fn ReadS16(this: LvalueRef<Self>, mut value: *mut i16) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        return woff2_Buffer::ReadU16(LvalueRef::bind(this), (value as *mut u16));
    }
    pub unsafe fn ReadU24(this: LvalueRef<Self>, mut value: *mut u32) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (3_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(3_usize)))
        {
            return false;
        }
        (*value) = (((((*(*this).buffer_.offset(((*this).offset_) as isize)) as u32) << (16))
            | (((*(*this)
                .buffer_
                .offset((((*this).offset_).wrapping_add(1_usize)) as isize))
                as u32)
                << (8)))
            | ((*(*this)
                .buffer_
                .offset((((*this).offset_).wrapping_add(2_usize)) as isize))
                as u32));
        (*this).offset_ = ((*this).offset_).wrapping_add(3_usize);
        return true;
    }
    pub unsafe fn ReadU32(this: LvalueRef<Self>, mut value: *mut u32) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (4_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(4_usize)))
        {
            return false;
        }
        {
            let mut __tmp_4 = { (value as *mut ::libc::c_void) };
            let mut __tmp_5 =
                { ((*this).buffer_.offset(((*this).offset_) as isize) as *const ::libc::c_void) };
            if (::std::mem::size_of::<u32>()) != 0 {
                ::std::ptr::copy_nonoverlapping(
                    (__tmp_5),
                    (__tmp_4),
                    (::std::mem::size_of::<u32>()),
                )
            }
            (__tmp_4)
        };
        (*value) = u32::from_be((*value));
        (*this).offset_ = ((*this).offset_).wrapping_add(4_usize);
        return true;
    }
    pub unsafe fn ReadS32(this: LvalueRef<Self>, mut value: *mut i32) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        return woff2_Buffer::ReadU32(LvalueRef::bind(this), (value as *mut u32));
    }
    pub unsafe fn ReadTag(this: LvalueRef<Self>, mut value: *mut u32) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (4_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(4_usize)))
        {
            return false;
        }
        {
            let mut __tmp_6 = { (value as *mut ::libc::c_void) };
            let mut __tmp_7 =
                { ((*this).buffer_.offset(((*this).offset_) as isize) as *const ::libc::c_void) };
            if (::std::mem::size_of::<u32>()) != 0 {
                ::std::ptr::copy_nonoverlapping(
                    (__tmp_7),
                    (__tmp_6),
                    (::std::mem::size_of::<u32>()),
                )
            }
            (__tmp_6)
        };
        (*this).offset_ = ((*this).offset_).wrapping_add(4_usize);
        return true;
    }
    pub unsafe fn ReadR64(this: LvalueRef<Self>, mut value: *mut u64) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if (((*this).length_) < (8_usize))
            || (((*this).offset_) > (((*this).length_).wrapping_sub(8_usize)))
        {
            return false;
        }
        {
            let mut __tmp_8 = { (value as *mut ::libc::c_void) };
            let mut __tmp_9 =
                { ((*this).buffer_.offset(((*this).offset_) as isize) as *const ::libc::c_void) };
            if (::std::mem::size_of::<u64>()) != 0 {
                ::std::ptr::copy_nonoverlapping(
                    (__tmp_9),
                    (__tmp_8),
                    (::std::mem::size_of::<u64>()),
                )
            }
            (__tmp_8)
        };
        (*this).offset_ = ((*this).offset_).wrapping_add(8_usize);
        return true;
    }
    pub unsafe fn buffer(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = (this.as_ptr() as *const woff2_Buffer);
        return (*this).buffer_;
    }
    pub unsafe fn offset(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const woff2_Buffer);
        return (*this).offset_;
    }
    pub unsafe fn length(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const woff2_Buffer);
        return (*this).length_;
    }
    pub unsafe fn set_offset(this: LvalueRef<Self>, mut newoffset: usize) -> bool {
        let this = (this.as_ptr() as *mut woff2_Buffer);
        if ((newoffset) > ((*this).length_)) {
            return false;
        }
        (*this).offset_ = newoffset;
        return true;
    }
}
pub unsafe fn Size255UShort_9(mut value: u16) -> usize {
    let mut result: usize = 3_usize;
    if ((value as i32) < (253)) {
        result = 1_usize;
    } else if ((value as i32) < (762)) {
        result = 2_usize;
    } else {
        result = 3_usize;
    }
    return result;
}
pub unsafe fn Write255UShort_10(mut out: *mut CxxVector<u8>, mut value: i32) {
    if ((value) < (253)) {
        CxxVector::push_back_rvalue((out).bind_lvalue(), (&mut (value as u8)).bind_rvalue());
    } else if ((value) < (506)) {
        CxxVector::push_back_rvalue((out).bind_lvalue(), (&mut (255_u8)).bind_rvalue());
        CxxVector::push_back_rvalue(
            (out).bind_lvalue(),
            (&mut (((value) - (253)) as u8)).bind_rvalue(),
        );
    } else if ((value) < (762)) {
        CxxVector::push_back_rvalue((out).bind_lvalue(), (&mut (254_u8)).bind_rvalue());
        CxxVector::push_back_rvalue(
            (out).bind_lvalue(),
            (&mut (((value) - (506)) as u8)).bind_rvalue(),
        );
    } else {
        CxxVector::push_back_rvalue((out).bind_lvalue(), (&mut (253_u8)).bind_rvalue());
        CxxVector::push_back_rvalue(
            (out).bind_lvalue(),
            (&mut (((value) >> (8)) as u8)).bind_rvalue(),
        );
        CxxVector::push_back_rvalue(
            (out).bind_lvalue(),
            (&mut (((value) & (255)) as u8)).bind_rvalue(),
        );
    }
}
pub unsafe fn Store255UShort_11(mut val: i32, mut offset: *mut usize, mut dst: *mut u8) {
    object!(packed, (CxxVector<u8>), |packed| {
        DefaultConstructible::default_constructor((packed))
    });
    Write255UShort_10((&mut packed as *mut CxxVector<u8>), val);
    {
        object!(__begin1, (RandomAccessIterator<u8>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut packed).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u8>), |__end1| (__end1)
            .write(CxxVector::end((&mut packed).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut packed_byte: u8 =
                (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            (*dst.offset(((*offset).postfix_inc()) as isize)) = packed_byte;
        }
    }
}
pub unsafe fn Read255UShort_12(mut buf: *mut woff2_Buffer, mut value: *mut u32) -> bool {
    let mut code: u8 = 0_u8;
    if !(woff2_Buffer::ReadU8(LvalueRef::bind(&raw mut (*buf)), (&mut code as *mut u8))) {
        return false;
    }
    if ((code as i32) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kWordCode_13))) {
        let mut result: u16 = 0_u16;
        if !(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut (*buf)), (&mut result as *mut u16))) {
            return false;
        }
        (*value) = (result as u32);
        return true;
    } else if ((code as i32)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kOneMoreByteCode1_15)))
    {
        let mut result: u8 = 0_u8;
        if !(woff2_Buffer::ReadU8(LvalueRef::bind(&raw mut (*buf)), (&mut result as *mut u8))) {
            return false;
        }
        (*value) = (((result as i32)
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut kLowestUCode_16)))
            as u32);
        return true;
    } else if ((code as i32)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kOneMoreByteCode2_14)))
    {
        let mut result: u8 = 0_u8;
        if !(woff2_Buffer::ReadU8(LvalueRef::bind(&raw mut (*buf)), (&mut result as *mut u8))) {
            return false;
        }
        (*value) = (((result as i32)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut kLowestUCode_16)) * (2)))
            as u32);
        return true;
    } else {
        (*value) = (code as u32);
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn ReadBase128_17(mut buf: *mut woff2_Buffer, mut value: *mut u32) -> bool {
    let mut result: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (5_usize)) {
            'for_body: {
                let mut code: u8 = 0_u8;
                if !(woff2_Buffer::ReadU8(LvalueRef::bind(&raw mut (*buf)), (&mut code as *mut u8)))
                {
                    return false;
                }
                if ((i) == (0_usize)) && ((code as i32) == (128)) {
                    return false;
                }
                if (((result) & (4261412864_u32)) != 0) {
                    return false;
                }
                result = (((result) << (7)) | (((code as i32) & (127)) as u32));
                if (((code as i32) & (128)) == (0)) {
                    (*value) = result;
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
pub unsafe fn Base128Size_18(mut n: usize) -> usize {
    let mut size: usize = 1_usize;
    'loop_: while ((n) >= (128_usize)) {
        'for_body: {
            size.prefix_inc();
        }
        n >>= 7;
    }
    return size;
}
pub unsafe fn StoreBase128_19(mut len: usize, mut offset: *mut usize, mut dst: *mut u8) {
    let mut size: usize = Base128Size_18(len);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (size)) {
            'for_body: {
                let mut b: i32 = ((((len)
                    >> ((7_usize).wrapping_mul((((size).wrapping_sub(i)).wrapping_sub(1_usize)))))
                    & (127_usize)) as i32);
                if ((i) < ((size).wrapping_sub(1_usize))) {
                    b |= 128;
                }
                (*dst.offset(((*offset).postfix_inc()) as isize)) = (b as u8);
            }
            i.prefix_inc();
        }
    }
}
static mut kWordCode_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 253 });
static mut kOneMoreByteCode2_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 254 });
static mut kOneMoreByteCode1_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 255 });
static mut kLowestUCode_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 253 });
pub static mut kWoff2Signature_20: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 2001684018_u32 });
pub static mut kWoff2FlagsTransform_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (8)) as u32) });
pub static mut kTtcFontFlavor_22: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1953784678_u32 });
pub static mut kSfntHeaderSize_23: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 12_usize });
pub static mut kSfntEntrySize_24: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 16_usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct woff2_Point {
    pub x: i32,
    pub y: i32,
    pub on_curve: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct woff2_Table {
    pub tag: u32,
    pub flags: u32,
    pub src_offset: u32,
    pub src_length: u32,
    pub transform_length: u32,
    pub dst_offset: u32,
    pub dst_length: u32,
    pub dst_data: *const u8,
}
impl woff2_Table {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<woff2_Table>>,
    ) -> bool {
        let this = (this.as_ptr() as *const woff2_Table);
        let other = (other.as_ptr() as *const woff2_Table);
        return (((*this).tag) < ((*other).tag));
    }
}
operators!(
    woff2_Table,
    is_less = |__lhs, __rhs| {
        woff2_Table::operator_lt(LvalueRef::bind(&raw const (*__lhs)), LvalueRef::bind(__rhs))
    },
);
pub unsafe fn Log2Floor_25(mut n: u32) -> i32 {
    return if ((n) == (0_u32)) {
        -1_i32
    } else {
        ((31) ^ ((n).leading_zeros() as i32))
    };
}
pub unsafe fn ComputeULongSum_26(mut buf: *const u8, mut size: usize) -> u32 {
    let mut checksum: u32 = 0_u32;
    let mut aligned_size: usize = ((size) & (!3 as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (aligned_size)) {
            'for_body: {
                checksum = (checksum).wrapping_add(
                    (((((((*buf.offset((i) as isize)) as i32) << (24))
                        | (((*buf.offset(((i).wrapping_add(1_usize)) as isize)) as i32) << (16)))
                        | (((*buf.offset(((i).wrapping_add(2_usize)) as isize)) as i32) << (8)))
                        | ((*buf.offset(((i).wrapping_add(3_usize)) as isize)) as i32))
                        as u32),
                );
            }
            i = (i).wrapping_add(4_usize);
        }
    }
    if ((size) != (aligned_size)) {
        let mut v: u32 = 0_u32;
        {
            let mut i: usize = aligned_size;
            'loop_: while ((i) < (size)) {
                'for_body: {
                    v |= ((((*buf.offset((i) as isize)) as i32)
                        << ((24_usize).wrapping_sub((8_usize).wrapping_mul(((i) & (3_usize))))))
                        as u32);
                }
                i.prefix_inc();
            }
        }
        checksum = (checksum).wrapping_add(v);
    }
    return checksum;
}
pub unsafe fn CollectionHeaderSize_27(mut header_version: u32, mut num_fonts: u32) -> usize {
    let mut size: usize = 0_usize;
    if ((header_version) == (131072_u32)) {
        size = (size).wrapping_add(12_usize);
    }
    if ((header_version) == (65536_u32)) || ((header_version) == (131072_u32)) {
        size = (size)
            .wrapping_add((((12_u32).wrapping_add((4_u32).wrapping_mul(num_fonts))) as usize));
    }
    return size;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct woff2_Font_Table {
    pub tag: u32,
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
    pub data: *const u8,
    pub buffer: CxxVector<u8>,
    pub reuse_of: *mut woff2_Font_Table,
    pub flag_byte: u8,
}
impl woff2_Font_Table {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).tag).write(0_u32);
        (&raw mut (*this).checksum).write(0_u32);
        (&raw mut (*this).offset).write(0_u32);
        (&raw mut (*this).length).write(0_u32);
        (&raw mut (*this).data).write(std::ptr::null());
        DefaultConstructible::default_constructor((&raw mut (*this).buffer));
        (&raw mut (*this).reuse_of).write(std::ptr::null_mut());
        (&raw mut (*this).flag_byte).write(0_u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct woff2_Font {
    pub flavor: u32,
    pub num_tables: u16,
    pub tables: Map<u32, (u32, woff2_Font_Table)>,
}
impl woff2_Font {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).flavor).write(0_u32);
        (&raw mut (*this).num_tables).write(0_u16);
        (&raw mut (*this).tables).write(Map::new());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct woff2_FontCollection {
    pub flavor: u32,
    pub header_version: u32,
    pub tables: Map<u32, (u32, *mut woff2_Font_Table)>,
    pub fonts: CxxVector<woff2_Font>,
}
impl woff2_FontCollection {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).flavor).write(0_u32);
        (&raw mut (*this).header_version).write(0_u32);
        (&raw mut (*this).tables).write(Map::new());
        DefaultConstructible::default_constructor((&raw mut (*this).fonts));
    }
}
pub unsafe fn StoreU32_28(mut dst: *mut u8, mut offset: usize, mut x: u32) -> usize {
    (*dst.offset((offset) as isize)) = (((x) >> (24)) as u8);
    (*dst.offset(((offset).wrapping_add(1_usize)) as isize)) = (((x) >> (16)) as u8);
    (*dst.offset(((offset).wrapping_add(2_usize)) as isize)) = (((x) >> (8)) as u8);
    (*dst.offset(((offset).wrapping_add(3_usize)) as isize)) = (x as u8);
    return (offset).wrapping_add(4_usize);
}
pub unsafe fn Store16_29(mut dst: *mut u8, mut offset: usize, mut x: i32) -> usize {
    (*dst.offset((offset) as isize)) = (((x) >> (8)) as u8);
    (*dst.offset(((offset).wrapping_add(1_usize)) as isize)) = (x as u8);
    return (offset).wrapping_add(2_usize);
}
pub unsafe fn StoreU32_30(mut val: u32, mut offset: *mut usize, mut dst: *mut u8) {
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (24)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (16)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (8)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (val as u8);
}
pub unsafe fn Store16_31(mut val: i32, mut offset: *mut usize, mut dst: *mut u8) {
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (8)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (val as u8);
}
pub unsafe fn StoreBytes_32(
    mut data: *const u8,
    mut len: usize,
    mut offset: *mut usize,
    mut dst: *mut u8,
) {
    {
        let mut __tmp_0 =
            { ((&mut (*dst.offset((*offset) as isize)) as *mut u8) as *mut ::libc::c_void) };
        let mut __tmp_1 = { (data as *const ::libc::c_void) };
        if (len) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (len))
        }
        (__tmp_0)
    };
    (*offset) = (*offset).wrapping_add(len);
}
impl woff2_Font {
    pub unsafe fn FindTable_2(this: LvalueRef<Self>, mut tag: u32) -> *mut woff2_Font_Table {
        let this = (this.as_ptr() as *mut woff2_Font);
        object!(it, (BidirectionalIterator<(u32, woff2_Font_Table)>), |it| {
            (it).write(((*this).tables).find(&(tag)))
        });
        return if {
            temporary!(__tmp_2: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(__tmp_2, (&raw mut __tmp_2).write(((*this).tables).end())))
                    .bind_lvalue_const(),
            )
        } {
            std::ptr::null_mut()
        } else {
            (&mut (*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
                as *mut woff2_Font_Table)
        };
    }
}
impl woff2_Font {
    pub unsafe fn FindTable_3(
        this: LvalueRef<Const<Self>>,
        mut tag: u32,
    ) -> *const woff2_Font_Table {
        let this = (this.as_ptr() as *const woff2_Font);
        object!(it, (BidirectionalIterator<(u32, woff2_Font_Table)>), |it| {
            (it).write(((*this).tables).find(&(tag)))
        });
        return if {
            temporary!(__tmp_3: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
            Cpp17EqualityComparable::is_equal(
                (&mut it).bind_lvalue_const(),
                (temporary!(__tmp_3, (&raw mut __tmp_3).write(((*this).tables).end())))
                    .bind_lvalue_const(),
            )
        } {
            std::ptr::null()
        } else {
            (&(*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).1
                as *const woff2_Font_Table)
        };
    }
}
impl woff2_Font {
    pub unsafe fn OutputOrderedTags(this: LvalueRef<Const<Self>>, __return: *mut CxxVector<u32>) {
        let this = (this.as_ptr() as *const woff2_Font);
        object!(output_order, (CxxVector<u32>), |output_order| {
            DefaultConstructible::default_constructor((output_order))
        });
        {
            object!(
                __begin1,
                (BidirectionalIterator<(u32, woff2_Font_Table)>),
                |__begin1| (__begin1).write(((*this).tables).begin())
            );
            object!(
                __end1,
                (BidirectionalIterator<(u32, woff2_Font_Table)>),
                |__end1| (__end1).write(((*this).tables).end())
            );
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let i: *const (u32, woff2_Font_Table) =
                    &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
                let table: *const woff2_Font_Table = &(*i).1;
                if ((((*table).tag) & (2155905152_u32)) != 0) {
                    continue 'loop_;
                }
                CxxVector::push_back(
                    (&mut output_order).bind_lvalue(),
                    (&(*table).tag).bind_lvalue_const(),
                );
            }
        }
        object!(glyf_loc, (RandomAccessIterator<u32>), |glyf_loc| {
            temporary!(__tmp_4: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            temporary!(__tmp_5: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            {
                let __it = (temporary!(
                    __tmp_4,
                    (&raw mut __tmp_4).write(CxxVector::begin((&mut output_order).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_5,
                    (&raw mut __tmp_5).write(CxxVector::end((&mut output_order).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)))
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((glyf_loc), __it.bind_rvalue());
            }
        });
        object!(loca_loc, (RandomAccessIterator<u32>), |loca_loc| {
            temporary!(__tmp_6: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            {
                let __it = (temporary!(
                    __tmp_6,
                    (&raw mut __tmp_6).write(CxxVector::begin((&mut output_order).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_7,
                    (&raw mut __tmp_7).write(CxxVector::end((&mut output_order).bind_lvalue()))
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const())
                        .as_ptr()
                        .bind_lvalue_const(),
                    (&(*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                MoveConstructible::move_constructor((loca_loc), __it.bind_rvalue());
            }
        });
        if {
            temporary!(__tmp_8: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
            (NotEqualComparable::is_not_equal(
                (&mut glyf_loc).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (&raw mut __tmp_8).write(CxxVector::end((&mut output_order).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            )) && (NotEqualComparable::is_not_equal(
                (&mut loca_loc).bind_lvalue_const(),
                (temporary!(
                    __tmp_9,
                    (&raw mut __tmp_9).write(CxxVector::end((&mut output_order).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            ))
        } {
            {
                temporary!(__tmp_10: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<u32> = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::erase(
                        (&mut output_order).bind_lvalue(),
                        (temporary!(
                            __tmp_10,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_10),
                                (&mut loca_loc).bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                    ));
                }
            };
            {
                temporary!(__tmp_14: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                temporary!(__tmp_15: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                temporary!(__tmp_13: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                temporary!(__tmp_12: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                temporary!(__tmp_11: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<u32> = ZeroInitialization::zero_init();
                    (&raw mut __v).write(CxxVector::insert(
                        (&mut output_order).bind_lvalue(),
                        (temporary!(
                            __tmp_11,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_11),
                                (temporary!(
                                    __tmp_12,
                                    Addition::addition(
                                        (&raw mut __tmp_12),
                                        (temporary!(__tmp_13, {
                                            let __it = (temporary!(
                                                __tmp_14,
                                                (&raw mut __tmp_14).write(CxxVector::begin(
                                                    (&mut output_order).bind_lvalue()
                                                ))
                                            ))
                                            .bind_parameter_object()
                                            .as_ptr();
                                            let __last = (temporary!(
                                                __tmp_15,
                                                (&raw mut __tmp_15).write(CxxVector::end(
                                                    (&mut output_order).bind_lvalue()
                                                ))
                                            ))
                                            .bind_parameter_object()
                                            .as_ptr();
                                            while NotEqualComparable::is_not_equal(
                                                __it.bind_lvalue_const(),
                                                __last.bind_lvalue_const(),
                                            ) && !Cpp17EqualityComparable::is_equal(
                                                Indirection::indirection(__it.bind_lvalue_const())
                                                    .as_ptr()
                                                    .bind_lvalue_const(),
                                                (&(*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kGlyfTableTag_0,
                                                )))
                                                    .bind_lvalue_const(),
                                            ) {
                                                PrefixIncrement::prefix_increment(
                                                    __it.bind_lvalue(),
                                                );
                                            }
                                            MoveConstructible::move_constructor(
                                                (&raw mut __tmp_13),
                                                __it.bind_rvalue(),
                                            );
                                        }))
                                        .bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                        (&(*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                            .bind_lvalue_const(),
                    ));
                }
            };
        }
        MoveConstructible::move_constructor((__return), (&mut output_order).bind_rvalue());
        return;
    }
}
pub unsafe fn ReadTrueTypeFont_33(
    mut file: *mut woff2_Buffer,
    mut data: *const u8,
    mut len: usize,
    mut font: *mut woff2_Font,
) -> bool {
    if (!(woff2_Buffer::ReadU16(
        LvalueRef::bind(&raw mut (*file)),
        (&mut (*font).num_tables as *mut u16),
    ))) || (!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut (*file)), 6_usize)))
    {
        return false;
    }
    let mut intervals: Map<u32, (u32, u32)> = Map::new();
    let _dtor_intervals = std::mem::DropGuard::new(&raw mut intervals, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < ((*font).num_tables as i32)) {
            'for_body: {
                object!(table, woff2_Font_Table::constructor_1());
                table.flag_byte = 0_u8;
                table.reuse_of = std::ptr::null_mut();
                if (((!(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut table.tag as *mut u32),
                ))) || (!(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut table.checksum as *mut u32),
                )))) || (!(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut table.offset as *mut u32),
                )))) || (!(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut table.length as *mut u32),
                ))) {
                    return false;
                }
                if ((((table.offset) & (3_u32)) != (0_u32)) || ((table.length as usize) > (len)))
                    || (((len).wrapping_sub((table.length as usize))) < (table.offset as usize))
                {
                    return false;
                }
                (*(intervals).subscript(&(table.offset), || 0_u32)) = table.length;
                table.data = data.offset((table.offset) as isize);
                if {
                    temporary!(__tmp_16: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
                    temporary!(__tmp_17: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
                    NotEqualComparable::is_not_equal(
                        (temporary!(
                            __tmp_16,
                            (&raw mut __tmp_16).write(((*font).tables).find(&(table.tag)))
                        ))
                        .bind_lvalue_const(),
                        (temporary!(__tmp_17, (&raw mut __tmp_17).write(((*font).tables).end())))
                            .bind_lvalue_const(),
                    )
                } {
                    return false;
                }
                ({
                    let _arg0: *const woff2_Font_Table = &table;
                    assign!(
                        (*((*font).tables).subscript(&(table.tag), || {
                            <woff2_Font_Table>::default_constructed()
                        })) = *_arg0
                    )
                });
            }
            i.prefix_inc();
        }
    }
    let mut last_offset: u32 = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64))))
        as u32);
    {
        object!(__begin1, (BidirectionalIterator<(u32, u32)>), |__begin1| {
            (__begin1).write((intervals).begin())
        });
        object!(__end1, (BidirectionalIterator<(u32, u32)>), |__end1| {
            (__end1).write((intervals).end())
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *const (u32, u32) =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if (((*i).0) < (last_offset)) || ((((*i).0).wrapping_add((*i).1)) < ((*i).0)) {
                return false;
            }
            last_offset = ((*i).0).wrapping_add((*i).1);
        }
    }
    let mut head_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    ))
    .cast_const();
    if (!((head_table).is_null())) && (((*head_table).length) < (52_u32)) {
        return false;
    }
    return true;
}
pub unsafe fn ReadCollectionFont_34(
    mut file: *mut woff2_Buffer,
    mut data: *const u8,
    mut len: usize,
    mut font: *mut woff2_Font,
    mut all_tables: *mut Map<u32, (u32, *mut woff2_Font_Table)>,
) -> bool {
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut (*file)),
        (&mut (*font).flavor as *mut u32),
    )) {
        return false;
    }
    if !(ReadTrueTypeFont_33(file, data, len, font)) {
        return false;
    }
    {
        object!(
            __begin1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin1| (__begin1).write(((*font).tables).begin())
        );
        object!(
            __end1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end1| (__end1).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *mut (u32, woff2_Font_Table) =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            let table: *mut woff2_Font_Table = &mut (*entry).1;
            if {
                temporary!(__tmp_18: BidirectionalIterator<(u32, *mut woff2_Font_Table)> = ZeroInitialization::zero_init());
                temporary!(__tmp_19: BidirectionalIterator<(u32, *mut woff2_Font_Table)> = ZeroInitialization::zero_init());
                Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_18,
                        (&raw mut __tmp_18).write((*all_tables).find(&((*table).offset)))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(__tmp_19, (&raw mut __tmp_19).write((*all_tables).end())))
                        .bind_lvalue_const(),
                )
            } {
                (*(*all_tables).subscript(&((*table).offset), || std::ptr::null_mut())) =
                    woff2_Font::FindTable_2(LvalueRef::bind(&raw mut (*font)), (*table).tag);
            } else {
                (*table).reuse_of =
                    (*(*all_tables).subscript(&((*table).offset), || std::ptr::null_mut()));
                if (((*table).tag) != ((*(*table).reuse_of).tag)) {
                    return false;
                }
            }
        }
    }
    return true;
}
pub unsafe fn ReadTrueTypeCollection_35(
    mut file: *mut woff2_Buffer,
    mut data: *const u8,
    mut len: usize,
    mut font_collection: *mut woff2_FontCollection,
) -> bool {
    let mut num_fonts: u32 = 0_u32;
    if (!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut (*file)),
        (&mut (*font_collection).header_version as *mut u32),
    ))) || (!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut (*file)),
        (&mut num_fonts as *mut u32),
    ))) {
        return false;
    }
    object!(offsets, (CxxVector<u32>), |offsets| {
        DefaultConstructible::default_constructor((offsets))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_fonts as usize)) {
            'for_body: {
                let mut offset: u32 = 0_u32;
                if !(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut offset as *mut u32),
                )) {
                    return false;
                }
                CxxVector::push_back(
                    (&mut offsets).bind_lvalue(),
                    (&mut offset).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    CxxVector::resize(
        (&mut (*font_collection).fonts).bind_lvalue(),
        (CxxVector::size((&mut offsets).bind_lvalue_const())),
    );
    object!(font_it, (RandomAccessIterator<woff2_Font>), |font_it| {
        (font_it).write(CxxVector::begin(
            (&mut (*font_collection).fonts).bind_lvalue(),
        ))
    });
    let mut all_tables: Map<u32, (u32, *mut woff2_Font_Table)> = Map::new();
    let _dtor_all_tables = std::mem::DropGuard::new(&raw mut all_tables, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        object!(__begin1, (RandomAccessIterator<u32>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut offsets).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u32>), |__end1| (__end1)
            .write(CxxVector::end((&mut offsets).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let offset: u32 =
                (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if !(woff2_Buffer::set_offset(LvalueRef::bind(&raw mut (*file)), (offset as usize))) {
                return false;
            }
            let font: *mut woff2_Font = {
                temporary!(__tmp_20: RandomAccessIterator<woff2_Font> = ZeroInitialization::zero_init());
                &mut (*Indirection::indirection(
                    (temporary!(
                        __tmp_20,
                        PostfixIncrement::postfix_increment(
                            (&raw mut __tmp_20),
                            (&mut font_it).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const(),
                )
                .as_ptr())
            };
            if !(ReadCollectionFont_34(
                file,
                data,
                len,
                (font),
                (&mut all_tables as *mut Map<u32, (u32, *mut woff2_Font_Table)>),
            )) {
                return false;
            }
        }
    }
    return true;
}
pub unsafe fn ReadFont_36(mut data: *const u8, mut len: usize, mut font: *mut woff2_Font) -> bool {
    object!(file, woff2_Buffer::constructor_1(data, len));
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut (*font).flavor as *mut u32),
    )) {
        return false;
    }
    if (((*font).flavor) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22))) {
        return false;
    }
    return ReadTrueTypeFont_33((&mut file as *mut woff2_Buffer), data, len, font);
}
pub unsafe fn ReadFontCollection_37(
    mut data: *const u8,
    mut len: usize,
    mut font_collection: *mut woff2_FontCollection,
) -> bool {
    object!(file, woff2_Buffer::constructor_1(data, len));
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut (*font_collection).flavor as *mut u32),
    )) {
        return false;
    }
    if (((*font_collection).flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        CxxVector::resize((&mut (*font_collection).fonts).bind_lvalue(), (1_usize));
        let font: *mut woff2_Font =
            &mut (*CxxVector::element((&mut (*font_collection).fonts).bind_lvalue(), (0_usize)));
        (*font).flavor = (*font_collection).flavor;
        return ReadTrueTypeFont_33((&mut file as *mut woff2_Buffer), data, len, (font));
    }
    return ReadTrueTypeCollection_35((&mut file as *mut woff2_Buffer), data, len, font_collection);
}
pub unsafe fn FontFileSize_38(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut max_offset: usize = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64))))
        as usize);
    {
        object!(
            __begin1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin1| (__begin1).write(((*font).tables).begin())
        );
        object!(
            __end1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end1| (__end1).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *const (u32, woff2_Font_Table) =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            let table: *const woff2_Font_Table = &(*i).1;
            let mut padding_size: usize =
                ((((4_u32).wrapping_sub((((*table).length) & (3_u32)))) & (3_u32)) as usize);
            let mut end_offset: usize = ((padding_size).wrapping_add(((*table).offset as usize)))
                .wrapping_add(((*table).length as usize));
            {
                temporary!(__tmp_21: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_22: u64 = ZeroInitialization::zero_init());
                max_offset = (({
                    temporary!(__tmp_21 = (max_offset as u64));
                    temporary!(__tmp_22 = (end_offset as u64));
                    (*{
                        let __a: *const _ = (&mut __tmp_21);
                        let __b: *const _ = (&mut __tmp_22);
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                }) as usize)
            };
        }
    }
    return max_offset;
}
pub unsafe fn FontCollectionFileSize_39(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
) -> usize {
    let font_collection = (font_collection.as_ptr() as *const woff2_FontCollection);
    let mut max_offset: usize = 0_usize;
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin_const(
                (&(*font_collection).fonts).bind_lvalue_const(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end_const(
                (&(*font_collection).fonts).bind_lvalue_const(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *const woff2_Font =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            {
                temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
                max_offset = (({
                    temporary!(__tmp_25 = (max_offset as u64));
                    (*match ((temporary!(
                        __tmp_24 = (FontFileSize_38(LvalueRef::bind(font),) as u64)
                    ) as *const u64),)
                    {
                        (__tmp_23,) => {
                            let __a: *const _ = (&mut __tmp_25);
                            let __b: *const _ = (__tmp_23);
                            if LessThanComparable::is_less(
                                __a.bind_lvalue_const(),
                                __b.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        }
                    })
                }) as usize)
            };
        }
    }
    return max_offset;
}
pub unsafe fn WriteFont_40(
    font: LvalueRef<Const<woff2_Font>>,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut offset: usize = 0_usize;
    return WriteFont_41(
        LvalueRef::bind(font),
        (&mut offset as *mut usize),
        dst,
        dst_size,
    );
}
pub unsafe fn WriteTableRecord_42(
    mut table: *const woff2_Font_Table,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    if ((dst_size)
        < ((*offset)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntEntrySize_24)))))
    {
        return false;
    }
    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
        table = ((*table).reuse_of).cast_const();
    }
    StoreU32_30((*table).tag, offset, dst);
    StoreU32_30((*table).checksum, offset, dst);
    StoreU32_30((*table).offset, offset, dst);
    StoreU32_30((*table).length, offset, dst);
    return true;
}
pub unsafe fn WriteTable_43(
    table: LvalueRef<Const<woff2_Font_Table>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let table = (table.as_ptr() as *const woff2_Font_Table);
    if !(WriteTableRecord_42((table), offset, dst, dst_size)) {
        return false;
    }
    if !(woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table)))) {
        if ((((*table).offset).wrapping_add((*table).length)) < ((*table).offset))
            || ((dst_size) < ((((*table).offset).wrapping_add((*table).length)) as usize))
        {
            return false;
        }
        {
            let mut __tmp_26 = { (dst.offset(((*table).offset) as isize) as *mut ::libc::c_void) };
            let mut __tmp_27 = { ((*table).data as *const ::libc::c_void) };
            let mut __tmp_28 = { ((*table).length as usize) };
            if (__tmp_28) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_27), (__tmp_26), (__tmp_28))
            }
            (__tmp_26)
        };
        let mut padding_size: usize =
            ((((4_u32).wrapping_sub((((*table).length) & (3_u32)))) & (3_u32)) as usize);
        if ((((((*table).offset).wrapping_add((*table).length)) as usize)
            .wrapping_add(padding_size))
            < (padding_size))
            || ((dst_size)
                < (((((*table).offset).wrapping_add((*table).length)) as usize)
                    .wrapping_add(padding_size)))
        {
            return false;
        }
        {
            let mut __tmp_29 = {
                (dst.offset(((*table).offset) as isize)
                    .offset(((*table).length) as isize) as *mut ::libc::c_void)
            };
            let byte_0 = (__tmp_29) as *mut u8;
            for offset in 0..(padding_size) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_29)
        };
    }
    return true;
}
pub unsafe fn WriteFont_41(
    font: LvalueRef<Const<woff2_Font>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let font = (font.as_ptr() as *const woff2_Font);
    if ((dst_size as u64)
        < ((12_u64 as u64).wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64)))))
    {
        return false;
    }
    StoreU32_30((*font).flavor, offset, dst);
    Store16_31(((*font).num_tables as i32), offset, dst);
    let mut max_pow2: u16 = (if ((*font).num_tables != 0) {
        Log2Floor_25(((*font).num_tables as u32))
    } else {
        0
    } as u16);
    let mut search_range: u16 = (if (max_pow2 != 0) {
        ((1) << ((max_pow2 as i32) + (4)))
    } else {
        0
    } as u16);
    let mut range_shift: u16 =
        (((((*font).num_tables as i32) << (4)) - (search_range as i32)) as u16);
    Store16_31((search_range as i32), offset, dst);
    Store16_31((max_pow2 as i32), offset, dst);
    Store16_31((range_shift as i32), offset, dst);
    {
        object!(
            __begin1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin1| (__begin1).write(((*font).tables).begin())
        );
        object!(
            __end1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end1| (__end1).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *const (u32, woff2_Font_Table) =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if !(WriteTable_43(LvalueRef::bind(&(*i).1), offset, dst, dst_size)) {
                return false;
            }
        }
    }
    return true;
}
pub unsafe fn WriteFontCollection_44(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let font_collection = (font_collection.as_ptr() as *const woff2_FontCollection);
    let mut offset: usize = 0_usize;
    if (((*font_collection).flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        return WriteFont_41(
            LvalueRef::bind(
                &(*CxxVector::element_const(
                    (&(*font_collection).fonts).bind_lvalue_const(),
                    (0_usize),
                )),
            ),
            (&mut offset as *mut usize),
            dst,
            dst_size,
        );
    }
    StoreU32_30(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)),
        (&mut offset as *mut usize),
        dst,
    );
    StoreU32_30(
        (*font_collection).header_version,
        (&mut offset as *mut usize),
        dst,
    );
    StoreU32_30(
        ((CxxVector::size((&(*font_collection).fonts).bind_lvalue_const())) as u32),
        (&mut offset as *mut usize),
        dst,
    );
    let mut offset_table: usize = offset;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*font_collection).fonts).bind_lvalue_const()))) {
            'for_body: {
                StoreU32_30(0_u32, (&mut offset as *mut usize), dst);
            }
            i.postfix_inc();
        }
    }
    if (((*font_collection).header_version) == (131072_u32)) {
        StoreU32_30(0_u32, (&mut offset as *mut usize), dst);
        StoreU32_30(0_u32, (&mut offset as *mut usize), dst);
        StoreU32_30(0_u32, (&mut offset as *mut usize), dst);
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*font_collection).fonts).bind_lvalue_const()))) {
            'for_body: {
                let font: *const woff2_Font = &(*CxxVector::element_const(
                    (&(*font_collection).fonts).bind_lvalue_const(),
                    (i),
                ));
                StoreU32_30((offset as u32), (&mut offset_table as *mut usize), dst);
                if !(WriteFont_41(
                    LvalueRef::bind(font),
                    (&mut offset as *mut usize),
                    dst,
                    dst_size,
                )) {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn NumGlyphs_45(font: LvalueRef<Const<woff2_Font>>) -> i32 {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut head_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    let mut loca_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    );
    if (((head_table).is_null()) || ((loca_table).is_null())) || (((*head_table).length) < (52_u32))
    {
        return 0;
    }
    let mut index_fmt: i32 = IndexFormat_46(LvalueRef::bind(font));
    let mut loca_record_size: i32 = (if ((index_fmt) == (0)) { 2 } else { 4 });
    if (((*loca_table).length) < (loca_record_size as u32)) {
        return 0;
    }
    return (((((*loca_table).length).wrapping_div((loca_record_size as u32))).wrapping_sub(1_u32))
        as i32);
}
pub unsafe fn IndexFormat_46(font: LvalueRef<Const<woff2_Font>>) -> i32 {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut head_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    if (head_table).is_null() {
        return 0;
    }
    return ((*(*head_table).data.offset((51) as isize)) as i32);
}
impl woff2_Font_Table {
    pub unsafe fn IsReused(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const woff2_Font_Table);
        return !(((*this).reuse_of).is_null());
    }
}
pub unsafe fn GetGlyphData_47(
    font: LvalueRef<Const<woff2_Font>>,
    mut glyph_index: i32,
    mut glyph_data: *mut *const u8,
    mut glyph_size: *mut usize,
) -> bool {
    let font = (font.as_ptr() as *const woff2_Font);
    if ((glyph_index) < (0)) {
        return false;
    }
    let mut head_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    let mut loca_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    );
    let mut glyf_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
        LvalueRef::bind(&raw const (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    );
    if ((((head_table).is_null()) || ((loca_table).is_null())) || ((glyf_table).is_null()))
        || (((*head_table).length) < (52_u32))
    {
        return false;
    }
    let mut index_fmt: i32 = IndexFormat_46(LvalueRef::bind(font));
    object!(
        loca_buf,
        woff2_Buffer::constructor_1((*loca_table).data, ((*loca_table).length as usize))
    );
    if ((index_fmt) == (0)) {
        let mut offset1: u16 = 0_u16;
        let mut offset2: u16 = 0_u16;
        if ((((!(woff2_Buffer::Skip(
            LvalueRef::bind(&raw mut loca_buf),
            (((2) * (glyph_index)) as usize),
        ))) || (!(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut loca_buf),
            (&mut offset1 as *mut u16),
        )))) || (!(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut loca_buf),
            (&mut offset2 as *mut u16),
        )))) || ((offset2 as i32) < (offset1 as i32)))
            || ((((2) * (offset2 as i32)) as u32) > ((*glyf_table).length))
        {
            return false;
        }
        (*glyph_data) = (*glyf_table).data.offset(((2) * (offset1 as i32)) as isize);
        (*glyph_size) = (((2) * ((offset2 as i32) - (offset1 as i32))) as usize);
    } else {
        let mut offset1: u32 = 0_u32;
        let mut offset2: u32 = 0_u32;
        if ((((!(woff2_Buffer::Skip(
            LvalueRef::bind(&raw mut loca_buf),
            (((4) * (glyph_index)) as usize),
        ))) || (!(woff2_Buffer::ReadU32(
            LvalueRef::bind(&raw mut loca_buf),
            (&mut offset1 as *mut u32),
        )))) || (!(woff2_Buffer::ReadU32(
            LvalueRef::bind(&raw mut loca_buf),
            (&mut offset2 as *mut u32),
        )))) || ((offset2) < (offset1)))
            || ((offset2) > ((*glyf_table).length))
        {
            return false;
        }
        (*glyph_data) = (*glyf_table).data.offset((offset1) as isize);
        (*glyph_size) = (((offset2).wrapping_sub(offset1)) as usize);
    }
    return true;
}
pub unsafe fn RemoveDigitalSignature_48(mut font: *mut woff2_Font) -> bool {
    object!(it, (BidirectionalIterator<(u32, woff2_Font_Table)>), |it| {
        (it).write(
            ((*font).tables)
                .find(&(*std::cell::LazyCell::force_mut(&mut *&raw mut kDsigTableTag_3))),
        )
    });
    if {
        temporary!(__tmp_30: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (temporary!(__tmp_30, (&raw mut __tmp_30).write(((*font).tables).end())))
                .bind_lvalue_const(),
        )
    } {
        {
            temporary!(__tmp_31: BidirectionalIterator<(u32, woff2_Font_Table)> = ZeroInitialization::zero_init());
            {
                let mut __v: BidirectionalIterator<(u32, woff2_Font_Table)> =
                    ZeroInitialization::zero_init();
                (&raw mut __v).write(
                    ((*font).tables).erase(
                        &*(temporary!(
                            __tmp_31,
                            CopyConstructible::copy_constructor(
                                (&raw mut __tmp_31),
                                (&mut it).bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object()
                        .as_ptr(),
                    ),
                );
            }
        };
        (*font).num_tables = ((((*font).tables).len()) as u16);
    }
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct woff2_Glyph_Point {
    pub x: i32,
    pub y: i32,
    pub on_curve: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct woff2_Glyph {
    pub x_min: i16,
    pub x_max: i16,
    pub y_min: i16,
    pub y_max: i16,
    pub instructions_size: u16,
    pub instructions_data: *const u8,
    pub overlap_simple_flag_set: bool,
    pub contours: CxxVector<CxxVector<woff2_Glyph_Point>>,
    pub composite_data: *const u8,
    pub composite_data_size: u32,
    pub have_instructions: bool,
}
impl woff2_Glyph {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x_min).write(0_i16);
        (&raw mut (*this).x_max).write(0_i16);
        (&raw mut (*this).y_min).write(0_i16);
        (&raw mut (*this).y_max).write(0_i16);
        (&raw mut (*this).instructions_size).write(0_u16);
        (&raw mut (*this).instructions_data).write(std::ptr::null());
        (&raw mut (*this).overlap_simple_flag_set).write(false);
        DefaultConstructible::default_constructor((&raw mut (*this).contours));
        (&raw mut (*this).composite_data).write(std::ptr::null());
        (&raw mut (*this).composite_data_size).write(0_u32);
        (&raw mut (*this).have_instructions).write(false);
    }
}
pub static mut kFLAG_ONCURVE_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut kFLAG_XSHORT_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) });
pub static mut kFLAG_YSHORT_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) });
pub static mut kFLAG_REPEAT_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (3)) });
pub static mut kFLAG_XREPEATSIGN_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (4)) });
pub static mut kFLAG_YREPEATSIGN_54: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (5)) });
pub static mut kFLAG_OVERLAP_SIMPLE_55: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) });
pub static mut kFLAG_ARG_1_AND_2_ARE_WORDS_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub static mut kFLAG_WE_HAVE_A_SCALE_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (3)) });
pub static mut kFLAG_MORE_COMPONENTS_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (5)) });
pub static mut kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) });
pub static mut kFLAG_WE_HAVE_A_TWO_BY_TWO_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (7)) });
pub static mut kFLAG_WE_HAVE_INSTRUCTIONS_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) });
pub unsafe fn ReadCompositeGlyphData_62(
    mut buffer: *mut woff2_Buffer,
    mut glyph: *mut woff2_Glyph,
) -> bool {
    (*glyph).have_instructions = false;
    (*glyph).composite_data = woff2_Buffer::buffer(LvalueRef::bind(
        &raw const (*(buffer).cast_const()),
    ))
    .offset((woff2_Buffer::offset(LvalueRef::bind(&raw const (*(buffer).cast_const())))) as isize);
    let mut start_offset: usize =
        woff2_Buffer::offset(LvalueRef::bind(&raw const (*(buffer).cast_const())));
    let mut flags: u16 =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_MORE_COMPONENTS_58)) as u16);
    'loop_: while (((flags as i32)
        & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_MORE_COMPONENTS_58)))
        != 0)
    {
        if !(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut (*buffer)),
            (&mut flags as *mut u16),
        )) {
            return false;
        }
        (*glyph).have_instructions = (((*glyph).have_instructions as i32)
            | ((((flags as i32)
                & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_WE_HAVE_INSTRUCTIONS_61)))
                != (0)) as i32))
            != 0;
        let mut arg_size: usize = 2_usize;
        if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_ARG_1_AND_2_ARE_WORDS_56)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(4_usize);
        } else {
            arg_size = (arg_size).wrapping_add(2_usize);
        }
        if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_WE_HAVE_A_SCALE_57)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(2_usize);
        } else if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(4_usize);
        } else if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_WE_HAVE_A_TWO_BY_TWO_60)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(8_usize);
        }
        if !(woff2_Buffer::Skip(LvalueRef::bind(&raw mut (*buffer)), arg_size)) {
            return false;
        }
    }
    if (((woff2_Buffer::offset(LvalueRef::bind(&raw const (*(buffer).cast_const()))))
        .wrapping_sub(start_offset))
        > ((<u32>::MAX) as usize))
    {
        return false;
    }
    (*glyph).composite_data_size =
        (((woff2_Buffer::offset(LvalueRef::bind(&raw const (*(buffer).cast_const()))))
            .wrapping_sub(start_offset)) as u32);
    return true;
}
pub unsafe fn ReadGlyph_63(
    mut data: *const u8,
    mut len: usize,
    mut glyph: *mut woff2_Glyph,
) -> bool {
    object!(buffer, woff2_Buffer::constructor_1(data, len));
    let mut num_contours: i16 = 0_i16;
    if !(woff2_Buffer::ReadS16(
        LvalueRef::bind(&raw mut buffer),
        (&mut num_contours as *mut i16),
    )) {
        return false;
    }
    if (((!(woff2_Buffer::ReadS16(
        LvalueRef::bind(&raw mut buffer),
        (&mut (*glyph).x_min as *mut i16),
    ))) || (!(woff2_Buffer::ReadS16(
        LvalueRef::bind(&raw mut buffer),
        (&mut (*glyph).y_min as *mut i16),
    )))) || (!(woff2_Buffer::ReadS16(
        LvalueRef::bind(&raw mut buffer),
        (&mut (*glyph).x_max as *mut i16),
    )))) || (!(woff2_Buffer::ReadS16(
        LvalueRef::bind(&raw mut buffer),
        (&mut (*glyph).y_max as *mut i16),
    ))) {
        return false;
    }
    if ((num_contours as i32) == (0)) {
        return true;
    }
    if ((num_contours as i32) > (0)) {
        CxxVector::resize(
            (&mut (*glyph).contours).bind_lvalue(),
            (num_contours as usize),
        );
        let mut last_point_index: u16 = 0_u16;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_contours as i32)) {
                'for_body: {
                    let mut point_index: u16 = 0_u16;
                    if !(woff2_Buffer::ReadU16(
                        LvalueRef::bind(&raw mut buffer),
                        (&mut point_index as *mut u16),
                    )) {
                        return false;
                    }
                    let mut num_points: u16 = ((((point_index as i32) - (last_point_index as i32))
                        + (if ((i) == (0)) { 1 } else { 0 }))
                        as u16);
                    CxxVector::resize(
                        (&mut *CxxVector::element(
                            (&mut (*glyph).contours).bind_lvalue(),
                            (i as usize),
                        ))
                            .bind_lvalue(),
                        (num_points as usize),
                    );
                    last_point_index = point_index;
                }
                i.prefix_inc();
            }
        }
        if !(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut buffer),
            (&mut (*glyph).instructions_size as *mut u16),
        )) {
            return false;
        }
        (*glyph).instructions_data =
            data.offset((woff2_Buffer::offset(LvalueRef::bind(&raw const buffer))) as isize);
        if !(woff2_Buffer::Skip(
            LvalueRef::bind(&raw mut buffer),
            ((*glyph).instructions_size as usize),
        )) {
            return false;
        }
        object!(flags, (CxxVector<CxxVector<u8>>), |flags| {
            Constructor::constructor((flags), ((num_contours as usize),))
        });
        {
            let mut flag: u8 = 0_u8;
            let mut flag_repeat: u8 = 0_u8;
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (num_contours as i32)) {
                    'for_body: {
                        CxxVector::resize(
                            (&mut *CxxVector::element((&mut flags).bind_lvalue(), (i as usize)))
                                .bind_lvalue(),
                            (CxxVector::size(
                                (&mut *CxxVector::element(
                                    (&mut (*glyph).contours).bind_lvalue(),
                                    (i as usize),
                                ))
                                    .bind_lvalue_const(),
                            )),
                        );
                        {
                            let mut j: usize = 0_usize;
                            'loop_: while ((j)
                                < (CxxVector::size(
                                    (&mut *CxxVector::element(
                                        (&mut (*glyph).contours).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue_const(),
                                )))
                            {
                                'for_body: {
                                    if ((flag_repeat as i32) == (0)) {
                                        if !(woff2_Buffer::ReadU8(
                                            LvalueRef::bind(&raw mut buffer),
                                            (&mut flag as *mut u8),
                                        )) {
                                            return false;
                                        }
                                        if (((flag as i32)
                                            & (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kFLAG_REPEAT_52,
                                            )))
                                            != 0)
                                        {
                                            if !(woff2_Buffer::ReadU8(
                                                LvalueRef::bind(&raw mut buffer),
                                                (&mut flag_repeat as *mut u8),
                                            )) {
                                                return false;
                                            }
                                        }
                                    } else {
                                        flag_repeat.postfix_dec();
                                    }
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut flags).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    )) = flag;
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut (*glyph).contours).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    ))
                                    .on_curve = (((flag as i32)
                                        & (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kFLAG_ONCURVE_49,
                                        )))
                                        != 0);
                                }
                                j.prefix_inc();
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        if (!(CxxVector::empty((&mut flags).bind_lvalue_const())))
            && (!(CxxVector::empty(
                (&mut *CxxVector::element((&mut flags).bind_lvalue(), (0_usize)))
                    .bind_lvalue_const(),
            )))
        {
            (*glyph).overlap_simple_flag_set = ((((*CxxVector::element(
                (&mut *CxxVector::element((&mut flags).bind_lvalue(), (0_usize))).bind_lvalue(),
                (0_usize),
            )) as i32)
                & (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_OVERLAP_SIMPLE_55)))
                != 0);
        }
        let mut prev_x: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_contours as i32)) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ((j)
                            < (CxxVector::size(
                                (&mut *CxxVector::element(
                                    (&mut (*glyph).contours).bind_lvalue(),
                                    (i as usize),
                                ))
                                    .bind_lvalue_const(),
                            )))
                        {
                            'for_body: {
                                let mut flag: u8 = (*CxxVector::element(
                                    (&mut *CxxVector::element(
                                        (&mut flags).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue(),
                                    (j),
                                ));
                                if (((flag as i32)
                                    & (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kFLAG_XSHORT_50,
                                    )))
                                    != 0)
                                {
                                    let mut x_delta: u8 = 0_u8;
                                    if !(woff2_Buffer::ReadU8(
                                        LvalueRef::bind(&raw mut buffer),
                                        (&mut x_delta as *mut u8),
                                    )) {
                                        return false;
                                    }
                                    let mut sign: i32 = if (((flag as i32)
                                        & (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kFLAG_XREPEATSIGN_53,
                                        )))
                                        != 0)
                                    {
                                        1
                                    } else {
                                        -1_i32
                                    };
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut (*glyph).contours).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    ))
                                    .x = ((prev_x) + ((sign) * (x_delta as i32)));
                                } else {
                                    let mut x_delta: i16 = 0_i16;
                                    if !(((flag as i32)
                                        & (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kFLAG_XREPEATSIGN_53,
                                        )))
                                        != 0)
                                    {
                                        if !(woff2_Buffer::ReadS16(
                                            LvalueRef::bind(&raw mut buffer),
                                            (&mut x_delta as *mut i16),
                                        )) {
                                            return false;
                                        }
                                    }
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut (*glyph).contours).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    ))
                                    .x = ((prev_x) + (x_delta as i32));
                                }
                                prev_x = (*CxxVector::element(
                                    (&mut *CxxVector::element(
                                        (&mut (*glyph).contours).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue(),
                                    (j),
                                ))
                                .x;
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        let mut prev_y: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_contours as i32)) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ((j)
                            < (CxxVector::size(
                                (&mut *CxxVector::element(
                                    (&mut (*glyph).contours).bind_lvalue(),
                                    (i as usize),
                                ))
                                    .bind_lvalue_const(),
                            )))
                        {
                            'for_body: {
                                let mut flag: u8 = (*CxxVector::element(
                                    (&mut *CxxVector::element(
                                        (&mut flags).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue(),
                                    (j),
                                ));
                                if (((flag as i32)
                                    & (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kFLAG_YSHORT_51,
                                    )))
                                    != 0)
                                {
                                    let mut y_delta: u8 = 0_u8;
                                    if !(woff2_Buffer::ReadU8(
                                        LvalueRef::bind(&raw mut buffer),
                                        (&mut y_delta as *mut u8),
                                    )) {
                                        return false;
                                    }
                                    let mut sign: i32 = if (((flag as i32)
                                        & (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kFLAG_YREPEATSIGN_54,
                                        )))
                                        != 0)
                                    {
                                        1
                                    } else {
                                        -1_i32
                                    };
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut (*glyph).contours).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    ))
                                    .y = ((prev_y) + ((sign) * (y_delta as i32)));
                                } else {
                                    let mut y_delta: i16 = 0_i16;
                                    if !(((flag as i32)
                                        & (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kFLAG_YREPEATSIGN_54,
                                        )))
                                        != 0)
                                    {
                                        if !(woff2_Buffer::ReadS16(
                                            LvalueRef::bind(&raw mut buffer),
                                            (&mut y_delta as *mut i16),
                                        )) {
                                            return false;
                                        }
                                    }
                                    (*CxxVector::element(
                                        (&mut *CxxVector::element(
                                            (&mut (*glyph).contours).bind_lvalue(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue(),
                                        (j),
                                    ))
                                    .y = ((prev_y) + (y_delta as i32));
                                }
                                prev_y = (*CxxVector::element(
                                    (&mut *CxxVector::element(
                                        (&mut (*glyph).contours).bind_lvalue(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue(),
                                    (j),
                                ))
                                .y;
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
    } else if ((num_contours as i32) == (-1_i32)) {
        if !(ReadCompositeGlyphData_62((&mut buffer as *mut woff2_Buffer), glyph)) {
            return false;
        }
        if (*glyph).have_instructions {
            if !(woff2_Buffer::ReadU16(
                LvalueRef::bind(&raw mut buffer),
                (&mut (*glyph).instructions_size as *mut u16),
            )) {
                return false;
            }
            (*glyph).instructions_data =
                data.offset((woff2_Buffer::offset(LvalueRef::bind(&raw const buffer))) as isize);
            if !(woff2_Buffer::Skip(
                LvalueRef::bind(&raw mut buffer),
                ((*glyph).instructions_size as usize),
            )) {
                return false;
            }
        } else {
            (*glyph).instructions_size = 0_u16;
        }
    } else {
        return false;
    }
    return true;
}
pub unsafe fn StoreBbox_64(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
) {
    let glyph = (glyph.as_ptr() as *const woff2_Glyph);
    Store16_31(((*glyph).x_min as i32), offset, dst);
    Store16_31(((*glyph).y_min as i32), offset, dst);
    Store16_31(((*glyph).x_max as i32), offset, dst);
    Store16_31(((*glyph).y_max as i32), offset, dst);
}
pub unsafe fn StoreInstructions_65(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
) {
    let glyph = (glyph.as_ptr() as *const woff2_Glyph);
    Store16_31(((*glyph).instructions_size as i32), offset, dst);
    ({
        let _data: *const u8 = (*glyph).instructions_data;
        let _len: usize = ((*glyph).instructions_size as usize);
        StoreBytes_32(_data, _len, offset, dst)
    });
}
pub unsafe fn StoreEndPtsOfContours_66(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
) -> bool {
    let glyph = (glyph.as_ptr() as *const woff2_Glyph);
    let mut end_point: i32 = -1_i32;
    {
        object!(
            __begin2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__begin2| (__begin2).write(CxxVector::begin_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2).write(CxxVector::end_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let contour: *const CxxVector<woff2_Glyph_Point> =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            end_point = ((end_point as usize)
                .wrapping_add(CxxVector::size((contour).bind_lvalue_const())))
                as i32;
            if ((CxxVector::size((contour).bind_lvalue_const())) > ((<u16>::MAX) as usize))
                || ((end_point) > ((<u16>::MAX) as i32))
            {
                return false;
            }
            Store16_31(end_point, offset, dst);
        }
    }
    return true;
}
pub unsafe fn StorePoints_67(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let glyph = (glyph.as_ptr() as *const woff2_Glyph);
    let mut previous_flag: i32 = -1_i32;
    let mut repeat_count: i32 = 0;
    let mut last_x: i32 = 0;
    let mut last_y: i32 = 0;
    let mut x_bytes: usize = 0_usize;
    let mut y_bytes: usize = 0_usize;
    {
        object!(
            __begin2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__begin2| (__begin2).write(CxxVector::begin_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2).write(CxxVector::end_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let contour: *const CxxVector<woff2_Glyph_Point> =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            {
                object!(
                    __begin3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__begin3| (__begin3)
                        .write(CxxVector::begin_const((contour).bind_lvalue_const()))
                );
                object!(
                    __end3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__end3| (__end3).write(CxxVector::end_const((contour).bind_lvalue_const()))
                );
                'loop_: for _ in Iterator::new(
                    (&mut __begin3).bind_lvalue(),
                    (&mut __end3).bind_lvalue_const(),
                ) {
                    let point: *const woff2_Glyph_Point =
                        &(*Indirection::indirection((&mut __begin3).bind_lvalue_const()).as_ptr());
                    let mut flag: i32 = if (*point).on_curve {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_ONCURVE_49))
                    } else {
                        0
                    };
                    if ((previous_flag) == (-1_i32)) && ((*glyph).overlap_simple_flag_set) {
                        flag = ((flag)
                            | (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kFLAG_OVERLAP_SIMPLE_55,
                            )));
                    }
                    let mut dx: i32 = (((*point).x) - (last_x));
                    let mut dy: i32 = (((*point).y) - (last_y));
                    if ((dx) == (0)) {
                        flag |=
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_XREPEATSIGN_53));
                    } else if ((dx) > (-256_i32)) && ((dx) < (256)) {
                        flag |= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_XSHORT_50))
                            | (if ((dx) > (0)) {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kFLAG_XREPEATSIGN_53,
                                ))
                            } else {
                                0
                            }));
                        x_bytes = (x_bytes).wrapping_add(1_usize);
                    } else {
                        x_bytes = (x_bytes).wrapping_add(2_usize);
                    }
                    if ((dy) == (0)) {
                        flag |=
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_YREPEATSIGN_54));
                    } else if ((dy) > (-256_i32)) && ((dy) < (256)) {
                        flag |= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_YSHORT_51))
                            | (if ((dy) > (0)) {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kFLAG_YREPEATSIGN_54,
                                ))
                            } else {
                                0
                            }));
                        y_bytes = (y_bytes).wrapping_add(1_usize);
                    } else {
                        y_bytes = (y_bytes).wrapping_add(2_usize);
                    }
                    if ((flag) == (previous_flag)) && ((repeat_count) != (255)) {
                        (*dst.offset(((*offset).wrapping_sub(1_usize)) as isize)) =
                            (((*dst.offset(((*offset).wrapping_sub(1_usize)) as isize)) as i32)
                                | (*std::cell::LazyCell::force_mut(&mut *&raw mut kFLAG_REPEAT_52)))
                                as u8;
                        repeat_count.postfix_inc();
                    } else {
                        if ((repeat_count) != (0)) {
                            if ((*offset) >= (dst_size)) {
                                return false;
                            }
                            (*dst.offset(((*offset).postfix_inc()) as isize)) =
                                (repeat_count as u8);
                        }
                        if ((*offset) >= (dst_size)) {
                            return false;
                        }
                        (*dst.offset(((*offset).postfix_inc()) as isize)) = (flag as u8);
                        repeat_count = 0;
                    }
                    last_x = (*point).x;
                    last_y = (*point).y;
                    previous_flag = flag;
                }
            }
        }
    }
    if ((repeat_count) != (0)) {
        if ((*offset) >= (dst_size)) {
            return false;
        }
        (*dst.offset(((*offset).postfix_inc()) as isize)) = (repeat_count as u8);
    }
    if ((((*offset).wrapping_add(x_bytes)).wrapping_add(y_bytes)) > (dst_size)) {
        return false;
    }
    let mut x_offset: usize = (*offset);
    let mut y_offset: usize = (*offset).wrapping_add(x_bytes);
    last_x = 0;
    last_y = 0;
    {
        object!(
            __begin2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__begin2| (__begin2).write(CxxVector::begin_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2).write(CxxVector::end_const(
                (&(*glyph).contours).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let contour: *const CxxVector<woff2_Glyph_Point> =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            {
                object!(
                    __begin3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__begin3| (__begin3)
                        .write(CxxVector::begin_const((contour).bind_lvalue_const()))
                );
                object!(
                    __end3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__end3| (__end3).write(CxxVector::end_const((contour).bind_lvalue_const()))
                );
                'loop_: for _ in Iterator::new(
                    (&mut __begin3).bind_lvalue(),
                    (&mut __end3).bind_lvalue_const(),
                ) {
                    let point: *const woff2_Glyph_Point =
                        &(*Indirection::indirection((&mut __begin3).bind_lvalue_const()).as_ptr());
                    let mut dx: i32 = (((*point).x) - (last_x));
                    let mut dy: i32 = (((*point).y) - (last_y));
                    if ((dx) == (0)) {
                    } else if ((dx) > (-256_i32)) && ((dx) < (256)) {
                        (*dst.offset((x_offset.postfix_inc()) as isize)) = (((dx).abs()) as u8);
                    } else {
                        Store16_31(dx, (&mut x_offset as *mut usize), dst);
                    }
                    if ((dy) == (0)) {
                    } else if ((dy) > (-256_i32)) && ((dy) < (256)) {
                        (*dst.offset((y_offset.postfix_inc()) as isize)) = (((dy).abs()) as u8);
                    } else {
                        Store16_31(dy, (&mut y_offset as *mut usize), dst);
                    }
                    last_x += dx;
                    last_y += dy;
                }
            }
        }
    }
    (*offset) = y_offset;
    return true;
}
pub unsafe fn StoreGlyph_68(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut dst: *mut u8,
    mut dst_size: *mut usize,
) -> bool {
    let glyph = (glyph.as_ptr() as *const woff2_Glyph);
    let mut offset: usize = 0_usize;
    if (((*glyph).composite_data_size) > (0_u32)) {
        if (((*dst_size) as u64)
            < (((10_u64 as u64).wrapping_add(((*glyph).composite_data_size as u64))).wrapping_add(
                ((if (*glyph).have_instructions {
                    2_u64
                } else {
                    0_u64
                })
                .wrapping_add(((*glyph).instructions_size as u64))),
            )))
        {
            return false;
        }
        Store16_31(-1_i32, (&mut offset as *mut usize), dst);
        StoreBbox_64(LvalueRef::bind(glyph), (&mut offset as *mut usize), dst);
        ({
            let _data: *const u8 = (*glyph).composite_data;
            let _len: usize = ((*glyph).composite_data_size as usize);
            StoreBytes_32(_data, _len, (&mut offset as *mut usize), dst)
        });
        if (*glyph).have_instructions {
            StoreInstructions_65(LvalueRef::bind(glyph), (&mut offset as *mut usize), dst);
        }
    } else if ((CxxVector::size((&(*glyph).contours).bind_lvalue_const())) > (0_usize)) {
        if ((CxxVector::size((&(*glyph).contours).bind_lvalue_const())) > ((<i16>::MAX) as usize)) {
            return false;
        }
        if (((*dst_size) as u64)
            < (((12_u64 as u64).wrapping_add(
                (((2_usize).wrapping_mul(CxxVector::size((&(*glyph).contours).bind_lvalue_const())))
                    as u64),
            ))
            .wrapping_add(((*glyph).instructions_size as u64))))
        {
            return false;
        }
        Store16_31(
            ((CxxVector::size((&(*glyph).contours).bind_lvalue_const())) as i32),
            (&mut offset as *mut usize),
            dst,
        );
        StoreBbox_64(LvalueRef::bind(glyph), (&mut offset as *mut usize), dst);
        if !(StoreEndPtsOfContours_66(LvalueRef::bind(glyph), (&mut offset as *mut usize), dst)) {
            return false;
        }
        StoreInstructions_65(LvalueRef::bind(glyph), (&mut offset as *mut usize), dst);
        if !(StorePoints_67(
            LvalueRef::bind(glyph),
            (&mut offset as *mut usize),
            dst,
            (*dst_size),
        )) {
            return false;
        }
    }
    (*dst_size) = offset;
    return true;
}
pub unsafe fn Round4_69(mut value: i32) -> i32 {
    if (((<i32>::MAX) - (value)) < (3)) {
        return value;
    }
    return (((value) + (3)) & (!3));
}
pub unsafe fn Round4_70(mut value: u64) -> u64 {
    if (((<u64>::MAX as u64).wrapping_sub(value)) < (3_u64)) {
        return value;
    }
    return (((value).wrapping_add(3_u64)) & (!3 as u64));
}
pub unsafe fn Round4_71(mut value: u32) -> u32 {
    if (((<u32>::MAX as u32).wrapping_sub(value)) < (3_u32)) {
        return value;
    }
    return (((value).wrapping_add(3_u32)) & (!3 as u32));
}
pub unsafe fn StoreLoca_72(
    mut index_fmt: i32,
    mut value: u32,
    mut offset: *mut usize,
    mut dst: *mut u8,
) {
    if ((index_fmt) == (0)) {
        Store16_31((((value) >> (1)) as i32), offset, dst);
    } else {
        StoreU32_30(value, offset, dst);
    }
}
pub unsafe fn WriteNormalizedLoca_73(
    mut index_fmt: i32,
    mut num_glyphs: i32,
    mut font: *mut woff2_Font,
) -> bool {
    let mut glyf_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    );
    let mut loca_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    );
    let mut glyph_sz: i32 = if ((index_fmt) == (0)) { 2 } else { 4 };
    CxxVector::resize(
        (&mut (*loca_table).buffer).bind_lvalue(),
        (((Round4_69(((num_glyphs) + (1)))) * (glyph_sz)) as usize),
    );
    (*loca_table).length = ((((num_glyphs) + (1)) * (glyph_sz)) as u32);
    let mut glyf_dst: *mut u8 = if (num_glyphs != 0) {
        (&mut (*CxxVector::element((&mut (*glyf_table).buffer).bind_lvalue(), (0_usize)))
            as *mut u8)
    } else {
        std::ptr::null_mut()
    };
    let mut loca_dst: *mut u8 =
        (&mut (*CxxVector::element((&mut (*loca_table).buffer).bind_lvalue(), (0_usize)))
            as *mut u8);
    let mut glyf_offset: u32 = 0_u32;
    let mut loca_offset: usize = 0_usize;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_glyphs)) {
            'for_body: {
                StoreLoca_72(
                    index_fmt,
                    glyf_offset,
                    (&mut loca_offset as *mut usize),
                    loca_dst,
                );
                object!(glyph, woff2_Glyph::constructor_1());
                let mut glyph_data: *const u8 = std::ptr::null();
                let mut glyph_size: usize = 0_usize;
                if (!(GetGlyphData_47(
                    LvalueRef::bind(&(*font)),
                    i,
                    (&mut glyph_data as *mut *const u8),
                    (&mut glyph_size as *mut usize),
                ))) || (((glyph_size) > (0_usize))
                    && (!(ReadGlyph_63(glyph_data, glyph_size, (&mut glyph as *mut woff2_Glyph)))))
                {
                    return false;
                }
                let mut glyf_dst_size: usize =
                    (CxxVector::size((&mut (*glyf_table).buffer).bind_lvalue_const()))
                        .wrapping_sub((glyf_offset as usize));
                if !(StoreGlyph_68(
                    LvalueRef::bind(&glyph),
                    glyf_dst.offset((glyf_offset) as isize),
                    (&mut glyf_dst_size as *mut usize),
                )) {
                    return false;
                }
                glyf_dst_size = (Round4_70((glyf_dst_size as u64)) as usize);
                if (((glyf_dst_size) > ((<u32>::MAX) as usize))
                    || (((glyf_offset).wrapping_add((glyf_dst_size as u32))) < (glyf_offset)))
                    || (((index_fmt) == (0))
                        && (((glyf_offset as usize).wrapping_add(glyf_dst_size))
                            >= (((1_u64) << (17)) as usize)))
                {
                    return false;
                }
                glyf_offset = ((glyf_offset as usize).wrapping_add(glyf_dst_size)) as u32;
            }
            i.prefix_inc();
        }
    }
    StoreLoca_72(
        index_fmt,
        glyf_offset,
        (&mut loca_offset as *mut usize),
        loca_dst,
    );
    CxxVector::resize(
        (&mut (*glyf_table).buffer).bind_lvalue(),
        (glyf_offset as usize),
    );
    (*glyf_table).data = (if (glyf_offset != 0) {
        (&mut (*CxxVector::element((&mut (*glyf_table).buffer).bind_lvalue(), (0_usize)))
            as *mut u8)
    } else {
        std::ptr::null_mut()
    })
    .cast_const();
    (*glyf_table).length = glyf_offset;
    (*loca_table).data = (if (loca_offset != 0) {
        (&mut (*CxxVector::element((&mut (*loca_table).buffer).bind_lvalue(), (0_usize)))
            as *mut u8)
    } else {
        std::ptr::null_mut()
    })
    .cast_const();
    return true;
}
pub unsafe fn MakeEditableBuffer_74(mut font: *mut woff2_Font, mut tableTag: i32) -> bool {
    let mut table: *mut woff2_Font_Table =
        woff2_Font::FindTable_2(LvalueRef::bind(&raw mut (*font)), (tableTag as u32));
    if (table).is_null() {
        return false;
    }
    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*(table).cast_const()))) {
        return true;
    }
    let mut sz: i32 = (Round4_71((*table).length) as i32);
    CxxVector::resize((&mut (*table).buffer).bind_lvalue(), (sz as usize));
    let mut buf: *mut u8 =
        (&mut (*CxxVector::element((&mut (*table).buffer).bind_lvalue(), (0_usize))) as *mut u8);
    {
        let mut __tmp_0 = { (buf as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((*table).data as *const ::libc::c_void) };
        let mut __tmp_2 = { ((*table).length as usize) };
        if (__tmp_2) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (__tmp_2))
        }
        (__tmp_0)
    };
    if ((((sz as u32) > ((*table).length)) as i64) != 0) {
        {
            let mut __tmp_3 = { (buf.offset(((*table).length) as isize) as *mut ::libc::c_void) };
            let byte_0 = (__tmp_3) as *mut u8;
            for offset in 0..(((sz as u32).wrapping_sub((*table).length)) as usize) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_3)
        };
    }
    (*table).data = (buf).cast_const();
    return true;
}
pub unsafe fn NormalizeGlyphs_75(mut font: *mut woff2_Font) -> bool {
    let mut head_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    let mut glyf_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    );
    let mut loca_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    );
    if (head_table).is_null() {
        return false;
    }
    if ((loca_table).is_null()) && ((glyf_table).is_null()) {
        return true;
    }
    if ((((glyf_table).is_null()) as i32) != (((loca_table).is_null()) as i32)) {
        return false;
    }
    if ((woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*(loca_table).cast_const())))
        as i32)
        != (woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*(glyf_table).cast_const())))
            as i32))
    {
        return false;
    }
    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*(loca_table).cast_const()))) {
        return true;
    }
    let mut index_fmt: i32 = ((*(*head_table).data.offset((51) as isize)) as i32);
    let mut num_glyphs: i32 = NumGlyphs_45(LvalueRef::bind(&(*font)));
    let mut max_normalized_glyf_size: usize =
        ((((1.1_f64) * ((*glyf_table).length as f64)) + (((2) * (num_glyphs)) as f64)) as usize);
    CxxVector::resize(
        (&mut (*glyf_table).buffer).bind_lvalue(),
        (max_normalized_glyf_size),
    );
    if !(WriteNormalizedLoca_73(index_fmt, num_glyphs, font)) {
        if ((index_fmt) != (0)) {
            return false;
        }
        index_fmt = 1;
        if !(WriteNormalizedLoca_73(index_fmt, num_glyphs, font)) {
            return false;
        }
        (*CxxVector::element((&mut (*head_table).buffer).bind_lvalue(), (51_usize))) = 1_u8;
    }
    return true;
}
pub unsafe fn NormalizeOffsets_76(mut font: *mut woff2_Font) -> bool {
    let mut offset: u32 = (((12) + ((16) * ((*font).num_tables as i32))) as u32);
    {
        temporary!(__tmp_4: CxxVector<u32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxVector<u32> = temporary!(
            __tmp_4,
            woff2_Font::OutputOrderedTags(
                LvalueRef::bind(&raw const (*(font).cast_const())),
                &raw mut __tmp_4,
            )
        );
        object!(__begin1, (RandomAccessIterator<u32>), |__begin1| (__begin1)
            .write(CxxVector::begin((__range1).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u32>), |__end1| (__end1)
            .write(CxxVector::end((__range1).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut tag: u32 =
                (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            let table: *mut woff2_Font_Table = &mut (*((*font).tables)
                .subscript(&(tag), || <woff2_Font_Table>::default_constructed()));
            (*table).offset = offset;
            offset = (offset).wrapping_add(Round4_71((*table).length));
        }
    }
    return true;
}
pub unsafe fn ComputeHeaderChecksum_77(font: LvalueRef<Const<woff2_Font>>) -> u32 {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut checksum: u32 = (*font).flavor;
    let mut max_pow2: u16 = (if ((*font).num_tables != 0) {
        Log2Floor_25(((*font).num_tables as u32))
    } else {
        0
    } as u16);
    let mut search_range: u16 = (if (max_pow2 != 0) {
        ((1) << ((max_pow2 as i32) + (4)))
    } else {
        0
    } as u16);
    let mut range_shift: u16 =
        (((((*font).num_tables as i32) << (4)) - (search_range as i32)) as u16);
    checksum = (checksum)
        .wrapping_add((((((*font).num_tables as i32) << (16)) | (search_range as i32)) as u32));
    checksum =
        (checksum).wrapping_add(((((max_pow2 as i32) << (16)) | (range_shift as i32)) as u32));
    {
        object!(
            __begin2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin2| (__begin2).write(((*font).tables).begin())
        );
        object!(
            __end2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end2| (__end2).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let i: *const (u32, woff2_Font_Table) =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            let mut table: *const woff2_Font_Table = (&(*i).1 as *const woff2_Font_Table);
            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                table = ((*table).reuse_of).cast_const();
            }
            checksum = (checksum).wrapping_add((*table).tag);
            checksum = (checksum).wrapping_add((*table).checksum);
            checksum = (checksum).wrapping_add((*table).offset);
            checksum = (checksum).wrapping_add((*table).length);
        }
    }
    return checksum;
}
pub unsafe fn FixChecksums_78(mut font: *mut woff2_Font) -> bool {
    let mut head_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    if (head_table).is_null() {
        return false;
    }
    if !(((*head_table).reuse_of).is_null()) {
        head_table = (*head_table).reuse_of;
    }
    if (((*head_table).length) < (12_u32)) {
        return false;
    }
    let mut head_buf: *mut u8 =
        (&mut (*CxxVector::element((&mut (*head_table).buffer).bind_lvalue(), (0_usize)))
            as *mut u8);
    let mut offset: usize = 8_usize;
    StoreU32_30(0_u32, (&mut offset as *mut usize), head_buf);
    let mut file_checksum: u32 = 0_u32;
    let mut head_checksum: u32 = 0_u32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin1| (__begin1).write(((*font).tables).begin())
        );
        object!(
            __end1,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end1| (__end1).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let i: *mut (u32, woff2_Font_Table) =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            let mut table: *mut woff2_Font_Table = (&mut (*i).1 as *mut woff2_Font_Table);
            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*(table).cast_const()))) {
                table = (*table).reuse_of;
            }
            (*table).checksum = ({
                let _buf: *const u8 = (*table).data;
                let _size: usize = ((*table).length as usize);
                ComputeULongSum_26(_buf, _size)
            });
            file_checksum = (file_checksum).wrapping_add((*table).checksum);
            if (((*table).tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)))
            {
                head_checksum = (*table).checksum;
            }
        }
    }
    file_checksum =
        (file_checksum).wrapping_add(ComputeHeaderChecksum_77(LvalueRef::bind(&(*font))));
    offset = 8_usize;
    StoreU32_30(
        (2981146554_u32 as u32).wrapping_sub(file_checksum),
        (&mut offset as *mut usize),
        head_buf,
    );
    return true;
}
pub unsafe fn MarkTransformed_79(mut font: *mut woff2_Font) -> bool {
    let mut head_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    if (head_table).is_null() {
        return false;
    }
    if !(((*head_table).reuse_of).is_null()) {
        head_table = (*head_table).reuse_of;
    }
    if (((*head_table).length) < (17_u32)) {
        return false;
    }
    let mut head_flags: i32 = ((*(*head_table).data.offset((16) as isize)) as i32);
    (*CxxVector::element((&mut (*head_table).buffer).bind_lvalue(), (16_usize))) =
        (((head_flags) | (8)) as u8);
    return true;
}
pub unsafe fn NormalizeWithoutFixingChecksums_80(mut font: *mut woff2_Font) -> bool {
    return (((((MakeEditableBuffer_74(
        font,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)) as i32),
    )) && (RemoveDigitalSignature_48(font)))
        && (MarkTransformed_79(font)))
        && (NormalizeGlyphs_75(font)))
        && (NormalizeOffsets_76(font)));
}
pub unsafe fn NormalizeFont_81(mut font: *mut woff2_Font) -> bool {
    return ((NormalizeWithoutFixingChecksums_80(font)) && (FixChecksums_78(font)));
}
pub unsafe fn NormalizeFontCollection_82(mut font_collection: *mut woff2_FontCollection) -> bool {
    if ((CxxVector::size((&mut (*font_collection).fonts).bind_lvalue_const())) == (1_usize)) {
        return NormalizeFont_81(
            (&mut (*CxxVector::element((&mut (*font_collection).fonts).bind_lvalue(), (0_usize)))
                as *mut woff2_Font),
        );
    }
    let mut offset: u32 = (({
        let _header_version: u32 = (*font_collection).header_version;
        let _num_fonts: u32 =
            ((CxxVector::size((&mut (*font_collection).fonts).bind_lvalue_const())) as u32);
        CollectionHeaderSize_27(_header_version, _num_fonts)
    }) as u32);
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *mut woff2_Font =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if !(NormalizeWithoutFixingChecksums_80((font))) {
                libc::fprintf(
                    c_stderr() as *mut ::libc::FILE,
                    c"Font normalization failed.\n".as_ptr() as *const libc::c_char,
                );
                return false;
            }
            offset = ((offset as usize).wrapping_add(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntHeaderSize_23)).wrapping_add(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntEntrySize_24))
                        .wrapping_mul(((*font).num_tables as usize)),
                ),
            )) as u32;
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *mut woff2_Font =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            {
                temporary!(__tmp_5: CxxVector<u32> = ZeroInitialization::zero_init());
                let __range2: *mut CxxVector<u32> = temporary!(
                    __tmp_5,
                    woff2_Font::OutputOrderedTags(
                        LvalueRef::bind(&raw const (*font)),
                        &raw mut __tmp_5,
                    )
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((__range2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2)
                    .write(CxxVector::end((__range2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let mut tag: u32 =
                        (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                    let table: *mut woff2_Font_Table = &mut (*((*font).tables)
                        .subscript(&(tag), || <woff2_Font_Table>::default_constructed()));
                    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                        (*table).offset = (*(*table).reuse_of).offset;
                    } else {
                        (*table).offset = offset;
                        offset = (offset).wrapping_add(Round4_71((*table).length));
                    }
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *mut woff2_Font =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if !(FixChecksums_78((font))) {
                libc::fprintf(
                    c_stderr() as *mut ::libc::FILE,
                    c"Failed to fix checksums\n".as_ptr() as *const libc::c_char,
                );
                return false;
            }
        }
    }
    return true;
}
pub static mut FLAG_ARG_1_AND_2_ARE_WORDS_83: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub static mut FLAG_WE_HAVE_INSTRUCTIONS_84: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) });
pub static mut FLAG_OVERLAP_SIMPLE_BITMAP_85: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub unsafe fn WriteBytes_86(mut out: *mut CxxVector<u8>, mut data: *const u8, mut len: usize) {
    if ((len) == (0_usize)) {
        return;
    }
    let mut offset: usize = CxxVector::size(((out).cast_const()).bind_lvalue_const());
    CxxVector::resize((out).bind_lvalue(), ((offset).wrapping_add(len)));
    {
        let mut __tmp_0 = {
            ((&mut (*CxxVector::element((out).bind_lvalue(), (offset))) as *mut u8)
                as *mut ::libc::c_void)
        };
        let mut __tmp_1 = { (data as *const ::libc::c_void) };
        if (len) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (len))
        }
        (__tmp_0)
    };
}
pub unsafe fn WriteBytes_87(mut out: *mut CxxVector<u8>, in_: LvalueRef<Const<CxxVector<u8>>>) {
    let in_ = (in_.as_ptr() as *const CxxVector<u8>);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((in_).bind_lvalue_const()))) {
            'for_body: {
                CxxVector::push_back(
                    (out).bind_lvalue(),
                    (&*CxxVector::element_const((in_).bind_lvalue_const(), (i)))
                        .bind_lvalue_const(),
                );
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn WriteUShort_88(mut out: *mut CxxVector<u8>, mut value: i32) {
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut (((value) >> (8)) as u8)).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut (((value) & (255)) as u8)).bind_rvalue(),
    );
}
pub unsafe fn WriteLong_89(mut out: *mut CxxVector<u8>, mut value: i32) {
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut ((((value) >> (24)) & (255)) as u8)).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut ((((value) >> (16)) & (255)) as u8)).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut ((((value) >> (8)) & (255)) as u8)).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        (out).bind_lvalue(),
        (&mut (((value) & (255)) as u8)).bind_rvalue(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct GlyfEncoder_90 {
    n_contour_stream_: CxxVector<u8>,
    n_points_stream_: CxxVector<u8>,
    flag_byte_stream_: CxxVector<u8>,
    composite_stream_: CxxVector<u8>,
    bbox_bitmap_: CxxVector<u8>,
    bbox_stream_: CxxVector<u8>,
    glyph_stream_: CxxVector<u8>,
    instruction_stream_: CxxVector<u8>,
    overlap_bitmap_: CxxVector<u8>,
    n_glyphs_: i32,
}
impl GlyfEncoder_90 {
    pub unsafe fn constructor_1(this: *mut Self, mut num_glyphs: i32) {
        DefaultConstructible::default_constructor((&raw mut (*this).n_contour_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).n_points_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).flag_byte_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).composite_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).bbox_bitmap_));
        DefaultConstructible::default_constructor((&raw mut (*this).bbox_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).glyph_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).instruction_stream_));
        DefaultConstructible::default_constructor((&raw mut (*this).overlap_bitmap_));
        (&raw mut (*this).n_glyphs_).write(num_glyphs);
        CxxVector::resize(
            (&mut (*this).bbox_bitmap_).bind_lvalue(),
            (((((num_glyphs) + (31)) >> (5)) << (2)) as usize),
        );
    }
    pub unsafe fn Encode(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) -> bool {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        if (((*glyph).composite_data_size) > (0_u32)) {
            GlyfEncoder_90::WriteCompositeGlyph(
                LvalueRef::bind(this),
                glyph_id,
                LvalueRef::bind(glyph),
            );
        } else if ((CxxVector::size((&(*glyph).contours).bind_lvalue_const())) > (0_usize)) {
            GlyfEncoder_90::WriteSimpleGlyph(
                LvalueRef::bind(this),
                glyph_id,
                LvalueRef::bind(glyph),
            );
        } else {
            WriteUShort_88((&mut (*this).n_contour_stream_ as *mut CxxVector<u8>), 0);
        }
        return true;
    }
    pub unsafe fn GetTransformedGlyfBytes(this: LvalueRef<Self>, mut result: *mut CxxVector<u8>) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        WriteUShort_88(result, 0);
        WriteUShort_88(
            result,
            if CxxVector::empty((&mut (*this).overlap_bitmap_).bind_lvalue_const()) {
                0
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_OVERLAP_SIMPLE_BITMAP_85))
            },
        );
        WriteUShort_88(result, (*this).n_glyphs_);
        WriteUShort_88(result, 0);
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).n_contour_stream_).bind_lvalue_const())) as i32),
        );
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).n_points_stream_).bind_lvalue_const())) as i32),
        );
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).flag_byte_stream_).bind_lvalue_const())) as i32),
        );
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).glyph_stream_).bind_lvalue_const())) as i32),
        );
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).composite_stream_).bind_lvalue_const())) as i32),
        );
        WriteLong_89(
            result,
            (((CxxVector::size((&mut (*this).bbox_bitmap_).bind_lvalue_const())).wrapping_add(
                CxxVector::size((&mut (*this).bbox_stream_).bind_lvalue_const()),
            )) as i32),
        );
        WriteLong_89(
            result,
            ((CxxVector::size((&mut (*this).instruction_stream_).bind_lvalue_const())) as i32),
        );
        WriteBytes_87(result, LvalueRef::bind(&(*this).n_contour_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).n_points_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).flag_byte_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).glyph_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).composite_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).bbox_bitmap_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).bbox_stream_));
        WriteBytes_87(result, LvalueRef::bind(&(*this).instruction_stream_));
        if !(CxxVector::empty((&mut (*this).overlap_bitmap_).bind_lvalue_const())) {
            WriteBytes_87(result, LvalueRef::bind(&(*this).overlap_bitmap_));
        }
    }
    unsafe fn WriteInstructions(this: LvalueRef<Self>, glyph: LvalueRef<Const<woff2_Glyph>>) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        Write255UShort_10(
            (&mut (*this).glyph_stream_ as *mut CxxVector<u8>),
            ((*glyph).instructions_size as i32),
        );
        ({
            let _data: *const u8 = (*glyph).instructions_data;
            let _len: usize = ((*glyph).instructions_size as usize);
            WriteBytes_86(
                (&mut (*this).instruction_stream_ as *mut CxxVector<u8>),
                _data,
                _len,
            )
        });
    }
    unsafe fn ShouldWriteSimpleGlyphBbox(
        this: LvalueRef<Self>,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) -> bool {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        if (CxxVector::empty((&(*glyph).contours).bind_lvalue_const()))
            || (CxxVector::empty(
                (&*CxxVector::element_const((&(*glyph).contours).bind_lvalue_const(), (0_usize)))
                    .bind_lvalue_const(),
            ))
        {
            return ((((*glyph).x_min != 0) || ((*glyph).y_min != 0)) || ((*glyph).x_max != 0))
                || ((*glyph).y_max != 0);
        }
        let mut x_min: i16 = ((*CxxVector::element_const(
            (&*CxxVector::element_const((&(*glyph).contours).bind_lvalue_const(), (0_usize)))
                .bind_lvalue_const(),
            (0_usize),
        ))
        .x as i16);
        let mut y_min: i16 = ((*CxxVector::element_const(
            (&*CxxVector::element_const((&(*glyph).contours).bind_lvalue_const(), (0_usize)))
                .bind_lvalue_const(),
            (0_usize),
        ))
        .y as i16);
        let mut x_max: i16 = x_min;
        let mut y_max: i16 = y_min;
        {
            object!(
                __begin2,
                (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
                |__begin2| (__begin2).write(CxxVector::begin_const(
                    (&(*glyph).contours).bind_lvalue_const()
                ))
            );
            object!(
                __end2,
                (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
                |__end2| (__end2).write(CxxVector::end_const(
                    (&(*glyph).contours).bind_lvalue_const()
                ))
            );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let contour: *const CxxVector<woff2_Glyph_Point> =
                    &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                {
                    object!(
                        __begin3,
                        (RandomAccessIterator<woff2_Glyph_Point>),
                        |__begin3| (__begin3)
                            .write(CxxVector::begin_const((contour).bind_lvalue_const()))
                    );
                    object!(
                        __end3,
                        (RandomAccessIterator<woff2_Glyph_Point>),
                        |__end3| (__end3)
                            .write(CxxVector::end_const((contour).bind_lvalue_const()))
                    );
                    'loop_: for _ in Iterator::new(
                        (&mut __begin3).bind_lvalue(),
                        (&mut __end3).bind_lvalue_const(),
                    ) {
                        let point: *const woff2_Glyph_Point =
                            &(*Indirection::indirection((&mut __begin3).bind_lvalue_const())
                                .as_ptr());
                        if (((*point).x) < (x_min as i32)) {
                            x_min = ((*point).x as i16);
                        }
                        if (((*point).x) > (x_max as i32)) {
                            x_max = ((*point).x as i16);
                        }
                        if (((*point).y) < (y_min as i32)) {
                            y_min = ((*point).y as i16);
                        }
                        if (((*point).y) > (y_max as i32)) {
                            y_max = ((*point).y as i16);
                        }
                    }
                }
            }
        }
        if (((*glyph).x_min as i32) != (x_min as i32)) {
            return true;
        }
        if (((*glyph).y_min as i32) != (y_min as i32)) {
            return true;
        }
        if (((*glyph).x_max as i32) != (x_max as i32)) {
            return true;
        }
        if (((*glyph).y_max as i32) != (y_max as i32)) {
            return true;
        }
        return false;
    }
    unsafe fn WriteSimpleGlyph(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        if (*glyph).overlap_simple_flag_set {
            GlyfEncoder_90::EnsureOverlapBitmap(LvalueRef::bind(this));
            match (
                { ((128) >> ((glyph_id) & (7))) },
                &mut (*CxxVector::element(
                    (&mut (*this).overlap_bitmap_).bind_lvalue(),
                    (((glyph_id) >> (3)) as usize),
                )),
            ) {
                (__tmp_2, __tmp_3) => {
                    (*__tmp_3) = (((*__tmp_3) as i32) | __tmp_2) as u8;
                }
            };
        }
        let mut num_contours: i32 =
            ((CxxVector::size((&(*glyph).contours).bind_lvalue_const())) as i32);
        WriteUShort_88(
            (&mut (*this).n_contour_stream_ as *mut CxxVector<u8>),
            num_contours,
        );
        if GlyfEncoder_90::ShouldWriteSimpleGlyphBbox(LvalueRef::bind(this), LvalueRef::bind(glyph))
        {
            GlyfEncoder_90::WriteBbox(LvalueRef::bind(this), glyph_id, LvalueRef::bind(glyph));
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_contours)) {
                'for_body: {
                    Write255UShort_10(
                        (&mut (*this).n_points_stream_ as *mut CxxVector<u8>),
                        ((CxxVector::size(
                            (&*CxxVector::element_const(
                                (&(*glyph).contours).bind_lvalue_const(),
                                (i as usize),
                            ))
                                .bind_lvalue_const(),
                        )) as i32),
                    );
                }
                i.postfix_inc();
            }
        }
        let mut lastX: i32 = 0;
        let mut lastY: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_contours)) {
                'for_body: {
                    let mut num_points: i32 = ((CxxVector::size(
                        (&*CxxVector::element_const(
                            (&(*glyph).contours).bind_lvalue_const(),
                            (i as usize),
                        ))
                            .bind_lvalue_const(),
                    )) as i32);
                    {
                        let mut j: i32 = 0;
                        'loop_: while ((j) < (num_points)) {
                            'for_body: {
                                let mut x: i32 = (*CxxVector::element_const(
                                    (&*CxxVector::element_const(
                                        (&(*glyph).contours).bind_lvalue_const(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue_const(),
                                    (j as usize),
                                ))
                                .x;
                                let mut y: i32 = (*CxxVector::element_const(
                                    (&*CxxVector::element_const(
                                        (&(*glyph).contours).bind_lvalue_const(),
                                        (i as usize),
                                    ))
                                        .bind_lvalue_const(),
                                    (j as usize),
                                ))
                                .y;
                                let mut dx: i32 = ((x) - (lastX));
                                let mut dy: i32 = ((y) - (lastY));
                                GlyfEncoder_90::WriteTriplet(
                                    LvalueRef::bind(this),
                                    (*CxxVector::element_const(
                                        (&*CxxVector::element_const(
                                            (&(*glyph).contours).bind_lvalue_const(),
                                            (i as usize),
                                        ))
                                            .bind_lvalue_const(),
                                        (j as usize),
                                    ))
                                    .on_curve,
                                    dx,
                                    dy,
                                );
                                lastX = x;
                                lastY = y;
                            }
                            j.postfix_inc();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
        if ((num_contours) > (0)) {
            GlyfEncoder_90::WriteInstructions(LvalueRef::bind(this), LvalueRef::bind(glyph));
        }
    }
    unsafe fn WriteCompositeGlyph(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        WriteUShort_88(
            (&mut (*this).n_contour_stream_ as *mut CxxVector<u8>),
            -1_i32,
        );
        GlyfEncoder_90::WriteBbox(LvalueRef::bind(this), glyph_id, LvalueRef::bind(glyph));
        ({
            let _data: *const u8 = (*glyph).composite_data;
            let _len: usize = ((*glyph).composite_data_size as usize);
            WriteBytes_86(
                (&mut (*this).composite_stream_ as *mut CxxVector<u8>),
                _data,
                _len,
            )
        });
        if (*glyph).have_instructions {
            GlyfEncoder_90::WriteInstructions(LvalueRef::bind(this), LvalueRef::bind(glyph));
        }
    }
    unsafe fn WriteBbox(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let glyph = (glyph.as_ptr() as *const woff2_Glyph);
        match (
            { ((128) >> ((glyph_id) & (7))) },
            &mut (*CxxVector::element(
                (&mut (*this).bbox_bitmap_).bind_lvalue(),
                (((glyph_id) >> (3)) as usize),
            )),
        ) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = (((*__tmp_5) as i32) | __tmp_4) as u8;
            }
        };
        WriteUShort_88(
            (&mut (*this).bbox_stream_ as *mut CxxVector<u8>),
            ((*glyph).x_min as i32),
        );
        WriteUShort_88(
            (&mut (*this).bbox_stream_ as *mut CxxVector<u8>),
            ((*glyph).y_min as i32),
        );
        WriteUShort_88(
            (&mut (*this).bbox_stream_ as *mut CxxVector<u8>),
            ((*glyph).x_max as i32),
        );
        WriteUShort_88(
            (&mut (*this).bbox_stream_ as *mut CxxVector<u8>),
            ((*glyph).y_max as i32),
        );
    }
    unsafe fn WriteTriplet(this: LvalueRef<Self>, mut on_curve: bool, mut x: i32, mut y: i32) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        let mut abs_x: i32 = (x).abs();
        let mut abs_y: i32 = (y).abs();
        let mut on_curve_bit: i32 = if on_curve { 0 } else { 128 };
        let mut x_sign_bit: i32 = if ((x) < (0)) { 0 } else { 1 };
        let mut y_sign_bit: i32 = if ((y) < (0)) { 0 } else { 1 };
        let mut xy_sign_bits: i32 = ((x_sign_bit) + ((2) * (y_sign_bit)));
        if ((x) == (0)) && ((abs_y) < (1280)) {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut ((((on_curve_bit) + (((abs_y) & (3840)) >> (7))) + (y_sign_bit)) as u8))
                    .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_y) & (255)) as u8)).bind_rvalue(),
            );
        } else if ((y) == (0)) && ((abs_x) < (1280)) {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut (((((on_curve_bit) + (10)) + (((abs_x) & (3840)) >> (7))) + (x_sign_bit))
                    as u8))
                    .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_x) & (255)) as u8)).bind_rvalue(),
            );
        } else if ((abs_x) < (65)) && ((abs_y) < (65)) {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut ((((((on_curve_bit) + (20)) + (((abs_x) - (1)) & (48)))
                    + ((((abs_y) - (1)) & (48)) >> (2)))
                    + (xy_sign_bits)) as u8))
                    .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut ((((((abs_x) - (1)) & (15)) << (4)) | (((abs_y) - (1)) & (15))) as u8))
                    .bind_rvalue(),
            );
        } else if ((abs_x) < (769)) && ((abs_y) < (769)) {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut ((((((on_curve_bit) + (84)) + ((12) * ((((abs_x) - (1)) & (768)) >> (8))))
                    + ((((abs_y) - (1)) & (768)) >> (6)))
                    + (xy_sign_bits)) as u8))
                    .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut ((((abs_x) - (1)) & (255)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut ((((abs_y) - (1)) & (255)) as u8)).bind_rvalue(),
            );
        } else if ((abs_x) < (4096)) && ((abs_y) < (4096)) {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut ((((on_curve_bit) + (120)) + (xy_sign_bits)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_x) >> (4)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((((abs_x) & (15)) << (4)) | ((abs_y) >> (8))) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_y) & (255)) as u8)).bind_rvalue(),
            );
        } else {
            CxxVector::push_back_rvalue(
                (&mut (*this).flag_byte_stream_).bind_lvalue(),
                (&mut ((((on_curve_bit) + (124)) + (xy_sign_bits)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_x) >> (8)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_x) & (255)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_y) >> (8)) as u8)).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (&mut (*this).glyph_stream_).bind_lvalue(),
                (&mut (((abs_y) & (255)) as u8)).bind_rvalue(),
            );
        }
    }
    unsafe fn EnsureOverlapBitmap(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut GlyfEncoder_90);
        if CxxVector::empty((&mut (*this).overlap_bitmap_).bind_lvalue_const()) {
            CxxVector::resize(
                (&mut (*this).overlap_bitmap_).bind_lvalue(),
                (((((*this).n_glyphs_) + (7)) >> (3)) as usize),
            );
        }
    }
}
pub unsafe fn TransformGlyfAndLocaTables_91(mut font: *mut woff2_Font) -> bool {
    let mut glyf_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    ))
    .cast_const();
    let mut loca_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    ))
    .cast_const();
    if ((loca_table).is_null()) && ((glyf_table).is_null()) {
        return true;
    }
    if ((((glyf_table).is_null()) as i32) != (((loca_table).is_null()) as i32)) {
        return false;
    }
    if ((woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*loca_table))) as i32)
        != (woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*glyf_table))) as i32))
    {
        return false;
    }
    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*loca_table))) {
        return true;
    }
    let mut transformed_glyf: *mut woff2_Font_Table = (&mut (*((*font).tables).subscript_move(
        (&mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0))
            ^ (2155905152_u32))),
        || <woff2_Font_Table>::default_constructed(),
    )) as *mut woff2_Font_Table);
    let mut transformed_loca: *mut woff2_Font_Table = (&mut (*((*font).tables).subscript_move(
        (&mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2))
            ^ (2155905152_u32))),
        || <woff2_Font_Table>::default_constructed(),
    )) as *mut woff2_Font_Table);
    let mut num_glyphs: i32 = NumGlyphs_45(LvalueRef::bind(&(*font)));
    object!(encoder, GlyfEncoder_90::constructor_1(num_glyphs));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_glyphs)) {
            'for_body: {
                object!(glyph, woff2_Glyph::constructor_1());
                let mut glyph_data: *const u8 = std::ptr::null();
                let mut glyph_size: usize = 0_usize;
                if (!(GetGlyphData_47(
                    LvalueRef::bind(&(*font)),
                    i,
                    (&mut glyph_data as *mut *const u8),
                    (&mut glyph_size as *mut usize),
                ))) || (((glyph_size) > (0_usize))
                    && (!(ReadGlyph_63(glyph_data, glyph_size, (&mut glyph as *mut woff2_Glyph)))))
                {
                    return false;
                }
                GlyfEncoder_90::Encode(
                    LvalueRef::bind(&raw mut encoder),
                    i,
                    LvalueRef::bind(&glyph),
                );
            }
            i.prefix_inc();
        }
    }
    GlyfEncoder_90::GetTransformedGlyfBytes(
        LvalueRef::bind(&raw mut encoder),
        (&mut (*transformed_glyf).buffer as *mut CxxVector<u8>),
    );
    let mut head_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    ))
    .cast_const();
    if ((head_table).is_null()) || (((*head_table).length) < (52_u32)) {
        return false;
    }
    (*CxxVector::element((&mut (*transformed_glyf).buffer).bind_lvalue(), (7_usize))) =
        (*(*head_table).data.offset((51) as isize));
    (*transformed_glyf).tag =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)) ^ (2155905152_u32));
    (*transformed_glyf).length =
        ((CxxVector::size((&mut (*transformed_glyf).buffer).bind_lvalue_const())) as u32);
    (*transformed_glyf).data =
        (CxxVector::data((&mut (*transformed_glyf).buffer).bind_lvalue())).cast_const();
    (*transformed_loca).tag =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)) ^ (2155905152_u32));
    (*transformed_loca).length = 0_u32;
    (*transformed_loca).data = std::ptr::null();
    return true;
}
pub unsafe fn TransformHmtxTable_92(mut font: *mut woff2_Font) -> bool {
    let mut glyf_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    ))
    .cast_const();
    let mut hmtx_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHmtxTableTag_5)),
    ))
    .cast_const();
    let mut hhea_table: *const woff2_Font_Table = (woff2_Font::FindTable_2(
        LvalueRef::bind(&raw mut (*font)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHheaTableTag_6)),
    ))
    .cast_const();
    if ((hmtx_table).is_null()) || ((glyf_table).is_null()) {
        return true;
    }
    if (hhea_table).is_null() {
        return false;
    }
    object!(
        hhea_buf,
        woff2_Buffer::constructor_1((*hhea_table).data, ((*hhea_table).length as usize))
    );
    let mut num_hmetrics: u16 = 0_u16;
    if (!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut hhea_buf), 34_usize)))
        || (!(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut hhea_buf),
            (&mut num_hmetrics as *mut u16),
        )))
    {
        return false;
    }
    if ((num_hmetrics as i32) < (1)) {
        return false;
    }
    let mut num_glyphs: i32 = NumGlyphs_45(LvalueRef::bind(&(*font)));
    object!(advance_widths, (CxxVector<u16>), |advance_widths| {
        DefaultConstructible::default_constructor((advance_widths))
    });
    object!(proportional_lsbs, (CxxVector<i16>), |proportional_lsbs| {
        DefaultConstructible::default_constructor((proportional_lsbs))
    });
    object!(monospace_lsbs, (CxxVector<i16>), |monospace_lsbs| {
        DefaultConstructible::default_constructor((monospace_lsbs))
    });
    let mut remove_proportional_lsb: bool = true;
    let mut remove_monospace_lsb: bool = (((num_glyphs) - (num_hmetrics as i32)) > (0));
    object!(
        hmtx_buf,
        woff2_Buffer::constructor_1((*hmtx_table).data, ((*hmtx_table).length as usize))
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_glyphs)) {
            'for_body: {
                object!(glyph, woff2_Glyph::constructor_1());
                let mut glyph_data: *const u8 = std::ptr::null();
                let mut glyph_size: usize = 0_usize;
                if (!(GetGlyphData_47(
                    LvalueRef::bind(&(*font)),
                    i,
                    (&mut glyph_data as *mut *const u8),
                    (&mut glyph_size as *mut usize),
                ))) || (((glyph_size) > (0_usize))
                    && (!(ReadGlyph_63(glyph_data, glyph_size, (&mut glyph as *mut woff2_Glyph)))))
                {
                    return false;
                }
                let mut advance_width: u16 = 0_u16;
                let mut lsb: i16 = 0_i16;
                if ((i) < (num_hmetrics as i32)) {
                    if !(woff2_Buffer::ReadU16(
                        LvalueRef::bind(&raw mut hmtx_buf),
                        (&mut advance_width as *mut u16),
                    )) {
                        return false;
                    }
                    if !(woff2_Buffer::ReadS16(
                        LvalueRef::bind(&raw mut hmtx_buf),
                        (&mut lsb as *mut i16),
                    )) {
                        return false;
                    }
                    if ((glyph_size) > (0_usize)) && ((glyph.x_min as i32) != (lsb as i32)) {
                        remove_proportional_lsb = false;
                    }
                    CxxVector::push_back(
                        (&mut advance_widths).bind_lvalue(),
                        (&mut advance_width).bind_lvalue_const(),
                    );
                    CxxVector::push_back(
                        (&mut proportional_lsbs).bind_lvalue(),
                        (&mut lsb).bind_lvalue_const(),
                    );
                } else {
                    if !(woff2_Buffer::ReadS16(
                        LvalueRef::bind(&raw mut hmtx_buf),
                        (&mut lsb as *mut i16),
                    )) {
                        return false;
                    }
                    if ((glyph_size) > (0_usize)) && ((glyph.x_min as i32) != (lsb as i32)) {
                        remove_monospace_lsb = false;
                    }
                    CxxVector::push_back(
                        (&mut monospace_lsbs).bind_lvalue(),
                        (&mut lsb).bind_lvalue_const(),
                    );
                }
                if (!(remove_proportional_lsb)) && (!(remove_monospace_lsb)) {
                    return true;
                }
            }
            i.postfix_inc();
        }
    }
    let mut transformed_hmtx: *mut woff2_Font_Table = (&mut (*((*font).tables).subscript_move(
        (&mut ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHmtxTableTag_5))
            ^ (2155905152_u32))),
        || <woff2_Font_Table>::default_constructed(),
    )) as *mut woff2_Font_Table);
    let mut flags: u8 = 0_u8;
    let mut transformed_size: usize = (1_usize).wrapping_add(
        (2_usize).wrapping_mul(CxxVector::size((&mut advance_widths).bind_lvalue_const())),
    );
    if remove_proportional_lsb {
        flags = ((flags as i32) | 1) as u8;
    } else {
        transformed_size = ((transformed_size as u64).wrapping_add(
            ((2_usize).wrapping_mul(CxxVector::size(
                (&mut proportional_lsbs).bind_lvalue_const(),
            )) as u64),
        )) as usize;
    }
    if remove_monospace_lsb {
        flags = ((flags as i32) | ((1) << (1))) as u8;
    } else {
        transformed_size = ((transformed_size as u64).wrapping_add(
            ((2_usize).wrapping_mul(CxxVector::size((&mut monospace_lsbs).bind_lvalue_const()))
                as u64),
        )) as usize;
    }
    CxxVector::reserve(
        (&mut (*transformed_hmtx).buffer).bind_lvalue(),
        (transformed_size),
    );
    let mut out: *mut CxxVector<u8> = (&mut (*transformed_hmtx).buffer as *mut CxxVector<u8>);
    WriteBytes_86(out, (&mut flags as *mut u8).cast_const(), 1_usize);
    {
        object!(__begin1, (RandomAccessIterator<u16>), |__begin1| (__begin1)
            .write(CxxVector::begin((&mut advance_widths).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u16>), |__end1| (__end1)
            .write(CxxVector::end((&mut advance_widths).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut advance_width: u16 =
                (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            WriteUShort_88(out, (advance_width as i32));
        }
    }
    if !(remove_proportional_lsb) {
        {
            object!(__begin2, (RandomAccessIterator<i16>), |__begin2| (__begin2)
                .write(CxxVector::begin((&mut proportional_lsbs).bind_lvalue())));
            object!(__end2, (RandomAccessIterator<i16>), |__end2| (__end2)
                .write(CxxVector::end((&mut proportional_lsbs).bind_lvalue())));
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut lsb: i16 =
                    (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                WriteUShort_88(out, (lsb as i32));
            }
        }
    }
    if !(remove_monospace_lsb) {
        {
            object!(__begin2, (RandomAccessIterator<i16>), |__begin2| (__begin2)
                .write(CxxVector::begin((&mut monospace_lsbs).bind_lvalue())));
            object!(__end2, (RandomAccessIterator<i16>), |__end2| (__end2)
                .write(CxxVector::end((&mut monospace_lsbs).bind_lvalue())));
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut lsb: i16 =
                    (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                WriteUShort_88(out, (lsb as i32));
            }
        }
    }
    (*transformed_hmtx).tag =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHmtxTableTag_5)) ^ (2155905152_u32));
    (*transformed_hmtx).flag_byte = (((1) << (6)) as u8);
    (*transformed_hmtx).length =
        ((CxxVector::size((&mut (*transformed_hmtx).buffer).bind_lvalue_const())) as u32);
    (*transformed_hmtx).data =
        (CxxVector::data((&mut (*transformed_hmtx).buffer).bind_lvalue())).cast_const();
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct woff2_WOFF2Params {
    pub extended_metadata: Vec<libc::c_char>,
    pub brotli_quality: i32,
    pub allow_transforms: bool,
}
impl woff2_WOFF2Params {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).extended_metadata).write(
            std::slice::from_raw_parts(
                (c"".as_ptr()),
                (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        (&raw mut (*this).brotli_quality).write(11);
        (&raw mut (*this).allow_transforms).write(true);
    }
}
pub static mut kWoff2HeaderSize_93: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 48_usize });
pub static mut kWoff2EntrySize_94: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 20_usize });
pub unsafe fn Compress_95(
    mut data: *const u8,
    len: usize,
    mut result: *mut u8,
    mut result_len: *mut u32,
    mut mode: BrotliEncoderMode,
    mut quality: i32,
) -> bool {
    let mut compressed_len: usize = ((*result_len) as usize);
    if ((BrotliEncoderCompress(
        (quality),
        (22),
        (mode),
        (len),
        (data),
        (&mut compressed_len as *mut usize),
        (result),
    )) == (0))
    {
        return false;
    }
    (*result_len) = (compressed_len as u32);
    return true;
}
pub unsafe fn Woff2Compress_96(
    mut data: *const u8,
    len: usize,
    mut result: *mut u8,
    mut result_len: *mut u32,
    mut quality: i32,
) -> bool {
    return Compress_95(data, len, result, result_len, (BROTLI_MODE_FONT), quality);
}
pub unsafe fn TextCompress_97(
    mut data: *const u8,
    len: usize,
    mut result: *mut u8,
    mut result_len: *mut u32,
    mut quality: i32,
) -> bool {
    return Compress_95(data, len, result, result_len, (BROTLI_MODE_TEXT), quality);
}
pub unsafe fn KnownTableIndex_98(mut tag: u32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (63)) {
            'for_body: {
                if ((tag)
                    == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownTags_8))
                        [(i) as usize]))
                {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return 63;
}
pub unsafe fn StoreTableEntry_99(
    table: LvalueRef<Const<woff2_Table>>,
    mut offset: *mut usize,
    mut dst: *mut u8,
) {
    let table = (table.as_ptr() as *const woff2_Table);
    let mut flag_byte: u8 =
        (((((*table).flags) & (192_u32)) | (KnownTableIndex_98((*table).tag) as u32)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = flag_byte;
    if (((flag_byte as i32) & (63)) == (63)) {
        StoreU32_30((*table).tag, offset, dst);
    }
    StoreBase128_19(((*table).src_length as usize), offset, dst);
    if ((((*table).flags)
        & (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21)))
        != (0_u32))
    {
        StoreBase128_19(((*table).transform_length as usize), offset, dst);
    }
}
pub unsafe fn TableEntrySize_100(table: LvalueRef<Const<woff2_Table>>) -> usize {
    let table = (table.as_ptr() as *const woff2_Table);
    let mut flag_byte: u8 = (KnownTableIndex_98((*table).tag) as u8);
    let mut size: usize = (if (((flag_byte as i32) & (63)) != (63)) {
        1
    } else {
        5
    } as usize);
    size = (size).wrapping_add(Base128Size_18(((*table).src_length as usize)));
    if ((((*table).flags)
        & (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21)))
        != (0_u32))
    {
        size = (size).wrapping_add(Base128Size_18(((*table).transform_length as usize)));
    }
    return size;
}
pub unsafe fn ComputeWoff2Length_101(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
    tables: LvalueRef<Const<CxxVector<woff2_Table>>>,
    index_by_tag_offset: ParameterObject<Map<(u32, u32), ((u32, u32), u16)>>,
    mut compressed_data_length: usize,
    mut extended_metadata_length: usize,
) -> usize {
    let index_by_tag_offset =
        (index_by_tag_offset.as_ptr() as *mut Map<(u32, u32), ((u32, u32), u16)>);
    let font_collection = (font_collection.as_ptr() as *const woff2_FontCollection);
    let tables = (tables.as_ptr() as *const CxxVector<woff2_Table>);
    let mut size: usize = (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2HeaderSize_93));
    {
        object!(__begin2, (RandomAccessIterator<woff2_Table>), |__begin2| {
            (__begin2).write(CxxVector::begin_const((tables).bind_lvalue_const()))
        });
        object!(__end2, (RandomAccessIterator<woff2_Table>), |__end2| {
            (__end2).write(CxxVector::end_const((tables).bind_lvalue_const()))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let table: *const woff2_Table =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            size = (size).wrapping_add(TableEntrySize_100(LvalueRef::bind(table)));
        }
    }
    if (((*font_collection).flavor)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        size = (size).wrapping_add(4_usize);
        size = (size).wrapping_add(Size255UShort_9(
            ((CxxVector::size((&(*font_collection).fonts).bind_lvalue_const())) as u16),
        ));
        size = ((size as u64).wrapping_add(
            ((4_usize).wrapping_mul(CxxVector::size(
                (&(*font_collection).fonts).bind_lvalue_const(),
            )) as u64),
        )) as usize;
        {
            object!(__begin3, (RandomAccessIterator<woff2_Font>), |__begin3| {
                (__begin3).write(CxxVector::begin_const(
                    (&(*font_collection).fonts).bind_lvalue_const(),
                ))
            });
            object!(__end3, (RandomAccessIterator<woff2_Font>), |__end3| {
                (__end3).write(CxxVector::end_const(
                    (&(*font_collection).fonts).bind_lvalue_const(),
                ))
            });
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let font: *const woff2_Font =
                    &(*Indirection::indirection((&mut __begin3).bind_lvalue_const()).as_ptr());
                size = (size).wrapping_add(Size255UShort_9(((((*font).tables).len()) as u16)));
                {
                    object!(
                        __begin4,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__begin4| (__begin4).write(((*font).tables).begin())
                    );
                    object!(
                        __end4,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__end4| (__end4).write(((*font).tables).end())
                    );
                    'loop_: for _ in Iterator::new(
                        (&mut __begin4).bind_lvalue(),
                        (&mut __end4).bind_lvalue_const(),
                    ) {
                        let entry: *const (u32, woff2_Font_Table) =
                            &(*Indirection::indirection((&mut __begin4).bind_lvalue_const())
                                .as_ptr());
                        let table: *const woff2_Font_Table = &(*entry).1;
                        if ((((*table).tag) & (2155905152_u32)) != 0) {
                            continue 'loop_;
                        }
                        let mut tag_offset: (u32, u32) = (((*table).tag), ((*table).offset));
                        let mut table_index: u16 =
                            (*(*index_by_tag_offset).subscript(&(tag_offset), || 0_u16));
                        size = (size).wrapping_add(Size255UShort_9(table_index));
                    }
                }
            }
        }
    }
    size = (size).wrapping_add(compressed_data_length);
    size = (Round4_70((size as u64)) as usize);
    size = (size).wrapping_add(extended_metadata_length);
    return size;
}
pub unsafe fn ComputeUncompressedLength_102(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut size: usize = (((12) + ((16) * ((*font).num_tables as i32))) as usize);
    {
        object!(
            __begin2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin2| (__begin2).write(((*font).tables).begin())
        );
        object!(
            __end2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end2| (__end2).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let entry: *const (u32, woff2_Font_Table) =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            let table: *const woff2_Font_Table = &(*entry).1;
            if ((((*table).tag) & (2155905152_u32)) != 0) {
                continue 'loop_;
            }
            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                continue 'loop_;
            }
            size = (size).wrapping_add((Round4_71((*table).length) as usize));
        }
    }
    return size;
}
pub unsafe fn ComputeUncompressedLength_103(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
) -> usize {
    let font_collection = (font_collection.as_ptr() as *const woff2_FontCollection);
    if (((*font_collection).flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        return ComputeUncompressedLength_102(LvalueRef::bind(
            &(*CxxVector::element_const(
                (&(*font_collection).fonts).bind_lvalue_const(),
                (0_usize),
            )),
        ));
    }
    let mut size: usize = ({
        let _header_version: u32 = (*font_collection).header_version;
        let _num_fonts: u32 =
            ((CxxVector::size((&(*font_collection).fonts).bind_lvalue_const())) as u32);
        CollectionHeaderSize_27(_header_version, _num_fonts)
    });
    {
        object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
            (__begin2).write(CxxVector::begin_const(
                (&(*font_collection).fonts).bind_lvalue_const(),
            ))
        });
        object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
            (__end2).write(CxxVector::end_const(
                (&(*font_collection).fonts).bind_lvalue_const(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let font: *const woff2_Font =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            size = (size).wrapping_add(ComputeUncompressedLength_102(LvalueRef::bind(font)));
        }
    }
    return size;
}
pub unsafe fn ComputeTotalTransformLength_104(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = (font.as_ptr() as *const woff2_Font);
    let mut total: usize = 0_usize;
    {
        object!(
            __begin2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__begin2| (__begin2).write(((*font).tables).begin())
        );
        object!(
            __end2,
            (BidirectionalIterator<(u32, woff2_Font_Table)>),
            |__end2| (__end2).write(((*font).tables).end())
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let i: *const (u32, woff2_Font_Table) =
                &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
            let table: *const woff2_Font_Table = &(*i).1;
            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                continue 'loop_;
            }
            if ((((*table).tag) & (2155905152_u32)) != 0)
                || (!(!(woff2_Font::FindTable_3(
                    LvalueRef::bind(&raw const (*font)),
                    (((*table).tag) ^ (2155905152_u32)),
                ))
                .is_null()))
            {
                total = (total).wrapping_add(((*table).length as usize));
            }
        }
    }
    return total;
}
pub unsafe fn MaxWOFF2CompressedSize_105(mut data: *const u8, mut length: usize) -> usize {
    return {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"".as_ptr()),
                    (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            MaxWOFF2CompressedSize_106(data, length, LvalueRef::bind(&mut __tmp_0))
        })
    };
}
pub unsafe fn MaxWOFF2CompressedSize_106(
    mut data: *const u8,
    mut length: usize,
    extended_metadata: LvalueRef<Const<Vec<libc::c_char>>>,
) -> usize {
    let extended_metadata = (extended_metadata.as_ptr() as *const Vec<libc::c_char>);
    return (((length).wrapping_add(1024_usize) as u64)
        .wrapping_add((((*extended_metadata).len() - 1) as u64)) as usize);
}
pub unsafe fn CompressedBufferSize_107(mut original_size: u32) -> u32 {
    return ((((1.2_f64) * (original_size as f64)) + (10240_f64)) as u32);
}
pub unsafe fn TransformFontCollection_108(mut font_collection: *mut woff2_FontCollection) -> bool {
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end(
                (&mut (*font_collection).fonts).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *mut woff2_Font =
                &mut (*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            if !(TransformGlyfAndLocaTables_91((font))) {
                libc::fprintf(
                    c_stderr() as *mut ::libc::FILE,
                    c"glyf/loca transformation failed.\n".as_ptr() as *const libc::c_char,
                );
                return false;
            }
        }
    }
    return true;
}
pub unsafe fn ConvertTTFToWOFF2_109(
    mut data: *const u8,
    mut length: usize,
    mut result: *mut u8,
    mut result_length: *mut usize,
) -> bool {
    object!(params, woff2_WOFF2Params::constructor_1());
    return ConvertTTFToWOFF2_110(
        data,
        length,
        result,
        result_length,
        LvalueRef::bind(&params),
    );
}
pub unsafe fn ConvertTTFToWOFF2_110(
    mut data: *const u8,
    mut length: usize,
    mut result: *mut u8,
    mut result_length: *mut usize,
    params: LvalueRef<Const<woff2_WOFF2Params>>,
) -> bool {
    let params = (params.as_ptr() as *const woff2_WOFF2Params);
    object!(font_collection, woff2_FontCollection::constructor_1());
    if !(ReadFontCollection_37(
        data,
        length,
        (&mut font_collection as *mut woff2_FontCollection),
    )) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Parsing of the input font failed.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    if !(NormalizeFontCollection_82((&mut font_collection as *mut woff2_FontCollection))) {
        return false;
    }
    if ((*params).allow_transforms)
        && (!(TransformFontCollection_108((&mut font_collection as *mut woff2_FontCollection))))
    {
        return false;
    } else {
        {
            object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
                (__begin2).write(CxxVector::begin((&mut font_collection.fonts).bind_lvalue()))
            });
            object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
                (__end2).write(CxxVector::end((&mut font_collection.fonts).bind_lvalue()))
            });
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let font: *mut woff2_Font =
                    &mut (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                let mut glyf_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
                    LvalueRef::bind(&raw mut (*font)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
                );
                let mut loca_table: *mut woff2_Font_Table = woff2_Font::FindTable_2(
                    LvalueRef::bind(&raw mut (*font)),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
                );
                if !(glyf_table).is_null() {
                    (*glyf_table).flag_byte = (((*glyf_table).flag_byte as i32) | 192) as u8;
                }
                if !(loca_table).is_null() {
                    (*loca_table).flag_byte = (((*loca_table).flag_byte as i32) | 192) as u8;
                }
            }
        }
    }
    let mut total_transform_length: usize = 0_usize;
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin((&mut font_collection.fonts).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end((&mut font_collection.fonts).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *const woff2_Font =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            total_transform_length = (total_transform_length)
                .wrapping_add(ComputeTotalTransformLength_104(LvalueRef::bind(font)));
        }
    }
    let mut compression_buffer_size: usize =
        (CompressedBufferSize_107((total_transform_length as u32)) as usize);
    object!(compression_buf, (CxxVector<u8>), |compression_buf| {
        Constructor::constructor((compression_buf), ((compression_buffer_size),))
    });
    let mut total_compressed_length: u32 = (compression_buffer_size as u32);
    object!(transform_buf, (CxxVector<u8>), |transform_buf| {
        Constructor::constructor((transform_buf), ((total_transform_length),))
    });
    let mut transform_offset: usize = 0_usize;
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin((&mut font_collection.fonts).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end((&mut font_collection.fonts).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *const woff2_Font =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            {
                temporary!(__tmp_1: CxxVector<u32> = ZeroInitialization::zero_init());
                let __range2: *mut CxxVector<u32> = temporary!(
                    __tmp_1,
                    woff2_Font::OutputOrderedTags(
                        LvalueRef::bind(&raw const (*font)),
                        &raw mut __tmp_1,
                    )
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((__range2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2)
                    .write(CxxVector::end((__range2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let tag: u32 =
                        (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                    let original: *const woff2_Font_Table =
                        &raw const (*((*font).tables).get(&(tag)).expect("out of range!")).1;
                    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*original))) {
                        continue 'loop_;
                    }
                    if (((tag) & (2155905152_u32)) != 0) {
                        continue 'loop_;
                    }
                    let mut table_to_store: *const woff2_Font_Table = woff2_Font::FindTable_3(
                        LvalueRef::bind(&raw const (*font)),
                        ((tag) ^ (2155905152_u32)),
                    );
                    if (table_to_store).is_null() {
                        table_to_store = (original);
                    }
                    ({
                        let _data: *const u8 = (*table_to_store).data;
                        let _len: usize = ((*table_to_store).length as usize);
                        StoreBytes_32(
                            _data,
                            _len,
                            (&mut transform_offset as *mut usize),
                            (&mut (*CxxVector::element(
                                (&mut transform_buf).bind_lvalue(),
                                (0_usize),
                            )) as *mut u8),
                        )
                    });
                }
            }
        }
    }
    if !(Woff2Compress_96(
        (CxxVector::data((&mut transform_buf).bind_lvalue())).cast_const(),
        total_transform_length,
        (&mut (*CxxVector::element((&mut compression_buf).bind_lvalue(), (0_usize))) as *mut u8),
        (&mut total_compressed_length as *mut u32),
        (*params).brotli_quality,
    )) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Compression of combined table failed.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    libc::fprintf(
        c_stderr() as *mut ::libc::FILE,
        c"Compressed %zu to %u.\n".as_ptr() as *const libc::c_char,
        (total_transform_length),
        (total_compressed_length),
    );
    let mut compressed_metadata_buf_length: u32 =
        CompressedBufferSize_107(((((*params).extended_metadata).len() - 1) as u32));
    object!(
        compressed_metadata_buf,
        (CxxVector<u8>),
        |compressed_metadata_buf| Constructor::constructor(
            (compressed_metadata_buf),
            ((compressed_metadata_buf_length as usize),)
        )
    );
    if ((((*params).extended_metadata).len() - 1) > (0_usize)) {
        if !({
            let _data: *const u8 = ((((*params).extended_metadata).as_ptr()) as *const u8);
            let _len: usize = (((*params).extended_metadata).len() - 1);
            let _quality: i32 = (*params).brotli_quality;
            TextCompress_97(
                _data,
                _len,
                CxxVector::data((&mut compressed_metadata_buf).bind_lvalue()),
                (&mut compressed_metadata_buf_length as *mut u32),
                _quality,
            )
        }) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Compression of extended metadata failed.\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
    } else {
        compressed_metadata_buf_length = 0_u32;
    }
    object!(tables, (CxxVector<woff2_Table>), |tables| {
        DefaultConstructible::default_constructor((tables))
    });
    let mut index_by_tag_offset: Map<(u32, u32), ((u32, u32), u16)> = Map::new();
    let _dtor_index_by_tag_offset =
        std::mem::DropGuard::new(&raw mut index_by_tag_offset, |__p| unsafe {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        });
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1).write(CxxVector::begin((&mut font_collection.fonts).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1).write(CxxVector::end((&mut font_collection.fonts).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let font: *const woff2_Font =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            {
                temporary!(__tmp_2: CxxVector<u32> = ZeroInitialization::zero_init());
                let __range2: *mut CxxVector<u32> = temporary!(
                    __tmp_2,
                    woff2_Font::OutputOrderedTags(
                        LvalueRef::bind(&raw const (*font)),
                        &raw mut __tmp_2,
                    )
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2)
                    .write(CxxVector::begin((__range2).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2)
                    .write(CxxVector::end((__range2).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (&mut __begin2).bind_lvalue(),
                    (&mut __end2).bind_lvalue_const(),
                ) {
                    let tag: u32 =
                        (*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                    let src_table: *const woff2_Font_Table =
                        &raw const (*((*font).tables).get(&(tag)).expect("out of range!")).1;
                    if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*src_table))) {
                        continue 'loop_;
                    }
                    let mut tag_offset: (u32, u32) = (((*src_table).tag), ((*src_table).offset));
                    if {
                        temporary!(__tmp_3: BidirectionalIterator<((u32, u32), u16)> = ZeroInitialization::zero_init());
                        temporary!(__tmp_4: BidirectionalIterator<((u32, u32), u16)> = ZeroInitialization::zero_init());
                        Cpp17EqualityComparable::is_equal(
                            (temporary!(
                                __tmp_3,
                                (&raw mut __tmp_3).write((index_by_tag_offset).find(&(tag_offset)))
                            ))
                            .bind_lvalue_const(),
                            (temporary!(
                                __tmp_4,
                                (&raw mut __tmp_4).write((index_by_tag_offset).end())
                            ))
                            .bind_lvalue_const(),
                        )
                    } {
                        (*(index_by_tag_offset).subscript(&(tag_offset), || 0_u16)) =
                            ((CxxVector::size((&mut tables).bind_lvalue_const())) as u16);
                    } else {
                        return false;
                    }
                    let mut table: woff2_Table = <woff2_Table>::default();
                    table.tag = (*src_table).tag;
                    table.flags = ((*src_table).flag_byte as u32);
                    table.src_length = (*src_table).length;
                    table.transform_length = (*src_table).length;
                    let mut transformed_data: *const u8 = (*src_table).data;
                    let mut transformed_table: *const woff2_Font_Table = woff2_Font::FindTable_3(
                        LvalueRef::bind(&raw const (*font)),
                        (((*src_table).tag) ^ (2155905152_u32)),
                    );
                    if !((transformed_table).is_null()) {
                        table.flags = ((*transformed_table).flag_byte as u32);
                        table.flags |= (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kWoff2FlagsTransform_21,
                        ));
                        table.transform_length = (*transformed_table).length;
                        transformed_data = (*transformed_table).data;
                    }
                    CxxVector::push_back(
                        (&mut tables).bind_lvalue(),
                        (&mut table).bind_lvalue_const(),
                    );
                }
            }
        }
    }
    let mut woff2_length: usize = {
        temporary!(__tmp_5: Map<(u32, u32), ((u32, u32), u16)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_5),
                    (&raw const *(&mut index_by_tag_offset)).bind_lvalue_const()
                )
            );
            ComputeWoff2Length_101(
                LvalueRef::bind(&font_collection),
                LvalueRef::bind(&tables),
                ParameterObject::bind(&mut __tmp_5),
                (total_compressed_length as usize),
                (compressed_metadata_buf_length as usize),
            )
        })
    };
    if ((woff2_length) > (*result_length)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Result allocation was too small (%zd vs %zd bytes).\n".as_ptr()
                as *const libc::c_char,
            (*result_length),
            (woff2_length),
        );
        return false;
    }
    (*result_length) = woff2_length;
    let mut offset: usize = 0_usize;
    StoreU32_30(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2Signature_20)),
        (&mut offset as *mut usize),
        result,
    );
    if ((font_collection.flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        StoreU32_30(
            (*CxxVector::element((&mut font_collection.fonts).bind_lvalue(), (0_usize))).flavor,
            (&mut offset as *mut usize),
            result,
        );
    } else {
        StoreU32_30(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)),
            (&mut offset as *mut usize),
            result,
        );
    }
    StoreU32_30((woff2_length as u32), (&mut offset as *mut usize), result);
    Store16_31(
        ((CxxVector::size((&mut tables).bind_lvalue_const())) as i32),
        (&mut offset as *mut usize),
        result,
    );
    Store16_31(0, (&mut offset as *mut usize), result);
    StoreU32_30(
        (ComputeUncompressedLength_103(LvalueRef::bind(&font_collection)) as u32),
        (&mut offset as *mut usize),
        result,
    );
    StoreU32_30(total_compressed_length, (&mut offset as *mut usize), result);
    Store16_31(1, (&mut offset as *mut usize), result);
    Store16_31(0, (&mut offset as *mut usize), result);
    if ((compressed_metadata_buf_length) > (0_u32)) {
        StoreU32_30(
            (((woff2_length).wrapping_sub((compressed_metadata_buf_length as usize))) as u32),
            (&mut offset as *mut usize),
            result,
        );
        StoreU32_30(
            compressed_metadata_buf_length,
            (&mut offset as *mut usize),
            result,
        );
        StoreU32_30(
            ((((*params).extended_metadata).len() - 1) as u32),
            (&mut offset as *mut usize),
            result,
        );
    } else {
        StoreU32_30(0_u32, (&mut offset as *mut usize), result);
        StoreU32_30(0_u32, (&mut offset as *mut usize), result);
        StoreU32_30(0_u32, (&mut offset as *mut usize), result);
    }
    StoreU32_30(0_u32, (&mut offset as *mut usize), result);
    StoreU32_30(0_u32, (&mut offset as *mut usize), result);
    {
        object!(__begin1, (RandomAccessIterator<woff2_Table>), |__begin1| {
            (__begin1).write(CxxVector::begin((&mut tables).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<woff2_Table>), |__end1| {
            (__end1).write(CxxVector::end((&mut tables).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let table: *const woff2_Table =
                &(*Indirection::indirection((&mut __begin1).bind_lvalue_const()).as_ptr());
            StoreTableEntry_99(LvalueRef::bind(table), (&mut offset as *mut usize), result);
        }
    }
    if ((font_collection.flavor)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        StoreU32_30(
            font_collection.header_version,
            (&mut offset as *mut usize),
            result,
        );
        Store255UShort_11(
            ((CxxVector::size((&mut font_collection.fonts).bind_lvalue_const())) as i32),
            (&mut offset as *mut usize),
            result,
        );
        {
            object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
                (__begin2).write(CxxVector::begin((&mut font_collection.fonts).bind_lvalue()))
            });
            object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
                (__end2).write(CxxVector::end((&mut font_collection.fonts).bind_lvalue()))
            });
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let font: *const woff2_Font =
                    &(*Indirection::indirection((&mut __begin2).bind_lvalue_const()).as_ptr());
                let mut num_tables: u16 = 0_u16;
                {
                    object!(
                        __begin3,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__begin3| (__begin3).write(((*font).tables).begin())
                    );
                    object!(
                        __end3,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__end3| (__end3).write(((*font).tables).end())
                    );
                    'loop_: for _ in Iterator::new(
                        (&mut __begin3).bind_lvalue(),
                        (&mut __end3).bind_lvalue_const(),
                    ) {
                        let entry: *const (u32, woff2_Font_Table) =
                            &(*Indirection::indirection((&mut __begin3).bind_lvalue_const())
                                .as_ptr());
                        let table: *const woff2_Font_Table = &(*entry).1;
                        if ((((*table).tag) & (2155905152_u32)) != 0) {
                            continue 'loop_;
                        }
                        num_tables.postfix_inc();
                    }
                }
                Store255UShort_11((num_tables as i32), (&mut offset as *mut usize), result);
                StoreU32_30((*font).flavor, (&mut offset as *mut usize), result);
                {
                    object!(
                        __begin3,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__begin3| (__begin3).write(((*font).tables).begin())
                    );
                    object!(
                        __end3,
                        (BidirectionalIterator<(u32, woff2_Font_Table)>),
                        |__end3| (__end3).write(((*font).tables).end())
                    );
                    'loop_: for _ in Iterator::new(
                        (&mut __begin3).bind_lvalue(),
                        (&mut __end3).bind_lvalue_const(),
                    ) {
                        let entry: *const (u32, woff2_Font_Table) =
                            &(*Indirection::indirection((&mut __begin3).bind_lvalue_const())
                                .as_ptr());
                        let table: *const woff2_Font_Table = &(*entry).1;
                        if ((((*table).tag) & (2155905152_u32)) != 0) {
                            continue 'loop_;
                        }
                        let mut table_offset: u32 =
                            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                                (*(*table).reuse_of).offset
                            } else {
                                (*table).offset
                            };
                        let mut table_length: u32 =
                            if woff2_Font_Table::IsReused(LvalueRef::bind(&raw const (*table))) {
                                (*(*table).reuse_of).length
                            } else {
                                (*table).length
                            };
                        let mut tag_offset: (u32, u32) = (((*table).tag), (table_offset));
                        if {
                            temporary!(__tmp_6: BidirectionalIterator<((u32, u32), u16)> = ZeroInitialization::zero_init());
                            temporary!(__tmp_7: BidirectionalIterator<((u32, u32), u16)> = ZeroInitialization::zero_init());
                            Cpp17EqualityComparable::is_equal(
                                (temporary!(
                                    __tmp_6,
                                    (&raw mut __tmp_6)
                                        .write((index_by_tag_offset).find(&(tag_offset)))
                                ))
                                .bind_lvalue_const(),
                                (temporary!(
                                    __tmp_7,
                                    (&raw mut __tmp_7).write((index_by_tag_offset).end())
                                ))
                                .bind_lvalue_const(),
                            )
                        } {
                            libc::fprintf(
                                c_stderr() as *mut ::libc::FILE,
                                c"Missing table index for offset 0x%08x\n".as_ptr()
                                    as *const libc::c_char,
                                (table_offset),
                            );
                            return false;
                        }
                        let mut index: u16 =
                            (*(index_by_tag_offset).subscript(&(tag_offset), || 0_u16));
                        Store255UShort_11((index as i32), (&mut offset as *mut usize), result);
                    }
                }
            }
        }
    }
    StoreBytes_32(
        (&mut (*CxxVector::element((&mut compression_buf).bind_lvalue(), (0_usize))) as *mut u8)
            .cast_const(),
        (total_compressed_length as usize),
        (&mut offset as *mut usize),
        result,
    );
    offset = (Round4_70((offset as u64)) as usize);
    StoreBytes_32(
        (CxxVector::data((&mut compressed_metadata_buf).bind_lvalue())).cast_const(),
        (compressed_metadata_buf_length as usize),
        (&mut offset as *mut usize),
        result,
    );
    if ((*result_length) != (offset)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Mismatch between computed and actual length (%zd vs %zd)\n".as_ptr()
                as *const libc::c_char,
            (*result_length),
            (offset),
        );
        return false;
    }
    return true;
}
pub unsafe fn GetFileContent_111(
    __return: *mut Vec<libc::c_char>,
    filename: ParameterObject<Vec<libc::c_char>>,
) {
    let filename = (filename.as_ptr() as *mut Vec<libc::c_char>);
    let mut ifs: ::std::fs::File = {
        use ::std::os::unix::ffi::OsStrExt;
        ::std::fs::File::open(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(((*filename).as_ptr())).to_bytes(),
        ))
        .unwrap()
    };
    let _dtor_ifs = std::mem::DropGuard::new(&raw mut ifs, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    __return.write({
        let mut __bytes: Vec<u8> = Vec::new();
        (&*((&mut ifs as *const ::std::fs::File) as *mut ::std::fs::File))
            .read_to_end(&mut __bytes)
            .expect("couldn't read the file");
        let mut __buf: Vec<libc::c_char> = __bytes.iter().map(|&b| b as libc::c_char).collect();
        __buf.push(0);
        __buf
    });
    return;
}
pub unsafe fn SetFileContents_112(
    filename: ParameterObject<Vec<libc::c_char>>,
    start: ParameterObject<RandomAccessIterator<libc::c_char>>,
    end: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let filename = (filename.as_ptr() as *mut Vec<libc::c_char>);
    let start = (start.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let end = (end.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let mut ofs: ::std::fs::File = {
        use ::std::os::unix::ffi::OsStrExt;
        ::std::fs::File::create(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(((*filename).as_ptr())).to_bytes(),
        ))
        .unwrap()
    };
    let _dtor_ofs = std::mem::DropGuard::new(&raw mut ofs, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    {
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __tmp_0 = { (&mut ofs).bind_lvalue().as_ptr() };
            let __it = (temporary!(
                __tmp_1,
                CopyConstructible::copy_constructor(
                    (&raw mut __tmp_1),
                    (start).bind_lvalue_const()
                )
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_2,
                CopyConstructible::copy_constructor((&raw mut __tmp_2), (end).bind_lvalue_const())
            ))
            .bind_parameter_object()
            .as_ptr();
            let __out = &mut *(__tmp_0);
            let mut __bytes: Vec<u8> = Vec::new();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                __bytes.push(*Indirection::indirection(__it.bind_lvalue_const()).as_ptr() as u8);
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
            __out.write_all(&__bytes);
            (__tmp_0)
        }
    };
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut argv: *mut *mut libc::c_char) -> i32 {
    if ((argc) != (2)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"One argument, the input filename, must be provided.\n".as_ptr()
                as *const libc::c_char,
        );
        return 1;
    }
    let mut filename: Vec<libc::c_char> = {
        let mut __tmp_3 = { (*argv.offset((1) as isize)).cast_const() };
        std::slice::from_raw_parts(
            (__tmp_3),
            (0..).take_while(|&i| *(__tmp_3).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_filename = std::mem::DropGuard::new(&raw mut filename, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut outfilename: Vec<libc::c_char> = {
        let mut __tmp2 = ({
            let __range = (0_usize)
                ..::std::cmp::min(
                    (0_usize)
                        + (match (filename).iter().rposition(|&c| {
                            ::std::ffi::CStr::from_ptr((c".".as_ptr()))
                                .to_bytes()
                                .contains(&(c as u8))
                        }) {
                            Some(idx) => idx,
                            None => usize::MAX,
                        }),
                    (*(&mut filename as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(&mut filename as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        });
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            (c".woff2".as_ptr()),
            (0..)
                .position(|i| *(c".woff2".as_ptr()).add(i) == 0)
                .unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
    let _dtor_outfilename = std::mem::DropGuard::new(&raw mut outfilename, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    libc::fprintf(
        c_stdout() as *mut ::libc::FILE,
        c"Processing %s => %s\n".as_ptr() as *const libc::c_char,
        ((filename).as_ptr()),
        ((outfilename).as_ptr()),
    );
    object!(input, (Vec<libc::c_char>), |input| {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = (filename).clone());
            GetFileContent_111(input, ParameterObject::bind(&mut __tmp_4))
        })
    });
    let mut input_data: *const u8 = (((input).as_ptr()) as *const u8);
    let mut output_size: usize = MaxWOFF2CompressedSize_105(input_data, ((input).len() - 1));
    let mut output: Vec<libc::c_char> = vec![(0 as libc::c_char); (output_size) as usize]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect();
    let _dtor_output = std::mem::DropGuard::new(&raw mut output, |__p| unsafe {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
    });
    let mut output_data: *mut u8 =
        ((&mut output[(0_usize)] as *mut libc::c_char) as *mut libc::c_char as *mut u8);
    object!(params, woff2_WOFF2Params::constructor_1());
    if !(ConvertTTFToWOFF2_110(
        input_data,
        ((input).len() - 1),
        output_data,
        (&mut output_size as *mut usize),
        LvalueRef::bind(&params),
    )) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Compression failed.\n".as_ptr() as *const libc::c_char,
        );
        return 1;
    }
    {
        (output).pop();
        (output).resize((output_size) as usize, 0);
        (output).push(0)
    };
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5 = (outfilename).clone());
            temporary!(
                __tmp_6,
                (&raw mut __tmp_6).write(RandomAccessIterator::Vec((output).as_mut_ptr()))
            );
            temporary!(
                __tmp_7,
                (&raw mut __tmp_7).write(RandomAccessIterator::Vec(
                    (output).as_mut_ptr().add((output).len() - 1)
                ))
            );
            SetFileContents_112(
                ParameterObject::bind(&mut __tmp_5),
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
            )
        })
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const kGlyfTableTag_0);
    std::cell::LazyCell::force(&*&raw const kHeadTableTag_1);
    std::cell::LazyCell::force(&*&raw const kLocaTableTag_2);
    std::cell::LazyCell::force(&*&raw const kDsigTableTag_3);
    std::cell::LazyCell::force(&*&raw const kCffTableTag_4);
    std::cell::LazyCell::force(&*&raw const kHmtxTableTag_5);
    std::cell::LazyCell::force(&*&raw const kHheaTableTag_6);
    std::cell::LazyCell::force(&*&raw const kMaxpTableTag_7);
    std::cell::LazyCell::force(&*&raw const kKnownTags_8);
    std::cell::LazyCell::force(&*&raw const kWoff2Signature_20);
    std::cell::LazyCell::force(&*&raw const kWoff2FlagsTransform_21);
    std::cell::LazyCell::force(&*&raw const kTtcFontFlavor_22);
    std::cell::LazyCell::force(&*&raw const kSfntHeaderSize_23);
    std::cell::LazyCell::force(&*&raw const kSfntEntrySize_24);
    std::cell::LazyCell::force(&*&raw const kFLAG_ONCURVE_49);
    std::cell::LazyCell::force(&*&raw const kFLAG_XSHORT_50);
    std::cell::LazyCell::force(&*&raw const kFLAG_YSHORT_51);
    std::cell::LazyCell::force(&*&raw const kFLAG_REPEAT_52);
    std::cell::LazyCell::force(&*&raw const kFLAG_XREPEATSIGN_53);
    std::cell::LazyCell::force(&*&raw const kFLAG_YREPEATSIGN_54);
    std::cell::LazyCell::force(&*&raw const kFLAG_OVERLAP_SIMPLE_55);
    std::cell::LazyCell::force(&*&raw const kFLAG_ARG_1_AND_2_ARE_WORDS_56);
    std::cell::LazyCell::force(&*&raw const kFLAG_WE_HAVE_A_SCALE_57);
    std::cell::LazyCell::force(&*&raw const kFLAG_MORE_COMPONENTS_58);
    std::cell::LazyCell::force(&*&raw const kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59);
    std::cell::LazyCell::force(&*&raw const kFLAG_WE_HAVE_A_TWO_BY_TWO_60);
    std::cell::LazyCell::force(&*&raw const kFLAG_WE_HAVE_INSTRUCTIONS_61);
    std::cell::LazyCell::force(&*&raw const FLAG_ARG_1_AND_2_ARE_WORDS_83);
    std::cell::LazyCell::force(&*&raw const FLAG_WE_HAVE_INSTRUCTIONS_84);
    std::cell::LazyCell::force(&*&raw const FLAG_OVERLAP_SIMPLE_BITMAP_85);
    std::cell::LazyCell::force(&*&raw const kWoff2HeaderSize_93);
    std::cell::LazyCell::force(&*&raw const kWoff2EntrySize_94);
}

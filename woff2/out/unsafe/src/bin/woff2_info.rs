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
pub unsafe fn GetFileContent_49(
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
pub unsafe fn SetFileContents_50(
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
pub unsafe fn PrintTag_51(__return: *mut Vec<libc::c_char>, mut tag: i32) {
    if (((tag as u32) & (2155905152_u32)) != 0) {
        __return.write(
            std::slice::from_raw_parts(
                (c"_xfm".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"_xfm".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    let mut printable: [libc::c_char; 4] = [
        ((((tag) >> (24)) & (255)) as libc::c_char),
        ((((tag) >> (16)) & (255)) as libc::c_char),
        ((((tag) >> (8)) & (255)) as libc::c_char),
        (((tag) & (255)) as libc::c_char),
    ];
    __return.write(
        std::slice::from_raw_parts(((printable.as_mut_ptr()).cast_const()), (4_usize))
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect(),
    );
    return;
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
            GetFileContent_49(input, ParameterObject::bind(&mut __tmp_4))
        })
    });
    object!(
        file,
        woff2_Buffer::constructor_1((((input).as_ptr()) as *const u8), ((input).len() - 1))
    );
    libc::printf(c"WOFF2Header\n".as_ptr() as *const libc::c_char);
    let mut signature: u32 = 0_u32;
    let mut flavor: u32 = 0_u32;
    let mut length: u32 = 0_u32;
    let mut totalSfntSize: u32 = 0_u32;
    let mut totalCompressedSize: u32 = 0_u32;
    let mut metaOffset: u32 = 0_u32;
    let mut metaLength: u32 = 0_u32;
    let mut metaOrigLength: u32 = 0_u32;
    let mut privOffset: u32 = 0_u32;
    let mut privLength: u32 = 0_u32;
    let mut num_tables: u16 = 0_u16;
    let mut reserved: u16 = 0_u16;
    let mut major: u16 = 0_u16;
    let mut minor: u16 = 0_u16;
    if !(woff2_Buffer::ReadU32(LvalueRef::bind(&raw mut file), (&mut signature as *mut u32))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(LvalueRef::bind(&raw mut file), (&mut flavor as *mut u32))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(LvalueRef::bind(&raw mut file), (&mut length as *mut u32))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU16(
        LvalueRef::bind(&raw mut file),
        (&mut num_tables as *mut u16),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut file), (&mut reserved as *mut u16))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut totalSfntSize as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut totalCompressedSize as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut file), (&mut major as *mut u16))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut file), (&mut minor as *mut u16))) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut metaOffset as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut metaLength as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut metaOrigLength as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut privOffset as *mut u32),
    )) {
        return 1;
    }
    if !(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut privLength as *mut u32),
    )) {
        return 1;
    }
    if ((signature) != (2001684018_u32)) {
        libc::printf(
            c"Invalid signature: %08x\n".as_ptr() as *const libc::c_char,
            (signature),
        );
        return 1;
    }
    libc::printf(
        c"signature           0x%08x\n".as_ptr() as *const libc::c_char,
        (signature),
    );
    libc::printf(
        c"flavor              0x%08x\n".as_ptr() as *const libc::c_char,
        (flavor),
    );
    libc::printf(
        c"length              %d\n".as_ptr() as *const libc::c_char,
        (length),
    );
    libc::printf(
        c"numTables           %d\n".as_ptr() as *const libc::c_char,
        (num_tables as i32),
    );
    libc::printf(
        c"reserved            %d\n".as_ptr() as *const libc::c_char,
        (reserved as i32),
    );
    libc::printf(
        c"totalSfntSize       %d\n".as_ptr() as *const libc::c_char,
        (totalSfntSize),
    );
    libc::printf(
        c"totalCompressedSize %d\n".as_ptr() as *const libc::c_char,
        (totalCompressedSize),
    );
    libc::printf(
        c"majorVersion        %d\n".as_ptr() as *const libc::c_char,
        (major as i32),
    );
    libc::printf(
        c"minorVersion        %d\n".as_ptr() as *const libc::c_char,
        (minor as i32),
    );
    libc::printf(
        c"metaOffset          %d\n".as_ptr() as *const libc::c_char,
        (metaOffset),
    );
    libc::printf(
        c"metaLength          %d\n".as_ptr() as *const libc::c_char,
        (metaLength),
    );
    libc::printf(
        c"metaOrigLength      %d\n".as_ptr() as *const libc::c_char,
        (metaOrigLength),
    );
    libc::printf(
        c"privOffset          %d\n".as_ptr() as *const libc::c_char,
        (privOffset),
    );
    libc::printf(
        c"privLength          %d\n".as_ptr() as *const libc::c_char,
        (privLength),
    );
    object!(table_tags, (CxxVector<u32>), |table_tags| {
        DefaultConstructible::default_constructor((table_tags))
    });
    libc::printf(
        c"TableDirectory starts at +%zu\n".as_ptr() as *const libc::c_char,
        (woff2_Buffer::offset(LvalueRef::bind(&raw const file))),
    );
    libc::printf(c"Entry offset flags tag  origLength txLength\n".as_ptr() as *const libc::c_char);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_tables as i32)) {
            'for_body: {
                let mut offset: usize = woff2_Buffer::offset(LvalueRef::bind(&raw const file));
                let mut flags: u8 = 0_u8;
                let mut tag: u32 = 0_u32;
                let mut origLength: u32 = 0_u32;
                let mut transformLength: u32 = 0_u32;
                if !(woff2_Buffer::ReadU8(LvalueRef::bind(&raw mut file), (&mut flags as *mut u8)))
                {
                    return 1;
                }
                if (((flags as i32) & (63)) == (63)) {
                    if !(woff2_Buffer::ReadU32(
                        LvalueRef::bind(&raw mut file),
                        (&mut tag as *mut u32),
                    )) {
                        return 1;
                    }
                } else {
                    tag = (*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownTags_8))
                        [((flags as i32) & (63)) as usize];
                }
                CxxVector::push_back(
                    (&mut table_tags).bind_lvalue(),
                    (&mut tag).bind_lvalue_const(),
                );
                if !(ReadBase128_17(
                    (&mut file as *mut woff2_Buffer),
                    (&mut origLength as *mut u32),
                )) {
                    return 1;
                }
                {
                    temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    libc::printf(
                        c"%5d %6zu  0x%02x %s %10d".as_ptr() as *const libc::c_char,
                        (i),
                        (offset),
                        (flags as i32),
                        ((*temporary!(__tmp_5, PrintTag_51(&raw mut __tmp_5, (tag as i32),)))
                            .as_ptr()),
                        (origLength),
                    )
                };
                let mut xform_version: u8 = ((((flags as i32) >> (6)) & (3)) as u8);
                if ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)))
                    || ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                {
                    if ((xform_version as i32) == (0)) {
                        if !(ReadBase128_17(
                            (&mut file as *mut woff2_Buffer),
                            (&mut transformLength as *mut u32),
                        )) {
                            return 1;
                        }
                        libc::printf(c" %8d".as_ptr() as *const libc::c_char, (transformLength));
                    }
                } else if ((xform_version as i32) > (0)) {
                    if !(ReadBase128_17(
                        (&mut file as *mut woff2_Buffer),
                        (&mut transformLength as *mut u32),
                    )) {
                        return 1;
                    }
                    libc::printf(c" %8d".as_ptr() as *const libc::c_char, (transformLength));
                }
                libc::printf(c"\n".as_ptr() as *const libc::c_char);
            }
            i.postfix_inc();
        }
    }
    if ((flavor) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22))) {
        let mut version: u32 = 0_u32;
        let mut numFonts: u32 = 0_u32;
        if !(woff2_Buffer::ReadU32(LvalueRef::bind(&raw mut file), (&mut version as *mut u32))) {
            return 1;
        }
        if !(Read255UShort_12(
            (&mut file as *mut woff2_Buffer),
            (&mut numFonts as *mut u32),
        )) {
            return 1;
        }
        libc::printf(
            c"CollectionHeader 0x%08x %d fonts\n".as_ptr() as *const libc::c_char,
            (version),
            (numFonts),
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i as u32) < (numFonts)) {
                'for_body: {
                    let mut numTables: u32 = 0_u32;
                    let mut flavor: u32 = 0_u32;
                    if !(Read255UShort_12(
                        (&mut file as *mut woff2_Buffer),
                        (&mut numTables as *mut u32),
                    )) {
                        return 1;
                    }
                    if !(woff2_Buffer::ReadU32(
                        LvalueRef::bind(&raw mut file),
                        (&mut flavor as *mut u32),
                    )) {
                        return 1;
                    }
                    libc::printf(
                        c"CollectionFontEntry %d flavor 0x%08x %d tables\n".as_ptr()
                            as *const libc::c_char,
                        (i),
                        (flavor),
                        (numTables),
                    );
                    {
                        let mut j: i32 = 0;
                        'loop_: while ((j as u32) < (numTables)) {
                            'for_body: {
                                let mut table_idx: u32 = 0_u32;
                                if !(Read255UShort_12(
                                    (&mut file as *mut woff2_Buffer),
                                    (&mut table_idx as *mut u32),
                                )) {
                                    return 1;
                                }
                                if ((table_idx as usize)
                                    >= (CxxVector::size((&mut table_tags).bind_lvalue_const())))
                                {
                                    return 1;
                                }
                                {
                                    temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                    libc::printf(
                                        c"  %d %s (idx %d)\n".as_ptr() as *const libc::c_char,
                                        (j),
                                        ((*temporary!(
                                            __tmp_6,
                                            PrintTag_51(
                                                &raw mut __tmp_6,
                                                ((*CxxVector::element(
                                                    (&mut table_tags).bind_lvalue(),
                                                    (table_idx as usize)
                                                ))
                                                    as i32),
                                            )
                                        ))
                                        .as_ptr()),
                                        (table_idx),
                                    )
                                };
                            }
                            j.postfix_inc();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
    libc::printf(
        c"TableDirectory ends at +%zu\n".as_ptr() as *const libc::c_char,
        (woff2_Buffer::offset(LvalueRef::bind(&raw const file))),
    );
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
}

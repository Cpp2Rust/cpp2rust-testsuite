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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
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
    object!(packed, (CxxVector<u8>), |packed| Constructor::construct(
        (packed),
        ()
    ));
    Write255UShort_10((&mut packed as *mut CxxVector<u8>), val);
    {
        let mut __begin1: RandomAccessIterator<u8> = CxxVector::begin((&mut packed).bind_lvalue());
        let mut __end1: RandomAccessIterator<u8> = CxxVector::end((&mut packed).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut packed_byte: u8 =
                (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut u8));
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct woff2_Point {
    pub x: i32,
    pub y: i32,
    pub on_curve: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
pub static mut kDefaultMaxSize_28: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { ((((128) * (1024)) * (1024)) as usize) });
pub unsafe trait woff2_WOFF2Out {
    unsafe fn Write_2(&mut self, buf: *const ::libc::c_void, n: usize) -> bool;
    unsafe fn Write_3(&mut self, buf: *const ::libc::c_void, offset: usize, n: usize) -> bool;
    unsafe fn Size(&mut self) -> usize;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct woff2_WOFF2StringOut {
    buf_: *mut Vec<libc::c_char>,
    max_size_: usize,
    offset_: usize,
}
impl woff2_WOFF2StringOut {
    pub unsafe fn MaxSize(this: LvalueRef<Self>) -> usize {
        let this = (this.as_ptr() as *mut woff2_WOFF2StringOut);
        return (*this).max_size_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct woff2_WOFF2MemoryOut {
    buf_: *mut u8,
    buf_size_: usize,
    offset_: usize,
}
impl woff2_WOFF2MemoryOut {}
pub unsafe fn Round4_29(mut value: u64) -> u64 {
    if (((<u64>::MAX as u64).wrapping_sub(value)) < (3_u64)) {
        return value;
    }
    return (((value).wrapping_add(3_u64)) & (!3 as u64));
}
pub unsafe fn Round4_30(mut value: u32) -> u32 {
    if (((<u32>::MAX as u32).wrapping_sub(value)) < (3_u32)) {
        return value;
    }
    return (((value).wrapping_add(3_u32)) & (!3 as u32));
}
pub unsafe fn StoreU32_31(mut dst: *mut u8, mut offset: usize, mut x: u32) -> usize {
    (*dst.offset((offset) as isize)) = (((x) >> (24)) as u8);
    (*dst.offset(((offset).wrapping_add(1_usize)) as isize)) = (((x) >> (16)) as u8);
    (*dst.offset(((offset).wrapping_add(2_usize)) as isize)) = (((x) >> (8)) as u8);
    (*dst.offset(((offset).wrapping_add(3_usize)) as isize)) = (x as u8);
    return (offset).wrapping_add(4_usize);
}
pub unsafe fn Store16_32(mut dst: *mut u8, mut offset: usize, mut x: i32) -> usize {
    (*dst.offset((offset) as isize)) = (((x) >> (8)) as u8);
    (*dst.offset(((offset).wrapping_add(1_usize)) as isize)) = (x as u8);
    return (offset).wrapping_add(2_usize);
}
pub unsafe fn StoreU32_33(mut val: u32, mut offset: *mut usize, mut dst: *mut u8) {
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (24)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (16)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (8)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (val as u8);
}
pub unsafe fn Store16_34(mut val: i32, mut offset: *mut usize, mut dst: *mut u8) {
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (((val) >> (8)) as u8);
    (*dst.offset(((*offset).postfix_inc()) as isize)) = (val as u8);
}
pub unsafe fn StoreBytes_35(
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
pub static mut kGlyfOnCurve_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub static mut kGlyfXShort_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) });
pub static mut kGlyfYShort_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) });
pub static mut kGlyfRepeat_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (3)) });
pub static mut kGlyfThisXIsSame_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (4)) });
pub static mut kGlyfThisYIsSame_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (5)) });
pub static mut kOverlapSimple_42: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) });
pub static mut FLAG_ARG_1_AND_2_ARE_WORDS_43: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub static mut FLAG_WE_HAVE_A_SCALE_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (3)) });
pub static mut FLAG_MORE_COMPONENTS_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (5)) });
pub static mut FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) });
pub static mut FLAG_WE_HAVE_A_TWO_BY_TWO_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (7)) });
pub static mut FLAG_WE_HAVE_INSTRUCTIONS_48: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) });
pub static mut FLAG_OVERLAP_SIMPLE_BITMAP_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (0)) });
pub static mut kCheckSumAdjustmentOffset_50: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 8_usize });
pub static mut kEndPtsOfContoursOffset_51: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 10_usize });
pub static mut kCompositeGlyphBegin_52: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 10_usize });
pub static mut kDefaultGlyphBuf_53: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 5120_usize });
pub static mut kMaxPlausibleCompressionRatio_54: std::cell::LazyCell<f32> =
    std::cell::LazyCell::new(|| unsafe { (100_f64 as f32) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct TtcFont_55 {
    pub flavor: u32,
    pub dst_offset: u32,
    pub header_checksum: u32,
    pub table_indices: CxxVector<u16>,
}
impl TtcFont_55 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<TtcFont_55>) {
        let _a0 = (_a0.as_ptr() as *mut TtcFont_55);
        (&raw mut (*this).flavor).write((*_a0).flavor);
        (&raw mut (*this).dst_offset).write((*_a0).dst_offset);
        (&raw mut (*this).header_checksum).write((*_a0).header_checksum);
        Constructor::construct(
            (&raw mut (*this).table_indices),
            ((&mut (*_a0).table_indices).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).flavor).write(0_u32);
        (&raw mut (*this).dst_offset).write(0_u32);
        (&raw mut (*this).header_checksum).write(0_u32);
        Constructor::construct((&raw mut (*this).table_indices), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct WOFF2Header_56 {
    pub flavor: u32,
    pub header_version: u32,
    pub num_tables: u16,
    pub compressed_offset: u64,
    pub compressed_length: u32,
    pub uncompressed_size: u32,
    pub tables: CxxVector<woff2_Table>,
    pub ttc_fonts: CxxVector<TtcFont_55>,
}
impl WOFF2Header_56 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<WOFF2Header_56>) {
        let _a0 = (_a0.as_ptr() as *mut WOFF2Header_56);
        (&raw mut (*this).flavor).write((*_a0).flavor);
        (&raw mut (*this).header_version).write((*_a0).header_version);
        (&raw mut (*this).num_tables).write((*_a0).num_tables);
        (&raw mut (*this).compressed_offset).write((*_a0).compressed_offset);
        (&raw mut (*this).compressed_length).write((*_a0).compressed_length);
        (&raw mut (*this).uncompressed_size).write((*_a0).uncompressed_size);
        Constructor::construct(
            (&raw mut (*this).tables),
            ((&mut (*_a0).tables).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).ttc_fonts),
            ((&mut (*_a0).ttc_fonts).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).flavor).write(0_u32);
        (&raw mut (*this).header_version).write(0_u32);
        (&raw mut (*this).num_tables).write(0_u16);
        (&raw mut (*this).compressed_offset).write(0_u64);
        (&raw mut (*this).compressed_length).write(0_u32);
        (&raw mut (*this).uncompressed_size).write(0_u32);
        Constructor::construct((&raw mut (*this).tables), ());
        Constructor::construct((&raw mut (*this).ttc_fonts), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct WOFF2FontInfo_57 {
    pub num_glyphs: u16,
    pub index_format: u16,
    pub num_hmetrics: u16,
    pub x_mins: CxxVector<i16>,
    pub table_entry_by_tag: Map<u32, (u32, u32)>,
}
impl WOFF2FontInfo_57 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<WOFF2FontInfo_57>) {
        let _a0 = (_a0.as_ptr() as *mut WOFF2FontInfo_57);
        (&raw mut (*this).num_glyphs).write((*_a0).num_glyphs);
        (&raw mut (*this).index_format).write((*_a0).index_format);
        (&raw mut (*this).num_hmetrics).write((*_a0).num_hmetrics);
        Constructor::construct(
            (&raw mut (*this).x_mins),
            ((&mut (*_a0).x_mins).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).table_entry_by_tag),
            ((&raw mut ((*_a0).table_entry_by_tag)).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).num_glyphs).write(0_u16);
        (&raw mut (*this).index_format).write(0_u16);
        (&raw mut (*this).num_hmetrics).write(0_u16);
        Constructor::construct((&raw mut (*this).x_mins), ());
        (&raw mut (*this).table_entry_by_tag).write(Map::new());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct RebuildMetadata_58 {
    pub header_checksum: u32,
    pub font_infos: CxxVector<WOFF2FontInfo_57>,
    pub checksums: Map<(u32, u32), ((u32, u32), u32)>,
}
impl RebuildMetadata_58 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<RebuildMetadata_58>) {
        let _a0 = (_a0.as_ptr() as *mut RebuildMetadata_58);
        (&raw mut (*this).header_checksum).write((*_a0).header_checksum);
        Constructor::construct(
            (&raw mut (*this).font_infos),
            ((&mut (*_a0).font_infos).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).checksums),
            ((&raw mut ((*_a0).checksums)).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).header_checksum).write(0_u32);
        Constructor::construct((&raw mut (*this).font_infos), ());
        (&raw mut (*this).checksums).write(Map::new());
    }
}
pub unsafe fn WithSign_59(mut flag: i32, mut baseval: i32) -> i32 {
    return if (((flag) & (1)) != 0) {
        baseval
    } else {
        -baseval
    };
}
pub unsafe fn _SafeIntAddition_60(mut a: i32, mut b: i32, mut result: *mut i32) -> bool {
    if ((((((a) > (0)) && ((b) > ((<i32>::MAX) - (a))))
        || (((a) < (0)) && ((b) < ((<i32>::MIN) - (a))))) as i64)
        != 0)
    {
        return false;
    }
    (*result) = ((a) + (b));
    return true;
}
pub unsafe fn TripletDecode_61(
    mut flags_in: *const u8,
    mut in_: *const u8,
    mut in_size: usize,
    mut n_points: u32,
    mut result: *mut woff2_Point,
    mut in_bytes_consumed: *mut usize,
) -> bool {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    if ((((n_points as usize) > (in_size)) as i64) != 0) {
        return false;
    }
    let mut triplet_index: u32 = 0_u32;
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (n_points)) {
            'for_body: {
                let mut flag: u8 = (*flags_in.offset((i) as isize));
                let mut on_curve: bool = !(((flag as i32) >> (7)) != 0);
                flag = ((flag as i32) & 127) as u8;
                let mut n_data_bytes: u32 = 0_u32;
                if ((flag as i32) < (84)) {
                    n_data_bytes = 1_u32;
                } else if ((flag as i32) < (120)) {
                    n_data_bytes = 2_u32;
                } else if ((flag as i32) < (124)) {
                    n_data_bytes = 3_u32;
                } else {
                    n_data_bytes = 4_u32;
                }
                if (((((((triplet_index).wrapping_add(n_data_bytes)) as usize) > (in_size))
                    || (((triplet_index).wrapping_add(n_data_bytes)) < (triplet_index)))
                    as i64)
                    != 0)
                {
                    return false;
                }
                let mut dx: i32 = 0_i32;
                let mut dy: i32 = 0_i32;
                if ((flag as i32) < (10)) {
                    dx = 0;
                    dy = ({
                        let _flag: i32 = (flag as i32);
                        let _baseval: i32 = ((((flag as i32) & (14)) << (7))
                            + ((*in_.offset((triplet_index) as isize)) as i32));
                        WithSign_59(_flag, _baseval)
                    });
                } else if ((flag as i32) < (20)) {
                    dx = ({
                        let _flag: i32 = (flag as i32);
                        let _baseval: i32 = (((((flag as i32) - (10)) & (14)) << (7))
                            + ((*in_.offset((triplet_index) as isize)) as i32));
                        WithSign_59(_flag, _baseval)
                    });
                    dy = 0;
                } else if ((flag as i32) < (84)) {
                    let mut b0: i32 = ((flag as i32) - (20));
                    let mut b1: i32 = ((*in_.offset((triplet_index) as isize)) as i32);
                    dx = WithSign_59((flag as i32), (((1) + ((b0) & (48))) + ((b1) >> (4))));
                    dy = WithSign_59(
                        ((flag as i32) >> (1)),
                        (((1) + (((b0) & (12)) << (2))) + ((b1) & (15))),
                    );
                } else if ((flag as i32) < (120)) {
                    let mut b0: i32 = ((flag as i32) - (84));
                    dx = WithSign_59(
                        (flag as i32),
                        (((1) + (((b0) / (12)) << (8)))
                            + ((*in_.offset((triplet_index) as isize)) as i32)),
                    );
                    dy = WithSign_59(
                        ((flag as i32) >> (1)),
                        (((1) + ((((b0) % (12)) >> (2)) << (8)))
                            + ((*in_.offset(((triplet_index).wrapping_add(1_u32)) as isize))
                                as i32)),
                    );
                } else if ((flag as i32) < (124)) {
                    let mut b2: i32 =
                        ((*in_.offset(((triplet_index).wrapping_add(1_u32)) as isize)) as i32);
                    dx = WithSign_59(
                        (flag as i32),
                        ((((*in_.offset((triplet_index) as isize)) as i32) << (4)) + ((b2) >> (4))),
                    );
                    dy = WithSign_59(
                        ((flag as i32) >> (1)),
                        ((((b2) & (15)) << (8))
                            + ((*in_.offset(((triplet_index).wrapping_add(2_u32)) as isize))
                                as i32)),
                    );
                } else {
                    dx = WithSign_59(
                        (flag as i32),
                        ((((*in_.offset((triplet_index) as isize)) as i32) << (8))
                            + ((*in_.offset(((triplet_index).wrapping_add(1_u32)) as isize))
                                as i32)),
                    );
                    dy = WithSign_59(
                        ((flag as i32) >> (1)),
                        ((((*in_.offset(((triplet_index).wrapping_add(2_u32)) as isize)) as i32)
                            << (8))
                            + ((*in_.offset(((triplet_index).wrapping_add(3_u32)) as isize))
                                as i32)),
                    );
                }
                triplet_index = (triplet_index).wrapping_add(n_data_bytes);
                if !({
                    let _a: i32 = x;
                    let _result: *mut i32 = (&mut x as *mut i32);
                    _SafeIntAddition_60(_a, dx, _result)
                }) {
                    return false;
                }
                if !({
                    let _a: i32 = y;
                    let _result: *mut i32 = (&mut y as *mut i32);
                    _SafeIntAddition_60(_a, dy, _result)
                }) {
                    return false;
                }
                (*result.postfix_inc()) = woff2_Point {
                    x: x,
                    y: y,
                    on_curve: on_curve,
                };
            }
            i.prefix_inc();
        }
    }
    (*in_bytes_consumed) = (triplet_index as usize);
    return true;
}
pub unsafe fn StorePoints_62(
    mut n_points: u32,
    mut points: *const woff2_Point,
    mut n_contours: u32,
    mut instruction_length: u32,
    mut has_overlap_bit: bool,
    mut dst: *mut u8,
    mut dst_size: usize,
    mut glyph_size: *mut usize,
) -> bool {
    let mut flag_offset: u32 =
        (((((*std::cell::LazyCell::force_mut(&mut *&raw mut kEndPtsOfContoursOffset_51))
            .wrapping_add((((2_u32).wrapping_mul(n_contours)) as usize)))
        .wrapping_add(2_usize))
        .wrapping_add((instruction_length as usize))) as u32);
    let mut last_flag: i32 = -1_i32;
    let mut repeat_count: i32 = 0;
    let mut last_x: i32 = 0;
    let mut last_y: i32 = 0;
    let mut x_bytes: u32 = 0_u32;
    let mut y_bytes: u32 = 0_u32;
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (n_points)) {
            'for_body: {
                let point: *const woff2_Point = &(*points.offset((i) as isize));
                let mut flag: i32 = if (*point).on_curve {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfOnCurve_36))
                } else {
                    0
                };
                if (has_overlap_bit) && ((i) == (0_u32)) {
                    flag |= (*std::cell::LazyCell::force_mut(&mut *&raw mut kOverlapSimple_42));
                }
                let mut dx: i32 = (((*point).x) - (last_x));
                let mut dy: i32 = (((*point).y) - (last_y));
                if ((dx) == (0)) {
                    flag |= (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfThisXIsSame_40));
                } else if ((dx) > (-256_i32)) && ((dx) < (256)) {
                    flag |= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfXShort_37))
                        | (if ((dx) > (0)) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfThisXIsSame_40))
                        } else {
                            0
                        }));
                    x_bytes = (x_bytes).wrapping_add(1_u32);
                } else {
                    x_bytes = (x_bytes).wrapping_add(2_u32);
                }
                if ((dy) == (0)) {
                    flag |= (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfThisYIsSame_41));
                } else if ((dy) > (-256_i32)) && ((dy) < (256)) {
                    flag |= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfYShort_38))
                        | (if ((dy) > (0)) {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfThisYIsSame_41))
                        } else {
                            0
                        }));
                    y_bytes = (y_bytes).wrapping_add(1_u32);
                } else {
                    y_bytes = (y_bytes).wrapping_add(2_u32);
                }
                if ((flag) == (last_flag)) && ((repeat_count) != (255)) {
                    (*dst.offset(((flag_offset).wrapping_sub(1_u32)) as isize)) =
                        (((*dst.offset(((flag_offset).wrapping_sub(1_u32)) as isize)) as i32)
                            | (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfRepeat_39)))
                            as u8;
                    repeat_count.postfix_inc();
                } else {
                    if ((repeat_count) != (0)) {
                        if ((((flag_offset as usize) >= (dst_size)) as i64) != 0) {
                            return false;
                        }
                        (*dst.offset((flag_offset.postfix_inc()) as isize)) = (repeat_count as u8);
                    }
                    if ((((flag_offset as usize) >= (dst_size)) as i64) != 0) {
                        return false;
                    }
                    (*dst.offset((flag_offset.postfix_inc()) as isize)) = (flag as u8);
                    repeat_count = 0;
                }
                last_x = (*point).x;
                last_y = (*point).y;
                last_flag = flag;
            }
            i.prefix_inc();
        }
    }
    if ((repeat_count) != (0)) {
        if ((((flag_offset as usize) >= (dst_size)) as i64) != 0) {
            return false;
        }
        (*dst.offset((flag_offset.postfix_inc()) as isize)) = (repeat_count as u8);
    }
    let mut xy_bytes: u32 = (x_bytes).wrapping_add(y_bytes);
    if ((((((xy_bytes) < (x_bytes)) || (((flag_offset).wrapping_add(xy_bytes)) < (flag_offset)))
        || ((((flag_offset).wrapping_add(xy_bytes)) as usize) > (dst_size))) as i64)
        != 0)
    {
        return false;
    }
    let mut x_offset: i32 = (flag_offset as i32);
    let mut y_offset: i32 = (((flag_offset).wrapping_add(x_bytes)) as i32);
    last_x = 0;
    last_y = 0;
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (n_points)) {
            'for_body: {
                let mut dx: i32 = (((*points.offset((i) as isize)).x) - (last_x));
                if ((dx) == (0)) {
                } else if ((dx) > (-256_i32)) && ((dx) < (256)) {
                    (*dst.offset((x_offset.postfix_inc()) as isize)) = (((dx).abs()) as u8);
                } else {
                    x_offset = (Store16_32(dst, (x_offset as usize), dx) as i32);
                }
                last_x += dx;
                let mut dy: i32 = (((*points.offset((i) as isize)).y) - (last_y));
                if ((dy) == (0)) {
                } else if ((dy) > (-256_i32)) && ((dy) < (256)) {
                    (*dst.offset((y_offset.postfix_inc()) as isize)) = (((dy).abs()) as u8);
                } else {
                    y_offset = (Store16_32(dst, (y_offset as usize), dy) as i32);
                }
                last_y += dy;
            }
            i.prefix_inc();
        }
    }
    (*glyph_size) = (y_offset as usize);
    return true;
}
pub unsafe fn ComputeBbox_63(mut n_points: u32, mut points: *const woff2_Point, mut dst: *mut u8) {
    let mut x_min: i32 = 0;
    let mut y_min: i32 = 0;
    let mut x_max: i32 = 0;
    let mut y_max: i32 = 0;
    if ((n_points) > (0_u32)) {
        x_min = (*points.offset((0) as isize)).x;
        x_max = (*points.offset((0) as isize)).x;
        y_min = (*points.offset((0) as isize)).y;
        y_max = (*points.offset((0) as isize)).y;
    }
    {
        let mut i: u32 = 1_u32;
        'loop_: while ((i) < (n_points)) {
            'for_body: {
                let mut x: i32 = (*points.offset((i) as isize)).x;
                let mut y: i32 = (*points.offset((i) as isize)).y;
                x_min = (*{
                    let __a: *const _ = (&mut x);
                    let __b: *const _ = (&mut x_min);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
                x_max = (*{
                    let __a: *const _ = (&mut x);
                    let __b: *const _ = (&mut x_max);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
                y_min = (*{
                    let __a: *const _ = (&mut y);
                    let __b: *const _ = (&mut y_min);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
                y_max = (*{
                    let __a: *const _ = (&mut y);
                    let __b: *const _ = (&mut y_max);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
            }
            i.prefix_inc();
        }
    }
    let mut offset: usize = 2_usize;
    offset = Store16_32(dst, offset, x_min);
    offset = Store16_32(dst, offset, y_min);
    offset = Store16_32(dst, offset, x_max);
    offset = Store16_32(dst, offset, y_max);
}
pub unsafe fn SizeOfComposite_64(
    mut composite_stream: woff2_Buffer,
    mut size: *mut usize,
    mut have_instructions: *mut bool,
) -> bool {
    let mut start_offset: usize =
        woff2_Buffer::offset(LvalueRef::bind(&raw const composite_stream));
    let mut we_have_instructions: bool = false;
    let mut flags: u16 =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_MORE_COMPONENTS_45)) as u16);
    'loop_: while (((flags as i32)
        & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_MORE_COMPONENTS_45)))
        != 0)
    {
        if ((!(woff2_Buffer::ReadU16(
            LvalueRef::bind(&raw mut composite_stream),
            (&mut flags as *mut u16),
        )) as i64)
            != 0)
        {
            return false;
        }
        we_have_instructions = ((we_have_instructions as i32)
            | ((((flags as i32)
                & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_WE_HAVE_INSTRUCTIONS_48)))
                != (0)) as i32))
            != 0;
        let mut arg_size: usize = 2_usize;
        if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_ARG_1_AND_2_ARE_WORDS_43)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(4_usize);
        } else {
            arg_size = (arg_size).wrapping_add(2_usize);
        }
        if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_WE_HAVE_A_SCALE_44)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(2_usize);
        } else if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(4_usize);
        } else if (((flags as i32)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_WE_HAVE_A_TWO_BY_TWO_47)))
            != 0)
        {
            arg_size = (arg_size).wrapping_add(8_usize);
        }
        if ((!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut composite_stream), arg_size)) as i64)
            != 0)
        {
            return false;
        }
    }
    (*size) = (woff2_Buffer::offset(LvalueRef::bind(&raw const composite_stream)))
        .wrapping_sub(start_offset);
    (*have_instructions) = we_have_instructions;
    return true;
}
pub unsafe fn Pad4_65(mut out: *mut dyn woff2_WOFF2Out) -> bool {
    let mut zeroes: [u8; 3] = [0_u8, 0_u8, 0_u8];
    if ((((((*out).Size()).wrapping_add(3_usize)) < ((*out).Size())) as i64) != 0) {
        return false;
    }
    let mut pad_bytes: u32 =
        (((Round4_29(((*out).Size() as u64))).wrapping_sub(((*out).Size() as u64))) as u32);
    if ((pad_bytes) > (0_u32)) {
        if ((!((*out).Write_2(
            ((&mut zeroes as *mut [u8; 3]) as *const ::libc::c_void),
            (pad_bytes as usize),
        )) as i64)
            != 0)
        {
            return false;
        }
    }
    return true;
}
pub unsafe fn StoreLoca_66(
    loca_values: LvalueRef<Const<CxxVector<u32>>>,
    mut index_format: i32,
    mut checksum: *mut u32,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    let loca_values = (loca_values.as_ptr() as *const CxxVector<u32>);
    let loca_size: u64 = ((CxxVector::size((loca_values).bind_lvalue_const())) as u64);
    let offset_size: u64 = (if (index_format != 0) { 4 } else { 2 } as u64);
    if ((((((loca_size) << (2)) >> (2)) != (loca_size)) as i64) != 0) {
        return false;
    }
    object!(loca_content, (CxxVector<u8>), |loca_content| {
        Constructor::construct(
            (loca_content),
            (((loca_size).wrapping_mul(offset_size) as usize),),
        )
    });
    let mut dst: *mut u8 =
        (&mut (*CxxVector::element((&mut loca_content).bind_lvalue(), (0_usize))) as *mut u8);
    let mut offset: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((loca_values).bind_lvalue_const()))) {
            'for_body: {
                let mut value: u32 =
                    (*CxxVector::element_const((loca_values).bind_lvalue_const(), (i)));
                if (index_format != 0) {
                    offset = StoreU32_31(dst, offset, value);
                } else {
                    offset = Store16_32(dst, offset, (((value) >> (1)) as i32));
                }
            }
            i.prefix_inc();
        }
    }
    (*checksum) = ({
        let _buf: *const u8 =
            (&mut (*CxxVector::element((&mut loca_content).bind_lvalue(), (0_usize))) as *mut u8)
                .cast_const();
        let _size: usize = CxxVector::size((&mut loca_content).bind_lvalue_const());
        ComputeULongSum_26(_buf, _size)
    });
    if ((!({
        let _buf: *const ::libc::c_void =
            ((&mut (*CxxVector::element((&mut loca_content).bind_lvalue(), (0_usize))) as *mut u8)
                as *const ::libc::c_void);
        let _n: usize = CxxVector::size((&mut loca_content).bind_lvalue_const());
        (*out).Write_2(_buf, _n)
    }) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub unsafe fn ReconstructGlyf_67(
    mut data: *const u8,
    mut glyf_table: *mut woff2_Table,
    mut glyf_checksum: *mut u32,
    mut loca_table: *mut woff2_Table,
    mut loca_checksum: *mut u32,
    mut info: *mut WOFF2FontInfo_57,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    object!(
        file,
        woff2_Buffer::constructor_1(data, ((*glyf_table).transform_length as usize))
    );
    let mut version: u16 = 0_u16;
    object!(substreams, (CxxVector<(*const u8, u64)>), |substreams| {
        Constructor::construct(
            (substreams),
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumSubStreams_68)) as usize),),
        )
    });
    let glyf_start: usize = (*out).Size();
    if ((!(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut file), (&mut version as *mut u16)))
        as i64)
        != 0)
    {
        return false;
    }
    let mut flags: u16 = 0_u16;
    if ((!(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut file), (&mut flags as *mut u16))) as i64)
        != 0)
    {
        return false;
    }
    let mut has_overlap_bitmap: bool = (((flags as i32)
        & (*std::cell::LazyCell::force_mut(&mut *&raw mut FLAG_OVERLAP_SIMPLE_BITMAP_49)))
        != 0);
    if ((((!(woff2_Buffer::ReadU16(
        LvalueRef::bind(&raw mut file),
        (&mut (*info).num_glyphs as *mut u16),
    ))) || (!(woff2_Buffer::ReadU16(
        LvalueRef::bind(&raw mut file),
        (&mut (*info).index_format as *mut u16),
    )))) as i64)
        != 0)
    {
        return false;
    }
    let mut expected_loca_dst_length: u32 = ((if ((*info).index_format != 0) { 4 } else { 2 })
        as u32)
        .wrapping_mul((((*info).num_glyphs as u32).wrapping_add(1_u32)));
    if (((((*loca_table).dst_length) != (expected_loca_dst_length)) as i64) != 0) {
        return false;
    }
    let mut offset: u32 = ((((2)
        + (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumSubStreams_68)))
        * (4)) as u32);
    if ((((offset) > ((*glyf_table).transform_length)) as i64) != 0) {
        return false;
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumSubStreams_68))) {
            'for_body: {
                let mut substream_size: u32 = 0_u32;
                if ((!(woff2_Buffer::ReadU32(
                    LvalueRef::bind(&raw mut file),
                    (&mut substream_size as *mut u32),
                )) as i64)
                    != 0)
                {
                    return false;
                }
                if ((((substream_size) > (((*glyf_table).transform_length).wrapping_sub(offset)))
                    as i64)
                    != 0)
                {
                    return false;
                }
                {
                    temporary!(__tmp_3: (*const u8, u32) = ZeroInitialization::zero_init());
                    match ((temporary!(
                        __tmp_3 = ((data.offset((offset) as isize)), (substream_size))
                    ) as *mut (*const u8, u32)),)
                    {
                        (__tmp_2,) => AssignableFrom::assign_from(
                            (&mut *CxxVector::element(
                                (&mut substreams).bind_lvalue(),
                                (i as usize),
                            ))
                                .bind_lvalue(),
                            (__tmp_2).bind_rvalue(),
                        )
                        .as_ptr(),
                    }
                };
                offset = (offset).wrapping_add(substream_size);
            }
            i.prefix_inc();
        }
    }
    object!(
        n_contour_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (0_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (0_usize))).1) as usize)
        )
    );
    object!(
        n_points_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (1_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (1_usize))).1) as usize)
        )
    );
    object!(
        flag_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (2_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (2_usize))).1) as usize)
        )
    );
    object!(
        glyph_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (3_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (3_usize))).1) as usize)
        )
    );
    object!(
        composite_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (4_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (4_usize))).1) as usize)
        )
    );
    object!(
        bbox_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (5_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (5_usize))).1) as usize)
        )
    );
    object!(
        instruction_stream,
        woff2_Buffer::constructor_1(
            (*CxxVector::element((&mut substreams).bind_lvalue(), (6_usize))).0,
            (((*CxxVector::element((&mut substreams).bind_lvalue(), (6_usize))).1) as usize)
        )
    );
    let mut overlap_bitmap: *const u8 = std::ptr::null();
    let mut overlap_bitmap_length: u32 = 0_u32;
    if has_overlap_bitmap {
        overlap_bitmap_length = (((((*info).num_glyphs as i32) + (7)) >> (3)) as u32);
        overlap_bitmap = data.offset((offset) as isize);
        if ((((overlap_bitmap_length) > (((*glyf_table).transform_length).wrapping_sub(offset)))
            as i64)
            != 0)
        {
            return false;
        }
    }
    object!(loca_values, (CxxVector<u32>), |loca_values| {
        Constructor::construct(
            (loca_values),
            (((((*info).num_glyphs as i32) + (1)) as usize),),
        )
    });
    object!(n_points_vec, (CxxVector<u32>), |n_points_vec| {
        Constructor::construct((n_points_vec), ())
    });
    let mut points: Option<Box<[woff2_Point]>> = None;
    let _dtor_points = DestroyGuard::new(&raw mut points);
    let mut points_size: usize = 0_usize;
    let mut bbox_bitmap: *const u8 = woff2_Buffer::buffer(LvalueRef::bind(&raw const bbox_stream));
    let mut bitmap_length: u32 = ((((((*info).num_glyphs as i32) + (31)) >> (5)) << (2)) as u32);
    if !(woff2_Buffer::Skip(
        LvalueRef::bind(&raw mut bbox_stream),
        (bitmap_length as usize),
    )) {
        return false;
    }
    let mut glyph_buf_size: usize =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kDefaultGlyphBuf_53));
    let mut glyph_buf: Option<Box<[u8]>> = Some(Box::from_raw(
        (Box::leak((0..glyph_buf_size).map(|_| 0_u8).collect::<Box<[u8]>>())),
    ));
    let _dtor_glyph_buf = DestroyGuard::new(&raw mut glyph_buf);
    CxxVector::resize(
        (&mut (*info).x_mins).bind_lvalue(),
        ((*info).num_glyphs as usize),
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < ((*info).num_glyphs as u32)) {
            'for_body: {
                let mut glyph_size: usize = 0_usize;
                let mut n_contours: u16 = 0_u16;
                let mut have_bbox: bool = false;
                if ((((*bbox_bitmap.offset(((i) >> (3)) as isize)) as i32)
                    & ((128) >> ((i) & (7_u32))))
                    != 0)
                {
                    have_bbox = true;
                }
                if ((!(woff2_Buffer::ReadU16(
                    LvalueRef::bind(&raw mut n_contour_stream),
                    (&mut n_contours as *mut u16),
                )) as i64)
                    != 0)
                {
                    return false;
                }
                if ((n_contours as i32) == (65535)) {
                    let mut have_instructions: bool = false;
                    let mut instruction_size: u32 = 0_u32;
                    if ((!(have_bbox) as i64) != 0) {
                        return false;
                    }
                    let mut composite_size: usize = 0_usize;
                    if ((!(SizeOfComposite_64(
                        composite_stream,
                        (&mut composite_size as *mut usize),
                        (&mut have_instructions as *mut bool),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if have_instructions {
                        if ((!(Read255UShort_12(
                            (&mut glyph_stream as *mut woff2_Buffer),
                            (&mut instruction_size as *mut u32),
                        )) as i64)
                            != 0)
                        {
                            return false;
                        }
                    }
                    let mut size_needed: usize = ((12_usize).wrapping_add(composite_size))
                        .wrapping_add((instruction_size as usize));
                    if ((((glyph_buf_size) < (size_needed)) as i64) != 0) {
                        (glyph_buf) = Some(Box::from_raw(
                            (Box::leak((0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>())),
                        ));
                        glyph_buf_size = size_needed;
                    }
                    glyph_size = Store16_32(
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        glyph_size,
                        (n_contours as i32),
                    );
                    if ((!(woff2_Buffer::Read(
                        LvalueRef::bind(&raw mut bbox_stream),
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                            .offset((glyph_size) as isize),
                        8_usize,
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    glyph_size = (glyph_size).wrapping_add(8_usize);
                    if ((!(woff2_Buffer::Read(
                        LvalueRef::bind(&raw mut composite_stream),
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                            .offset((glyph_size) as isize),
                        composite_size,
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    glyph_size = (glyph_size).wrapping_add(composite_size);
                    if have_instructions {
                        glyph_size = Store16_32(
                            (glyph_buf)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                            glyph_size,
                            (instruction_size as i32),
                        );
                        if ((!(woff2_Buffer::Read(
                            LvalueRef::bind(&raw mut instruction_stream),
                            (glyph_buf)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                                .offset((glyph_size) as isize),
                            (instruction_size as usize),
                        )) as i64)
                            != 0)
                        {
                            return false;
                        }
                        glyph_size = (glyph_size).wrapping_add((instruction_size as usize));
                    }
                } else if ((n_contours as i32) > (0)) {
                    CxxVector::clear((&mut n_points_vec).bind_lvalue());
                    let mut total_n_points: u32 = 0_u32;
                    let mut n_points_contour: u32 = 0_u32;
                    {
                        let mut j: u32 = 0_u32;
                        'loop_: while ((j) < (n_contours as u32)) {
                            'for_body: {
                                if ((!(Read255UShort_12(
                                    (&mut n_points_stream as *mut woff2_Buffer),
                                    (&mut n_points_contour as *mut u32),
                                )) as i64)
                                    != 0)
                                {
                                    return false;
                                }
                                CxxVector::push_back(
                                    (&mut n_points_vec).bind_lvalue(),
                                    (&mut n_points_contour).bind_lvalue_const(),
                                );
                                if (((((total_n_points).wrapping_add(n_points_contour))
                                    < (total_n_points))
                                    as i64)
                                    != 0)
                                {
                                    return false;
                                }
                                total_n_points = (total_n_points).wrapping_add(n_points_contour);
                            }
                            j.prefix_inc();
                        }
                    }
                    let mut flag_size: u32 = total_n_points;
                    if ((((flag_size as usize)
                        > ((woff2_Buffer::length(LvalueRef::bind(&raw const flag_stream)))
                            .wrapping_sub(woff2_Buffer::offset(LvalueRef::bind(
                                &raw const flag_stream,
                            ))))) as i64)
                        != 0)
                    {
                        return false;
                    }
                    let mut flags_buf: *const u8 =
                        woff2_Buffer::buffer(LvalueRef::bind(&raw const flag_stream)).offset(
                            (woff2_Buffer::offset(LvalueRef::bind(&raw const flag_stream)))
                                as isize,
                        );
                    let mut triplet_buf: *const u8 =
                        woff2_Buffer::buffer(LvalueRef::bind(&raw const glyph_stream)).offset(
                            (woff2_Buffer::offset(LvalueRef::bind(&raw const glyph_stream)))
                                as isize,
                        );
                    let mut triplet_size: usize =
                        (woff2_Buffer::length(LvalueRef::bind(&raw const glyph_stream)))
                            .wrapping_sub(woff2_Buffer::offset(LvalueRef::bind(
                                &raw const glyph_stream,
                            )));
                    let mut triplet_bytes_consumed: usize = 0_usize;
                    if ((points_size) < (total_n_points as usize)) {
                        points_size = (total_n_points as usize);
                        (points) = Some(Box::from_raw(
                            (Box::leak(
                                (0..points_size)
                                    .map(|_| <woff2_Point>::default())
                                    .collect::<Box<[woff2_Point]>>(),
                            )),
                        ));
                    }
                    if ((!(TripletDecode_61(
                        flags_buf,
                        triplet_buf,
                        triplet_size,
                        total_n_points,
                        (points)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        (&mut triplet_bytes_consumed as *mut usize),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!(woff2_Buffer::Skip(
                        LvalueRef::bind(&raw mut flag_stream),
                        (flag_size as usize),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!(woff2_Buffer::Skip(
                        LvalueRef::bind(&raw mut glyph_stream),
                        triplet_bytes_consumed,
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    let mut instruction_size: u32 = 0_u32;
                    if ((!(Read255UShort_12(
                        (&mut glyph_stream as *mut woff2_Buffer),
                        (&mut instruction_size as *mut u32),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if (((((total_n_points) >= (((1) << (27)) as u32))
                        || ((instruction_size) >= (((1) << (30)) as u32)))
                        as i64)
                        != 0)
                    {
                        return false;
                    }
                    let mut size_needed: usize = ((((((12) + ((2) * (n_contours as i32))) as u32)
                        .wrapping_add((5_u32).wrapping_mul(total_n_points)))
                    .wrapping_add(instruction_size))
                        as usize);
                    if ((((glyph_buf_size) < (size_needed)) as i64) != 0) {
                        (glyph_buf) = Some(Box::from_raw(
                            (Box::leak((0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>())),
                        ));
                        glyph_buf_size = size_needed;
                    }
                    glyph_size = Store16_32(
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        glyph_size,
                        (n_contours as i32),
                    );
                    if have_bbox {
                        if ((!(woff2_Buffer::Read(
                            LvalueRef::bind(&raw mut bbox_stream),
                            (glyph_buf)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                                .offset((glyph_size) as isize),
                            8_usize,
                        )) as i64)
                            != 0)
                        {
                            return false;
                        }
                    } else {
                        ComputeBbox_63(
                            total_n_points,
                            ((points)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()))
                            .cast_const(),
                            (glyph_buf)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        );
                    }
                    glyph_size = (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kEndPtsOfContoursOffset_51,
                    ));
                    let mut end_point: i32 = -1_i32;
                    {
                        let mut contour_ix: u32 = 0_u32;
                        'loop_: while ((contour_ix) < (n_contours as u32)) {
                            'for_body: {
                                end_point = ((end_point as u32).wrapping_add(
                                    (*CxxVector::element(
                                        (&mut n_points_vec).bind_lvalue(),
                                        (contour_ix as usize),
                                    )),
                                )) as i32;
                                if ((((end_point) >= (65536)) as i64) != 0) {
                                    return false;
                                }
                                glyph_size = Store16_32(
                                    (glyph_buf)
                                        .as_deref_mut()
                                        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                                    glyph_size,
                                    end_point,
                                );
                            }
                            contour_ix.prefix_inc();
                        }
                    }
                    glyph_size = Store16_32(
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        glyph_size,
                        (instruction_size as i32),
                    );
                    if ((!(woff2_Buffer::Read(
                        LvalueRef::bind(&raw mut instruction_stream),
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                            .offset((glyph_size) as isize),
                        (instruction_size as usize),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    glyph_size = (glyph_size).wrapping_add((instruction_size as usize));
                    let mut has_overlap_bit: bool = (has_overlap_bitmap)
                        && ((((*overlap_bitmap.offset(((i) >> (3)) as isize)) as i32)
                            & ((128) >> ((i) & (7_u32))))
                            != 0);
                    if ((!(StorePoints_62(
                        total_n_points,
                        ((points)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()))
                        .cast_const(),
                        (n_contours as u32),
                        instruction_size,
                        has_overlap_bit,
                        (glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()),
                        glyph_buf_size,
                        (&mut glyph_size as *mut usize),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    if ((have_bbox as i64) != 0) {
                        libc::fprintf(
                            c_stderr() as *mut ::libc::FILE,
                            c"Empty glyph has a bbox\n".as_ptr() as *const libc::c_char,
                        );
                        return false;
                    }
                }
                (*CxxVector::element((&mut loca_values).bind_lvalue(), (i as usize))) =
                    ((((*out).Size()).wrapping_sub(glyf_start)) as u32);
                if ((!((*out).Write_2(
                    ((glyph_buf)
                        .as_deref_mut()
                        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                        as *const ::libc::c_void),
                    glyph_size,
                )) as i64)
                    != 0)
                {
                    return false;
                }
                if ((!(Pad4_65(out)) as i64) != 0) {
                    return false;
                }
                {
                    let __tmp_4 = ComputeULongSum_26(
                        ((glyph_buf)
                            .as_deref_mut()
                            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr()))
                        .cast_const(),
                        glyph_size,
                    );
                    (*glyf_checksum) = (*glyf_checksum).wrapping_add(__tmp_4)
                };
                if ((n_contours as i32) > (0)) {
                    object!(
                        x_min_buf,
                        woff2_Buffer::constructor_1(
                            ((glyph_buf)
                                .as_deref_mut()
                                .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
                                .offset((2) as isize))
                            .cast_const(),
                            2_usize
                        )
                    );
                    if ((!(woff2_Buffer::ReadS16(
                        LvalueRef::bind(&raw mut x_min_buf),
                        (&mut (*CxxVector::element(
                            (&mut (*info).x_mins).bind_lvalue(),
                            (i as usize),
                        )) as *mut i16),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                }
            }
            i.prefix_inc();
        }
    }
    (*glyf_table).dst_length =
        ((((*out).Size()).wrapping_sub(((*glyf_table).dst_offset as usize))) as u32);
    (*loca_table).dst_offset = ((*out).Size() as u32);
    (*CxxVector::element(
        (&mut loca_values).bind_lvalue(),
        ((*info).num_glyphs as usize),
    )) = (*glyf_table).dst_length;
    if ((!(StoreLoca_66(
        LvalueRef::bind(&loca_values),
        ((*info).index_format as i32),
        loca_checksum,
        out,
    )) as i64)
        != 0)
    {
        return false;
    }
    (*loca_table).dst_length =
        ((((*out).Size()).wrapping_sub(((*loca_table).dst_offset as usize))) as u32);
    return true;
}
pub unsafe fn FindTable_69(
    mut tables: *mut CxxVector<*mut woff2_Table>,
    mut tag: u32,
) -> *mut woff2_Table {
    {
        let mut __begin2: RandomAccessIterator<*mut woff2_Table> =
            CxxVector::begin((tables).bind_lvalue());
        let mut __end2: RandomAccessIterator<*mut woff2_Table> =
            CxxVector::end((tables).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut table: *mut woff2_Table =
                (*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                    as *mut *mut woff2_Table));
            if (((*table).tag) == (tag)) {
                return table;
            }
        }
    }
    return std::ptr::null_mut();
}
pub unsafe fn ReadNumHMetrics_70(
    mut data: *const u8,
    mut data_size: usize,
    mut num_hmetrics: *mut u16,
) -> bool {
    object!(buffer, woff2_Buffer::constructor_1(data, data_size));
    if ((((!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut buffer), 34_usize)))
        || (!(woff2_Buffer::ReadU16(LvalueRef::bind(&raw mut buffer), num_hmetrics))))
        as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub unsafe fn ReconstructTransformedHmtx_71(
    mut transformed_buf: *const u8,
    mut transformed_size: usize,
    mut num_glyphs: u16,
    mut num_hmetrics: u16,
    x_mins: LvalueRef<Const<CxxVector<i16>>>,
    mut checksum: *mut u32,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    let x_mins = (x_mins.as_ptr() as *const CxxVector<i16>);
    object!(
        hmtx_buff_in,
        woff2_Buffer::constructor_1(transformed_buf, transformed_size)
    );
    let mut hmtx_flags: u8 = 0_u8;
    if ((!(woff2_Buffer::ReadU8(
        LvalueRef::bind(&raw mut hmtx_buff_in),
        (&mut hmtx_flags as *mut u8),
    )) as i64)
        != 0)
    {
        return false;
    }
    object!(advance_widths, (CxxVector<u16>), |advance_widths| {
        Constructor::construct((advance_widths), ())
    });
    object!(lsbs, (CxxVector<i16>), |lsbs| Constructor::construct(
        (lsbs),
        ()
    ));
    let mut has_proportional_lsbs: bool = (((hmtx_flags as i32) & (1)) == (0));
    let mut has_monospace_lsbs: bool = (((hmtx_flags as i32) & (2)) == (0));
    if (((hmtx_flags as i32) & (252)) != (0)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Illegal hmtx flags; bits 2-7 must be 0\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    if (has_proportional_lsbs) && (has_monospace_lsbs) {
        return false;
    }
    assert!(((CxxVector::size((x_mins).bind_lvalue_const())) == (num_glyphs as usize)));
    if ((((num_hmetrics as i32) > (num_glyphs as i32)) as i64) != 0) {
        return false;
    }
    if ((((num_hmetrics as i32) < (1)) as i64) != 0) {
        return false;
    }
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < (num_hmetrics as i32)) {
            'for_body: {
                let mut advance_width: u16 = 0_u16;
                if ((!(woff2_Buffer::ReadU16(
                    LvalueRef::bind(&raw mut hmtx_buff_in),
                    (&mut advance_width as *mut u16),
                )) as i64)
                    != 0)
                {
                    return false;
                }
                CxxVector::push_back(
                    (&mut advance_widths).bind_lvalue(),
                    (&mut advance_width).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < (num_hmetrics as i32)) {
            'for_body: {
                let mut lsb: i16 = 0_i16;
                if has_proportional_lsbs {
                    if ((!(woff2_Buffer::ReadS16(
                        LvalueRef::bind(&raw mut hmtx_buff_in),
                        (&mut lsb as *mut i16),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    lsb = (*CxxVector::element_const((x_mins).bind_lvalue_const(), (i as usize)));
                }
                CxxVector::push_back((&mut lsbs).bind_lvalue(), (&mut lsb).bind_lvalue_const());
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: u16 = num_hmetrics;
        'loop_: while ((i as i32) < (num_glyphs as i32)) {
            'for_body: {
                let mut lsb: i16 = 0_i16;
                if has_monospace_lsbs {
                    if ((!(woff2_Buffer::ReadS16(
                        LvalueRef::bind(&raw mut hmtx_buff_in),
                        (&mut lsb as *mut i16),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    lsb = (*CxxVector::element_const((x_mins).bind_lvalue_const(), (i as usize)));
                }
                CxxVector::push_back((&mut lsbs).bind_lvalue(), (&mut lsb).bind_lvalue_const());
            }
            i.postfix_inc();
        }
    }
    let mut hmtx_output_size: u32 =
        ((((2) * (num_glyphs as i32)) + ((2) * (num_hmetrics as i32))) as u32);
    object!(hmtx_table, (CxxVector<u8>), |hmtx_table| {
        Constructor::construct((hmtx_table), ((hmtx_output_size as usize),))
    });
    let mut dst: *mut u8 =
        (&mut (*CxxVector::element((&mut hmtx_table).bind_lvalue(), (0_usize))) as *mut u8);
    let mut dst_offset: usize = 0_usize;
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (num_glyphs as u32)) {
            'for_body: {
                if ((i) < (num_hmetrics as u32)) {
                    Store16_34(
                        ((*CxxVector::element((&mut advance_widths).bind_lvalue(), (i as usize)))
                            as i32),
                        (&mut dst_offset as *mut usize),
                        dst,
                    );
                }
                Store16_34(
                    ((*CxxVector::element((&mut lsbs).bind_lvalue(), (i as usize))) as i32),
                    (&mut dst_offset as *mut usize),
                    dst,
                );
            }
            i.postfix_inc();
        }
    }
    (*checksum) = ComputeULongSum_26(
        (&mut (*CxxVector::element((&mut hmtx_table).bind_lvalue(), (0_usize))) as *mut u8)
            .cast_const(),
        (hmtx_output_size as usize),
    );
    if ((!((*out).Write_2(
        ((&mut (*CxxVector::element((&mut hmtx_table).bind_lvalue(), (0_usize))) as *mut u8)
            as *const ::libc::c_void),
        (hmtx_output_size as usize),
    )) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub unsafe fn Woff2Uncompress_72(
    mut dst_buf: *mut u8,
    mut dst_size: usize,
    mut src_buf: *const u8,
    mut src_size: usize,
) -> bool {
    let mut uncompressed_size: usize = dst_size;
    let mut result: BrotliDecoderResult = BrotliDecoderDecompress(
        (src_size),
        (src_buf),
        (&mut uncompressed_size as *mut usize),
        (dst_buf),
    );
    if (((((result as i32) != ((BROTLI_DECODER_RESULT_SUCCESS) as i32))
        || ((uncompressed_size) != (dst_size))) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub unsafe fn ReadTableDirectory_73(
    mut file: *mut woff2_Buffer,
    mut tables: *mut CxxVector<woff2_Table>,
    mut num_tables: usize,
) -> bool {
    let mut src_offset: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_tables)) {
            'for_body: {
                let mut table: *mut woff2_Table =
                    (&mut (*CxxVector::element((tables).bind_lvalue(), (i))) as *mut woff2_Table);
                let mut flag_byte: u8 = 0_u8;
                if ((!(woff2_Buffer::ReadU8(
                    LvalueRef::bind(&raw mut (*file)),
                    (&mut flag_byte as *mut u8),
                )) as i64)
                    != 0)
                {
                    return false;
                }
                let mut tag: u32 = 0_u32;
                if (((flag_byte as i32) & (63)) == (63)) {
                    if ((!(woff2_Buffer::ReadU32(
                        LvalueRef::bind(&raw mut (*file)),
                        (&mut tag as *mut u32),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    tag = (*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownTags_8))
                        [((flag_byte as i32) & (63)) as usize];
                }
                let mut flags: u32 = 0_u32;
                let mut xform_version: u8 = ((((flag_byte as i32) >> (6)) & (3)) as u8);
                if ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)))
                    || ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                {
                    if ((xform_version as i32) == (0)) {
                        flags |= (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kWoff2FlagsTransform_21,
                        ));
                    }
                } else if ((xform_version as i32) != (0)) {
                    flags |=
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21));
                }
                flags |= (xform_version as u32);
                let mut dst_length: u32 = 0_u32;
                if ((!(ReadBase128_17(file, (&mut dst_length as *mut u32))) as i64) != 0) {
                    return false;
                }
                let mut transform_length: u32 = dst_length;
                if (((flags)
                    & (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21)))
                    != (0_u32))
                {
                    if ((!(ReadBase128_17(file, (&mut transform_length as *mut u32))) as i64) != 0)
                    {
                        return false;
                    }
                    if (((((tag)
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                        && (transform_length != 0)) as i64)
                        != 0)
                    {
                        return false;
                    }
                }
                if (((((src_offset).wrapping_add(transform_length)) < (src_offset)) as i64) != 0) {
                    return false;
                }
                (*table).src_offset = src_offset;
                (*table).src_length = transform_length;
                src_offset = (src_offset).wrapping_add(transform_length);
                (*table).tag = tag;
                (*table).flags = flags;
                (*table).transform_length = transform_length;
                (*table).dst_length = dst_length;
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn StoreOffsetTable_74(
    mut result: *mut u8,
    mut offset: usize,
    mut flavor: u32,
    mut num_tables: u16,
) -> usize {
    offset = StoreU32_31(result, offset, flavor);
    offset = Store16_32(result, offset, (num_tables as i32));
    let mut max_pow2: u32 = 0_u32;
    'loop_: while (((1_u32) << ((max_pow2).wrapping_add(1_u32))) <= (num_tables as u32)) {
        max_pow2.postfix_inc();
    }
    let output_search_range: u16 = ((((1_u32) << (max_pow2)) << (4)) as u16);
    offset = Store16_32(result, offset, (output_search_range as i32));
    offset = Store16_32(result, offset, (max_pow2 as i32));
    offset = Store16_32(
        result,
        offset,
        (((num_tables as i32) << (4)) - (output_search_range as i32)),
    );
    return offset;
}
pub unsafe fn StoreTableEntry_75(mut result: *mut u8, mut offset: u32, mut tag: u32) -> usize {
    offset = (StoreU32_31(result, (offset as usize), tag) as u32);
    offset = (StoreU32_31(result, (offset as usize), 0_u32) as u32);
    offset = (StoreU32_31(result, (offset as usize), 0_u32) as u32);
    offset = (StoreU32_31(result, (offset as usize), 0_u32) as u32);
    return (offset as usize);
}
pub unsafe fn ComputeOffsetToFirstTable_76(hdr: LvalueRef<Const<WOFF2Header_56>>) -> u64 {
    let hdr = (hdr.as_ptr() as *const WOFF2Header_56);
    let mut offset: u64 =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntHeaderSize_23)) as u64).wrapping_add(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntEntrySize_24)) as u64)
                .wrapping_mul(((*hdr).num_tables as u64)),
        );
    if ((*hdr).header_version != 0) {
        offset = (({
            let _header_version: u32 = (*hdr).header_version;
            let _num_fonts: u32 =
                ((CxxVector::size((&(*hdr).ttc_fonts).bind_lvalue_const())) as u32);
            CollectionHeaderSize_27(_header_version, _num_fonts)
        }) as u64)
            .wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntHeaderSize_23)) as u64)
                    .wrapping_mul(
                        (CxxVector::size((&(*hdr).ttc_fonts).bind_lvalue_const()) as u64),
                    ),
            );
        {
            let mut __begin3: RandomAccessIterator<TtcFont_55> =
                CxxVector::begin_const((&(*hdr).ttc_fonts).bind_lvalue_const());
            let mut __end3: RandomAccessIterator<TtcFont_55> =
                CxxVector::end_const((&(*hdr).ttc_fonts).bind_lvalue_const());
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let ttc_font: *const TtcFont_55 =
                    &(*((Indirection::indirection((&mut __begin3).bind_lvalue_const())).as_ptr()
                        as *const TtcFont_55));
                offset = (offset).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kSfntEntrySize_24)) as u64)
                        .wrapping_mul(
                            (CxxVector::size((&(*ttc_font).table_indices).bind_lvalue_const())
                                as u64),
                        ),
                );
            }
        }
    }
    return offset;
}
pub unsafe fn Tables_77(
    __return: *mut CxxVector<*mut woff2_Table>,
    mut hdr: *mut WOFF2Header_56,
    mut font_index: usize,
) {
    object!(tables, (CxxVector<*mut woff2_Table>), |tables| {
        Constructor::construct((tables), ())
    });
    if (((*hdr).header_version as i64) != 0) {
        {
            let __range3: *mut CxxVector<u16> =
                &mut (*CxxVector::element((&mut (*hdr).ttc_fonts).bind_lvalue(), (font_index)))
                    .table_indices;
            let mut __begin3: RandomAccessIterator<u16> =
                CxxVector::begin((__range3).bind_lvalue());
            let mut __end3: RandomAccessIterator<u16> = CxxVector::end((__range3).bind_lvalue());
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let mut index: u16 =
                    (*((Indirection::indirection((&mut __begin3).bind_lvalue_const())).as_ptr()
                        as *mut u16));
                CxxVector::push_back_rvalue(
                    (&mut tables).bind_lvalue(),
                    (&mut (&mut (*CxxVector::element(
                        (&mut (*hdr).tables).bind_lvalue(),
                        (index as usize),
                    )) as *mut woff2_Table))
                        .bind_rvalue(),
                );
            }
        }
    } else {
        {
            let mut __begin3: RandomAccessIterator<woff2_Table> =
                CxxVector::begin((&mut (*hdr).tables).bind_lvalue());
            let mut __end3: RandomAccessIterator<woff2_Table> =
                CxxVector::end((&mut (*hdr).tables).bind_lvalue());
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let table: *mut woff2_Table = &mut (*((Indirection::indirection(
                    (&mut __begin3).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut woff2_Table));
                {
                    temporary!(__tmp_5: *mut woff2_Table = ZeroInitialization::zero_init());
                    CxxVector::push_back_rvalue(
                        (&mut tables).bind_lvalue(),
                        (temporary!(__tmp_5 = (table))).bind_rvalue(),
                    )
                };
            }
        }
    }
    Constructor::construct((__return), ((&mut tables).bind_rvalue(),));
    return;
}
pub unsafe fn ReconstructFont_78(
    mut transformed_buf: *mut u8,
    transformed_buf_size: u32,
    mut metadata: *mut RebuildMetadata_58,
    mut hdr: *mut WOFF2Header_56,
    mut font_index: usize,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    let mut dest_offset: usize = (*out).Size();
    let mut table_entry: [u8; 12] = [0_u8; 12];
    let mut info: *mut WOFF2FontInfo_57 =
        (&mut (*CxxVector::element((&mut (*metadata).font_infos).bind_lvalue(), (font_index)))
            as *mut WOFF2FontInfo_57);
    object!(tables, (CxxVector<*mut woff2_Table>), |tables| Tables_77(
        tables, hdr, font_index,
    ));
    let mut glyf_table: *const woff2_Table = (FindTable_69(
        (&mut tables as *mut CxxVector<*mut woff2_Table>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
    ))
    .cast_const();
    let mut loca_table: *const woff2_Table = (FindTable_69(
        (&mut tables as *mut CxxVector<*mut woff2_Table>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
    ))
    .cast_const();
    if ((((!(glyf_table).is_null() as i32) != (!(loca_table).is_null() as i32)) as i64) != 0) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Cannot have just one of glyf/loca\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    if !((glyf_table).is_null()) {
        if ((((((*glyf_table).flags)
            & (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21)))
            != (((*loca_table).flags)
                & (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2FlagsTransform_21))))
            as i64)
            != 0)
        {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Cannot transform just one of glyf/loca\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
    }
    let mut font_checksum: u32 = (*metadata).header_checksum;
    if ((*hdr).header_version != 0) {
        font_checksum = (*CxxVector::element((&mut (*hdr).ttc_fonts).bind_lvalue(), (font_index)))
            .header_checksum;
    }
    let mut loca_checksum: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut tables).bind_lvalue_const()))) {
            'for_body: {
                let table: *mut woff2_Table =
                    &mut (*(*CxxVector::element((&mut tables).bind_lvalue(), (i))));
                let mut checksum_key: (u32, u32) = (((*table).tag), ((*table).src_offset));
                let mut reused: bool = NotEqualComparable::is_not_equal(
                    (&mut (((*metadata).checksums).find(&(checksum_key)))).bind_lvalue_const(),
                    (&mut (((*metadata).checksums).end())).bind_lvalue_const(),
                );
                if (((((font_index) == (0_usize)) && (reused)) as i64) != 0) {
                    return false;
                }
                if ((((((*table).src_offset as u64).wrapping_add(((*table).src_length as u64)))
                    > (transformed_buf_size as u64)) as i64)
                    != 0)
                {
                    return false;
                }
                if (((*table).tag)
                    == (*std::cell::LazyCell::force_mut(&mut *&raw mut kHheaTableTag_6)))
                {
                    if !({
                        let _data: *const u8 =
                            (transformed_buf.offset(((*table).src_offset) as isize)).cast_const();
                        let _data_size: usize = ((*table).src_length as usize);
                        ReadNumHMetrics_70(
                            _data,
                            _data_size,
                            (&mut (*info).num_hmetrics as *mut u16),
                        )
                    }) {
                        return false;
                    }
                }
                let mut checksum: u32 = 0_u32;
                if !(reused) {
                    if ((((*table).flags)
                        & (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kWoff2FlagsTransform_21,
                        )))
                        != (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kWoff2FlagsTransform_21,
                        )))
                    {
                        if (((*table).tag)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)))
                        {
                            if (((((*table).src_length) < (12_u32)) as i64) != 0) {
                                return false;
                            }
                            StoreU32_31(
                                transformed_buf.offset(((*table).src_offset) as isize),
                                8_usize,
                                0_u32,
                            );
                        }
                        (*table).dst_offset = (dest_offset as u32);
                        checksum = ({
                            let _buf: *const u8 = (transformed_buf
                                .offset(((*table).src_offset) as isize))
                            .cast_const();
                            let _size: usize = ((*table).src_length as usize);
                            ComputeULongSum_26(_buf, _size)
                        });
                        if ((!({
                            let _buf: *const ::libc::c_void = (transformed_buf
                                .offset(((*table).src_offset) as isize)
                                as *const ::libc::c_void);
                            let _n: usize = ((*table).src_length as usize);
                            (*out).Write_2(_buf, _n)
                        }) as i64)
                            != 0)
                        {
                            return false;
                        }
                    } else {
                        if (((*table).tag)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)))
                        {
                            (*table).dst_offset = (dest_offset as u32);
                            let mut loca_table: *mut woff2_Table = FindTable_69(
                                (&mut tables as *mut CxxVector<*mut woff2_Table>),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
                            );
                            if ((!({
                                let _data: *const u8 = (transformed_buf
                                    .offset(((*table).src_offset) as isize))
                                .cast_const();
                                let _glyf_table: *mut woff2_Table = (table);
                                ReconstructGlyf_67(
                                    _data,
                                    _glyf_table,
                                    (&mut checksum as *mut u32),
                                    loca_table,
                                    (&mut loca_checksum as *mut u32),
                                    info,
                                    out,
                                )
                            }) as i64)
                                != 0)
                            {
                                return false;
                            }
                        } else if (((*table).tag)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                        {
                            checksum = loca_checksum;
                        } else if (((*table).tag)
                            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kHmtxTableTag_5)))
                        {
                            (*table).dst_offset = (dest_offset as u32);
                            if ((!({
                                let _transformed_buf: *const u8 = (transformed_buf
                                    .offset(((*table).src_offset) as isize))
                                .cast_const();
                                let _transformed_size: usize = ((*table).src_length as usize);
                                let _num_glyphs: u16 = (*info).num_glyphs;
                                let _num_hmetrics: u16 = (*info).num_hmetrics;
                                let _x_mins: *const CxxVector<i16> = &(*info).x_mins;
                                ReconstructTransformedHmtx_71(
                                    _transformed_buf,
                                    _transformed_size,
                                    _num_glyphs,
                                    _num_hmetrics,
                                    LvalueRef::bind(_x_mins),
                                    (&mut checksum as *mut u32),
                                    out,
                                )
                            }) as i64)
                                != 0)
                            {
                                return false;
                            }
                        } else {
                            return false;
                        }
                    }
                    (*((*metadata).checksums).subscript(&(checksum_key), || 0_u32)) = checksum;
                } else {
                    checksum = (*((*metadata).checksums).subscript(&(checksum_key), || 0_u32));
                }
                font_checksum = (font_checksum).wrapping_add(checksum);
                StoreU32_31(table_entry.as_mut_ptr(), 0_usize, checksum);
                StoreU32_31(table_entry.as_mut_ptr(), 4_usize, (*table).dst_offset);
                StoreU32_31(table_entry.as_mut_ptr(), 8_usize, (*table).dst_length);
                if ((!((*out).Write_3(
                    (table_entry.as_mut_ptr() as *const ::libc::c_void),
                    (((*((*info).table_entry_by_tag).subscript(&((*table).tag), || 0_u32))
                        .wrapping_add(4_u32)) as usize),
                    12_usize,
                )) as i64)
                    != 0)
                {
                    return false;
                }
                font_checksum = (font_checksum).wrapping_add(ComputeULongSum_26(
                    (table_entry.as_mut_ptr()).cast_const(),
                    12_usize,
                ));
                if ((!(Pad4_65(out)) as i64) != 0) {
                    return false;
                }
                if ((((((((*table).dst_offset).wrapping_add((*table).dst_length)) as u64) as usize)
                    > ((*out).Size())) as i64)
                    != 0)
                {
                    return false;
                }
                dest_offset = (*out).Size();
            }
            i.postfix_inc();
        }
    }
    let mut head_table: *mut woff2_Table = FindTable_69(
        (&mut tables as *mut CxxVector<*mut woff2_Table>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
    );
    if !(head_table).is_null() {
        if (((((*head_table).dst_length) < (12_u32)) as i64) != 0) {
            return false;
        }
        let mut checksum_adjustment: [u8; 4] = [0_u8; 4];
        StoreU32_31(
            checksum_adjustment.as_mut_ptr(),
            0_usize,
            (2981146554_u32 as u32).wrapping_sub(font_checksum),
        );
        if ((!((*out).Write_3(
            (checksum_adjustment.as_mut_ptr() as *const ::libc::c_void),
            ((((*head_table).dst_offset).wrapping_add(8_u32)) as usize),
            4_usize,
        )) as i64)
            != 0)
        {
            return false;
        }
    }
    return true;
}
pub unsafe fn ReadWOFF2Header_79(
    mut data: *const u8,
    mut length: usize,
    mut hdr: *mut WOFF2Header_56,
) -> bool {
    object!(file, woff2_Buffer::constructor_1(data, length));
    let mut signature: u32 = 0_u32;
    if (((((!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut signature as *mut u32),
    ))) || ((signature)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kWoff2Signature_20))))
        || (!(woff2_Buffer::ReadU32(
            LvalueRef::bind(&raw mut file),
            (&mut (*hdr).flavor as *mut u32),
        )))) as i64)
        != 0)
    {
        return false;
    }
    let mut reported_length: u32 = 0_u32;
    if ((((!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut reported_length as *mut u32),
    ))) || ((length) != (reported_length as usize))) as i64)
        != 0)
    {
        return false;
    }
    if ((((!(woff2_Buffer::ReadU16(
        LvalueRef::bind(&raw mut file),
        (&mut (*hdr).num_tables as *mut u16),
    ))) || (!((*hdr).num_tables != 0))) as i64)
        != 0)
    {
        return false;
    }
    if ((!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut file), 6_usize)) as i64) != 0) {
        return false;
    }
    if ((!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut (*hdr).compressed_length as *mut u32),
    )) as i64)
        != 0)
    {
        return false;
    }
    if ((!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut file), (((2) * (2)) as usize))) as i64) != 0)
    {
        return false;
    }
    let mut meta_offset: u32 = 0_u32;
    let mut meta_length: u32 = 0_u32;
    let mut meta_length_orig: u32 = 0_u32;
    if (((((!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut meta_offset as *mut u32),
    ))) || (!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut meta_length as *mut u32),
    )))) || (!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut meta_length_orig as *mut u32),
    )))) as i64)
        != 0)
    {
        return false;
    }
    if (meta_offset != 0) {
        if (((((meta_offset as usize) >= (length))
            || (((length).wrapping_sub((meta_offset as usize))) < (meta_length as usize)))
            as i64)
            != 0)
        {
            return false;
        }
    }
    let mut priv_offset: u32 = 0_u32;
    let mut priv_length: u32 = 0_u32;
    if ((((!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut priv_offset as *mut u32),
    ))) || (!(woff2_Buffer::ReadU32(
        LvalueRef::bind(&raw mut file),
        (&mut priv_length as *mut u32),
    )))) as i64)
        != 0)
    {
        return false;
    }
    if (priv_offset != 0) {
        if (((((priv_offset as usize) >= (length))
            || (((length).wrapping_sub((priv_offset as usize))) < (priv_length as usize)))
            as i64)
            != 0)
        {
            return false;
        }
    }
    CxxVector::resize(
        (&mut (*hdr).tables).bind_lvalue(),
        ((*hdr).num_tables as usize),
    );
    if ((!({
        let _tables: *mut CxxVector<woff2_Table> =
            (&mut (*hdr).tables as *mut CxxVector<woff2_Table>);
        let _num_tables: usize = ((*hdr).num_tables as usize);
        ReadTableDirectory_73((&mut file as *mut woff2_Buffer), _tables, _num_tables)
    }) as i64)
        != 0)
    {
        return false;
    }
    let last_table: *mut woff2_Table = &mut *CxxVector::back((&mut (*hdr).tables).bind_lvalue());
    (*hdr).uncompressed_size = ((*last_table).src_offset).wrapping_add((*last_table).src_length);
    if (((((*hdr).uncompressed_size) < ((*last_table).src_offset)) as i64) != 0) {
        return false;
    }
    (*hdr).header_version = 0_u32;
    if (((*hdr).flavor) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22))) {
        if ((!(woff2_Buffer::ReadU32(
            LvalueRef::bind(&raw mut file),
            (&mut (*hdr).header_version as *mut u32),
        )) as i64)
            != 0)
        {
            return false;
        }
        if ((((((*hdr).header_version) != (65536_u32)) && (((*hdr).header_version) != (131072_u32)))
            as i64)
            != 0)
        {
            return false;
        }
        let mut num_fonts: u32 = 0_u32;
        if ((((!(Read255UShort_12(
            (&mut file as *mut woff2_Buffer),
            (&mut num_fonts as *mut u32),
        ))) || (!(num_fonts != 0))) as i64)
            != 0)
        {
            return false;
        }
        CxxVector::resize((&mut (*hdr).ttc_fonts).bind_lvalue(), (num_fonts as usize));
        {
            let mut i: u32 = 0_u32;
            'loop_: while ((i) < (num_fonts)) {
                'for_body: {
                    let ttc_font: *mut TtcFont_55 = &mut (*CxxVector::element(
                        (&mut (*hdr).ttc_fonts).bind_lvalue(),
                        (i as usize),
                    ));
                    let mut num_tables: u32 = 0_u32;
                    if ((((!(Read255UShort_12(
                        (&mut file as *mut woff2_Buffer),
                        (&mut num_tables as *mut u32),
                    ))) || (!(num_tables != 0))) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!(woff2_Buffer::ReadU32(
                        LvalueRef::bind(&raw mut file),
                        (&mut (*ttc_font).flavor as *mut u32),
                    )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    CxxVector::resize(
                        (&mut (*ttc_font).table_indices).bind_lvalue(),
                        (num_tables as usize),
                    );
                    let mut glyf_idx: u32 = 0_u32;
                    let mut loca_idx: u32 = 0_u32;
                    {
                        let mut j: u32 = 0_u32;
                        'loop_: while ((j) < (num_tables)) {
                            'for_body: {
                                let mut table_idx: u32 = 0_u32;
                                if ((!(Read255UShort_12(
                                    (&mut file as *mut woff2_Buffer),
                                    (&mut table_idx as *mut u32),
                                )) as i64)
                                    != 0)
                                    || ((table_idx as usize)
                                        >= (CxxVector::size(
                                            (&mut (*hdr).tables).bind_lvalue_const(),
                                        )))
                                {
                                    return false;
                                }
                                (*CxxVector::element(
                                    (&mut (*ttc_font).table_indices).bind_lvalue(),
                                    (j as usize),
                                )) = (table_idx as u16);
                                let table: *const woff2_Table = &(*CxxVector::element(
                                    (&mut (*hdr).tables).bind_lvalue(),
                                    (table_idx as usize),
                                ));
                                if (((*table).tag)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kLocaTableTag_2,
                                    )))
                                {
                                    loca_idx = table_idx;
                                }
                                if (((*table).tag)
                                    == (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kGlyfTableTag_0,
                                    )))
                                {
                                    glyf_idx = table_idx;
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                    if ((glyf_idx) > (0_u32)) || ((loca_idx) > (0_u32)) {
                        if (((((glyf_idx) > (loca_idx))
                            || (((loca_idx).wrapping_sub(glyf_idx)) != (1_u32)))
                            as i64)
                            != 0)
                        {
                            libc::fprintf(
                                c_stderr() as *mut ::libc::FILE,
                                c"TTC font %d has non-consecutive glyf/loca\n".as_ptr()
                                    as *const libc::c_char,
                                (i),
                            );
                            return false;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
    let first_table_offset: u64 = ComputeOffsetToFirstTable_76(LvalueRef::bind(&(*hdr)));
    (*hdr).compressed_offset = (woff2_Buffer::offset(LvalueRef::bind(&raw const file)) as u64);
    if (((((*hdr).compressed_offset) > ((<u32>::MAX) as u64)) as i64) != 0) {
        return false;
    }
    let mut src_offset: u64 =
        Round4_29(((*hdr).compressed_offset).wrapping_add(((*hdr).compressed_length as u64)));
    let mut dst_offset: u64 = first_table_offset;
    if ((((src_offset as usize) > (length)) as i64) != 0) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"offset fail; src_offset %lu length %lu dst_offset %lu\n".as_ptr()
                as *const libc::c_char,
            (src_offset),
            (length),
            (dst_offset),
        );
        return false;
    }
    if (meta_offset != 0) {
        if ((((src_offset) != (meta_offset as u64)) as i64) != 0) {
            return false;
        }
        src_offset = (Round4_30((meta_offset).wrapping_add(meta_length)) as u64);
        if ((((src_offset) > ((<u32>::MAX) as u64)) as i64) != 0) {
            return false;
        }
    }
    if (priv_offset != 0) {
        if ((((src_offset) != (priv_offset as u64)) as i64) != 0) {
            return false;
        }
        src_offset = (Round4_30((priv_offset).wrapping_add(priv_length)) as u64);
        if ((((src_offset) > ((<u32>::MAX) as u64)) as i64) != 0) {
            return false;
        }
    }
    if ((((src_offset) != (Round4_29((length as u64)))) as i64) != 0) {
        return false;
    }
    return true;
}
pub unsafe fn WriteHeaders_80(
    mut data: *const u8,
    mut length: usize,
    mut metadata: *mut RebuildMetadata_58,
    mut hdr: *mut WOFF2Header_56,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    object!(output, (CxxVector<u8>), |output| Constructor::construct(
        (output),
        (
            (ComputeOffsetToFirstTable_76(LvalueRef::bind(&(*hdr)),) as usize),
            (&mut (0_u8)).bind_lvalue_const()
        )
    ));
    object!(sorted_tables, (CxxVector<woff2_Table>), |sorted_tables| {
        Constructor::construct((sorted_tables), ((&mut (*hdr).tables).bind_lvalue_const(),))
    });
    if ((*hdr).header_version != 0) {
        {
            let mut __begin3: RandomAccessIterator<TtcFont_55> =
                CxxVector::begin((&mut (*hdr).ttc_fonts).bind_lvalue());
            let mut __end3: RandomAccessIterator<TtcFont_55> =
                CxxVector::end((&mut (*hdr).ttc_fonts).bind_lvalue());
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let ttc_font: *mut TtcFont_55 = &mut (*((Indirection::indirection(
                    (&mut __begin3).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut TtcFont_55));
                let mut sorted_index_by_tag: Map<u32, (u32, u16)> = Map::new();
                let _dtor_sorted_index_by_tag = DestroyGuard::new(&raw mut sorted_index_by_tag);
                {
                    let mut __begin4: RandomAccessIterator<u16> =
                        CxxVector::begin((&mut (*ttc_font).table_indices).bind_lvalue());
                    let mut __end4: RandomAccessIterator<u16> =
                        CxxVector::end((&mut (*ttc_font).table_indices).bind_lvalue());
                    'loop_: for _ in Iterator::new(
                        (&mut __begin4).bind_lvalue(),
                        (&mut __end4).bind_lvalue_const(),
                    ) {
                        let mut table_index: u16 =
                            (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                                .as_ptr() as *mut u16));
                        (*(sorted_index_by_tag).subscript(
                            &((*CxxVector::element(
                                (&mut (*hdr).tables).bind_lvalue(),
                                (table_index as usize),
                            ))
                            .tag),
                            || 0_u16,
                        )) = table_index;
                    }
                }
                let mut index: u16 = 0_u16;
                {
                    let mut __begin4: BidirectionalIterator<(u32, u16)> =
                        (sorted_index_by_tag).begin();
                    let mut __end4: BidirectionalIterator<(u32, u16)> = (sorted_index_by_tag).end();
                    'loop_: for _ in Iterator::new(
                        (&mut __begin4).bind_lvalue(),
                        (&mut __end4).bind_lvalue_const(),
                    ) {
                        let i: *mut (u32, u16) =
                            &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                                .as_ptr() as *mut (u32, u16)));
                        (*CxxVector::element(
                            (&mut (*ttc_font).table_indices).bind_lvalue(),
                            (index.postfix_inc() as usize),
                        )) = (*i).1;
                    }
                }
            }
        }
    } else {
        {
            temporary!(__tmp_6: RandomAccessIterator<woff2_Table> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: RandomAccessIterator<woff2_Table> = ZeroInitialization::zero_init());
            {
                let __first =
                    (temporary!(__tmp_6 = CxxVector::begin((&mut sorted_tables).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                let __last =
                    (temporary!(__tmp_7 = CxxVector::end((&mut sorted_tables).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                let mut __n: isize = 0;
                Subtraction::subtraction(
                    &raw mut __n,
                    __last.bind_lvalue_const(),
                    __first.bind_lvalue_const(),
                );
                let __at = |__i: isize| -> *mut woff2_Table {
                    Subscripting::subscripting(
                        __first.bind_lvalue_const(),
                        (&__i).bind_lvalue_const(),
                    )
                    .as_ptr()
                };
                let mut __order: Vec<isize> = (0..__n).collect();
                __order.sort_by(|&__x, &__y| {
                    let __a = __at(__x) as *const woff2_Table;
                    let __b = __at(__y) as *const woff2_Table;
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        std::cmp::Ordering::Less
                    } else if LessThanComparable::is_less(
                        __b.bind_lvalue_const(),
                        __a.bind_lvalue_const(),
                    ) {
                        std::cmp::Ordering::Greater
                    } else {
                        std::cmp::Ordering::Equal
                    }
                });
                let __values: Vec<_> = __order
                    .iter()
                    .map(|&__i| std::ptr::read(__at(__i)))
                    .collect();
                for (__i, __v) in (0..__n).zip(__values) {
                    std::ptr::write(__at(__i), __v);
                }
            }
        };
    }
    let mut result: *mut u8 =
        (&mut (*CxxVector::element((&mut output).bind_lvalue(), (0_usize))) as *mut u8);
    let mut offset: usize = 0_usize;
    if ((*hdr).header_version != 0) {
        offset = StoreU32_31(result, offset, (*hdr).flavor);
        offset = StoreU32_31(result, offset, (*hdr).header_version);
        offset = StoreU32_31(
            result,
            offset,
            ((CxxVector::size((&mut (*hdr).ttc_fonts).bind_lvalue_const())) as u32),
        );
        let mut offset_table: usize = offset;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut (*hdr).ttc_fonts).bind_lvalue_const()))) {
                'for_body: {
                    offset = StoreU32_31(result, offset, 0_u32);
                }
                i.postfix_inc();
            }
        }
        if (((*hdr).header_version) == (131072_u32)) {
            offset = StoreU32_31(result, offset, 0_u32);
            offset = StoreU32_31(result, offset, 0_u32);
            offset = StoreU32_31(result, offset, 0_u32);
        }
        CxxVector::resize(
            (&mut (*metadata).font_infos).bind_lvalue(),
            (CxxVector::size((&mut (*hdr).ttc_fonts).bind_lvalue_const())),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut (*hdr).ttc_fonts).bind_lvalue_const()))) {
                'for_body: {
                    let ttc_font: *mut TtcFont_55 =
                        &mut (*CxxVector::element((&mut (*hdr).ttc_fonts).bind_lvalue(), (i)));
                    offset_table = StoreU32_31(result, offset_table, (offset as u32));
                    (*ttc_font).dst_offset = (offset as u32);
                    offset = ({
                        let _flavor: u32 = (*ttc_font).flavor;
                        let _num_tables: u16 = ((CxxVector::size(
                            (&mut (*ttc_font).table_indices).bind_lvalue_const(),
                        )) as u16);
                        StoreOffsetTable_74(result, offset, _flavor, _num_tables)
                    });
                    {
                        let mut __begin4: RandomAccessIterator<u16> =
                            CxxVector::begin((&mut (*ttc_font).table_indices).bind_lvalue());
                        let mut __end4: RandomAccessIterator<u16> =
                            CxxVector::end((&mut (*ttc_font).table_indices).bind_lvalue());
                        'loop_: for _ in Iterator::new(
                            (&mut __begin4).bind_lvalue(),
                            (&mut __end4).bind_lvalue_const(),
                        ) {
                            let table_index: u16 =
                                (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                                    .as_ptr() as *mut u16));
                            let mut tag: u32 = (*CxxVector::element(
                                (&mut (*hdr).tables).bind_lvalue(),
                                (table_index as usize),
                            ))
                            .tag;
                            (*((*CxxVector::element(
                                (&mut (*metadata).font_infos).bind_lvalue(),
                                (i),
                            ))
                            .table_entry_by_tag)
                                .subscript(&(tag), || 0_u32)) = (offset as u32);
                            offset = StoreTableEntry_75(result, (offset as u32), tag);
                        }
                    }
                    (*ttc_font).header_checksum = ({
                        let _buf: *const u8 = (&mut (*CxxVector::element(
                            (&mut output).bind_lvalue(),
                            ((*ttc_font).dst_offset as usize),
                        )) as *mut u8)
                            .cast_const();
                        let _size: usize = (offset).wrapping_sub(((*ttc_font).dst_offset as usize));
                        ComputeULongSum_26(_buf, _size)
                    });
                }
                i.postfix_inc();
            }
        }
    } else {
        CxxVector::resize((&mut (*metadata).font_infos).bind_lvalue(), (1_usize));
        offset = ({
            let _flavor: u32 = (*hdr).flavor;
            let _num_tables: u16 = (*hdr).num_tables;
            StoreOffsetTable_74(result, offset, _flavor, _num_tables)
        });
        {
            let mut i: u16 = 0_u16;
            'loop_: while ((i as i32) < ((*hdr).num_tables as i32)) {
                'for_body: {
                    (*((*CxxVector::element(
                        (&mut (*metadata).font_infos).bind_lvalue(),
                        (0_usize),
                    ))
                    .table_entry_by_tag)
                        .subscript(
                            &((*CxxVector::element(
                                (&mut sorted_tables).bind_lvalue(),
                                (i as usize),
                            ))
                            .tag),
                            || 0_u32,
                        )) = (offset as u32);
                    offset = StoreTableEntry_75(
                        result,
                        (offset as u32),
                        (*CxxVector::element((&mut sorted_tables).bind_lvalue(), (i as usize))).tag,
                    );
                }
                i.prefix_inc();
            }
        }
    }
    if ((!({
        let _buf: *const ::libc::c_void =
            ((&mut (*CxxVector::element((&mut output).bind_lvalue(), (0_usize))) as *mut u8)
                as *const ::libc::c_void);
        let _n: usize = CxxVector::size((&mut output).bind_lvalue_const());
        (*out).Write_2(_buf, _n)
    }) as i64)
        != 0)
    {
        return false;
    }
    (*metadata).header_checksum = ({
        let _buf: *const u8 = (&mut (*CxxVector::element((&mut output).bind_lvalue(), (0_usize)))
            as *mut u8)
            .cast_const();
        let _size: usize = CxxVector::size((&mut output).bind_lvalue_const());
        ComputeULongSum_26(_buf, _size)
    });
    return true;
}
pub unsafe fn ComputeWOFF2FinalSize_81(mut data: *const u8, mut length: usize) -> usize {
    object!(file, woff2_Buffer::constructor_1(data, length));
    let mut total_length: u32 = 0_u32;
    if (!(woff2_Buffer::Skip(LvalueRef::bind(&raw mut file), 16_usize)))
        || (!(woff2_Buffer::ReadU32(
            LvalueRef::bind(&raw mut file),
            (&mut total_length as *mut u32),
        )))
    {
        return 0_usize;
    }
    return (total_length as usize);
}
pub unsafe fn ConvertWOFF2ToTTF_82(
    mut result: *mut u8,
    mut result_length: usize,
    mut data: *const u8,
    mut length: usize,
) -> bool {
    object!(
        out,
        woff2_WOFF2MemoryOut::constructor_1(result, result_length)
    );
    return ConvertWOFF2ToTTF_83(data, length, (&mut out as *mut woff2_WOFF2MemoryOut));
}
pub unsafe fn ConvertWOFF2ToTTF_83(
    mut data: *const u8,
    mut length: usize,
    mut out: *mut dyn woff2_WOFF2Out,
) -> bool {
    object!(metadata, RebuildMetadata_58::constructor_1());
    object!(hdr, WOFF2Header_56::constructor_1());
    if !(ReadWOFF2Header_79(data, length, (&mut hdr as *mut WOFF2Header_56))) {
        return false;
    }
    if !(WriteHeaders_80(
        data,
        length,
        (&mut metadata as *mut RebuildMetadata_58),
        (&mut hdr as *mut WOFF2Header_56),
        out,
    )) {
        return false;
    }
    let compression_ratio: f32 = ((hdr.uncompressed_size as f32) / (length as f32));
    if ((compression_ratio)
        > (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxPlausibleCompressionRatio_54)))
    {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Implausible compression ratio %.01f\n".as_ptr() as *const libc::c_char,
            (compression_ratio as f64),
        );
        return false;
    }
    let mut src_buf: *const u8 = data.offset((hdr.compressed_offset) as isize);
    object!(uncompressed_buf, (CxxVector<u8>), |uncompressed_buf| {
        Constructor::construct((uncompressed_buf), ((hdr.uncompressed_size as usize),))
    });
    if ((((hdr.uncompressed_size) < (1_u32)) as i64) != 0) {
        return false;
    }
    if ((!({
        let _dst_size: usize = (hdr.uncompressed_size as usize);
        let _src_size: usize = (hdr.compressed_length as usize);
        Woff2Uncompress_72(
            (&mut (*CxxVector::element((&mut uncompressed_buf).bind_lvalue(), (0_usize)))
                as *mut u8),
            _dst_size,
            src_buf,
            _src_size,
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut metadata.font_infos).bind_lvalue_const()))) {
            'for_body: {
                if ((!({
                    let _transformed_buf_size: u32 = hdr.uncompressed_size;
                    let _hdr: *mut WOFF2Header_56 = (&mut hdr as *mut WOFF2Header_56);
                    ReconstructFont_78(
                        (&mut (*CxxVector::element(
                            (&mut uncompressed_buf).bind_lvalue(),
                            (0_usize),
                        )) as *mut u8),
                        _transformed_buf_size,
                        (&mut metadata as *mut RebuildMetadata_58),
                        _hdr,
                        i,
                        out,
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
static mut kNumSubStreams_68: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for woff2_Table {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for woff2_Table {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for TtcFont_55 {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for WOFF2FontInfo_57 {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<()> for woff2_Table {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for woff2_Table {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for TtcFont_55 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        TtcFont_55::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for TtcFont_55 {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        TtcFont_55::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for WOFF2FontInfo_57 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        WOFF2FontInfo_57::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for WOFF2FontInfo_57 {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        WOFF2FontInfo_57::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl woff2_WOFF2StringOut {
    pub unsafe fn constructor_1(this: *mut Self, mut buf: *mut Vec<libc::c_char>) {
        (&raw mut (*this).buf_).write(buf);
        (&raw mut (*this).max_size_)
            .write((*std::cell::LazyCell::force_mut(&mut *&raw mut kDefaultMaxSize_28)));
        (&raw mut (*this).offset_).write(0_usize);
    }
}
impl woff2_WOFF2MemoryOut {
    pub unsafe fn constructor_1(this: *mut Self, mut buf: *mut u8, mut buf_size: usize) {
        (&raw mut (*this).buf_).write(buf);
        (&raw mut (*this).buf_size_).write(buf_size);
        (&raw mut (*this).offset_).write(0_usize);
    }
}
impl woff2_WOFF2StringOut {}
impl woff2_WOFF2StringOut {
    pub unsafe fn SetMaxSize(this: LvalueRef<Self>, mut max_size: usize) {
        let this = (this.as_ptr() as *mut woff2_WOFF2StringOut);
        (*this).max_size_ = max_size;
        if (((*this).offset_) > ((*this).max_size_)) {
            (*this).offset_ = (*this).max_size_;
        }
    }
}
impl woff2_WOFF2MemoryOut {}
pub unsafe fn GetFileContent_84(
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
    let _dtor_ifs = DestroyGuard::new(&raw mut ifs);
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
pub unsafe fn SetFileContents_85(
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
    let _dtor_ofs = DestroyGuard::new(&raw mut ofs);
    {
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __tmp_0 = { (&mut ofs).bind_lvalue().as_ptr() };
            let __it = (temporary!(
                __tmp_1,
                Constructor::construct((&raw mut __tmp_1), ((start).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_2,
                Constructor::construct((&raw mut __tmp_2), ((end).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __out = &mut *(__tmp_0);
            let mut __bytes: Vec<u8> = Vec::new();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                let mut __c: libc::c_char = 0;
                let mut __r = Indirection::indirection(__it.bind_lvalue_const());
                ConvertibleTo::convert(&raw mut __c, (&raw mut __r).bind_rvalue());
                __bytes.push(__c as u8);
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
    let _dtor_filename = DestroyGuard::new(&raw mut filename);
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
            (c".ttf".as_ptr()),
            (0..).position(|i| *(c".ttf".as_ptr()).add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
    let _dtor_outfilename = DestroyGuard::new(&raw mut outfilename);
    object!(input, (Vec<libc::c_char>), |input| {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = (filename).clone());
            GetFileContent_84(input, ParameterObject::bind(&mut __tmp_4))
        })
    });
    let mut raw_input: *const u8 = (((input).as_ptr()) as *const u8);
    let mut output: Vec<libc::c_char> = {
        temporary!(__tmp_6: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: u64 = ZeroInitialization::zero_init());
        vec![
            (0 as libc::c_char);
            (({
                temporary!(
                    __tmp_7 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDefaultMaxSize_28))
                        as u64)
                );
                (*match ((temporary!(
                    __tmp_6 = (ComputeWOFF2FinalSize_81(raw_input, ((input).len() - 1),) as u64)
                ) as *const u64),)
                {
                    (__tmp_5,) => {
                        let __a: *const _ = (__tmp_5);
                        let __b: *const _ = (&mut __tmp_7);
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                })
            }) as usize) as usize
        ]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect()
    };
    let _dtor_output = DestroyGuard::new(&raw mut output);
    object!(
        out,
        woff2_WOFF2StringOut::constructor_1((&mut output as *mut Vec<libc::c_char>))
    );
    let ok: bool = ConvertWOFF2ToTTF_83(
        raw_input,
        ((input).len() - 1),
        (&mut out as *mut woff2_WOFF2StringOut),
    );
    if ok {
        {
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_8 = (outfilename).clone());
                temporary!(__tmp_9 = RandomAccessIterator::Vec((output).as_mut_ptr()));
                temporary!(
                    __tmp_10,
                    Addition::addition(
                        (&raw mut __tmp_10),
                        (&mut (RandomAccessIterator::Vec((output).as_mut_ptr())))
                            .bind_lvalue_const(),
                        (&(out.Size() as isize)).bind_lvalue_const()
                    )
                );
                SetFileContents_85(
                    ParameterObject::bind(&mut __tmp_8),
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                )
            })
        };
    }
    return if ok { 0 } else { 1 };
}
unsafe impl woff2_WOFF2Out for woff2_WOFF2MemoryOut {
    unsafe fn Size(&mut self) -> usize {
        return self.offset_;
    }
    unsafe fn Write_2(&mut self, buf: *const ::libc::c_void, n: usize) -> bool {
        return ({
            let _offset: usize = self.offset_;
            self.Write_3(buf, _offset, n)
        });
    }
    unsafe fn Write_3(&mut self, buf: *const ::libc::c_void, offset: usize, n: usize) -> bool {
        if ((offset) > (self.buf_size_)) || ((n) > ((self.buf_size_).wrapping_sub(offset))) {
            return false;
        }
        {
            let mut __tmp_5 = { (self.buf_.offset((offset) as isize) as *mut ::libc::c_void) };
            if (n) != 0 {
                ::std::ptr::copy_nonoverlapping((buf), (__tmp_5), (n))
            }
            (__tmp_5)
        };
        {
            temporary!(__tmp_6: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_7: u64 = ZeroInitialization::zero_init());
            self.offset_ = (({
                temporary!(__tmp_6 = (self.offset_ as u64));
                temporary!(__tmp_7 = ((offset).wrapping_add(n) as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_6);
                    let __b: *const _ = (&mut __tmp_7);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize)
        };
        return true;
    }
}
unsafe impl woff2_WOFF2Out for woff2_WOFF2StringOut {
    unsafe fn Size(&mut self) -> usize {
        return self.offset_;
    }
    unsafe fn Write_2(&mut self, buf: *const ::libc::c_void, n: usize) -> bool {
        return ({
            let _offset: usize = self.offset_;
            self.Write_3(buf, _offset, n)
        });
    }
    unsafe fn Write_3(&mut self, buf: *const ::libc::c_void, offset: usize, n: usize) -> bool {
        if ((offset) > (self.max_size_)) || ((n) > ((self.max_size_).wrapping_sub(offset))) {
            return false;
        }
        if ((offset) == ((*(self.buf_).cast_const()).len() - 1)) {
            {
                let mut __tmp_0 = { self.buf_ };
                (*__tmp_0).splice((*__tmp_0).len().saturating_sub(1)..(*__tmp_0).len(), {
                    let mut v =
                        ::std::slice::from_raw_parts((buf as *const libc::c_char), (n)).to_vec();
                    v.push(0);
                    v
                });
            };
        } else {
            if (((offset).wrapping_add(n)) > ((*(self.buf_).cast_const()).len() - 1)) {
                {
                    let mut __tmp_1 = { self.buf_ };
                    (*__tmp_1).splice(
                        (*__tmp_1).len() - 1..(*__tmp_1).len() - 1,
                        ::std::vec::from_elem(
                            (0 as libc::c_char),
                            (((offset).wrapping_add(n) as u64)
                                .wrapping_sub((((*(self.buf_).cast_const()).len() - 1) as u64))
                                as usize) as usize,
                        ),
                    );
                };
            }
            {
                let mut __tmp_2 = { self.buf_ };
                (*__tmp_2).splice(
                    (offset)..(offset) + (n),
                    ::std::slice::from_raw_parts((buf as *const libc::c_char), (n)).to_vec(),
                );
            };
        }
        {
            temporary!(__tmp_3: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_4: u64 = ZeroInitialization::zero_init());
            self.offset_ = (({
                temporary!(__tmp_3 = (self.offset_ as u64));
                temporary!(__tmp_4 = ((offset).wrapping_add(n) as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_3);
                    let __b: *const _ = (&mut __tmp_4);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize)
        };
        return true;
    }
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
    std::cell::LazyCell::force(&*&raw const kDefaultMaxSize_28);
    std::cell::LazyCell::force(&*&raw const kGlyfOnCurve_36);
    std::cell::LazyCell::force(&*&raw const kGlyfXShort_37);
    std::cell::LazyCell::force(&*&raw const kGlyfYShort_38);
    std::cell::LazyCell::force(&*&raw const kGlyfRepeat_39);
    std::cell::LazyCell::force(&*&raw const kGlyfThisXIsSame_40);
    std::cell::LazyCell::force(&*&raw const kGlyfThisYIsSame_41);
    std::cell::LazyCell::force(&*&raw const kOverlapSimple_42);
    std::cell::LazyCell::force(&*&raw const FLAG_ARG_1_AND_2_ARE_WORDS_43);
    std::cell::LazyCell::force(&*&raw const FLAG_WE_HAVE_A_SCALE_44);
    std::cell::LazyCell::force(&*&raw const FLAG_MORE_COMPONENTS_45);
    std::cell::LazyCell::force(&*&raw const FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46);
    std::cell::LazyCell::force(&*&raw const FLAG_WE_HAVE_A_TWO_BY_TWO_47);
    std::cell::LazyCell::force(&*&raw const FLAG_WE_HAVE_INSTRUCTIONS_48);
    std::cell::LazyCell::force(&*&raw const FLAG_OVERLAP_SIMPLE_BITMAP_49);
    std::cell::LazyCell::force(&*&raw const kCheckSumAdjustmentOffset_50);
    std::cell::LazyCell::force(&*&raw const kEndPtsOfContoursOffset_51);
    std::cell::LazyCell::force(&*&raw const kCompositeGlyphBegin_52);
    std::cell::LazyCell::force(&*&raw const kDefaultGlyphBuf_53);
    std::cell::LazyCell::force(&*&raw const kMaxPlausibleCompressionRatio_54);
}

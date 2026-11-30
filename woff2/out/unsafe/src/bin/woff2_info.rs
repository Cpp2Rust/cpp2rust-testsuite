extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct woff2_Buffer {
    buffer_: *const u8,
    length_: usize,
    offset_: usize,
}
impl woff2_Buffer {
    pub unsafe fn construct(&mut self, mut data: *const u8, mut len: usize) {
        (&raw mut self.buffer_).write(data);
        (&raw mut self.length_).write(len);
        (&raw mut self.offset_).write(0_usize);
    }
    pub unsafe fn Skip(&mut self, mut n_bytes: usize) -> bool {
        return (unsafe { woff2_Buffer::Read(self, std::ptr::null_mut(), n_bytes) });
    }
    pub unsafe fn Read(&mut self, mut data: *mut u8, mut n_bytes: usize) -> bool {
        if ((n_bytes) > ((((1024) * (1024)) * (1024)) as usize)) {
            return false;
        }
        if (((self.offset_).wrapping_add(n_bytes)) > (self.length_))
            || ((self.offset_) > ((self.length_).wrapping_sub(n_bytes)))
        {
            return false;
        }
        if !(data).is_null() {
            {
                let mut __tmp_0 = { (data as *mut ::libc::c_void) };
                let mut __tmp_1 =
                    { (self.buffer_.offset((self.offset_) as isize) as *const ::libc::c_void) };
                if n_bytes != 0 {
                    ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, n_bytes)
                }
                __tmp_0
            };
        }
        self.offset_ = (self.offset_).wrapping_add(n_bytes);
        return true;
    }
    pub unsafe fn ReadU8(&mut self, mut value: *mut u8) -> bool {
        if ((self.length_) < (1_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(1_usize)))
        {
            return false;
        }
        (*value) = (*self.buffer_.offset((self.offset_) as isize));
        self.offset_.prefix_inc();
        return true;
    }
    pub unsafe fn ReadU16(&mut self, mut value: *mut u16) -> bool {
        if ((self.length_) < (2_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(2_usize)))
        {
            return false;
        }
        {
            let mut __tmp_2 = { (value as *mut ::libc::c_void) };
            let mut __tmp_3 =
                { (self.buffer_.offset((self.offset_) as isize) as *const ::libc::c_void) };
            if ::std::mem::size_of::<u16>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, ::std::mem::size_of::<u16>())
            }
            __tmp_2
        };
        (*value) = u16::from_be((*value));
        self.offset_ = (self.offset_).wrapping_add(2_usize);
        return true;
    }
    pub unsafe fn ReadS16(&mut self, mut value: *mut i16) -> bool {
        return (unsafe { woff2_Buffer::ReadU16(self, (value as *mut u16)) });
    }
    pub unsafe fn ReadU24(&mut self, mut value: *mut u32) -> bool {
        if ((self.length_) < (3_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(3_usize)))
        {
            return false;
        }
        (*value) = (((((*self.buffer_.offset((self.offset_) as isize)) as u32) << (16))
            | (((*self
                .buffer_
                .offset(((self.offset_).wrapping_add(1_usize)) as isize))
                as u32)
                << (8)))
            | ((*self
                .buffer_
                .offset(((self.offset_).wrapping_add(2_usize)) as isize)) as u32));
        self.offset_ = (self.offset_).wrapping_add(3_usize);
        return true;
    }
    pub unsafe fn ReadU32(&mut self, mut value: *mut u32) -> bool {
        if ((self.length_) < (4_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(4_usize)))
        {
            return false;
        }
        {
            let mut __tmp_4 = { (value as *mut ::libc::c_void) };
            let mut __tmp_5 =
                { (self.buffer_.offset((self.offset_) as isize) as *const ::libc::c_void) };
            if ::std::mem::size_of::<u32>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_5, __tmp_4, ::std::mem::size_of::<u32>())
            }
            __tmp_4
        };
        (*value) = u32::from_be((*value));
        self.offset_ = (self.offset_).wrapping_add(4_usize);
        return true;
    }
    pub unsafe fn ReadS32(&mut self, mut value: *mut i32) -> bool {
        return (unsafe { woff2_Buffer::ReadU32(self, (value as *mut u32)) });
    }
    pub unsafe fn ReadTag(&mut self, mut value: *mut u32) -> bool {
        if ((self.length_) < (4_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(4_usize)))
        {
            return false;
        }
        {
            let mut __tmp_6 = { (value as *mut ::libc::c_void) };
            let mut __tmp_7 =
                { (self.buffer_.offset((self.offset_) as isize) as *const ::libc::c_void) };
            if ::std::mem::size_of::<u32>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_7, __tmp_6, ::std::mem::size_of::<u32>())
            }
            __tmp_6
        };
        self.offset_ = (self.offset_).wrapping_add(4_usize);
        return true;
    }
    pub unsafe fn ReadR64(&mut self, mut value: *mut u64) -> bool {
        if ((self.length_) < (8_usize)) || ((self.offset_) > ((self.length_).wrapping_sub(8_usize)))
        {
            return false;
        }
        {
            let mut __tmp_8 = { (value as *mut ::libc::c_void) };
            let mut __tmp_9 =
                { (self.buffer_.offset((self.offset_) as isize) as *const ::libc::c_void) };
            if ::std::mem::size_of::<u64>() != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, ::std::mem::size_of::<u64>())
            }
            __tmp_8
        };
        self.offset_ = (self.offset_).wrapping_add(8_usize);
        return true;
    }
    pub unsafe fn buffer(&self) -> *const u8 {
        return self.buffer_;
    }
    pub unsafe fn offset(&self) -> usize {
        return self.offset_;
    }
    pub unsafe fn length(&self) -> usize {
        return self.length_;
    }
    pub unsafe fn set_offset(&mut self, mut newoffset: usize) -> bool {
        if ((newoffset) > (self.length_)) {
            return false;
        }
        self.offset_ = newoffset;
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
pub unsafe fn Write255UShort_10(mut out: *mut Vec<u8>, mut value: i32) {
    if ((value) < (253)) {
        {
            let __a1 = (value as u8);
            (*out).push(__a1)
        };
    } else if ((value) < (506)) {
        {
            let __a1 = 255_u8;
            (*out).push(__a1)
        };
        {
            let __a1 = (((value) - (253)) as u8);
            (*out).push(__a1)
        };
    } else if ((value) < (762)) {
        {
            let __a1 = 254_u8;
            (*out).push(__a1)
        };
        {
            let __a1 = (((value) - (506)) as u8);
            (*out).push(__a1)
        };
    } else {
        {
            let __a1 = 253_u8;
            (*out).push(__a1)
        };
        {
            let __a1 = (((value) >> (8)) as u8);
            (*out).push(__a1)
        };
        {
            let __a1 = (((value) & (255)) as u8);
            (*out).push(__a1)
        };
    }
}
pub unsafe fn Store255UShort_11(mut val: i32, mut offset: *mut usize, mut dst: *mut u8) {
    let mut packed: Vec<u8> = Vec::new();
    (unsafe { Write255UShort_10((&mut packed as *mut Vec<u8>), val) });
    'loop_: for packed_byte in IterRange::new(packed.begin(), packed.end()) {
        let mut packed_byte: u8 = (*packed_byte.iter_deref());
        (*dst.offset(((*offset).postfix_inc()) as isize)) = packed_byte;
    }
}
pub unsafe fn Read255UShort_12(mut buf: *mut woff2_Buffer, mut value: *mut u32) -> bool {
    let mut code: u8 = 0_u8;
    if !(unsafe { woff2_Buffer::ReadU8(&mut (*buf), (&mut code as *mut u8)) }) {
        return false;
    }
    if ((code as i32) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kWordCode_13))) {
        let mut result: u16 = 0_u16;
        if !(unsafe { woff2_Buffer::ReadU16(&mut (*buf), (&mut result as *mut u16)) }) {
            return false;
        }
        (*value) = (result as u32);
        return true;
    } else if ((code as i32)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kOneMoreByteCode1_15)))
    {
        let mut result: u8 = 0_u8;
        if !(unsafe { woff2_Buffer::ReadU8(&mut (*buf), (&mut result as *mut u8)) }) {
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
        if !(unsafe { woff2_Buffer::ReadU8(&mut (*buf), (&mut result as *mut u8)) }) {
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
                if !(unsafe { woff2_Buffer::ReadU8(&mut (*buf), (&mut code as *mut u8)) }) {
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
    let mut size: usize = (unsafe { Base128Size_18(len) });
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
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
pub struct woff2_Point {
    pub x: i32,
    pub y: i32,
    pub on_curve: bool,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, Default)]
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
    pub unsafe fn operator_lt(&self, other: *const woff2_Table) -> bool {
        return ((self.tag) < ((*other).tag));
    }
}
impl std::cmp::Ord for woff2_Table {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        unsafe {
            if woff2_Table::operator_lt(self, other as *const woff2_Table) {
                std::cmp::Ordering::Less
            } else if woff2_Table::operator_lt(other, self as *const woff2_Table) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
    }
}
impl std::cmp::PartialOrd for woff2_Table {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl std::cmp::PartialEq for woff2_Table {
    fn eq(&self, other: &Self) -> bool {
        unsafe {
            !(woff2_Table::operator_lt(self, other as *const woff2_Table))
                && !(woff2_Table::operator_lt(other, self as *const woff2_Table))
        }
    }
}
impl std::cmp::Eq for woff2_Table {}
pub unsafe fn Log2Floor_25(mut n: u32) -> i32 {
    return if ((n) == (0_u32)) {
        -1_i32
    } else {
        ((31) ^ (n.leading_zeros() as i32))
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
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, MoveCtorUnsafe, MoveAssignUnsafe, Default,
)]
pub struct woff2_Font_Table {
    pub tag: u32,
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
    pub data: *const u8,
    pub buffer: Vec<u8>,
    pub reuse_of: *mut woff2_Font_Table,
    pub flag_byte: u8,
}
impl woff2_Font_Table {
    pub unsafe fn move_from(&mut self, _a0: *mut woff2_Font_Table) {
        (&raw mut self.tag).write((*_a0).tag);
        (&raw mut self.checksum).write((*_a0).checksum);
        (&raw mut self.offset).write((*_a0).offset);
        (&raw mut self.length).write((*_a0).length);
        (&raw mut self.data).write((*_a0).data);
        (&raw mut self.buffer).write(std::mem::take(&mut (*_a0).buffer));
        (&raw mut self.reuse_of).write((*_a0).reuse_of);
        (&raw mut self.flag_byte).write((*_a0).flag_byte);
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut woff2_Font_Table) -> *mut woff2_Font_Table {
        self.tag = (*_a0).tag;
        self.checksum = (*_a0).checksum;
        self.offset = (*_a0).offset;
        self.length = (*_a0).length;
        self.data = (*_a0).data;
        {
            self.buffer = std::mem::take(&mut (*_a0).buffer);
        };
        self.reuse_of = (*_a0).reuse_of;
        self.flag_byte = (*_a0).flag_byte;
        return &mut (*(self as *mut woff2_Font_Table));
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, MoveCtorUnsafe, MoveAssignUnsafe, Default,
)]
pub struct woff2_Font {
    pub flavor: u32,
    pub num_tables: u16,
    pub tables: UnsafeMap<u32, (u32, woff2_Font_Table)>,
}
impl woff2_Font {
    pub unsafe fn move_from(&mut self, _a0: *mut woff2_Font) {
        (&raw mut self.flavor).write((*_a0).flavor);
        (&raw mut self.num_tables).write((*_a0).num_tables);
        (&raw mut self.tables).write(std::mem::take(&mut (*_a0).tables));
    }
    pub unsafe fn move_assign(&mut self, _a0: *mut woff2_Font) -> *mut woff2_Font {
        self.flavor = (*_a0).flavor;
        self.num_tables = (*_a0).num_tables;
        {
            self.tables = std::mem::take(&mut (*_a0).tables);
        };
        return &mut (*(self as *mut woff2_Font));
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, MoveCtorUnsafe, MoveAssignUnsafe, Default,
)]
pub struct woff2_FontCollection {
    pub flavor: u32,
    pub header_version: u32,
    pub tables: UnsafeMap<u32, (u32, *mut woff2_Font_Table)>,
    pub fonts: Vec<woff2_Font>,
}
impl woff2_FontCollection {
    pub unsafe fn move_from(&mut self, _a0: *mut woff2_FontCollection) {
        (&raw mut self.flavor).write((*_a0).flavor);
        (&raw mut self.header_version).write((*_a0).header_version);
        (&raw mut self.tables).write(std::mem::take(&mut (*_a0).tables));
        (&raw mut self.fonts).write(std::mem::take(&mut (*_a0).fonts));
    }
    pub unsafe fn move_assign(
        &mut self,
        _a0: *mut woff2_FontCollection,
    ) -> *mut woff2_FontCollection {
        self.flavor = (*_a0).flavor;
        self.header_version = (*_a0).header_version;
        {
            self.tables = std::mem::take(&mut (*_a0).tables);
        };
        {
            self.fonts = std::mem::take(&mut (*_a0).fonts);
        };
        return &mut (*(self as *mut woff2_FontCollection));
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
        if len != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, len)
        }
        __tmp_0
    };
    (*offset) = (*offset).wrapping_add(len);
}
impl woff2_Font {
    pub unsafe fn FindTable_2(&mut self, mut tag: u32) -> *mut woff2_Font_Table {
        let mut it: UnsafeBidirectionalIterator<(u32, woff2_Font_Table)> = self.tables.find(&tag);
        return if it == self.tables.end() {
            std::ptr::null_mut()
        } else {
            (&mut (*it.iter_deref()).1 as *mut woff2_Font_Table)
        };
    }
}
impl woff2_Font {
    pub unsafe fn FindTable_3(&self, mut tag: u32) -> *const woff2_Font_Table {
        let mut it: UnsafeBidirectionalIterator<(u32, woff2_Font_Table)> = self.tables.find(&tag);
        return if it == self.tables.end() {
            std::ptr::null()
        } else {
            (&(*it.iter_deref()).1 as *const woff2_Font_Table)
        };
    }
}
impl woff2_Font {
    pub unsafe fn OutputOrderedTags(&self) -> Vec<u32> {
        let mut output_order: Vec<u32> = Vec::new();
        'loop_: for i in IterRange::new(self.tables.begin(), self.tables.end()) {
            let i: *const (u32, woff2_Font_Table) = &(*i.iter_deref());
            let table: *const woff2_Font_Table = &(*i).1;
            if ((((*table).tag) & (2155905152_u32)) != 0) {
                continue 'loop_;
            }
            {
                let a0_clone = (*table).tag.clone();
                output_order.push(a0_clone)
            };
        }
        let mut glyf_loc: UnsafeRandomAccessIterator<u32> = {
            let mut __tmp_2 = { output_order.begin() };
            let mut __tmp_3 = { output_order.end() };
            let mut __it = (__tmp_2).clone();
            while __it != __tmp_3
                && *__it.iter_deref()
                    != (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0))
            {
                __it.iter_inc();
            }
            __it
        };
        let mut loca_loc: UnsafeRandomAccessIterator<u32> = {
            let mut __tmp_4 = { output_order.begin() };
            let mut __tmp_5 = { output_order.end() };
            let mut __it = (__tmp_4).clone();
            while __it != __tmp_5
                && *__it.iter_deref()
                    != (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2))
            {
                __it.iter_inc();
            }
            __it
        };
        if (glyf_loc != output_order.end()) && (loca_loc != output_order.end()) {
            {
                let mut __tmp_6 = { <UnsafeRandomAccessIterator<u32>>::from((loca_loc).clone()) };
                let pos = __tmp_6
                    .iter_distance(&UnsafeRandomAccessIterator::Vec(output_order.as_mut_ptr()))
                    as usize;
                output_order.remove(pos);
                (__tmp_6).clone()
            };
            {
                let pos = <UnsafeRandomAccessIterator<u32>>::from(
                    {
                        let mut __tmp_7 = { output_order.begin() };
                        let mut __tmp_8 = { output_order.end() };
                        let mut __it = (__tmp_7).clone();
                        while __it != __tmp_8
                            && *__it.iter_deref()
                                != (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0))
                        {
                            __it.iter_inc();
                        }
                        __it
                    }
                    .iter_add(1_isize),
                )
                .iter_distance(&UnsafeRandomAccessIterator::Vec(output_order.as_mut_ptr()))
                    as usize;
                UnsafeRandomAccessIterator::Vec(output_order.insert_mut(
                    pos,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
                ))
            };
        }
        return std::mem::take(&mut output_order);
    }
}
pub unsafe fn ReadTrueTypeFont_33(
    mut file: *mut woff2_Buffer,
    mut data: *const u8,
    mut len: usize,
    mut font: *mut woff2_Font,
) -> bool {
    if (!(unsafe { woff2_Buffer::ReadU16(&mut (*file), (&mut (*font).num_tables as *mut u16)) }))
        || (!(unsafe { woff2_Buffer::Skip(&mut (*file), 6_usize) }))
    {
        return false;
    }
    let mut intervals: UnsafeMap<u32, (u32, u32)> = UnsafeMap::new();
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < ((*font).num_tables as i32)) {
            'for_body: {
                let mut table: woff2_Font_Table = <woff2_Font_Table>::default();
                table.flag_byte = 0_u8;
                table.reuse_of = std::ptr::null_mut();
                if (((!(unsafe {
                    woff2_Buffer::ReadU32(&mut (*file), (&mut table.tag as *mut u32))
                })) || (!(unsafe {
                    woff2_Buffer::ReadU32(&mut (*file), (&mut table.checksum as *mut u32))
                }))) || (!(unsafe {
                    woff2_Buffer::ReadU32(&mut (*file), (&mut table.offset as *mut u32))
                }))) || (!(unsafe {
                    woff2_Buffer::ReadU32(&mut (*file), (&mut table.length as *mut u32))
                })) {
                    return false;
                }
                if ((((table.offset) & (3_u32)) != (0_u32)) || ((table.length as usize) > (len)))
                    || (((len).wrapping_sub((table.length as usize))) < (table.offset as usize))
                {
                    return false;
                }
                (*intervals.subscript(&table.offset, || 0_u32)) = table.length;
                table.data = data.offset((table.offset) as isize);
                if (*font).tables.find(&table.tag) != (*font).tables.end() {
                    return false;
                }
                (*(*font)
                    .tables
                    .subscript(&table.tag, || <woff2_Font_Table>::default())) = (table).clone();
            }
            i.prefix_inc();
        }
    }
    let mut last_offset: u32 = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64))))
        as u32);
    'loop_: for i in IterRange::new(intervals.begin(), intervals.end()) {
        let i: *const (u32, u32) = &(*i.iter_deref());
        if (((*i).0) < (last_offset)) || ((((*i).0).wrapping_add((*i).1)) < ((*i).0)) {
            return false;
        }
        last_offset = ((*i).0).wrapping_add((*i).1);
    }
    let mut head_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_2(
            &mut (*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
        )
    })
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
    mut all_tables: *mut UnsafeMap<u32, (u32, *mut woff2_Font_Table)>,
) -> bool {
    if !(unsafe { woff2_Buffer::ReadU32(&mut (*file), (&mut (*font).flavor as *mut u32)) }) {
        return false;
    }
    if !(unsafe { ReadTrueTypeFont_33(file, data, len, font) }) {
        return false;
    };
    'loop_: for entry in IterRange::new((*font).tables.begin(), (*font).tables.end()) {
        let entry: *mut (u32, woff2_Font_Table) = &mut (*entry.iter_deref());
        let table: *mut woff2_Font_Table = &mut (*entry).1;
        if (*all_tables).find(&(*table).offset) == (*all_tables).end() {
            (*(*all_tables).subscript(&(*table).offset, || std::ptr::null_mut())) =
                (unsafe { woff2_Font::FindTable_2(&mut (*font), (*table).tag) });
        } else {
            (*table).reuse_of =
                (*(*all_tables).subscript(&(*table).offset, || std::ptr::null_mut()));
            if (((*table).tag) != ((*(*table).reuse_of).tag)) {
                return false;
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
    if (!(unsafe {
        woff2_Buffer::ReadU32(
            &mut (*file),
            (&mut (*font_collection).header_version as *mut u32),
        )
    })) || (!(unsafe { woff2_Buffer::ReadU32(&mut (*file), (&mut num_fonts as *mut u32)) }))
    {
        return false;
    }
    let mut offsets: Vec<u32> = Vec::new();
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_fonts as usize)) {
            'for_body: {
                let mut offset: u32 = 0_u32;
                if !(unsafe { woff2_Buffer::ReadU32(&mut (*file), (&mut offset as *mut u32)) }) {
                    return false;
                }
                {
                    let a0_clone = offset.clone();
                    offsets.push(a0_clone)
                };
            }
            i.postfix_inc();
        }
    }
    (*font_collection)
        .fonts
        .resize_with(offsets.len(), || <woff2_Font>::default());
    let mut font_it: UnsafeRandomAccessIterator<woff2_Font> = (*font_collection).fonts.begin();
    let mut all_tables: UnsafeMap<u32, (u32, *mut woff2_Font_Table)> = UnsafeMap::new();
    'loop_: for offset in IterRange::new(offsets.begin(), offsets.end()) {
        let offset: u32 = (*offset.iter_deref());
        if !(unsafe { woff2_Buffer::set_offset(&mut (*file), (offset as usize)) }) {
            return false;
        }
        let font: *mut woff2_Font = &mut (*font_it.iter_post_inc().iter_deref());
        if !(unsafe {
            ReadCollectionFont_34(
                file,
                data,
                len,
                (font),
                (&mut all_tables as *mut UnsafeMap<u32, (u32, *mut woff2_Font_Table)>),
            )
        }) {
            return false;
        }
    }
    return true;
}
pub unsafe fn ReadFont_36(mut data: *const u8, mut len: usize, mut font: *mut woff2_Font) -> bool {
    let mut file: woff2_Buffer = {
        let mut __v: woff2_Buffer = <woff2_Buffer>::zero_init();
        woff2_Buffer::construct(&mut __v, { data }, { len });
        __v
    };
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut (*font).flavor as *mut u32)) }) {
        return false;
    }
    if (((*font).flavor) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22))) {
        return false;
    }
    return (unsafe { ReadTrueTypeFont_33((&mut file as *mut woff2_Buffer), data, len, font) });
}
pub unsafe fn ReadFontCollection_37(
    mut data: *const u8,
    mut len: usize,
    mut font_collection: *mut woff2_FontCollection,
) -> bool {
    let mut file: woff2_Buffer = {
        let mut __v: woff2_Buffer = <woff2_Buffer>::zero_init();
        woff2_Buffer::construct(&mut __v, { data }, { len });
        __v
    };
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut (*font_collection).flavor as *mut u32)) })
    {
        return false;
    }
    if (((*font_collection).flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        (*font_collection)
            .fonts
            .resize_with(1_usize, || <woff2_Font>::default());
        let font: *mut woff2_Font = &mut (&mut (*font_collection)).fonts[(0_usize)];
        (*font).flavor = (*font_collection).flavor;
        return (unsafe {
            ReadTrueTypeFont_33((&mut file as *mut woff2_Buffer), data, len, (font))
        });
    }
    return (unsafe {
        ReadTrueTypeCollection_35((&mut file as *mut woff2_Buffer), data, len, font_collection)
    });
}
pub unsafe fn FontFileSize_38(font: *const woff2_Font) -> usize {
    let mut max_offset: usize = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64))))
        as usize);
    'loop_: for i in IterRange::new((*font).tables.begin(), (*font).tables.end()) {
        let i: *const (u32, woff2_Font_Table) = &(*i.iter_deref());
        let table: *const woff2_Font_Table = &(*i).1;
        let mut padding_size: usize =
            ((((4_u32).wrapping_sub((((*table).length) & (3_u32)))) & (3_u32)) as usize);
        let mut end_offset: usize = ((padding_size).wrapping_add(((*table).offset as usize)))
            .wrapping_add(((*table).length as usize));
        max_offset = (({
            let mut __tmp_9: u64 = (max_offset as u64);
            let mut __tmp_10: u64 = (end_offset as u64);
            (*{
                let __a: *const _ = &mut __tmp_9;
                let __b: *const _ = &mut __tmp_10;
                if *__a < *__b { __b } else { __a }
            })
        }) as usize);
    }
    return max_offset;
}
pub unsafe fn FontCollectionFileSize_39(font_collection: *const woff2_FontCollection) -> usize {
    let mut max_offset: usize = 0_usize;
    'loop_: for font in IterRange::new(
        (*font_collection).fonts.begin(),
        (*font_collection).fonts.end(),
    ) {
        let font: *const woff2_Font = &(*font.iter_deref());
        max_offset = (({
            let mut __tmp_12: u64 = (max_offset as u64);
            (*match ((&mut ((unsafe { FontFileSize_38(font) }) as u64) as *const u64),) {
                (__tmp_11,) => {
                    let __a: *const _ = &mut __tmp_12;
                    let __b: *const _ = __tmp_11;
                    if *__a < *__b { __b } else { __a }
                }
            })
        }) as usize);
    }
    return max_offset;
}
pub unsafe fn WriteFont_40(font: *const woff2_Font, mut dst: *mut u8, mut dst_size: usize) -> bool {
    let mut offset: usize = 0_usize;
    return (unsafe { WriteFont_41(font, (&mut offset as *mut usize), dst, dst_size) });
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
    if (unsafe { woff2_Font_Table::IsReused(&(*table)) }) {
        table = ((*table).reuse_of).cast_const();
    }
    (unsafe { StoreU32_30((*table).tag, offset, dst) });
    (unsafe { StoreU32_30((*table).checksum, offset, dst) });
    (unsafe { StoreU32_30((*table).offset, offset, dst) });
    (unsafe { StoreU32_30((*table).length, offset, dst) });
    return true;
}
pub unsafe fn WriteTable_43(
    table: *const woff2_Font_Table,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    if !(unsafe { WriteTableRecord_42((table), offset, dst, dst_size) }) {
        return false;
    }
    if !(unsafe { woff2_Font_Table::IsReused(&(*table)) }) {
        if ((((*table).offset).wrapping_add((*table).length)) < ((*table).offset))
            || ((dst_size) < ((((*table).offset).wrapping_add((*table).length)) as usize))
        {
            return false;
        }
        {
            let mut __tmp_13 = { (dst.offset(((*table).offset) as isize) as *mut ::libc::c_void) };
            let mut __tmp_14 = { ((*table).data as *const ::libc::c_void) };
            let mut __tmp_15 = { ((*table).length as usize) };
            if __tmp_15 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_14, __tmp_13, __tmp_15)
            }
            __tmp_13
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
            let mut __tmp_16 = {
                (dst.offset(((*table).offset) as isize)
                    .offset(((*table).length) as isize) as *mut ::libc::c_void)
            };
            let byte_0 = __tmp_16 as *mut u8;
            for offset in 0..padding_size {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_16
        };
    }
    return true;
}
pub unsafe fn WriteFont_41(
    font: *const woff2_Font,
    mut offset: *mut usize,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    if ((dst_size as u64)
        < ((12_u64 as u64).wrapping_add((16_u64 as u64).wrapping_mul(((*font).num_tables as u64)))))
    {
        return false;
    }
    (unsafe { StoreU32_30((*font).flavor, offset, dst) });
    (unsafe { Store16_31(((*font).num_tables as i32), offset, dst) });
    let mut max_pow2: u16 = (if ((*font).num_tables != 0) {
        (unsafe { Log2Floor_25(((*font).num_tables as u32)) })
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
    (unsafe { Store16_31((search_range as i32), offset, dst) });
    (unsafe { Store16_31((max_pow2 as i32), offset, dst) });
    (unsafe { Store16_31((range_shift as i32), offset, dst) });
    'loop_: for i in IterRange::new((*font).tables.begin(), (*font).tables.end()) {
        let i: *const (u32, woff2_Font_Table) = &(*i.iter_deref());
        if !(unsafe { WriteTable_43(&(*i).1, offset, dst, dst_size) }) {
            return false;
        }
    }
    return true;
}
pub unsafe fn WriteFontCollection_44(
    font_collection: *const woff2_FontCollection,
    mut dst: *mut u8,
    mut dst_size: usize,
) -> bool {
    let mut offset: usize = 0_usize;
    if (((*font_collection).flavor)
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)))
    {
        return (unsafe {
            WriteFont_41(
                &(&(*font_collection)).fonts[(0_usize)],
                (&mut offset as *mut usize),
                dst,
                dst_size,
            )
        });
    }
    (unsafe {
        StoreU32_30(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22)),
            (&mut offset as *mut usize),
            dst,
        )
    });
    (unsafe {
        StoreU32_30(
            (*font_collection).header_version,
            (&mut offset as *mut usize),
            dst,
        )
    });
    (unsafe {
        StoreU32_30(
            (((*font_collection).fonts.len()) as u32),
            (&mut offset as *mut usize),
            dst,
        )
    });
    let mut offset_table: usize = offset;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*font_collection).fonts.len())) {
            'for_body: {
                (unsafe { StoreU32_30(0_u32, (&mut offset as *mut usize), dst) });
            }
            i.postfix_inc();
        }
    }
    if (((*font_collection).header_version) == (131072_u32)) {
        (unsafe { StoreU32_30(0_u32, (&mut offset as *mut usize), dst) });
        (unsafe { StoreU32_30(0_u32, (&mut offset as *mut usize), dst) });
        (unsafe { StoreU32_30(0_u32, (&mut offset as *mut usize), dst) });
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*font_collection).fonts.len())) {
            'for_body: {
                let font: *const woff2_Font = &(&(*font_collection)).fonts[(i)];
                (unsafe { StoreU32_30((offset as u32), (&mut offset_table as *mut usize), dst) });
                if !(unsafe { WriteFont_41(font, (&mut offset as *mut usize), dst, dst_size) }) {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub unsafe fn NumGlyphs_45(font: *const woff2_Font) -> i32 {
    let mut head_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
        )
    });
    let mut loca_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
        )
    });
    if (((head_table).is_null()) || ((loca_table).is_null())) || (((*head_table).length) < (52_u32))
    {
        return 0;
    }
    let mut index_fmt: i32 = (unsafe { IndexFormat_46(font) });
    let mut loca_record_size: i32 = (if ((index_fmt) == (0)) { 2 } else { 4 });
    if (((*loca_table).length) < (loca_record_size as u32)) {
        return 0;
    }
    return (((((*loca_table).length).wrapping_div((loca_record_size as u32))).wrapping_sub(1_u32))
        as i32);
}
pub unsafe fn IndexFormat_46(font: *const woff2_Font) -> i32 {
    let mut head_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
        )
    });
    if (head_table).is_null() {
        return 0;
    }
    return ((*(*head_table).data.offset((51) as isize)) as i32);
}
impl woff2_Font_Table {
    pub unsafe fn IsReused(&self) -> bool {
        return !((self.reuse_of).is_null());
    }
}
pub unsafe fn GetGlyphData_47(
    font: *const woff2_Font,
    mut glyph_index: i32,
    mut glyph_data: *mut *const u8,
    mut glyph_size: *mut usize,
) -> bool {
    if ((glyph_index) < (0)) {
        return false;
    }
    let mut head_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kHeadTableTag_1)),
        )
    });
    let mut loca_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)),
        )
    });
    let mut glyf_table: *const woff2_Font_Table = (unsafe {
        woff2_Font::FindTable_3(
            &(*font),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)),
        )
    });
    if ((((head_table).is_null()) || ((loca_table).is_null())) || ((glyf_table).is_null()))
        || (((*head_table).length) < (52_u32))
    {
        return false;
    }
    let mut index_fmt: i32 = (unsafe { IndexFormat_46(font) });
    let mut loca_buf: woff2_Buffer = {
        let mut __v: woff2_Buffer = <woff2_Buffer>::zero_init();
        woff2_Buffer::construct(&mut __v, { (*loca_table).data }, {
            ((*loca_table).length as usize)
        });
        __v
    };
    if ((index_fmt) == (0)) {
        let mut offset1: u16 = 0_u16;
        let mut offset2: u16 = 0_u16;
        if ((((!(unsafe { woff2_Buffer::Skip(&mut loca_buf, (((2) * (glyph_index)) as usize)) }))
            || (!(unsafe { woff2_Buffer::ReadU16(&mut loca_buf, (&mut offset1 as *mut u16)) })))
            || (!(unsafe { woff2_Buffer::ReadU16(&mut loca_buf, (&mut offset2 as *mut u16)) })))
            || ((offset2 as i32) < (offset1 as i32)))
            || ((((2) * (offset2 as i32)) as u32) > ((*glyf_table).length))
        {
            return false;
        }
        (*glyph_data) = (*glyf_table).data.offset(((2) * (offset1 as i32)) as isize);
        (*glyph_size) = (((2) * ((offset2 as i32) - (offset1 as i32))) as usize);
    } else {
        let mut offset1: u32 = 0_u32;
        let mut offset2: u32 = 0_u32;
        if ((((!(unsafe { woff2_Buffer::Skip(&mut loca_buf, (((4) * (glyph_index)) as usize)) }))
            || (!(unsafe { woff2_Buffer::ReadU32(&mut loca_buf, (&mut offset1 as *mut u32)) })))
            || (!(unsafe { woff2_Buffer::ReadU32(&mut loca_buf, (&mut offset2 as *mut u32)) })))
            || ((offset2) < (offset1)))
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
    let mut it: UnsafeBidirectionalIterator<(u32, woff2_Font_Table)> = (*font)
        .tables
        .find(&(*std::cell::LazyCell::force_mut(&mut *&raw mut kDsigTableTag_3)));
    if it != (*font).tables.end() {
        (*font).tables.erase(&(it).clone());
        (*font).num_tables = (((*font).tables.len()) as u16);
    }
    return true;
}
pub unsafe fn GetFileContent_49(mut filename: Vec<libc::c_char>) -> Vec<libc::c_char> {
    let mut ifs: ::std::fs::File = {
        use ::std::os::unix::ffi::OsStrExt;
        ::std::fs::File::open(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(filename.as_ptr()).to_bytes(),
        ))
        .unwrap()
    };
    return {
        let mut __bytes: Vec<u8> = Vec::new();
        let mut __f = &ifs;
        __f.read_to_end(&mut __bytes)
            .expect("couldn't read the file");
        let mut __buf: Vec<libc::c_char> = __bytes.iter().map(|&b| b as libc::c_char).collect();
        __buf.push(0);
        __buf
    };
}
pub unsafe fn SetFileContents_50(
    mut filename: Vec<libc::c_char>,
    mut start: UnsafeRandomAccessIterator<libc::c_char>,
    mut end: UnsafeRandomAccessIterator<libc::c_char>,
) {
    let mut ofs: ::std::fs::File = {
        use ::std::os::unix::ffi::OsStrExt;
        ::std::fs::File::create(::std::ffi::OsStr::from_bytes(
            ::std::ffi::CStr::from_ptr(filename.as_ptr()).to_bytes(),
        ))
        .unwrap()
    };
    {
        let mut __tmp_0 = { (end).clone() };
        let mut __it = (start).clone();
        let __out = &mut ofs;
        let mut __bytes: Vec<u8> = Vec::new();
        while __it != __tmp_0 {
            __bytes.push(*__it.iter_deref() as u8);
            __it.iter_inc();
        }
        __out.write_all(&__bytes);
        __out.try_clone().unwrap()
    };
}
pub unsafe fn PrintTag_51(mut tag: i32) -> Vec<libc::c_char> {
    if (((tag as u32) & (2155905152_u32)) != 0) {
        return std::slice::from_raw_parts(
            c"_xfm".as_ptr(),
            (0..).take_while(|&i| *c"_xfm".as_ptr().add(i) != 0).count() + 1,
        )
        .to_vec();
    }
    let mut printable: [libc::c_char; 4] = [
        ((((tag) >> (24)) & (255)) as libc::c_char),
        ((((tag) >> (16)) & (255)) as libc::c_char),
        ((((tag) >> (8)) & (255)) as libc::c_char),
        (((tag) & (255)) as libc::c_char),
    ];
    return std::slice::from_raw_parts((printable.as_mut_ptr()).cast_const(), 4_usize)
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect();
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
        (unsafe {
            libc::fprintf(
                libcc2rs::stderr_unsafe() as *mut ::libc::FILE,
                c"One argument, the input filename, must be provided.\n".as_ptr()
                    as *const libc::c_char,
            )
        });
        return 1;
    }
    let mut filename: Vec<libc::c_char> = {
        let mut __tmp_1 = { (*argv.offset((1) as isize)).cast_const() };
        std::slice::from_raw_parts(
            __tmp_1,
            (0..).take_while(|&i| *__tmp_1.add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let mut outfilename: Vec<libc::c_char> = {
        let mut __tmp2 = {
            let __range = 0_usize
                ..::std::cmp::min(
                    0_usize
                        + match filename.iter().rposition(|&c| {
                            ::std::ffi::CStr::from_ptr(c".".as_ptr())
                                .to_bytes()
                                .contains(&(c as u8))
                        }) {
                            Some(idx) => idx,
                            None => usize::MAX,
                        },
                    (*(&mut filename as *const Vec<libc::c_char>)).len() - 1,
                );
            let mut __tmp1 = (&*(&mut filename as *const Vec<libc::c_char>))[__range].to_vec();
            __tmp1.push(0);
            __tmp1
        }
        .clone();
        __tmp2.pop();
        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
            c".woff2".as_ptr(),
            (0..).position(|i| *c".woff2".as_ptr().add(i) == 0).unwrap(),
        ));
        __tmp2.push(0);
        __tmp2
    };
    (unsafe {
        libc::fprintf(
            libcc2rs::stdout_unsafe() as *mut ::libc::FILE,
            c"Processing %s => %s\n".as_ptr() as *const libc::c_char,
            (filename.as_ptr()),
            (outfilename.as_ptr()),
        )
    });
    let mut input: Vec<libc::c_char> = (unsafe { GetFileContent_49(filename.clone()) });
    let mut file: woff2_Buffer = {
        let mut __v: woff2_Buffer = <woff2_Buffer>::zero_init();
        woff2_Buffer::construct(&mut __v, { ((input.as_ptr()) as *const u8) }, {
            (input.len() - 1)
        });
        __v
    };
    (unsafe { libc::printf(c"WOFF2Header\n".as_ptr() as *const libc::c_char) });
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
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut signature as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut flavor as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut length as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU16(&mut file, (&mut num_tables as *mut u16)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU16(&mut file, (&mut reserved as *mut u16)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut totalSfntSize as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut totalCompressedSize as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU16(&mut file, (&mut major as *mut u16)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU16(&mut file, (&mut minor as *mut u16)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut metaOffset as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut metaLength as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut metaOrigLength as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut privOffset as *mut u32)) }) {
        return 1;
    }
    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut privLength as *mut u32)) }) {
        return 1;
    }
    if ((signature) != (2001684018_u32)) {
        (unsafe {
            libc::printf(
                c"Invalid signature: %08x\n".as_ptr() as *const libc::c_char,
                (signature),
            )
        });
        return 1;
    }
    (unsafe {
        libc::printf(
            c"signature           0x%08x\n".as_ptr() as *const libc::c_char,
            (signature),
        )
    });
    (unsafe {
        libc::printf(
            c"flavor              0x%08x\n".as_ptr() as *const libc::c_char,
            (flavor),
        )
    });
    (unsafe {
        libc::printf(
            c"length              %d\n".as_ptr() as *const libc::c_char,
            (length),
        )
    });
    (unsafe {
        libc::printf(
            c"numTables           %d\n".as_ptr() as *const libc::c_char,
            (num_tables as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"reserved            %d\n".as_ptr() as *const libc::c_char,
            (reserved as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"totalSfntSize       %d\n".as_ptr() as *const libc::c_char,
            (totalSfntSize),
        )
    });
    (unsafe {
        libc::printf(
            c"totalCompressedSize %d\n".as_ptr() as *const libc::c_char,
            (totalCompressedSize),
        )
    });
    (unsafe {
        libc::printf(
            c"majorVersion        %d\n".as_ptr() as *const libc::c_char,
            (major as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"minorVersion        %d\n".as_ptr() as *const libc::c_char,
            (minor as i32),
        )
    });
    (unsafe {
        libc::printf(
            c"metaOffset          %d\n".as_ptr() as *const libc::c_char,
            (metaOffset),
        )
    });
    (unsafe {
        libc::printf(
            c"metaLength          %d\n".as_ptr() as *const libc::c_char,
            (metaLength),
        )
    });
    (unsafe {
        libc::printf(
            c"metaOrigLength      %d\n".as_ptr() as *const libc::c_char,
            (metaOrigLength),
        )
    });
    (unsafe {
        libc::printf(
            c"privOffset          %d\n".as_ptr() as *const libc::c_char,
            (privOffset),
        )
    });
    (unsafe {
        libc::printf(
            c"privLength          %d\n".as_ptr() as *const libc::c_char,
            (privLength),
        )
    });
    let mut table_tags: Vec<u32> = Vec::new();
    (unsafe {
        libc::printf(
            c"TableDirectory starts at +%zu\n".as_ptr() as *const libc::c_char,
            (unsafe { woff2_Buffer::offset(&file) }),
        )
    });
    (unsafe {
        libc::printf(
            c"Entry offset flags tag  origLength txLength\n".as_ptr() as *const libc::c_char
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_tables as i32)) {
            'for_body: {
                let mut offset: usize = (unsafe { woff2_Buffer::offset(&file) });
                let mut flags: u8 = 0_u8;
                let mut tag: u32 = 0_u32;
                let mut origLength: u32 = 0_u32;
                let mut transformLength: u32 = 0_u32;
                if !(unsafe { woff2_Buffer::ReadU8(&mut file, (&mut flags as *mut u8)) }) {
                    return 1;
                }
                if (((flags as i32) & (63)) == (63)) {
                    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut tag as *mut u32)) }) {
                        return 1;
                    }
                } else {
                    tag = (*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownTags_8))
                        [((flags as i32) & (63)) as usize];
                }
                {
                    let a0_clone = tag.clone();
                    table_tags.push(a0_clone)
                };
                if !(unsafe {
                    ReadBase128_17(
                        (&mut file as *mut woff2_Buffer),
                        (&mut origLength as *mut u32),
                    )
                }) {
                    return 1;
                }
                (unsafe {
                    libc::printf(
                        c"%5d %6zu  0x%02x %s %10d".as_ptr() as *const libc::c_char,
                        (i),
                        (offset),
                        (flags as i32),
                        ((unsafe { PrintTag_51((tag as i32)) }).as_ptr()),
                        (origLength),
                    )
                });
                let mut xform_version: u8 = ((((flags as i32) >> (6)) & (3)) as u8);
                if ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kGlyfTableTag_0)))
                    || ((tag) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kLocaTableTag_2)))
                {
                    if ((xform_version as i32) == (0)) {
                        if !(unsafe {
                            ReadBase128_17(
                                (&mut file as *mut woff2_Buffer),
                                (&mut transformLength as *mut u32),
                            )
                        }) {
                            return 1;
                        }
                        (unsafe {
                            libc::printf(c" %8d".as_ptr() as *const libc::c_char, (transformLength))
                        });
                    }
                } else if ((xform_version as i32) > (0)) {
                    if !(unsafe {
                        ReadBase128_17(
                            (&mut file as *mut woff2_Buffer),
                            (&mut transformLength as *mut u32),
                        )
                    }) {
                        return 1;
                    }
                    (unsafe {
                        libc::printf(c" %8d".as_ptr() as *const libc::c_char, (transformLength))
                    });
                }
                (unsafe { libc::printf(c"\n".as_ptr() as *const libc::c_char) });
            }
            i.postfix_inc();
        }
    }
    if ((flavor) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kTtcFontFlavor_22))) {
        let mut version: u32 = 0_u32;
        let mut numFonts: u32 = 0_u32;
        if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut version as *mut u32)) }) {
            return 1;
        }
        if !(unsafe {
            Read255UShort_12(
                (&mut file as *mut woff2_Buffer),
                (&mut numFonts as *mut u32),
            )
        }) {
            return 1;
        }
        (unsafe {
            libc::printf(
                c"CollectionHeader 0x%08x %d fonts\n".as_ptr() as *const libc::c_char,
                (version),
                (numFonts),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i as u32) < (numFonts)) {
                'for_body: {
                    let mut numTables: u32 = 0_u32;
                    let mut flavor: u32 = 0_u32;
                    if !(unsafe {
                        Read255UShort_12(
                            (&mut file as *mut woff2_Buffer),
                            (&mut numTables as *mut u32),
                        )
                    }) {
                        return 1;
                    }
                    if !(unsafe { woff2_Buffer::ReadU32(&mut file, (&mut flavor as *mut u32)) }) {
                        return 1;
                    }
                    (unsafe {
                        libc::printf(
                            c"CollectionFontEntry %d flavor 0x%08x %d tables\n".as_ptr()
                                as *const libc::c_char,
                            (i),
                            (flavor),
                            (numTables),
                        )
                    });
                    {
                        let mut j: i32 = 0;
                        'loop_: while ((j as u32) < (numTables)) {
                            'for_body: {
                                let mut table_idx: u32 = 0_u32;
                                if !(unsafe {
                                    Read255UShort_12(
                                        (&mut file as *mut woff2_Buffer),
                                        (&mut table_idx as *mut u32),
                                    )
                                }) {
                                    return 1;
                                }
                                if ((table_idx as usize) >= (table_tags.len())) {
                                    return 1;
                                }
                                (unsafe {
                                    libc::printf(
                                        c"  %d %s (idx %d)\n".as_ptr() as *const libc::c_char,
                                        (j),
                                        ((unsafe {
                                            PrintTag_51((table_tags[(table_idx as usize)] as i32))
                                        })
                                        .as_ptr()),
                                        (table_idx),
                                    )
                                });
                            }
                            j.postfix_inc();
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
    (unsafe {
        libc::printf(
            c"TableDirectory ends at +%zu\n".as_ptr() as *const libc::c_char,
            (unsafe { woff2_Buffer::offset(&file) }),
        )
    });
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

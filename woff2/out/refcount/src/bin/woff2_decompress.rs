extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static kGlyfTableTag_0: Value<u32> = Rc::new(RefCell::new(1735162214_u32));
);
thread_local!(
    pub static kHeadTableTag_1: Value<u32> = Rc::new(RefCell::new(1751474532_u32));
);
thread_local!(
    pub static kLocaTableTag_2: Value<u32> = Rc::new(RefCell::new(1819239265_u32));
);
thread_local!(
    pub static kDsigTableTag_3: Value<u32> = Rc::new(RefCell::new(1146308935_u32));
);
thread_local!(
    pub static kCffTableTag_4: Value<u32> = Rc::new(RefCell::new(1128678944_u32));
);
thread_local!(
    pub static kHmtxTableTag_5: Value<u32> = Rc::new(RefCell::new(1752003704_u32));
);
thread_local!(
    pub static kHheaTableTag_6: Value<u32> = Rc::new(RefCell::new(1751672161_u32));
);
thread_local!(
    pub static kMaxpTableTag_7: Value<u32> = Rc::new(RefCell::new(1835104368_u32));
);
thread_local!(
    pub static kKnownTags_8: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ((((((('c' as i8) as i32) << 24) | ((('m' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('p' as i8) as i32)) as u32),
        ((((((('h' as i8) as i32) << 24) | ((('e' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('d' as i8) as i32)) as u32),
        ((((((('h' as i8) as i32) << 24) | ((('h' as i8) as i32) << 16))
            | ((('e' as i8) as i32) << 8))
            | (('a' as i8) as i32)) as u32),
        ((((((('h' as i8) as i32) << 24) | ((('m' as i8) as i32) << 16))
            | ((('t' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('m' as i8) as i32) << 24) | ((('a' as i8) as i32) << 16))
            | ((('x' as i8) as i32) << 8))
            | (('p' as i8) as i32)) as u32),
        ((((((('n' as i8) as i32) << 24) | ((('a' as i8) as i32) << 16))
            | ((('m' as i8) as i32) << 8))
            | (('e' as i8) as i32)) as u32),
        ((((((('O' as i8) as i32) << 24) | ((('S' as i8) as i32) << 16))
            | ((('/' as i8) as i32) << 8))
            | (('2' as i8) as i32)) as u32),
        ((((((('p' as i8) as i32) << 24) | ((('o' as i8) as i32) << 16))
            | ((('s' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('c' as i8) as i32) << 24) | ((('v' as i8) as i32) << 16))
            | ((('t' as i8) as i32) << 8))
            | ((' ' as i8) as i32)) as u32),
        ((((((('f' as i8) as i32) << 24) | ((('p' as i8) as i32) << 16))
            | ((('g' as i8) as i32) << 8))
            | (('m' as i8) as i32)) as u32),
        ((((((('g' as i8) as i32) << 24) | ((('l' as i8) as i32) << 16))
            | ((('y' as i8) as i32) << 8))
            | (('f' as i8) as i32)) as u32),
        ((((((('l' as i8) as i32) << 24) | ((('o' as i8) as i32) << 16))
            | ((('c' as i8) as i32) << 8))
            | (('a' as i8) as i32)) as u32),
        ((((((('p' as i8) as i32) << 24) | ((('r' as i8) as i32) << 16))
            | ((('e' as i8) as i32) << 8))
            | (('p' as i8) as i32)) as u32),
        ((((((('C' as i8) as i32) << 24) | ((('F' as i8) as i32) << 16))
            | ((('F' as i8) as i32) << 8))
            | ((' ' as i8) as i32)) as u32),
        ((((((('V' as i8) as i32) << 24) | ((('O' as i8) as i32) << 16))
            | ((('R' as i8) as i32) << 8))
            | (('G' as i8) as i32)) as u32),
        ((((((('E' as i8) as i32) << 24) | ((('B' as i8) as i32) << 16))
            | ((('D' as i8) as i32) << 8))
            | (('T' as i8) as i32)) as u32),
        ((((((('E' as i8) as i32) << 24) | ((('B' as i8) as i32) << 16))
            | ((('L' as i8) as i32) << 8))
            | (('C' as i8) as i32)) as u32),
        ((((((('g' as i8) as i32) << 24) | ((('a' as i8) as i32) << 16))
            | ((('s' as i8) as i32) << 8))
            | (('p' as i8) as i32)) as u32),
        ((((((('h' as i8) as i32) << 24) | ((('d' as i8) as i32) << 16))
            | ((('m' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('k' as i8) as i32) << 24) | ((('e' as i8) as i32) << 16))
            | ((('r' as i8) as i32) << 8))
            | (('n' as i8) as i32)) as u32),
        ((((((('L' as i8) as i32) << 24) | ((('T' as i8) as i32) << 16))
            | ((('S' as i8) as i32) << 8))
            | (('H' as i8) as i32)) as u32),
        ((((((('P' as i8) as i32) << 24) | ((('C' as i8) as i32) << 16))
            | ((('L' as i8) as i32) << 8))
            | (('T' as i8) as i32)) as u32),
        ((((((('V' as i8) as i32) << 24) | ((('D' as i8) as i32) << 16))
            | ((('M' as i8) as i32) << 8))
            | (('X' as i8) as i32)) as u32),
        ((((((('v' as i8) as i32) << 24) | ((('h' as i8) as i32) << 16))
            | ((('e' as i8) as i32) << 8))
            | (('a' as i8) as i32)) as u32),
        ((((((('v' as i8) as i32) << 24) | ((('m' as i8) as i32) << 16))
            | ((('t' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('B' as i8) as i32) << 24) | ((('A' as i8) as i32) << 16))
            | ((('S' as i8) as i32) << 8))
            | (('E' as i8) as i32)) as u32),
        ((((((('G' as i8) as i32) << 24) | ((('D' as i8) as i32) << 16))
            | ((('E' as i8) as i32) << 8))
            | (('F' as i8) as i32)) as u32),
        ((((((('G' as i8) as i32) << 24) | ((('P' as i8) as i32) << 16))
            | ((('O' as i8) as i32) << 8))
            | (('S' as i8) as i32)) as u32),
        ((((((('G' as i8) as i32) << 24) | ((('S' as i8) as i32) << 16))
            | ((('U' as i8) as i32) << 8))
            | (('B' as i8) as i32)) as u32),
        ((((((('E' as i8) as i32) << 24) | ((('B' as i8) as i32) << 16))
            | ((('S' as i8) as i32) << 8))
            | (('C' as i8) as i32)) as u32),
        ((((((('J' as i8) as i32) << 24) | ((('S' as i8) as i32) << 16))
            | ((('T' as i8) as i32) << 8))
            | (('F' as i8) as i32)) as u32),
        ((((((('M' as i8) as i32) << 24) | ((('A' as i8) as i32) << 16))
            | ((('T' as i8) as i32) << 8))
            | (('H' as i8) as i32)) as u32),
        ((((((('C' as i8) as i32) << 24) | ((('B' as i8) as i32) << 16))
            | ((('D' as i8) as i32) << 8))
            | (('T' as i8) as i32)) as u32),
        ((((((('C' as i8) as i32) << 24) | ((('B' as i8) as i32) << 16))
            | ((('L' as i8) as i32) << 8))
            | (('C' as i8) as i32)) as u32),
        ((((((('C' as i8) as i32) << 24) | ((('O' as i8) as i32) << 16))
            | ((('L' as i8) as i32) << 8))
            | (('R' as i8) as i32)) as u32),
        ((((((('C' as i8) as i32) << 24) | ((('P' as i8) as i32) << 16))
            | ((('A' as i8) as i32) << 8))
            | (('L' as i8) as i32)) as u32),
        ((((((('S' as i8) as i32) << 24) | ((('V' as i8) as i32) << 16))
            | ((('G' as i8) as i32) << 8))
            | ((' ' as i8) as i32)) as u32),
        ((((((('s' as i8) as i32) << 24) | ((('b' as i8) as i32) << 16))
            | ((('i' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('a' as i8) as i32) << 24) | ((('c' as i8) as i32) << 16))
            | ((('n' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('a' as i8) as i32) << 24) | ((('v' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('r' as i8) as i32)) as u32),
        ((((((('b' as i8) as i32) << 24) | ((('d' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('b' as i8) as i32) << 24) | ((('l' as i8) as i32) << 16))
            | ((('o' as i8) as i32) << 8))
            | (('c' as i8) as i32)) as u32),
        ((((((('b' as i8) as i32) << 24) | ((('s' as i8) as i32) << 16))
            | ((('l' as i8) as i32) << 8))
            | (('n' as i8) as i32)) as u32),
        ((((((('c' as i8) as i32) << 24) | ((('v' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('r' as i8) as i32)) as u32),
        ((((((('f' as i8) as i32) << 24) | ((('d' as i8) as i32) << 16))
            | ((('s' as i8) as i32) << 8))
            | (('c' as i8) as i32)) as u32),
        ((((((('f' as i8) as i32) << 24) | ((('e' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('f' as i8) as i32) << 24) | ((('m' as i8) as i32) << 16))
            | ((('t' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('f' as i8) as i32) << 24) | ((('v' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('r' as i8) as i32)) as u32),
        ((((((('g' as i8) as i32) << 24) | ((('v' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('r' as i8) as i32)) as u32),
        ((((((('h' as i8) as i32) << 24) | ((('s' as i8) as i32) << 16))
            | ((('t' as i8) as i32) << 8))
            | (('y' as i8) as i32)) as u32),
        ((((((('j' as i8) as i32) << 24) | ((('u' as i8) as i32) << 16))
            | ((('s' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('l' as i8) as i32) << 24) | ((('c' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('r' as i8) as i32)) as u32),
        ((((((('m' as i8) as i32) << 24) | ((('o' as i8) as i32) << 16))
            | ((('r' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('m' as i8) as i32) << 24) | ((('o' as i8) as i32) << 16))
            | ((('r' as i8) as i32) << 8))
            | (('x' as i8) as i32)) as u32),
        ((((((('o' as i8) as i32) << 24) | ((('p' as i8) as i32) << 16))
            | ((('b' as i8) as i32) << 8))
            | (('d' as i8) as i32)) as u32),
        ((((((('p' as i8) as i32) << 24) | ((('r' as i8) as i32) << 16))
            | ((('o' as i8) as i32) << 8))
            | (('p' as i8) as i32)) as u32),
        ((((((('t' as i8) as i32) << 24) | ((('r' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('k' as i8) as i32)) as u32),
        ((((((('Z' as i8) as i32) << 24) | ((('a' as i8) as i32) << 16))
            | ((('p' as i8) as i32) << 8))
            | (('f' as i8) as i32)) as u32),
        ((((((('S' as i8) as i32) << 24) | ((('i' as i8) as i32) << 16))
            | ((('l' as i8) as i32) << 8))
            | (('f' as i8) as i32)) as u32),
        ((((((('G' as i8) as i32) << 24) | ((('l' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('G' as i8) as i32) << 24) | ((('l' as i8) as i32) << 16))
            | ((('o' as i8) as i32) << 8))
            | (('c' as i8) as i32)) as u32),
        ((((((('F' as i8) as i32) << 24) | ((('e' as i8) as i32) << 16))
            | ((('a' as i8) as i32) << 8))
            | (('t' as i8) as i32)) as u32),
        ((((((('S' as i8) as i32) << 24) | ((('i' as i8) as i32) << 16))
            | ((('l' as i8) as i32) << 8))
            | (('l' as i8) as i32)) as u32),
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct woff2_Buffer {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<u8>,
    #[offset(8)]
    length_: usize,
    #[offset(16)]
    offset_: usize,
}
impl woff2_Buffer {
    pub fn constructor_1(this: Ptr<Self>, mut data: Ptr<u8>, mut len: usize) {
        field!(this, buffer_).write((data).clone());
        field!(this, length_).write(len);
        field!(this, offset_).write(0_usize);
    }
    pub fn Skip(this: LvalueRef<Self>, mut n_bytes: usize) -> bool {
        let this = this.as_pointer();
        return ({ woff2_Buffer::Read(LvalueRef::bind(this.clone()), Ptr::<u8>::null(), n_bytes) });
    }
    pub fn Read(this: LvalueRef<Self>, mut data: Ptr<u8>, mut n_bytes: usize) -> bool {
        let this = this.as_pointer();
        if (n_bytes > (((1024 * 1024) * 1024) as usize)) {
            return false;
        }
        if ((this.with(|__s| __s.offset_)).wrapping_add(n_bytes) > this.with(|__s| __s.length_))
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(n_bytes))
        {
            return false;
        }
        if !(data).is_null() {
            {
                let mut __tmp_0 = { (data).to_any() };
                (__tmp_0).memcpy(
                    &((this
                        .with(|__s| __s.buffer_.clone())
                        .offset((this.with(|__s| __s.offset_)) as isize))
                    .to_any()),
                    (n_bytes),
                );
                ((__tmp_0).clone())
            };
        }
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(n_bytes) });
        return true;
    }
    pub fn ReadU8(this: LvalueRef<Self>, mut value: Ptr<u8>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 1_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(1_usize))
        {
            return false;
        }
        value.write(
            (elem!(
                this.with(|__s| __s.buffer_.clone()),
                this.with(|__s| __s.offset_)
            )
            .read()),
        );
        field!(this, offset_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    pub fn ReadU16(this: LvalueRef<Self>, mut value: Ptr<u16>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 2_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(2_usize))
        {
            return false;
        }
        {
            let mut __tmp_1 = { (value).to_any() };
            (__tmp_1).memcpy(
                &((this
                    .with(|__s| __s.buffer_.clone())
                    .offset((this.with(|__s| __s.offset_)) as isize))
                .to_any()),
                (::std::mem::size_of::<u16>()),
            );
            ((__tmp_1).clone())
        };
        let __rhs = u16::from_be((value.read()));
        value.write(__rhs);
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(2_usize) });
        return true;
    }
    pub fn ReadS16(this: LvalueRef<Self>, mut value: Ptr<i16>) -> bool {
        let this = this.as_pointer();
        return ({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(this.clone()),
                value.reinterpret_cast::<u16>(),
            )
        });
    }
    pub fn ReadU24(this: LvalueRef<Self>, mut value: Ptr<u32>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 3_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(3_usize))
        {
            return false;
        }
        value.write(
            (((((elem!(
                this.with(|__s| __s.buffer_.clone()),
                this.with(|__s| __s.offset_)
            )
            .read()) as u32)
                << 16)
                | (((elem!(
                    this.with(|__s| __s.buffer_.clone()),
                    (this.with(|__s| __s.offset_)).wrapping_add(1_usize)
                )
                .read()) as u32)
                    << 8))
                | ((elem!(
                    this.with(|__s| __s.buffer_.clone()),
                    (this.with(|__s| __s.offset_)).wrapping_add(2_usize)
                )
                .read()) as u32)),
        );
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(3_usize) });
        return true;
    }
    pub fn ReadU32(this: LvalueRef<Self>, mut value: Ptr<u32>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 4_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(4_usize))
        {
            return false;
        }
        {
            let mut __tmp_2 = { (value).to_any() };
            (__tmp_2).memcpy(
                &((this
                    .with(|__s| __s.buffer_.clone())
                    .offset((this.with(|__s| __s.offset_)) as isize))
                .to_any()),
                (::std::mem::size_of::<u32>()),
            );
            ((__tmp_2).clone())
        };
        let __rhs = u32::from_be((value.read()));
        value.write(__rhs);
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(4_usize) });
        return true;
    }
    pub fn ReadS32(this: LvalueRef<Self>, mut value: Ptr<i32>) -> bool {
        let this = this.as_pointer();
        return ({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(this.clone()),
                value.reinterpret_cast::<u32>(),
            )
        });
    }
    pub fn ReadTag(this: LvalueRef<Self>, mut value: Ptr<u32>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 4_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(4_usize))
        {
            return false;
        }
        {
            let mut __tmp_3 = { (value).to_any() };
            (__tmp_3).memcpy(
                &((this
                    .with(|__s| __s.buffer_.clone())
                    .offset((this.with(|__s| __s.offset_)) as isize))
                .to_any()),
                (::std::mem::size_of::<u32>()),
            );
            ((__tmp_3).clone())
        };
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(4_usize) });
        return true;
    }
    pub fn ReadR64(this: LvalueRef<Self>, mut value: Ptr<u64>) -> bool {
        let this = this.as_pointer();
        if (this.with(|__s| __s.length_) < 8_usize)
            || (this.with(|__s| __s.offset_) > (this.with(|__s| __s.length_)).wrapping_sub(8_usize))
        {
            return false;
        }
        {
            let mut __tmp_4 = { (value).to_any() };
            (__tmp_4).memcpy(
                &((this
                    .with(|__s| __s.buffer_.clone())
                    .offset((this.with(|__s| __s.offset_)) as isize))
                .to_any()),
                (::std::mem::size_of::<u64>()),
            );
            ((__tmp_4).clone())
        };
        field!(this, offset_).write({ (this.with(|__s| __s.offset_)).wrapping_add(8_usize) });
        return true;
    }
    pub fn buffer(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.as_pointer();
        return this.with(|__s| __s.buffer_.clone());
    }
    pub fn offset(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return this.with(|__s| __s.offset_);
    }
    pub fn length(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return this.with(|__s| __s.length_);
    }
    pub fn set_offset(this: LvalueRef<Self>, mut newoffset: usize) -> bool {
        let this = this.as_pointer();
        if (newoffset > this.with(|__s| __s.length_)) {
            return false;
        }
        field!(this, offset_).write(newoffset);
        return true;
    }
}
pub fn Size255UShort_9(mut value: u16) -> usize {
    let mut result: usize = 3_usize;
    if ((value as i32) < 253) {
        result = 1_usize;
    } else if ((value as i32) < 762) {
        result = 2_usize;
    } else {
        result = 3_usize;
    }
    return result;
}
pub fn Write255UShort_10(mut out: Ptr<CxxVector<u8>>, mut value: i32) {
    if (value < 253) {
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new((value as u8)))).as_pointer()).bind_rvalue(),
        );
    } else if (value < 506) {
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(255_u8))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(((value - 253) as u8)))).as_pointer()).bind_rvalue(),
        );
    } else if (value < 762) {
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(254_u8))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(((value - 506) as u8)))).as_pointer()).bind_rvalue(),
        );
    } else {
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(253_u8))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(((value >> 8) as u8)))).as_pointer()).bind_rvalue(),
        );
        CxxVector::push_back_rvalue(
            ((out).clone()).bind_lvalue(),
            ((Rc::new(RefCell::new(((value & 255) as u8)))).as_pointer()).bind_rvalue(),
        );
    }
}
pub fn Store255UShort_11(mut val: i32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    object!(packed, (CxxVector<u8>), |packed| Constructor::construct(
        (packed.clone()),
        ()
    ));
    ({ Write255UShort_10((packed.as_pointer()), val) });
    {
        let __begin1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::begin(
            (packed.as_pointer()).bind_lvalue(),
        )));
        let __end1: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
            (packed.as_pointer()).bind_lvalue(),
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut packed_byte: u8 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(packed_byte);
        }
    }
}
pub fn Read255UShort_12(mut buf: Ptr<woff2_Buffer>, mut value: Ptr<u32>) -> bool {
    let code: Value<u8> = Rc::new(RefCell::new(0_u8));
    if !({ woff2_Buffer::ReadU8(LvalueRef::bind((buf).clone()), (code.as_pointer())) }) {
        return false;
    }
    if (((*code.borrow()) as i32) == kWordCode_13.with(|rc| *rc.borrow())) {
        let result: Value<u16> = Rc::new(RefCell::new(0_u16));
        if !({ woff2_Buffer::ReadU16(LvalueRef::bind((buf).clone()), (result.as_pointer())) }) {
            return false;
        }
        value.write({ ((*result.borrow()) as u32) });
        return true;
    } else if (((*code.borrow()) as i32) == kOneMoreByteCode1_15.with(|rc| *rc.borrow())) {
        let result: Value<u8> = Rc::new(RefCell::new(0_u8));
        if !({ woff2_Buffer::ReadU8(LvalueRef::bind((buf).clone()), (result.as_pointer())) }) {
            return false;
        }
        value.write({
            ((((*result.borrow()) as i32) + kLowestUCode_16.with(|rc| *rc.borrow())) as u32)
        });
        return true;
    } else if (((*code.borrow()) as i32) == kOneMoreByteCode2_14.with(|rc| *rc.borrow())) {
        let result: Value<u8> = Rc::new(RefCell::new(0_u8));
        if !({ woff2_Buffer::ReadU8(LvalueRef::bind((buf).clone()), (result.as_pointer())) }) {
            return false;
        }
        value.write({
            ((((*result.borrow()) as i32) + (kLowestUCode_16.with(|rc| *rc.borrow()) * 2)) as u32)
        });
        return true;
    } else {
        value.write({ ((*code.borrow()) as u32) });
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn ReadBase128_17(mut buf: Ptr<woff2_Buffer>, mut value: Ptr<u32>) -> bool {
    let mut result: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < 5_usize) {
            'for_body: {
                let code: Value<u8> = Rc::new(RefCell::new(0_u8));
                if !({ woff2_Buffer::ReadU8(LvalueRef::bind((buf).clone()), (code.as_pointer())) })
                {
                    return false;
                }
                if (i == 0_usize) && (((*code.borrow()) as i32) == 128) {
                    return false;
                }
                if ((result & 4261412864_u32) != 0) {
                    return false;
                }
                result = ((result << 7) | ((((*code.borrow()) as i32) & 127) as u32));
                if ((((*code.borrow()) as i32) & 128) == 0) {
                    value.write(result);
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
pub fn Base128Size_18(mut n: usize) -> usize {
    let mut size: usize = 1_usize;
    'loop_: while (n >= 128_usize) {
        'for_body: {
            size.prefix_inc();
        }
        n >>= 7;
    }
    return size;
}
pub fn StoreBase128_19(mut len: usize, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    let mut size: usize = ({ Base128Size_18(len) });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < size) {
            'for_body: {
                let mut b: i32 = (((len
                    >> ((7_usize).wrapping_mul((((size).wrapping_sub(i)).wrapping_sub(1_usize)))))
                    & 127_usize) as i32);
                if (i < (size).wrapping_sub(1_usize)) {
                    b |= 128;
                }
                elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((b as u8));
            }
            i.prefix_inc();
        }
    }
}
thread_local!(
    static kWordCode_13: Value<i32> = Rc::new(RefCell::new(253));
);
thread_local!(
    static kOneMoreByteCode2_14: Value<i32> = Rc::new(RefCell::new(254));
);
thread_local!(
    static kOneMoreByteCode1_15: Value<i32> = Rc::new(RefCell::new(255));
);
thread_local!(
    static kLowestUCode_16: Value<i32> = Rc::new(RefCell::new(253));
);
thread_local!(
    pub static kWoff2Signature_20: Value<u32> = Rc::new(RefCell::new(2001684018_u32));
);
thread_local!(
    pub static kWoff2FlagsTransform_21: Value<u32> = Rc::new(RefCell::new(((1 << 8) as u32)));
);
thread_local!(
    pub static kTtcFontFlavor_22: Value<u32> = Rc::new(RefCell::new(1953784678_u32));
);
thread_local!(
    pub static kSfntHeaderSize_23: Value<usize> = Rc::new(RefCell::new(12_usize));
);
thread_local!(
    pub static kSfntEntrySize_24: Value<usize> = Rc::new(RefCell::new(16_usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct woff2_Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    pub on_curve: bool,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct woff2_Table {
    #[offset(0)]
    pub tag: u32,
    #[offset(4)]
    pub flags: u32,
    #[offset(8)]
    pub src_offset: u32,
    #[offset(12)]
    pub src_length: u32,
    #[offset(16)]
    pub transform_length: u32,
    #[offset(20)]
    pub dst_offset: u32,
    #[offset(24)]
    pub dst_length: u32,
    #[offset(32)]
    #[byte_size(8)]
    pub dst_data: Ptr<u8>,
}
impl woff2_Table {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<woff2_Table>>) -> bool {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return ({ this.with(|__s| __s.tag) } < { other.with(|__s| __s.tag) });
    }
}
pub fn Log2Floor_25(mut n: u32) -> i32 {
    return if (n == 0_u32) {
        -1_i32
    } else {
        (31 ^ (n).leading_zeros() as i32)
    };
}
pub fn ComputeULongSum_26(mut buf: Ptr<u8>, mut size: usize) -> u32 {
    let mut checksum: u32 = 0_u32;
    let mut aligned_size: usize = (size & (!3 as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < aligned_size) {
            'for_body: {
                checksum = {
                    (checksum).wrapping_add(
                        (((((((elem!(buf, i).read()) as i32) << 24)
                            | (((elem!(buf, (i).wrapping_add(1_usize)).read()) as i32) << 16))
                            | (((elem!(buf, (i).wrapping_add(2_usize)).read()) as i32) << 8))
                            | ((elem!(buf, (i).wrapping_add(3_usize)).read()) as i32))
                            as u32),
                    )
                };
            }
            i = { (i).wrapping_add(4_usize) };
        }
    }
    if (size != aligned_size) {
        let mut v: u32 = 0_u32;
        {
            let mut i: usize = aligned_size;
            'loop_: while (i < size) {
                'for_body: {
                    v |= (({ ((elem!(buf, i).read()) as i32) } << {
                        ((24_usize).wrapping_sub((8_usize).wrapping_mul((i & 3_usize))))
                    }) as u32);
                }
                i.prefix_inc();
            }
        }
        checksum = { (checksum).wrapping_add(v) };
    }
    return checksum;
}
pub fn CollectionHeaderSize_27(mut header_version: u32, mut num_fonts: u32) -> usize {
    let mut size: usize = 0_usize;
    if (header_version == 131072_u32) {
        size = { (size).wrapping_add(12_usize) };
    }
    if (header_version == 65536_u32) || (header_version == 131072_u32) {
        size = {
            (size).wrapping_add((((12_u32).wrapping_add((4_u32).wrapping_mul(num_fonts))) as usize))
        };
    }
    return size;
}
thread_local!(
    pub static kDefaultMaxSize_28: Value<usize> =
        Rc::new(RefCell::new((((128 * 1024) * 1024) as usize)));
);
pub trait woff2_WOFF2Out {
    fn Write_2(&mut self, buf: AnyPtr, n: usize) -> bool;
    fn Write_3(&mut self, buf: AnyPtr, offset: usize, n: usize) -> bool;
    fn Size(&mut self) -> usize;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(32)]
pub struct woff2_WOFF2StringOut {
    #[offset(8)]
    #[byte_size(8)]
    buf_: Ptr<Vec<i8>>,
    #[offset(16)]
    max_size_: usize,
    #[offset(24)]
    offset_: usize,
}
impl woff2_WOFF2StringOut {
    pub fn MaxSize(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        return this.with(|__s| __s.max_size_);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(32)]
pub struct woff2_WOFF2MemoryOut {
    #[offset(8)]
    #[byte_size(8)]
    buf_: Ptr<u8>,
    #[offset(16)]
    buf_size_: usize,
    #[offset(24)]
    offset_: usize,
}
impl woff2_WOFF2MemoryOut {}
pub fn Round4_29(mut value: u64) -> u64 {
    if ((<u64>::MAX as u64).wrapping_sub(value) < 3_u64) {
        return value;
    }
    return (((value).wrapping_add(3_u64)) & (!3 as u64));
}
pub fn Round4_30(mut value: u32) -> u32 {
    if ((<u32>::MAX as u32).wrapping_sub(value) < 3_u32) {
        return value;
    }
    return (((value).wrapping_add(3_u32)) & (!3 as u32));
}
pub fn StoreU32_31(mut dst: Ptr<u8>, mut offset: usize, mut x: u32) -> usize {
    elem!(dst, offset).write(((x >> 24) as u8));
    elem!(dst, (offset).wrapping_add(1_usize)).write(((x >> 16) as u8));
    elem!(dst, (offset).wrapping_add(2_usize)).write(((x >> 8) as u8));
    elem!(dst, (offset).wrapping_add(3_usize)).write((x as u8));
    return (offset).wrapping_add(4_usize);
}
pub fn Store16_32(mut dst: Ptr<u8>, mut offset: usize, mut x: i32) -> usize {
    elem!(dst, offset).write(((x >> 8) as u8));
    elem!(dst, (offset).wrapping_add(1_usize)).write((x as u8));
    return (offset).wrapping_add(2_usize);
}
pub fn StoreU32_33(mut val: u32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 24) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 16) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 8) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((val as u8));
}
pub fn Store16_34(mut val: i32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 8) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((val as u8));
}
pub fn StoreBytes_35(mut data: Ptr<u8>, mut len: usize, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    {
        let mut __tmp_0 = { (dst.offset((offset.read()) as isize)).to_any() };
        (__tmp_0).memcpy(&((data).to_any()), (len));
        ((__tmp_0).clone())
    };
    offset.write({ (offset.read()).wrapping_add(len) });
}
thread_local!(
    pub static kGlyfOnCurve_36: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
thread_local!(
    pub static kGlyfXShort_37: Value<i32> = Rc::new(RefCell::new((1 << 1)));
);
thread_local!(
    pub static kGlyfYShort_38: Value<i32> = Rc::new(RefCell::new((1 << 2)));
);
thread_local!(
    pub static kGlyfRepeat_39: Value<i32> = Rc::new(RefCell::new((1 << 3)));
);
thread_local!(
    pub static kGlyfThisXIsSame_40: Value<i32> = Rc::new(RefCell::new((1 << 4)));
);
thread_local!(
    pub static kGlyfThisYIsSame_41: Value<i32> = Rc::new(RefCell::new((1 << 5)));
);
thread_local!(
    pub static kOverlapSimple_42: Value<i32> = Rc::new(RefCell::new((1 << 6)));
);
thread_local!(
    pub static FLAG_ARG_1_AND_2_ARE_WORDS_43: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
thread_local!(
    pub static FLAG_WE_HAVE_A_SCALE_44: Value<i32> = Rc::new(RefCell::new((1 << 3)));
);
thread_local!(
    pub static FLAG_MORE_COMPONENTS_45: Value<i32> = Rc::new(RefCell::new((1 << 5)));
);
thread_local!(
    pub static FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46: Value<i32> = Rc::new(RefCell::new((1 << 6)));
);
thread_local!(
    pub static FLAG_WE_HAVE_A_TWO_BY_TWO_47: Value<i32> = Rc::new(RefCell::new((1 << 7)));
);
thread_local!(
    pub static FLAG_WE_HAVE_INSTRUCTIONS_48: Value<i32> = Rc::new(RefCell::new((1 << 8)));
);
thread_local!(
    pub static FLAG_OVERLAP_SIMPLE_BITMAP_49: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
thread_local!(
    pub static kCheckSumAdjustmentOffset_50: Value<usize> = Rc::new(RefCell::new(8_usize));
);
thread_local!(
    pub static kEndPtsOfContoursOffset_51: Value<usize> = Rc::new(RefCell::new(10_usize));
);
thread_local!(
    pub static kCompositeGlyphBegin_52: Value<usize> = Rc::new(RefCell::new(10_usize));
);
thread_local!(
    pub static kDefaultGlyphBuf_53: Value<usize> = Rc::new(RefCell::new(5120_usize));
);
thread_local!(
    pub static kMaxPlausibleCompressionRatio_54: Value<f32> =
        Rc::new(RefCell::new((100_f64 as f32)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct TtcFont_55 {
    #[offset(0)]
    pub flavor: u32,
    #[offset(4)]
    pub dst_offset: u32,
    #[offset(8)]
    pub header_checksum: u32,
    #[offset(16)]
    #[byte_size(24)]
    pub table_indices: CxxVector<u16>,
}
impl TtcFont_55 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<TtcFont_55>) {
        let _a0 = _a0.as_pointer();
        field!(this, flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!(this, dst_offset).write({ (*_a0.upgrade().deref()).dst_offset });
        field!(this, header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        Constructor::construct(
            (field_ptr!(this, table_indices)),
            ((field_ptr!(_a0, table_indices)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, flavor).write(0_u32);
        field!(this, dst_offset).write(0_u32);
        field!(this, header_checksum).write(0_u32);
        Constructor::construct((field_ptr!(this, table_indices)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct WOFF2Header_56 {
    #[offset(0)]
    pub flavor: u32,
    #[offset(4)]
    pub header_version: u32,
    #[offset(8)]
    pub num_tables: u16,
    #[offset(16)]
    pub compressed_offset: u64,
    #[offset(24)]
    pub compressed_length: u32,
    #[offset(28)]
    pub uncompressed_size: u32,
    #[offset(32)]
    #[byte_size(24)]
    pub tables: CxxVector<woff2_Table>,
    #[offset(56)]
    #[byte_size(24)]
    pub ttc_fonts: CxxVector<TtcFont_55>,
}
impl WOFF2Header_56 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<WOFF2Header_56>) {
        let _a0 = _a0.as_pointer();
        field!(this, flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!(this, header_version).write({ (*_a0.upgrade().deref()).header_version });
        field!(this, num_tables).write({ (*_a0.upgrade().deref()).num_tables });
        field!(this, compressed_offset).write({ (*_a0.upgrade().deref()).compressed_offset });
        field!(this, compressed_length).write({ (*_a0.upgrade().deref()).compressed_length });
        field!(this, uncompressed_size).write({ (*_a0.upgrade().deref()).uncompressed_size });
        Constructor::construct(
            (field_ptr!(this, tables)),
            ((field_ptr!(_a0, tables)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, ttc_fonts)),
            ((field_ptr!(_a0, ttc_fonts)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, flavor).write(0_u32);
        field!(this, header_version).write(0_u32);
        field!(this, num_tables).write(0_u16);
        field!(this, compressed_offset).write(0_u64);
        field!(this, compressed_length).write(0_u32);
        field!(this, uncompressed_size).write(0_u32);
        Constructor::construct((field_ptr!(this, tables)), ());
        Constructor::construct((field_ptr!(this, ttc_fonts)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct WOFF2FontInfo_57 {
    #[offset(0)]
    pub num_glyphs: u16,
    #[offset(2)]
    pub index_format: u16,
    #[offset(4)]
    pub num_hmetrics: u16,
    #[offset(8)]
    #[byte_size(24)]
    pub x_mins: CxxVector<i16>,
    #[offset(32)]
    #[byte_size(48)]
    pub table_entry_by_tag: Map<u32, (Value<u32>, Value<u32>)>,
}
impl WOFF2FontInfo_57 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<WOFF2FontInfo_57>) {
        let _a0 = _a0.as_pointer();
        field!(this, num_glyphs).write({ (*_a0.upgrade().deref()).num_glyphs });
        field!(this, index_format).write({ (*_a0.upgrade().deref()).index_format });
        field!(this, num_hmetrics).write({ (*_a0.upgrade().deref()).num_hmetrics });
        Constructor::construct(
            (field_ptr!(this, x_mins)),
            ((field_ptr!(_a0, x_mins)).bind_rvalue(),),
        );
        field!(this, table_entry_by_tag)
            .write((field_ptr!(_a0, table_entry_by_tag)).with_mut(std::mem::take));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, num_glyphs).write(0_u16);
        field!(this, index_format).write(0_u16);
        field!(this, num_hmetrics).write(0_u16);
        Constructor::construct((field_ptr!(this, x_mins)), ());
        field!(this, table_entry_by_tag).write(Map::new());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct RebuildMetadata_58 {
    #[offset(0)]
    pub header_checksum: u32,
    #[offset(8)]
    #[byte_size(24)]
    pub font_infos: CxxVector<WOFF2FontInfo_57>,
    #[offset(32)]
    #[byte_size(48)]
    pub checksums: Map<(Value<u32>, Value<u32>), (Value<(Value<u32>, Value<u32>)>, Value<u32>)>,
}
impl RebuildMetadata_58 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<RebuildMetadata_58>) {
        let _a0 = _a0.as_pointer();
        field!(this, header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        Constructor::construct(
            (field_ptr!(this, font_infos)),
            ((field_ptr!(_a0, font_infos)).bind_rvalue(),),
        );
        field!(this, checksums).write((field_ptr!(_a0, checksums)).with_mut(std::mem::take));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, header_checksum).write(0_u32);
        Constructor::construct((field_ptr!(this, font_infos)), ());
        field!(this, checksums).write(Map::new());
    }
}
pub fn WithSign_59(mut flag: i32, mut baseval: i32) -> i32 {
    return if ((flag & 1) != 0) { baseval } else { -baseval };
}
pub fn _SafeIntAddition_60(mut a: i32, mut b: i32, mut result: Ptr<i32>) -> bool {
    if (((((a > 0) && (b > (<i32>::MAX - a))) || ((a < 0) && (b < (<i32>::MIN - a)))) as i64) != 0)
    {
        return false;
    }
    result.write((a + b));
    return true;
}
pub fn TripletDecode_61(
    mut flags_in: Ptr<u8>,
    mut in_: Ptr<u8>,
    mut in_size: usize,
    mut n_points: u32,
    mut result: Ptr<woff2_Point>,
    mut in_bytes_consumed: Ptr<usize>,
) -> bool {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let y: Value<i32> = Rc::new(RefCell::new(0));
    if ((((n_points as usize) > in_size) as i64) != 0) {
        return false;
    }
    let mut triplet_index: u32 = 0_u32;
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < n_points) {
            'for_body: {
                let mut flag: u8 = (elem!(flags_in, i).read());
                let mut on_curve: bool = !(((flag as i32) >> 7) != 0);
                flag = { ((flag as i32) & 127) as u8 };
                let mut n_data_bytes: u32 = 0_u32;
                if ((flag as i32) < 84) {
                    n_data_bytes = 1_u32;
                } else if ((flag as i32) < 120) {
                    n_data_bytes = 2_u32;
                } else if ((flag as i32) < 124) {
                    n_data_bytes = 3_u32;
                } else {
                    n_data_bytes = 4_u32;
                }
                if (((((((triplet_index).wrapping_add(n_data_bytes)) as usize) > in_size)
                    || ((triplet_index).wrapping_add(n_data_bytes) < triplet_index))
                    as i64)
                    != 0)
                {
                    return false;
                }
                let mut dx: i32 = 0_i32;
                let mut dy: i32 = 0_i32;
                if ((flag as i32) < 10) {
                    dx = 0;
                    dy = ({
                        WithSign_59(
                            (flag as i32),
                            ({ (((flag as i32) & 14) << 7) } + {
                                ((elem!(in_, triplet_index).read()) as i32)
                            }),
                        )
                    });
                } else if ((flag as i32) < 20) {
                    dx = ({
                        WithSign_59(
                            (flag as i32),
                            ({ ((((flag as i32) - 10) & 14) << 7) } + {
                                ((elem!(in_, triplet_index).read()) as i32)
                            }),
                        )
                    });
                    dy = 0;
                } else if ((flag as i32) < 84) {
                    let mut b0: i32 = ((flag as i32) - 20);
                    let mut b1: i32 = ((elem!(in_, triplet_index).read()) as i32);
                    dx = ({ WithSign_59((flag as i32), ((1 + (b0 & 48)) + (b1 >> 4))) });
                    dy = ({
                        WithSign_59(((flag as i32) >> 1), ((1 + ((b0 & 12) << 2)) + (b1 & 15)))
                    });
                } else if ((flag as i32) < 120) {
                    let mut b0: i32 = ((flag as i32) - 84);
                    dx = ({
                        WithSign_59(
                            (flag as i32),
                            ({ (1 + ((b0 / 12) << 8)) } + {
                                ((elem!(in_, triplet_index).read()) as i32)
                            }),
                        )
                    });
                    dy = ({
                        WithSign_59(
                            ((flag as i32) >> 1),
                            ({ (1 + (((b0 % 12) >> 2) << 8)) } + {
                                ((elem!(in_, (triplet_index).wrapping_add(1_u32)).read()) as i32)
                            }),
                        )
                    });
                } else if ((flag as i32) < 124) {
                    let mut b2: i32 =
                        ((elem!(in_, (triplet_index).wrapping_add(1_u32)).read()) as i32);
                    dx = ({
                        WithSign_59(
                            (flag as i32),
                            ({ (((elem!(in_, triplet_index).read()) as i32) << 4) } + {
                                (b2 >> 4)
                            }),
                        )
                    });
                    dy = ({
                        WithSign_59(
                            ((flag as i32) >> 1),
                            ({ ((b2 & 15) << 8) } + {
                                ((elem!(in_, (triplet_index).wrapping_add(2_u32)).read()) as i32)
                            }),
                        )
                    });
                } else {
                    dx = ({
                        WithSign_59(
                            (flag as i32),
                            ((((elem!(in_, triplet_index).read()) as i32) << 8)
                                + ((elem!(in_, (triplet_index).wrapping_add(1_u32)).read())
                                    as i32)),
                        )
                    });
                    dy = ({
                        WithSign_59(
                            ((flag as i32) >> 1),
                            ((((elem!(in_, (triplet_index).wrapping_add(2_u32)).read()) as i32)
                                << 8)
                                + ((elem!(in_, (triplet_index).wrapping_add(3_u32)).read())
                                    as i32)),
                        )
                    });
                }
                triplet_index = { (triplet_index).wrapping_add(n_data_bytes) };
                if !({ _SafeIntAddition_60({ (*x.borrow()) }, dx, (x.as_pointer())) }) {
                    return false;
                }
                if !({ _SafeIntAddition_60({ (*y.borrow()) }, dy, (y.as_pointer())) }) {
                    return false;
                }
                let __rhs = woff2_Point {
                    x: (*x.borrow()),
                    y: (*y.borrow()),
                    on_curve: on_curve,
                };
                result.postfix_inc().write(__rhs);
            }
            i.prefix_inc();
        }
    }
    in_bytes_consumed.write((triplet_index as usize));
    return true;
}
pub fn StorePoints_62(
    mut n_points: u32,
    mut points: Ptr<woff2_Point>,
    mut n_contours: u32,
    mut instruction_length: u32,
    mut has_overlap_bit: bool,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
    mut glyph_size: Ptr<usize>,
) -> bool {
    let mut flag_offset: u32 = (((((kEndPtsOfContoursOffset_51.with(|rc| *rc.borrow()))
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
        'loop_: while (i < n_points) {
            'for_body: {
                let point: Ptr<woff2_Point> = points.offset((i) as isize);
                let mut flag: i32 = if point.with(|__s| __s.on_curve) {
                    kGlyfOnCurve_36.with(|rc| *rc.borrow())
                } else {
                    0
                };
                if (has_overlap_bit) && (i == 0_u32) {
                    flag |= kOverlapSimple_42.with(|rc| *rc.borrow());
                }
                let mut dx: i32 = ({ point.with(|__s| __s.x) } - { last_x });
                let mut dy: i32 = ({ point.with(|__s| __s.y) } - { last_y });
                if (dx == 0) {
                    flag |= kGlyfThisXIsSame_40.with(|rc| *rc.borrow());
                } else if (dx > -256_i32) && (dx < 256) {
                    flag |= (kGlyfXShort_37.with(|rc| *rc.borrow())
                        | (if (dx > 0) {
                            kGlyfThisXIsSame_40.with(|rc| *rc.borrow())
                        } else {
                            0
                        }));
                    x_bytes = { (x_bytes).wrapping_add(1_u32) };
                } else {
                    x_bytes = { (x_bytes).wrapping_add(2_u32) };
                }
                if (dy == 0) {
                    flag |= kGlyfThisYIsSame_41.with(|rc| *rc.borrow());
                } else if (dy > -256_i32) && (dy < 256) {
                    flag |= (kGlyfYShort_38.with(|rc| *rc.borrow())
                        | (if (dy > 0) {
                            kGlyfThisYIsSame_41.with(|rc| *rc.borrow())
                        } else {
                            0
                        }));
                    y_bytes = { (y_bytes).wrapping_add(1_u32) };
                } else {
                    y_bytes = { (y_bytes).wrapping_add(2_u32) };
                }
                if (flag == last_flag) && (repeat_count != 255) {
                    elem!(dst, (flag_offset).wrapping_sub(1_u32)).write({
                        (((elem!(dst, (flag_offset).wrapping_sub(1_u32)).read()) as i32)
                            | kGlyfRepeat_39.with(|rc| *rc.borrow())) as u8
                    });
                    repeat_count.postfix_inc();
                } else {
                    if (repeat_count != 0) {
                        if ((((flag_offset as usize) >= dst_size) as i64) != 0) {
                            return false;
                        }
                        elem!(dst, flag_offset.postfix_inc()).write((repeat_count as u8));
                    }
                    if ((((flag_offset as usize) >= dst_size) as i64) != 0) {
                        return false;
                    }
                    elem!(dst, flag_offset.postfix_inc()).write((flag as u8));
                    repeat_count = 0;
                }
                last_x = point.with(|__s| __s.x);
                last_y = point.with(|__s| __s.y);
                last_flag = flag;
            }
            i.prefix_inc();
        }
    }
    if (repeat_count != 0) {
        if ((((flag_offset as usize) >= dst_size) as i64) != 0) {
            return false;
        }
        elem!(dst, flag_offset.postfix_inc()).write((repeat_count as u8));
    }
    let mut xy_bytes: u32 = (x_bytes).wrapping_add(y_bytes);
    if (((((xy_bytes < x_bytes) || ((flag_offset).wrapping_add(xy_bytes) < flag_offset))
        || ((((flag_offset).wrapping_add(xy_bytes)) as usize) > dst_size)) as i64)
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
        'loop_: while (i < n_points) {
            'for_body: {
                let mut dx: i32 = ({ elem!(points, i).with(|__s| __s.x) } - { last_x });
                if (dx == 0) {
                } else if (dx > -256_i32) && (dx < 256) {
                    elem!(dst, x_offset.postfix_inc()).write((((dx).abs()) as u8));
                } else {
                    x_offset = (({ Store16_32((dst).clone(), (x_offset as usize), dx) }) as i32);
                }
                last_x += dx;
                let mut dy: i32 = ({ elem!(points, i).with(|__s| __s.y) } - { last_y });
                if (dy == 0) {
                } else if (dy > -256_i32) && (dy < 256) {
                    elem!(dst, y_offset.postfix_inc()).write((((dy).abs()) as u8));
                } else {
                    y_offset = (({ Store16_32((dst).clone(), (y_offset as usize), dy) }) as i32);
                }
                last_y += dy;
            }
            i.prefix_inc();
        }
    }
    glyph_size.write((y_offset as usize));
    return true;
}
pub fn ComputeBbox_63(mut n_points: u32, mut points: Ptr<woff2_Point>, mut dst: Ptr<u8>) {
    let x_min: Value<i32> = Rc::new(RefCell::new(0));
    let y_min: Value<i32> = Rc::new(RefCell::new(0));
    let x_max: Value<i32> = Rc::new(RefCell::new(0));
    let y_max: Value<i32> = Rc::new(RefCell::new(0));
    if (n_points > 0_u32) {
        (*x_min.borrow_mut()) = elem!(points, 0).with(|__s| __s.x);
        (*x_max.borrow_mut()) = elem!(points, 0).with(|__s| __s.x);
        (*y_min.borrow_mut()) = elem!(points, 0).with(|__s| __s.y);
        (*y_max.borrow_mut()) = elem!(points, 0).with(|__s| __s.y);
    }
    {
        let mut i: u32 = 1_u32;
        'loop_: while (i < n_points) {
            'for_body: {
                let x: Value<i32> = Rc::new(RefCell::new(elem!(points, i).with(|__s| __s.x)));
                let y: Value<i32> = Rc::new(RefCell::new(elem!(points, i).with(|__s| __s.y)));
                (*x_min.borrow_mut()) = (if LessThanComparable::is_less(
                    (x_min.as_pointer()).clone().bind_lvalue_const(),
                    (x.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (x_min.as_pointer())
                } else {
                    (x.as_pointer())
                }
                .read());
                (*x_max.borrow_mut()) = (if LessThanComparable::is_less(
                    (x.as_pointer()).clone().bind_lvalue_const(),
                    (x_max.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (x_max.as_pointer())
                } else {
                    (x.as_pointer())
                }
                .read());
                (*y_min.borrow_mut()) = (if LessThanComparable::is_less(
                    (y_min.as_pointer()).clone().bind_lvalue_const(),
                    (y.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (y_min.as_pointer())
                } else {
                    (y.as_pointer())
                }
                .read());
                (*y_max.borrow_mut()) = (if LessThanComparable::is_less(
                    (y.as_pointer()).clone().bind_lvalue_const(),
                    (y_max.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (y_max.as_pointer())
                } else {
                    (y.as_pointer())
                }
                .read());
            }
            i.prefix_inc();
        }
    }
    let mut offset: usize = 2_usize;
    offset = ({ Store16_32((dst).clone(), offset, { (*x_min.borrow()) }) });
    offset = ({ Store16_32((dst).clone(), offset, { (*y_min.borrow()) }) });
    offset = ({ Store16_32((dst).clone(), offset, { (*x_max.borrow()) }) });
    offset = ({ Store16_32((dst).clone(), offset, { (*y_max.borrow()) }) });
}
pub fn SizeOfComposite_64(
    composite_stream: woff2_Buffer,
    mut size: Ptr<usize>,
    mut have_instructions: Ptr<bool>,
) -> bool {
    let composite_stream: Value<woff2_Buffer> = Rc::new(RefCell::new(composite_stream));
    let mut start_offset: usize =
        ({ woff2_Buffer::offset(LvalueRef::bind(composite_stream.as_pointer())) });
    let mut we_have_instructions: bool = false;
    let flags: Value<u16> = Rc::new(RefCell::new(
        (FLAG_MORE_COMPONENTS_45.with(|rc| *rc.borrow()) as u16),
    ));
    'loop_: while ((((*flags.borrow()) as i32) & FLAG_MORE_COMPONENTS_45.with(|rc| *rc.borrow()))
        != 0)
    {
        if ((!({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(composite_stream.as_pointer()),
                (flags.as_pointer()),
            )
        }) as i64)
            != 0)
        {
            return false;
        }
        we_have_instructions = {
            ((we_have_instructions as i32)
                | (((((*flags.borrow()) as i32)
                    & FLAG_WE_HAVE_INSTRUCTIONS_48.with(|rc| *rc.borrow()))
                    != 0) as i32))
                != 0
        };
        let mut arg_size: usize = 2_usize;
        if ((((*flags.borrow()) as i32) & FLAG_ARG_1_AND_2_ARE_WORDS_43.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(4_usize) };
        } else {
            arg_size = { (arg_size).wrapping_add(2_usize) };
        }
        if ((((*flags.borrow()) as i32) & FLAG_WE_HAVE_A_SCALE_44.with(|rc| *rc.borrow())) != 0) {
            arg_size = { (arg_size).wrapping_add(2_usize) };
        } else if ((((*flags.borrow()) as i32)
            & FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(4_usize) };
        } else if ((((*flags.borrow()) as i32)
            & FLAG_WE_HAVE_A_TWO_BY_TWO_47.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(8_usize) };
        }
        if ((!({ woff2_Buffer::Skip(LvalueRef::bind(composite_stream.as_pointer()), arg_size) })
            as i64)
            != 0)
        {
            return false;
        }
    }
    let __rhs = ({ woff2_Buffer::offset(LvalueRef::bind(composite_stream.as_pointer())) })
        .wrapping_sub(start_offset);
    size.write(__rhs);
    have_instructions.write(we_have_instructions);
    return true;
}
pub fn Pad4_65(mut out: PtrDyn<dyn woff2_WOFF2Out>) -> bool {
    let zeroes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u8, 0_u8, 0_u8])));
    if (((({ (*out.upgrade().deref_mut()).Size() }).wrapping_add(3_usize)
        < ({ (*out.upgrade().deref_mut()).Size() })) as i64)
        != 0)
    {
        return false;
    }
    let mut pad_bytes: u32 = ((({ Round4_29((({ (*out.upgrade().deref_mut()).Size() }) as u64)) })
        .wrapping_sub((({ (*out.upgrade().deref_mut()).Size() }) as u64)))
        as u32);
    if (pad_bytes > 0_u32) {
        if ((!({
            (*out.upgrade().deref_mut()).Write_2((zeroes.decay()).to_any(), (pad_bytes as usize))
        }) as i64)
            != 0)
        {
            return false;
        }
    }
    return true;
}
pub fn StoreLoca_66(
    loca_values: LvalueRef<Const<CxxVector<u32>>>,
    mut index_format: i32,
    mut checksum: Ptr<u32>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    let loca_values = loca_values.as_pointer();
    let mut loca_size: u64 =
        ((CxxVector::size(((loca_values).clone()).bind_lvalue_const())) as u64);
    let mut offset_size: u64 = (if (index_format != 0) { 4 } else { 2 } as u64);
    if (((((loca_size << 2) >> 2) != loca_size) as i64) != 0) {
        return false;
    }
    object!(loca_content, (CxxVector<u8>), |loca_content| {
        Constructor::construct(
            (loca_content.clone()),
            (((loca_size).wrapping_mul(offset_size) as usize),),
        )
    });
    let mut dst: Ptr<u8> =
        (CxxVector::element((loca_content.as_pointer()).bind_lvalue(), (0_usize)));
    let mut offset: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((loca_values).clone()).bind_lvalue_const()) }) {
            'for_body: {
                let mut value: u32 =
                    (CxxVector::element_const(((loca_values).clone()).bind_lvalue_const(), (i))
                        .read());
                if (index_format != 0) {
                    offset = ({ StoreU32_31((dst).clone(), offset, value) });
                } else {
                    offset = ({ Store16_32((dst).clone(), offset, ((value >> 1) as i32)) });
                }
            }
            i.prefix_inc();
        }
    }
    let __rhs = ({
        ComputeULongSum_26(
            (CxxVector::element((loca_content.as_pointer()).bind_lvalue(), (0_usize))),
            CxxVector::size((loca_content.as_pointer()).bind_lvalue_const()),
        )
    });
    checksum.write(__rhs);
    if ((!({
        (*out.upgrade().deref_mut()).Write_2(
            (CxxVector::element((loca_content.as_pointer()).bind_lvalue(), (0_usize))).to_any(),
            CxxVector::size((loca_content.as_pointer()).bind_lvalue_const()),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub fn ReconstructGlyf_67(
    mut data: Ptr<u8>,
    mut glyf_table: Ptr<woff2_Table>,
    mut glyf_checksum: Ptr<u32>,
    mut loca_table: Ptr<woff2_Table>,
    mut loca_checksum: Ptr<u32>,
    mut info: Ptr<WOFF2FontInfo_57>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    object!(
        file,
        woff2_Buffer::constructor_1(
            (data).clone(),
            (glyf_table.with(|__s| __s.transform_length) as usize)
        )
    );
    let version: Value<u16> = Rc::new(RefCell::new(0_u16));
    object!(
        substreams,
        (CxxVector<(Value<Ptr<u8>>, Value<u64>)>),
        |substreams| Constructor::construct(
            (substreams.clone()),
            ((kNumSubStreams_68.with(|rc| *rc.borrow()) as usize),)
        )
    );
    let mut glyf_start: usize = ({ (*out.upgrade().deref_mut()).Size() });
    if ((!({ woff2_Buffer::ReadU16(LvalueRef::bind(file.as_pointer()), (version.as_pointer())) })
        as i64)
        != 0)
    {
        return false;
    }
    let flags: Value<u16> = Rc::new(RefCell::new(0_u16));
    if ((!({ woff2_Buffer::ReadU16(LvalueRef::bind(file.as_pointer()), (flags.as_pointer())) })
        as i64)
        != 0)
    {
        return false;
    }
    let mut has_overlap_bitmap: bool =
        ((((*flags.borrow()) as i32) & FLAG_OVERLAP_SIMPLE_BITMAP_49.with(|rc| *rc.borrow())) != 0);
    if ((((!({
        woff2_Buffer::ReadU16(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(info, num_glyphs)),
        )
    })) || (!({
        woff2_Buffer::ReadU16(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(info, index_format)),
        )
    }))) as i64)
        != 0)
    {
        return false;
    }
    let mut expected_loca_dst_length: u32 = ((if (info.with(|__s| __s.index_format) != 0) {
        4
    } else {
        2
    }) as u32)
        .wrapping_mul(((info.with(|__s| __s.num_glyphs) as u32).wrapping_add(1_u32)));
    if ((({ loca_table.with(|__s| __s.dst_length) } != { expected_loca_dst_length }) as i64) != 0) {
        return false;
    }
    let mut offset: u32 = (((2 + kNumSubStreams_68.with(|rc| *rc.borrow())) * 4) as u32);
    if ((({ offset } > { glyf_table.with(|__s| __s.transform_length) }) as i64) != 0) {
        return false;
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < kNumSubStreams_68.with(|rc| *rc.borrow())) {
            'for_body: {
                let substream_size: Value<u32> = Rc::new(RefCell::new(0_u32));
                if ((!({
                    woff2_Buffer::ReadU32(
                        LvalueRef::bind(file.as_pointer()),
                        (substream_size.as_pointer()),
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
                if (({
                    (({ (*substream_size.borrow()) } > {
                        (glyf_table.with(|__s| __s.transform_length)).wrapping_sub(offset)
                    }) as i64)
                }) != 0)
                {
                    return false;
                }
                {
                    temporary!(__tmp_2: Value<(Value<Ptr< u8 >>, Value<u32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    match (temporary!(
                        __tmp_2 = Rc::new(RefCell::new((
                            Rc::new(RefCell::new((data.offset((offset) as isize)))),
                            Rc::new(RefCell::new(({ (*substream_size.borrow()) })))
                        )))
                    ),)
                    {
                        (__tmp_1,) => AssignableFrom::assign_from(
                            (CxxVector::element(
                                (substreams.as_pointer()).bind_lvalue(),
                                (i as usize),
                            ))
                            .bind_lvalue(),
                            ((__tmp_1).clone()).bind_rvalue(),
                        )
                        .as_pointer(),
                    }
                };
                offset = { (offset).wrapping_add((*substream_size.borrow())) };
            }
            i.prefix_inc();
        }
    }
    object!(
        n_contour_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (0_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (0_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        n_points_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (1_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (1_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        flag_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (2_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (2_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        glyph_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (3_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (3_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        composite_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (4_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (4_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        bbox_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (5_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (5_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    object!(
        instruction_stream,
        woff2_Buffer::constructor_1(
            {
                (*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (6_usize))
                    .upgrade()
                    .deref())
                .0
                .borrow())
                .clone()
            },
            {
                ((*(*CxxVector::element((substreams.as_pointer()).bind_lvalue(), (6_usize))
                    .upgrade()
                    .deref())
                .1
                .borrow()) as usize)
            }
        )
    );
    let mut overlap_bitmap: Ptr<u8> = Ptr::<u8>::null();
    let mut overlap_bitmap_length: u32 = 0_u32;
    if has_overlap_bitmap {
        overlap_bitmap_length = ((((info.with(|__s| __s.num_glyphs) as i32) + 7) >> 3) as u32);
        overlap_bitmap = data.offset((offset) as isize);
        if ((({ overlap_bitmap_length } > {
            (glyf_table.with(|__s| __s.transform_length)).wrapping_sub(offset)
        }) as i64)
            != 0)
        {
            return false;
        }
    }
    object!(loca_values, (CxxVector<u32>), |loca_values| {
        Constructor::construct(
            (loca_values.clone()),
            ((((info.with(|__s| __s.num_glyphs) as i32) + 1) as usize),),
        )
    });
    object!(n_points_vec, (CxxVector<u32>), |n_points_vec| {
        Constructor::construct((n_points_vec.clone()), ())
    });
    let points: Value<Option<Value<Box<[woff2_Point]>>>> = Rc::new(RefCell::new(None));
    let _dtor_points = DestroyGuard::new(&points);
    let mut points_size: usize = 0_usize;
    let mut bbox_bitmap: Ptr<u8> =
        ({ woff2_Buffer::buffer(LvalueRef::bind(bbox_stream.as_pointer())) });
    let mut bitmap_length: u32 =
        (((((info.with(|__s| __s.num_glyphs) as i32) + 31) >> 5) << 2) as u32);
    if !({
        woff2_Buffer::Skip(
            LvalueRef::bind(bbox_stream.as_pointer()),
            (bitmap_length as usize),
        )
    }) {
        return false;
    }
    let mut glyph_buf_size: usize = kDefaultGlyphBuf_53.with(|rc| *rc.borrow());
    let glyph_buf: Value<Option<Value<Box<[u8]>>>> = Rc::new(RefCell::new(
        (Ptr::alloc_array((0..glyph_buf_size).map(|_| 0_u8).collect::<Box<[u8]>>())).to_owned_opt(),
    ));
    let _dtor_glyph_buf = DestroyGuard::new(&glyph_buf);
    CxxVector::resize(
        (field_ptr!(info, x_mins)).bind_lvalue(),
        (info.with(|__s| __s.num_glyphs) as usize),
    );
    {
        let mut i: u32 = 0_u32;
        'loop_: while ({ i } < { (info.with(|__s| __s.num_glyphs) as u32) }) {
            'for_body: {
                let glyph_size: Value<usize> = Rc::new(RefCell::new(0_usize));
                let n_contours: Value<u16> = Rc::new(RefCell::new(0_u16));
                let mut have_bbox: bool = false;
                if (({ ((elem!(bbox_bitmap, (i >> 3)).read()) as i32) } & { (128 >> (i & 7_u32)) })
                    != 0)
                {
                    have_bbox = true;
                }
                if ((!({
                    woff2_Buffer::ReadU16(
                        LvalueRef::bind(n_contour_stream.as_pointer()),
                        (n_contours.as_pointer()),
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
                if (((*n_contours.borrow()) as i32) == 65535) {
                    let have_instructions: Value<bool> = Rc::new(RefCell::new(false));
                    let instruction_size: Value<u32> = Rc::new(RefCell::new(0_u32));
                    if ((!(have_bbox) as i64) != 0) {
                        return false;
                    }
                    let composite_size: Value<usize> = Rc::new(RefCell::new(0_usize));
                    if ((!({
                        SizeOfComposite_64(
                            { (*composite_stream.borrow()).clone() },
                            (composite_size.as_pointer()),
                            (have_instructions.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if (*have_instructions.borrow()) {
                        if ((!({
                            Read255UShort_12(
                                (glyph_stream.as_pointer()),
                                (instruction_size.as_pointer()),
                            )
                        }) as i64)
                            != 0)
                        {
                            return false;
                        }
                    }
                    let mut size_needed: usize = ((12_usize)
                        .wrapping_add((*composite_size.borrow())))
                    .wrapping_add(((*instruction_size.borrow()) as usize));
                    if (((glyph_buf_size < size_needed) as i64) != 0) {
                        (glyph_buf.as_pointer()).write(
                            (Ptr::alloc_array(
                                (0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>(),
                            ))
                            .to_owned_opt(),
                        );
                        glyph_buf_size = size_needed;
                    }
                    let __rhs = ({
                        Store16_32(
                            ({ (*glyph_buf.borrow()).decay() }),
                            { (*glyph_size.borrow()) },
                            { ((*n_contours.borrow()) as i32) },
                        )
                    });
                    (*glyph_size.borrow_mut()) = __rhs;
                    if ((!({
                        woff2_Buffer::Read(
                            LvalueRef::bind(bbox_stream.as_pointer()),
                            {
                                ({ (*glyph_buf.borrow()).decay() })
                                    .offset((*glyph_size.borrow()) as isize)
                            },
                            8_usize,
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    (*glyph_size.borrow_mut()) = { (*glyph_size.borrow()).wrapping_add(8_usize) };
                    if ((!({
                        woff2_Buffer::Read(
                            LvalueRef::bind(composite_stream.as_pointer()),
                            {
                                ({ (*glyph_buf.borrow()).decay() })
                                    .offset((*glyph_size.borrow()) as isize)
                            },
                            { (*composite_size.borrow()) },
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    (*glyph_size.borrow_mut()) =
                        { (*glyph_size.borrow()).wrapping_add((*composite_size.borrow())) };
                    if (*have_instructions.borrow()) {
                        let __rhs = ({
                            Store16_32(
                                ({ (*glyph_buf.borrow()).decay() }),
                                { (*glyph_size.borrow()) },
                                { ((*instruction_size.borrow()) as i32) },
                            )
                        });
                        (*glyph_size.borrow_mut()) = __rhs;
                        if ((!({
                            woff2_Buffer::Read(
                                LvalueRef::bind(instruction_stream.as_pointer()),
                                {
                                    ({ (*glyph_buf.borrow()).decay() })
                                        .offset((*glyph_size.borrow()) as isize)
                                },
                                { ((*instruction_size.borrow()) as usize) },
                            )
                        }) as i64)
                            != 0)
                        {
                            return false;
                        }
                        (*glyph_size.borrow_mut()) = {
                            (*glyph_size.borrow())
                                .wrapping_add(((*instruction_size.borrow()) as usize))
                        };
                    }
                } else if (((*n_contours.borrow()) as i32) > 0) {
                    CxxVector::clear((n_points_vec.as_pointer()).bind_lvalue());
                    let mut total_n_points: u32 = 0_u32;
                    let n_points_contour: Value<u32> = Rc::new(RefCell::new(0_u32));
                    {
                        let mut j: u32 = 0_u32;
                        'loop_: while (j < ((*n_contours.borrow()) as u32)) {
                            'for_body: {
                                if ((!({
                                    Read255UShort_12(
                                        (n_points_stream.as_pointer()),
                                        (n_points_contour.as_pointer()),
                                    )
                                }) as i64)
                                    != 0)
                                {
                                    return false;
                                }
                                CxxVector::push_back(
                                    (n_points_vec.as_pointer()).bind_lvalue(),
                                    (n_points_contour.as_pointer()).bind_lvalue_const(),
                                );
                                if (({
                                    (((total_n_points).wrapping_add((*n_points_contour.borrow()))
                                        < total_n_points)
                                        as i64)
                                }) != 0)
                                {
                                    return false;
                                }
                                total_n_points =
                                    { (total_n_points).wrapping_add((*n_points_contour.borrow())) };
                            }
                            j.prefix_inc();
                        }
                    }
                    let mut flag_size: u32 = total_n_points;
                    if ((((flag_size as usize)
                        > ({ woff2_Buffer::length(LvalueRef::bind(flag_stream.as_pointer())) })
                            .wrapping_sub(
                                ({
                                    woff2_Buffer::offset(LvalueRef::bind(flag_stream.as_pointer()))
                                }),
                            )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    let mut flags_buf: Ptr<u8> =
                        ({ woff2_Buffer::buffer(LvalueRef::bind(flag_stream.as_pointer())) })
                            .offset(
                                ({
                                    woff2_Buffer::offset(LvalueRef::bind(flag_stream.as_pointer()))
                                }) as isize,
                            );
                    let mut triplet_buf: Ptr<u8> =
                        ({ woff2_Buffer::buffer(LvalueRef::bind(glyph_stream.as_pointer())) })
                            .offset(
                                ({
                                    woff2_Buffer::offset(LvalueRef::bind(glyph_stream.as_pointer()))
                                }) as isize,
                            );
                    let mut triplet_size: usize =
                        ({ woff2_Buffer::length(LvalueRef::bind(glyph_stream.as_pointer())) })
                            .wrapping_sub(
                                ({
                                    woff2_Buffer::offset(LvalueRef::bind(glyph_stream.as_pointer()))
                                }),
                            );
                    let triplet_bytes_consumed: Value<usize> = Rc::new(RefCell::new(0_usize));
                    if (points_size < (total_n_points as usize)) {
                        points_size = (total_n_points as usize);
                        (points.as_pointer()).write(
                            (Ptr::alloc_array(
                                (0..points_size)
                                    .map(|_| <woff2_Point>::default())
                                    .collect::<Box<[woff2_Point]>>(),
                            ))
                            .to_owned_opt(),
                        );
                    }
                    if ((!({
                        TripletDecode_61(
                            (flags_buf).clone(),
                            (triplet_buf).clone(),
                            triplet_size,
                            total_n_points,
                            ({ (*points.borrow()).decay() }),
                            (triplet_bytes_consumed.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!({
                        woff2_Buffer::Skip(
                            LvalueRef::bind(flag_stream.as_pointer()),
                            (flag_size as usize),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!({
                        woff2_Buffer::Skip(LvalueRef::bind(glyph_stream.as_pointer()), {
                            (*triplet_bytes_consumed.borrow())
                        })
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    let instruction_size: Value<u32> = Rc::new(RefCell::new(0_u32));
                    if ((!({
                        Read255UShort_12(
                            (glyph_stream.as_pointer()),
                            (instruction_size.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if (({
                        (((total_n_points >= ((1 << 27) as u32))
                            || ((*instruction_size.borrow()) >= ((1 << 30) as u32)))
                            as i64)
                    }) != 0)
                    {
                        return false;
                    }
                    let mut size_needed: usize = (((((12 + (2 * ((*n_contours.borrow()) as i32)))
                        as u32)
                        .wrapping_add((5_u32).wrapping_mul(total_n_points)))
                    .wrapping_add((*instruction_size.borrow())))
                        as usize);
                    if (((glyph_buf_size < size_needed) as i64) != 0) {
                        (glyph_buf.as_pointer()).write(
                            (Ptr::alloc_array(
                                (0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>(),
                            ))
                            .to_owned_opt(),
                        );
                        glyph_buf_size = size_needed;
                    }
                    let __rhs = ({
                        Store16_32(
                            ({ (*glyph_buf.borrow()).decay() }),
                            { (*glyph_size.borrow()) },
                            { ((*n_contours.borrow()) as i32) },
                        )
                    });
                    (*glyph_size.borrow_mut()) = __rhs;
                    if have_bbox {
                        if ((!({
                            woff2_Buffer::Read(
                                LvalueRef::bind(bbox_stream.as_pointer()),
                                {
                                    ({ (*glyph_buf.borrow()).decay() })
                                        .offset((*glyph_size.borrow()) as isize)
                                },
                                8_usize,
                            )
                        }) as i64)
                            != 0)
                        {
                            return false;
                        }
                    } else {
                        ({
                            ComputeBbox_63(
                                total_n_points,
                                ({ (*points.borrow()).decay() }),
                                ({ (*glyph_buf.borrow()).decay() }),
                            )
                        });
                    }
                    (*glyph_size.borrow_mut()) = kEndPtsOfContoursOffset_51.with(|rc| *rc.borrow());
                    let mut end_point: i32 = -1_i32;
                    {
                        let mut contour_ix: u32 = 0_u32;
                        'loop_: while (contour_ix < ((*n_contours.borrow()) as u32)) {
                            'for_body: {
                                end_point = {
                                    ((end_point as u32).wrapping_add(
                                        (CxxVector::element(
                                            (n_points_vec.as_pointer()).bind_lvalue(),
                                            (contour_ix as usize),
                                        )
                                        .read()),
                                    )) as i32
                                };
                                if (((end_point >= 65536) as i64) != 0) {
                                    return false;
                                }
                                let __rhs = ({
                                    Store16_32(
                                        ({ (*glyph_buf.borrow()).decay() }),
                                        { (*glyph_size.borrow()) },
                                        end_point,
                                    )
                                });
                                (*glyph_size.borrow_mut()) = __rhs;
                            }
                            contour_ix.prefix_inc();
                        }
                    }
                    let __rhs = ({
                        Store16_32(
                            ({ (*glyph_buf.borrow()).decay() }),
                            { (*glyph_size.borrow()) },
                            { ((*instruction_size.borrow()) as i32) },
                        )
                    });
                    (*glyph_size.borrow_mut()) = __rhs;
                    if ((!({
                        woff2_Buffer::Read(
                            LvalueRef::bind(instruction_stream.as_pointer()),
                            {
                                ({ (*glyph_buf.borrow()).decay() })
                                    .offset((*glyph_size.borrow()) as isize)
                            },
                            { ((*instruction_size.borrow()) as usize) },
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    (*glyph_size.borrow_mut()) = {
                        (*glyph_size.borrow()).wrapping_add(((*instruction_size.borrow()) as usize))
                    };
                    let mut has_overlap_bit: bool = (has_overlap_bitmap)
                        && (({ ((elem!(overlap_bitmap, (i >> 3)).read()) as i32) } & {
                            (128 >> (i & 7_u32))
                        }) != 0);
                    if ((!({
                        StorePoints_62(
                            total_n_points,
                            ({ (*points.borrow()).decay() }),
                            { ((*n_contours.borrow()) as u32) },
                            { (*instruction_size.borrow()) },
                            has_overlap_bit,
                            ({ (*glyph_buf.borrow()).decay() }),
                            glyph_buf_size,
                            (glyph_size.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    if ((have_bbox as i64) != 0) {
                        fprintf!(libcc2rs::c_stderr(), b"Empty glyph has a bbox\n");
                        return false;
                    }
                }
                let __rhs =
                    ((({ (*out.upgrade().deref_mut()).Size() }).wrapping_sub(glyf_start)) as u32);
                CxxVector::element((loca_values.as_pointer()).bind_lvalue(), (i as usize))
                    .write(__rhs);
                if ((!({
                    (*out.upgrade().deref_mut())
                        .Write_2(({ (*glyph_buf.borrow()).decay() }).to_any(), {
                            (*glyph_size.borrow())
                        })
                }) as i64)
                    != 0)
                {
                    return false;
                }
                if ((!({ Pad4_65((out).clone()) }) as i64) != 0) {
                    return false;
                }
                {
                    let __tmp_3 = ({
                        ComputeULongSum_26(({ (*glyph_buf.borrow()).decay() }), {
                            (*glyph_size.borrow())
                        })
                    });
                    glyf_checksum.write({ (glyf_checksum.read()).wrapping_add(__tmp_3) })
                };
                if (((*n_contours.borrow()) as i32) > 0) {
                    object!(
                        x_min_buf,
                        woff2_Buffer::constructor_1(
                            ({ (*glyph_buf.borrow()).decay() }).offset((2) as isize),
                            2_usize
                        )
                    );
                    if ((!({
                        woff2_Buffer::ReadS16(
                            LvalueRef::bind(x_min_buf.as_pointer()),
                            (CxxVector::element(
                                (field_ptr!(info, x_mins)).bind_lvalue(),
                                (i as usize),
                            )),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let __rhs = ((({ (*out.upgrade().deref_mut()).Size() })
        .wrapping_sub((glyf_table.with(|__s| __s.dst_offset) as usize))) as u32);
    field!(glyf_table, dst_length).write(__rhs);
    let __rhs = (({ (*out.upgrade().deref_mut()).Size() }) as u32);
    field!(loca_table, dst_offset).write(__rhs);
    CxxVector::element(
        (loca_values.as_pointer()).bind_lvalue(),
        (info.with(|__s| __s.num_glyphs) as usize),
    )
    .write(glyf_table.with(|__s| __s.dst_length));
    if ((!({
        StoreLoca_66(
            LvalueRef::bind(loca_values.as_pointer()),
            (info.with(|__s| __s.index_format) as i32),
            (loca_checksum).clone(),
            (out).clone(),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    let __rhs = ((({ (*out.upgrade().deref_mut()).Size() })
        .wrapping_sub((loca_table.with(|__s| __s.dst_offset) as usize))) as u32);
    field!(loca_table, dst_length).write(__rhs);
    return true;
}
pub fn FindTable_69(
    mut tables: Ptr<CxxVector<Ptr<woff2_Table>>>,
    mut tag: u32,
) -> Ptr<woff2_Table> {
    {
        let __begin2: Value<RandomAccessIterator<Ptr<woff2_Table>>> = Rc::new(RefCell::new(
            CxxVector::begin(((tables).clone()).bind_lvalue()),
        ));
        let __end2: Value<RandomAccessIterator<Ptr<woff2_Table>>> = Rc::new(RefCell::new(
            CxxVector::end(((tables).clone()).bind_lvalue()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut table: Ptr<woff2_Table> =
                ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            if ({ table.with(|__s| __s.tag) } == { tag }) {
                return table;
            }
        }
    }
    return Ptr::<woff2_Table>::null();
}
pub fn ReadNumHMetrics_70(
    mut data: Ptr<u8>,
    mut data_size: usize,
    mut num_hmetrics: Ptr<u16>,
) -> bool {
    object!(
        buffer,
        woff2_Buffer::constructor_1((data).clone(), data_size)
    );
    if ((((!({ woff2_Buffer::Skip(LvalueRef::bind(buffer.as_pointer()), 34_usize) }))
        || (!({
            woff2_Buffer::ReadU16(LvalueRef::bind(buffer.as_pointer()), (num_hmetrics).clone())
        }))) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub fn ReconstructTransformedHmtx_71(
    mut transformed_buf: Ptr<u8>,
    mut transformed_size: usize,
    mut num_glyphs: u16,
    mut num_hmetrics: u16,
    x_mins: LvalueRef<Const<CxxVector<i16>>>,
    mut checksum: Ptr<u32>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    let x_mins = x_mins.as_pointer();
    object!(
        hmtx_buff_in,
        woff2_Buffer::constructor_1((transformed_buf).clone(), transformed_size)
    );
    let hmtx_flags: Value<u8> = Rc::new(RefCell::new(0_u8));
    if ((!({
        woff2_Buffer::ReadU8(
            LvalueRef::bind(hmtx_buff_in.as_pointer()),
            (hmtx_flags.as_pointer()),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    object!(advance_widths, (CxxVector<u16>), |advance_widths| {
        Constructor::construct((advance_widths.clone()), ())
    });
    object!(lsbs, (CxxVector<i16>), |lsbs| Constructor::construct(
        (lsbs.clone()),
        ()
    ));
    let mut has_proportional_lsbs: bool = ((((*hmtx_flags.borrow()) as i32) & 1) == 0);
    let mut has_monospace_lsbs: bool = ((((*hmtx_flags.borrow()) as i32) & 2) == 0);
    if ((((*hmtx_flags.borrow()) as i32) & 252) != 0) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Illegal hmtx flags; bits 2-7 must be 0\n"
        );
        return false;
    }
    if (has_proportional_lsbs) && (has_monospace_lsbs) {
        return false;
    }
    assert!(
        ({ CxxVector::size(((x_mins).clone()).bind_lvalue_const()) } == { (num_glyphs as usize) })
    );
    if ((((num_hmetrics as i32) > (num_glyphs as i32)) as i64) != 0) {
        return false;
    }
    if ((((num_hmetrics as i32) < 1) as i64) != 0) {
        return false;
    }
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < (num_hmetrics as i32)) {
            'for_body: {
                let advance_width: Value<u16> = Rc::new(RefCell::new(0_u16));
                if ((!({
                    woff2_Buffer::ReadU16(
                        LvalueRef::bind(hmtx_buff_in.as_pointer()),
                        (advance_width.as_pointer()),
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
                CxxVector::push_back(
                    (advance_widths.as_pointer()).bind_lvalue(),
                    (advance_width.as_pointer()).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: u16 = 0_u16;
        'loop_: while ((i as i32) < (num_hmetrics as i32)) {
            'for_body: {
                let lsb: Value<i16> = Rc::new(RefCell::new(0_i16));
                if has_proportional_lsbs {
                    if ((!({
                        woff2_Buffer::ReadS16(
                            LvalueRef::bind(hmtx_buff_in.as_pointer()),
                            (lsb.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    (*lsb.borrow_mut()) = (CxxVector::element_const(
                        ((x_mins).clone()).bind_lvalue_const(),
                        (i as usize),
                    )
                    .read());
                }
                CxxVector::push_back(
                    (lsbs.as_pointer()).bind_lvalue(),
                    (lsb.as_pointer()).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: u16 = num_hmetrics;
        'loop_: while ((i as i32) < (num_glyphs as i32)) {
            'for_body: {
                let lsb: Value<i16> = Rc::new(RefCell::new(0_i16));
                if has_monospace_lsbs {
                    if ((!({
                        woff2_Buffer::ReadS16(
                            LvalueRef::bind(hmtx_buff_in.as_pointer()),
                            (lsb.as_pointer()),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    (*lsb.borrow_mut()) = (CxxVector::element_const(
                        ((x_mins).clone()).bind_lvalue_const(),
                        (i as usize),
                    )
                    .read());
                }
                CxxVector::push_back(
                    (lsbs.as_pointer()).bind_lvalue(),
                    (lsb.as_pointer()).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    let mut hmtx_output_size: u32 =
        (((2 * (num_glyphs as i32)) + (2 * (num_hmetrics as i32))) as u32);
    object!(hmtx_table, (CxxVector<u8>), |hmtx_table| {
        Constructor::construct((hmtx_table.clone()), ((hmtx_output_size as usize),))
    });
    let mut dst: Ptr<u8> = (CxxVector::element((hmtx_table.as_pointer()).bind_lvalue(), (0_usize)));
    let dst_offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < (num_glyphs as u32)) {
            'for_body: {
                if (i < (num_hmetrics as u32)) {
                    ({
                        Store16_34(
                            ((CxxVector::element(
                                (advance_widths.as_pointer()).bind_lvalue(),
                                (i as usize),
                            )
                            .read()) as i32),
                            (dst_offset.as_pointer()),
                            (dst).clone(),
                        )
                    });
                }
                ({
                    Store16_34(
                        ((CxxVector::element((lsbs.as_pointer()).bind_lvalue(), (i as usize))
                            .read()) as i32),
                        (dst_offset.as_pointer()),
                        (dst).clone(),
                    )
                });
            }
            i.postfix_inc();
        }
    }
    let __rhs = ({
        ComputeULongSum_26(
            (CxxVector::element((hmtx_table.as_pointer()).bind_lvalue(), (0_usize))),
            (hmtx_output_size as usize),
        )
    });
    checksum.write(__rhs);
    if ((!({
        (*out.upgrade().deref_mut()).Write_2(
            (CxxVector::element((hmtx_table.as_pointer()).bind_lvalue(), (0_usize))).to_any(),
            (hmtx_output_size as usize),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    return true;
}
pub fn Woff2Uncompress_72(
    mut dst_buf: Ptr<u8>,
    mut dst_size: usize,
    mut src_buf: Ptr<u8>,
    mut src_size: usize,
) -> bool {
    let uncompressed_size: Value<usize> = Rc::new(RefCell::new(dst_size));
    let mut result: BrotliDecoderResult = BrotliDecoderDecompress(
        (src_size),
        ((src_buf).clone()),
        (uncompressed_size.as_pointer()),
        ((dst_buf).clone()),
    );
    if (({
        ((((result as i32) != ((BROTLI_DECODER_RESULT_SUCCESS) as i32))
            || ((*uncompressed_size.borrow()) != dst_size)) as i64)
    }) != 0)
    {
        return false;
    }
    return true;
}
pub fn ReadTableDirectory_73(
    mut file: Ptr<woff2_Buffer>,
    mut tables: Ptr<CxxVector<woff2_Table>>,
    mut num_tables: usize,
) -> bool {
    let mut src_offset: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_tables) {
            'for_body: {
                let mut table: Ptr<woff2_Table> =
                    (CxxVector::element(((tables).clone()).bind_lvalue(), (i)));
                let flag_byte: Value<u8> = Rc::new(RefCell::new(0_u8));
                if ((!({
                    woff2_Buffer::ReadU8(LvalueRef::bind((file).clone()), (flag_byte.as_pointer()))
                }) as i64)
                    != 0)
                {
                    return false;
                }
                let tag: Value<u32> = Rc::new(RefCell::new(0_u32));
                if ((((*flag_byte.borrow()) as i32) & 63) == 63) {
                    if ((!({
                        woff2_Buffer::ReadU32(LvalueRef::bind((file).clone()), (tag.as_pointer()))
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    (*tag.borrow_mut()) = ({
                        let __idx0 = (((*flag_byte.borrow()) as i32) & 63) as usize;
                        kKnownTags_8.with(|rc| rc.borrow()[__idx0])
                    });
                }
                let mut flags: u32 = 0_u32;
                let mut xform_version: u8 = (((((*flag_byte.borrow()) as i32) >> 6) & 3) as u8);
                if ((*tag.borrow()) == kGlyfTableTag_0.with(|rc| *rc.borrow()))
                    || ((*tag.borrow()) == kLocaTableTag_2.with(|rc| *rc.borrow()))
                {
                    if ((xform_version as i32) == 0) {
                        flags |= kWoff2FlagsTransform_21.with(|rc| *rc.borrow());
                    }
                } else if ((xform_version as i32) != 0) {
                    flags |= kWoff2FlagsTransform_21.with(|rc| *rc.borrow());
                }
                flags |= (xform_version as u32);
                let dst_length: Value<u32> = Rc::new(RefCell::new(0_u32));
                if ((!({ ReadBase128_17((file).clone(), (dst_length.as_pointer())) }) as i64) != 0)
                {
                    return false;
                }
                let transform_length: Value<u32> = Rc::new(RefCell::new((*dst_length.borrow())));
                if ((flags & kWoff2FlagsTransform_21.with(|rc| *rc.borrow())) != 0_u32) {
                    if ((!({ ReadBase128_17((file).clone(), (transform_length.as_pointer())) })
                        as i64)
                        != 0)
                    {
                        return false;
                    }
                    if (({
                        ((((*tag.borrow()) == kLocaTableTag_2.with(|rc| *rc.borrow()))
                            && ((*transform_length.borrow()) != 0)) as i64)
                    }) != 0)
                    {
                        return false;
                    }
                }
                if (({
                    (((src_offset).wrapping_add((*transform_length.borrow())) < src_offset) as i64)
                }) != 0)
                {
                    return false;
                }
                field!(table, src_offset).write(src_offset);
                field!(table, src_length).write({ (*transform_length.borrow()) });
                src_offset = { (src_offset).wrapping_add((*transform_length.borrow())) };
                field!(table, tag).write({ (*tag.borrow()) });
                field!(table, flags).write(flags);
                field!(table, transform_length).write({ (*transform_length.borrow()) });
                field!(table, dst_length).write({ (*dst_length.borrow()) });
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn StoreOffsetTable_74(
    mut result: Ptr<u8>,
    mut offset: usize,
    mut flavor: u32,
    mut num_tables: u16,
) -> usize {
    offset = ({ StoreU32_31((result).clone(), offset, flavor) });
    offset = ({ Store16_32((result).clone(), offset, (num_tables as i32)) });
    let mut max_pow2: u32 = 0_u32;
    'loop_: while ((1_u32 << ((max_pow2).wrapping_add(1_u32))) <= (num_tables as u32)) {
        max_pow2.postfix_inc();
    }
    let mut output_search_range: u16 = (((1_u32 << max_pow2) << 4) as u16);
    offset = ({ Store16_32((result).clone(), offset, (output_search_range as i32)) });
    offset = ({ Store16_32((result).clone(), offset, (max_pow2 as i32)) });
    offset = ({
        Store16_32(
            (result).clone(),
            offset,
            (((num_tables as i32) << 4) - (output_search_range as i32)),
        )
    });
    return offset;
}
pub fn StoreTableEntry_75(mut result: Ptr<u8>, mut offset: u32, mut tag: u32) -> usize {
    offset = (({ StoreU32_31((result).clone(), (offset as usize), tag) }) as u32);
    offset = (({ StoreU32_31((result).clone(), (offset as usize), 0_u32) }) as u32);
    offset = (({ StoreU32_31((result).clone(), (offset as usize), 0_u32) }) as u32);
    offset = (({ StoreU32_31((result).clone(), (offset as usize), 0_u32) }) as u32);
    return (offset as usize);
}
pub fn ComputeOffsetToFirstTable_76(hdr: LvalueRef<Const<WOFF2Header_56>>) -> u64 {
    let hdr = hdr.as_pointer();
    let mut offset: u64 = (kSfntHeaderSize_23.with(|rc| *rc.borrow()) as u64).wrapping_add(
        (kSfntEntrySize_24.with(|rc| *rc.borrow()) as u64)
            .wrapping_mul((hdr.with(|__s| __s.num_tables) as u64)),
    );
    if (hdr.with(|__s| __s.header_version) != 0) {
        offset = (({
            CollectionHeaderSize_27(
                hdr.with(|__s| __s.header_version),
                ((CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const())) as u32),
            )
        }) as u64)
            .wrapping_add(
                (kSfntHeaderSize_23.with(|rc| *rc.borrow()) as u64).wrapping_mul(
                    (CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const()) as u64),
                ),
            );
        {
            let __begin3: Value<RandomAccessIterator<TtcFont_55>> = Rc::new(RefCell::new(
                CxxVector::begin_const((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const()),
            ));
            let __end3: Value<RandomAccessIterator<TtcFont_55>> = Rc::new(RefCell::new(
                CxxVector::end_const((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let ttc_font: Ptr<TtcFont_55> =
                    (Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                offset = {
                    (offset).wrapping_add(
                        (kSfntEntrySize_24.with(|rc| *rc.borrow()) as u64).wrapping_mul(
                            (CxxVector::size(
                                (field_ptr!(ttc_font, table_indices)).bind_lvalue_const(),
                            ) as u64),
                        ),
                    )
                };
            }
        }
    }
    return offset;
}
pub fn Tables_77(
    __return: Ptr<CxxVector<Ptr<woff2_Table>>>,
    mut hdr: Ptr<WOFF2Header_56>,
    mut font_index: usize,
) {
    object!(tables, (CxxVector<Ptr<woff2_Table>>), |tables| {
        Constructor::construct((tables.clone()), ())
    });
    if ((hdr.with(|__s| __s.header_version) as i64) != 0) {
        {
            let __range3: Ptr<CxxVector<u16>> = field_ptr!(
                CxxVector::element((field_ptr!(hdr, ttc_fonts)).bind_lvalue(), (font_index)),
                table_indices
            );
            let __begin3: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(
                CxxVector::begin(((__range3).clone()).bind_lvalue()),
            ));
            let __end3: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(CxxVector::end(
                ((__range3).clone()).bind_lvalue(),
            )));
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let mut index: u16 =
                    ((Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read());
                CxxVector::push_back_rvalue(
                    (tables.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new(
                        (CxxVector::element(
                            (field_ptr!(hdr, tables)).bind_lvalue(),
                            (index as usize),
                        )),
                    )))
                    .as_pointer())
                    .bind_rvalue(),
                );
            }
        }
    } else {
        {
            let __begin3: Value<RandomAccessIterator<woff2_Table>> = Rc::new(RefCell::new(
                CxxVector::begin((field_ptr!(hdr, tables)).bind_lvalue()),
            ));
            let __end3: Value<RandomAccessIterator<woff2_Table>> = Rc::new(RefCell::new(
                CxxVector::end((field_ptr!(hdr, tables)).bind_lvalue()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let table: Ptr<woff2_Table> =
                    (Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                CxxVector::push_back_rvalue(
                    (tables.as_pointer()).bind_lvalue(),
                    ((Rc::new(RefCell::new((table).clone()))).as_pointer()).bind_rvalue(),
                );
            }
        }
    }
    Constructor::construct((__return.clone()), ((tables.as_pointer()).bind_rvalue(),));
    return;
}
pub fn ReconstructFont_78(
    mut transformed_buf: Ptr<u8>,
    mut transformed_buf_size: u32,
    mut metadata: Ptr<RebuildMetadata_58>,
    mut hdr: Ptr<WOFF2Header_56>,
    mut font_index: usize,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    let mut dest_offset: usize = ({ (*out.upgrade().deref_mut()).Size() });
    let table_entry: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..12).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut info: Ptr<WOFF2FontInfo_57> = (CxxVector::element(
        (field_ptr!(metadata, font_infos)).bind_lvalue(),
        (font_index),
    ));
    object!(tables, (CxxVector<Ptr<woff2_Table>>), |tables| ({
        Tables_77(tables.clone(), (hdr).clone(), font_index)
    }));
    let mut glyf_table: Ptr<woff2_Table> = ({
        FindTable_69(
            (tables.as_pointer()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Table> = ({
        FindTable_69(
            (tables.as_pointer()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    if ((({ (!(glyf_table).is_null() as i32) } != { (!(loca_table).is_null() as i32) }) as i64)
        != 0)
    {
        fprintf!(libcc2rs::c_stderr(), b"Cannot have just one of glyf/loca\n");
        return false;
    }
    if !((glyf_table).is_null()) {
        if ((({
            ({ glyf_table.with(|__s| __s.flags) } & {
                kWoff2FlagsTransform_21.with(|rc| *rc.borrow())
            })
        } != {
            ({ loca_table.with(|__s| __s.flags) } & {
                kWoff2FlagsTransform_21.with(|rc| *rc.borrow())
            })
        }) as i64)
            != 0)
        {
            fprintf!(
                libcc2rs::c_stderr(),
                b"Cannot transform just one of glyf/loca\n"
            );
            return false;
        }
    }
    let mut font_checksum: u32 = metadata.with(|__s| __s.header_checksum);
    if (hdr.with(|__s| __s.header_version) != 0) {
        font_checksum =
            CxxVector::element((field_ptr!(hdr, ttc_fonts)).bind_lvalue(), (font_index))
                .with(|__s| __s.header_checksum);
    }
    let loca_checksum: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size((tables.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                let table: Ptr<woff2_Table> =
                    (CxxVector::element((tables.as_pointer()).bind_lvalue(), (i)).read());
                let checksum_key: Value<(Value<u32>, Value<u32>)> = Rc::new(RefCell::new((
                    Rc::new(RefCell::new((table.with(|__s| __s.tag)))),
                    Rc::new(RefCell::new((table.with(|__s| __s.src_offset)))),
                )));
                let mut reused: bool = NotEqualComparable::is_not_equal(
                    ((Rc::new(RefCell::new(Map::find(
                        (field_ptr!(metadata, checksums)),
                        &(checksum_key.as_pointer()),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::end((field_ptr!(metadata, checksums))))))
                        .as_pointer())
                    .bind_lvalue_const(),
                );
                if ((((font_index == 0_usize) && (reused)) as i64) != 0) {
                    return false;
                }
                if ((({
                    (table.with(|__s| __s.src_offset) as u64)
                        .wrapping_add((table.with(|__s| __s.src_length) as u64))
                } > { (transformed_buf_size as u64) }) as i64)
                    != 0)
                {
                    return false;
                }
                if ({ table.with(|__s| __s.tag) } == { kHheaTableTag_6.with(|rc| *rc.borrow()) }) {
                    if !({
                        ReadNumHMetrics_70(
                            transformed_buf.offset((table.with(|__s| __s.src_offset)) as isize),
                            (table.with(|__s| __s.src_length) as usize),
                            (field_ptr!(info, num_hmetrics)),
                        )
                    }) {
                        return false;
                    }
                }
                let checksum: Value<u32> = Rc::new(RefCell::new(0_u32));
                if !(reused) {
                    if ({
                        ({ table.with(|__s| __s.flags) } & {
                            kWoff2FlagsTransform_21.with(|rc| *rc.borrow())
                        })
                    } != { kWoff2FlagsTransform_21.with(|rc| *rc.borrow()) })
                    {
                        if ({ table.with(|__s| __s.tag) } == {
                            kHeadTableTag_1.with(|rc| *rc.borrow())
                        }) {
                            if (((table.with(|__s| __s.src_length) < 12_u32) as i64) != 0) {
                                return false;
                            }
                            ({
                                StoreU32_31(
                                    transformed_buf
                                        .offset((table.with(|__s| __s.src_offset)) as isize),
                                    8_usize,
                                    0_u32,
                                )
                            });
                        }
                        field!(table, dst_offset).write((dest_offset as u32));
                        let __rhs = ({
                            ComputeULongSum_26(
                                transformed_buf.offset((table.with(|__s| __s.src_offset)) as isize),
                                (table.with(|__s| __s.src_length) as usize),
                            )
                        });
                        (*checksum.borrow_mut()) = __rhs;
                        if ((!({
                            (*out.upgrade().deref_mut()).Write_2(
                                (transformed_buf
                                    .offset((table.with(|__s| __s.src_offset)) as isize))
                                .to_any(),
                                (table.with(|__s| __s.src_length) as usize),
                            )
                        }) as i64)
                            != 0)
                        {
                            return false;
                        }
                    } else {
                        if ({ table.with(|__s| __s.tag) } == {
                            kGlyfTableTag_0.with(|rc| *rc.borrow())
                        }) {
                            field!(table, dst_offset).write((dest_offset as u32));
                            let mut loca_table: Ptr<woff2_Table> = ({
                                FindTable_69(
                                    (tables.as_pointer()),
                                    kLocaTableTag_2.with(|rc| *rc.borrow()),
                                )
                            });
                            if ((!({
                                ReconstructGlyf_67(
                                    transformed_buf
                                        .offset((table.with(|__s| __s.src_offset)) as isize),
                                    (table).clone(),
                                    (checksum.as_pointer()),
                                    (loca_table).clone(),
                                    (loca_checksum.as_pointer()),
                                    (info).clone(),
                                    (out).clone(),
                                )
                            }) as i64)
                                != 0)
                            {
                                return false;
                            }
                        } else if ({ table.with(|__s| __s.tag) } == {
                            kLocaTableTag_2.with(|rc| *rc.borrow())
                        }) {
                            (*checksum.borrow_mut()) = (*loca_checksum.borrow());
                        } else if ({ table.with(|__s| __s.tag) } == {
                            kHmtxTableTag_5.with(|rc| *rc.borrow())
                        }) {
                            field!(table, dst_offset).write((dest_offset as u32));
                            if ((!({
                                ReconstructTransformedHmtx_71(
                                    transformed_buf
                                        .offset((table.with(|__s| __s.src_offset)) as isize),
                                    (table.with(|__s| __s.src_length) as usize),
                                    info.with(|__s| __s.num_glyphs),
                                    info.with(|__s| __s.num_hmetrics),
                                    LvalueRef::bind(field_ptr!(info, x_mins)),
                                    (checksum.as_pointer()),
                                    (out).clone(),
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
                    let __rhs = (*checksum.borrow());
                    match (checksum_key.as_pointer(),) {
                        (__tmp_4,) => field!(metadata, checksums).with_mut(
                            |__v: &mut Map<
                                (Value<u32>, Value<u32>),
                                (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                            >| __v.subscript((__tmp_4), || 0_u32),
                        ),
                    }
                    .write(__rhs);
                } else {
                    let __rhs = (match (checksum_key.as_pointer(),) {
                        (__tmp_5,) => field!(metadata, checksums).with_mut(
                            |__v: &mut Map<
                                (Value<u32>, Value<u32>),
                                (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                            >| __v.subscript((__tmp_5), || 0_u32),
                        ),
                    }
                    .read());
                    (*checksum.borrow_mut()) = __rhs;
                }
                font_checksum = { (font_checksum).wrapping_add((*checksum.borrow())) };
                ({ StoreU32_31(table_entry.decay(), 0_usize, { (*checksum.borrow()) }) });
                ({
                    StoreU32_31(
                        table_entry.decay(),
                        4_usize,
                        table.with(|__s| __s.dst_offset),
                    )
                });
                ({
                    StoreU32_31(
                        table_entry.decay(),
                        8_usize,
                        table.with(|__s| __s.dst_length),
                    )
                });
                if ((!({
                    (*out.upgrade().deref_mut()).Write_3(
                        (table_entry.decay()).to_any(),
                        (((match (field_ptr!(table, tag),) {
                            (__tmp_6,) => field!(info, table_entry_by_tag).with_mut(
                                |__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                                    __v.subscript((__tmp_6), || 0_u32)
                                },
                            ),
                        }
                        .read())
                        .wrapping_add(4_u32)) as usize),
                        12_usize,
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
                font_checksum = {
                    (font_checksum)
                        .wrapping_add(({ ComputeULongSum_26(table_entry.decay(), 12_usize) }))
                };
                if ((!({ Pad4_65((out).clone()) }) as i64) != 0) {
                    return false;
                }
                if ((({
                    ((((table.with(|__s| __s.dst_offset))
                        .wrapping_add(table.with(|__s| __s.dst_length)))
                        as u64) as usize)
                } > { ({ (*out.upgrade().deref_mut()).Size() }) }) as i64)
                    != 0)
                {
                    return false;
                }
                dest_offset = ({ (*out.upgrade().deref_mut()).Size() });
            }
            i.postfix_inc();
        }
    }
    let mut head_table: Ptr<woff2_Table> = ({
        FindTable_69(
            (tables.as_pointer()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if !(head_table).is_null() {
        if (((head_table.with(|__s| __s.dst_length) < 12_u32) as i64) != 0) {
            return false;
        }
        let checksum_adjustment: Value<Box<[u8]>> =
            Rc::new(RefCell::new((0..4).map(|_| 0_u8).collect::<Box<[u8]>>()));
        ({
            StoreU32_31(
                checksum_adjustment.decay(),
                0_usize,
                (2981146554_u32 as u32).wrapping_sub(font_checksum),
            )
        });
        if ((!({
            (*out.upgrade().deref_mut()).Write_3(
                (checksum_adjustment.decay()).to_any(),
                (((head_table.with(|__s| __s.dst_offset)).wrapping_add(8_u32)) as usize),
                4_usize,
            )
        }) as i64)
            != 0)
        {
            return false;
        }
    }
    return true;
}
pub fn ReadWOFF2Header_79(
    mut data: Ptr<u8>,
    mut length: usize,
    mut hdr: Ptr<WOFF2Header_56>,
) -> bool {
    object!(file, woff2_Buffer::constructor_1((data).clone(), length));
    let signature: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (({
        ((((!({
            woff2_Buffer::ReadU32(LvalueRef::bind(file.as_pointer()), (signature.as_pointer()))
        })) || ((*signature.borrow()) != kWoff2Signature_20.with(|rc| *rc.borrow())))
            || (!({
                woff2_Buffer::ReadU32(
                    LvalueRef::bind(file.as_pointer()),
                    (field_ptr!(hdr, flavor)),
                )
            }))) as i64)
    }) != 0)
    {
        return false;
    }
    let reported_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (({
        (((!({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(file.as_pointer()),
                (reported_length.as_pointer()),
            )
        })) || (length != ((*reported_length.borrow()) as usize))) as i64)
    }) != 0)
    {
        return false;
    }
    if ((((!({
        woff2_Buffer::ReadU16(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(hdr, num_tables)),
        )
    })) || (!(hdr.with(|__s| __s.num_tables) != 0))) as i64)
        != 0)
    {
        return false;
    }
    if ((!({ woff2_Buffer::Skip(LvalueRef::bind(file.as_pointer()), 6_usize) }) as i64) != 0) {
        return false;
    }
    if ((!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(hdr, compressed_length)),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    if ((!({ woff2_Buffer::Skip(LvalueRef::bind(file.as_pointer()), ((2 * 2) as usize)) }) as i64)
        != 0)
    {
        return false;
    }
    let meta_offset: Value<u32> = Rc::new(RefCell::new(0_u32));
    let meta_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    let meta_length_orig: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (((((!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (meta_offset.as_pointer()),
        )
    })) || (!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (meta_length.as_pointer()),
        )
    }))) || (!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (meta_length_orig.as_pointer()),
        )
    }))) as i64)
        != 0)
    {
        return false;
    }
    if ((*meta_offset.borrow()) != 0) {
        if (({
            (((((*meta_offset.borrow()) as usize) >= length)
                || ((length).wrapping_sub(((*meta_offset.borrow()) as usize))
                    < ((*meta_length.borrow()) as usize))) as i64)
        }) != 0)
        {
            return false;
        }
    }
    let priv_offset: Value<u32> = Rc::new(RefCell::new(0_u32));
    let priv_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    if ((((!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (priv_offset.as_pointer()),
        )
    })) || (!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (priv_length.as_pointer()),
        )
    }))) as i64)
        != 0)
    {
        return false;
    }
    if ((*priv_offset.borrow()) != 0) {
        if (({
            (((((*priv_offset.borrow()) as usize) >= length)
                || ((length).wrapping_sub(((*priv_offset.borrow()) as usize))
                    < ((*priv_length.borrow()) as usize))) as i64)
        }) != 0)
        {
            return false;
        }
    }
    CxxVector::resize(
        (field_ptr!(hdr, tables)).bind_lvalue(),
        (hdr.with(|__s| __s.num_tables) as usize),
    );
    if ((!({
        ReadTableDirectory_73(
            (file.as_pointer()),
            (field_ptr!(hdr, tables)),
            (hdr.with(|__s| __s.num_tables) as usize),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    let last_table: Ptr<woff2_Table> = CxxVector::back((field_ptr!(hdr, tables)).bind_lvalue());
    field!(hdr, uncompressed_size).write(
        (last_table.with(|__s| __s.src_offset)).wrapping_add(last_table.with(|__s| __s.src_length)),
    );
    if ((({ hdr.with(|__s| __s.uncompressed_size) } < { last_table.with(|__s| __s.src_offset) })
        as i64)
        != 0)
    {
        return false;
    }
    field!(hdr, header_version).write(0_u32);
    if ({ hdr.with(|__s| __s.flavor) } == { kTtcFontFlavor_22.with(|rc| *rc.borrow()) }) {
        if ((!({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(file.as_pointer()),
                (field_ptr!(hdr, header_version)),
            )
        }) as i64)
            != 0)
        {
            return false;
        }
        if ((((hdr.with(|__s| __s.header_version) != 65536_u32)
            && (hdr.with(|__s| __s.header_version) != 131072_u32)) as i64)
            != 0)
        {
            return false;
        }
        let num_fonts: Value<u32> = Rc::new(RefCell::new(0_u32));
        if (({
            (((!({ Read255UShort_12((file.as_pointer()), (num_fonts.as_pointer())) }))
                || (!((*num_fonts.borrow()) != 0))) as i64)
        }) != 0)
        {
            return false;
        }
        CxxVector::resize(
            (field_ptr!(hdr, ttc_fonts)).bind_lvalue(),
            ({ ((*num_fonts.borrow()) as usize) }),
        );
        {
            let mut i: u32 = 0_u32;
            'loop_: while (i < (*num_fonts.borrow())) {
                'for_body: {
                    let ttc_font: Ptr<TtcFont_55> = CxxVector::element(
                        (field_ptr!(hdr, ttc_fonts)).bind_lvalue(),
                        (i as usize),
                    );
                    let num_tables: Value<u32> = Rc::new(RefCell::new(0_u32));
                    if (({
                        (((!({ Read255UShort_12((file.as_pointer()), (num_tables.as_pointer())) }))
                            || (!((*num_tables.borrow()) != 0))) as i64)
                    }) != 0)
                    {
                        return false;
                    }
                    if ((!({
                        woff2_Buffer::ReadU32(
                            LvalueRef::bind(file.as_pointer()),
                            (field_ptr!(ttc_font, flavor)),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    CxxVector::resize(
                        (field_ptr!(ttc_font, table_indices)).bind_lvalue(),
                        ({ ((*num_tables.borrow()) as usize) }),
                    );
                    let mut glyf_idx: u32 = 0_u32;
                    let mut loca_idx: u32 = 0_u32;
                    {
                        let mut j: u32 = 0_u32;
                        'loop_: while (j < (*num_tables.borrow())) {
                            'for_body: {
                                let table_idx: Value<u32> = Rc::new(RefCell::new(0_u32));
                                if ((!({
                                    Read255UShort_12((file.as_pointer()), (table_idx.as_pointer()))
                                }) as i64)
                                    != 0)
                                    || ({ ((*table_idx.borrow()) as usize) } >= {
                                        CxxVector::size(
                                            (field_ptr!(hdr, tables)).bind_lvalue_const(),
                                        )
                                    })
                                {
                                    return false;
                                }
                                let __rhs = ((*table_idx.borrow()) as u16);
                                CxxVector::element(
                                    (field_ptr!(ttc_font, table_indices)).bind_lvalue(),
                                    (j as usize),
                                )
                                .write(__rhs);
                                let table: Ptr<woff2_Table> = CxxVector::element(
                                    (field_ptr!(hdr, tables)).bind_lvalue(),
                                    ({ ((*table_idx.borrow()) as usize) }),
                                );
                                if ({ table.with(|__s| __s.tag) } == {
                                    kLocaTableTag_2.with(|rc| *rc.borrow())
                                }) {
                                    loca_idx = (*table_idx.borrow());
                                }
                                if ({ table.with(|__s| __s.tag) } == {
                                    kGlyfTableTag_0.with(|rc| *rc.borrow())
                                }) {
                                    glyf_idx = (*table_idx.borrow());
                                }
                            }
                            j.postfix_inc();
                        }
                    }
                    if (glyf_idx > 0_u32) || (loca_idx > 0_u32) {
                        if ((((glyf_idx > loca_idx) || ((loca_idx).wrapping_sub(glyf_idx) != 1_u32))
                            as i64)
                            != 0)
                        {
                            fprintf!(
                                libcc2rs::c_stderr(),
                                b"TTC font %d has non-consecutive glyf/loca\n",
                                i
                            );
                            return false;
                        }
                    }
                }
                i.postfix_inc();
            }
        }
    }
    let mut first_table_offset: u64 =
        ({ ComputeOffsetToFirstTable_76(LvalueRef::bind((hdr).clone())) });
    let __rhs = (({ woff2_Buffer::offset(LvalueRef::bind(file.as_pointer())) }) as u64);
    field!(hdr, compressed_offset).write(__rhs);
    if ((({ hdr.with(|__s| __s.compressed_offset) } > { ((<u32>::MAX) as u64) }) as i64) != 0) {
        return false;
    }
    let mut src_offset: u64 = ({
        Round4_29(
            (hdr.with(|__s| __s.compressed_offset))
                .wrapping_add((hdr.with(|__s| __s.compressed_length) as u64)),
        )
    });
    let mut dst_offset: u64 = first_table_offset;
    if ((((src_offset as usize) > length) as i64) != 0) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"offset fail; src_offset %lu length %lu dst_offset %lu\n",
            src_offset,
            length,
            dst_offset
        );
        return false;
    }
    if ((*meta_offset.borrow()) != 0) {
        if (({ ((src_offset != ((*meta_offset.borrow()) as u64)) as i64) }) != 0) {
            return false;
        }
        src_offset =
            (({ Round4_30({ (*meta_offset.borrow()).wrapping_add((*meta_length.borrow())) }) })
                as u64);
        if (((src_offset > ((<u32>::MAX) as u64)) as i64) != 0) {
            return false;
        }
    }
    if ((*priv_offset.borrow()) != 0) {
        if (({ ((src_offset != ((*priv_offset.borrow()) as u64)) as i64) }) != 0) {
            return false;
        }
        src_offset =
            (({ Round4_30({ (*priv_offset.borrow()).wrapping_add((*priv_length.borrow())) }) })
                as u64);
        if (((src_offset > ((<u32>::MAX) as u64)) as i64) != 0) {
            return false;
        }
    }
    if (((src_offset != ({ Round4_29((length as u64)) })) as i64) != 0) {
        return false;
    }
    return true;
}
pub fn WriteHeaders_80(
    mut data: Ptr<u8>,
    mut length: usize,
    mut metadata: Ptr<RebuildMetadata_58>,
    mut hdr: Ptr<WOFF2Header_56>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    object!(output, (CxxVector<u8>), |output| Constructor::construct(
        (output.clone()),
        (
            (({ ComputeOffsetToFirstTable_76(LvalueRef::bind((hdr).clone()),) }) as usize),
            ((Rc::new(RefCell::new(0_u8))).as_pointer()).bind_lvalue_const()
        )
    ));
    object!(sorted_tables, (CxxVector<woff2_Table>), |sorted_tables| {
        Constructor::construct(
            (sorted_tables.clone()),
            ((field_ptr!(hdr, tables)).bind_lvalue_const(),),
        )
    });
    if (hdr.with(|__s| __s.header_version) != 0) {
        {
            let __begin3: Value<RandomAccessIterator<TtcFont_55>> = Rc::new(RefCell::new(
                CxxVector::begin((field_ptr!(hdr, ttc_fonts)).bind_lvalue()),
            ));
            let __end3: Value<RandomAccessIterator<TtcFont_55>> = Rc::new(RefCell::new(
                CxxVector::end((field_ptr!(hdr, ttc_fonts)).bind_lvalue()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let ttc_font: Ptr<TtcFont_55> =
                    (Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                let sorted_index_by_tag: Value<Map<u32, (Value<u32>, Value<u16>)>> =
                    Rc::new(RefCell::new(Map::new()));
                let _dtor_sorted_index_by_tag = DestroyGuard::new(&sorted_index_by_tag);
                {
                    let __begin4: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(
                        CxxVector::begin((field_ptr!(ttc_font, table_indices)).bind_lvalue()),
                    ));
                    let __end4: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(
                        CxxVector::end((field_ptr!(ttc_font, table_indices)).bind_lvalue()),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin4.as_pointer()).bind_lvalue(),
                        (__end4.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut table_index: u16 = ((Indirection::indirection(
                            (__begin4.as_pointer()).bind_lvalue_const(),
                        ))
                        .as_pointer()
                        .read());
                        match (field_ptr!(
                            CxxVector::element(
                                (field_ptr!(hdr, tables)).bind_lvalue(),
                                (table_index as usize)
                            ),
                            tag
                        ),)
                        {
                            (__tmp_7,) => {
                                ({
                                    (*sorted_index_by_tag.borrow_mut())
                                        .subscript((__tmp_7), || 0_u16)
                                })
                            }
                        }
                        .write(table_index);
                    }
                }
                let mut index: u16 = 0_u16;
                {
                    let __begin4: Value<BidirectionalIterator<(Value<u32>, Value<u16>)>> =
                        Rc::new(RefCell::new(Map::begin((sorted_index_by_tag.as_pointer()))));
                    let __end4: Value<BidirectionalIterator<(Value<u32>, Value<u16>)>> =
                        Rc::new(RefCell::new(Map::end((sorted_index_by_tag.as_pointer()))));
                    'loop_: for _ in Iterator::new(
                        (__begin4.as_pointer()).bind_lvalue(),
                        (__end4.as_pointer()).bind_lvalue_const(),
                    ) {
                        let i: Ptr<(Value<u32>, Value<u16>)> =
                            (Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const()))
                                .as_pointer();
                        let __rhs = (*(*i.upgrade().deref()).1.borrow());
                        CxxVector::element(
                            (field_ptr!(ttc_font, table_indices)).bind_lvalue(),
                            (index.postfix_inc() as usize),
                        )
                        .write(__rhs);
                    }
                }
            }
        }
    } else {
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<woff2_Table> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<woff2_Table> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __first = (temporary!(
                    __tmp_8 = Rc::new(RefCell::new(CxxVector::begin(
                        (sorted_tables.as_pointer()).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_9 = Rc::new(RefCell::new(CxxVector::end(
                        (sorted_tables.as_pointer()).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                let __distance: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __distance.as_pointer(),
                    __last.as_pointer().bind_lvalue_const(),
                    __first.as_pointer().bind_lvalue_const(),
                );
                let __n: isize = __distance.as_pointer().read();
                let __at = |__i: isize| -> Ptr<woff2_Table> {
                    let __index: Value<isize> = Rc::new(RefCell::new(__i));
                    Subscripting::subscripting(
                        __first.as_pointer().bind_lvalue_const(),
                        __index.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                };
                let mut __order: Vec<isize> = (0..__n).collect();
                __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x), &__at(__y)));
                reorder(__order, __at);
            }
        };
    }
    let mut result: Ptr<u8> = (CxxVector::element((output.as_pointer()).bind_lvalue(), (0_usize)));
    let mut offset: usize = 0_usize;
    if (hdr.with(|__s| __s.header_version) != 0) {
        offset = ({ StoreU32_31((result).clone(), offset, hdr.with(|__s| __s.flavor)) });
        offset = ({ StoreU32_31((result).clone(), offset, hdr.with(|__s| __s.header_version)) });
        offset = ({
            StoreU32_31(
                (result).clone(),
                offset,
                ((CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const())) as u32),
            )
        });
        let mut offset_table: usize = offset;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const())
            }) {
                'for_body: {
                    offset = ({ StoreU32_31((result).clone(), offset, 0_u32) });
                }
                i.postfix_inc();
            }
        }
        if (hdr.with(|__s| __s.header_version) == 131072_u32) {
            offset = ({ StoreU32_31((result).clone(), offset, 0_u32) });
            offset = ({ StoreU32_31((result).clone(), offset, 0_u32) });
            offset = ({ StoreU32_31((result).clone(), offset, 0_u32) });
        }
        CxxVector::resize(
            (field_ptr!(metadata, font_infos)).bind_lvalue(),
            (CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const())),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                CxxVector::size((field_ptr!(hdr, ttc_fonts)).bind_lvalue_const())
            }) {
                'for_body: {
                    let ttc_font: Ptr<TtcFont_55> =
                        CxxVector::element((field_ptr!(hdr, ttc_fonts)).bind_lvalue(), (i));
                    offset_table =
                        ({ StoreU32_31((result).clone(), offset_table, (offset as u32)) });
                    field!(ttc_font, dst_offset).write((offset as u32));
                    offset = ({
                        StoreOffsetTable_74(
                            (result).clone(),
                            offset,
                            ttc_font.with(|__s| __s.flavor),
                            ((CxxVector::size(
                                (field_ptr!(ttc_font, table_indices)).bind_lvalue_const(),
                            )) as u16),
                        )
                    });
                    {
                        let __begin4: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(
                            CxxVector::begin((field_ptr!(ttc_font, table_indices)).bind_lvalue()),
                        ));
                        let __end4: Value<RandomAccessIterator<u16>> = Rc::new(RefCell::new(
                            CxxVector::end((field_ptr!(ttc_font, table_indices)).bind_lvalue()),
                        ));
                        'loop_: for _ in Iterator::new(
                            (__begin4.as_pointer()).bind_lvalue(),
                            (__end4.as_pointer()).bind_lvalue_const(),
                        ) {
                            let mut table_index: u16 = ((Indirection::indirection(
                                (__begin4.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read());
                            let tag: Value<u32> = Rc::new(RefCell::new(
                                CxxVector::element(
                                    (field_ptr!(hdr, tables)).bind_lvalue(),
                                    (table_index as usize),
                                )
                                .with(|__s| __s.tag),
                            ));
                            field!(
                                CxxVector::element(
                                    (field_ptr!(metadata, font_infos)).bind_lvalue(),
                                    (i)
                                ),
                                table_entry_by_tag
                            )
                            .with_mut(|__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                                __v.subscript((tag.as_pointer()), || 0_u32)
                            })
                            .write((offset as u32));
                            offset = ({
                                StoreTableEntry_75((result).clone(), (offset as u32), {
                                    (*tag.borrow())
                                })
                            });
                        }
                    }
                    let __rhs = ({
                        ComputeULongSum_26(
                            (CxxVector::element(
                                (output.as_pointer()).bind_lvalue(),
                                (ttc_font.with(|__s| __s.dst_offset) as usize),
                            )),
                            (offset).wrapping_sub((ttc_font.with(|__s| __s.dst_offset) as usize)),
                        )
                    });
                    field!(ttc_font, header_checksum).write(__rhs);
                }
                i.postfix_inc();
            }
        }
    } else {
        CxxVector::resize((field_ptr!(metadata, font_infos)).bind_lvalue(), (1_usize));
        offset = ({
            StoreOffsetTable_74(
                (result).clone(),
                offset,
                hdr.with(|__s| __s.flavor),
                hdr.with(|__s| __s.num_tables),
            )
        });
        {
            let mut i: u16 = 0_u16;
            'loop_: while ({ (i as i32) } < { (hdr.with(|__s| __s.num_tables) as i32) }) {
                'for_body: {
                    field!(
                        CxxVector::element(
                            (field_ptr!(metadata, font_infos)).bind_lvalue(),
                            (0_usize)
                        ),
                        table_entry_by_tag
                    )
                    .with_mut(|__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                        __v.subscript(
                            (field_ptr!(
                                CxxVector::element(
                                    (sorted_tables.as_pointer()).bind_lvalue(),
                                    (i as usize)
                                ),
                                tag
                            )),
                            || 0_u32,
                        )
                    })
                    .write((offset as u32));
                    offset = ({
                        StoreTableEntry_75(
                            (result).clone(),
                            (offset as u32),
                            CxxVector::element(
                                (sorted_tables.as_pointer()).bind_lvalue(),
                                (i as usize),
                            )
                            .with(|__s| __s.tag),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    if ((!({
        (*out.upgrade().deref_mut()).Write_2(
            (CxxVector::element((output.as_pointer()).bind_lvalue(), (0_usize))).to_any(),
            CxxVector::size((output.as_pointer()).bind_lvalue_const()),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    let __rhs = ({
        ComputeULongSum_26(
            (CxxVector::element((output.as_pointer()).bind_lvalue(), (0_usize))),
            CxxVector::size((output.as_pointer()).bind_lvalue_const()),
        )
    });
    field!(metadata, header_checksum).write(__rhs);
    return true;
}
pub fn ComputeWOFF2FinalSize_81(mut data: Ptr<u8>, mut length: usize) -> usize {
    object!(file, woff2_Buffer::constructor_1((data).clone(), length));
    let total_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (!({ woff2_Buffer::Skip(LvalueRef::bind(file.as_pointer()), 16_usize) }))
        || (!({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(file.as_pointer()),
                (total_length.as_pointer()),
            )
        }))
    {
        return 0_usize;
    }
    return ((*total_length.borrow()) as usize);
}
pub fn ConvertWOFF2ToTTF_82(
    mut result: Ptr<u8>,
    mut result_length: usize,
    mut data: Ptr<u8>,
    mut length: usize,
) -> bool {
    object!(
        out,
        woff2_WOFF2MemoryOut::constructor_1((result).clone(), result_length)
    );
    return ({
        ConvertWOFF2ToTTF_83(
            data,
            length,
            (out.as_pointer()).to_dyn::<dyn woff2_WOFF2Out>(|w| w),
        )
    });
}
pub fn ConvertWOFF2ToTTF_83(
    mut data: Ptr<u8>,
    mut length: usize,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    object!(metadata, RebuildMetadata_58::constructor_1());
    object!(hdr, WOFF2Header_56::constructor_1());
    if !({ ReadWOFF2Header_79((data).clone(), length, (hdr.as_pointer())) }) {
        return false;
    }
    if !({
        WriteHeaders_80(
            (data).clone(),
            length,
            (metadata.as_pointer()),
            (hdr.as_pointer()),
            (out).clone(),
        )
    }) {
        return false;
    }
    let mut compression_ratio: f32 =
        (({ (*hdr.borrow()).uncompressed_size } as f32) / (length as f32));
    if (compression_ratio > kMaxPlausibleCompressionRatio_54.with(|rc| *rc.borrow())) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Implausible compression ratio %.01f\n",
            (compression_ratio as f64)
        );
        return false;
    }
    let mut src_buf: Ptr<u8> = data.offset(({ (*hdr.borrow()).compressed_offset }) as isize);
    object!(uncompressed_buf, (CxxVector<u8>), |uncompressed_buf| {
        Constructor::construct(
            (uncompressed_buf.clone()),
            (({ (*hdr.borrow()).uncompressed_size } as usize),),
        )
    });
    if ((({ (*hdr.borrow()).uncompressed_size } < 1_u32) as i64) != 0) {
        return false;
    }
    if ((!({
        Woff2Uncompress_72(
            (CxxVector::element((uncompressed_buf.as_pointer()).bind_lvalue(), (0_usize))),
            ({ (*hdr.borrow()).uncompressed_size } as usize),
            (src_buf).clone(),
            ({ (*hdr.borrow()).compressed_length } as usize),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size(
            (field_ptr!(metadata.as_pointer(), font_infos)).bind_lvalue_const(),
        )) {
            'for_body: {
                if ((!({
                    ReconstructFont_78(
                        (CxxVector::element(
                            (uncompressed_buf.as_pointer()).bind_lvalue(),
                            (0_usize),
                        )),
                        { (*hdr.borrow()).uncompressed_size },
                        (metadata.as_pointer()),
                        (hdr.as_pointer()),
                        i,
                        (out).clone(),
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
thread_local!(
    static kNumSubStreams_68: Value<i32> = Rc::new(RefCell::new(7));
);
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for woff2_Table {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ Self::operator_lt(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for woff2_Table {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for TtcFont_55 {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for WOFF2FontInfo_57 {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<()> for woff2_Table {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for woff2_Table {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for TtcFont_55 {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        TtcFont_55::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for TtcFont_55 {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        TtcFont_55::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for WOFF2FontInfo_57 {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        WOFF2FontInfo_57::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for WOFF2FontInfo_57 {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        WOFF2FontInfo_57::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl woff2_WOFF2StringOut {
    pub fn constructor_1(this: Ptr<Self>, mut buf: Ptr<Vec<i8>>) {
        field!(this, buf_).write((buf).clone());
        field!(this, max_size_).write(kDefaultMaxSize_28.with(|rc| *rc.borrow()));
        field!(this, offset_).write(0_usize);
    }
}
impl woff2_WOFF2MemoryOut {
    pub fn constructor_1(this: Ptr<Self>, mut buf: Ptr<u8>, mut buf_size: usize) {
        field!(this, buf_).write((buf).clone());
        field!(this, buf_size_).write(buf_size);
        field!(this, offset_).write(0_usize);
    }
}
impl woff2_WOFF2StringOut {}
impl woff2_WOFF2StringOut {
    pub fn SetMaxSize(this: LvalueRef<Self>, mut max_size: usize) {
        let this = this.as_pointer();
        field!(this, max_size_).write(max_size);
        if (this.with(|__s| __s.offset_) > this.with(|__s| __s.max_size_)) {
            field!(this, offset_).write(this.with(|__s| __s.max_size_));
        }
    }
}
impl woff2_WOFF2MemoryOut {}
pub fn GetFileContent_84(__return: Ptr<Vec<i8>>, filename: ParameterObject<Vec<i8>>) {
    let filename = filename.as_pointer();
    let ifs: Value<::std::fs::File> = Rc::new(RefCell::new(
        (filename.decay())
            .with_c_os_str(|__path| ::std::fs::File::open(__path))
            .expect("Failed to open file"),
    ));
    let _dtor_ifs = DestroyGuard::new(&ifs);
    __return.write({
        use std::io::Read;
        let mut __bytes: Vec<u8> = Vec::new();
        (ifs.as_pointer())
            .with(|__f| {
                let mut __f: &std::fs::File = __f;
                __f.read_to_end(&mut __bytes)
            })
            .expect("couldn't read the file");
        __bytes.push(0);
        CChar::from_byte_vec(__bytes)
    });
    return;
}
pub fn SetFileContents_85(
    filename: ParameterObject<Vec<i8>>,
    start: ParameterObject<RandomAccessIterator<i8>>,
    end: ParameterObject<RandomAccessIterator<i8>>,
) {
    let filename = filename.as_pointer();
    let start = start.as_pointer();
    let end = end.as_pointer();
    let ofs: Value<::std::fs::File> = Rc::new(RefCell::new(
        (filename.decay())
            .with_c_os_str(|__path| ::std::fs::File::create(__path))
            .expect("Failed to open file"),
    ));
    let _dtor_ofs = DestroyGuard::new(&ofs);
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_0 = { (ofs.as_pointer()).bind_lvalue().as_pointer() };
            let __it = (temporary!(
                __tmp_1,
                Constructor::construct(
                    (__tmp_1.as_pointer()),
                    (((start).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_2,
                Constructor::construct(
                    (__tmp_2.as_pointer()),
                    (((end).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let mut __bytes: Vec<u8> = Vec::new();
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                let __c: Value<i8> = Rc::new(RefCell::new(0));
                let __r: Value<<RandomAccessIterator<i8> as Indirection>::IndirectionResult> =
                    Rc::new(RefCell::new(Indirection::indirection(
                        __it.as_pointer().bind_lvalue_const(),
                    )));
                ConvertibleTo::convert(__c.as_pointer(), __r.as_pointer().bind_rvalue());
                __bytes.push(__c.as_pointer().read() as u8);
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
            (__tmp_0).with(|__out| {
                let mut __out: &::std::fs::File = __out;
                __out.write_all(&__bytes)
            });
            ((__tmp_0).clone())
        }
    };
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    if (argc != 2) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"One argument, the input filename, must be provided.\n"
        );
        return 1;
    }
    let filename: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (elem!(argv, 1).read()).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_filename = DestroyGuard::new(&filename);
    let outfilename: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __tmp2 = ({
            let mut __tmp_3 = {
                (Ptr::<i8>::from_string_literal(b".")).with_c_str(|__lookup| {
                    (*filename.borrow())
                        .iter()
                        .take((*filename.borrow()).len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
            };
            (filename.as_pointer()).with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s[(0_usize)
                    ..::std::cmp::min((0_usize) + (__tmp_3), __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
        });
        __tmp2.pop();
        (Ptr::<i8>::from_string_literal(b".ttf")).with_c_str(|__s| __tmp2.extend_from_slice(__s));
        __tmp2.push(0);
        __tmp2
    }));
    let _dtor_outfilename = DestroyGuard::new(&outfilename);
    object!(input, (Vec<i8>), |input| {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new((*filename.borrow()).clone())));
            GetFileContent_84(input.clone(), ParameterObject::bind(__tmp_4.as_pointer()))
        })
    });
    let mut raw_input: Ptr<u8> = (input.decay()).reinterpret_cast::<u8>();
    let output: Value<Vec<i8>> = Rc::new(RefCell::new({
        temporary!(__tmp_6: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        vec![
            (0_i8);
            (({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        (kDefaultMaxSize_28.with(|rc| *rc.borrow()) as u64)
                    ))
                );
                (match (temporary!(
                    __tmp_6 = Rc::new(RefCell::new(
                        (({
                            ComputeWOFF2FinalSize_81((raw_input).clone(), {
                                ((*input.borrow()).len() - 1)
                            })
                        }) as u64)
                    ))
                ),)
                {
                    (__tmp_5,) => {
                        if LessThanComparable::is_less(
                            (__tmp_7.as_pointer()).clone().bind_lvalue_const(),
                            ((__tmp_5).clone()).clone().bind_lvalue_const(),
                        ) {
                            (__tmp_7.as_pointer())
                        } else {
                            ((__tmp_5).clone())
                        }
                    }
                }
                .read())
            }) as usize) as usize
        ]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect()
    }));
    let _dtor_output = DestroyGuard::new(&output);
    object!(
        out,
        woff2_WOFF2StringOut::constructor_1((output.as_pointer()))
    );
    let mut ok: bool = ({
        ConvertWOFF2ToTTF_83(
            (raw_input).clone(),
            { ((*input.borrow()).len() - 1) },
            (out.as_pointer()).to_dyn::<dyn woff2_WOFF2Out>(|w| w),
        )
    });
    if ok {
        {
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_8 = Rc::new(RefCell::new((*outfilename.borrow()).clone())));
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new(RandomAccessIterator::Vec((output.decay()))))
                );
                temporary!(
                    __tmp_10,
                    match (temporary!(
                        __tmp_12 =
                            Rc::new(RefCell::new(RandomAccessIterator::Vec((output.decay()))))
                    ),)
                    {
                        (__tmp_11,) => {
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(
                                    ({ (({ (*out.borrow_mut()).Size() }) as isize) }),
                                ));
                                Addition::addition(
                                    (__tmp_10.as_pointer()),
                                    ((__tmp_11).clone()).bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            }
                        }
                    }
                );
                SetFileContents_85(
                    ParameterObject::bind(__tmp_8.as_pointer()),
                    ParameterObject::bind(__tmp_9.as_pointer()),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                )
            })
        };
    }
    return if ok { 0 } else { 1 };
}
impl woff2_WOFF2Out for woff2_WOFF2MemoryOut {
    fn Size(&mut self) -> usize {
        return { self.offset_ };
    }
    fn Write_2(&mut self, mut buf: AnyPtr, mut n: usize) -> bool {
        return ({ self.Write_3(buf, { self.offset_ }, n) });
    }
    fn Write_3(&mut self, mut buf: AnyPtr, mut offset: usize, mut n: usize) -> bool {
        if (offset > { self.buf_size_ }) || (n > ({ self.buf_size_ }).wrapping_sub(offset)) {
            return false;
        }
        {
            let mut __tmp_7 = { ({ self.buf_.clone() }.offset((offset) as isize)).to_any() };
            (__tmp_7).memcpy(&(buf), (n));
            ((__tmp_7).clone())
        };
        {
            temporary!(__tmp_9: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = (({
                temporary!(__tmp_10 = Rc::new(RefCell::new(({ self.offset_ } as u64))));
                (match (temporary!(
                    __tmp_9 = Rc::new(RefCell::new(((offset).wrapping_add(n) as u64)))
                ),)
                {
                    (__tmp_8,) => {
                        if LessThanComparable::is_less(
                            (__tmp_10.as_pointer()).clone().bind_lvalue_const(),
                            ((__tmp_8).clone()).clone().bind_lvalue_const(),
                        ) {
                            ((__tmp_8).clone())
                        } else {
                            (__tmp_10.as_pointer())
                        }
                    }
                }
                .read())
            }) as usize);
            self.offset_ = __rhs
        };
        return true;
    }
}
impl woff2_WOFF2Out for woff2_WOFF2StringOut {
    fn Size(&mut self) -> usize {
        return { self.offset_ };
    }
    fn Write_2(&mut self, mut buf: AnyPtr, mut n: usize) -> bool {
        return ({ self.Write_3(buf, { self.offset_ }, n) });
    }
    fn Write_3(&mut self, mut buf: AnyPtr, mut offset: usize, mut n: usize) -> bool {
        if (offset > { self.max_size_ }) || (n > ({ self.max_size_ }).wrapping_sub(offset)) {
            return false;
        }
        if ({ offset } == { ((*{ self.buf_.clone() }.upgrade().deref()).len() - 1) }) {
            {
                let mut __tmp_0 = { { self.buf_.clone() } };
                __tmp_0.with_mut(|__b0| {
                    (*__b0).pop();
                    (buf.reinterpret_cast::<i8>())
                        .with_slice((n), |__s| (*__b0).extend_from_slice(__s));
                    (*__b0).push(0);
                })
            };
        } else {
            if ({ (offset).wrapping_add(n) } > {
                ((*{ self.buf_.clone() }.upgrade().deref()).len() - 1)
            }) {
                {
                    let mut __tmp_1 = { { self.buf_.clone() } };
                    let mut __tmp_2 = {
                        (((offset).wrapping_add(n) as u64).wrapping_sub(
                            (((*{ self.buf_.clone() }.upgrade().deref()).len() - 1) as u64),
                        ) as usize)
                    };
                    __tmp_1.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((*__b0).len() + (__tmp_2), (0_i8));
                        (*__b0).push(0);
                    })
                };
            }
            {
                let mut __tmp_3 = { { self.buf_.clone() } };
                __tmp_3.with_mut(|__b0| {
                    let __end = std::cmp::min((offset) + (n), (*__b0).len().saturating_sub(1));
                    (buf.reinterpret_cast::<i8>()).with_slice((n), |__s| {
                        (*__b0).splice((offset)..__end, __s.iter().copied());
                    });
                })
            };
        }
        {
            temporary!(__tmp_5: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = (({
                temporary!(__tmp_6 = Rc::new(RefCell::new(({ self.offset_ } as u64))));
                (match (temporary!(
                    __tmp_5 = Rc::new(RefCell::new(((offset).wrapping_add(n) as u64)))
                ),)
                {
                    (__tmp_4,) => {
                        if LessThanComparable::is_less(
                            (__tmp_6.as_pointer()).clone().bind_lvalue_const(),
                            ((__tmp_4).clone()).clone().bind_lvalue_const(),
                        ) {
                            ((__tmp_4).clone())
                        } else {
                            (__tmp_6.as_pointer())
                        }
                    }
                }
                .read())
            }) as usize);
            self.offset_ = __rhs
        };
        return true;
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = kGlyfTableTag_0.with(|_| ());
    let _ = kHeadTableTag_1.with(|_| ());
    let _ = kLocaTableTag_2.with(|_| ());
    let _ = kDsigTableTag_3.with(|_| ());
    let _ = kCffTableTag_4.with(|_| ());
    let _ = kHmtxTableTag_5.with(|_| ());
    let _ = kHheaTableTag_6.with(|_| ());
    let _ = kMaxpTableTag_7.with(|_| ());
    let _ = kKnownTags_8.with(|_| ());
    let _ = kWoff2Signature_20.with(|_| ());
    let _ = kWoff2FlagsTransform_21.with(|_| ());
    let _ = kTtcFontFlavor_22.with(|_| ());
    let _ = kSfntHeaderSize_23.with(|_| ());
    let _ = kSfntEntrySize_24.with(|_| ());
    let _ = kDefaultMaxSize_28.with(|_| ());
    let _ = kGlyfOnCurve_36.with(|_| ());
    let _ = kGlyfXShort_37.with(|_| ());
    let _ = kGlyfYShort_38.with(|_| ());
    let _ = kGlyfRepeat_39.with(|_| ());
    let _ = kGlyfThisXIsSame_40.with(|_| ());
    let _ = kGlyfThisYIsSame_41.with(|_| ());
    let _ = kOverlapSimple_42.with(|_| ());
    let _ = FLAG_ARG_1_AND_2_ARE_WORDS_43.with(|_| ());
    let _ = FLAG_WE_HAVE_A_SCALE_44.with(|_| ());
    let _ = FLAG_MORE_COMPONENTS_45.with(|_| ());
    let _ = FLAG_WE_HAVE_AN_X_AND_Y_SCALE_46.with(|_| ());
    let _ = FLAG_WE_HAVE_A_TWO_BY_TWO_47.with(|_| ());
    let _ = FLAG_WE_HAVE_INSTRUCTIONS_48.with(|_| ());
    let _ = FLAG_OVERLAP_SIMPLE_BITMAP_49.with(|_| ());
    let _ = kCheckSumAdjustmentOffset_50.with(|_| ());
    let _ = kEndPtsOfContoursOffset_51.with(|_| ());
    let _ = kCompositeGlyphBegin_52.with(|_| ());
    let _ = kDefaultGlyphBuf_53.with(|_| ());
    let _ = kMaxPlausibleCompressionRatio_54.with(|_| ());
}

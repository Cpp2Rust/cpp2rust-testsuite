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
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, Ptr< u8 > , usize )]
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
    object!(packed, (CxxVector<u8>), |packed| {
        DefaultConstructible::default_constructor((packed.clone()))
    });
    ({ Write255UShort_10((packed.as_pointer()), val) });
    {
        object!(__begin1, (RandomAccessIterator<u8>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((packed.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u8>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((packed.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut packed_byte: u8 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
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
operators!(
    woff2_Table,
    is_less = |__lhs, __rhs| {
        ({
            woff2_Table::operator_lt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(64)]
pub struct woff2_Font_Table {
    #[offset(0)]
    pub tag: u32,
    #[offset(4)]
    pub checksum: u32,
    #[offset(8)]
    pub offset: u32,
    #[offset(12)]
    pub length: u32,
    #[offset(16)]
    #[byte_size(8)]
    pub data: Ptr<u8>,
    #[offset(24)]
    #[byte_size(24)]
    pub buffer: CxxVector<u8>,
    #[offset(48)]
    #[byte_size(8)]
    pub reuse_of: Ptr<woff2_Font_Table>,
    #[offset(56)]
    pub flag_byte: u8,
}
impl woff2_Font_Table {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, tag).write(0_u32);
        field!(this, checksum).write(0_u32);
        field!(this, offset).write(0_u32);
        field!(this, length).write(0_u32);
        field!(this, data).write(Ptr::<u8>::null());
        DefaultConstructible::default_constructor((field_ptr!(this, buffer)));
        field!(this, reuse_of).write(Ptr::<woff2_Font_Table>::null());
        field!(this, flag_byte).write(0_u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(56)]
pub struct woff2_Font {
    #[offset(0)]
    pub flavor: u32,
    #[offset(4)]
    pub num_tables: u16,
    #[offset(8)]
    #[byte_size(48)]
    pub tables: Map<u32, (Value<u32>, Value<woff2_Font_Table>)>,
}
impl woff2_Font {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, flavor).write(0_u32);
        field!(this, num_tables).write(0_u16);
        field!(this, tables).write(Map::new());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(80)]
pub struct woff2_FontCollection {
    #[offset(0)]
    pub flavor: u32,
    #[offset(4)]
    pub header_version: u32,
    #[offset(8)]
    #[byte_size(48)]
    pub tables: Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>,
    #[offset(56)]
    #[byte_size(24)]
    pub fonts: CxxVector<woff2_Font>,
}
impl woff2_FontCollection {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, flavor).write(0_u32);
        field!(this, header_version).write(0_u32);
        field!(this, tables).write(Map::new());
        DefaultConstructible::default_constructor((field_ptr!(this, fonts)));
    }
}
pub fn StoreU32_28(mut dst: Ptr<u8>, mut offset: usize, mut x: u32) -> usize {
    elem!(dst, offset).write(((x >> 24) as u8));
    elem!(dst, (offset).wrapping_add(1_usize)).write(((x >> 16) as u8));
    elem!(dst, (offset).wrapping_add(2_usize)).write(((x >> 8) as u8));
    elem!(dst, (offset).wrapping_add(3_usize)).write((x as u8));
    return (offset).wrapping_add(4_usize);
}
pub fn Store16_29(mut dst: Ptr<u8>, mut offset: usize, mut x: i32) -> usize {
    elem!(dst, offset).write(((x >> 8) as u8));
    elem!(dst, (offset).wrapping_add(1_usize)).write((x as u8));
    return (offset).wrapping_add(2_usize);
}
pub fn StoreU32_30(mut val: u32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 24) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 16) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 8) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((val as u8));
}
pub fn Store16_31(mut val: i32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(((val >> 8) as u8));
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((val as u8));
}
pub fn StoreBytes_32(mut data: Ptr<u8>, mut len: usize, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    {
        let mut __tmp_0 = { (dst.offset((offset.read()) as isize)).to_any() };
        (__tmp_0).memcpy(&((data).to_any()), (len));
        ((__tmp_0).clone())
    };
    offset.write({ (offset.read()).wrapping_add(len) });
}
impl woff2_Font {
    pub fn FindTable_2(this: LvalueRef<Self>, tag: u32) -> Ptr<woff2_Font_Table> {
        let this = this.as_pointer();
        let tag: Value<u32> = Rc::new(RefCell::new(tag));
        object!(
            it,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |it| (it.clone()).write((field_ptr!(this, tables)).with(
                |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __m.find(&(tag.as_pointer()))
                }
            ))
        );
        return if {
            temporary!(__tmp_1: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal((it .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_1, (__tmp_1.as_pointer()).write((field_ptr!(this , tables) ).with(|__m: &Map<u32 , (Value<u32 >, Value<woff2_Font_Table >)>| __m.end())) )).bind_lvalue_const())
        } {
            Ptr::<woff2_Font_Table>::null()
        } else {
            ((*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .as_pointer())
        };
    }
}
impl woff2_Font {
    pub fn FindTable_3(this: LvalueRef<Const<Self>>, tag: u32) -> Ptr<woff2_Font_Table> {
        let this = this.as_pointer();
        let tag: Value<u32> = Rc::new(RefCell::new(tag));
        object!(
            it,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |it| (it.clone()).write((field_ptr!(this, tables)).with(
                |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __m.find(&(tag.as_pointer()))
                }
            ))
        );
        return if {
            temporary!(__tmp_2: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Cpp17EqualityComparable::is_equal((it .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_2, (__tmp_2.as_pointer()).write((field_ptr!(this , tables) ).with(|__m: &Map<u32 , (Value<u32 >, Value<woff2_Font_Table >)>| __m.end())) )).bind_lvalue_const())
        } {
            Ptr::<woff2_Font_Table>::null()
        } else {
            ((*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                .as_pointer()
                .upgrade()
                .deref())
            .1
            .as_pointer())
        };
    }
}
impl woff2_Font {
    pub fn OutputOrderedTags(this: LvalueRef<Const<Self>>, __return: Ptr<CxxVector<u32>>) {
        let this = this.as_pointer();
        object!(output_order, (CxxVector<u32>), |output_order| {
            DefaultConstructible::default_constructor((output_order.clone()))
        });
        {
            object!(
                __begin1,
                (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                |__begin1| (__begin1.clone()).write(
                    (field_ptr!(this, tables))
                        .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
                )
            );
            object!(
                __end1,
                (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                |__end1| (__end1.clone()).write(
                    (field_ptr!(this, tables))
                        .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
                )
            );
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                    Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                let table: Ptr<woff2_Font_Table> = (*i.upgrade().deref()).1.as_pointer();
                if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0) {
                    continue 'loop_;
                }
                CxxVector::push_back(
                    (output_order.as_pointer()).bind_lvalue(),
                    (field_ptr!(table, tag)).bind_lvalue_const(),
                );
            }
        }
        object!(glyf_loc, (RandomAccessIterator<u32>), |glyf_loc| {
            temporary!(__tmp_3: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(
                    __tmp_3,
                    (__tmp_3.as_pointer())
                        .write(CxxVector::begin((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_4,
                    (__tmp_4.as_pointer())
                        .write(CxxVector::end((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .bind_lvalue_const(),
                    (kGlyfTableTag_0.with(|v| v.as_pointer()))
                        .clone()
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (glyf_loc.clone()),
                    __it.as_pointer().bind_rvalue(),
                );
            }
        });
        object!(loca_loc, (RandomAccessIterator<u32>), |loca_loc| {
            temporary!(__tmp_5: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(
                    __tmp_5,
                    (__tmp_5.as_pointer())
                        .write(CxxVector::begin((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_6,
                    (__tmp_6.as_pointer())
                        .write(CxxVector::end((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .bind_lvalue_const(),
                    (kLocaTableTag_2.with(|v| v.as_pointer()))
                        .clone()
                        .bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                MoveConstructible::move_constructor(
                    (loca_loc.clone()),
                    __it.as_pointer().bind_rvalue(),
                );
            }
        });
        if {
            temporary!(__tmp_7: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (NotEqualComparable::is_not_equal(
                (glyf_loc.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_7,
                    (__tmp_7.as_pointer())
                        .write(CxxVector::end((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            )) && (NotEqualComparable::is_not_equal(
                (loca_loc.as_pointer()).bind_lvalue_const(),
                (temporary!(
                    __tmp_8,
                    (__tmp_8.as_pointer())
                        .write(CxxVector::end((output_order.as_pointer()).bind_lvalue()))
                ))
                .bind_lvalue_const(),
            ))
        } {
            {
                temporary!(__tmp_9: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::erase(
                        (output_order.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_9,
                            CopyConstructible::copy_constructor(
                                (__tmp_9.as_pointer()),
                                (loca_loc.as_pointer()).bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                    ));
                }
            };
            {
                temporary!(__tmp_13: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_14: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_12: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_11: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_10: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<u32>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    (__v.as_pointer()).write(CxxVector::insert(
                        (output_order.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_10,
                            CopyConstructible::copy_constructor(
                                (__tmp_10.as_pointer()),
                                (temporary!(__tmp_11, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                    Addition::addition(
                                        (__tmp_11.as_pointer()),
                                        (temporary!(__tmp_12, {
                                            let __it = (temporary!(
                                                __tmp_13,
                                                (__tmp_13.as_pointer()).write(CxxVector::begin(
                                                    (output_order.as_pointer()).bind_lvalue()
                                                ))
                                            ))
                                            .bind_parameter_object();
                                            let __last = (temporary!(
                                                __tmp_14,
                                                (__tmp_14.as_pointer()).write(CxxVector::end(
                                                    (output_order.as_pointer()).bind_lvalue()
                                                ))
                                            ))
                                            .bind_parameter_object();
                                            while NotEqualComparable::is_not_equal(
                                                __it.as_pointer().bind_lvalue_const(),
                                                __last.as_pointer().bind_lvalue_const(),
                                            ) && !Cpp17EqualityComparable::is_equal(
                                                Indirection::indirection(
                                                    __it.as_pointer().bind_lvalue_const(),
                                                )
                                                .as_pointer()
                                                .bind_lvalue_const(),
                                                (kGlyfTableTag_0.with(|v| v.as_pointer()))
                                                    .clone()
                                                    .bind_lvalue_const(),
                                            ) {
                                                PrefixIncrement::prefix_increment(
                                                    __it.as_pointer().bind_lvalue(),
                                                );
                                            }
                                            MoveConstructible::move_constructor(
                                                (__tmp_12.as_pointer()),
                                                __it.as_pointer().bind_rvalue(),
                                            );
                                        }))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_lvalue_const()
                            )
                        ))
                        .bind_parameter_object(),
                        (kLocaTableTag_2.with(|v| v.as_pointer())).bind_lvalue_const(),
                    ));
                }
            };
        }
        MoveConstructible::move_constructor(
            (__return.clone()),
            (output_order.as_pointer()).bind_rvalue(),
        );
        return;
    }
}
pub fn ReadTrueTypeFont_33(
    mut file: Ptr<woff2_Buffer>,
    mut data: Ptr<u8>,
    mut len: usize,
    mut font: Ptr<woff2_Font>,
) -> bool {
    if (!({
        woff2_Buffer::ReadU16(
            LvalueRef::bind((file).clone()),
            (field_ptr!(font, num_tables)),
        )
    })) || (!({ woff2_Buffer::Skip(LvalueRef::bind((file).clone()), 6_usize) }))
    {
        return false;
    }
    let intervals: Value<Map<u32, (Value<u32>, Value<u32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_intervals = std::mem::DropGuard::new(intervals.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        let mut i: u16 = 0_u16;
        'loop_: while ({ (i as i32) } < { (font.with(|__s| __s.num_tables) as i32) }) {
            'for_body: {
                object!(table, woff2_Font_Table::constructor_1());
                (*table.borrow_mut()).flag_byte = 0_u8;
                (*table.borrow_mut()).reuse_of = Ptr::<woff2_Font_Table>::null();
                if (((!({
                    woff2_Buffer::ReadU32(
                        LvalueRef::bind((file).clone()),
                        (field_ptr!(table.as_pointer(), tag)),
                    )
                })) || (!({
                    woff2_Buffer::ReadU32(
                        LvalueRef::bind((file).clone()),
                        (field_ptr!(table.as_pointer(), checksum)),
                    )
                }))) || (!({
                    woff2_Buffer::ReadU32(
                        LvalueRef::bind((file).clone()),
                        (field_ptr!(table.as_pointer(), offset)),
                    )
                }))) || (!({
                    woff2_Buffer::ReadU32(
                        LvalueRef::bind((file).clone()),
                        (field_ptr!(table.as_pointer(), length)),
                    )
                })) {
                    return false;
                }
                if ((({ (*table.borrow()).offset } & 3_u32) != 0_u32)
                    || (({ (*table.borrow()).length } as usize) > len))
                    || ((len).wrapping_sub(({ (*table.borrow()).length } as usize))
                        < ({ (*table.borrow()).offset } as usize))
                {
                    return false;
                }
                match (field_ptr!(table.as_pointer(), offset),) {
                    (__tmp_15,) => ({ (*intervals.borrow_mut()).subscript((__tmp_15), || 0_u32) }),
                }
                .write({ (*table.borrow()).length });
                (*table.borrow_mut()).data = data.offset(({ (*table.borrow()).offset }) as isize);
                if {
                    temporary!(__tmp_16: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_17: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    NotEqualComparable::is_not_equal(
                        (temporary!(
                            __tmp_16,
                            (__tmp_16.as_pointer()).write((field_ptr!(font, tables)).with(
                                |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                                    __m.find(&(field_ptr!(table.as_pointer(), tag)))
                                }
                            ))
                        ))
                        .bind_lvalue_const(),
                        (temporary!(
                            __tmp_17,
                            (__tmp_17.as_pointer()).write((field_ptr!(font, tables)).with(
                                |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end()
                            ))
                        ))
                        .bind_lvalue_const(),
                    )
                } {
                    return false;
                }
                assign!(
                    *match (field_ptr!(table.as_pointer(), tag),) {
                        (__tmp_18,) => {
                            field!(font, tables).with_mut(
                                |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                                    __v.subscript((__tmp_18), || {
                                        <woff2_Font_Table>::default_constructed()
                                    })
                                },
                            )
                        }
                    } = table
                );
            }
            i.prefix_inc();
        }
    }
    let mut last_offset: u32 = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul((font.with(|__s| __s.num_tables) as u64))))
        as u32);
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<u32>, Value<u32>)>),
            |__begin1| (__begin1.clone()).write(
                (intervals.as_pointer())
                    .with(|__m: &Map<u32, (Value<u32>, Value<u32>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<u32>, Value<u32>)>),
            |__end1| (__end1.clone()).write(
                (intervals.as_pointer()).with(|__m: &Map<u32, (Value<u32>, Value<u32>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<u32>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            if ({ (*(*i.upgrade().deref()).0.borrow()) } < { last_offset })
                || ({
                    (*(*i.upgrade().deref()).0.borrow())
                        .wrapping_add((*(*i.upgrade().deref()).1.borrow()))
                } < { (*(*i.upgrade().deref()).0.borrow()) })
            {
                return false;
            }
            last_offset = (*(*i.upgrade().deref()).0.borrow())
                .wrapping_add((*(*i.upgrade().deref()).1.borrow()));
        }
    }
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if (!((head_table).is_null())) && (head_table.with(|__s| __s.length) < 52_u32) {
        return false;
    }
    return true;
}
pub fn ReadCollectionFont_34(
    mut file: Ptr<woff2_Buffer>,
    mut data: Ptr<u8>,
    mut len: usize,
    mut font: Ptr<woff2_Font>,
    mut all_tables: Ptr<Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>>,
) -> bool {
    if !({ woff2_Buffer::ReadU32(LvalueRef::bind((file).clone()), (field_ptr!(font, flavor))) }) {
        return false;
    }
    if !({ ReadTrueTypeFont_33((file).clone(), (data).clone(), len, (font).clone()) }) {
        return false;
    }
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin1| (__begin1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end1| (__end1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            let table: Ptr<woff2_Font_Table> = (*entry.upgrade().deref()).1.as_pointer();
            if {
                temporary!(__tmp_19: Value<BidirectionalIterator<(Value<u32>, Value<Ptr< woff2_Font_Table >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_20: Value<BidirectionalIterator<(Value<u32>, Value<Ptr< woff2_Font_Table >>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Cpp17EqualityComparable::is_equal(
                    (temporary!(
                        __tmp_19,
                        (__tmp_19.as_pointer()).write((all_tables).with(
                            |__m: &Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>| {
                                __m.find(&(field_ptr!(table, offset)))
                            }
                        ))
                    ))
                    .bind_lvalue_const(),
                    (temporary!(
                        __tmp_20,
                        (__tmp_20.as_pointer()).write((all_tables).with(
                            |__m: &Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>| __m.end()
                        ))
                    ))
                    .bind_lvalue_const(),
                )
            } {
                let __rhs = ({
                    woff2_Font::FindTable_2(
                        LvalueRef::bind((font).clone()),
                        table.with(|__s| __s.tag),
                    )
                });
                match (field_ptr!(table, offset),) {
                    (__tmp_21,) => all_tables.with_mut(
                        |__v: &mut Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>| {
                            __v.subscript((__tmp_21), || Ptr::<woff2_Font_Table>::null())
                        },
                    ),
                }
                .write(__rhs);
            } else {
                let __rhs = (match (field_ptr!(table, offset),) {
                    (__tmp_22,) => all_tables.with_mut(
                        |__v: &mut Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>| {
                            __v.subscript((__tmp_22), || Ptr::<woff2_Font_Table>::null())
                        },
                    ),
                }
                .read());
                field!(table, reuse_of).write(__rhs);
                if ({ table.with(|__s| __s.tag) } != {
                    table.with(|__s| __s.reuse_of.clone()).with(|__s| __s.tag)
                }) {
                    return false;
                }
            }
        }
    }
    return true;
}
pub fn ReadTrueTypeCollection_35(
    mut file: Ptr<woff2_Buffer>,
    mut data: Ptr<u8>,
    mut len: usize,
    mut font_collection: Ptr<woff2_FontCollection>,
) -> bool {
    let num_fonts: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (!({
        woff2_Buffer::ReadU32(
            LvalueRef::bind((file).clone()),
            (field_ptr!(font_collection, header_version)),
        )
    })) || (!({
        woff2_Buffer::ReadU32(LvalueRef::bind((file).clone()), (num_fonts.as_pointer()))
    })) {
        return false;
    }
    object!(offsets, (CxxVector<u32>), |offsets| {
        DefaultConstructible::default_constructor((offsets.clone()))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < ((*num_fonts.borrow()) as usize)) {
            'for_body: {
                let offset: Value<u32> = Rc::new(RefCell::new(0_u32));
                if !({
                    woff2_Buffer::ReadU32(LvalueRef::bind((file).clone()), (offset.as_pointer()))
                }) {
                    return false;
                }
                CxxVector::push_back(
                    (offsets.as_pointer()).bind_lvalue(),
                    (offset.as_pointer()).bind_lvalue_const(),
                );
            }
            i.postfix_inc();
        }
    }
    CxxVector::resize(
        (field_ptr!(font_collection, fonts)).bind_lvalue(),
        (CxxVector::size((offsets.as_pointer()).bind_lvalue_const())),
    );
    object!(font_it, (RandomAccessIterator<woff2_Font>), |font_it| {
        (font_it.clone()).write(CxxVector::begin(
            (field_ptr!(font_collection, fonts)).bind_lvalue(),
        ))
    });
    let all_tables: Value<Map<u32, (Value<u32>, Value<Ptr<woff2_Font_Table>>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_all_tables = std::mem::DropGuard::new(all_tables.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        object!(__begin1, (RandomAccessIterator<u32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin((offsets.as_pointer()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((offsets.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut offset: u32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            if !({ woff2_Buffer::set_offset(LvalueRef::bind((file).clone()), (offset as usize)) }) {
                return false;
            }
            let font: Ptr<woff2_Font> = {
                temporary!(__tmp_23: Value<RandomAccessIterator<woff2_Font> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Indirection::indirection(
                    (temporary!(
                        __tmp_23,
                        PostfixIncrement::postfix_increment(
                            (__tmp_23.as_pointer()),
                            (font_it.as_pointer()).bind_lvalue()
                        )
                    ))
                    .bind_lvalue_const(),
                )
                .as_pointer()
            };
            if !({
                ReadCollectionFont_34(
                    (file).clone(),
                    (data).clone(),
                    len,
                    (font).clone(),
                    (all_tables.as_pointer()),
                )
            }) {
                return false;
            }
        }
    }
    return true;
}
pub fn ReadFont_36(mut data: Ptr<u8>, mut len: usize, mut font: Ptr<woff2_Font>) -> bool {
    object!(file, woff2_Buffer::constructor_1((data).clone(), len));
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(font, flavor)),
        )
    }) {
        return false;
    }
    if ({ font.with(|__s| __s.flavor) } == { kTtcFontFlavor_22.with(|rc| *rc.borrow()) }) {
        return false;
    }
    return ({ ReadTrueTypeFont_33((file.as_pointer()), data, len, font) });
}
pub fn ReadFontCollection_37(
    mut data: Ptr<u8>,
    mut len: usize,
    mut font_collection: Ptr<woff2_FontCollection>,
) -> bool {
    object!(file, woff2_Buffer::constructor_1((data).clone(), len));
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (field_ptr!(font_collection, flavor)),
        )
    }) {
        return false;
    }
    if ({ font_collection.with(|__s| __s.flavor) } != { kTtcFontFlavor_22.with(|rc| *rc.borrow()) })
    {
        CxxVector::resize(
            (field_ptr!(font_collection, fonts)).bind_lvalue(),
            (1_usize),
        );
        let font: Ptr<woff2_Font> = CxxVector::element(
            (field_ptr!(font_collection, fonts)).bind_lvalue(),
            (0_usize),
        );
        field!(font, flavor).write(font_collection.with(|__s| __s.flavor));
        return ({ ReadTrueTypeFont_33((file.as_pointer()), data, len, (font).clone()) });
    }
    return ({ ReadTrueTypeCollection_35((file.as_pointer()), data, len, font_collection) });
}
pub fn FontFileSize_38(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = font.as_pointer();
    let mut max_offset: usize = (((12_u64 as u64)
        .wrapping_add((16_u64 as u64).wrapping_mul((font.with(|__s| __s.num_tables) as u64))))
        as usize);
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin1| (__begin1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end1| (__end1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            let table: Ptr<woff2_Font_Table> = (*i.upgrade().deref()).1.as_pointer();
            let mut padding_size: usize =
                ((((4_u32).wrapping_sub((table.with(|__s| __s.length) & 3_u32))) & 3_u32) as usize);
            let mut end_offset: usize = ((padding_size)
                .wrapping_add((table.with(|__s| __s.offset) as usize)))
            .wrapping_add((table.with(|__s| __s.length) as usize));
            {
                temporary!(__tmp_24: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_25: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                max_offset = (({
                    temporary!(__tmp_24 = Rc::new(RefCell::new((max_offset as u64))));
                    temporary!(__tmp_25 = Rc::new(RefCell::new((end_offset as u64))));
                    (if LessThanComparable::is_less(
                        (__tmp_24.as_pointer()).clone().bind_lvalue_const(),
                        (__tmp_25.as_pointer()).clone().bind_lvalue_const(),
                    ) {
                        (__tmp_25.as_pointer())
                    } else {
                        (__tmp_24.as_pointer())
                    }
                    .read())
                }) as usize)
            };
        }
    }
    return max_offset;
}
pub fn FontCollectionFileSize_39(font_collection: LvalueRef<Const<woff2_FontCollection>>) -> usize {
    let font_collection = font_collection.as_pointer();
    let mut max_offset: usize = 0_usize;
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin_const(
                (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end_const(
                (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                temporary!(__tmp_27: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_28: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                max_offset = (({
                    temporary!(__tmp_28 = Rc::new(RefCell::new((max_offset as u64))));
                    (match (temporary!(
                        __tmp_27 = Rc::new(RefCell::new(
                            (({ FontFileSize_38(LvalueRef::bind((font).clone()),) }) as u64)
                        ))
                    ),)
                    {
                        (__tmp_26,) => {
                            if LessThanComparable::is_less(
                                (__tmp_28.as_pointer()).clone().bind_lvalue_const(),
                                ((__tmp_26).clone()).clone().bind_lvalue_const(),
                            ) {
                                ((__tmp_26).clone())
                            } else {
                                (__tmp_28.as_pointer())
                            }
                        }
                    }
                    .read())
                }) as usize)
            };
        }
    }
    return max_offset;
}
pub fn WriteFont_40(
    font: LvalueRef<Const<woff2_Font>>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    let font = font.as_pointer();
    let offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    return ({
        WriteFont_41(
            LvalueRef::bind((font).clone()),
            (offset.as_pointer()),
            dst,
            dst_size,
        )
    });
}
pub fn WriteTableRecord_42(
    mut table: Ptr<woff2_Font_Table>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    if ({ dst_size } < { (offset.read()).wrapping_add(kSfntEntrySize_24.with(|rc| *rc.borrow())) })
    {
        return false;
    }
    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
        table = table.with(|__s| __s.reuse_of.clone());
    }
    ({ StoreU32_30(table.with(|__s| __s.tag), (offset).clone(), (dst).clone()) });
    ({
        StoreU32_30(
            table.with(|__s| __s.checksum),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        StoreU32_30(
            table.with(|__s| __s.offset),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        StoreU32_30(
            table.with(|__s| __s.length),
            (offset).clone(),
            (dst).clone(),
        )
    });
    return true;
}
pub fn WriteTable_43(
    table: LvalueRef<Const<woff2_Font_Table>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    let table = table.as_pointer();
    if !({ WriteTableRecord_42((table).clone(), (offset).clone(), (dst).clone(), dst_size) }) {
        return false;
    }
    if !({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
        if ({ (table.with(|__s| __s.offset)).wrapping_add(table.with(|__s| __s.length)) } < {
            table.with(|__s| __s.offset)
        }) || ({ dst_size } < {
            (((table.with(|__s| __s.offset)).wrapping_add(table.with(|__s| __s.length))) as usize)
        }) {
            return false;
        }
        {
            let mut __tmp_29 = { (dst.offset((table.with(|__s| __s.offset)) as isize)).to_any() };
            (__tmp_29).memcpy(
                &((table.with(|__s| __s.data.clone())).to_any()),
                (table.with(|__s| __s.length) as usize),
            );
            ((__tmp_29).clone())
        };
        let mut padding_size: usize =
            ((((4_u32).wrapping_sub((table.with(|__s| __s.length) & 3_u32))) & 3_u32) as usize);
        if ({
            (((table.with(|__s| __s.offset)).wrapping_add(table.with(|__s| __s.length))) as usize)
                .wrapping_add(padding_size)
        } < { padding_size })
            || ({ dst_size } < {
                (((table.with(|__s| __s.offset)).wrapping_add(table.with(|__s| __s.length)))
                    as usize)
                    .wrapping_add(padding_size)
            })
        {
            return false;
        }
        {
            let mut __tmp_30 = {
                (dst.offset((table.with(|__s| __s.offset)) as isize)
                    .offset((table.with(|__s| __s.length)) as isize))
                .to_any()
            };
            (__tmp_30).memset((0) as u8, (padding_size));
            ((__tmp_30).clone())
        };
    }
    return true;
}
pub fn WriteFont_41(
    font: LvalueRef<Const<woff2_Font>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    let font = font.as_pointer();
    if ({ (dst_size as u64) } < {
        (12_u64 as u64)
            .wrapping_add((16_u64 as u64).wrapping_mul((font.with(|__s| __s.num_tables) as u64)))
    }) {
        return false;
    }
    ({ StoreU32_30(font.with(|__s| __s.flavor), (offset).clone(), (dst).clone()) });
    ({
        Store16_31(
            (font.with(|__s| __s.num_tables) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
    let mut max_pow2: u16 = (if (font.with(|__s| __s.num_tables) != 0) {
        ({ Log2Floor_25((font.with(|__s| __s.num_tables) as u32)) })
    } else {
        0
    } as u16);
    let mut search_range: u16 = (if (max_pow2 != 0) {
        (1 << ((max_pow2 as i32) + 4))
    } else {
        0
    } as u16);
    let mut range_shift: u16 =
        (({ ((font.with(|__s| __s.num_tables) as i32) << 4) } - { (search_range as i32) }) as u16);
    ({ Store16_31((search_range as i32), (offset).clone(), (dst).clone()) });
    ({ Store16_31((max_pow2 as i32), (offset).clone(), (dst).clone()) });
    ({ Store16_31((range_shift as i32), (offset).clone(), (dst).clone()) });
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin1| (__begin1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end1| (__end1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            if !({
                WriteTable_43(
                    LvalueRef::bind({ (*i.upgrade().deref()).1.as_pointer() }),
                    (offset).clone(),
                    (dst).clone(),
                    dst_size,
                )
            }) {
                return false;
            }
        }
    }
    return true;
}
pub fn WriteFontCollection_44(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    let font_collection = font_collection.as_pointer();
    let offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    if ({ font_collection.with(|__s| __s.flavor) } != { kTtcFontFlavor_22.with(|rc| *rc.borrow()) })
    {
        return ({
            WriteFont_41(
                LvalueRef::bind(CxxVector::element_const(
                    (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                    (0_usize),
                )),
                (offset.as_pointer()),
                dst,
                dst_size,
            )
        });
    }
    ({
        StoreU32_30(
            kTtcFontFlavor_22.with(|rc| *rc.borrow()),
            (offset.as_pointer()),
            (dst).clone(),
        )
    });
    ({
        StoreU32_30(
            font_collection.with(|__s| __s.header_version),
            (offset.as_pointer()),
            (dst).clone(),
        )
    });
    ({
        StoreU32_30(
            ((CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const())) as u32),
            (offset.as_pointer()),
            (dst).clone(),
        )
    });
    let offset_table: Value<usize> = Rc::new(RefCell::new((*offset.borrow())));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const())
        }) {
            'for_body: {
                ({ StoreU32_30(0_u32, (offset.as_pointer()), (dst).clone()) });
            }
            i.postfix_inc();
        }
    }
    if (font_collection.with(|__s| __s.header_version) == 131072_u32) {
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (dst).clone()) });
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (dst).clone()) });
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (dst).clone()) });
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const())
        }) {
            'for_body: {
                let font: Ptr<woff2_Font> = CxxVector::element_const(
                    (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                    (i),
                );
                ({
                    StoreU32_30(
                        { ((*offset.borrow()) as u32) },
                        (offset_table.as_pointer()),
                        (dst).clone(),
                    )
                });
                if !({
                    WriteFont_41(
                        LvalueRef::bind((font).clone()),
                        (offset.as_pointer()),
                        (dst).clone(),
                        dst_size,
                    )
                }) {
                    return false;
                }
            }
            i.postfix_inc();
        }
    }
    return true;
}
pub fn NumGlyphs_45(font: LvalueRef<Const<woff2_Font>>) -> i32 {
    let font = font.as_pointer();
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    if (((head_table).is_null()) || ((loca_table).is_null()))
        || (head_table.with(|__s| __s.length) < 52_u32)
    {
        return 0;
    }
    let mut index_fmt: i32 = ({ IndexFormat_46(LvalueRef::bind((font).clone())) });
    let mut loca_record_size: i32 = (if (index_fmt == 0) { 2 } else { 4 });
    if ({ loca_table.with(|__s| __s.length) } < { (loca_record_size as u32) }) {
        return 0;
    }
    return ((((loca_table.with(|__s| __s.length)).wrapping_div((loca_record_size as u32)))
        .wrapping_sub(1_u32)) as i32);
}
pub fn IndexFormat_46(font: LvalueRef<Const<woff2_Font>>) -> i32 {
    let font = font.as_pointer();
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if (head_table).is_null() {
        return 0;
    }
    return ((elem!(head_table.with(|__s| __s.data.clone()), 51).read()) as i32);
}
impl woff2_Font_Table {
    pub fn IsReused(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return !((this.with(|__s| __s.reuse_of.clone())).is_null());
    }
}
pub fn GetGlyphData_47(
    font: LvalueRef<Const<woff2_Font>>,
    mut glyph_index: i32,
    mut glyph_data: Ptr<Ptr<u8>>,
    mut glyph_size: Ptr<usize>,
) -> bool {
    let font = font.as_pointer();
    if (glyph_index < 0) {
        return false;
    }
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    let mut glyf_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_3(
            LvalueRef::bind((font).clone()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    if ((((head_table).is_null()) || ((loca_table).is_null())) || ((glyf_table).is_null()))
        || (head_table.with(|__s| __s.length) < 52_u32)
    {
        return false;
    }
    let mut index_fmt: i32 = ({ IndexFormat_46(LvalueRef::bind((font).clone())) });
    object!(
        loca_buf,
        woff2_Buffer::constructor_1(
            loca_table.with(|__s| __s.data.clone()),
            (loca_table.with(|__s| __s.length) as usize)
        )
    );
    if (index_fmt == 0) {
        let offset1: Value<u16> = Rc::new(RefCell::new(0_u16));
        let offset2: Value<u16> = Rc::new(RefCell::new(0_u16));
        if ((((!({
            woff2_Buffer::Skip(
                LvalueRef::bind(loca_buf.as_pointer()),
                ((2 * glyph_index) as usize),
            )
        })) || (!({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(loca_buf.as_pointer()),
                (offset1.as_pointer()),
            )
        }))) || (!({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(loca_buf.as_pointer()),
                (offset2.as_pointer()),
            )
        }))) || (((*offset2.borrow()) as i32) < ((*offset1.borrow()) as i32)))
            || ({ ((2 * ((*offset2.borrow()) as i32)) as u32) } > {
                glyf_table.with(|__s| __s.length)
            })
        {
            return false;
        }
        glyph_data.write({
            glyf_table
                .with(|__s| __s.data.clone())
                .offset((2 * ((*offset1.borrow()) as i32)) as isize)
        });
        glyph_size.write({
            ((2 * (((*offset2.borrow()) as i32) - ((*offset1.borrow()) as i32))) as usize)
        });
    } else {
        let offset1: Value<u32> = Rc::new(RefCell::new(0_u32));
        let offset2: Value<u32> = Rc::new(RefCell::new(0_u32));
        if ((((!({
            woff2_Buffer::Skip(
                LvalueRef::bind(loca_buf.as_pointer()),
                ((4 * glyph_index) as usize),
            )
        })) || (!({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(loca_buf.as_pointer()),
                (offset1.as_pointer()),
            )
        }))) || (!({
            woff2_Buffer::ReadU32(
                LvalueRef::bind(loca_buf.as_pointer()),
                (offset2.as_pointer()),
            )
        }))) || ((*offset2.borrow()) < (*offset1.borrow())))
            || ({ (*offset2.borrow()) } > { glyf_table.with(|__s| __s.length) })
        {
            return false;
        }
        glyph_data.write({
            glyf_table
                .with(|__s| __s.data.clone())
                .offset((*offset1.borrow()) as isize)
        });
        glyph_size.write({ (((*offset2.borrow()).wrapping_sub((*offset1.borrow()))) as usize) });
    }
    return true;
}
pub fn RemoveDigitalSignature_48(mut font: Ptr<woff2_Font>) -> bool {
    object!(
        it,
        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
        |it| (it.clone()).write((field_ptr!(font, tables)).with(
            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                __m.find(&(kDsigTableTag_3.with(|v| v.as_pointer())))
            }
        ))
    );
    if {
        temporary!(__tmp_31: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            (temporary!(
                __tmp_31,
                (__tmp_31.as_pointer()).write(
                    (field_ptr!(font, tables))
                        .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
                )
            ))
            .bind_lvalue_const(),
        )
    } {
        {
            temporary!(__tmp_32: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                (__v.as_pointer()).write(
                    (temporary!(
                        __tmp_32,
                        CopyConstructible::copy_constructor(
                            (__tmp_32.as_pointer()),
                            (it.as_pointer()).bind_lvalue_const()
                        )
                    ))
                    .bind_parameter_object()
                    .as_pointer()
                    .with(|__it| Map::erase((field_ptr!(font, tables)), __it)),
                );
            }
        };
        field!(font, num_tables).write({ ((((*font.upgrade().deref()).tables).len()) as u16) });
    }
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct woff2_Glyph_Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    pub on_curve: bool,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(72)]
pub struct woff2_Glyph {
    #[offset(0)]
    pub x_min: i16,
    #[offset(2)]
    pub x_max: i16,
    #[offset(4)]
    pub y_min: i16,
    #[offset(6)]
    pub y_max: i16,
    #[offset(8)]
    pub instructions_size: u16,
    #[offset(16)]
    #[byte_size(8)]
    pub instructions_data: Ptr<u8>,
    #[offset(24)]
    pub overlap_simple_flag_set: bool,
    #[offset(32)]
    #[byte_size(24)]
    pub contours: CxxVector<CxxVector<woff2_Glyph_Point>>,
    #[offset(56)]
    #[byte_size(8)]
    pub composite_data: Ptr<u8>,
    #[offset(64)]
    pub composite_data_size: u32,
    #[offset(68)]
    pub have_instructions: bool,
}
impl woff2_Glyph {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x_min).write(0_i16);
        field!(this, x_max).write(0_i16);
        field!(this, y_min).write(0_i16);
        field!(this, y_max).write(0_i16);
        field!(this, instructions_size).write(0_u16);
        field!(this, instructions_data).write(Ptr::<u8>::null());
        field!(this, overlap_simple_flag_set).write(false);
        DefaultConstructible::default_constructor((field_ptr!(this, contours)));
        field!(this, composite_data).write(Ptr::<u8>::null());
        field!(this, composite_data_size).write(0_u32);
        field!(this, have_instructions).write(false);
    }
}
thread_local!(
    pub static kFLAG_ONCURVE_49: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static kFLAG_XSHORT_50: Value<i32> = Rc::new(RefCell::new((1 << 1)));
);
thread_local!(
    pub static kFLAG_YSHORT_51: Value<i32> = Rc::new(RefCell::new((1 << 2)));
);
thread_local!(
    pub static kFLAG_REPEAT_52: Value<i32> = Rc::new(RefCell::new((1 << 3)));
);
thread_local!(
    pub static kFLAG_XREPEATSIGN_53: Value<i32> = Rc::new(RefCell::new((1 << 4)));
);
thread_local!(
    pub static kFLAG_YREPEATSIGN_54: Value<i32> = Rc::new(RefCell::new((1 << 5)));
);
thread_local!(
    pub static kFLAG_OVERLAP_SIMPLE_55: Value<i32> = Rc::new(RefCell::new((1 << 6)));
);
thread_local!(
    pub static kFLAG_ARG_1_AND_2_ARE_WORDS_56: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
thread_local!(
    pub static kFLAG_WE_HAVE_A_SCALE_57: Value<i32> = Rc::new(RefCell::new((1 << 3)));
);
thread_local!(
    pub static kFLAG_MORE_COMPONENTS_58: Value<i32> = Rc::new(RefCell::new((1 << 5)));
);
thread_local!(
    pub static kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59: Value<i32> = Rc::new(RefCell::new((1 << 6)));
);
thread_local!(
    pub static kFLAG_WE_HAVE_A_TWO_BY_TWO_60: Value<i32> = Rc::new(RefCell::new((1 << 7)));
);
thread_local!(
    pub static kFLAG_WE_HAVE_INSTRUCTIONS_61: Value<i32> = Rc::new(RefCell::new((1 << 8)));
);
pub fn ReadCompositeGlyphData_62(
    mut buffer: Ptr<woff2_Buffer>,
    mut glyph: Ptr<woff2_Glyph>,
) -> bool {
    field!(glyph, have_instructions).write(false);
    let __rhs = ({ woff2_Buffer::buffer(LvalueRef::bind((buffer).clone())) })
        .offset(({ woff2_Buffer::offset(LvalueRef::bind((buffer).clone())) }) as isize);
    field!(glyph, composite_data).write(__rhs);
    let mut start_offset: usize = ({ woff2_Buffer::offset(LvalueRef::bind((buffer).clone())) });
    let flags: Value<u16> = Rc::new(RefCell::new(
        (kFLAG_MORE_COMPONENTS_58.with(|rc| *rc.borrow()) as u16),
    ));
    'loop_: while ((((*flags.borrow()) as i32) & kFLAG_MORE_COMPONENTS_58.with(|rc| *rc.borrow()))
        != 0)
    {
        if !({ woff2_Buffer::ReadU16(LvalueRef::bind((buffer).clone()), (flags.as_pointer())) }) {
            return false;
        }
        field!(glyph, have_instructions).write({
            ((glyph.with(|__s| __s.have_instructions) as i32)
                | (((((*flags.borrow()) as i32)
                    & kFLAG_WE_HAVE_INSTRUCTIONS_61.with(|rc| *rc.borrow()))
                    != 0) as i32))
                != 0
        });
        let mut arg_size: usize = 2_usize;
        if ((((*flags.borrow()) as i32) & kFLAG_ARG_1_AND_2_ARE_WORDS_56.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(4_usize) };
        } else {
            arg_size = { (arg_size).wrapping_add(2_usize) };
        }
        if ((((*flags.borrow()) as i32) & kFLAG_WE_HAVE_A_SCALE_57.with(|rc| *rc.borrow())) != 0) {
            arg_size = { (arg_size).wrapping_add(2_usize) };
        } else if ((((*flags.borrow()) as i32)
            & kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(4_usize) };
        } else if ((((*flags.borrow()) as i32)
            & kFLAG_WE_HAVE_A_TWO_BY_TWO_60.with(|rc| *rc.borrow()))
            != 0)
        {
            arg_size = { (arg_size).wrapping_add(8_usize) };
        }
        if !({ woff2_Buffer::Skip(LvalueRef::bind((buffer).clone()), arg_size) }) {
            return false;
        }
    }
    if ({
        ({ woff2_Buffer::offset(LvalueRef::bind((buffer).clone())) }).wrapping_sub(start_offset)
    } > { ((<u32>::MAX) as usize) })
    {
        return false;
    }
    let __rhs = ((({ woff2_Buffer::offset(LvalueRef::bind((buffer).clone())) })
        .wrapping_sub(start_offset)) as u32);
    field!(glyph, composite_data_size).write(__rhs);
    return true;
}
pub fn ReadGlyph_63(mut data: Ptr<u8>, mut len: usize, mut glyph: Ptr<woff2_Glyph>) -> bool {
    object!(buffer, woff2_Buffer::constructor_1((data).clone(), len));
    let num_contours: Value<i16> = Rc::new(RefCell::new(0_i16));
    if !({
        woff2_Buffer::ReadS16(
            LvalueRef::bind(buffer.as_pointer()),
            (num_contours.as_pointer()),
        )
    }) {
        return false;
    }
    if (((!({
        woff2_Buffer::ReadS16(
            LvalueRef::bind(buffer.as_pointer()),
            (field_ptr!(glyph, x_min)),
        )
    })) || (!({
        woff2_Buffer::ReadS16(
            LvalueRef::bind(buffer.as_pointer()),
            (field_ptr!(glyph, y_min)),
        )
    }))) || (!({
        woff2_Buffer::ReadS16(
            LvalueRef::bind(buffer.as_pointer()),
            (field_ptr!(glyph, x_max)),
        )
    }))) || (!({
        woff2_Buffer::ReadS16(
            LvalueRef::bind(buffer.as_pointer()),
            (field_ptr!(glyph, y_max)),
        )
    })) {
        return false;
    }
    if (((*num_contours.borrow()) as i32) == 0) {
        return true;
    }
    if (((*num_contours.borrow()) as i32) > 0) {
        CxxVector::resize(
            (field_ptr!(glyph, contours)).bind_lvalue(),
            ({ ((*num_contours.borrow()) as usize) }),
        );
        let mut last_point_index: u16 = 0_u16;
        {
            let mut i: i32 = 0;
            'loop_: while (i < ((*num_contours.borrow()) as i32)) {
                'for_body: {
                    let point_index: Value<u16> = Rc::new(RefCell::new(0_u16));
                    if !({
                        woff2_Buffer::ReadU16(
                            LvalueRef::bind(buffer.as_pointer()),
                            (point_index.as_pointer()),
                        )
                    }) {
                        return false;
                    }
                    let mut num_points: u16 =
                        (((((*point_index.borrow()) as i32) - (last_point_index as i32))
                            + (if (i == 0) { 1 } else { 0 })) as u16);
                    CxxVector::resize(
                        (CxxVector::element(
                            (field_ptr!(glyph, contours)).bind_lvalue(),
                            (i as usize),
                        ))
                        .bind_lvalue(),
                        (num_points as usize),
                    );
                    last_point_index = (*point_index.borrow());
                }
                i.prefix_inc();
            }
        }
        if !({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(buffer.as_pointer()),
                (field_ptr!(glyph, instructions_size)),
            )
        }) {
            return false;
        }
        let __rhs =
            data.offset(({ woff2_Buffer::offset(LvalueRef::bind(buffer.as_pointer())) }) as isize);
        field!(glyph, instructions_data).write(__rhs);
        if !({
            woff2_Buffer::Skip(
                LvalueRef::bind(buffer.as_pointer()),
                (glyph.with(|__s| __s.instructions_size) as usize),
            )
        }) {
            return false;
        }
        object!(flags, (CxxVector<CxxVector<u8>>), |flags| {
            Constructor::constructor(
                (flags.clone()),
                (({ ((*num_contours.borrow()) as usize) }),),
            )
        });
        {
            let flag: Value<u8> = Rc::new(RefCell::new(0_u8));
            let flag_repeat: Value<u8> = Rc::new(RefCell::new(0_u8));
            {
                let mut i: i32 = 0;
                'loop_: while (i < ((*num_contours.borrow()) as i32)) {
                    'for_body: {
                        CxxVector::resize(
                            (CxxVector::element((flags.as_pointer()).bind_lvalue(), (i as usize)))
                                .bind_lvalue(),
                            (CxxVector::size(
                                (CxxVector::element(
                                    (field_ptr!(glyph, contours)).bind_lvalue(),
                                    (i as usize),
                                ))
                                .bind_lvalue_const(),
                            )),
                        );
                        {
                            let mut j: usize = 0_usize;
                            'loop_: while ({ j } < {
                                CxxVector::size(
                                    (CxxVector::element(
                                        (field_ptr!(glyph, contours)).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue_const(),
                                )
                            }) {
                                'for_body: {
                                    if (((*flag_repeat.borrow()) as i32) == 0) {
                                        if !({
                                            woff2_Buffer::ReadU8(
                                                LvalueRef::bind(buffer.as_pointer()),
                                                (flag.as_pointer()),
                                            )
                                        }) {
                                            return false;
                                        }
                                        if ((((*flag.borrow()) as i32)
                                            & kFLAG_REPEAT_52.with(|rc| *rc.borrow()))
                                            != 0)
                                        {
                                            if !({
                                                woff2_Buffer::ReadU8(
                                                    LvalueRef::bind(buffer.as_pointer()),
                                                    (flag_repeat.as_pointer()),
                                                )
                                            }) {
                                                return false;
                                            }
                                        }
                                    } else {
                                        (*flag_repeat.borrow_mut()).postfix_dec();
                                    }
                                    let __rhs = (*flag.borrow());
                                    CxxVector::element(
                                        (CxxVector::element(
                                            (flags.as_pointer()).bind_lvalue(),
                                            (i as usize),
                                        ))
                                        .bind_lvalue(),
                                        (j),
                                    )
                                    .write(__rhs);
                                    let __rhs = ((((*flag.borrow()) as i32)
                                        & kFLAG_ONCURVE_49.with(|rc| *rc.borrow()))
                                        != 0);
                                    field!(
                                        CxxVector::element(
                                            (CxxVector::element(
                                                (field_ptr!(glyph, contours)).bind_lvalue(),
                                                (i as usize)
                                            ))
                                            .bind_lvalue(),
                                            (j)
                                        ),
                                        on_curve
                                    )
                                    .write(__rhs);
                                }
                                j.prefix_inc();
                            }
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        if (!(CxxVector::empty((flags.as_pointer()).bind_lvalue_const())))
            && (!(CxxVector::empty(
                (CxxVector::element((flags.as_pointer()).bind_lvalue(), (0_usize)))
                    .bind_lvalue_const(),
            )))
        {
            let __rhs = ((((CxxVector::element(
                (CxxVector::element((flags.as_pointer()).bind_lvalue(), (0_usize))).bind_lvalue(),
                (0_usize),
            )
            .read()) as i32)
                & kFLAG_OVERLAP_SIMPLE_55.with(|rc| *rc.borrow()))
                != 0);
            field!(glyph, overlap_simple_flag_set).write(__rhs);
        }
        let mut prev_x: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while (i < ((*num_contours.borrow()) as i32)) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ({ j } < {
                            CxxVector::size(
                                (CxxVector::element(
                                    (field_ptr!(glyph, contours)).bind_lvalue(),
                                    (i as usize),
                                ))
                                .bind_lvalue_const(),
                            )
                        }) {
                            'for_body: {
                                let mut flag: u8 = (CxxVector::element(
                                    (CxxVector::element(
                                        (flags.as_pointer()).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue(),
                                    (j),
                                )
                                .read());
                                if (((flag as i32) & kFLAG_XSHORT_50.with(|rc| *rc.borrow())) != 0)
                                {
                                    let x_delta: Value<u8> = Rc::new(RefCell::new(0_u8));
                                    if !({
                                        woff2_Buffer::ReadU8(
                                            LvalueRef::bind(buffer.as_pointer()),
                                            (x_delta.as_pointer()),
                                        )
                                    }) {
                                        return false;
                                    }
                                    let mut sign: i32 = if (((flag as i32)
                                        & kFLAG_XREPEATSIGN_53.with(|rc| *rc.borrow()))
                                        != 0)
                                    {
                                        1
                                    } else {
                                        -1_i32
                                    };
                                    let __rhs = (prev_x + (sign * ((*x_delta.borrow()) as i32)));
                                    field!(
                                        CxxVector::element(
                                            (CxxVector::element(
                                                (field_ptr!(glyph, contours)).bind_lvalue(),
                                                (i as usize)
                                            ))
                                            .bind_lvalue(),
                                            (j)
                                        ),
                                        x
                                    )
                                    .write(__rhs);
                                } else {
                                    let x_delta: Value<i16> = Rc::new(RefCell::new(0_i16));
                                    if !(((flag as i32)
                                        & kFLAG_XREPEATSIGN_53.with(|rc| *rc.borrow()))
                                        != 0)
                                    {
                                        if !({
                                            woff2_Buffer::ReadS16(
                                                LvalueRef::bind(buffer.as_pointer()),
                                                (x_delta.as_pointer()),
                                            )
                                        }) {
                                            return false;
                                        }
                                    }
                                    let __rhs = (prev_x + ((*x_delta.borrow()) as i32));
                                    field!(
                                        CxxVector::element(
                                            (CxxVector::element(
                                                (field_ptr!(glyph, contours)).bind_lvalue(),
                                                (i as usize)
                                            ))
                                            .bind_lvalue(),
                                            (j)
                                        ),
                                        x
                                    )
                                    .write(__rhs);
                                }
                                prev_x = CxxVector::element(
                                    (CxxVector::element(
                                        (field_ptr!(glyph, contours)).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue(),
                                    (j),
                                )
                                .with(|__s| __s.x);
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
            'loop_: while (i < ((*num_contours.borrow()) as i32)) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ({ j } < {
                            CxxVector::size(
                                (CxxVector::element(
                                    (field_ptr!(glyph, contours)).bind_lvalue(),
                                    (i as usize),
                                ))
                                .bind_lvalue_const(),
                            )
                        }) {
                            'for_body: {
                                let mut flag: u8 = (CxxVector::element(
                                    (CxxVector::element(
                                        (flags.as_pointer()).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue(),
                                    (j),
                                )
                                .read());
                                if (((flag as i32) & kFLAG_YSHORT_51.with(|rc| *rc.borrow())) != 0)
                                {
                                    let y_delta: Value<u8> = Rc::new(RefCell::new(0_u8));
                                    if !({
                                        woff2_Buffer::ReadU8(
                                            LvalueRef::bind(buffer.as_pointer()),
                                            (y_delta.as_pointer()),
                                        )
                                    }) {
                                        return false;
                                    }
                                    let mut sign: i32 = if (((flag as i32)
                                        & kFLAG_YREPEATSIGN_54.with(|rc| *rc.borrow()))
                                        != 0)
                                    {
                                        1
                                    } else {
                                        -1_i32
                                    };
                                    let __rhs = (prev_y + (sign * ((*y_delta.borrow()) as i32)));
                                    field!(
                                        CxxVector::element(
                                            (CxxVector::element(
                                                (field_ptr!(glyph, contours)).bind_lvalue(),
                                                (i as usize)
                                            ))
                                            .bind_lvalue(),
                                            (j)
                                        ),
                                        y
                                    )
                                    .write(__rhs);
                                } else {
                                    let y_delta: Value<i16> = Rc::new(RefCell::new(0_i16));
                                    if !(((flag as i32)
                                        & kFLAG_YREPEATSIGN_54.with(|rc| *rc.borrow()))
                                        != 0)
                                    {
                                        if !({
                                            woff2_Buffer::ReadS16(
                                                LvalueRef::bind(buffer.as_pointer()),
                                                (y_delta.as_pointer()),
                                            )
                                        }) {
                                            return false;
                                        }
                                    }
                                    let __rhs = (prev_y + ((*y_delta.borrow()) as i32));
                                    field!(
                                        CxxVector::element(
                                            (CxxVector::element(
                                                (field_ptr!(glyph, contours)).bind_lvalue(),
                                                (i as usize)
                                            ))
                                            .bind_lvalue(),
                                            (j)
                                        ),
                                        y
                                    )
                                    .write(__rhs);
                                }
                                prev_y = CxxVector::element(
                                    (CxxVector::element(
                                        (field_ptr!(glyph, contours)).bind_lvalue(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue(),
                                    (j),
                                )
                                .with(|__s| __s.y);
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
    } else if (((*num_contours.borrow()) as i32) == -1_i32) {
        if !({ ReadCompositeGlyphData_62((buffer.as_pointer()), (glyph).clone()) }) {
            return false;
        }
        if glyph.with(|__s| __s.have_instructions) {
            if !({
                woff2_Buffer::ReadU16(
                    LvalueRef::bind(buffer.as_pointer()),
                    (field_ptr!(glyph, instructions_size)),
                )
            }) {
                return false;
            }
            let __rhs = data
                .offset(({ woff2_Buffer::offset(LvalueRef::bind(buffer.as_pointer())) }) as isize);
            field!(glyph, instructions_data).write(__rhs);
            if !({
                woff2_Buffer::Skip(
                    LvalueRef::bind(buffer.as_pointer()),
                    (glyph.with(|__s| __s.instructions_size) as usize),
                )
            }) {
                return false;
            }
        } else {
            field!(glyph, instructions_size).write(0_u16);
        }
    } else {
        return false;
    }
    return true;
}
pub fn StoreBbox_64(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
) {
    let glyph = glyph.as_pointer();
    ({
        Store16_31(
            (glyph.with(|__s| __s.x_min) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        Store16_31(
            (glyph.with(|__s| __s.y_min) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        Store16_31(
            (glyph.with(|__s| __s.x_max) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        Store16_31(
            (glyph.with(|__s| __s.y_max) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
}
pub fn StoreInstructions_65(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
) {
    let glyph = glyph.as_pointer();
    ({
        Store16_31(
            (glyph.with(|__s| __s.instructions_size) as i32),
            (offset).clone(),
            (dst).clone(),
        )
    });
    ({
        StoreBytes_32(
            glyph.with(|__s| __s.instructions_data.clone()),
            (glyph.with(|__s| __s.instructions_size) as usize),
            (offset).clone(),
            (dst).clone(),
        )
    });
}
pub fn StoreEndPtsOfContours_66(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
) -> bool {
    let glyph = glyph.as_pointer();
    let mut end_point: i32 = -1_i32;
    {
        object!(
            __begin2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__begin2| (__begin2.clone()).write(CxxVector::begin_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2.clone()).write(CxxVector::end_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let contour: Ptr<CxxVector<woff2_Glyph_Point>> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            end_point = {
                ((end_point as usize)
                    .wrapping_add(CxxVector::size(((contour).clone()).bind_lvalue_const())))
                    as i32
            };
            if ({ CxxVector::size(((contour).clone()).bind_lvalue_const()) } > {
                ((<u16>::MAX) as usize)
            }) || (end_point > ((<u16>::MAX) as i32))
            {
                return false;
            }
            ({ Store16_31(end_point, (offset).clone(), (dst).clone()) });
        }
    }
    return true;
}
pub fn StorePoints_67(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
    mut dst_size: usize,
) -> bool {
    let glyph = glyph.as_pointer();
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
            |__begin2| (__begin2.clone()).write(CxxVector::begin_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2.clone()).write(CxxVector::end_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let contour: Ptr<CxxVector<woff2_Glyph_Point>> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                object!(
                    __begin3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__begin3| (__begin3.clone()).write(CxxVector::begin_const(
                        ((contour).clone()).bind_lvalue_const()
                    ))
                );
                object!(
                    __end3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__end3| (__end3.clone()).write(CxxVector::end_const(
                        ((contour).clone()).bind_lvalue_const()
                    ))
                );
                'loop_: for _ in Iterator::new(
                    (__begin3.as_pointer()).bind_lvalue(),
                    (__end3.as_pointer()).bind_lvalue_const(),
                ) {
                    let point: Ptr<woff2_Glyph_Point> =
                        Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                            .as_pointer();
                    let mut flag: i32 = if point.with(|__s| __s.on_curve) {
                        kFLAG_ONCURVE_49.with(|rc| *rc.borrow())
                    } else {
                        0
                    };
                    if (previous_flag == -1_i32) && (glyph.with(|__s| __s.overlap_simple_flag_set))
                    {
                        flag = (flag | kFLAG_OVERLAP_SIMPLE_55.with(|rc| *rc.borrow()));
                    }
                    let mut dx: i32 = ({ point.with(|__s| __s.x) } - { last_x });
                    let mut dy: i32 = ({ point.with(|__s| __s.y) } - { last_y });
                    if (dx == 0) {
                        flag |= kFLAG_XREPEATSIGN_53.with(|rc| *rc.borrow());
                    } else if (dx > -256_i32) && (dx < 256) {
                        flag |= (kFLAG_XSHORT_50.with(|rc| *rc.borrow())
                            | (if (dx > 0) {
                                kFLAG_XREPEATSIGN_53.with(|rc| *rc.borrow())
                            } else {
                                0
                            }));
                        x_bytes = { (x_bytes).wrapping_add(1_usize) };
                    } else {
                        x_bytes = { (x_bytes).wrapping_add(2_usize) };
                    }
                    if (dy == 0) {
                        flag |= kFLAG_YREPEATSIGN_54.with(|rc| *rc.borrow());
                    } else if (dy > -256_i32) && (dy < 256) {
                        flag |= (kFLAG_YSHORT_51.with(|rc| *rc.borrow())
                            | (if (dy > 0) {
                                kFLAG_YREPEATSIGN_54.with(|rc| *rc.borrow())
                            } else {
                                0
                            }));
                        y_bytes = { (y_bytes).wrapping_add(1_usize) };
                    } else {
                        y_bytes = { (y_bytes).wrapping_add(2_usize) };
                    }
                    if (flag == previous_flag) && (repeat_count != 255) {
                        elem!(dst, (offset.read()).wrapping_sub(1_usize)).write({
                            (((elem!(dst, (offset.read()).wrapping_sub(1_usize)).read()) as i32)
                                | kFLAG_REPEAT_52.with(|rc| *rc.borrow()))
                                as u8
                        });
                        repeat_count.postfix_inc();
                    } else {
                        if (repeat_count != 0) {
                            if ({ (offset.read()) } >= { dst_size }) {
                                return false;
                            }
                            elem!(dst, offset.with_mut(|__v| __v.postfix_inc()))
                                .write((repeat_count as u8));
                        }
                        if ({ (offset.read()) } >= { dst_size }) {
                            return false;
                        }
                        elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((flag as u8));
                        repeat_count = 0;
                    }
                    last_x = point.with(|__s| __s.x);
                    last_y = point.with(|__s| __s.y);
                    previous_flag = flag;
                }
            }
        }
    }
    if (repeat_count != 0) {
        if ({ (offset.read()) } >= { dst_size }) {
            return false;
        }
        elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write((repeat_count as u8));
    }
    if ({ ((offset.read()).wrapping_add(x_bytes)).wrapping_add(y_bytes) } > { dst_size }) {
        return false;
    }
    let x_offset: Value<usize> = Rc::new(RefCell::new((offset.read())));
    let y_offset: Value<usize> = Rc::new(RefCell::new((offset.read()).wrapping_add(x_bytes)));
    last_x = 0;
    last_y = 0;
    {
        object!(
            __begin2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__begin2| (__begin2.clone()).write(CxxVector::begin_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        object!(
            __end2,
            (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
            |__end2| (__end2.clone()).write(CxxVector::end_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const()
            ))
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let contour: Ptr<CxxVector<woff2_Glyph_Point>> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                object!(
                    __begin3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__begin3| (__begin3.clone()).write(CxxVector::begin_const(
                        ((contour).clone()).bind_lvalue_const()
                    ))
                );
                object!(
                    __end3,
                    (RandomAccessIterator<woff2_Glyph_Point>),
                    |__end3| (__end3.clone()).write(CxxVector::end_const(
                        ((contour).clone()).bind_lvalue_const()
                    ))
                );
                'loop_: for _ in Iterator::new(
                    (__begin3.as_pointer()).bind_lvalue(),
                    (__end3.as_pointer()).bind_lvalue_const(),
                ) {
                    let point: Ptr<woff2_Glyph_Point> =
                        Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                            .as_pointer();
                    let mut dx: i32 = ({ point.with(|__s| __s.x) } - { last_x });
                    let mut dy: i32 = ({ point.with(|__s| __s.y) } - { last_y });
                    if (dx == 0) {
                    } else if (dx > -256_i32) && (dx < 256) {
                        {
                            let __place = elem!(dst, (*x_offset.borrow_mut()).postfix_inc());
                            __place.write((((dx).abs()) as u8))
                        };
                    } else {
                        ({ Store16_31(dx, (x_offset.as_pointer()), (dst).clone()) });
                    }
                    if (dy == 0) {
                    } else if (dy > -256_i32) && (dy < 256) {
                        {
                            let __place = elem!(dst, (*y_offset.borrow_mut()).postfix_inc());
                            __place.write((((dy).abs()) as u8))
                        };
                    } else {
                        ({ Store16_31(dy, (y_offset.as_pointer()), (dst).clone()) });
                    }
                    last_x += dx;
                    last_y += dy;
                }
            }
        }
    }
    offset.write({ (*y_offset.borrow()) });
    return true;
}
pub fn StoreGlyph_68(
    glyph: LvalueRef<Const<woff2_Glyph>>,
    mut dst: Ptr<u8>,
    mut dst_size: Ptr<usize>,
) -> bool {
    let glyph = glyph.as_pointer();
    let offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    if (glyph.with(|__s| __s.composite_data_size) > 0_u32) {
        if ({ ((dst_size.read()) as u64) } < {
            (((10_u64 as u64).wrapping_add((glyph.with(|__s| __s.composite_data_size) as u64)))
                .wrapping_add(
                    ((if glyph.with(|__s| __s.have_instructions) {
                        2_u64
                    } else {
                        0_u64
                    })
                    .wrapping_add((glyph.with(|__s| __s.instructions_size) as u64))),
                ))
        }) {
            return false;
        }
        ({ Store16_31(-1_i32, (offset.as_pointer()), (dst).clone()) });
        ({
            StoreBbox_64(
                LvalueRef::bind((glyph).clone()),
                (offset.as_pointer()),
                (dst).clone(),
            )
        });
        ({
            StoreBytes_32(
                glyph.with(|__s| __s.composite_data.clone()),
                (glyph.with(|__s| __s.composite_data_size) as usize),
                (offset.as_pointer()),
                (dst).clone(),
            )
        });
        if glyph.with(|__s| __s.have_instructions) {
            ({
                StoreInstructions_65(
                    LvalueRef::bind((glyph).clone()),
                    (offset.as_pointer()),
                    (dst).clone(),
                )
            });
        }
    } else if (CxxVector::size((field_ptr!(glyph, contours)).bind_lvalue_const()) > 0_usize) {
        if ({ CxxVector::size((field_ptr!(glyph, contours)).bind_lvalue_const()) } > {
            ((<i16>::MAX) as usize)
        }) {
            return false;
        }
        if ({ ((dst_size.read()) as u64) } < {
            (((12_u64 as u64).wrapping_add(
                (((2_usize).wrapping_mul(CxxVector::size(
                    (field_ptr!(glyph, contours)).bind_lvalue_const(),
                ))) as u64),
            ))
            .wrapping_add((glyph.with(|__s| __s.instructions_size) as u64)))
        }) {
            return false;
        }
        ({
            Store16_31(
                ((CxxVector::size((field_ptr!(glyph, contours)).bind_lvalue_const())) as i32),
                (offset.as_pointer()),
                (dst).clone(),
            )
        });
        ({
            StoreBbox_64(
                LvalueRef::bind((glyph).clone()),
                (offset.as_pointer()),
                (dst).clone(),
            )
        });
        if !({
            StoreEndPtsOfContours_66(
                LvalueRef::bind((glyph).clone()),
                (offset.as_pointer()),
                (dst).clone(),
            )
        }) {
            return false;
        }
        ({
            StoreInstructions_65(
                LvalueRef::bind((glyph).clone()),
                (offset.as_pointer()),
                (dst).clone(),
            )
        });
        if !({
            StorePoints_67(
                LvalueRef::bind((glyph).clone()),
                (offset.as_pointer()),
                (dst).clone(),
                (dst_size.read()),
            )
        }) {
            return false;
        }
    }
    dst_size.write({ (*offset.borrow()) });
    return true;
}
pub fn Round4_69(mut value: i32) -> i32 {
    if ((<i32>::MAX - value) < 3) {
        return value;
    }
    return ((value + 3) & !3);
}
pub fn Round4_70(mut value: u64) -> u64 {
    if ((<u64>::MAX as u64).wrapping_sub(value) < 3_u64) {
        return value;
    }
    return (((value).wrapping_add(3_u64)) & (!3 as u64));
}
pub fn Round4_71(mut value: u32) -> u32 {
    if ((<u32>::MAX as u32).wrapping_sub(value) < 3_u32) {
        return value;
    }
    return (((value).wrapping_add(3_u32)) & (!3 as u32));
}
pub fn StoreLoca_72(mut index_fmt: i32, mut value: u32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    if (index_fmt == 0) {
        ({ Store16_31(((value >> 1) as i32), (offset).clone(), (dst).clone()) });
    } else {
        ({ StoreU32_30(value, (offset).clone(), (dst).clone()) });
    }
}
pub fn WriteNormalizedLoca_73(
    mut index_fmt: i32,
    mut num_glyphs: i32,
    mut font: Ptr<woff2_Font>,
) -> bool {
    let mut glyf_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    let mut glyph_sz: i32 = if (index_fmt == 0) { 2 } else { 4 };
    CxxVector::resize(
        (field_ptr!(loca_table, buffer)).bind_lvalue(),
        ((({ Round4_69((num_glyphs + 1)) }) * glyph_sz) as usize),
    );
    field!(loca_table, length).write((((num_glyphs + 1) * glyph_sz) as u32));
    let mut glyf_dst: Ptr<u8> = if (num_glyphs != 0) {
        (CxxVector::element((field_ptr!(glyf_table, buffer)).bind_lvalue(), (0_usize)))
    } else {
        Ptr::<u8>::null()
    };
    let mut loca_dst: Ptr<u8> =
        (CxxVector::element((field_ptr!(loca_table, buffer)).bind_lvalue(), (0_usize)));
    let mut glyf_offset: u32 = 0_u32;
    let loca_offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        let mut i: i32 = 0;
        'loop_: while (i < num_glyphs) {
            'for_body: {
                ({
                    StoreLoca_72(
                        index_fmt,
                        glyf_offset,
                        (loca_offset.as_pointer()),
                        (loca_dst).clone(),
                    )
                });
                object!(glyph, woff2_Glyph::constructor_1());
                let glyph_data: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::null()));
                let glyph_size: Value<usize> = Rc::new(RefCell::new(0_usize));
                if (!({
                    GetGlyphData_47(
                        LvalueRef::bind((font).clone()),
                        i,
                        (glyph_data.as_pointer()),
                        (glyph_size.as_pointer()),
                    )
                })) || (((*glyph_size.borrow()) > 0_usize)
                    && (!({
                        ReadGlyph_63(
                            { (*glyph_data.borrow()).clone() },
                            { (*glyph_size.borrow()) },
                            (glyph.as_pointer()),
                        )
                    })))
                {
                    return false;
                }
                let glyf_dst_size: Value<usize> = Rc::new(RefCell::new(
                    (CxxVector::size((field_ptr!(glyf_table, buffer)).bind_lvalue_const()))
                        .wrapping_sub((glyf_offset as usize)),
                ));
                if !({
                    StoreGlyph_68(
                        LvalueRef::bind(glyph.as_pointer()),
                        glyf_dst.offset((glyf_offset) as isize),
                        (glyf_dst_size.as_pointer()),
                    )
                }) {
                    return false;
                }
                let __rhs = (({ Round4_70({ ((*glyf_dst_size.borrow()) as u64) }) }) as usize);
                (*glyf_dst_size.borrow_mut()) = __rhs;
                if (((*glyf_dst_size.borrow()) > ((<u32>::MAX) as usize))
                    || ((glyf_offset).wrapping_add(((*glyf_dst_size.borrow()) as u32))
                        < glyf_offset))
                    || ((index_fmt == 0)
                        && ((glyf_offset as usize).wrapping_add((*glyf_dst_size.borrow()))
                            >= ((1_u64 << 17) as usize)))
                {
                    return false;
                }
                glyf_offset =
                    { ((glyf_offset as usize).wrapping_add((*glyf_dst_size.borrow()))) as u32 };
            }
            i.prefix_inc();
        }
    }
    ({
        StoreLoca_72(
            index_fmt,
            glyf_offset,
            (loca_offset.as_pointer()),
            (loca_dst).clone(),
        )
    });
    CxxVector::resize(
        (field_ptr!(glyf_table, buffer)).bind_lvalue(),
        (glyf_offset as usize),
    );
    let __rhs = if (glyf_offset != 0) {
        (CxxVector::element((field_ptr!(glyf_table, buffer)).bind_lvalue(), (0_usize)))
    } else {
        Ptr::<u8>::null()
    };
    field!(glyf_table, data).write(__rhs);
    field!(glyf_table, length).write(glyf_offset);
    let __rhs = if ((*loca_offset.borrow()) != 0) {
        (CxxVector::element((field_ptr!(loca_table, buffer)).bind_lvalue(), (0_usize)))
    } else {
        Ptr::<u8>::null()
    };
    field!(loca_table, data).write(__rhs);
    return true;
}
pub fn MakeEditableBuffer_74(mut font: Ptr<woff2_Font>, mut tableTag: i32) -> bool {
    let mut table: Ptr<woff2_Font_Table> =
        ({ woff2_Font::FindTable_2(LvalueRef::bind((font).clone()), (tableTag as u32)) });
    if (table).is_null() {
        return false;
    }
    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
        return true;
    }
    let mut sz: i32 = (({ Round4_71(table.with(|__s| __s.length)) }) as i32);
    CxxVector::resize((field_ptr!(table, buffer)).bind_lvalue(), (sz as usize));
    let mut buf: Ptr<u8> =
        (CxxVector::element((field_ptr!(table, buffer)).bind_lvalue(), (0_usize)));
    {
        let mut __tmp_0 = { (buf).to_any() };
        (__tmp_0).memcpy(
            &((table.with(|__s| __s.data.clone())).to_any()),
            (table.with(|__s| __s.length) as usize),
        );
        ((__tmp_0).clone())
    };
    if ((({ (sz as u32) } > { table.with(|__s| __s.length) }) as i64) != 0) {
        {
            let mut __tmp_1 = { (buf.offset((table.with(|__s| __s.length)) as isize)).to_any() };
            (__tmp_1).memset(
                (0) as u8,
                (((sz as u32).wrapping_sub(table.with(|__s| __s.length))) as usize),
            );
            ((__tmp_1).clone())
        };
    }
    field!(table, data).write((buf).clone());
    return true;
}
pub fn NormalizeGlyphs_75(mut font: Ptr<woff2_Font>) -> bool {
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    let mut glyf_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    if (head_table).is_null() {
        return false;
    }
    if ((loca_table).is_null()) && ((glyf_table).is_null()) {
        return true;
    }
    if ({ (((glyf_table).is_null()) as i32) } != { (((loca_table).is_null()) as i32) }) {
        return false;
    }
    if ({ (({ woff2_Font_Table::IsReused(LvalueRef::bind((loca_table).clone())) }) as i32) } != {
        (({ woff2_Font_Table::IsReused(LvalueRef::bind((glyf_table).clone())) }) as i32)
    }) {
        return false;
    }
    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((loca_table).clone())) }) {
        return true;
    }
    let mut index_fmt: i32 = ((elem!(head_table.with(|__s| __s.data.clone()), 51).read()) as i32);
    let mut num_glyphs: i32 = ({ NumGlyphs_45(LvalueRef::bind((font).clone())) });
    let mut max_normalized_glyf_size: usize = (({
        (1.1_f64 * (glyf_table.with(|__s| __s.length) as f64))
    } + { ((2 * num_glyphs) as f64) }) as usize);
    CxxVector::resize(
        (field_ptr!(glyf_table, buffer)).bind_lvalue(),
        (max_normalized_glyf_size),
    );
    if !({ WriteNormalizedLoca_73(index_fmt, num_glyphs, (font).clone()) }) {
        if (index_fmt != 0) {
            return false;
        }
        index_fmt = 1;
        if !({ WriteNormalizedLoca_73(index_fmt, num_glyphs, (font).clone()) }) {
            return false;
        }
        CxxVector::element((field_ptr!(head_table, buffer)).bind_lvalue(), (51_usize)).write(1_u8);
    }
    return true;
}
pub fn NormalizeOffsets_76(mut font: Ptr<woff2_Font>) -> bool {
    let mut offset: u32 = ((12 + (16 * (font.with(|__s| __s.num_tables) as i32))) as u32);
    {
        temporary!(__tmp_2: Value<CxxVector<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<u32>> = temporary!(
            __tmp_2,
            ({
                woff2_Font::OutputOrderedTags(LvalueRef::bind((font).clone()), __tmp_2.as_pointer())
            })
        );
        object!(__begin1, (RandomAccessIterator<u32>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin(((__range1).clone()).bind_lvalue())));
        object!(__end1, (RandomAccessIterator<u32>), |__end1| (__end1
            .clone())
        .write(CxxVector::end(((__range1).clone()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let tag: Value<u32> = Rc::new(RefCell::new(
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .read()),
            ));
            let table: Ptr<woff2_Font_Table> = field!(font, tables).with_mut(
                |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __v.subscript((tag.as_pointer()), || {
                        <woff2_Font_Table>::default_constructed()
                    })
                },
            );
            field!(table, offset).write(offset);
            offset = { (offset).wrapping_add(({ Round4_71(table.with(|__s| __s.length)) })) };
        }
    }
    return true;
}
pub fn ComputeHeaderChecksum_77(font: LvalueRef<Const<woff2_Font>>) -> u32 {
    let font = font.as_pointer();
    let mut checksum: u32 = font.with(|__s| __s.flavor);
    let mut max_pow2: u16 = (if (font.with(|__s| __s.num_tables) != 0) {
        ({ Log2Floor_25((font.with(|__s| __s.num_tables) as u32)) })
    } else {
        0
    } as u16);
    let mut search_range: u16 = (if (max_pow2 != 0) {
        (1 << ((max_pow2 as i32) + 4))
    } else {
        0
    } as u16);
    let mut range_shift: u16 =
        (({ ((font.with(|__s| __s.num_tables) as i32) << 4) } - { (search_range as i32) }) as u16);
    checksum = {
        (checksum).wrapping_add(
            (({ ((font.with(|__s| __s.num_tables) as i32) << 16) } | { (search_range as i32) })
                as u32),
        )
    };
    checksum =
        { (checksum).wrapping_add(((((max_pow2 as i32) << 16) | (range_shift as i32)) as u32)) };
    {
        object!(
            __begin2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin2| (__begin2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end2| (__end2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            let mut table: Ptr<woff2_Font_Table> = ((*i.upgrade().deref()).1.as_pointer());
            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                table = table.with(|__s| __s.reuse_of.clone());
            }
            checksum = { (checksum).wrapping_add(table.with(|__s| __s.tag)) };
            checksum = { (checksum).wrapping_add(table.with(|__s| __s.checksum)) };
            checksum = { (checksum).wrapping_add(table.with(|__s| __s.offset)) };
            checksum = { (checksum).wrapping_add(table.with(|__s| __s.length)) };
        }
    }
    return checksum;
}
pub fn FixChecksums_78(mut font: Ptr<woff2_Font>) -> bool {
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if (head_table).is_null() {
        return false;
    }
    if !((head_table.with(|__s| __s.reuse_of.clone())).is_null()) {
        head_table = head_table.with(|__s| __s.reuse_of.clone());
    }
    if (head_table.with(|__s| __s.length) < 12_u32) {
        return false;
    }
    let mut head_buf: Ptr<u8> =
        (CxxVector::element((field_ptr!(head_table, buffer)).bind_lvalue(), (0_usize)));
    let offset: Value<usize> = Rc::new(RefCell::new(8_usize));
    ({ StoreU32_30(0_u32, (offset.as_pointer()), (head_buf).clone()) });
    let mut file_checksum: u32 = 0_u32;
    let mut head_checksum: u32 = 0_u32;
    {
        object!(
            __begin1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin1| (__begin1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end1,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end1| (__end1.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            let mut table: Ptr<woff2_Font_Table> = ((*i.upgrade().deref()).1.as_pointer());
            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                table = table.with(|__s| __s.reuse_of.clone());
            }
            let __rhs = ({
                ComputeULongSum_26(
                    table.with(|__s| __s.data.clone()),
                    (table.with(|__s| __s.length) as usize),
                )
            });
            field!(table, checksum).write(__rhs);
            file_checksum = { (file_checksum).wrapping_add(table.with(|__s| __s.checksum)) };
            if ({ table.with(|__s| __s.tag) } == { kHeadTableTag_1.with(|rc| *rc.borrow()) }) {
                head_checksum = table.with(|__s| __s.checksum);
            }
        }
    }
    file_checksum = {
        (file_checksum)
            .wrapping_add(({ ComputeHeaderChecksum_77(LvalueRef::bind((font).clone())) }))
    };
    (*offset.borrow_mut()) = 8_usize;
    ({
        StoreU32_30(
            (2981146554_u32 as u32).wrapping_sub(file_checksum),
            (offset.as_pointer()),
            (head_buf).clone(),
        )
    });
    return true;
}
pub fn MarkTransformed_79(mut font: Ptr<woff2_Font>) -> bool {
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if (head_table).is_null() {
        return false;
    }
    if !((head_table.with(|__s| __s.reuse_of.clone())).is_null()) {
        head_table = head_table.with(|__s| __s.reuse_of.clone());
    }
    if (head_table.with(|__s| __s.length) < 17_u32) {
        return false;
    }
    let mut head_flags: i32 = ((elem!(head_table.with(|__s| __s.data.clone()), 16).read()) as i32);
    CxxVector::element((field_ptr!(head_table, buffer)).bind_lvalue(), (16_usize))
        .write(((head_flags | 8) as u8));
    return true;
}
pub fn NormalizeWithoutFixingChecksums_80(mut font: Ptr<woff2_Font>) -> bool {
    return ((((({
        MakeEditableBuffer_74(
            (font).clone(),
            (kHeadTableTag_1.with(|rc| *rc.borrow()) as i32),
        )
    }) && ({ RemoveDigitalSignature_48((font).clone()) }))
        && ({ MarkTransformed_79((font).clone()) }))
        && ({ NormalizeGlyphs_75((font).clone()) }))
        && ({ NormalizeOffsets_76((font).clone()) }));
}
pub fn NormalizeFont_81(mut font: Ptr<woff2_Font>) -> bool {
    return (({ NormalizeWithoutFixingChecksums_80((font).clone()) })
        && ({ FixChecksums_78((font).clone()) }));
}
pub fn NormalizeFontCollection_82(mut font_collection: Ptr<woff2_FontCollection>) -> bool {
    if (CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const()) == 1_usize) {
        return ({
            NormalizeFont_81(
                (CxxVector::element(
                    (field_ptr!(font_collection, fonts)).bind_lvalue(),
                    (0_usize),
                )),
            )
        });
    }
    let mut offset: u32 = (({
        CollectionHeaderSize_27(
            font_collection.with(|__s| __s.header_version),
            ((CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const())) as u32),
        )
    }) as u32);
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            if !({ NormalizeWithoutFixingChecksums_80((font).clone()) }) {
                fprintf!(libcc2rs::c_stderr(), b"Font normalization failed.\n");
                return false;
            }
            offset = {
                ((offset as usize).wrapping_add(
                    (kSfntHeaderSize_23.with(|rc| *rc.borrow())).wrapping_add(
                        (kSfntEntrySize_24.with(|rc| *rc.borrow()))
                            .wrapping_mul((font.with(|__s| __s.num_tables) as usize)),
                    ),
                )) as u32
            };
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                temporary!(__tmp_3: Value<CxxVector<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __range2: Ptr<CxxVector<u32>> = temporary!(
                    __tmp_3,
                    ({
                        woff2_Font::OutputOrderedTags(
                            LvalueRef::bind((font).clone()),
                            __tmp_3.as_pointer(),
                        )
                    })
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin(((__range2).clone()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end(((__range2).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let tag: Value<u32> = Rc::new(RefCell::new(
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .read()),
                    ));
                    let table: Ptr<woff2_Font_Table> = field!(font, tables).with_mut(
                        |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                            __v.subscript((tag.as_pointer()), || {
                                <woff2_Font_Table>::default_constructed()
                            })
                        },
                    );
                    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                        field!(table, offset).write(
                            table
                                .with(|__s| __s.reuse_of.clone())
                                .with(|__s| __s.offset),
                        );
                    } else {
                        field!(table, offset).write(offset);
                        offset = {
                            (offset).wrapping_add(({ Round4_71(table.with(|__s| __s.length)) }))
                        };
                    }
                }
            }
        }
    }
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            if !({ FixChecksums_78((font).clone()) }) {
                fprintf!(libcc2rs::c_stderr(), b"Failed to fix checksums\n");
                return false;
            }
        }
    }
    return true;
}
thread_local!(
    pub static FLAG_ARG_1_AND_2_ARE_WORDS_83: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
thread_local!(
    pub static FLAG_WE_HAVE_INSTRUCTIONS_84: Value<i32> = Rc::new(RefCell::new((1 << 8)));
);
thread_local!(
    pub static FLAG_OVERLAP_SIMPLE_BITMAP_85: Value<i32> = Rc::new(RefCell::new((1 << 0)));
);
pub fn WriteBytes_86(mut out: Ptr<CxxVector<u8>>, mut data: Ptr<u8>, mut len: usize) {
    if (len == 0_usize) {
        return;
    }
    let mut offset: usize = CxxVector::size(((out).clone()).bind_lvalue_const());
    CxxVector::resize(((out).clone()).bind_lvalue(), ((offset).wrapping_add(len)));
    {
        let mut __tmp_0 =
            { (CxxVector::element(((out).clone()).bind_lvalue(), (offset))).to_any() };
        (__tmp_0).memcpy(&((data).to_any()), (len));
        ((__tmp_0).clone())
    };
}
pub fn WriteBytes_87(mut out: Ptr<CxxVector<u8>>, in_: LvalueRef<Const<CxxVector<u8>>>) {
    let in_ = in_.as_pointer();
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((in_).clone()).bind_lvalue_const()) }) {
            'for_body: {
                CxxVector::push_back(
                    ((out).clone()).bind_lvalue(),
                    (CxxVector::element_const(((in_).clone()).bind_lvalue_const(), (i)))
                        .bind_lvalue_const(),
                );
            }
            i.prefix_inc();
        }
    }
}
pub fn WriteUShort_88(mut out: Ptr<CxxVector<u8>>, mut value: i32) {
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(((value >> 8) as u8)))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(((value & 255) as u8)))).as_pointer()).bind_rvalue(),
    );
}
pub fn WriteLong_89(mut out: Ptr<CxxVector<u8>>, mut value: i32) {
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new((((value >> 24) & 255) as u8)))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new((((value >> 16) & 255) as u8)))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new((((value >> 8) & 255) as u8)))).as_pointer()).bind_rvalue(),
    );
    CxxVector::push_back_rvalue(
        ((out).clone()).bind_lvalue(),
        ((Rc::new(RefCell::new(((value & 255) as u8)))).as_pointer()).bind_rvalue(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, CppRecord, VaArg, DefaultInitializable, Memberwise, CopyConstructible, Swappable,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[byte_size(224)]
pub struct GlyfEncoder_90 {
    #[offset(0)]
    #[byte_size(24)]
    n_contour_stream_: CxxVector<u8>,
    #[offset(24)]
    #[byte_size(24)]
    n_points_stream_: CxxVector<u8>,
    #[offset(48)]
    #[byte_size(24)]
    flag_byte_stream_: CxxVector<u8>,
    #[offset(72)]
    #[byte_size(24)]
    composite_stream_: CxxVector<u8>,
    #[offset(96)]
    #[byte_size(24)]
    bbox_bitmap_: CxxVector<u8>,
    #[offset(120)]
    #[byte_size(24)]
    bbox_stream_: CxxVector<u8>,
    #[offset(144)]
    #[byte_size(24)]
    glyph_stream_: CxxVector<u8>,
    #[offset(168)]
    #[byte_size(24)]
    instruction_stream_: CxxVector<u8>,
    #[offset(192)]
    #[byte_size(24)]
    overlap_bitmap_: CxxVector<u8>,
    #[offset(216)]
    n_glyphs_: i32,
}
impl GlyfEncoder_90 {
    pub fn constructor_1(this: Ptr<Self>, mut num_glyphs: i32) {
        DefaultConstructible::default_constructor((field_ptr!(this, n_contour_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, n_points_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, flag_byte_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, composite_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, bbox_bitmap_)));
        DefaultConstructible::default_constructor((field_ptr!(this, bbox_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, glyph_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, instruction_stream_)));
        DefaultConstructible::default_constructor((field_ptr!(this, overlap_bitmap_)));
        field!(this, n_glyphs_).write(num_glyphs);
        CxxVector::resize(
            (field_ptr!(this, bbox_bitmap_)).bind_lvalue(),
            ((((num_glyphs + 31) >> 5) << 2) as usize),
        );
    }
    pub fn Encode(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) -> bool {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        if (glyph.with(|__s| __s.composite_data_size) > 0_u32) {
            ({
                GlyfEncoder_90::WriteCompositeGlyph(
                    LvalueRef::bind(this.clone()),
                    glyph_id,
                    LvalueRef::bind((glyph).clone()),
                )
            });
        } else if (CxxVector::size((field_ptr!(glyph, contours)).bind_lvalue_const()) > 0_usize) {
            ({
                GlyfEncoder_90::WriteSimpleGlyph(
                    LvalueRef::bind(this.clone()),
                    glyph_id,
                    LvalueRef::bind((glyph).clone()),
                )
            });
        } else {
            ({ WriteUShort_88((field_ptr!(this, n_contour_stream_)), 0) });
        }
        return true;
    }
    pub fn GetTransformedGlyfBytes(this: LvalueRef<Self>, mut result: Ptr<CxxVector<u8>>) {
        let this = this.as_pointer();
        ({ WriteUShort_88((result).clone(), 0) });
        ({
            WriteUShort_88(
                (result).clone(),
                if CxxVector::empty((field_ptr!(this, overlap_bitmap_)).bind_lvalue_const()) {
                    0
                } else {
                    FLAG_OVERLAP_SIMPLE_BITMAP_85.with(|rc| *rc.borrow())
                },
            )
        });
        ({ WriteUShort_88((result).clone(), this.with(|__s| __s.n_glyphs_)) });
        ({ WriteUShort_88((result).clone(), 0) });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, n_contour_stream_)).bind_lvalue_const()))
                    as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, n_points_stream_)).bind_lvalue_const()))
                    as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, flag_byte_stream_)).bind_lvalue_const()))
                    as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, glyph_stream_)).bind_lvalue_const())) as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, composite_stream_)).bind_lvalue_const()))
                    as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                (((CxxVector::size((field_ptr!(this, bbox_bitmap_)).bind_lvalue_const()))
                    .wrapping_add(CxxVector::size(
                        (field_ptr!(this, bbox_stream_)).bind_lvalue_const(),
                    ))) as i32),
            )
        });
        ({
            WriteLong_89(
                (result).clone(),
                ((CxxVector::size((field_ptr!(this, instruction_stream_)).bind_lvalue_const()))
                    as i32),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, n_contour_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, n_points_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, flag_byte_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, glyph_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, composite_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, bbox_bitmap_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, bbox_stream_)),
            )
        });
        ({
            WriteBytes_87(
                (result).clone(),
                LvalueRef::bind(field_ptr!(this, instruction_stream_)),
            )
        });
        if !(CxxVector::empty((field_ptr!(this, overlap_bitmap_)).bind_lvalue_const())) {
            ({
                WriteBytes_87(
                    (result).clone(),
                    LvalueRef::bind(field_ptr!(this, overlap_bitmap_)),
                )
            });
        }
    }
    fn WriteInstructions(this: LvalueRef<Self>, glyph: LvalueRef<Const<woff2_Glyph>>) {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        ({
            Write255UShort_10(
                (field_ptr!(this, glyph_stream_)),
                (glyph.with(|__s| __s.instructions_size) as i32),
            )
        });
        ({
            WriteBytes_86(
                (field_ptr!(this, instruction_stream_)),
                glyph.with(|__s| __s.instructions_data.clone()),
                (glyph.with(|__s| __s.instructions_size) as usize),
            )
        });
    }
    fn ShouldWriteSimpleGlyphBbox(
        this: LvalueRef<Self>,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) -> bool {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        if (CxxVector::empty((field_ptr!(glyph, contours)).bind_lvalue_const()))
            || (CxxVector::empty(
                (CxxVector::element_const(
                    (field_ptr!(glyph, contours)).bind_lvalue_const(),
                    (0_usize),
                ))
                .bind_lvalue_const(),
            ))
        {
            return (((glyph.with(|__s| __s.x_min) != 0) || (glyph.with(|__s| __s.y_min) != 0))
                || (glyph.with(|__s| __s.x_max) != 0))
                || (glyph.with(|__s| __s.y_max) != 0);
        }
        let mut x_min: i16 = (CxxVector::element_const(
            (CxxVector::element_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const(),
                (0_usize),
            ))
            .bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.x) as i16);
        let mut y_min: i16 = (CxxVector::element_const(
            (CxxVector::element_const(
                (field_ptr!(glyph, contours)).bind_lvalue_const(),
                (0_usize),
            ))
            .bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.y) as i16);
        let mut x_max: i16 = x_min;
        let mut y_max: i16 = y_min;
        {
            object!(
                __begin2,
                (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
                |__begin2| (__begin2.clone()).write(CxxVector::begin_const(
                    (field_ptr!(glyph, contours)).bind_lvalue_const()
                ))
            );
            object!(
                __end2,
                (RandomAccessIterator<CxxVector<woff2_Glyph_Point>>),
                |__end2| (__end2.clone()).write(CxxVector::end_const(
                    (field_ptr!(glyph, contours)).bind_lvalue_const()
                ))
            );
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let contour: Ptr<CxxVector<woff2_Glyph_Point>> =
                    Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                {
                    object!(
                        __begin3,
                        (RandomAccessIterator<woff2_Glyph_Point>),
                        |__begin3| (__begin3.clone()).write(CxxVector::begin_const(
                            ((contour).clone()).bind_lvalue_const()
                        ))
                    );
                    object!(
                        __end3,
                        (RandomAccessIterator<woff2_Glyph_Point>),
                        |__end3| (__end3.clone()).write(CxxVector::end_const(
                            ((contour).clone()).bind_lvalue_const()
                        ))
                    );
                    'loop_: for _ in Iterator::new(
                        (__begin3.as_pointer()).bind_lvalue(),
                        (__end3.as_pointer()).bind_lvalue_const(),
                    ) {
                        let point: Ptr<woff2_Glyph_Point> =
                            Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                                .as_pointer();
                        if ({ point.with(|__s| __s.x) } < { (x_min as i32) }) {
                            x_min = (point.with(|__s| __s.x) as i16);
                        }
                        if ({ point.with(|__s| __s.x) } > { (x_max as i32) }) {
                            x_max = (point.with(|__s| __s.x) as i16);
                        }
                        if ({ point.with(|__s| __s.y) } < { (y_min as i32) }) {
                            y_min = (point.with(|__s| __s.y) as i16);
                        }
                        if ({ point.with(|__s| __s.y) } > { (y_max as i32) }) {
                            y_max = (point.with(|__s| __s.y) as i16);
                        }
                    }
                }
            }
        }
        if ({ (glyph.with(|__s| __s.x_min) as i32) } != { (x_min as i32) }) {
            return true;
        }
        if ({ (glyph.with(|__s| __s.y_min) as i32) } != { (y_min as i32) }) {
            return true;
        }
        if ({ (glyph.with(|__s| __s.x_max) as i32) } != { (x_max as i32) }) {
            return true;
        }
        if ({ (glyph.with(|__s| __s.y_max) as i32) } != { (y_max as i32) }) {
            return true;
        }
        return false;
    }
    fn WriteSimpleGlyph(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        if glyph.with(|__s| __s.overlap_simple_flag_set) {
            ({ GlyfEncoder_90::EnsureOverlapBitmap(LvalueRef::bind(this.clone())) });
            {
                match ({ (128 >> (glyph_id & 7)) }, {
                    CxxVector::element(
                        (field_ptr!(this, overlap_bitmap_)).bind_lvalue(),
                        ((glyph_id >> 3) as usize),
                    )
                }) {
                    (__tmp_1, __tmp_2) => __tmp_2.with_mut(|__tmp_2| {
                        (*__tmp_2) = (((*__tmp_2) as i32) | __tmp_1) as u8;
                    }),
                }
            };
        }
        let mut num_contours: i32 =
            ((CxxVector::size((field_ptr!(glyph, contours)).bind_lvalue_const())) as i32);
        ({ WriteUShort_88((field_ptr!(this, n_contour_stream_)), num_contours) });
        if ({
            GlyfEncoder_90::ShouldWriteSimpleGlyphBbox(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((glyph).clone()),
            )
        }) {
            ({
                GlyfEncoder_90::WriteBbox(
                    LvalueRef::bind(this.clone()),
                    glyph_id,
                    LvalueRef::bind((glyph).clone()),
                )
            });
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i < num_contours) {
                'for_body: {
                    ({
                        Write255UShort_10(
                            (field_ptr!(this, n_points_stream_)),
                            ((CxxVector::size(
                                (CxxVector::element_const(
                                    (field_ptr!(glyph, contours)).bind_lvalue_const(),
                                    (i as usize),
                                ))
                                .bind_lvalue_const(),
                            )) as i32),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        let mut lastX: i32 = 0;
        let mut lastY: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while (i < num_contours) {
                'for_body: {
                    let mut num_points: i32 = ((CxxVector::size(
                        (CxxVector::element_const(
                            (field_ptr!(glyph, contours)).bind_lvalue_const(),
                            (i as usize),
                        ))
                        .bind_lvalue_const(),
                    )) as i32);
                    {
                        let mut j: i32 = 0;
                        'loop_: while (j < num_points) {
                            'for_body: {
                                let mut x: i32 = CxxVector::element_const(
                                    (CxxVector::element_const(
                                        (field_ptr!(glyph, contours)).bind_lvalue_const(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue_const(),
                                    (j as usize),
                                )
                                .with(|__s| __s.x);
                                let mut y: i32 = CxxVector::element_const(
                                    (CxxVector::element_const(
                                        (field_ptr!(glyph, contours)).bind_lvalue_const(),
                                        (i as usize),
                                    ))
                                    .bind_lvalue_const(),
                                    (j as usize),
                                )
                                .with(|__s| __s.y);
                                let mut dx: i32 = (x - lastX);
                                let mut dy: i32 = (y - lastY);
                                ({
                                    GlyfEncoder_90::WriteTriplet(
                                        LvalueRef::bind(this.clone()),
                                        CxxVector::element_const(
                                            (CxxVector::element_const(
                                                (field_ptr!(glyph, contours)).bind_lvalue_const(),
                                                (i as usize),
                                            ))
                                            .bind_lvalue_const(),
                                            (j as usize),
                                        )
                                        .with(|__s| __s.on_curve),
                                        dx,
                                        dy,
                                    )
                                });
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
        if (num_contours > 0) {
            ({
                GlyfEncoder_90::WriteInstructions(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((glyph).clone()),
                )
            });
        }
    }
    fn WriteCompositeGlyph(
        this: LvalueRef<Self>,
        mut glyph_id: i32,
        glyph: LvalueRef<Const<woff2_Glyph>>,
    ) {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        ({ WriteUShort_88((field_ptr!(this, n_contour_stream_)), -1_i32) });
        ({
            GlyfEncoder_90::WriteBbox(
                LvalueRef::bind(this.clone()),
                glyph_id,
                LvalueRef::bind((glyph).clone()),
            )
        });
        ({
            WriteBytes_86(
                (field_ptr!(this, composite_stream_)),
                glyph.with(|__s| __s.composite_data.clone()),
                (glyph.with(|__s| __s.composite_data_size) as usize),
            )
        });
        if glyph.with(|__s| __s.have_instructions) {
            ({
                GlyfEncoder_90::WriteInstructions(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((glyph).clone()),
                )
            });
        }
    }
    fn WriteBbox(this: LvalueRef<Self>, mut glyph_id: i32, glyph: LvalueRef<Const<woff2_Glyph>>) {
        let this = this.as_pointer();
        let glyph = glyph.as_pointer();
        {
            match ({ (128 >> (glyph_id & 7)) }, {
                CxxVector::element(
                    (field_ptr!(this, bbox_bitmap_)).bind_lvalue(),
                    ((glyph_id >> 3) as usize),
                )
            }) {
                (__tmp_3, __tmp_4) => __tmp_4.with_mut(|__tmp_4| {
                    (*__tmp_4) = (((*__tmp_4) as i32) | __tmp_3) as u8;
                }),
            }
        };
        ({
            WriteUShort_88(
                (field_ptr!(this, bbox_stream_)),
                (glyph.with(|__s| __s.x_min) as i32),
            )
        });
        ({
            WriteUShort_88(
                (field_ptr!(this, bbox_stream_)),
                (glyph.with(|__s| __s.y_min) as i32),
            )
        });
        ({
            WriteUShort_88(
                (field_ptr!(this, bbox_stream_)),
                (glyph.with(|__s| __s.x_max) as i32),
            )
        });
        ({
            WriteUShort_88(
                (field_ptr!(this, bbox_stream_)),
                (glyph.with(|__s| __s.y_max) as i32),
            )
        });
    }
    fn WriteTriplet(this: LvalueRef<Self>, mut on_curve: bool, mut x: i32, mut y: i32) {
        let this = this.as_pointer();
        let mut abs_x: i32 = (x).abs();
        let mut abs_y: i32 = (y).abs();
        let mut on_curve_bit: i32 = if on_curve { 0 } else { 128 };
        let mut x_sign_bit: i32 = if (x < 0) { 0 } else { 1 };
        let mut y_sign_bit: i32 = if (y < 0) { 0 } else { 1 };
        let mut xy_sign_bits: i32 = (x_sign_bit + (2 * y_sign_bit));
        if (x == 0) && (abs_y < 1280) {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    (((on_curve_bit + ((abs_y & 3840) >> 7)) + y_sign_bit) as u8),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_y & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
        } else if (y == 0) && (abs_x < 1280) {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    ((((on_curve_bit + 10) + ((abs_x & 3840) >> 7)) + x_sign_bit) as u8),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_x & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
        } else if (abs_x < 65) && (abs_y < 65) {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    (((((on_curve_bit + 20) + ((abs_x - 1) & 48)) + (((abs_y - 1) & 48) >> 2))
                        + xy_sign_bits) as u8),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    (((((abs_x - 1) & 15) << 4) | ((abs_y - 1) & 15)) as u8),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
        } else if (abs_x < 769) && (abs_y < 769) {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    (((((on_curve_bit + 84) + (12 * (((abs_x - 1) & 768) >> 8)))
                        + (((abs_y - 1) & 768) >> 6))
                        + xy_sign_bits) as u8),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new((((abs_x - 1) & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new((((abs_y - 1) & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
        } else if (abs_x < 4096) && (abs_y < 4096) {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new((((on_curve_bit + 120) + xy_sign_bits) as u8))))
                    .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_x >> 4) as u8)))).as_pointer()).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((((abs_x & 15) << 4) | (abs_y >> 8)) as u8))))
                    .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_y & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
        } else {
            CxxVector::push_back_rvalue(
                (field_ptr!(this, flag_byte_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new((((on_curve_bit + 124) + xy_sign_bits) as u8))))
                    .as_pointer())
                .bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_x >> 8) as u8)))).as_pointer()).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_x & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_y >> 8) as u8)))).as_pointer()).bind_rvalue(),
            );
            CxxVector::push_back_rvalue(
                (field_ptr!(this, glyph_stream_)).bind_lvalue(),
                ((Rc::new(RefCell::new(((abs_y & 255) as u8)))).as_pointer()).bind_rvalue(),
            );
        }
    }
    fn EnsureOverlapBitmap(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if CxxVector::empty((field_ptr!(this, overlap_bitmap_)).bind_lvalue_const()) {
            CxxVector::resize(
                (field_ptr!(this, overlap_bitmap_)).bind_lvalue(),
                (((this.with(|__s| __s.n_glyphs_) + 7) >> 3) as usize),
            );
        }
    }
}
pub fn TransformGlyfAndLocaTables_91(mut font: Ptr<woff2_Font>) -> bool {
    let mut glyf_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    let mut loca_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kLocaTableTag_2.with(|rc| *rc.borrow()),
        )
    });
    if ((loca_table).is_null()) && ((glyf_table).is_null()) {
        return true;
    }
    if ({ (((glyf_table).is_null()) as i32) } != { (((loca_table).is_null()) as i32) }) {
        return false;
    }
    if ({ (({ woff2_Font_Table::IsReused(LvalueRef::bind((loca_table).clone())) }) as i32) } != {
        (({ woff2_Font_Table::IsReused(LvalueRef::bind((glyf_table).clone())) }) as i32)
    }) {
        return false;
    }
    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((loca_table).clone())) }) {
        return true;
    }
    let mut transformed_glyf: Ptr<woff2_Font_Table> = {
        temporary!(__tmp_6: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_6 = Rc::new(RefCell::new(
                (kGlyfTableTag_0.with(|rc| *rc.borrow()) ^ 2155905152_u32)
            ))
        ),)
        {
            (__tmp_5,) => field!(font, tables).with_mut(
                |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __v.subscript_move((__tmp_5), || <woff2_Font_Table>::default_constructed())
                },
            ),
        })
    };
    let mut transformed_loca: Ptr<woff2_Font_Table> = {
        temporary!(__tmp_8: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_8 = Rc::new(RefCell::new(
                (kLocaTableTag_2.with(|rc| *rc.borrow()) ^ 2155905152_u32)
            ))
        ),)
        {
            (__tmp_7,) => field!(font, tables).with_mut(
                |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __v.subscript_move((__tmp_7), || <woff2_Font_Table>::default_constructed())
                },
            ),
        })
    };
    let mut num_glyphs: i32 = ({ NumGlyphs_45(LvalueRef::bind((font).clone())) });
    object!(encoder, GlyfEncoder_90::constructor_1(num_glyphs));
    {
        let mut i: i32 = 0;
        'loop_: while (i < num_glyphs) {
            'for_body: {
                object!(glyph, woff2_Glyph::constructor_1());
                let glyph_data: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::null()));
                let glyph_size: Value<usize> = Rc::new(RefCell::new(0_usize));
                if (!({
                    GetGlyphData_47(
                        LvalueRef::bind((font).clone()),
                        i,
                        (glyph_data.as_pointer()),
                        (glyph_size.as_pointer()),
                    )
                })) || (((*glyph_size.borrow()) > 0_usize)
                    && (!({
                        ReadGlyph_63(
                            { (*glyph_data.borrow()).clone() },
                            { (*glyph_size.borrow()) },
                            (glyph.as_pointer()),
                        )
                    })))
                {
                    return false;
                }
                ({
                    GlyfEncoder_90::Encode(
                        LvalueRef::bind(encoder.as_pointer()),
                        i,
                        LvalueRef::bind(glyph.as_pointer()),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    ({
        GlyfEncoder_90::GetTransformedGlyfBytes(
            LvalueRef::bind(encoder.as_pointer()),
            (field_ptr!(transformed_glyf, buffer)),
        )
    });
    let mut head_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHeadTableTag_1.with(|rc| *rc.borrow()),
        )
    });
    if ((head_table).is_null()) || (head_table.with(|__s| __s.length) < 52_u32) {
        return false;
    }
    CxxVector::element(
        (field_ptr!(transformed_glyf, buffer)).bind_lvalue(),
        (7_usize),
    )
    .write((elem!(head_table.with(|__s| __s.data.clone()), 51).read()));
    field!(transformed_glyf, tag).write((kGlyfTableTag_0.with(|rc| *rc.borrow()) ^ 2155905152_u32));
    field!(transformed_glyf, length).write(
        ((CxxVector::size((field_ptr!(transformed_glyf, buffer)).bind_lvalue_const())) as u32),
    );
    let __rhs = CxxVector::data((field_ptr!(transformed_glyf, buffer)).bind_lvalue());
    field!(transformed_glyf, data).write(__rhs);
    field!(transformed_loca, tag).write((kLocaTableTag_2.with(|rc| *rc.borrow()) ^ 2155905152_u32));
    field!(transformed_loca, length).write(0_u32);
    field!(transformed_loca, data).write(Ptr::<u8>::null());
    return true;
}
pub fn TransformHmtxTable_92(mut font: Ptr<woff2_Font>) -> bool {
    let mut glyf_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kGlyfTableTag_0.with(|rc| *rc.borrow()),
        )
    });
    let mut hmtx_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHmtxTableTag_5.with(|rc| *rc.borrow()),
        )
    });
    let mut hhea_table: Ptr<woff2_Font_Table> = ({
        woff2_Font::FindTable_2(
            LvalueRef::bind((font).clone()),
            kHheaTableTag_6.with(|rc| *rc.borrow()),
        )
    });
    if ((hmtx_table).is_null()) || ((glyf_table).is_null()) {
        return true;
    }
    if (hhea_table).is_null() {
        return false;
    }
    object!(
        hhea_buf,
        woff2_Buffer::constructor_1(
            hhea_table.with(|__s| __s.data.clone()),
            (hhea_table.with(|__s| __s.length) as usize)
        )
    );
    let num_hmetrics: Value<u16> = Rc::new(RefCell::new(0_u16));
    if (!({ woff2_Buffer::Skip(LvalueRef::bind(hhea_buf.as_pointer()), 34_usize) }))
        || (!({
            woff2_Buffer::ReadU16(
                LvalueRef::bind(hhea_buf.as_pointer()),
                (num_hmetrics.as_pointer()),
            )
        }))
    {
        return false;
    }
    if (((*num_hmetrics.borrow()) as i32) < 1) {
        return false;
    }
    let mut num_glyphs: i32 = ({ NumGlyphs_45(LvalueRef::bind((font).clone())) });
    object!(advance_widths, (CxxVector<u16>), |advance_widths| {
        DefaultConstructible::default_constructor((advance_widths.clone()))
    });
    object!(proportional_lsbs, (CxxVector<i16>), |proportional_lsbs| {
        DefaultConstructible::default_constructor((proportional_lsbs.clone()))
    });
    object!(monospace_lsbs, (CxxVector<i16>), |monospace_lsbs| {
        DefaultConstructible::default_constructor((monospace_lsbs.clone()))
    });
    let mut remove_proportional_lsb: bool = true;
    let mut remove_monospace_lsb: bool = ((num_glyphs - ((*num_hmetrics.borrow()) as i32)) > 0);
    object!(
        hmtx_buf,
        woff2_Buffer::constructor_1(
            hmtx_table.with(|__s| __s.data.clone()),
            (hmtx_table.with(|__s| __s.length) as usize)
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < num_glyphs) {
            'for_body: {
                object!(glyph, woff2_Glyph::constructor_1());
                let glyph_data: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::null()));
                let glyph_size: Value<usize> = Rc::new(RefCell::new(0_usize));
                if (!({
                    GetGlyphData_47(
                        LvalueRef::bind((font).clone()),
                        i,
                        (glyph_data.as_pointer()),
                        (glyph_size.as_pointer()),
                    )
                })) || (((*glyph_size.borrow()) > 0_usize)
                    && (!({
                        ReadGlyph_63(
                            { (*glyph_data.borrow()).clone() },
                            { (*glyph_size.borrow()) },
                            (glyph.as_pointer()),
                        )
                    })))
                {
                    return false;
                }
                let advance_width: Value<u16> = Rc::new(RefCell::new(0_u16));
                let lsb: Value<i16> = Rc::new(RefCell::new(0_i16));
                if (i < ((*num_hmetrics.borrow()) as i32)) {
                    if !({
                        woff2_Buffer::ReadU16(
                            LvalueRef::bind(hmtx_buf.as_pointer()),
                            (advance_width.as_pointer()),
                        )
                    }) {
                        return false;
                    }
                    if !({
                        woff2_Buffer::ReadS16(
                            LvalueRef::bind(hmtx_buf.as_pointer()),
                            (lsb.as_pointer()),
                        )
                    }) {
                        return false;
                    }
                    if ((*glyph_size.borrow()) > 0_usize)
                        && (({ (*glyph.borrow()).x_min } as i32) != ((*lsb.borrow()) as i32))
                    {
                        remove_proportional_lsb = false;
                    }
                    CxxVector::push_back(
                        (advance_widths.as_pointer()).bind_lvalue(),
                        (advance_width.as_pointer()).bind_lvalue_const(),
                    );
                    CxxVector::push_back(
                        (proportional_lsbs.as_pointer()).bind_lvalue(),
                        (lsb.as_pointer()).bind_lvalue_const(),
                    );
                } else {
                    if !({
                        woff2_Buffer::ReadS16(
                            LvalueRef::bind(hmtx_buf.as_pointer()),
                            (lsb.as_pointer()),
                        )
                    }) {
                        return false;
                    }
                    if ((*glyph_size.borrow()) > 0_usize)
                        && (({ (*glyph.borrow()).x_min } as i32) != ((*lsb.borrow()) as i32))
                    {
                        remove_monospace_lsb = false;
                    }
                    CxxVector::push_back(
                        (monospace_lsbs.as_pointer()).bind_lvalue(),
                        (lsb.as_pointer()).bind_lvalue_const(),
                    );
                }
                if (!(remove_proportional_lsb)) && (!(remove_monospace_lsb)) {
                    return true;
                }
            }
            i.postfix_inc();
        }
    }
    let mut transformed_hmtx: Ptr<woff2_Font_Table> = {
        temporary!(__tmp_10: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_10 = Rc::new(RefCell::new(
                (kHmtxTableTag_5.with(|rc| *rc.borrow()) ^ 2155905152_u32)
            ))
        ),)
        {
            (__tmp_9,) => field!(font, tables).with_mut(
                |__v: &mut Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| {
                    __v.subscript_move((__tmp_9), || <woff2_Font_Table>::default_constructed())
                },
            ),
        })
    };
    let flags: Value<u8> = Rc::new(RefCell::new(0_u8));
    let mut transformed_size: usize = (1_usize).wrapping_add((2_usize).wrapping_mul(
        CxxVector::size((advance_widths.as_pointer()).bind_lvalue_const()),
    ));
    if remove_proportional_lsb {
        (*flags.borrow_mut()) = { (((*flags.borrow()) as i32) | 1) as u8 };
    } else {
        transformed_size = {
            ((transformed_size as u64).wrapping_add(
                ((2_usize).wrapping_mul(CxxVector::size(
                    (proportional_lsbs.as_pointer()).bind_lvalue_const(),
                )) as u64),
            )) as usize
        };
    }
    if remove_monospace_lsb {
        (*flags.borrow_mut()) = { (((*flags.borrow()) as i32) | (1 << 1)) as u8 };
    } else {
        transformed_size = {
            ((transformed_size as u64).wrapping_add(
                ((2_usize).wrapping_mul(CxxVector::size(
                    (monospace_lsbs.as_pointer()).bind_lvalue_const(),
                )) as u64),
            )) as usize
        };
    }
    CxxVector::reserve(
        (field_ptr!(transformed_hmtx, buffer)).bind_lvalue(),
        (transformed_size),
    );
    let mut out: Ptr<CxxVector<u8>> = (field_ptr!(transformed_hmtx, buffer));
    ({ WriteBytes_86((out).clone(), (flags.as_pointer()), 1_usize) });
    {
        object!(__begin1, (RandomAccessIterator<u16>), |__begin1| (__begin1
            .clone())
        .write(CxxVector::begin(
            (advance_widths.as_pointer()).bind_lvalue()
        )));
        object!(__end1, (RandomAccessIterator<u16>), |__end1| (__end1
            .clone())
        .write(CxxVector::end((advance_widths.as_pointer()).bind_lvalue())));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut advance_width: u16 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                    .as_pointer()
                    .read());
            ({ WriteUShort_88((out).clone(), (advance_width as i32)) });
        }
    }
    if !(remove_proportional_lsb) {
        {
            object!(__begin2, (RandomAccessIterator<i16>), |__begin2| (__begin2
                .clone())
            .write(CxxVector::begin(
                (proportional_lsbs.as_pointer()).bind_lvalue()
            )));
            object!(__end2, (RandomAccessIterator<i16>), |__end2| (__end2
                .clone())
            .write(CxxVector::end(
                (proportional_lsbs.as_pointer()).bind_lvalue()
            )));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut lsb: i16 =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                        .read());
                ({ WriteUShort_88((out).clone(), (lsb as i32)) });
            }
        }
    }
    if !(remove_monospace_lsb) {
        {
            object!(__begin2, (RandomAccessIterator<i16>), |__begin2| (__begin2
                .clone())
            .write(CxxVector::begin(
                (monospace_lsbs.as_pointer()).bind_lvalue()
            )));
            object!(__end2, (RandomAccessIterator<i16>), |__end2| (__end2
                .clone())
            .write(CxxVector::end((monospace_lsbs.as_pointer()).bind_lvalue())));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut lsb: i16 =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                        .read());
                ({ WriteUShort_88((out).clone(), (lsb as i32)) });
            }
        }
    }
    field!(transformed_hmtx, tag).write((kHmtxTableTag_5.with(|rc| *rc.borrow()) ^ 2155905152_u32));
    field!(transformed_hmtx, flag_byte).write(((1 << 6) as u8));
    field!(transformed_hmtx, length).write(
        ((CxxVector::size((field_ptr!(transformed_hmtx, buffer)).bind_lvalue_const())) as u32),
    );
    let __rhs = CxxVector::data((field_ptr!(transformed_hmtx, buffer)).bind_lvalue());
    field!(transformed_hmtx, data).write(__rhs);
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(40)]
pub struct woff2_WOFF2Params {
    #[offset(0)]
    #[byte_size(32)]
    pub extended_metadata: Vec<i8>,
    #[offset(32)]
    pub brotli_quality: i32,
    #[offset(36)]
    pub allow_transforms: bool,
}
impl woff2_WOFF2Params {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, extended_metadata).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, brotli_quality).write(11);
        field!(this, allow_transforms).write(true);
    }
}
thread_local!(
    pub static kWoff2HeaderSize_93: Value<usize> = Rc::new(RefCell::new(48_usize));
);
thread_local!(
    pub static kWoff2EntrySize_94: Value<usize> = Rc::new(RefCell::new(20_usize));
);
pub fn Compress_95(
    mut data: Ptr<u8>,
    mut len: usize,
    mut result: Ptr<u8>,
    mut result_len: Ptr<u32>,
    mut mode: BrotliEncoderMode,
    mut quality: i32,
) -> bool {
    let compressed_len: Value<usize> = Rc::new(RefCell::new(((result_len.read()) as usize)));
    if (BrotliEncoderCompress(
        (quality),
        (22),
        (mode),
        (len),
        ((data).clone()),
        (compressed_len.as_pointer()),
        ((result).clone()),
    ) == 0)
    {
        return false;
    }
    result_len.write({ ((*compressed_len.borrow()) as u32) });
    return true;
}
pub fn Woff2Compress_96(
    mut data: Ptr<u8>,
    mut len: usize,
    mut result: Ptr<u8>,
    mut result_len: Ptr<u32>,
    mut quality: i32,
) -> bool {
    return ({ Compress_95(data, len, result, result_len, (BROTLI_MODE_FONT), quality) });
}
pub fn TextCompress_97(
    mut data: Ptr<u8>,
    mut len: usize,
    mut result: Ptr<u8>,
    mut result_len: Ptr<u32>,
    mut quality: i32,
) -> bool {
    return ({ Compress_95(data, len, result, result_len, (BROTLI_MODE_TEXT), quality) });
}
pub fn KnownTableIndex_98(mut tag: u32) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 63) {
            'for_body: {
                if (tag
                    == ({
                        let __idx0 = (i) as usize;
                        kKnownTags_8.with(|rc| rc.borrow()[__idx0])
                    }))
                {
                    return i;
                }
            }
            i.prefix_inc();
        }
    }
    return 63;
}
pub fn StoreTableEntry_99(
    table: LvalueRef<Const<woff2_Table>>,
    mut offset: Ptr<usize>,
    mut dst: Ptr<u8>,
) {
    let table = table.as_pointer();
    let mut flag_byte: u8 = (({ (table.with(|__s| __s.flags) & 192_u32) } | {
        (({ KnownTableIndex_98(table.with(|__s| __s.tag)) }) as u32)
    }) as u8);
    elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(flag_byte);
    if (((flag_byte as i32) & 63) == 63) {
        ({ StoreU32_30(table.with(|__s| __s.tag), (offset).clone(), (dst).clone()) });
    }
    ({
        StoreBase128_19(
            (table.with(|__s| __s.src_length) as usize),
            (offset).clone(),
            (dst).clone(),
        )
    });
    if (({ table.with(|__s| __s.flags) } & { kWoff2FlagsTransform_21.with(|rc| *rc.borrow()) })
        != 0_u32)
    {
        ({
            StoreBase128_19(
                (table.with(|__s| __s.transform_length) as usize),
                (offset).clone(),
                (dst).clone(),
            )
        });
    }
}
pub fn TableEntrySize_100(table: LvalueRef<Const<woff2_Table>>) -> usize {
    let table = table.as_pointer();
    let mut flag_byte: u8 = (({ KnownTableIndex_98(table.with(|__s| __s.tag)) }) as u8);
    let mut size: usize = (if (((flag_byte as i32) & 63) != 63) {
        1
    } else {
        5
    } as usize);
    size =
        { (size).wrapping_add(({ Base128Size_18((table.with(|__s| __s.src_length) as usize)) })) };
    if (({ table.with(|__s| __s.flags) } & { kWoff2FlagsTransform_21.with(|rc| *rc.borrow()) })
        != 0_u32)
    {
        size = {
            (size).wrapping_add(
                ({ Base128Size_18((table.with(|__s| __s.transform_length) as usize)) }),
            )
        };
    }
    return size;
}
pub fn ComputeWoff2Length_101(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
    tables: LvalueRef<Const<CxxVector<woff2_Table>>>,
    index_by_tag_offset: ParameterObject<
        Map<(Value<u32>, Value<u32>), (Value<(Value<u32>, Value<u32>)>, Value<u16>)>,
    >,
    mut compressed_data_length: usize,
    mut extended_metadata_length: usize,
) -> usize {
    let index_by_tag_offset = index_by_tag_offset.as_pointer();
    let font_collection = font_collection.as_pointer();
    let tables = tables.as_pointer();
    let mut size: usize = kWoff2HeaderSize_93.with(|rc| *rc.borrow());
    {
        object!(__begin2, (RandomAccessIterator<woff2_Table>), |__begin2| {
            (__begin2.clone()).write(CxxVector::begin_const(
                ((tables).clone()).bind_lvalue_const(),
            ))
        });
        object!(__end2, (RandomAccessIterator<woff2_Table>), |__end2| {
            (__end2.clone()).write(CxxVector::end_const(((tables).clone()).bind_lvalue_const()))
        });
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let table: Ptr<woff2_Table> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            size =
                { (size).wrapping_add(({ TableEntrySize_100(LvalueRef::bind((table).clone())) })) };
        }
    }
    if ({ font_collection.with(|__s| __s.flavor) } == { kTtcFontFlavor_22.with(|rc| *rc.borrow()) })
    {
        size = { (size).wrapping_add(4_usize) };
        size = {
            (size).wrapping_add(
                ({
                    Size255UShort_9(
                        ((CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const()))
                            as u16),
                    )
                }),
            )
        };
        size = {
            ((size as u64).wrapping_add(
                ((4_usize).wrapping_mul(CxxVector::size(
                    (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                )) as u64),
            )) as usize
        };
        {
            object!(__begin3, (RandomAccessIterator<woff2_Font>), |__begin3| {
                (__begin3.clone()).write(CxxVector::begin_const(
                    (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                ))
            });
            object!(__end3, (RandomAccessIterator<woff2_Font>), |__end3| {
                (__end3.clone()).write(CxxVector::end_const(
                    (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                ))
            });
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let font: Ptr<woff2_Font> =
                    Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                size = {
                    (size).wrapping_add(
                        ({
                            Size255UShort_9({ ((((*font.upgrade().deref()).tables).len()) as u16) })
                        }),
                    )
                };
                {
                    object!(
                        __begin4,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__begin4| (__begin4.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin()
                        ))
                    );
                    object!(
                        __end4,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__end4| (__end4.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end()
                        ))
                    );
                    'loop_: for _ in Iterator::new(
                        (__begin4.as_pointer()).bind_lvalue(),
                        (__end4.as_pointer()).bind_lvalue_const(),
                    ) {
                        let entry: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                            Indirection::indirection((__begin4.as_pointer()).bind_lvalue_const())
                                .as_pointer();
                        let table: Ptr<woff2_Font_Table> =
                            (*entry.upgrade().deref()).1.as_pointer();
                        if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0) {
                            continue 'loop_;
                        }
                        let tag_offset: Value<(Value<u32>, Value<u32>)> = Rc::new(RefCell::new((
                            Rc::new(RefCell::new((table.with(|__s| __s.tag)))),
                            Rc::new(RefCell::new((table.with(|__s| __s.offset)))),
                        )));
                        let mut table_index: u16 = (match (tag_offset.as_pointer(),) {
                            (__tmp_0,) => index_by_tag_offset.with_mut(
                                |__v: &mut Map<
                                    (Value<u32>, Value<u32>),
                                    (Value<(Value<u32>, Value<u32>)>, Value<u16>),
                                >| {
                                    __v.subscript((__tmp_0), || 0_u16)
                                },
                            ),
                        }
                        .read());
                        size = { (size).wrapping_add(({ Size255UShort_9(table_index) })) };
                    }
                }
            }
        }
    }
    size = { (size).wrapping_add(compressed_data_length) };
    size = (({ Round4_70((size as u64)) }) as usize);
    size = { (size).wrapping_add(extended_metadata_length) };
    return size;
}
pub fn ComputeUncompressedLength_102(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = font.as_pointer();
    let mut size: usize = ((12 + (16 * (font.with(|__s| __s.num_tables) as i32))) as usize);
    {
        object!(
            __begin2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin2| (__begin2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end2| (__end2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            let table: Ptr<woff2_Font_Table> = (*entry.upgrade().deref()).1.as_pointer();
            if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0) {
                continue 'loop_;
            }
            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                continue 'loop_;
            }
            size =
                { (size).wrapping_add((({ Round4_71(table.with(|__s| __s.length)) }) as usize)) };
        }
    }
    return size;
}
pub fn ComputeUncompressedLength_103(
    font_collection: LvalueRef<Const<woff2_FontCollection>>,
) -> usize {
    let font_collection = font_collection.as_pointer();
    if ({ font_collection.with(|__s| __s.flavor) } != { kTtcFontFlavor_22.with(|rc| *rc.borrow()) })
    {
        return ({
            ComputeUncompressedLength_102(LvalueRef::bind(CxxVector::element_const(
                (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
                (0_usize),
            )))
        });
    }
    let mut size: usize = ({
        CollectionHeaderSize_27(
            font_collection.with(|__s| __s.header_version),
            ((CxxVector::size((field_ptr!(font_collection, fonts)).bind_lvalue_const())) as u32),
        )
    });
    {
        object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
            (__begin2.clone()).write(CxxVector::begin_const(
                (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
            ))
        });
        object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
            (__end2.clone()).write(CxxVector::end_const(
                (field_ptr!(font_collection, fonts)).bind_lvalue_const(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            size = {
                (size).wrapping_add(
                    ({ ComputeUncompressedLength_102(LvalueRef::bind((font).clone())) }),
                )
            };
        }
    }
    return size;
}
pub fn ComputeTotalTransformLength_104(font: LvalueRef<Const<woff2_Font>>) -> usize {
    let font = font.as_pointer();
    let mut total: usize = 0_usize;
    {
        object!(
            __begin2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__begin2| (__begin2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin())
            )
        );
        object!(
            __end2,
            (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
            |__end2| (__end2.clone()).write(
                (field_ptr!(font, tables))
                    .with(|__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end())
            )
        );
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let i: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()).as_pointer();
            let table: Ptr<woff2_Font_Table> = (*i.upgrade().deref()).1.as_pointer();
            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                continue 'loop_;
            }
            if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0)
                || (!(!({
                    woff2_Font::FindTable_3(
                        LvalueRef::bind((font).clone()),
                        (table.with(|__s| __s.tag) ^ 2155905152_u32),
                    )
                })
                .is_null()))
            {
                total = { (total).wrapping_add((table.with(|__s| __s.length) as usize)) };
            }
        }
    }
    return total;
}
pub fn MaxWOFF2CompressedSize_105(mut data: Ptr<u8>, mut length: usize) -> usize {
    return {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            MaxWOFF2CompressedSize_106(data, length, LvalueRef::bind(__tmp_1.as_pointer()))
        })
    };
}
pub fn MaxWOFF2CompressedSize_106(
    mut data: Ptr<u8>,
    mut length: usize,
    extended_metadata: LvalueRef<Const<Vec<i8>>>,
) -> usize {
    let extended_metadata = extended_metadata.as_pointer();
    return (((length).wrapping_add(1024_usize) as u64)
        .wrapping_add((((*extended_metadata.upgrade().deref()).len() - 1) as u64))
        as usize);
}
pub fn CompressedBufferSize_107(mut original_size: u32) -> u32 {
    return (((1.2_f64 * (original_size as f64)) + 10240_f64) as u32);
}
pub fn TransformFontCollection_108(mut font_collection: Ptr<woff2_FontCollection>) -> bool {
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection, fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            if !({ TransformGlyfAndLocaTables_91((font).clone()) }) {
                fprintf!(libcc2rs::c_stderr(), b"glyf/loca transformation failed.\n");
                return false;
            }
        }
    }
    return true;
}
pub fn ConvertTTFToWOFF2_109(
    mut data: Ptr<u8>,
    mut length: usize,
    mut result: Ptr<u8>,
    mut result_length: Ptr<usize>,
) -> bool {
    object!(params, woff2_WOFF2Params::constructor_1());
    return ({
        ConvertTTFToWOFF2_110(
            data,
            length,
            result,
            result_length,
            LvalueRef::bind(params.as_pointer()),
        )
    });
}
pub fn ConvertTTFToWOFF2_110(
    mut data: Ptr<u8>,
    mut length: usize,
    mut result: Ptr<u8>,
    mut result_length: Ptr<usize>,
    params: LvalueRef<Const<woff2_WOFF2Params>>,
) -> bool {
    let params = params.as_pointer();
    object!(font_collection, woff2_FontCollection::constructor_1());
    if !({ ReadFontCollection_37((data).clone(), length, (font_collection.as_pointer())) }) {
        fprintf!(libcc2rs::c_stderr(), b"Parsing of the input font failed.\n");
        return false;
    }
    if !({ NormalizeFontCollection_82((font_collection.as_pointer())) }) {
        return false;
    }
    if (params.with(|__s| __s.allow_transforms))
        && (!({ TransformFontCollection_108((font_collection.as_pointer())) }))
    {
        return false;
    } else {
        {
            object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
                (__begin2.clone()).write(CxxVector::begin(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
                ))
            });
            object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
                (__end2.clone()).write(CxxVector::end(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
                ))
            });
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let font: Ptr<woff2_Font> =
                    Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                let mut glyf_table: Ptr<woff2_Font_Table> = ({
                    woff2_Font::FindTable_2(
                        LvalueRef::bind((font).clone()),
                        kGlyfTableTag_0.with(|rc| *rc.borrow()),
                    )
                });
                let mut loca_table: Ptr<woff2_Font_Table> = ({
                    woff2_Font::FindTable_2(
                        LvalueRef::bind((font).clone()),
                        kLocaTableTag_2.with(|rc| *rc.borrow()),
                    )
                });
                if !(glyf_table).is_null() {
                    field!(glyf_table, flag_byte)
                        .write({ ((glyf_table.with(|__s| __s.flag_byte) as i32) | 192) as u8 });
                }
                if !(loca_table).is_null() {
                    field!(loca_table, flag_byte)
                        .write({ ((loca_table.with(|__s| __s.flag_byte) as i32) | 192) as u8 });
                }
            }
        }
    }
    let mut total_transform_length: usize = 0_usize;
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            total_transform_length = {
                (total_transform_length).wrapping_add(
                    ({ ComputeTotalTransformLength_104(LvalueRef::bind((font).clone())) }),
                )
            };
        }
    }
    let mut compression_buffer_size: usize =
        (({ CompressedBufferSize_107((total_transform_length as u32)) }) as usize);
    object!(compression_buf, (CxxVector<u8>), |compression_buf| {
        Constructor::constructor((compression_buf.clone()), ((compression_buffer_size),))
    });
    let total_compressed_length: Value<u32> =
        Rc::new(RefCell::new((compression_buffer_size as u32)));
    object!(transform_buf, (CxxVector<u8>), |transform_buf| {
        Constructor::constructor((transform_buf.clone()), ((total_transform_length),))
    });
    let transform_offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                temporary!(__tmp_2: Value<CxxVector<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __range2: Ptr<CxxVector<u32>> = temporary!(
                    __tmp_2,
                    ({
                        woff2_Font::OutputOrderedTags(
                            LvalueRef::bind((font).clone()),
                            __tmp_2.as_pointer(),
                        )
                    })
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin(((__range2).clone()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end(((__range2).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let tag: Value<u32> = Rc::new(RefCell::new(
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .read()),
                    ));
                    let original: Ptr<woff2_Font_Table> = ({
                        ((*font.upgrade().deref()).tables)
                            .get(&(tag.as_pointer()))
                            .expect("out of range!")
                            .borrow()
                            .1
                            .as_pointer()
                    });
                    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((original).clone())) }) {
                        continue 'loop_;
                    }
                    if (((*tag.borrow()) & 2155905152_u32) != 0) {
                        continue 'loop_;
                    }
                    let mut table_to_store: Ptr<woff2_Font_Table> = ({
                        woff2_Font::FindTable_3(LvalueRef::bind((font).clone()), {
                            ((*tag.borrow()) ^ 2155905152_u32)
                        })
                    });
                    if (table_to_store).is_null() {
                        table_to_store = (original).clone();
                    }
                    ({
                        StoreBytes_32(
                            table_to_store.with(|__s| __s.data.clone()),
                            (table_to_store.with(|__s| __s.length) as usize),
                            (transform_offset.as_pointer()),
                            (CxxVector::element(
                                (transform_buf.as_pointer()).bind_lvalue(),
                                (0_usize),
                            )),
                        )
                    });
                }
            }
        }
    }
    if !({
        Woff2Compress_96(
            CxxVector::data((transform_buf.as_pointer()).bind_lvalue()),
            total_transform_length,
            (CxxVector::element((compression_buf.as_pointer()).bind_lvalue(), (0_usize))),
            (total_compressed_length.as_pointer()),
            params.with(|__s| __s.brotli_quality),
        )
    }) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Compression of combined table failed.\n"
        );
        return false;
    }
    fprintf!(
        libcc2rs::c_stderr(),
        b"Compressed %zu to %u.\n",
        total_transform_length,
        (*total_compressed_length.borrow())
    );
    let compressed_metadata_buf_length: Value<u32> = Rc::new(RefCell::new(
        ({
            CompressedBufferSize_107({
                ((((*params.upgrade().deref()).extended_metadata).len() - 1) as u32)
            })
        }),
    ));
    object!(
        compressed_metadata_buf,
        (CxxVector<u8>),
        |compressed_metadata_buf| Constructor::constructor(
            (compressed_metadata_buf.clone()),
            (({ ((*compressed_metadata_buf_length.borrow()) as usize) }),)
        )
    );
    if ((((*params.upgrade().deref()).extended_metadata).len() - 1) > 0_usize) {
        if !({
            TextCompress_97(
                (field_ref!(params, extended_metadata).decay()).reinterpret_cast::<u8>(),
                { (((*params.upgrade().deref()).extended_metadata).len() - 1) },
                CxxVector::data((compressed_metadata_buf.as_pointer()).bind_lvalue()),
                (compressed_metadata_buf_length.as_pointer()),
                params.with(|__s| __s.brotli_quality),
            )
        }) {
            fprintf!(
                libcc2rs::c_stderr(),
                b"Compression of extended metadata failed.\n"
            );
            return false;
        }
    } else {
        (*compressed_metadata_buf_length.borrow_mut()) = 0_u32;
    }
    object!(tables, (CxxVector<woff2_Table>), |tables| {
        DefaultConstructible::default_constructor((tables.clone()))
    });
    let index_by_tag_offset: Value<
        Map<(Value<u32>, Value<u32>), (Value<(Value<u32>, Value<u32>)>, Value<u16>)>,
    > = Rc::new(RefCell::new(Map::new()));
    let _dtor_index_by_tag_offset = std::mem::DropGuard::new(index_by_tag_offset.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        object!(__begin1, (RandomAccessIterator<woff2_Font>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        object!(__end1, (RandomAccessIterator<woff2_Font>), |__end1| {
            (__end1.clone()).write(CxxVector::end(
                (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
            ))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let font: Ptr<woff2_Font> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            {
                temporary!(__tmp_3: Value<CxxVector<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                let __range2: Ptr<CxxVector<u32>> = temporary!(
                    __tmp_3,
                    ({
                        woff2_Font::OutputOrderedTags(
                            LvalueRef::bind((font).clone()),
                            __tmp_3.as_pointer(),
                        )
                    })
                );
                object!(__begin2, (RandomAccessIterator<u32>), |__begin2| (__begin2
                    .clone())
                .write(CxxVector::begin(((__range2).clone()).bind_lvalue())));
                object!(__end2, (RandomAccessIterator<u32>), |__end2| (__end2
                    .clone())
                .write(CxxVector::end(((__range2).clone()).bind_lvalue())));
                'loop_: for _ in Iterator::new(
                    (__begin2.as_pointer()).bind_lvalue(),
                    (__end2.as_pointer()).bind_lvalue_const(),
                ) {
                    let tag: Value<u32> = Rc::new(RefCell::new(
                        (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .read()),
                    ));
                    let src_table: Ptr<woff2_Font_Table> = ({
                        ((*font.upgrade().deref()).tables)
                            .get(&(tag.as_pointer()))
                            .expect("out of range!")
                            .borrow()
                            .1
                            .as_pointer()
                    });
                    if ({ woff2_Font_Table::IsReused(LvalueRef::bind((src_table).clone())) }) {
                        continue 'loop_;
                    }
                    let tag_offset: Value<(Value<u32>, Value<u32>)> = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((src_table.with(|__s| __s.tag)))),
                        Rc::new(RefCell::new((src_table.with(|__s| __s.offset)))),
                    )));
                    if {
                        temporary!(__tmp_4: Value<BidirectionalIterator<(Value<(Value<u32>, Value<u32>)>, Value<u16>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_5: Value<BidirectionalIterator<(Value<(Value<u32>, Value<u32>)>, Value<u16>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Cpp17EqualityComparable::is_equal(
                            (temporary!(
                                __tmp_4,
                                (__tmp_4.as_pointer()).write(
                                    (index_by_tag_offset.as_pointer()).with(
                                        |__m: &Map<
                                            (Value<u32>, Value<u32>),
                                            (Value<(Value<u32>, Value<u32>)>, Value<u16>),
                                        >| __m
                                            .find(&(tag_offset.as_pointer()))
                                    )
                                )
                            ))
                            .bind_lvalue_const(),
                            (temporary!(
                                __tmp_5,
                                (__tmp_5.as_pointer()).write(
                                    (index_by_tag_offset.as_pointer()).with(
                                        |__m: &Map<
                                            (Value<u32>, Value<u32>),
                                            (Value<(Value<u32>, Value<u32>)>, Value<u16>),
                                        >| __m.end()
                                    )
                                )
                            ))
                            .bind_lvalue_const(),
                        )
                    } {
                        match (tag_offset.as_pointer(),) {
                            (__tmp_6,) => {
                                ({
                                    (*index_by_tag_offset.borrow_mut())
                                        .subscript((__tmp_6), || 0_u16)
                                })
                            }
                        }
                        .write(
                            ((CxxVector::size((tables.as_pointer()).bind_lvalue_const())) as u16),
                        );
                    } else {
                        return false;
                    }
                    let table: Value<woff2_Table> = Rc::new(RefCell::new(<woff2_Table>::default()));
                    (*table.borrow_mut()).tag = src_table.with(|__s| __s.tag);
                    (*table.borrow_mut()).flags = (src_table.with(|__s| __s.flag_byte) as u32);
                    (*table.borrow_mut()).src_length = src_table.with(|__s| __s.length);
                    (*table.borrow_mut()).transform_length = src_table.with(|__s| __s.length);
                    let mut transformed_data: Ptr<u8> = src_table.with(|__s| __s.data.clone());
                    let mut transformed_table: Ptr<woff2_Font_Table> = ({
                        woff2_Font::FindTable_3(
                            LvalueRef::bind((font).clone()),
                            (src_table.with(|__s| __s.tag) ^ 2155905152_u32),
                        )
                    });
                    if !((transformed_table).is_null()) {
                        (*table.borrow_mut()).flags =
                            (transformed_table.with(|__s| __s.flag_byte) as u32);
                        (*table.borrow_mut()).flags |=
                            kWoff2FlagsTransform_21.with(|rc| *rc.borrow());
                        (*table.borrow_mut()).transform_length =
                            transformed_table.with(|__s| __s.length);
                        transformed_data = transformed_table.with(|__s| __s.data.clone());
                    }
                    CxxVector::push_back(
                        (tables.as_pointer()).bind_lvalue(),
                        (table.as_pointer()).bind_lvalue_const(),
                    );
                }
            }
        }
    }
    let mut woff2_length: usize = {
        temporary!(__tmp_7: Value<Map<(Value<u32>, Value<u32>), (Value<(Value<u32>, Value<u32>)>, Value<u16>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_7,
                CopyConstructible::copy_constructor(
                    (__tmp_7.as_pointer()),
                    (index_by_tag_offset.as_pointer()).bind_lvalue_const()
                )
            );
            ComputeWoff2Length_101(
                LvalueRef::bind(font_collection.as_pointer()),
                LvalueRef::bind(tables.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                { ((*total_compressed_length.borrow()) as usize) },
                { ((*compressed_metadata_buf_length.borrow()) as usize) },
            )
        })
    };
    if ({ woff2_length } > { (result_length.read()) }) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Result allocation was too small (%zd vs %zd bytes).\n",
            (result_length.read()),
            woff2_length
        );
        return false;
    }
    result_length.write(woff2_length);
    let offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    ({
        StoreU32_30(
            kWoff2Signature_20.with(|rc| *rc.borrow()),
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    if ({ (*font_collection.borrow()).flavor } != kTtcFontFlavor_22.with(|rc| *rc.borrow())) {
        ({
            StoreU32_30(
                CxxVector::element(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
                    (0_usize),
                )
                .with(|__s| __s.flavor),
                (offset.as_pointer()),
                (result).clone(),
            )
        });
    } else {
        ({
            StoreU32_30(
                kTtcFontFlavor_22.with(|rc| *rc.borrow()),
                (offset.as_pointer()),
                (result).clone(),
            )
        });
    }
    ({
        StoreU32_30(
            (woff2_length as u32),
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    ({
        Store16_31(
            ((CxxVector::size((tables.as_pointer()).bind_lvalue_const())) as i32),
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    ({ Store16_31(0, (offset.as_pointer()), (result).clone()) });
    ({
        StoreU32_30(
            (({ ComputeUncompressedLength_103(LvalueRef::bind(font_collection.as_pointer())) })
                as u32),
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    ({
        StoreU32_30(
            { (*total_compressed_length.borrow()) },
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    ({ Store16_31(1, (offset.as_pointer()), (result).clone()) });
    ({ Store16_31(0, (offset.as_pointer()), (result).clone()) });
    if ((*compressed_metadata_buf_length.borrow()) > 0_u32) {
        ({
            StoreU32_30(
                {
                    (((woff2_length)
                        .wrapping_sub(((*compressed_metadata_buf_length.borrow()) as usize)))
                        as u32)
                },
                (offset.as_pointer()),
                (result).clone(),
            )
        });
        ({
            StoreU32_30(
                { (*compressed_metadata_buf_length.borrow()) },
                (offset.as_pointer()),
                (result).clone(),
            )
        });
        ({
            StoreU32_30(
                { ((((*params.upgrade().deref()).extended_metadata).len() - 1) as u32) },
                (offset.as_pointer()),
                (result).clone(),
            )
        });
    } else {
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (result).clone()) });
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (result).clone()) });
        ({ StoreU32_30(0_u32, (offset.as_pointer()), (result).clone()) });
    }
    ({ StoreU32_30(0_u32, (offset.as_pointer()), (result).clone()) });
    ({ StoreU32_30(0_u32, (offset.as_pointer()), (result).clone()) });
    {
        object!(__begin1, (RandomAccessIterator<woff2_Table>), |__begin1| {
            (__begin1.clone()).write(CxxVector::begin((tables.as_pointer()).bind_lvalue()))
        });
        object!(__end1, (RandomAccessIterator<woff2_Table>), |__end1| {
            (__end1.clone()).write(CxxVector::end((tables.as_pointer()).bind_lvalue()))
        });
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let table: Ptr<woff2_Table> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            ({
                StoreTableEntry_99(
                    LvalueRef::bind((table).clone()),
                    (offset.as_pointer()),
                    (result).clone(),
                )
            });
        }
    }
    if ({ (*font_collection.borrow()).flavor } == kTtcFontFlavor_22.with(|rc| *rc.borrow())) {
        ({
            StoreU32_30(
                { (*font_collection.borrow()).header_version },
                (offset.as_pointer()),
                (result).clone(),
            )
        });
        ({
            Store255UShort_11(
                ((CxxVector::size(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue_const(),
                )) as i32),
                (offset.as_pointer()),
                (result).clone(),
            )
        });
        {
            object!(__begin2, (RandomAccessIterator<woff2_Font>), |__begin2| {
                (__begin2.clone()).write(CxxVector::begin(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
                ))
            });
            object!(__end2, (RandomAccessIterator<woff2_Font>), |__end2| {
                (__end2.clone()).write(CxxVector::end(
                    (field_ptr!(font_collection.as_pointer(), fonts)).bind_lvalue(),
                ))
            });
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let font: Ptr<woff2_Font> =
                    Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const())
                        .as_pointer();
                let mut num_tables: u16 = 0_u16;
                {
                    object!(
                        __begin3,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__begin3| (__begin3.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin()
                        ))
                    );
                    object!(
                        __end3,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__end3| (__end3.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end()
                        ))
                    );
                    'loop_: for _ in Iterator::new(
                        (__begin3.as_pointer()).bind_lvalue(),
                        (__end3.as_pointer()).bind_lvalue_const(),
                    ) {
                        let entry: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                            Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                                .as_pointer();
                        let table: Ptr<woff2_Font_Table> =
                            (*entry.upgrade().deref()).1.as_pointer();
                        if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0) {
                            continue 'loop_;
                        }
                        num_tables.postfix_inc();
                    }
                }
                ({
                    Store255UShort_11((num_tables as i32), (offset.as_pointer()), (result).clone())
                });
                ({
                    StoreU32_30(
                        font.with(|__s| __s.flavor),
                        (offset.as_pointer()),
                        (result).clone(),
                    )
                });
                {
                    object!(
                        __begin3,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__begin3| (__begin3.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.begin()
                        ))
                    );
                    object!(
                        __end3,
                        (BidirectionalIterator<(Value<u32>, Value<woff2_Font_Table>)>),
                        |__end3| (__end3.clone()).write((field_ptr!(font, tables)).with(
                            |__m: &Map<u32, (Value<u32>, Value<woff2_Font_Table>)>| __m.end()
                        ))
                    );
                    'loop_: for _ in Iterator::new(
                        (__begin3.as_pointer()).bind_lvalue(),
                        (__end3.as_pointer()).bind_lvalue_const(),
                    ) {
                        let entry: Ptr<(Value<u32>, Value<woff2_Font_Table>)> =
                            Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const())
                                .as_pointer();
                        let table: Ptr<woff2_Font_Table> =
                            (*entry.upgrade().deref()).1.as_pointer();
                        if ((table.with(|__s| __s.tag) & 2155905152_u32) != 0) {
                            continue 'loop_;
                        }
                        let mut table_offset: u32 =
                            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                                table
                                    .with(|__s| __s.reuse_of.clone())
                                    .with(|__s| __s.offset)
                            } else {
                                table.with(|__s| __s.offset)
                            };
                        let mut table_length: u32 =
                            if ({ woff2_Font_Table::IsReused(LvalueRef::bind((table).clone())) }) {
                                table
                                    .with(|__s| __s.reuse_of.clone())
                                    .with(|__s| __s.length)
                            } else {
                                table.with(|__s| __s.length)
                            };
                        let tag_offset: Value<(Value<u32>, Value<u32>)> = Rc::new(RefCell::new((
                            Rc::new(RefCell::new((table.with(|__s| __s.tag)))),
                            Rc::new(RefCell::new((table_offset))),
                        )));
                        if {
                            temporary!(__tmp_8: Value<BidirectionalIterator<(Value<(Value<u32>, Value<u32>)>, Value<u16>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_9: Value<BidirectionalIterator<(Value<(Value<u32>, Value<u32>)>, Value<u16>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            Cpp17EqualityComparable::is_equal(
                                (temporary!(
                                    __tmp_8,
                                    (__tmp_8.as_pointer()).write(
                                        (index_by_tag_offset.as_pointer()).with(
                                            |__m: &Map<
                                                (Value<u32>, Value<u32>),
                                                (Value<(Value<u32>, Value<u32>)>, Value<u16>),
                                            >| __m
                                                .find(&(tag_offset.as_pointer()))
                                        )
                                    )
                                ))
                                .bind_lvalue_const(),
                                (temporary!(
                                    __tmp_9,
                                    (__tmp_9.as_pointer()).write(
                                        (index_by_tag_offset.as_pointer()).with(
                                            |__m: &Map<
                                                (Value<u32>, Value<u32>),
                                                (Value<(Value<u32>, Value<u32>)>, Value<u16>),
                                            >| __m
                                                .end()
                                        )
                                    )
                                ))
                                .bind_lvalue_const(),
                            )
                        } {
                            fprintf!(
                                libcc2rs::c_stderr(),
                                b"Missing table index for offset 0x%08x\n",
                                table_offset
                            );
                            return false;
                        }
                        let mut index: u16 = (match (tag_offset.as_pointer(),) {
                            (__tmp_10,) => {
                                ({
                                    (*index_by_tag_offset.borrow_mut())
                                        .subscript((__tmp_10), || 0_u16)
                                })
                            }
                        }
                        .read());
                        ({
                            Store255UShort_11(
                                (index as i32),
                                (offset.as_pointer()),
                                (result).clone(),
                            )
                        });
                    }
                }
            }
        }
    }
    ({
        StoreBytes_32(
            (CxxVector::element((compression_buf.as_pointer()).bind_lvalue(), (0_usize))),
            { ((*total_compressed_length.borrow()) as usize) },
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    let __rhs = (({ Round4_70({ ((*offset.borrow()) as u64) }) }) as usize);
    (*offset.borrow_mut()) = __rhs;
    ({
        StoreBytes_32(
            CxxVector::data((compressed_metadata_buf.as_pointer()).bind_lvalue()),
            { ((*compressed_metadata_buf_length.borrow()) as usize) },
            (offset.as_pointer()),
            (result).clone(),
        )
    });
    if ({ (result_length.read()) } != { (*offset.borrow()) }) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Mismatch between computed and actual length (%zd vs %zd)\n",
            (result_length.read()),
            (*offset.borrow())
        );
        return false;
    }
    return true;
}
pub fn GetFileContent_111(__return: Ptr<Vec<i8>>, filename: ParameterObject<Vec<i8>>) {
    let filename = filename.as_pointer();
    let ifs: Value<::std::fs::File> = Rc::new(RefCell::new(
        (filename.decay())
            .with_c_os_str(|__path| ::std::fs::File::open(__path))
            .expect("Failed to open file"),
    ));
    let _dtor_ifs = std::mem::DropGuard::new(ifs.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
pub fn SetFileContents_112(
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
    let _dtor_ofs = std::mem::DropGuard::new(ofs.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_0 = { (ofs.as_pointer()).bind_lvalue().as_pointer() };
            let __it = (temporary!(
                __tmp_1,
                CopyConstructible::copy_constructor(
                    (__tmp_1.as_pointer()),
                    ((start).clone()).bind_lvalue_const()
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_2,
                CopyConstructible::copy_constructor(
                    (__tmp_2.as_pointer()),
                    ((end).clone()).bind_lvalue_const()
                )
            ))
            .bind_parameter_object();
            let mut __bytes: Vec<u8> = Vec::new();
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                __bytes.push(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                        .as_pointer()
                        .read() as u8,
                );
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
    let _dtor_filename = std::mem::DropGuard::new(filename.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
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
        (Ptr::<i8>::from_string_literal(b".woff2")).with_c_str(|__s| __tmp2.extend_from_slice(__s));
        __tmp2.push(0);
        __tmp2
    }));
    let _dtor_outfilename = std::mem::DropGuard::new(outfilename.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    fprintf!(
        libcc2rs::c_stdout(),
        b"Processing %s => %s\n",
        (filename.decay()),
        (outfilename.decay())
    );
    object!(input, (Vec<i8>), |input| {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new((*filename.borrow()).clone())));
            GetFileContent_111(input.clone(), ParameterObject::bind(__tmp_4.as_pointer()))
        })
    });
    let mut input_data: Ptr<u8> = (input.decay()).reinterpret_cast::<u8>();
    let output_size: Value<usize> = Rc::new(RefCell::new(
        ({ MaxWOFF2CompressedSize_105((input_data).clone(), { ((*input.borrow()).len() - 1) }) }),
    ));
    let output: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![(0_i8); ({ (*output_size.borrow()) }) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect(),
    ));
    let _dtor_output = std::mem::DropGuard::new(output.clone(), |__p| {
        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.as_pointer()))
    });
    let mut output_data: Ptr<u8> = (output.decay().offset(0_usize)).reinterpret_cast::<u8>();
    object!(params, woff2_WOFF2Params::constructor_1());
    if !({
        ConvertTTFToWOFF2_110(
            (input_data).clone(),
            { ((*input.borrow()).len() - 1) },
            (output_data).clone(),
            (output_size.as_pointer()),
            LvalueRef::bind(params.as_pointer()),
        )
    }) {
        fprintf!(libcc2rs::c_stderr(), b"Compression failed.\n");
        return 1;
    }
    output.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize(({ (*output_size.borrow()) }) as usize, 0);
        (*__b0).push(0)
    });
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5 = Rc::new(RefCell::new((*outfilename.borrow()).clone())));
            temporary!(
                __tmp_6,
                (__tmp_6.as_pointer()).write(RandomAccessIterator::Vec((output.decay())))
            );
            temporary!(
                __tmp_7,
                (__tmp_7.as_pointer()).write(RandomAccessIterator::Vec((output.decay()).to_last()))
            );
            SetFileContents_112(
                ParameterObject::bind(__tmp_5.as_pointer()),
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
            )
        })
    };
    return 0;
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
    let _ = kFLAG_ONCURVE_49.with(|_| ());
    let _ = kFLAG_XSHORT_50.with(|_| ());
    let _ = kFLAG_YSHORT_51.with(|_| ());
    let _ = kFLAG_REPEAT_52.with(|_| ());
    let _ = kFLAG_XREPEATSIGN_53.with(|_| ());
    let _ = kFLAG_YREPEATSIGN_54.with(|_| ());
    let _ = kFLAG_OVERLAP_SIMPLE_55.with(|_| ());
    let _ = kFLAG_ARG_1_AND_2_ARE_WORDS_56.with(|_| ());
    let _ = kFLAG_WE_HAVE_A_SCALE_57.with(|_| ());
    let _ = kFLAG_MORE_COMPONENTS_58.with(|_| ());
    let _ = kFLAG_WE_HAVE_AN_X_AND_Y_SCALE_59.with(|_| ());
    let _ = kFLAG_WE_HAVE_A_TWO_BY_TWO_60.with(|_| ());
    let _ = kFLAG_WE_HAVE_INSTRUCTIONS_61.with(|_| ());
    let _ = FLAG_ARG_1_AND_2_ARE_WORDS_83.with(|_| ());
    let _ = FLAG_WE_HAVE_INSTRUCTIONS_84.with(|_| ());
    let _ = FLAG_OVERLAP_SIMPLE_BITMAP_85.with(|_| ());
    let _ = kWoff2HeaderSize_93.with(|_| ());
    let _ = kWoff2EntrySize_94.with(|_| ());
}

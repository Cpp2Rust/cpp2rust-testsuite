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
pub fn GetFileContent_49(__return: Ptr<Vec<i8>>, filename: ParameterObject<Vec<i8>>) {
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
pub fn SetFileContents_50(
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
pub fn PrintTag_51(__return: Ptr<Vec<i8>>, mut tag: i32) {
    if (((tag as u32) & 2155905152_u32) != 0) {
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"_xfm")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    let printable: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (((tag >> 24) & 255) as i8),
        (((tag >> 16) & 255) as i8),
        (((tag >> 8) & 255) as i8),
        ((tag & 255) as i8),
    ])));
    __return.write({
        let mut __v = Vec::with_capacity((4_usize) + 1);
        (printable.decay()).with_slice((4_usize), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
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
            GetFileContent_49(input.clone(), ParameterObject::bind(__tmp_4.as_pointer()))
        })
    });
    object!(
        file,
        woff2_Buffer::constructor_1((input.decay()).reinterpret_cast::<u8>(), {
            ((*input.borrow()).len() - 1)
        })
    );
    printf!(b"WOFF2Header\n");
    let signature: Value<u32> = Rc::new(RefCell::new(0_u32));
    let flavor: Value<u32> = Rc::new(RefCell::new(0_u32));
    let length: Value<u32> = Rc::new(RefCell::new(0_u32));
    let totalSfntSize: Value<u32> = Rc::new(RefCell::new(0_u32));
    let totalCompressedSize: Value<u32> = Rc::new(RefCell::new(0_u32));
    let metaOffset: Value<u32> = Rc::new(RefCell::new(0_u32));
    let metaLength: Value<u32> = Rc::new(RefCell::new(0_u32));
    let metaOrigLength: Value<u32> = Rc::new(RefCell::new(0_u32));
    let privOffset: Value<u32> = Rc::new(RefCell::new(0_u32));
    let privLength: Value<u32> = Rc::new(RefCell::new(0_u32));
    let num_tables: Value<u16> = Rc::new(RefCell::new(0_u16));
    let reserved: Value<u16> = Rc::new(RefCell::new(0_u16));
    let major: Value<u16> = Rc::new(RefCell::new(0_u16));
    let minor: Value<u16> = Rc::new(RefCell::new(0_u16));
    if !({ woff2_Buffer::ReadU32(LvalueRef::bind(file.as_pointer()), (signature.as_pointer())) }) {
        return 1;
    }
    if !({ woff2_Buffer::ReadU32(LvalueRef::bind(file.as_pointer()), (flavor.as_pointer())) }) {
        return 1;
    }
    if !({ woff2_Buffer::ReadU32(LvalueRef::bind(file.as_pointer()), (length.as_pointer())) }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU16(
            LvalueRef::bind(file.as_pointer()),
            (num_tables.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({ woff2_Buffer::ReadU16(LvalueRef::bind(file.as_pointer()), (reserved.as_pointer())) }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (totalSfntSize.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (totalCompressedSize.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({ woff2_Buffer::ReadU16(LvalueRef::bind(file.as_pointer()), (major.as_pointer())) }) {
        return 1;
    }
    if !({ woff2_Buffer::ReadU16(LvalueRef::bind(file.as_pointer()), (minor.as_pointer())) }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (metaOffset.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (metaLength.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (metaOrigLength.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (privOffset.as_pointer()),
        )
    }) {
        return 1;
    }
    if !({
        woff2_Buffer::ReadU32(
            LvalueRef::bind(file.as_pointer()),
            (privLength.as_pointer()),
        )
    }) {
        return 1;
    }
    if ((*signature.borrow()) != 2001684018_u32) {
        printf!(b"Invalid signature: %08x\n", (*signature.borrow()));
        return 1;
    }
    printf!(b"signature           0x%08x\n", (*signature.borrow()));
    printf!(b"flavor              0x%08x\n", (*flavor.borrow()));
    printf!(b"length              %d\n", (*length.borrow()));
    printf!(b"numTables           %d\n", ((*num_tables.borrow()) as i32));
    printf!(b"reserved            %d\n", ((*reserved.borrow()) as i32));
    printf!(b"totalSfntSize       %d\n", (*totalSfntSize.borrow()));
    printf!(b"totalCompressedSize %d\n", (*totalCompressedSize.borrow()));
    printf!(b"majorVersion        %d\n", ((*major.borrow()) as i32));
    printf!(b"minorVersion        %d\n", ((*minor.borrow()) as i32));
    printf!(b"metaOffset          %d\n", (*metaOffset.borrow()));
    printf!(b"metaLength          %d\n", (*metaLength.borrow()));
    printf!(b"metaOrigLength      %d\n", (*metaOrigLength.borrow()));
    printf!(b"privOffset          %d\n", (*privOffset.borrow()));
    printf!(b"privLength          %d\n", (*privLength.borrow()));
    object!(table_tags, (CxxVector<u32>), |table_tags| {
        DefaultConstructible::default_constructor((table_tags.clone()))
    });
    printf!(
        b"TableDirectory starts at +%zu\n",
        ({ woff2_Buffer::offset(LvalueRef::bind(file.as_pointer()),) })
    );
    printf!(b"Entry offset flags tag  origLength txLength\n");
    {
        let mut i: i32 = 0;
        'loop_: while (i < ((*num_tables.borrow()) as i32)) {
            'for_body: {
                let mut offset: usize =
                    ({ woff2_Buffer::offset(LvalueRef::bind(file.as_pointer())) });
                let flags: Value<u8> = Rc::new(RefCell::new(0_u8));
                let tag: Value<u32> = Rc::new(RefCell::new(0_u32));
                let origLength: Value<u32> = Rc::new(RefCell::new(0_u32));
                let transformLength: Value<u32> = Rc::new(RefCell::new(0_u32));
                if !({
                    woff2_Buffer::ReadU8(LvalueRef::bind(file.as_pointer()), (flags.as_pointer()))
                }) {
                    return 1;
                }
                if ((((*flags.borrow()) as i32) & 63) == 63) {
                    if !({
                        woff2_Buffer::ReadU32(
                            LvalueRef::bind(file.as_pointer()),
                            (tag.as_pointer()),
                        )
                    }) {
                        return 1;
                    }
                } else {
                    (*tag.borrow_mut()) = ({
                        let __idx0 = (((*flags.borrow()) as i32) & 63) as usize;
                        kKnownTags_8.with(|rc| rc.borrow()[__idx0])
                    });
                }
                CxxVector::push_back(
                    (table_tags.as_pointer()).bind_lvalue(),
                    (tag.as_pointer()).bind_lvalue_const(),
                );
                if !({ ReadBase128_17((file.as_pointer()), (origLength.as_pointer())) }) {
                    return 1;
                }
                {
                    temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    printf!(
                        b"%5d %6zu  0x%02x %s %10d",
                        i,
                        offset,
                        ((*flags.borrow()) as i32),
                        (temporary!(
                            __tmp_5,
                            ({ PrintTag_51(__tmp_5.as_pointer(), { ((*tag.borrow()) as i32) },) })
                        )
                        .decay()),
                        (*origLength.borrow())
                    )
                };
                let mut xform_version: u8 = (((((*flags.borrow()) as i32) >> 6) & 3) as u8);
                if ((*tag.borrow()) == kGlyfTableTag_0.with(|rc| *rc.borrow()))
                    || ((*tag.borrow()) == kLocaTableTag_2.with(|rc| *rc.borrow()))
                {
                    if ((xform_version as i32) == 0) {
                        if !({
                            ReadBase128_17((file.as_pointer()), (transformLength.as_pointer()))
                        }) {
                            return 1;
                        }
                        printf!(b" %8d", (*transformLength.borrow()));
                    }
                } else if ((xform_version as i32) > 0) {
                    if !({ ReadBase128_17((file.as_pointer()), (transformLength.as_pointer())) }) {
                        return 1;
                    }
                    printf!(b" %8d", (*transformLength.borrow()));
                }
                printf!(b"\n");
            }
            i.postfix_inc();
        }
    }
    if ((*flavor.borrow()) == kTtcFontFlavor_22.with(|rc| *rc.borrow())) {
        let version: Value<u32> = Rc::new(RefCell::new(0_u32));
        let numFonts: Value<u32> = Rc::new(RefCell::new(0_u32));
        if !({ woff2_Buffer::ReadU32(LvalueRef::bind(file.as_pointer()), (version.as_pointer())) })
        {
            return 1;
        }
        if !({ Read255UShort_12((file.as_pointer()), (numFonts.as_pointer())) }) {
            return 1;
        }
        printf!(
            b"CollectionHeader 0x%08x %d fonts\n",
            (*version.borrow()),
            (*numFonts.borrow())
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i as u32) < (*numFonts.borrow())) {
                'for_body: {
                    let numTables: Value<u32> = Rc::new(RefCell::new(0_u32));
                    let flavor: Value<u32> = Rc::new(RefCell::new(0_u32));
                    if !({ Read255UShort_12((file.as_pointer()), (numTables.as_pointer())) }) {
                        return 1;
                    }
                    if !({
                        woff2_Buffer::ReadU32(
                            LvalueRef::bind(file.as_pointer()),
                            (flavor.as_pointer()),
                        )
                    }) {
                        return 1;
                    }
                    printf!(
                        b"CollectionFontEntry %d flavor 0x%08x %d tables\n",
                        i,
                        (*flavor.borrow()),
                        (*numTables.borrow())
                    );
                    {
                        let mut j: i32 = 0;
                        'loop_: while ((j as u32) < (*numTables.borrow())) {
                            'for_body: {
                                let table_idx: Value<u32> = Rc::new(RefCell::new(0_u32));
                                if !({
                                    Read255UShort_12((file.as_pointer()), (table_idx.as_pointer()))
                                }) {
                                    return 1;
                                }
                                if (((*table_idx.borrow()) as usize)
                                    >= CxxVector::size(
                                        (table_tags.as_pointer()).bind_lvalue_const(),
                                    ))
                                {
                                    return 1;
                                }
                                {
                                    temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                    printf!(
                                        b"  %d %s (idx %d)\n",
                                        j,
                                        (temporary!(
                                            __tmp_6,
                                            ({
                                                PrintTag_51(
                                                    __tmp_6.as_pointer(),
                                                    ((CxxVector::element(
                                                        (table_tags.as_pointer()).bind_lvalue(),
                                                        ({ ((*table_idx.borrow()) as usize) }),
                                                    )
                                                    .read())
                                                        as i32),
                                                )
                                            })
                                        )
                                        .decay()),
                                        (*table_idx.borrow())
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
    printf!(
        b"TableDirectory ends at +%zu\n",
        ({ woff2_Buffer::offset(LvalueRef::bind(file.as_pointer()),) })
    );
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
}

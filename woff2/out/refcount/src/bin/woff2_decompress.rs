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
    pub static kKnownTags_8: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::new([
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
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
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
pub fn Write255UShort_10(mut out: Ptr<Vec<u8>>, mut value: i32) {
    if (value < 253) {
        {
            let __a1 = (value as u8);
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
    } else if (value < 506) {
        {
            let __a1 = 255_u8;
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
        {
            let __a1 = ((value - 253) as u8);
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
    } else if (value < 762) {
        {
            let __a1 = 254_u8;
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
        {
            let __a1 = ((value - 506) as u8);
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
    } else {
        {
            let __a1 = 253_u8;
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
        {
            let __a1 = ((value >> 8) as u8);
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
        {
            let __a1 = ((value & 255) as u8);
            out.with_mut(|__v: &mut Vec<u8>| __v.push(__a1))
        };
    }
}
pub fn Store255UShort_11(mut val: i32, mut offset: Ptr<usize>, mut dst: Ptr<u8>) {
    let packed: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::new()));
    ({ Write255UShort_10((packed.as_pointer()), val) });
    'loop_: for packed_byte in IterRange::new(packed.decay().begin(), packed.decay().end()) {
        let mut packed_byte: u8 = (packed_byte.iter_deref().read());
        elem!(dst, offset.with_mut(|__v| __v.postfix_inc())).write(packed_byte);
    }
}
pub fn Read255UShort_12(mut buf: Ptr<woff2_Buffer>, mut value: Ptr<u32>) -> bool {
    let code: Value<u8> = Rc::new(RefCell::new(0_u8));
    if !({ woff2_BufferImpl::ReadU8(&buf, (code.as_pointer())) }) {
        return false;
    }
    if (((*code.borrow()) as i32) == kWordCode_13.with(|rc| *rc.borrow())) {
        let result: Value<u16> = Rc::new(RefCell::new(0_u16));
        if !({ woff2_BufferImpl::ReadU16(&buf, (result.as_pointer())) }) {
            return false;
        }
        value.write({ ((*result.borrow()) as u32) });
        return true;
    } else if (((*code.borrow()) as i32) == kOneMoreByteCode1_15.with(|rc| *rc.borrow())) {
        let result: Value<u8> = Rc::new(RefCell::new(0_u8));
        if !({ woff2_BufferImpl::ReadU8(&buf, (result.as_pointer())) }) {
            return false;
        }
        value.write({
            ((((*result.borrow()) as i32) + kLowestUCode_16.with(|rc| *rc.borrow())) as u32)
        });
        return true;
    } else if (((*code.borrow()) as i32) == kOneMoreByteCode2_14.with(|rc| *rc.borrow())) {
        let result: Value<u8> = Rc::new(RefCell::new(0_u8));
        if !({ woff2_BufferImpl::ReadU8(&buf, (result.as_pointer())) }) {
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
                if !({ woff2_BufferImpl::ReadU8(&buf, (code.as_pointer())) }) {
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
#[derive(Copy, Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
#[byte_size(12)]
pub struct woff2_Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    pub on_curve: bool,
}
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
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
impl CppLess for woff2_Table {
    fn less(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        woff2_TableImpl::operator_lt(__lhs, __rhs.clone())
    }
}
impl CppEq for woff2_Table {
    fn equal(__lhs: &Ptr<Self>, __rhs: &Ptr<Self>) -> bool {
        !(woff2_TableImpl::operator_lt(__lhs, __rhs.clone()))
            && !(woff2_TableImpl::operator_lt(__rhs, __lhs.clone()))
    }
}
pub fn Log2Floor_25(mut n: u32) -> i32 {
    return if (n == 0_u32) {
        -1_i32
    } else {
        (31 ^ n.leading_zeros() as i32)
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
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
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
#[derive(Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, Default)]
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
        __tmp_0.memcpy(&(data).to_any(), len);
        (__tmp_0).clone()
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
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default,
)]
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
    pub table_indices: Vec<u16>,
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default,
)]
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
    pub tables: Vec<woff2_Table>,
    #[offset(56)]
    #[byte_size(24)]
    pub ttc_fonts: Vec<TtcFont_55>,
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default,
)]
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
    pub x_mins: Vec<i16>,
    #[offset(32)]
    #[byte_size(48)]
    pub table_entry_by_tag: Map<u32, (Value<u32>, Value<u32>)>,
}
#[derive(
    Clone, Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, MoveAssign, Default,
)]
#[byte_size(80)]
pub struct RebuildMetadata_58 {
    #[offset(0)]
    pub header_checksum: u32,
    #[offset(8)]
    #[byte_size(24)]
    pub font_infos: Vec<WOFF2FontInfo_57>,
    #[offset(32)]
    #[byte_size(48)]
    pub checksums: Map<(Value<u32>, Value<u32>), (Value<(Value<u32>, Value<u32>)>, Value<u32>)>,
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
                    elem!(dst, x_offset.postfix_inc()).write(((dx.abs()) as u8));
                } else {
                    x_offset = (({ Store16_32((dst).clone(), (x_offset as usize), dx) }) as i32);
                }
                last_x += dx;
                let mut dy: i32 = ({ elem!(points, i).with(|__s| __s.y) } - { last_y });
                if (dy == 0) {
                } else if (dy > -256_i32) && (dy < 256) {
                    elem!(dst, y_offset.postfix_inc()).write(((dy.abs()) as u8));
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
                (*x_min.borrow_mut()) = (if CppLess::less(&x_min.as_pointer(), &x.as_pointer()) {
                    x_min.as_pointer()
                } else {
                    x.as_pointer()
                }
                .read());
                (*x_max.borrow_mut()) = (if CppLess::less(&x.as_pointer(), &x_max.as_pointer()) {
                    x_max.as_pointer()
                } else {
                    x.as_pointer()
                }
                .read());
                (*y_min.borrow_mut()) = (if CppLess::less(&y_min.as_pointer(), &y.as_pointer()) {
                    y_min.as_pointer()
                } else {
                    y.as_pointer()
                }
                .read());
                (*y_max.borrow_mut()) = (if CppLess::less(&y.as_pointer(), &y_max.as_pointer()) {
                    y_max.as_pointer()
                } else {
                    y.as_pointer()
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
    let mut start_offset: usize = ({ woff2_BufferImpl::offset(&composite_stream.as_pointer()) });
    let mut we_have_instructions: bool = false;
    let flags: Value<u16> = Rc::new(RefCell::new(
        (FLAG_MORE_COMPONENTS_45.with(|rc| *rc.borrow()) as u16),
    ));
    'loop_: while ((((*flags.borrow()) as i32) & FLAG_MORE_COMPONENTS_45.with(|rc| *rc.borrow()))
        != 0)
    {
        if ((!({ woff2_BufferImpl::ReadU16(&composite_stream.as_pointer(), (flags.as_pointer())) })
            as i64)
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
        if ((!({ woff2_BufferImpl::Skip(&composite_stream.as_pointer(), arg_size) }) as i64) != 0) {
            return false;
        }
    }
    let __rhs =
        ({ woff2_BufferImpl::offset(&composite_stream.as_pointer()) }).wrapping_sub(start_offset);
    size.write(__rhs);
    have_instructions.write(we_have_instructions);
    return true;
}
pub fn Pad4_65(mut out: PtrDyn<dyn woff2_WOFF2Out>) -> bool {
    let zeroes: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::new([0_u8, 0_u8, 0_u8])));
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
    loca_values: Ptr<Vec<u32>>,
    mut index_format: i32,
    mut checksum: Ptr<u32>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    let mut loca_size: u64 = (((*loca_values.upgrade().deref()).len()) as u64);
    let mut offset_size: u64 = (if (index_format != 0) { 4 } else { 2 } as u64);
    if (((((loca_size << 2) >> 2) != loca_size) as i64) != 0) {
        return false;
    }
    let loca_content: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::from_fn(
        ((loca_size).wrapping_mul(offset_size) as usize),
        |_| 0_u8,
    )));
    let mut dst: Ptr<u8> = (loca_content.decay().offset(0_usize));
    let mut offset: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { (*loca_values.upgrade().deref()).len() }) {
            'for_body: {
                let mut value: u32 = (index!(loca_values, i).read());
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
        ComputeULongSum_26((loca_content.decay().offset(0_usize)), {
            (*loca_content.borrow()).len()
        })
    });
    checksum.write(__rhs);
    if ((!({
        (*out.upgrade().deref_mut()).Write_2((loca_content.decay().offset(0_usize)).to_any(), {
            (*loca_content.borrow()).len()
        })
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
    let file: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(&__v.as_pointer(), { (data).clone() }, {
            (glyf_table.with(|__s| __s.transform_length) as usize)
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let version: Value<u16> = Rc::new(RefCell::new(0_u16));
    let substreams: Value<Vec<(Value<Ptr<u8>>, Value<u64>)>> = Rc::new(RefCell::new(Vec::from_fn(
        (kNumSubStreams_68.with(|rc| *rc.borrow()) as usize),
        |_| {
            (
                Rc::new(RefCell::new(Ptr::<u8>::null())),
                Rc::new(RefCell::new(0_u64)),
            )
        },
    )));
    let mut glyf_start: usize = ({ (*out.upgrade().deref_mut()).Size() });
    if ((!({ woff2_BufferImpl::ReadU16(&file.as_pointer(), (version.as_pointer())) }) as i64) != 0)
    {
        return false;
    }
    let flags: Value<u16> = Rc::new(RefCell::new(0_u16));
    if ((!({ woff2_BufferImpl::ReadU16(&file.as_pointer(), (flags.as_pointer())) }) as i64) != 0) {
        return false;
    }
    let mut has_overlap_bitmap: bool =
        ((((*flags.borrow()) as i32) & FLAG_OVERLAP_SIMPLE_BITMAP_49.with(|rc| *rc.borrow())) != 0);
    if ((((!({ woff2_BufferImpl::ReadU16(&file.as_pointer(), (field_ptr!(info, num_glyphs))) }))
        || (!({ woff2_BufferImpl::ReadU16(&file.as_pointer(), (field_ptr!(info, index_format))) })))
        as i64)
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
                    woff2_BufferImpl::ReadU32(&file.as_pointer(), (substream_size.as_pointer()))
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
                match (
                    substreams.decay().offset((i as usize)),
                    Rc::new(RefCell::new((
                        Rc::new(RefCell::new(data.offset((offset) as isize))),
                        Rc::new(RefCell::new(({ (*substream_size.borrow()) }))),
                    )))
                    .as_pointer(),
                ) {
                    (__tmp_1, __tmp_2) => {
                        let __first = cpp_move!((*__tmp_2.upgrade().deref()).0.as_pointer());
                        let __second =
                            (((*__tmp_2.upgrade().deref()).1.as_pointer().read()) as u64);
                        *(*__tmp_1.upgrade().deref()).0.borrow_mut() = __first;
                        *(*__tmp_1.upgrade().deref()).1.borrow_mut() = __second;
                    }
                };
                offset = { (offset).wrapping_add((*substream_size.borrow())) };
            }
            i.prefix_inc();
        }
    }
    let n_contour_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[0_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[0_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let n_points_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[1_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[1_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let flag_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[2_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[2_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let glyph_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[3_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[3_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let composite_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[4_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[4_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let bbox_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[5_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[5_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let instruction_stream: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(
            &__v.as_pointer(),
            { (*(*substreams.borrow())[6_usize].0.borrow()).clone() },
            { ((*(*substreams.borrow())[6_usize].1.borrow()) as usize) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
    let loca_values: Value<Vec<u32>> = Rc::new(RefCell::new(Vec::from_fn(
        (((info.with(|__s| __s.num_glyphs) as i32) + 1) as usize),
        |_| 0_u32,
    )));
    let mut n_points_vec: Vec<u32> = Vec::new();
    let points: Value<Option<Value<Box<[woff2_Point]>>>> = Rc::new(RefCell::new(None));
    let mut points_size: usize = 0_usize;
    let mut bbox_bitmap: Ptr<u8> = ({ woff2_BufferImpl::buffer(&bbox_stream.as_pointer()) });
    let mut bitmap_length: u32 =
        (((((info.with(|__s| __s.num_glyphs) as i32) + 31) >> 5) << 2) as u32);
    if !({ woff2_BufferImpl::Skip(&bbox_stream.as_pointer(), (bitmap_length as usize)) }) {
        return false;
    }
    let mut glyph_buf_size: usize = kDefaultGlyphBuf_53.with(|rc| *rc.borrow());
    let glyph_buf: Value<Option<Value<Box<[u8]>>>> = Rc::new(RefCell::new(
        Ptr::alloc_array((0..glyph_buf_size).map(|_| 0_u8).collect::<Box<[u8]>>()).to_owned_opt(),
    ));
    {
        let mut __tmp_3 = { (info.with(|__s| __s.num_glyphs) as usize) };
        field!(info, x_mins).with_mut(|__v: &mut Vec<i16>| __v.resize_with(__tmp_3, || 0_i16))
    };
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
                    woff2_BufferImpl::ReadU16(
                        &n_contour_stream.as_pointer(),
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
                        glyph_buf.as_pointer().write(
                            Ptr::alloc_array((0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>())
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
                        woff2_BufferImpl::Read(
                            &bbox_stream.as_pointer(),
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
                        woff2_BufferImpl::Read(
                            &composite_stream.as_pointer(),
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
                            woff2_BufferImpl::Read(
                                &instruction_stream.as_pointer(),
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
                    n_points_vec.clear();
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
                                {
                                    let a0_clone = ({ (*n_points_contour.borrow()) }).clone();
                                    n_points_vec.push(a0_clone)
                                };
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
                        > ({ woff2_BufferImpl::length(&flag_stream.as_pointer()) }).wrapping_sub(
                            ({ woff2_BufferImpl::offset(&flag_stream.as_pointer()) }),
                        )) as i64)
                        != 0)
                    {
                        return false;
                    }
                    let mut flags_buf: Ptr<u8> =
                        ({ woff2_BufferImpl::buffer(&flag_stream.as_pointer()) }).offset(
                            ({ woff2_BufferImpl::offset(&flag_stream.as_pointer()) }) as isize,
                        );
                    let mut triplet_buf: Ptr<u8> =
                        ({ woff2_BufferImpl::buffer(&glyph_stream.as_pointer()) }).offset(
                            ({ woff2_BufferImpl::offset(&glyph_stream.as_pointer()) }) as isize,
                        );
                    let mut triplet_size: usize =
                        ({ woff2_BufferImpl::length(&glyph_stream.as_pointer()) }).wrapping_sub(
                            ({ woff2_BufferImpl::offset(&glyph_stream.as_pointer()) }),
                        );
                    let triplet_bytes_consumed: Value<usize> = Rc::new(RefCell::new(0_usize));
                    if (points_size < (total_n_points as usize)) {
                        points_size = (total_n_points as usize);
                        points.as_pointer().write(
                            Ptr::alloc_array(
                                (0..points_size)
                                    .map(|_| <woff2_Point>::default())
                                    .collect::<Box<[woff2_Point]>>(),
                            )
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
                        woff2_BufferImpl::Skip(&flag_stream.as_pointer(), (flag_size as usize))
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    if ((!({
                        woff2_BufferImpl::Skip(&glyph_stream.as_pointer(), {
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
                        glyph_buf.as_pointer().write(
                            Ptr::alloc_array((0..size_needed).map(|_| 0_u8).collect::<Box<[u8]>>())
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
                            woff2_BufferImpl::Read(
                                &bbox_stream.as_pointer(),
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
                                    ((end_point as u32)
                                        .wrapping_add(n_points_vec[(contour_ix as usize)]))
                                        as i32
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
                        woff2_BufferImpl::Read(
                            &instruction_stream.as_pointer(),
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
                (*loca_values.borrow_mut())[(i as usize)] = __rhs;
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
                    let __tmp_4 = ({
                        ComputeULongSum_26(({ (*glyph_buf.borrow()).decay() }), {
                            (*glyph_size.borrow())
                        })
                    });
                    glyf_checksum.write({ (glyf_checksum.read()).wrapping_add(__tmp_4) })
                };
                if (((*n_contours.borrow()) as i32) > 0) {
                    let x_min_buf: Value<woff2_Buffer> = Rc::new(RefCell::new({
                        let __v: Value<woff2_Buffer> =
                            Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
                        woff2_BufferImpl::construct(
                            &__v.as_pointer(),
                            { ({ (*glyph_buf.borrow()).decay() }).offset((2) as isize) },
                            { 2_usize },
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
                    if ((!({
                        woff2_BufferImpl::ReadS16(
                            &x_min_buf.as_pointer(),
                            (field_ref!(info, x_mins).decay().offset((i as usize))),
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
    elem!(
        loca_values.decay(),
        (info.with(|__s| __s.num_glyphs) as usize)
    )
    .write(glyf_table.with(|__s| __s.dst_length));
    if ((!({
        StoreLoca_66(
            loca_values.as_pointer(),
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
pub fn FindTable_69(mut tables: Ptr<Vec<Ptr<woff2_Table>>>, mut tag: u32) -> Ptr<woff2_Table> {
    'loop_: for table in IterRange::new(tables.decay().begin(), tables.decay().end()) {
        let mut table: Ptr<woff2_Table> = (table.iter_deref().read());
        if ({ table.with(|__s| __s.tag) } == { tag }) {
            return table;
        }
    }
    return Ptr::<woff2_Table>::null();
}
pub fn ReadNumHMetrics_70(
    mut data: Ptr<u8>,
    mut data_size: usize,
    mut num_hmetrics: Ptr<u16>,
) -> bool {
    let buffer: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(&__v.as_pointer(), { (data).clone() }, { data_size });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    if ((((!({ woff2_BufferImpl::Skip(&buffer.as_pointer(), 34_usize) }))
        || (!({ woff2_BufferImpl::ReadU16(&buffer.as_pointer(), (num_hmetrics).clone()) })))
        as i64)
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
    x_mins: Ptr<Vec<i16>>,
    mut checksum: Ptr<u32>,
    mut out: PtrDyn<dyn woff2_WOFF2Out>,
) -> bool {
    let hmtx_buff_in: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(&__v.as_pointer(), { (transformed_buf).clone() }, {
            transformed_size
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let hmtx_flags: Value<u8> = Rc::new(RefCell::new(0_u8));
    if ((!({ woff2_BufferImpl::ReadU8(&hmtx_buff_in.as_pointer(), (hmtx_flags.as_pointer())) })
        as i64)
        != 0)
    {
        return false;
    }
    let mut advance_widths: Vec<u16> = Vec::new();
    let mut lsbs: Vec<i16> = Vec::new();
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
    assert!(({ ({ (*x_mins.upgrade().deref()).len() } == { (num_glyphs as usize) }) }));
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
                    woff2_BufferImpl::ReadU16(
                        &hmtx_buff_in.as_pointer(),
                        (advance_width.as_pointer()),
                    )
                }) as i64)
                    != 0)
                {
                    return false;
                }
                {
                    let a0_clone = ({ (*advance_width.borrow()) }).clone();
                    advance_widths.push(a0_clone)
                };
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
                        woff2_BufferImpl::ReadS16(&hmtx_buff_in.as_pointer(), (lsb.as_pointer()))
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    (*lsb.borrow_mut()) = (index!(x_mins, (i as usize)).read());
                }
                {
                    let a0_clone = ({ (*lsb.borrow()) }).clone();
                    lsbs.push(a0_clone)
                };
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
                        woff2_BufferImpl::ReadS16(&hmtx_buff_in.as_pointer(), (lsb.as_pointer()))
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                } else {
                    (*lsb.borrow_mut()) = (index!(x_mins, (i as usize)).read());
                }
                {
                    let a0_clone = ({ (*lsb.borrow()) }).clone();
                    lsbs.push(a0_clone)
                };
            }
            i.postfix_inc();
        }
    }
    let mut hmtx_output_size: u32 =
        (((2 * (num_glyphs as i32)) + (2 * (num_hmetrics as i32))) as u32);
    let hmtx_table: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::from_fn(
        (hmtx_output_size as usize),
        |_| 0_u8,
    )));
    let mut dst: Ptr<u8> = (hmtx_table.decay().offset(0_usize));
    let dst_offset: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i < (num_glyphs as u32)) {
            'for_body: {
                if (i < (num_hmetrics as u32)) {
                    ({
                        Store16_34(
                            (advance_widths[(i as usize)] as i32),
                            (dst_offset.as_pointer()),
                            (dst).clone(),
                        )
                    });
                }
                ({
                    Store16_34(
                        (lsbs[(i as usize)] as i32),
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
            (hmtx_table.decay().offset(0_usize)),
            (hmtx_output_size as usize),
        )
    });
    checksum.write(__rhs);
    if ((!({
        (*out.upgrade().deref_mut()).Write_2(
            (hmtx_table.decay().offset(0_usize)).to_any(),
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
        src_size,
        (src_buf).clone(),
        (uncompressed_size.as_pointer()),
        (dst_buf).clone(),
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
    mut tables: Ptr<Vec<woff2_Table>>,
    mut num_tables: usize,
) -> bool {
    let mut src_offset: u32 = 0_u32;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_tables) {
            'for_body: {
                let mut table: Ptr<woff2_Table> = ((tables).decay().offset(i));
                let flag_byte: Value<u8> = Rc::new(RefCell::new(0_u8));
                if ((!({ woff2_BufferImpl::ReadU8(&file, (flag_byte.as_pointer())) }) as i64) != 0)
                {
                    return false;
                }
                let tag: Value<u32> = Rc::new(RefCell::new(0_u32));
                if ((((*flag_byte.borrow()) as i32) & 63) == 63) {
                    if ((!({ woff2_BufferImpl::ReadU32(&file, (tag.as_pointer())) }) as i64) != 0) {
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
pub fn ComputeOffsetToFirstTable_76(hdr: Ptr<WOFF2Header_56>) -> u64 {
    let mut offset: u64 = (kSfntHeaderSize_23.with(|rc| *rc.borrow()) as u64).wrapping_add(
        (kSfntEntrySize_24.with(|rc| *rc.borrow()) as u64)
            .wrapping_mul((hdr.with(|__s| __s.num_tables) as u64)),
    );
    if (hdr.with(|__s| __s.header_version) != 0) {
        offset = (({
            CollectionHeaderSize_27(hdr.with(|__s| __s.header_version), {
                (((*hdr.upgrade().deref()).ttc_fonts.len()) as u32)
            })
        }) as u64)
            .wrapping_add(
                (kSfntHeaderSize_23.with(|rc| *rc.borrow()) as u64)
                    .wrapping_mul(((*hdr.upgrade().deref()).ttc_fonts.len() as u64)),
            );
        'loop_: for ttc_font in IterRange::new(
            field_ref!(hdr, ttc_fonts).decay().begin(),
            field_ref!(hdr, ttc_fonts).decay().end(),
        ) {
            let ttc_font: Ptr<TtcFont_55> = ttc_font.iter_deref();
            offset = {
                (offset).wrapping_add(
                    (kSfntEntrySize_24.with(|rc| *rc.borrow()) as u64)
                        .wrapping_mul(((*ttc_font.upgrade().deref()).table_indices.len() as u64)),
                )
            };
        }
    }
    return offset;
}
pub fn Tables_77(mut hdr: Ptr<WOFF2Header_56>, mut font_index: usize) -> Vec<Ptr<woff2_Table>> {
    let mut tables: Vec<Ptr<woff2_Table>> = Vec::new();
    if ((hdr.with(|__s| __s.header_version) as i64) != 0) {
        let __range3: Ptr<Vec<u16>> = field_ref!(
            field_ref!(hdr, ttc_fonts).decay().offset(font_index),
            table_indices
        )
        .as_pointer();
        'loop_: for index in IterRange::new(__range3.decay().begin(), __range3.decay().end()) {
            let mut index: u16 = (index.iter_deref().read());
            {
                let __a1 = (field_ref!(hdr, tables).decay().offset((index as usize)));
                tables.push(__a1)
            };
        }
    } else {
        'loop_: for table in IterRange::new(
            field_ref!(hdr, tables).decay().begin(),
            field_ref!(hdr, tables).decay().end(),
        ) {
            let table: Ptr<woff2_Table> = table.iter_deref();
            {
                let __a1 = (table).clone();
                tables.push(__a1)
            };
        }
    }
    return std::mem::take(&mut tables);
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
    let mut info: Ptr<WOFF2FontInfo_57> =
        (field_ref!(metadata, font_infos).decay().offset(font_index));
    let tables: Value<Vec<Ptr<woff2_Table>>> =
        Rc::new(RefCell::new(({ Tables_77((hdr).clone(), font_index) })));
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
        font_checksum = vec_elem!(hdr, ttc_fonts, font_index).with(|__s| __s.header_checksum);
    }
    let loca_checksum: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (*tables.borrow()).len()) {
            'for_body: {
                let table: Ptr<woff2_Table> = ((*tables.borrow())[i]).clone();
                let checksum_key: Value<(Value<u32>, Value<u32>)> = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(table.with(|__s| __s.tag))),
                    Rc::new(RefCell::new(table.with(|__s| __s.src_offset))),
                )));
                let mut reused: bool = field_ptr!(metadata, checksums).with(
                    |__m: &Map<
                        (Value<u32>, Value<u32>),
                        (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                    >| __m.find(&checksum_key.as_pointer()),
                ) != field_ptr!(metadata, checksums).with(
                    |__m: &Map<
                        (Value<u32>, Value<u32>),
                        (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                    >| __m.end(),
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
                                    field_ref!(info, x_mins).as_pointer(),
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
                        (__tmp_5,) => field!(metadata, checksums).with_mut(
                            |__v: &mut Map<
                                (Value<u32>, Value<u32>),
                                (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                            >| __v.subscript(__tmp_5, || 0_u32),
                        ),
                    }
                    .write(__rhs);
                } else {
                    let __rhs = (match (checksum_key.as_pointer(),) {
                        (__tmp_6,) => field!(metadata, checksums).with_mut(
                            |__v: &mut Map<
                                (Value<u32>, Value<u32>),
                                (Value<(Value<u32>, Value<u32>)>, Value<u32>),
                            >| __v.subscript(__tmp_6, || 0_u32),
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
                            (__tmp_7,) => field!(info, table_entry_by_tag).with_mut(
                                |__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                                    __v.subscript(__tmp_7, || 0_u32)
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
    let file: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(&__v.as_pointer(), { (data).clone() }, { length });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let signature: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (({
        ((((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (signature.as_pointer())) }))
            || ((*signature.borrow()) != kWoff2Signature_20.with(|rc| *rc.borrow())))
            || (!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (field_ptr!(hdr, flavor))) })))
            as i64)
    }) != 0)
    {
        return false;
    }
    let reported_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (({
        (((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (reported_length.as_pointer())) }))
            || (length != ((*reported_length.borrow()) as usize))) as i64)
    }) != 0)
    {
        return false;
    }
    if ((((!({ woff2_BufferImpl::ReadU16(&file.as_pointer(), (field_ptr!(hdr, num_tables))) }))
        || (!(hdr.with(|__s| __s.num_tables) != 0))) as i64)
        != 0)
    {
        return false;
    }
    if ((!({ woff2_BufferImpl::Skip(&file.as_pointer(), 6_usize) }) as i64) != 0) {
        return false;
    }
    if ((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (field_ptr!(hdr, compressed_length))) })
        as i64)
        != 0)
    {
        return false;
    }
    if ((!({ woff2_BufferImpl::Skip(&file.as_pointer(), ((2 * 2) as usize)) }) as i64) != 0) {
        return false;
    }
    let meta_offset: Value<u32> = Rc::new(RefCell::new(0_u32));
    let meta_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    let meta_length_orig: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (((((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (meta_offset.as_pointer())) }))
        || (!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (meta_length.as_pointer())) })))
        || (!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (meta_length_orig.as_pointer())) })))
        as i64)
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
    if ((((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (priv_offset.as_pointer())) }))
        || (!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (priv_length.as_pointer())) })))
        as i64)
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
    {
        let mut __tmp_8 = { (hdr.with(|__s| __s.num_tables) as usize) };
        field!(hdr, tables).with_mut(|__v: &mut Vec<woff2_Table>| {
            __v.resize_with(__tmp_8, || <woff2_Table>::default())
        })
    };
    if ((!({
        ReadTableDirectory_73(
            (file.as_pointer()),
            (field_ref!(hdr, tables).as_pointer()),
            (hdr.with(|__s| __s.num_tables) as usize),
        )
    }) as i64)
        != 0)
    {
        return false;
    }
    let last_table: Ptr<woff2_Table> = {
        let __n = (*hdr.upgrade().deref()).tables.len() - 1;
        field_ref!(hdr, tables).decay().offset((__n) as isize)
    };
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
        if ((!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (field_ptr!(hdr, header_version))) })
            as i64)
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
        field!(hdr, ttc_fonts).with_mut(|__v: &mut Vec<TtcFont_55>| {
            __v.resize_with(({ ((*num_fonts.borrow()) as usize) }), || {
                <TtcFont_55>::default()
            })
        });
        {
            let mut i: u32 = 0_u32;
            'loop_: while (i < (*num_fonts.borrow())) {
                'for_body: {
                    let ttc_font: Ptr<TtcFont_55> =
                        field_ref!(hdr, ttc_fonts).decay().offset((i as usize));
                    let num_tables: Value<u32> = Rc::new(RefCell::new(0_u32));
                    if (({
                        (((!({ Read255UShort_12((file.as_pointer()), (num_tables.as_pointer())) }))
                            || (!((*num_tables.borrow()) != 0))) as i64)
                    }) != 0)
                    {
                        return false;
                    }
                    if ((!({
                        woff2_BufferImpl::ReadU32(
                            &file.as_pointer(),
                            (field_ptr!(ttc_font, flavor)),
                        )
                    }) as i64)
                        != 0)
                    {
                        return false;
                    }
                    field!(ttc_font, table_indices).with_mut(|__v: &mut Vec<u16>| {
                        __v.resize_with(({ ((*num_tables.borrow()) as usize) }), || 0_u16)
                    });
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
                                        (*hdr.upgrade().deref()).tables.len()
                                    })
                                {
                                    return false;
                                }
                                vec_elem!(ttc_font, table_indices, (j as usize))
                                    .write({ ((*table_idx.borrow()) as u16) });
                                let table: Ptr<woff2_Table> = field_ref!(hdr, tables)
                                    .decay()
                                    .offset(((*table_idx.borrow()) as usize));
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
    let mut first_table_offset: u64 = ({ ComputeOffsetToFirstTable_76((hdr).clone()) });
    let __rhs = (({ woff2_BufferImpl::offset(&file.as_pointer()) }) as u64);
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
    let output: Value<Vec<u8>> = Rc::new(RefCell::new(vec![
        0_u8;
        (({ ComputeOffsetToFirstTable_76((hdr).clone(),) })
            as usize)
    ]));
    let sorted_tables: Value<Vec<woff2_Table>> =
        Rc::new(RefCell::new((*hdr.upgrade().deref()).tables.clone()));
    if (hdr.with(|__s| __s.header_version) != 0) {
        'loop_: for ttc_font in IterRange::new(
            field_ref!(hdr, ttc_fonts).decay().begin(),
            field_ref!(hdr, ttc_fonts).decay().end(),
        ) {
            let ttc_font: Ptr<TtcFont_55> = ttc_font.iter_deref();
            let sorted_index_by_tag: Value<Map<u32, (Value<u32>, Value<u16>)>> =
                Rc::new(RefCell::new(Map::new()));
            'loop_: for table_index in IterRange::new(
                field_ref!(ttc_font, table_indices).decay().begin(),
                field_ref!(ttc_font, table_indices).decay().end(),
            ) {
                let mut table_index: u16 = (table_index.iter_deref().read());
                match (field_ptr!(
                    field_ref!(hdr, tables)
                        .decay()
                        .offset((table_index as usize)),
                    tag
                ),)
                {
                    (__tmp_9,) => {
                        ({ (*sorted_index_by_tag.borrow_mut()).subscript(__tmp_9, || 0_u16) })
                    }
                }
                .write(table_index);
            }
            let mut index: u16 = 0_u16;
            'loop_: for i in IterRange::new(
                sorted_index_by_tag
                    .as_pointer()
                    .with(|__m: &Map<u32, (Value<u32>, Value<u16>)>| __m.begin()),
                sorted_index_by_tag
                    .as_pointer()
                    .with(|__m: &Map<u32, (Value<u32>, Value<u16>)>| __m.end()),
            ) {
                let i: Ptr<(Value<u32>, Value<u16>)> = i.iter_deref();
                let __rhs = (*(*i.upgrade().deref()).1.borrow());
                vec_elem!(ttc_font, table_indices, (index.postfix_inc() as usize)).write(__rhs);
            }
        }
    } else {
        {
            let mut __tmp_10 = { sorted_tables.decay().begin() };
            let __n = sorted_tables.decay().end().iter_distance(&__tmp_10);
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__tmp_10.iter_at(__x), &__tmp_10.iter_at(__y)));
            reorder(__order, |__i| __tmp_10.iter_at(__i));
        };
    }
    let mut result: Ptr<u8> = (output.decay().offset(0_usize));
    let mut offset: usize = 0_usize;
    if (hdr.with(|__s| __s.header_version) != 0) {
        offset = ({ StoreU32_31((result).clone(), offset, hdr.with(|__s| __s.flavor)) });
        offset = ({ StoreU32_31((result).clone(), offset, hdr.with(|__s| __s.header_version)) });
        offset = ({
            StoreU32_31((result).clone(), offset, {
                (((*hdr.upgrade().deref()).ttc_fonts.len()) as u32)
            })
        });
        let mut offset_table: usize = offset;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < { (*hdr.upgrade().deref()).ttc_fonts.len() }) {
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
        {
            let mut __tmp_11 = { (*hdr.upgrade().deref()).ttc_fonts.len() };
            field!(metadata, font_infos).with_mut(|__v: &mut Vec<WOFF2FontInfo_57>| {
                __v.resize_with(__tmp_11, || <WOFF2FontInfo_57>::default())
            })
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < { (*hdr.upgrade().deref()).ttc_fonts.len() }) {
                'for_body: {
                    let ttc_font: Ptr<TtcFont_55> = field_ref!(hdr, ttc_fonts).decay().offset(i);
                    offset_table =
                        ({ StoreU32_31((result).clone(), offset_table, (offset as u32)) });
                    field!(ttc_font, dst_offset).write((offset as u32));
                    offset = ({
                        StoreOffsetTable_74(
                            (result).clone(),
                            offset,
                            ttc_font.with(|__s| __s.flavor),
                            { (((*ttc_font.upgrade().deref()).table_indices.len()) as u16) },
                        )
                    });
                    'loop_: for table_index in IterRange::new(
                        field_ref!(ttc_font, table_indices).decay().begin(),
                        field_ref!(ttc_font, table_indices).decay().end(),
                    ) {
                        let mut table_index: u16 = (table_index.iter_deref().read());
                        let tag: Value<u32> = Rc::new(RefCell::new(
                            vec_elem!(hdr, tables, (table_index as usize)).with(|__s| __s.tag),
                        ));
                        field!(vec_elem!(metadata, font_infos, i), table_entry_by_tag)
                            .with_mut(|__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                                __v.subscript(tag.as_pointer(), || 0_u32)
                            })
                            .write((offset as u32));
                        offset = ({
                            StoreTableEntry_75((result).clone(), (offset as u32), {
                                (*tag.borrow())
                            })
                        });
                    }
                    let __rhs = ({
                        ComputeULongSum_26(
                            (output
                                .decay()
                                .offset((ttc_font.with(|__s| __s.dst_offset) as usize))),
                            (offset).wrapping_sub((ttc_font.with(|__s| __s.dst_offset) as usize)),
                        )
                    });
                    field!(ttc_font, header_checksum).write(__rhs);
                }
                i.postfix_inc();
            }
        }
    } else {
        field!(metadata, font_infos).with_mut(|__v: &mut Vec<WOFF2FontInfo_57>| {
            __v.resize_with(1_usize, || <WOFF2FontInfo_57>::default())
        });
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
                    field!(vec_elem!(metadata, font_infos, 0_usize), table_entry_by_tag)
                        .with_mut(|__v: &mut Map<u32, (Value<u32>, Value<u32>)>| {
                            __v.subscript(
                                field_ptr!(sorted_tables.decay().offset((i as usize)), tag),
                                || 0_u32,
                            )
                        })
                        .write((offset as u32));
                    offset = ({
                        StoreTableEntry_75((result).clone(), (offset as u32), {
                            (*sorted_tables.borrow())[(i as usize)].tag
                        })
                    });
                }
                i.prefix_inc();
            }
        }
    }
    if ((!({
        (*out.upgrade().deref_mut()).Write_2((output.decay().offset(0_usize)).to_any(), {
            (*output.borrow()).len()
        })
    }) as i64)
        != 0)
    {
        return false;
    }
    let __rhs = ({
        ComputeULongSum_26((output.decay().offset(0_usize)), {
            (*output.borrow()).len()
        })
    });
    field!(metadata, header_checksum).write(__rhs);
    return true;
}
pub fn ComputeWOFF2FinalSize_81(mut data: Ptr<u8>, mut length: usize) -> usize {
    let file: Value<woff2_Buffer> = Rc::new(RefCell::new({
        let __v: Value<woff2_Buffer> = Rc::new(RefCell::new(<woff2_Buffer>::zero_init()));
        woff2_BufferImpl::construct(&__v.as_pointer(), { (data).clone() }, { length });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let total_length: Value<u32> = Rc::new(RefCell::new(0_u32));
    if (!({ woff2_BufferImpl::Skip(&file.as_pointer(), 16_usize) }))
        || (!({ woff2_BufferImpl::ReadU32(&file.as_pointer(), (total_length.as_pointer())) }))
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
    let out: Value<woff2_WOFF2MemoryOut> = Rc::new(RefCell::new({
        let __v: Value<woff2_WOFF2MemoryOut> =
            Rc::new(RefCell::new(<woff2_WOFF2MemoryOut>::zero_init()));
        woff2_WOFF2MemoryOutImpl::construct(&__v.as_pointer(), { (result).clone() }, {
            result_length
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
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
    let metadata: Value<RebuildMetadata_58> =
        Rc::new(RefCell::new(<RebuildMetadata_58>::default()));
    let hdr: Value<WOFF2Header_56> = Rc::new(RefCell::new(<WOFF2Header_56>::default()));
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
    let uncompressed_buf: Value<Vec<u8>> = Rc::new(RefCell::new(Vec::from_fn(
        ({ (*hdr.borrow()).uncompressed_size } as usize),
        |_| 0_u8,
    )));
    if ((({ (*hdr.borrow()).uncompressed_size } < 1_u32) as i64) != 0) {
        return false;
    }
    if ((!({
        Woff2Uncompress_72(
            (uncompressed_buf.decay().offset(0_usize)),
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
        'loop_: while (i < (*metadata.borrow()).font_infos.len()) {
            'for_body: {
                if ((!({
                    ReconstructFont_78(
                        (uncompressed_buf.decay().offset(0_usize)),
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
impl woff2_WOFF2StringOut {}
impl woff2_WOFF2MemoryOut {}
pub fn GetFileContent_84(filename: Vec<i8>) -> Vec<i8> {
    let filename: Value<Vec<i8>> = Rc::new(RefCell::new(filename));
    let ifs: Value<::std::fs::File> = Rc::new(RefCell::new(
        filename
            .decay()
            .with_c_os_str(|__path| ::std::fs::File::open(__path))
            .expect("Failed to open file"),
    ));
    return {
        use std::io::Read;
        let mut __bytes: Vec<u8> = Vec::new();
        let mut __f = &(*ifs.borrow());
        __f.read_to_end(&mut __bytes)
            .expect("couldn't read the file");
        __bytes.push(0);
        CChar::from_byte_vec(__bytes)
    };
}
pub fn SetFileContents_85(
    filename: Vec<i8>,
    start: RandomAccessIterator<i8>,
    end: RandomAccessIterator<i8>,
) {
    let filename: Value<Vec<i8>> = Rc::new(RefCell::new(filename));
    let start: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(start));
    let end: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(end));
    let ofs: Value<::std::fs::File> = Rc::new(RefCell::new(
        filename
            .decay()
            .with_c_os_str(|__path| ::std::fs::File::create(__path))
            .expect("Failed to open file"),
    ));
    {
        let mut __tmp_0 = { (*start.borrow()).clone() };
        let mut __tmp_1 = { (*end.borrow()).clone() };
        let mut __it = __tmp_0;
        let __out = &mut (*ofs.borrow_mut());
        let mut __bytes: Vec<u8> = Vec::new();
        while __it != __tmp_1 {
            __bytes.push(__it.iter_deref().read() as u8);
            __it.iter_inc();
        }
        __out.write_all(&__bytes);
        __out.try_clone().unwrap()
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
    let mut outfilename: Vec<i8> = {
        let mut __tmp2 = {
            let mut __tmp_2 = {
                Ptr::<i8>::from_string_literal(b".").with_c_str(|__lookup| {
                    (*filename.borrow())
                        .iter()
                        .take((*filename.borrow()).len().saturating_sub(1))
                        .rposition(|&x| __lookup.contains(&x))
                        .unwrap_or(usize::MAX)
                })
            };
            filename.as_pointer().with(|__s: &Vec<i8>| {
                let mut __tmp1 = __s
                    [0_usize..::std::cmp::min(0_usize + __tmp_2, __s.len().saturating_sub(1))]
                    .to_vec();
                __tmp1.push(0);
                __tmp1
            })
        };
        __tmp2.pop();
        Ptr::<i8>::from_string_literal(b".ttf").with_c_str(|__s| __tmp2.extend_from_slice(__s));
        __tmp2.push(0);
        __tmp2
    };
    let input: Value<Vec<i8>> = Rc::new(RefCell::new(
        ({ GetFileContent_84({ (*filename.borrow()).clone() }) }),
    ));
    let mut raw_input: Ptr<u8> = input.decay().reinterpret_cast::<u8>();
    let output: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![
            0_i8;
            (({
                let __tmp_4: Value<u64> = Rc::new(RefCell::new(
                    (kDefaultMaxSize_28.with(|rc| *rc.borrow()) as u64),
                ));
                (match (Rc::new(RefCell::new(
                    (({
                        ComputeWOFF2FinalSize_81((raw_input).clone(), {
                            ((*input.borrow()).len() - 1)
                        })
                    }) as u64),
                ))
                .as_pointer(),)
                {
                    (__tmp_3,) => {
                        if CppLess::less(&__tmp_4.as_pointer(), &(__tmp_3).clone()) {
                            __tmp_4.as_pointer()
                        } else {
                            (__tmp_3).clone()
                        }
                    }
                }
                .read())
            }) as usize) as usize
        ]
        .iter()
        .cloned()
        .chain(std::iter::once(0))
        .collect(),
    ));
    let out: Value<woff2_WOFF2StringOut> = Rc::new(RefCell::new({
        let __v: Value<woff2_WOFF2StringOut> =
            Rc::new(RefCell::new(<woff2_WOFF2StringOut>::zero_init()));
        woff2_WOFF2StringOutImpl::construct(&__v.as_pointer(), { (output.as_pointer()) });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut ok: bool = ({
        ConvertWOFF2ToTTF_83(
            (raw_input).clone(),
            { ((*input.borrow()).len() - 1) },
            (out.as_pointer()).to_dyn::<dyn woff2_WOFF2Out>(|w| w),
        )
    });
    if ok {
        ({
            SetFileContents_85(
                (outfilename).clone(),
                RandomAccessIterator::Vec(output.decay()),
                RandomAccessIterator::Vec(output.decay())
                    .iter_add(({ (({ (*out.borrow_mut()).Size() }) as isize) })),
            )
        });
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
            let mut __tmp_6 = { ({ self.buf_.clone() }.offset((offset) as isize)).to_any() };
            __tmp_6.memcpy(&buf, n);
            (__tmp_6).clone()
        };
        let __rhs = (({
            let __tmp_7: Value<u64> = Rc::new(RefCell::new(({ self.offset_ } as u64)));
            let __tmp_8: Value<u64> = Rc::new(RefCell::new(((offset).wrapping_add(n) as u64)));
            (if CppLess::less(&__tmp_7.as_pointer(), &__tmp_8.as_pointer()) {
                __tmp_8.as_pointer()
            } else {
                __tmp_7.as_pointer()
            }
            .read())
        }) as usize);
        self.offset_ = __rhs;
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
                    buf.reinterpret_cast::<i8>()
                        .with_slice(n, |__s| (*__b0).extend_from_slice(__s));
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
                        ((offset).wrapping_add(n) as u64).wrapping_sub(
                            (((*{ self.buf_.clone() }.upgrade().deref()).len() - 1) as u64),
                        )
                    };
                    __tmp_1.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).resize((*__b0).len() + (__tmp_2 as usize), 0_i8);
                        (*__b0).push(0);
                    })
                };
            }
            {
                let mut __tmp_3 = { { self.buf_.clone() } };
                __tmp_3.with_mut(|__b0| {
                    let __end = std::cmp::min(offset + n, (*__b0).len().saturating_sub(1));
                    buf.reinterpret_cast::<i8>().with_slice(n, |__s| {
                        (*__b0).splice(offset..__end, __s.iter().copied());
                    });
                })
            };
        }
        let __rhs = (({
            let __tmp_4: Value<u64> = Rc::new(RefCell::new(({ self.offset_ } as u64)));
            let __tmp_5: Value<u64> = Rc::new(RefCell::new(((offset).wrapping_add(n) as u64)));
            (if CppLess::less(&__tmp_4.as_pointer(), &__tmp_5.as_pointer()) {
                __tmp_5.as_pointer()
            } else {
                __tmp_4.as_pointer()
            }
            .read())
        }) as usize);
        self.offset_ = __rhs;
        return true;
    }
}
pub trait RebuildMetadata_58Impl {
    fn move_from(&self, _a0: Ptr<RebuildMetadata_58>);
    fn move_assign(&self, _a0: Ptr<RebuildMetadata_58>) -> Ptr<RebuildMetadata_58>;
}
impl RebuildMetadata_58Impl for Ptr<RebuildMetadata_58> {
    fn move_from(&self, _a0: Ptr<RebuildMetadata_58>) {
        field!((*self), header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        field!((*self), font_infos).write(field!(_a0, font_infos).with_mut(std::mem::take));
        field!((*self), checksums).write(field_ptr!(_a0, checksums).with_mut(
            |__m: &mut Map<
                (Value<u32>, Value<u32>),
                (Value<(Value<u32>, Value<u32>)>, Value<u32>),
            >| std::mem::take(__m),
        ));
    }
    fn move_assign(&self, _a0: Ptr<RebuildMetadata_58>) -> Ptr<RebuildMetadata_58> {
        field!((*self), header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        field!((*self), font_infos).with_mut(|__b0| {
            (*__b0) = field!(_a0, font_infos).with_mut(std::mem::take);
        });
        field!((*self), checksums).with_mut(|__b0| {
            (*__b0) = field!(_a0, checksums).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait TtcFont_55Impl {
    fn move_from(&self, _a0: Ptr<TtcFont_55>);
    fn move_assign(&self, _a0: Ptr<TtcFont_55>) -> Ptr<TtcFont_55>;
}
impl TtcFont_55Impl for Ptr<TtcFont_55> {
    fn move_from(&self, _a0: Ptr<TtcFont_55>) {
        field!((*self), flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!((*self), dst_offset).write({ (*_a0.upgrade().deref()).dst_offset });
        field!((*self), header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        field!((*self), table_indices).write(field!(_a0, table_indices).with_mut(std::mem::take));
    }
    fn move_assign(&self, _a0: Ptr<TtcFont_55>) -> Ptr<TtcFont_55> {
        field!((*self), flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!((*self), dst_offset).write({ (*_a0.upgrade().deref()).dst_offset });
        field!((*self), header_checksum).write({ (*_a0.upgrade().deref()).header_checksum });
        field!((*self), table_indices).with_mut(|__b0| {
            (*__b0) = field!(_a0, table_indices).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait WOFF2FontInfo_57Impl {
    fn move_from(&self, _a0: Ptr<WOFF2FontInfo_57>);
    fn move_assign(&self, _a0: Ptr<WOFF2FontInfo_57>) -> Ptr<WOFF2FontInfo_57>;
}
impl WOFF2FontInfo_57Impl for Ptr<WOFF2FontInfo_57> {
    fn move_from(&self, _a0: Ptr<WOFF2FontInfo_57>) {
        field!((*self), num_glyphs).write({ (*_a0.upgrade().deref()).num_glyphs });
        field!((*self), index_format).write({ (*_a0.upgrade().deref()).index_format });
        field!((*self), num_hmetrics).write({ (*_a0.upgrade().deref()).num_hmetrics });
        field!((*self), x_mins).write(field!(_a0, x_mins).with_mut(std::mem::take));
        field!((*self), table_entry_by_tag).write(
            field_ptr!(_a0, table_entry_by_tag)
                .with_mut(|__m: &mut Map<u32, (Value<u32>, Value<u32>)>| std::mem::take(__m)),
        );
    }
    fn move_assign(&self, _a0: Ptr<WOFF2FontInfo_57>) -> Ptr<WOFF2FontInfo_57> {
        field!((*self), num_glyphs).write({ (*_a0.upgrade().deref()).num_glyphs });
        field!((*self), index_format).write({ (*_a0.upgrade().deref()).index_format });
        field!((*self), num_hmetrics).write({ (*_a0.upgrade().deref()).num_hmetrics });
        field!((*self), x_mins).with_mut(|__b0| {
            (*__b0) = field!(_a0, x_mins).with_mut(std::mem::take);
        });
        field!((*self), table_entry_by_tag).with_mut(|__b0| {
            (*__b0) = field!(_a0, table_entry_by_tag).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait WOFF2Header_56Impl {
    fn move_from(&self, _a0: Ptr<WOFF2Header_56>);
    fn move_assign(&self, _a0: Ptr<WOFF2Header_56>) -> Ptr<WOFF2Header_56>;
}
impl WOFF2Header_56Impl for Ptr<WOFF2Header_56> {
    fn move_from(&self, _a0: Ptr<WOFF2Header_56>) {
        field!((*self), flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!((*self), header_version).write({ (*_a0.upgrade().deref()).header_version });
        field!((*self), num_tables).write({ (*_a0.upgrade().deref()).num_tables });
        field!((*self), compressed_offset).write({ (*_a0.upgrade().deref()).compressed_offset });
        field!((*self), compressed_length).write({ (*_a0.upgrade().deref()).compressed_length });
        field!((*self), uncompressed_size).write({ (*_a0.upgrade().deref()).uncompressed_size });
        field!((*self), tables).write(field!(_a0, tables).with_mut(std::mem::take));
        field!((*self), ttc_fonts).write(field!(_a0, ttc_fonts).with_mut(std::mem::take));
    }
    fn move_assign(&self, _a0: Ptr<WOFF2Header_56>) -> Ptr<WOFF2Header_56> {
        field!((*self), flavor).write({ (*_a0.upgrade().deref()).flavor });
        field!((*self), header_version).write({ (*_a0.upgrade().deref()).header_version });
        field!((*self), num_tables).write({ (*_a0.upgrade().deref()).num_tables });
        field!((*self), compressed_offset).write({ (*_a0.upgrade().deref()).compressed_offset });
        field!((*self), compressed_length).write({ (*_a0.upgrade().deref()).compressed_length });
        field!((*self), uncompressed_size).write({ (*_a0.upgrade().deref()).uncompressed_size });
        field!((*self), tables).with_mut(|__b0| {
            (*__b0) = field!(_a0, tables).with_mut(std::mem::take);
        });
        field!((*self), ttc_fonts).with_mut(|__b0| {
            (*__b0) = field!(_a0, ttc_fonts).with_mut(std::mem::take);
        });
        return (*self).clone();
    }
}
pub trait woff2_BufferImpl {
    fn construct(&self, data: Ptr<u8>, len: usize);
    fn Skip(&self, n_bytes: usize) -> bool;
    fn Read(&self, data: Ptr<u8>, n_bytes: usize) -> bool;
    fn ReadU8(&self, value: Ptr<u8>) -> bool;
    fn ReadU16(&self, value: Ptr<u16>) -> bool;
    fn ReadS16(&self, value: Ptr<i16>) -> bool;
    fn ReadU24(&self, value: Ptr<u32>) -> bool;
    fn ReadU32(&self, value: Ptr<u32>) -> bool;
    fn ReadS32(&self, value: Ptr<i32>) -> bool;
    fn ReadTag(&self, value: Ptr<u32>) -> bool;
    fn ReadR64(&self, value: Ptr<u64>) -> bool;
    fn buffer(&self) -> Ptr<u8>;
    fn offset(&self) -> usize;
    fn length(&self) -> usize;
    fn set_offset(&self, newoffset: usize) -> bool;
}
impl woff2_BufferImpl for Ptr<woff2_Buffer> {
    fn construct(&self, mut data: Ptr<u8>, mut len: usize) {
        field!((*self), buffer_).write((data).clone());
        field!((*self), length_).write(len);
        field!((*self), offset_).write(0_usize);
    }
    fn Skip(&self, mut n_bytes: usize) -> bool {
        return ({ woff2_BufferImpl::Read(self, Ptr::<u8>::null(), n_bytes) });
    }
    fn Read(&self, mut data: Ptr<u8>, mut n_bytes: usize) -> bool {
        if (n_bytes > (((1024 * 1024) * 1024) as usize)) {
            return false;
        }
        if (((*self).with(|__s| __s.offset_)).wrapping_add(n_bytes)
            > (*self).with(|__s| __s.length_))
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(n_bytes))
        {
            return false;
        }
        if !(data).is_null() {
            {
                let mut __tmp_0 = { (data).to_any() };
                __tmp_0.memcpy(
                    &((*self)
                        .with(|__s| __s.buffer_.clone())
                        .offset(((*self).with(|__s| __s.offset_)) as isize))
                    .to_any(),
                    n_bytes,
                );
                (__tmp_0).clone()
            };
        }
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(n_bytes) });
        return true;
    }
    fn ReadU8(&self, mut value: Ptr<u8>) -> bool {
        if ((*self).with(|__s| __s.length_) < 1_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(1_usize))
        {
            return false;
        }
        value.write(
            (elem!(
                (*self).with(|__s| __s.buffer_.clone()),
                (*self).with(|__s| __s.offset_)
            )
            .read()),
        );
        field!((*self), offset_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return true;
    }
    fn ReadU16(&self, mut value: Ptr<u16>) -> bool {
        if ((*self).with(|__s| __s.length_) < 2_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(2_usize))
        {
            return false;
        }
        {
            let mut __tmp_1 = { (value).to_any() };
            __tmp_1.memcpy(
                &((*self)
                    .with(|__s| __s.buffer_.clone())
                    .offset(((*self).with(|__s| __s.offset_)) as isize))
                .to_any(),
                ::std::mem::size_of::<u16>(),
            );
            (__tmp_1).clone()
        };
        let __rhs = u16::from_be((value.read()));
        value.write(__rhs);
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(2_usize) });
        return true;
    }
    fn ReadS16(&self, mut value: Ptr<i16>) -> bool {
        return ({ woff2_BufferImpl::ReadU16(self, value.reinterpret_cast::<u16>()) });
    }
    fn ReadU24(&self, mut value: Ptr<u32>) -> bool {
        if ((*self).with(|__s| __s.length_) < 3_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(3_usize))
        {
            return false;
        }
        value.write(
            (((((elem!(
                (*self).with(|__s| __s.buffer_.clone()),
                (*self).with(|__s| __s.offset_)
            )
            .read()) as u32)
                << 16)
                | (((elem!(
                    (*self).with(|__s| __s.buffer_.clone()),
                    ((*self).with(|__s| __s.offset_)).wrapping_add(1_usize)
                )
                .read()) as u32)
                    << 8))
                | ((elem!(
                    (*self).with(|__s| __s.buffer_.clone()),
                    ((*self).with(|__s| __s.offset_)).wrapping_add(2_usize)
                )
                .read()) as u32)),
        );
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(3_usize) });
        return true;
    }
    fn ReadU32(&self, mut value: Ptr<u32>) -> bool {
        if ((*self).with(|__s| __s.length_) < 4_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(4_usize))
        {
            return false;
        }
        {
            let mut __tmp_2 = { (value).to_any() };
            __tmp_2.memcpy(
                &((*self)
                    .with(|__s| __s.buffer_.clone())
                    .offset(((*self).with(|__s| __s.offset_)) as isize))
                .to_any(),
                ::std::mem::size_of::<u32>(),
            );
            (__tmp_2).clone()
        };
        let __rhs = u32::from_be((value.read()));
        value.write(__rhs);
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(4_usize) });
        return true;
    }
    fn ReadS32(&self, mut value: Ptr<i32>) -> bool {
        return ({ woff2_BufferImpl::ReadU32(self, value.reinterpret_cast::<u32>()) });
    }
    fn ReadTag(&self, mut value: Ptr<u32>) -> bool {
        if ((*self).with(|__s| __s.length_) < 4_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(4_usize))
        {
            return false;
        }
        {
            let mut __tmp_3 = { (value).to_any() };
            __tmp_3.memcpy(
                &((*self)
                    .with(|__s| __s.buffer_.clone())
                    .offset(((*self).with(|__s| __s.offset_)) as isize))
                .to_any(),
                ::std::mem::size_of::<u32>(),
            );
            (__tmp_3).clone()
        };
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(4_usize) });
        return true;
    }
    fn ReadR64(&self, mut value: Ptr<u64>) -> bool {
        if ((*self).with(|__s| __s.length_) < 8_usize)
            || ((*self).with(|__s| __s.offset_)
                > ((*self).with(|__s| __s.length_)).wrapping_sub(8_usize))
        {
            return false;
        }
        {
            let mut __tmp_4 = { (value).to_any() };
            __tmp_4.memcpy(
                &((*self)
                    .with(|__s| __s.buffer_.clone())
                    .offset(((*self).with(|__s| __s.offset_)) as isize))
                .to_any(),
                ::std::mem::size_of::<u64>(),
            );
            (__tmp_4).clone()
        };
        field!((*self), offset_).write({ ((*self).with(|__s| __s.offset_)).wrapping_add(8_usize) });
        return true;
    }
    fn buffer(&self) -> Ptr<u8> {
        return (*self).with(|__s| __s.buffer_.clone());
    }
    fn offset(&self) -> usize {
        return (*self).with(|__s| __s.offset_);
    }
    fn length(&self) -> usize {
        return (*self).with(|__s| __s.length_);
    }
    fn set_offset(&self, mut newoffset: usize) -> bool {
        if (newoffset > (*self).with(|__s| __s.length_)) {
            return false;
        }
        field!((*self), offset_).write(newoffset);
        return true;
    }
}
pub trait woff2_TableImpl {
    fn operator_lt(&self, other: Ptr<woff2_Table>) -> bool;
}
impl woff2_TableImpl for Ptr<woff2_Table> {
    fn operator_lt(&self, other: Ptr<woff2_Table>) -> bool {
        return ({ (*self).with(|__s| __s.tag) } < { other.with(|__s| __s.tag) });
    }
}
pub trait woff2_WOFF2MemoryOutImpl {
    fn construct(&self, mut buf: Ptr<u8>, mut buf_size: usize) {
        unimplemented!()
    }
}
impl woff2_WOFF2MemoryOutImpl for Ptr<woff2_WOFF2MemoryOut> {
    fn construct(&self, mut buf: Ptr<u8>, mut buf_size: usize) {
        field!((*self), buf_).write((buf).clone());
        field!((*self), buf_size_).write(buf_size);
        field!((*self), offset_).write(0_usize);
    }
}
pub trait woff2_WOFF2StringOutImpl {
    fn construct(&self, mut buf: Ptr<Vec<i8>>) {
        unimplemented!()
    }
    fn MaxSize(&self) -> usize;
    fn SetMaxSize(&self, mut max_size: usize) {
        unimplemented!()
    }
}
impl woff2_WOFF2StringOutImpl for Ptr<woff2_WOFF2StringOut> {
    fn MaxSize(&self) -> usize {
        return (*self).with(|__s| __s.max_size_);
    }
    fn construct(&self, mut buf: Ptr<Vec<i8>>) {
        field!((*self), buf_).write((buf).clone());
        field!((*self), max_size_).write(kDefaultMaxSize_28.with(|rc| *rc.borrow()));
        field!((*self), offset_).write(0_usize);
    }
    fn SetMaxSize(&self, mut max_size: usize) {
        field!((*self), max_size_).write(max_size);
        if ((*self).with(|__s| __s.offset_) > (*self).with(|__s| __s.max_size_)) {
            field!((*self), offset_).write((*self).with(|__s| __s.max_size_));
        }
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

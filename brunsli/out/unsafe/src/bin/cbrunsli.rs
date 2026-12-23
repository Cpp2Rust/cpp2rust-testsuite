#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut BRUNSLI_ANS_LOG_TAB_SIZE_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 10 });
pub static mut BRUNSLI_ANS_TAB_SIZE_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        ((1) << (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)))
    });
pub static mut kFallbackVersion_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut kDCTBlockSize_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 64 });
pub static mut kMaxComponents_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut kMaxQuantTables_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut kMaxHuffmanTables_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4 });
pub static mut kJpegHuffmanMaxBitLength_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 16 });
pub static mut kJpegHuffmanAlphabetSize_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 256 });
pub static mut kJpegDCAlphabetSize_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 12 });
pub static mut kMaxDHTMarkers_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 512 });
pub static mut kMaxDimPixels_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 65535 });
pub static mut kDefaultQuantMatrix_12: std::cell::LazyCell<[[u8; 64]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                16_u8, 11_u8, 10_u8, 16_u8, 24_u8, 40_u8, 51_u8, 61_u8, 12_u8, 12_u8, 14_u8, 19_u8,
                26_u8, 58_u8, 60_u8, 55_u8, 14_u8, 13_u8, 16_u8, 24_u8, 40_u8, 57_u8, 69_u8, 56_u8,
                14_u8, 17_u8, 22_u8, 29_u8, 51_u8, 87_u8, 80_u8, 62_u8, 18_u8, 22_u8, 37_u8, 56_u8,
                68_u8, 109_u8, 103_u8, 77_u8, 24_u8, 35_u8, 55_u8, 64_u8, 81_u8, 104_u8, 113_u8,
                92_u8, 49_u8, 64_u8, 78_u8, 87_u8, 103_u8, 121_u8, 120_u8, 101_u8, 72_u8, 92_u8,
                95_u8, 98_u8, 112_u8, 100_u8, 103_u8, 99_u8,
            ],
            [
                17_u8, 18_u8, 24_u8, 47_u8, 99_u8, 99_u8, 99_u8, 99_u8, 18_u8, 21_u8, 26_u8, 66_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 24_u8, 26_u8, 56_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                47_u8, 66_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8,
            ],
        ]
    });
pub static mut kJPEGNaturalOrder_13: std::cell::LazyCell<[u32; 80]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u32, 1_u32, 8_u32, 16_u32, 9_u32, 2_u32, 3_u32, 10_u32, 17_u32, 24_u32, 32_u32,
            25_u32, 18_u32, 11_u32, 4_u32, 5_u32, 12_u32, 19_u32, 26_u32, 33_u32, 40_u32, 48_u32,
            41_u32, 34_u32, 27_u32, 20_u32, 13_u32, 6_u32, 7_u32, 14_u32, 21_u32, 28_u32, 35_u32,
            42_u32, 49_u32, 56_u32, 57_u32, 50_u32, 43_u32, 36_u32, 29_u32, 22_u32, 15_u32, 23_u32,
            30_u32, 37_u32, 44_u32, 51_u32, 58_u32, 59_u32, 52_u32, 45_u32, 38_u32, 31_u32, 39_u32,
            46_u32, 53_u32, 60_u32, 61_u32, 54_u32, 47_u32, 55_u32, 62_u32, 63_u32, 63_u32, 63_u32,
            63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32,
            63_u32, 63_u32, 63_u32,
        ]
    });
pub static mut kJPEGZigZagOrder_14: std::cell::LazyCell<[u32; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u32, 1_u32, 5_u32, 6_u32, 14_u32, 15_u32, 27_u32, 28_u32, 2_u32, 4_u32, 7_u32,
            13_u32, 16_u32, 26_u32, 29_u32, 42_u32, 3_u32, 8_u32, 12_u32, 17_u32, 25_u32, 30_u32,
            41_u32, 43_u32, 9_u32, 11_u32, 18_u32, 24_u32, 31_u32, 40_u32, 44_u32, 53_u32, 10_u32,
            19_u32, 23_u32, 32_u32, 39_u32, 45_u32, 52_u32, 54_u32, 20_u32, 22_u32, 33_u32, 38_u32,
            46_u32, 51_u32, 55_u32, 60_u32, 21_u32, 34_u32, 37_u32, 47_u32, 50_u32, 56_u32, 59_u32,
            61_u32, 35_u32, 36_u32, 48_u32, 49_u32, 57_u32, 58_u32, 62_u32, 63_u32,
        ]
    });
pub type brunsli_JPEGReadError = i32;
pub const brunsli_JPEGReadError_OK: brunsli_JPEGReadError = 0;
pub const brunsli_JPEGReadError_SOI_NOT_FOUND: brunsli_JPEGReadError = 1;
pub const brunsli_JPEGReadError_SOF_NOT_FOUND: brunsli_JPEGReadError = 2;
pub const brunsli_JPEGReadError_UNEXPECTED_EOF: brunsli_JPEGReadError = 3;
pub const brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND: brunsli_JPEGReadError = 4;
pub const brunsli_JPEGReadError_UNSUPPORTED_MARKER: brunsli_JPEGReadError = 5;
pub const brunsli_JPEGReadError_WRONG_MARKER_SIZE: brunsli_JPEGReadError = 6;
pub const brunsli_JPEGReadError_INVALID_PRECISION: brunsli_JPEGReadError = 7;
pub const brunsli_JPEGReadError_INVALID_WIDTH: brunsli_JPEGReadError = 8;
pub const brunsli_JPEGReadError_INVALID_HEIGHT: brunsli_JPEGReadError = 9;
pub const brunsli_JPEGReadError_INVALID_NUMCOMP: brunsli_JPEGReadError = 10;
pub const brunsli_JPEGReadError_INVALID_SAMP_FACTOR: brunsli_JPEGReadError = 11;
pub const brunsli_JPEGReadError_INVALID_START_OF_SCAN: brunsli_JPEGReadError = 12;
pub const brunsli_JPEGReadError_INVALID_END_OF_SCAN: brunsli_JPEGReadError = 13;
pub const brunsli_JPEGReadError_INVALID_SCAN_BIT_POSITION: brunsli_JPEGReadError = 14;
pub const brunsli_JPEGReadError_INVALID_COMPS_IN_SCAN: brunsli_JPEGReadError = 15;
pub const brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX: brunsli_JPEGReadError = 16;
pub const brunsli_JPEGReadError_INVALID_QUANT_TBL_INDEX: brunsli_JPEGReadError = 17;
pub const brunsli_JPEGReadError_INVALID_QUANT_VAL: brunsli_JPEGReadError = 18;
pub const brunsli_JPEGReadError_INVALID_MARKER_LEN: brunsli_JPEGReadError = 19;
pub const brunsli_JPEGReadError_INVALID_SAMPLING_FACTORS: brunsli_JPEGReadError = 20;
pub const brunsli_JPEGReadError_INVALID_HUFFMAN_CODE: brunsli_JPEGReadError = 21;
pub const brunsli_JPEGReadError_INVALID_SYMBOL: brunsli_JPEGReadError = 22;
pub const brunsli_JPEGReadError_NON_REPRESENTABLE_DC_COEFF: brunsli_JPEGReadError = 23;
pub const brunsli_JPEGReadError_NON_REPRESENTABLE_AC_COEFF: brunsli_JPEGReadError = 24;
pub const brunsli_JPEGReadError_INVALID_SCAN: brunsli_JPEGReadError = 25;
pub const brunsli_JPEGReadError_OVERLAPPING_SCANS: brunsli_JPEGReadError = 26;
pub const brunsli_JPEGReadError_INVALID_SCAN_ORDER: brunsli_JPEGReadError = 27;
pub const brunsli_JPEGReadError_EXTRA_ZERO_RUN: brunsli_JPEGReadError = 28;
pub const brunsli_JPEGReadError_DUPLICATE_DRI: brunsli_JPEGReadError = 29;
pub const brunsli_JPEGReadError_DUPLICATE_SOF: brunsli_JPEGReadError = 30;
pub const brunsli_JPEGReadError_WRONG_RESTART_MARKER: brunsli_JPEGReadError = 31;
pub const brunsli_JPEGReadError_DUPLICATE_COMPONENT_ID: brunsli_JPEGReadError = 32;
pub const brunsli_JPEGReadError_COMPONENT_NOT_FOUND: brunsli_JPEGReadError = 33;
pub const brunsli_JPEGReadError_HUFFMAN_TABLE_NOT_FOUND: brunsli_JPEGReadError = 34;
pub const brunsli_JPEGReadError_HUFFMAN_TABLE_ERROR: brunsli_JPEGReadError = 35;
pub const brunsli_JPEGReadError_QUANT_TABLE_NOT_FOUND: brunsli_JPEGReadError = 36;
pub const brunsli_JPEGReadError_EMPTY_DHT: brunsli_JPEGReadError = 37;
pub const brunsli_JPEGReadError_EMPTY_DQT: brunsli_JPEGReadError = 38;
pub const brunsli_JPEGReadError_OUT_OF_BAND_COEFF: brunsli_JPEGReadError = 39;
pub const brunsli_JPEGReadError_EOB_RUN_TOO_LONG: brunsli_JPEGReadError = 40;
pub const brunsli_JPEGReadError_IMAGE_TOO_LARGE: brunsli_JPEGReadError = 41;
pub const brunsli_JPEGReadError_INVALID_QUANT_TBL_PRECISION: brunsli_JPEGReadError = 42;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_JPEGQuantTable {
    pub values: [i32; 64],
    pub precision: i32,
    pub index: i32,
    pub is_last: bool,
}
impl brunsli_JPEGQuantTable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).values).write(std::array::from_fn::<_, 64, _>(|_| 0_i32));
        (&raw mut (*this).precision).write(0);
        (&raw mut (*this).index).write(0);
        (&raw mut (*this).is_last).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_JPEGHuffmanCode {
    pub counts: [i32; 17],
    pub values: [i32; 257],
    pub slot_id: i32,
    pub is_last: bool,
}
impl brunsli_JPEGHuffmanCode {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).counts).write(std::array::from_fn::<_, 17, _>(|_| 0_i32));
        (&raw mut (*this).values).write(std::array::from_fn::<_, 257, _>(|_| 0_i32));
        (&raw mut (*this).slot_id).write(0);
        (&raw mut (*this).is_last).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_JPEGComponentScanInfo {
    pub comp_idx: u8,
    pub dc_tbl_idx: i32,
    pub ac_tbl_idx: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    pub block_idx: i32,
    pub num_extra_zero_runs: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_JPEGScanInfo {
    pub Ss: i32,
    pub Se: i32,
    pub Ah: i32,
    pub Al: i32,
    pub num_components: usize,
    pub components: [brunsli_JPEGComponentScanInfo; 4],
    pub reset_points: CxxVector<i32>,
    pub extra_zero_runs: CxxVector<brunsli_JPEGScanInfo_ExtraZeroRunInfo>,
}
impl brunsli_JPEGScanInfo {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_JPEGScanInfo>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_JPEGScanInfo);
        (&raw mut (*this).Ss).write((*_a0).Ss);
        (&raw mut (*this).Se).write((*_a0).Se);
        (&raw mut (*this).Ah).write((*_a0).Ah);
        (&raw mut (*this).Al).write((*_a0).Al);
        (&raw mut (*this).num_components).write((*_a0).num_components);
        for __i in 0..4 {
            Constructor::construct(
                &raw mut (*(&raw mut (*this).components))[__i],
                ((&raw mut ((&mut (*_a0)).components)[__i]).bind_rvalue(),),
            );
        }
        Constructor::construct(
            (&raw mut (*this).reset_points),
            ((&mut (*_a0).reset_points).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).extra_zero_runs),
            ((&mut (*_a0).extra_zero_runs).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).Ss).write(0_i32);
        (&raw mut (*this).Se).write(0_i32);
        (&raw mut (*this).Ah).write(0_i32);
        (&raw mut (*this).Al).write(0_i32);
        (&raw mut (*this).num_components).write(0_usize);
        (&raw mut (*this).components).write(std::array::from_fn::<_, 4, _>(|_| {
            <brunsli_JPEGComponentScanInfo>::default()
        }));
        Constructor::construct((&raw mut (*this).reset_points), ());
        Constructor::construct((&raw mut (*this).extra_zero_runs), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_JPEGComponent {
    pub id: i32,
    pub h_samp_factor: i32,
    pub v_samp_factor: i32,
    pub quant_idx: u8,
    pub width_in_blocks: u32,
    pub height_in_blocks: u32,
    pub num_blocks: u32,
    pub coeffs: CxxVector<i16>,
}
impl brunsli_JPEGComponent {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).id).write(0);
        (&raw mut (*this).h_samp_factor).write(1);
        (&raw mut (*this).v_samp_factor).write(1);
        (&raw mut (*this).quant_idx).write(0_u8);
        (&raw mut (*this).width_in_blocks).write(0_u32);
        (&raw mut (*this).height_in_blocks).write(0_u32);
        (&raw mut (*this).num_blocks).write(0_u32);
        Constructor::construct((&raw mut (*this).coeffs), ());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_JPEGComponent>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_JPEGComponent);
        (&raw mut (*this).id).write((*_a0).id);
        (&raw mut (*this).h_samp_factor).write((*_a0).h_samp_factor);
        (&raw mut (*this).v_samp_factor).write((*_a0).v_samp_factor);
        (&raw mut (*this).quant_idx).write((*_a0).quant_idx);
        (&raw mut (*this).width_in_blocks).write((*_a0).width_in_blocks);
        (&raw mut (*this).height_in_blocks).write((*_a0).height_in_blocks);
        (&raw mut (*this).num_blocks).write((*_a0).num_blocks);
        Constructor::construct(
            (&raw mut (*this).coeffs),
            ((&mut (*_a0).coeffs).bind_rvalue(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_JPEGData {
    pub width: i32,
    pub height: i32,
    pub version: i32,
    pub max_h_samp_factor: i32,
    pub max_v_samp_factor: i32,
    pub MCU_rows: i32,
    pub MCU_cols: i32,
    pub restart_interval: i32,
    pub app_data: CxxVector<CxxVector<u8>>,
    pub com_data: CxxVector<CxxVector<u8>>,
    pub quant: CxxVector<brunsli_JPEGQuantTable>,
    pub huffman_code: CxxVector<brunsli_JPEGHuffmanCode>,
    pub components: CxxVector<brunsli_JPEGComponent>,
    pub scan_info: CxxVector<brunsli_JPEGScanInfo>,
    pub marker_order: CxxVector<u8>,
    pub inter_marker_data: CxxVector<CxxVector<u8>>,
    pub tail_data: CxxVector<u8>,
    pub original_jpg: *const u8,
    pub original_jpg_size: usize,
    pub error: brunsli_JPEGReadError,
    pub has_zero_padding_bit: bool,
    pub padding_bits: CxxVector<i32>,
}
impl brunsli_JPEGData {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).width).write(0);
        (&raw mut (*this).height).write(0);
        (&raw mut (*this).version).write(2);
        (&raw mut (*this).max_h_samp_factor).write(1);
        (&raw mut (*this).max_v_samp_factor).write(1);
        (&raw mut (*this).MCU_rows).write(0);
        (&raw mut (*this).MCU_cols).write(0);
        (&raw mut (*this).restart_interval).write(0);
        Constructor::construct((&raw mut (*this).app_data), ());
        Constructor::construct((&raw mut (*this).com_data), ());
        Constructor::construct((&raw mut (*this).quant), ());
        Constructor::construct((&raw mut (*this).huffman_code), ());
        Constructor::construct((&raw mut (*this).components), ());
        Constructor::construct((&raw mut (*this).scan_info), ());
        Constructor::construct((&raw mut (*this).marker_order), ());
        Constructor::construct((&raw mut (*this).inter_marker_data), ());
        Constructor::construct((&raw mut (*this).tail_data), ());
        (&raw mut (*this).original_jpg).write(std::ptr::null());
        (&raw mut (*this).original_jpg_size).write(0_usize);
        (&raw mut (*this).error).write(brunsli_JPEGReadError_OK);
        (&raw mut (*this).has_zero_padding_bit).write(false);
        Constructor::construct((&raw mut (*this).padding_bits), ());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_JPEGData>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_JPEGData);
        (&raw mut (*this).width).write((*_a0).width);
        (&raw mut (*this).height).write((*_a0).height);
        (&raw mut (*this).version).write((*_a0).version);
        (&raw mut (*this).max_h_samp_factor).write((*_a0).max_h_samp_factor);
        (&raw mut (*this).max_v_samp_factor).write((*_a0).max_v_samp_factor);
        (&raw mut (*this).MCU_rows).write((*_a0).MCU_rows);
        (&raw mut (*this).MCU_cols).write((*_a0).MCU_cols);
        (&raw mut (*this).restart_interval).write((*_a0).restart_interval);
        Constructor::construct(
            (&raw mut (*this).app_data),
            ((&mut (*_a0).app_data).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).com_data),
            ((&mut (*_a0).com_data).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).quant),
            ((&mut (*_a0).quant).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).huffman_code),
            ((&mut (*_a0).huffman_code).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).components),
            ((&mut (*_a0).components).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).scan_info),
            ((&mut (*_a0).scan_info).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).marker_order),
            ((&mut (*_a0).marker_order).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).inter_marker_data),
            ((&mut (*_a0).inter_marker_data).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).tail_data),
            ((&mut (*_a0).tail_data).bind_rvalue(),),
        );
        (&raw mut (*this).original_jpg).write((*_a0).original_jpg);
        (&raw mut (*this).original_jpg_size).write((*_a0).original_jpg_size);
        (&raw mut (*this).error).write((*_a0).error);
        (&raw mut (*this).has_zero_padding_bit).write((*_a0).has_zero_padding_bit);
        Constructor::construct(
            (&raw mut (*this).padding_bits),
            ((&mut (*_a0).padding_bits).bind_rvalue(),),
        );
    }
}
pub unsafe fn JPEGDataIs420_15(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    return ((((((((((CxxVector::size((&(*jpg).components).bind_lvalue_const()))
        == (3_usize))
        && (((*jpg).max_h_samp_factor) == (2)))
        && (((*jpg).max_v_samp_factor) == (2)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (0_usize),
        ))
        .h_samp_factor)
            == (2)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (0_usize),
        ))
        .v_samp_factor)
            == (2)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (1_usize),
        ))
        .h_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (1_usize)))
            .v_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (2_usize)))
            .h_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (2_usize)))
            .v_samp_factor)
            == (1)));
}
pub unsafe fn JPEGDataIs444_16(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    return ((((((((((CxxVector::size((&(*jpg).components).bind_lvalue_const()))
        == (3_usize))
        && (((*jpg).max_h_samp_factor) == (1)))
        && (((*jpg).max_v_samp_factor) == (1)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (0_usize),
        ))
        .h_samp_factor)
            == (1)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (0_usize),
        ))
        .v_samp_factor)
            == (1)))
        && (((*CxxVector::element_const(
            (&(*jpg).components).bind_lvalue_const(),
            (1_usize),
        ))
        .h_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (1_usize)))
            .v_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (2_usize)))
            .h_samp_factor)
            == (1)))
        && (((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (2_usize)))
            .v_samp_factor)
            == (1)));
}
pub unsafe fn PaddingBitsLimit_17(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> u64 {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let num_blocks: u64 = ((((*jpg).width as u64).wrapping_add(15_u64)) >> (3_u32))
        .wrapping_mul(((((*jpg).height as u64).wrapping_add(15_u64)) >> (3_u32)));
    return (((7_u64).wrapping_mul(num_blocks))
        .wrapping_mul((CxxVector::size((&(*jpg).components).bind_lvalue_const()) as u64)))
    .wrapping_add(256_u64);
}
pub static mut kBrunsliMaxNumBlocks_18: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (((1_u64) << (21)) as usize) });
pub static mut kBrunsliMaxDCAbsVal_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2054 });
pub static mut kMaxContextMapAlphabetSize_20: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 272_usize });
pub static mut kHuffmanTableBits_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 8_u32 });
pub static mut kMaxHuffmanBits_22: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 15_usize });
pub static mut kBrunsliShortMarkerLimit_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((64) + ((3) * (256))) });
pub static mut kBrunsliMultibyteMarkerLimit_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1024 });
pub static mut kBrunsliWiringTypeVarint_25: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 0_u8 });
pub static mut kBrunsliWiringTypeLengthDelimited_26: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 2_u8 });
pub static mut kBrunsliMaxSampling_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 15 });
pub unsafe fn ValueMarker_28(mut tag: u8) -> u8 {
    return ((((tag as i32) << (3))
        | ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliWiringTypeVarint_25)) as i32))
        as u8);
}
pub unsafe fn SectionMarker_29(mut tag: u8) -> u8 {
    return ((((tag as i32) << (3))
        | ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliWiringTypeLengthDelimited_26))
            as i32)) as u8);
}
pub static mut kBrunsliSignatureTag_30: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 1_u8 });
pub static mut kBrunsliHeaderTag_31: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 2_u8 });
pub static mut kBrunsliMetaDataTag_32: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 3_u8 });
pub static mut kBrunsliJPEGInternalsTag_33: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 4_u8 });
pub static mut kBrunsliQuantDataTag_34: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 5_u8 });
pub static mut kBrunsliHistogramDataTag_35: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 6_u8 });
pub static mut kBrunsliDCDataTag_36: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 7_u8 });
pub static mut kBrunsliACDataTag_37: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 8_u8 });
pub static mut kBrunsliOriginalJpgTag_38: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 9_u8 });
pub static mut kBrunsliHeaderWidthTag_39: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 1_u8 });
pub static mut kBrunsliHeaderHeightTag_40: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 2_u8 });
pub static mut kBrunsliHeaderVersionCompTag_41: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 3_u8 });
pub static mut kBrunsliHeaderSubsamplingTag_42: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 4_u8 });
pub static mut kBrunsliSignatureSize_43: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 6_usize });
pub static mut kMaxApp0Densities_45: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 8_usize });
pub static mut kApp0Densities_46: std::cell::LazyCell<[u16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_u16, 72_u16, 96_u16, 100_u16, 150_u16, 180_u16, 240_u16, 300_u16,
        ]
    });
pub static mut kNumStockQuantTables_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut kStockQuantizationTables_48: std::cell::LazyCell<[[[u8; 64]; 8]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                [
                    3_u8, 2_u8, 2_u8, 3_u8, 5_u8, 8_u8, 10_u8, 12_u8, 2_u8, 2_u8, 3_u8, 4_u8, 5_u8,
                    12_u8, 12_u8, 11_u8, 3_u8, 3_u8, 3_u8, 5_u8, 8_u8, 11_u8, 14_u8, 11_u8, 3_u8,
                    3_u8, 4_u8, 6_u8, 10_u8, 17_u8, 16_u8, 12_u8, 4_u8, 4_u8, 7_u8, 11_u8, 14_u8,
                    22_u8, 21_u8, 15_u8, 5_u8, 7_u8, 11_u8, 13_u8, 16_u8, 21_u8, 23_u8, 18_u8,
                    10_u8, 13_u8, 16_u8, 17_u8, 21_u8, 24_u8, 24_u8, 20_u8, 14_u8, 18_u8, 19_u8,
                    20_u8, 22_u8, 20_u8, 21_u8, 20_u8,
                ],
                [
                    8_u8, 6_u8, 5_u8, 8_u8, 12_u8, 20_u8, 26_u8, 31_u8, 6_u8, 6_u8, 7_u8, 10_u8,
                    13_u8, 29_u8, 30_u8, 28_u8, 7_u8, 7_u8, 8_u8, 12_u8, 20_u8, 29_u8, 35_u8,
                    28_u8, 7_u8, 9_u8, 11_u8, 15_u8, 26_u8, 44_u8, 40_u8, 31_u8, 9_u8, 11_u8,
                    19_u8, 28_u8, 34_u8, 55_u8, 52_u8, 39_u8, 12_u8, 18_u8, 28_u8, 32_u8, 41_u8,
                    52_u8, 57_u8, 46_u8, 25_u8, 32_u8, 39_u8, 44_u8, 52_u8, 61_u8, 60_u8, 51_u8,
                    36_u8, 46_u8, 48_u8, 49_u8, 56_u8, 50_u8, 52_u8, 50_u8,
                ],
                [
                    6_u8, 4_u8, 4_u8, 6_u8, 10_u8, 16_u8, 20_u8, 24_u8, 5_u8, 5_u8, 6_u8, 8_u8,
                    10_u8, 23_u8, 24_u8, 22_u8, 6_u8, 5_u8, 6_u8, 10_u8, 16_u8, 23_u8, 28_u8,
                    22_u8, 6_u8, 7_u8, 9_u8, 12_u8, 20_u8, 35_u8, 32_u8, 25_u8, 7_u8, 9_u8, 15_u8,
                    22_u8, 27_u8, 44_u8, 41_u8, 31_u8, 10_u8, 14_u8, 22_u8, 26_u8, 32_u8, 42_u8,
                    45_u8, 37_u8, 20_u8, 26_u8, 31_u8, 35_u8, 41_u8, 48_u8, 48_u8, 40_u8, 29_u8,
                    37_u8, 38_u8, 39_u8, 45_u8, 40_u8, 41_u8, 40_u8,
                ],
                [
                    5_u8, 3_u8, 3_u8, 5_u8, 7_u8, 12_u8, 15_u8, 18_u8, 4_u8, 4_u8, 4_u8, 6_u8,
                    8_u8, 17_u8, 18_u8, 17_u8, 4_u8, 4_u8, 5_u8, 7_u8, 12_u8, 17_u8, 21_u8, 17_u8,
                    4_u8, 5_u8, 7_u8, 9_u8, 15_u8, 26_u8, 24_u8, 19_u8, 5_u8, 7_u8, 11_u8, 17_u8,
                    20_u8, 33_u8, 31_u8, 23_u8, 7_u8, 11_u8, 17_u8, 19_u8, 24_u8, 31_u8, 34_u8,
                    28_u8, 15_u8, 19_u8, 23_u8, 26_u8, 31_u8, 36_u8, 36_u8, 30_u8, 22_u8, 28_u8,
                    29_u8, 29_u8, 34_u8, 30_u8, 31_u8, 30_u8,
                ],
                [
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                ],
                [
                    2_u8, 1_u8, 1_u8, 2_u8, 2_u8, 4_u8, 5_u8, 6_u8, 1_u8, 1_u8, 1_u8, 2_u8, 3_u8,
                    6_u8, 6_u8, 6_u8, 1_u8, 1_u8, 2_u8, 2_u8, 4_u8, 6_u8, 7_u8, 6_u8, 1_u8, 2_u8,
                    2_u8, 3_u8, 5_u8, 9_u8, 8_u8, 6_u8, 2_u8, 2_u8, 4_u8, 6_u8, 7_u8, 11_u8, 10_u8,
                    8_u8, 2_u8, 4_u8, 6_u8, 6_u8, 8_u8, 10_u8, 11_u8, 9_u8, 5_u8, 6_u8, 8_u8, 9_u8,
                    10_u8, 12_u8, 12_u8, 10_u8, 7_u8, 9_u8, 10_u8, 10_u8, 11_u8, 10_u8, 10_u8,
                    10_u8,
                ],
                [
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8,
                    3_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 3_u8, 3_u8, 1_u8, 1_u8, 1_u8, 2_u8,
                    2_u8, 3_u8, 3_u8, 3_u8, 1_u8, 1_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                ],
                [
                    10_u8, 7_u8, 6_u8, 10_u8, 14_u8, 24_u8, 31_u8, 37_u8, 7_u8, 7_u8, 8_u8, 11_u8,
                    16_u8, 35_u8, 36_u8, 33_u8, 8_u8, 8_u8, 10_u8, 14_u8, 24_u8, 34_u8, 41_u8,
                    34_u8, 8_u8, 10_u8, 13_u8, 17_u8, 31_u8, 52_u8, 48_u8, 37_u8, 11_u8, 13_u8,
                    22_u8, 34_u8, 41_u8, 65_u8, 62_u8, 46_u8, 14_u8, 21_u8, 33_u8, 38_u8, 49_u8,
                    62_u8, 68_u8, 55_u8, 29_u8, 38_u8, 47_u8, 52_u8, 62_u8, 73_u8, 72_u8, 61_u8,
                    43_u8, 55_u8, 57_u8, 59_u8, 67_u8, 60_u8, 62_u8, 59_u8,
                ],
            ],
            [
                [
                    9_u8, 9_u8, 9_u8, 12_u8, 11_u8, 12_u8, 24_u8, 13_u8, 13_u8, 24_u8, 50_u8,
                    33_u8, 28_u8, 33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                ],
                [
                    3_u8, 4_u8, 5_u8, 9_u8, 20_u8, 20_u8, 20_u8, 20_u8, 4_u8, 4_u8, 5_u8, 13_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 5_u8, 5_u8, 11_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 9_u8, 13_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                ],
                [
                    9_u8, 9_u8, 12_u8, 24_u8, 50_u8, 50_u8, 50_u8, 50_u8, 9_u8, 11_u8, 13_u8,
                    33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 12_u8, 13_u8, 28_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 24_u8, 33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                ],
                [
                    5_u8, 5_u8, 7_u8, 14_u8, 30_u8, 30_u8, 30_u8, 30_u8, 5_u8, 6_u8, 8_u8, 20_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 7_u8, 8_u8, 17_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 14_u8, 20_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                ],
                [
                    7_u8, 7_u8, 10_u8, 19_u8, 40_u8, 40_u8, 40_u8, 40_u8, 7_u8, 8_u8, 10_u8, 26_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 10_u8, 10_u8, 22_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 19_u8, 26_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                ],
                [
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                ],
                [
                    2_u8, 2_u8, 2_u8, 5_u8, 10_u8, 10_u8, 10_u8, 10_u8, 2_u8, 2_u8, 3_u8, 7_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 2_u8, 3_u8, 6_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 5_u8, 7_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                ],
                [
                    10_u8, 11_u8, 14_u8, 28_u8, 59_u8, 59_u8, 59_u8, 59_u8, 11_u8, 13_u8, 16_u8,
                    40_u8, 59_u8, 59_u8, 59_u8, 59_u8, 14_u8, 16_u8, 34_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 28_u8, 40_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                ],
            ],
        ]
    });
pub static mut kComponentIds123_49: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut kComponentIdsGray_50: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut kComponentIdsRGB_51: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut kComponentIdsCustom_52: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3 });
pub static mut kNumStockDCHuffmanCodes_53: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut kStockDCHuffmanCodeCounts_54: std::cell::LazyCell<[[i32; 16]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0],
            [0, 1, 5, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0],
        ]
    });
pub static mut kStockDCHuffmanCodeValues_55: std::cell::LazyCell<[[i32; 13]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 256],
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 256],
        ]
    });
pub static mut kNumStockACHuffmanCodes_56: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut kStockACHuffmanCodeCounts_57: std::cell::LazyCell<[[i32; 16]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 126],
            [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 120],
        ]
    });
pub static mut kStockACHuffmanCodeTotalCount_58: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 163 });
pub static mut kStockACHuffmanCodeValues_59: std::cell::LazyCell<[[i32; 163]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                1, 2, 3, 0, 4, 17, 5, 18, 33, 49, 65, 6, 19, 81, 97, 7, 34, 113, 20, 50, 129, 145,
                161, 8, 35, 66, 177, 193, 21, 82, 209, 240, 36, 51, 98, 114, 130, 9, 10, 22, 23,
                24, 25, 26, 37, 38, 39, 40, 41, 42, 52, 53, 54, 55, 56, 57, 58, 67, 68, 69, 70, 71,
                72, 73, 74, 83, 84, 85, 86, 87, 88, 89, 90, 99, 100, 101, 102, 103, 104, 105, 106,
                115, 116, 117, 118, 119, 120, 121, 122, 131, 132, 133, 134, 135, 136, 137, 138,
                146, 147, 148, 149, 150, 151, 152, 153, 154, 162, 163, 164, 165, 166, 167, 168,
                169, 170, 178, 179, 180, 181, 182, 183, 184, 185, 186, 194, 195, 196, 197, 198,
                199, 200, 201, 202, 210, 211, 212, 213, 214, 215, 216, 217, 218, 225, 226, 227,
                228, 229, 230, 231, 232, 233, 234, 241, 242, 243, 244, 245, 246, 247, 248, 249,
                250, 256,
            ],
            [
                0, 1, 2, 3, 17, 4, 5, 33, 49, 6, 18, 65, 81, 7, 97, 113, 19, 34, 50, 129, 8, 20,
                66, 145, 161, 177, 193, 9, 35, 51, 82, 240, 21, 98, 114, 209, 10, 22, 36, 52, 225,
                37, 241, 23, 24, 25, 26, 38, 39, 40, 41, 42, 53, 54, 55, 56, 57, 58, 67, 68, 69,
                70, 71, 72, 73, 74, 83, 84, 85, 86, 87, 88, 89, 90, 99, 100, 101, 102, 103, 104,
                105, 106, 115, 116, 117, 118, 119, 120, 121, 122, 130, 131, 132, 133, 134, 135,
                136, 137, 138, 146, 147, 148, 149, 150, 151, 152, 153, 154, 162, 163, 164, 165,
                166, 167, 168, 169, 170, 178, 179, 180, 181, 182, 183, 184, 185, 186, 194, 195,
                196, 197, 198, 199, 200, 201, 202, 210, 211, 212, 213, 214, 215, 216, 217, 218,
                226, 227, 228, 229, 230, 231, 232, 233, 234, 242, 243, 244, 245, 246, 247, 248,
                249, 250, 256,
            ],
        ]
    });
pub static mut kDefaultDCValues_60: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
            14_u8, 15_u8,
        ]
    });
pub static mut kDefaultACValues_61: std::cell::LazyCell<[u8; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_u8, 0_u8, 2_u8, 3_u8, 17_u8, 4_u8, 5_u8, 33_u8, 18_u8, 49_u8, 65_u8, 6_u8, 81_u8,
            19_u8, 97_u8, 7_u8, 34_u8, 113_u8, 50_u8, 129_u8, 20_u8, 145_u8, 161_u8, 8_u8, 35_u8,
            66_u8, 177_u8, 193_u8, 21_u8, 82_u8, 209_u8, 240_u8, 36_u8, 51_u8, 98_u8, 114_u8, 9_u8,
            130_u8, 10_u8, 22_u8, 52_u8, 225_u8, 23_u8, 37_u8, 241_u8, 24_u8, 25_u8, 26_u8, 38_u8,
            39_u8, 40_u8, 41_u8, 42_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 67_u8, 68_u8,
            69_u8, 70_u8, 71_u8, 72_u8, 73_u8, 74_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8,
            89_u8, 90_u8, 99_u8, 100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 115_u8,
            116_u8, 117_u8, 118_u8, 119_u8, 120_u8, 121_u8, 122_u8, 131_u8, 132_u8, 133_u8, 134_u8,
            135_u8, 136_u8, 137_u8, 138_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8,
            153_u8, 154_u8, 162_u8, 163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8,
            178_u8, 179_u8, 180_u8, 181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 194_u8, 195_u8,
            196_u8, 197_u8, 198_u8, 199_u8, 200_u8, 201_u8, 202_u8, 210_u8, 211_u8, 212_u8, 213_u8,
            214_u8, 215_u8, 216_u8, 217_u8, 218_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8,
            232_u8, 233_u8, 234_u8, 242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8,
            250_u8, 16_u8, 32_u8, 48_u8, 64_u8, 80_u8, 96_u8, 112_u8, 128_u8, 144_u8, 160_u8,
            176_u8, 192_u8, 208_u8, 11_u8, 12_u8, 13_u8, 14_u8, 15_u8, 27_u8, 28_u8, 29_u8, 30_u8,
            31_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 75_u8,
            76_u8, 77_u8, 78_u8, 79_u8, 91_u8, 92_u8, 93_u8, 94_u8, 95_u8, 107_u8, 108_u8, 109_u8,
            110_u8, 111_u8, 123_u8, 124_u8, 125_u8, 126_u8, 127_u8, 139_u8, 140_u8, 141_u8, 142_u8,
            143_u8, 155_u8, 156_u8, 157_u8, 158_u8, 159_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8,
            187_u8, 188_u8, 189_u8, 190_u8, 191_u8, 203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 219_u8,
            220_u8, 221_u8, 222_u8, 223_u8, 224_u8, 235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 251_u8,
            252_u8, 253_u8, 254_u8, 255_u8,
        ]
    });
pub static mut kBrunsliSignature_44: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            SectionMarker_29(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureTag_30)),
            ),
            4_u8,
            (('B' as libc::c_char) as u8),
            210_u8,
            213_u8,
            (('N' as libc::c_char) as u8),
        ]
    });
pub static mut AppData_0xe0_62: std::cell::LazyCell<[u8; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            224_u8,
            0_u8,
            16_u8,
            (('J' as libc::c_char) as u8),
            (('F' as libc::c_char) as u8),
            (('I' as libc::c_char) as u8),
            (('F' as libc::c_char) as u8),
            0_u8,
            1_u8,
            1_u8,
            0_u8,
            0_u8,
            1_u8,
            0_u8,
            1_u8,
            0_u8,
            0_u8,
        ]
    });
pub static mut AppData_0xec_64: std::cell::LazyCell<[u8; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            236_u8,
            0_u8,
            17_u8,
            (('D' as libc::c_char) as u8),
            (('u' as libc::c_char) as u8),
            (('c' as libc::c_char) as u8),
            (('k' as libc::c_char) as u8),
            (('y' as libc::c_char) as u8),
            0_u8,
            1_u8,
            0_u8,
            4_u8,
            0_u8,
            0_u8,
            0_u8,
            100_u8,
            0_u8,
            0_u8,
        ]
    });
pub static mut AppData_0xee_65: std::cell::LazyCell<[u8; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            238_u8,
            0_u8,
            14_u8,
            (('A' as libc::c_char) as u8),
            (('d' as libc::c_char) as u8),
            (('o' as libc::c_char) as u8),
            (('b' as libc::c_char) as u8),
            (('e' as libc::c_char) as u8),
            0_u8,
            100_u8,
            0_u8,
            0_u8,
            0_u8,
            0_u8,
            1_u8,
        ]
    });
pub static mut AppData_0xe2_63: std::cell::LazyCell<[u8; 3161]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            226_u8, 12_u8, 88_u8, 73_u8, 67_u8, 67_u8, 95_u8, 80_u8, 82_u8, 79_u8, 70_u8, 73_u8,
            76_u8, 69_u8, 0_u8, 1_u8, 1_u8, 0_u8, 0_u8, 12_u8, 72_u8, 76_u8, 105_u8, 110_u8,
            111_u8, 2_u8, 16_u8, 0_u8, 0_u8, 109_u8, 110_u8, 116_u8, 114_u8, 82_u8, 71_u8, 66_u8,
            32_u8, 88_u8, 89_u8, 90_u8, 32_u8, 7_u8, 206_u8, 0_u8, 2_u8, 0_u8, 9_u8, 0_u8, 6_u8,
            0_u8, 49_u8, 0_u8, 0_u8, 97_u8, 99_u8, 115_u8, 112_u8, 77_u8, 83_u8, 70_u8, 84_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 73_u8, 69_u8, 67_u8, 32_u8, 115_u8, 82_u8, 71_u8, 66_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 246_u8,
            214_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 211_u8, 45_u8, 72_u8, 80_u8, 32_u8, 32_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 17_u8, 99_u8, 112_u8, 114_u8, 116_u8, 0_u8, 0_u8, 1_u8,
            80_u8, 0_u8, 0_u8, 0_u8, 51_u8, 100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 1_u8,
            132_u8, 0_u8, 0_u8, 0_u8, 108_u8, 119_u8, 116_u8, 112_u8, 116_u8, 0_u8, 0_u8, 1_u8,
            240_u8, 0_u8, 0_u8, 0_u8, 20_u8, 98_u8, 107_u8, 112_u8, 116_u8, 0_u8, 0_u8, 2_u8, 4_u8,
            0_u8, 0_u8, 0_u8, 20_u8, 114_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8, 2_u8, 24_u8, 0_u8,
            0_u8, 0_u8, 20_u8, 103_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8, 2_u8, 44_u8, 0_u8, 0_u8,
            0_u8, 20_u8, 98_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8, 2_u8, 64_u8, 0_u8, 0_u8, 0_u8,
            20_u8, 100_u8, 109_u8, 110_u8, 100_u8, 0_u8, 0_u8, 2_u8, 84_u8, 0_u8, 0_u8, 0_u8,
            112_u8, 100_u8, 109_u8, 100_u8, 100_u8, 0_u8, 0_u8, 2_u8, 196_u8, 0_u8, 0_u8, 0_u8,
            136_u8, 118_u8, 117_u8, 101_u8, 100_u8, 0_u8, 0_u8, 3_u8, 76_u8, 0_u8, 0_u8, 0_u8,
            134_u8, 118_u8, 105_u8, 101_u8, 119_u8, 0_u8, 0_u8, 3_u8, 212_u8, 0_u8, 0_u8, 0_u8,
            36_u8, 108_u8, 117_u8, 109_u8, 105_u8, 0_u8, 0_u8, 3_u8, 248_u8, 0_u8, 0_u8, 0_u8,
            20_u8, 109_u8, 101_u8, 97_u8, 115_u8, 0_u8, 0_u8, 4_u8, 12_u8, 0_u8, 0_u8, 0_u8, 36_u8,
            116_u8, 101_u8, 99_u8, 104_u8, 0_u8, 0_u8, 4_u8, 48_u8, 0_u8, 0_u8, 0_u8, 12_u8,
            114_u8, 84_u8, 82_u8, 67_u8, 0_u8, 0_u8, 4_u8, 60_u8, 0_u8, 0_u8, 8_u8, 12_u8, 103_u8,
            84_u8, 82_u8, 67_u8, 0_u8, 0_u8, 4_u8, 60_u8, 0_u8, 0_u8, 8_u8, 12_u8, 98_u8, 84_u8,
            82_u8, 67_u8, 0_u8, 0_u8, 4_u8, 60_u8, 0_u8, 0_u8, 8_u8, 12_u8, 116_u8, 101_u8, 120_u8,
            116_u8, 0_u8, 0_u8, 0_u8, 0_u8, 67_u8, 111_u8, 112_u8, 121_u8, 114_u8, 105_u8, 103_u8,
            104_u8, 116_u8, 32_u8, 40_u8, 99_u8, 41_u8, 32_u8, 49_u8, 57_u8, 57_u8, 56_u8, 32_u8,
            72_u8, 101_u8, 119_u8, 108_u8, 101_u8, 116_u8, 116_u8, 45_u8, 80_u8, 97_u8, 99_u8,
            107_u8, 97_u8, 114_u8, 100_u8, 32_u8, 67_u8, 111_u8, 109_u8, 112_u8, 97_u8, 110_u8,
            121_u8, 0_u8, 0_u8, 100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 18_u8, 115_u8, 82_u8, 71_u8, 66_u8, 32_u8, 73_u8, 69_u8, 67_u8, 54_u8, 49_u8,
            57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 18_u8, 115_u8, 82_u8, 71_u8, 66_u8, 32_u8, 73_u8, 69_u8,
            67_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 243_u8, 81_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 1_u8, 22_u8, 204_u8, 88_u8, 89_u8,
            90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            111_u8, 162_u8, 0_u8, 0_u8, 56_u8, 245_u8, 0_u8, 0_u8, 3_u8, 144_u8, 88_u8, 89_u8,
            90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 98_u8, 153_u8, 0_u8, 0_u8, 183_u8,
            133_u8, 0_u8, 0_u8, 24_u8, 218_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 36_u8, 160_u8, 0_u8, 0_u8, 15_u8, 132_u8, 0_u8, 0_u8, 182_u8, 207_u8,
            100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 22_u8, 73_u8,
            69_u8, 67_u8, 32_u8, 104_u8, 116_u8, 116_u8, 112_u8, 58_u8, 47_u8, 47_u8, 119_u8,
            119_u8, 119_u8, 46_u8, 105_u8, 101_u8, 99_u8, 46_u8, 99_u8, 104_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 22_u8, 73_u8, 69_u8, 67_u8, 32_u8,
            104_u8, 116_u8, 116_u8, 112_u8, 58_u8, 47_u8, 47_u8, 119_u8, 119_u8, 119_u8, 46_u8,
            105_u8, 101_u8, 99_u8, 46_u8, 99_u8, 104_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 100_u8, 101_u8,
            115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 46_u8, 73_u8, 69_u8, 67_u8,
            32_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 32_u8, 68_u8,
            101_u8, 102_u8, 97_u8, 117_u8, 108_u8, 116_u8, 32_u8, 82_u8, 71_u8, 66_u8, 32_u8,
            99_u8, 111_u8, 108_u8, 111_u8, 117_u8, 114_u8, 32_u8, 115_u8, 112_u8, 97_u8, 99_u8,
            101_u8, 32_u8, 45_u8, 32_u8, 115_u8, 82_u8, 71_u8, 66_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 46_u8, 73_u8, 69_u8, 67_u8, 32_u8, 54_u8, 49_u8,
            57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 32_u8, 68_u8, 101_u8, 102_u8, 97_u8,
            117_u8, 108_u8, 116_u8, 32_u8, 82_u8, 71_u8, 66_u8, 32_u8, 99_u8, 111_u8, 108_u8,
            111_u8, 117_u8, 114_u8, 32_u8, 115_u8, 112_u8, 97_u8, 99_u8, 101_u8, 32_u8, 45_u8,
            32_u8, 115_u8, 82_u8, 71_u8, 66_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 44_u8, 82_u8,
            101_u8, 102_u8, 101_u8, 114_u8, 101_u8, 110_u8, 99_u8, 101_u8, 32_u8, 86_u8, 105_u8,
            101_u8, 119_u8, 105_u8, 110_u8, 103_u8, 32_u8, 67_u8, 111_u8, 110_u8, 100_u8, 105_u8,
            116_u8, 105_u8, 111_u8, 110_u8, 32_u8, 105_u8, 110_u8, 32_u8, 73_u8, 69_u8, 67_u8,
            54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 44_u8, 82_u8, 101_u8, 102_u8, 101_u8, 114_u8,
            101_u8, 110_u8, 99_u8, 101_u8, 32_u8, 86_u8, 105_u8, 101_u8, 119_u8, 105_u8, 110_u8,
            103_u8, 32_u8, 67_u8, 111_u8, 110_u8, 100_u8, 105_u8, 116_u8, 105_u8, 111_u8, 110_u8,
            32_u8, 105_u8, 110_u8, 32_u8, 73_u8, 69_u8, 67_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8,
            45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 118_u8, 105_u8, 101_u8, 119_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 19_u8,
            164_u8, 254_u8, 0_u8, 20_u8, 95_u8, 46_u8, 0_u8, 16_u8, 207_u8, 20_u8, 0_u8, 3_u8,
            237_u8, 204_u8, 0_u8, 4_u8, 19_u8, 11_u8, 0_u8, 3_u8, 92_u8, 158_u8, 0_u8, 0_u8, 0_u8,
            1_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 76_u8, 9_u8, 86_u8,
            0_u8, 80_u8, 0_u8, 0_u8, 0_u8, 87_u8, 31_u8, 231_u8, 109_u8, 101_u8, 97_u8, 115_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 143_u8,
            0_u8, 0_u8, 0_u8, 2_u8, 115_u8, 105_u8, 103_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 67_u8,
            82_u8, 84_u8, 32_u8, 99_u8, 117_u8, 114_u8, 118_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            4_u8, 0_u8, 0_u8, 0_u8, 0_u8, 5_u8, 0_u8, 10_u8, 0_u8, 15_u8, 0_u8, 20_u8, 0_u8, 25_u8,
            0_u8, 30_u8, 0_u8, 35_u8, 0_u8, 40_u8, 0_u8, 45_u8, 0_u8, 50_u8, 0_u8, 55_u8, 0_u8,
            59_u8, 0_u8, 64_u8, 0_u8, 69_u8, 0_u8, 74_u8, 0_u8, 79_u8, 0_u8, 84_u8, 0_u8, 89_u8,
            0_u8, 94_u8, 0_u8, 99_u8, 0_u8, 104_u8, 0_u8, 109_u8, 0_u8, 114_u8, 0_u8, 119_u8, 0_u8,
            124_u8, 0_u8, 129_u8, 0_u8, 134_u8, 0_u8, 139_u8, 0_u8, 144_u8, 0_u8, 149_u8, 0_u8,
            154_u8, 0_u8, 159_u8, 0_u8, 164_u8, 0_u8, 169_u8, 0_u8, 174_u8, 0_u8, 178_u8, 0_u8,
            183_u8, 0_u8, 188_u8, 0_u8, 193_u8, 0_u8, 198_u8, 0_u8, 203_u8, 0_u8, 208_u8, 0_u8,
            213_u8, 0_u8, 219_u8, 0_u8, 224_u8, 0_u8, 229_u8, 0_u8, 235_u8, 0_u8, 240_u8, 0_u8,
            246_u8, 0_u8, 251_u8, 1_u8, 1_u8, 1_u8, 7_u8, 1_u8, 13_u8, 1_u8, 19_u8, 1_u8, 25_u8,
            1_u8, 31_u8, 1_u8, 37_u8, 1_u8, 43_u8, 1_u8, 50_u8, 1_u8, 56_u8, 1_u8, 62_u8, 1_u8,
            69_u8, 1_u8, 76_u8, 1_u8, 82_u8, 1_u8, 89_u8, 1_u8, 96_u8, 1_u8, 103_u8, 1_u8, 110_u8,
            1_u8, 117_u8, 1_u8, 124_u8, 1_u8, 131_u8, 1_u8, 139_u8, 1_u8, 146_u8, 1_u8, 154_u8,
            1_u8, 161_u8, 1_u8, 169_u8, 1_u8, 177_u8, 1_u8, 185_u8, 1_u8, 193_u8, 1_u8, 201_u8,
            1_u8, 209_u8, 1_u8, 217_u8, 1_u8, 225_u8, 1_u8, 233_u8, 1_u8, 242_u8, 1_u8, 250_u8,
            2_u8, 3_u8, 2_u8, 12_u8, 2_u8, 20_u8, 2_u8, 29_u8, 2_u8, 38_u8, 2_u8, 47_u8, 2_u8,
            56_u8, 2_u8, 65_u8, 2_u8, 75_u8, 2_u8, 84_u8, 2_u8, 93_u8, 2_u8, 103_u8, 2_u8, 113_u8,
            2_u8, 122_u8, 2_u8, 132_u8, 2_u8, 142_u8, 2_u8, 152_u8, 2_u8, 162_u8, 2_u8, 172_u8,
            2_u8, 182_u8, 2_u8, 193_u8, 2_u8, 203_u8, 2_u8, 213_u8, 2_u8, 224_u8, 2_u8, 235_u8,
            2_u8, 245_u8, 3_u8, 0_u8, 3_u8, 11_u8, 3_u8, 22_u8, 3_u8, 33_u8, 3_u8, 45_u8, 3_u8,
            56_u8, 3_u8, 67_u8, 3_u8, 79_u8, 3_u8, 90_u8, 3_u8, 102_u8, 3_u8, 114_u8, 3_u8, 126_u8,
            3_u8, 138_u8, 3_u8, 150_u8, 3_u8, 162_u8, 3_u8, 174_u8, 3_u8, 186_u8, 3_u8, 199_u8,
            3_u8, 211_u8, 3_u8, 224_u8, 3_u8, 236_u8, 3_u8, 249_u8, 4_u8, 6_u8, 4_u8, 19_u8, 4_u8,
            32_u8, 4_u8, 45_u8, 4_u8, 59_u8, 4_u8, 72_u8, 4_u8, 85_u8, 4_u8, 99_u8, 4_u8, 113_u8,
            4_u8, 126_u8, 4_u8, 140_u8, 4_u8, 154_u8, 4_u8, 168_u8, 4_u8, 182_u8, 4_u8, 196_u8,
            4_u8, 211_u8, 4_u8, 225_u8, 4_u8, 240_u8, 4_u8, 254_u8, 5_u8, 13_u8, 5_u8, 28_u8, 5_u8,
            43_u8, 5_u8, 58_u8, 5_u8, 73_u8, 5_u8, 88_u8, 5_u8, 103_u8, 5_u8, 119_u8, 5_u8, 134_u8,
            5_u8, 150_u8, 5_u8, 166_u8, 5_u8, 181_u8, 5_u8, 197_u8, 5_u8, 213_u8, 5_u8, 229_u8,
            5_u8, 246_u8, 6_u8, 6_u8, 6_u8, 22_u8, 6_u8, 39_u8, 6_u8, 55_u8, 6_u8, 72_u8, 6_u8,
            89_u8, 6_u8, 106_u8, 6_u8, 123_u8, 6_u8, 140_u8, 6_u8, 157_u8, 6_u8, 175_u8, 6_u8,
            192_u8, 6_u8, 209_u8, 6_u8, 227_u8, 6_u8, 245_u8, 7_u8, 7_u8, 7_u8, 25_u8, 7_u8, 43_u8,
            7_u8, 61_u8, 7_u8, 79_u8, 7_u8, 97_u8, 7_u8, 116_u8, 7_u8, 134_u8, 7_u8, 153_u8, 7_u8,
            172_u8, 7_u8, 191_u8, 7_u8, 210_u8, 7_u8, 229_u8, 7_u8, 248_u8, 8_u8, 11_u8, 8_u8,
            31_u8, 8_u8, 50_u8, 8_u8, 70_u8, 8_u8, 90_u8, 8_u8, 110_u8, 8_u8, 130_u8, 8_u8, 150_u8,
            8_u8, 170_u8, 8_u8, 190_u8, 8_u8, 210_u8, 8_u8, 231_u8, 8_u8, 251_u8, 9_u8, 16_u8,
            9_u8, 37_u8, 9_u8, 58_u8, 9_u8, 79_u8, 9_u8, 100_u8, 9_u8, 121_u8, 9_u8, 143_u8, 9_u8,
            164_u8, 9_u8, 186_u8, 9_u8, 207_u8, 9_u8, 229_u8, 9_u8, 251_u8, 10_u8, 17_u8, 10_u8,
            39_u8, 10_u8, 61_u8, 10_u8, 84_u8, 10_u8, 106_u8, 10_u8, 129_u8, 10_u8, 152_u8, 10_u8,
            174_u8, 10_u8, 197_u8, 10_u8, 220_u8, 10_u8, 243_u8, 11_u8, 11_u8, 11_u8, 34_u8, 11_u8,
            57_u8, 11_u8, 81_u8, 11_u8, 105_u8, 11_u8, 128_u8, 11_u8, 152_u8, 11_u8, 176_u8, 11_u8,
            200_u8, 11_u8, 225_u8, 11_u8, 249_u8, 12_u8, 18_u8, 12_u8, 42_u8, 12_u8, 67_u8, 12_u8,
            92_u8, 12_u8, 117_u8, 12_u8, 142_u8, 12_u8, 167_u8, 12_u8, 192_u8, 12_u8, 217_u8,
            12_u8, 243_u8, 13_u8, 13_u8, 13_u8, 38_u8, 13_u8, 64_u8, 13_u8, 90_u8, 13_u8, 116_u8,
            13_u8, 142_u8, 13_u8, 169_u8, 13_u8, 195_u8, 13_u8, 222_u8, 13_u8, 248_u8, 14_u8,
            19_u8, 14_u8, 46_u8, 14_u8, 73_u8, 14_u8, 100_u8, 14_u8, 127_u8, 14_u8, 155_u8, 14_u8,
            182_u8, 14_u8, 210_u8, 14_u8, 238_u8, 15_u8, 9_u8, 15_u8, 37_u8, 15_u8, 65_u8, 15_u8,
            94_u8, 15_u8, 122_u8, 15_u8, 150_u8, 15_u8, 179_u8, 15_u8, 207_u8, 15_u8, 236_u8,
            16_u8, 9_u8, 16_u8, 38_u8, 16_u8, 67_u8, 16_u8, 97_u8, 16_u8, 126_u8, 16_u8, 155_u8,
            16_u8, 185_u8, 16_u8, 215_u8, 16_u8, 245_u8, 17_u8, 19_u8, 17_u8, 49_u8, 17_u8, 79_u8,
            17_u8, 109_u8, 17_u8, 140_u8, 17_u8, 170_u8, 17_u8, 201_u8, 17_u8, 232_u8, 18_u8, 7_u8,
            18_u8, 38_u8, 18_u8, 69_u8, 18_u8, 100_u8, 18_u8, 132_u8, 18_u8, 163_u8, 18_u8, 195_u8,
            18_u8, 227_u8, 19_u8, 3_u8, 19_u8, 35_u8, 19_u8, 67_u8, 19_u8, 99_u8, 19_u8, 131_u8,
            19_u8, 164_u8, 19_u8, 197_u8, 19_u8, 229_u8, 20_u8, 6_u8, 20_u8, 39_u8, 20_u8, 73_u8,
            20_u8, 106_u8, 20_u8, 139_u8, 20_u8, 173_u8, 20_u8, 206_u8, 20_u8, 240_u8, 21_u8,
            18_u8, 21_u8, 52_u8, 21_u8, 86_u8, 21_u8, 120_u8, 21_u8, 155_u8, 21_u8, 189_u8, 21_u8,
            224_u8, 22_u8, 3_u8, 22_u8, 38_u8, 22_u8, 73_u8, 22_u8, 108_u8, 22_u8, 143_u8, 22_u8,
            178_u8, 22_u8, 214_u8, 22_u8, 250_u8, 23_u8, 29_u8, 23_u8, 65_u8, 23_u8, 101_u8, 23_u8,
            137_u8, 23_u8, 174_u8, 23_u8, 210_u8, 23_u8, 247_u8, 24_u8, 27_u8, 24_u8, 64_u8, 24_u8,
            101_u8, 24_u8, 138_u8, 24_u8, 175_u8, 24_u8, 213_u8, 24_u8, 250_u8, 25_u8, 32_u8,
            25_u8, 69_u8, 25_u8, 107_u8, 25_u8, 145_u8, 25_u8, 183_u8, 25_u8, 221_u8, 26_u8, 4_u8,
            26_u8, 42_u8, 26_u8, 81_u8, 26_u8, 119_u8, 26_u8, 158_u8, 26_u8, 197_u8, 26_u8, 236_u8,
            27_u8, 20_u8, 27_u8, 59_u8, 27_u8, 99_u8, 27_u8, 138_u8, 27_u8, 178_u8, 27_u8, 218_u8,
            28_u8, 2_u8, 28_u8, 42_u8, 28_u8, 82_u8, 28_u8, 123_u8, 28_u8, 163_u8, 28_u8, 204_u8,
            28_u8, 245_u8, 29_u8, 30_u8, 29_u8, 71_u8, 29_u8, 112_u8, 29_u8, 153_u8, 29_u8, 195_u8,
            29_u8, 236_u8, 30_u8, 22_u8, 30_u8, 64_u8, 30_u8, 106_u8, 30_u8, 148_u8, 30_u8, 190_u8,
            30_u8, 233_u8, 31_u8, 19_u8, 31_u8, 62_u8, 31_u8, 105_u8, 31_u8, 148_u8, 31_u8, 191_u8,
            31_u8, 234_u8, 32_u8, 21_u8, 32_u8, 65_u8, 32_u8, 108_u8, 32_u8, 152_u8, 32_u8, 196_u8,
            32_u8, 240_u8, 33_u8, 28_u8, 33_u8, 72_u8, 33_u8, 117_u8, 33_u8, 161_u8, 33_u8, 206_u8,
            33_u8, 251_u8, 34_u8, 39_u8, 34_u8, 85_u8, 34_u8, 130_u8, 34_u8, 175_u8, 34_u8, 221_u8,
            35_u8, 10_u8, 35_u8, 56_u8, 35_u8, 102_u8, 35_u8, 148_u8, 35_u8, 194_u8, 35_u8, 240_u8,
            36_u8, 31_u8, 36_u8, 77_u8, 36_u8, 124_u8, 36_u8, 171_u8, 36_u8, 218_u8, 37_u8, 9_u8,
            37_u8, 56_u8, 37_u8, 104_u8, 37_u8, 151_u8, 37_u8, 199_u8, 37_u8, 247_u8, 38_u8, 39_u8,
            38_u8, 87_u8, 38_u8, 135_u8, 38_u8, 183_u8, 38_u8, 232_u8, 39_u8, 24_u8, 39_u8, 73_u8,
            39_u8, 122_u8, 39_u8, 171_u8, 39_u8, 220_u8, 40_u8, 13_u8, 40_u8, 63_u8, 40_u8, 113_u8,
            40_u8, 162_u8, 40_u8, 212_u8, 41_u8, 6_u8, 41_u8, 56_u8, 41_u8, 107_u8, 41_u8, 157_u8,
            41_u8, 208_u8, 42_u8, 2_u8, 42_u8, 53_u8, 42_u8, 104_u8, 42_u8, 155_u8, 42_u8, 207_u8,
            43_u8, 2_u8, 43_u8, 54_u8, 43_u8, 105_u8, 43_u8, 157_u8, 43_u8, 209_u8, 44_u8, 5_u8,
            44_u8, 57_u8, 44_u8, 110_u8, 44_u8, 162_u8, 44_u8, 215_u8, 45_u8, 12_u8, 45_u8, 65_u8,
            45_u8, 118_u8, 45_u8, 171_u8, 45_u8, 225_u8, 46_u8, 22_u8, 46_u8, 76_u8, 46_u8, 130_u8,
            46_u8, 183_u8, 46_u8, 238_u8, 47_u8, 36_u8, 47_u8, 90_u8, 47_u8, 145_u8, 47_u8, 199_u8,
            47_u8, 254_u8, 48_u8, 53_u8, 48_u8, 108_u8, 48_u8, 164_u8, 48_u8, 219_u8, 49_u8, 18_u8,
            49_u8, 74_u8, 49_u8, 130_u8, 49_u8, 186_u8, 49_u8, 242_u8, 50_u8, 42_u8, 50_u8, 99_u8,
            50_u8, 155_u8, 50_u8, 212_u8, 51_u8, 13_u8, 51_u8, 70_u8, 51_u8, 127_u8, 51_u8, 184_u8,
            51_u8, 241_u8, 52_u8, 43_u8, 52_u8, 101_u8, 52_u8, 158_u8, 52_u8, 216_u8, 53_u8, 19_u8,
            53_u8, 77_u8, 53_u8, 135_u8, 53_u8, 194_u8, 53_u8, 253_u8, 54_u8, 55_u8, 54_u8, 114_u8,
            54_u8, 174_u8, 54_u8, 233_u8, 55_u8, 36_u8, 55_u8, 96_u8, 55_u8, 156_u8, 55_u8, 215_u8,
            56_u8, 20_u8, 56_u8, 80_u8, 56_u8, 140_u8, 56_u8, 200_u8, 57_u8, 5_u8, 57_u8, 66_u8,
            57_u8, 127_u8, 57_u8, 188_u8, 57_u8, 249_u8, 58_u8, 54_u8, 58_u8, 116_u8, 58_u8,
            178_u8, 58_u8, 239_u8, 59_u8, 45_u8, 59_u8, 107_u8, 59_u8, 170_u8, 59_u8, 232_u8,
            60_u8, 39_u8, 60_u8, 101_u8, 60_u8, 164_u8, 60_u8, 227_u8, 61_u8, 34_u8, 61_u8, 97_u8,
            61_u8, 161_u8, 61_u8, 224_u8, 62_u8, 32_u8, 62_u8, 96_u8, 62_u8, 160_u8, 62_u8, 224_u8,
            63_u8, 33_u8, 63_u8, 97_u8, 63_u8, 162_u8, 63_u8, 226_u8, 64_u8, 35_u8, 64_u8, 100_u8,
            64_u8, 166_u8, 64_u8, 231_u8, 65_u8, 41_u8, 65_u8, 106_u8, 65_u8, 172_u8, 65_u8,
            238_u8, 66_u8, 48_u8, 66_u8, 114_u8, 66_u8, 181_u8, 66_u8, 247_u8, 67_u8, 58_u8, 67_u8,
            125_u8, 67_u8, 192_u8, 68_u8, 3_u8, 68_u8, 71_u8, 68_u8, 138_u8, 68_u8, 206_u8, 69_u8,
            18_u8, 69_u8, 85_u8, 69_u8, 154_u8, 69_u8, 222_u8, 70_u8, 34_u8, 70_u8, 103_u8, 70_u8,
            171_u8, 70_u8, 240_u8, 71_u8, 53_u8, 71_u8, 123_u8, 71_u8, 192_u8, 72_u8, 5_u8, 72_u8,
            75_u8, 72_u8, 145_u8, 72_u8, 215_u8, 73_u8, 29_u8, 73_u8, 99_u8, 73_u8, 169_u8, 73_u8,
            240_u8, 74_u8, 55_u8, 74_u8, 125_u8, 74_u8, 196_u8, 75_u8, 12_u8, 75_u8, 83_u8, 75_u8,
            154_u8, 75_u8, 226_u8, 76_u8, 42_u8, 76_u8, 114_u8, 76_u8, 186_u8, 77_u8, 2_u8, 77_u8,
            74_u8, 77_u8, 147_u8, 77_u8, 220_u8, 78_u8, 37_u8, 78_u8, 110_u8, 78_u8, 183_u8, 79_u8,
            0_u8, 79_u8, 73_u8, 79_u8, 147_u8, 79_u8, 221_u8, 80_u8, 39_u8, 80_u8, 113_u8, 80_u8,
            187_u8, 81_u8, 6_u8, 81_u8, 80_u8, 81_u8, 155_u8, 81_u8, 230_u8, 82_u8, 49_u8, 82_u8,
            124_u8, 82_u8, 199_u8, 83_u8, 19_u8, 83_u8, 95_u8, 83_u8, 170_u8, 83_u8, 246_u8, 84_u8,
            66_u8, 84_u8, 143_u8, 84_u8, 219_u8, 85_u8, 40_u8, 85_u8, 117_u8, 85_u8, 194_u8, 86_u8,
            15_u8, 86_u8, 92_u8, 86_u8, 169_u8, 86_u8, 247_u8, 87_u8, 68_u8, 87_u8, 146_u8, 87_u8,
            224_u8, 88_u8, 47_u8, 88_u8, 125_u8, 88_u8, 203_u8, 89_u8, 26_u8, 89_u8, 105_u8, 89_u8,
            184_u8, 90_u8, 7_u8, 90_u8, 86_u8, 90_u8, 166_u8, 90_u8, 245_u8, 91_u8, 69_u8, 91_u8,
            149_u8, 91_u8, 229_u8, 92_u8, 53_u8, 92_u8, 134_u8, 92_u8, 214_u8, 93_u8, 39_u8, 93_u8,
            120_u8, 93_u8, 201_u8, 94_u8, 26_u8, 94_u8, 108_u8, 94_u8, 189_u8, 95_u8, 15_u8, 95_u8,
            97_u8, 95_u8, 179_u8, 96_u8, 5_u8, 96_u8, 87_u8, 96_u8, 170_u8, 96_u8, 252_u8, 97_u8,
            79_u8, 97_u8, 162_u8, 97_u8, 245_u8, 98_u8, 73_u8, 98_u8, 156_u8, 98_u8, 240_u8, 99_u8,
            67_u8, 99_u8, 151_u8, 99_u8, 235_u8, 100_u8, 64_u8, 100_u8, 148_u8, 100_u8, 233_u8,
            101_u8, 61_u8, 101_u8, 146_u8, 101_u8, 231_u8, 102_u8, 61_u8, 102_u8, 146_u8, 102_u8,
            232_u8, 103_u8, 61_u8, 103_u8, 147_u8, 103_u8, 233_u8, 104_u8, 63_u8, 104_u8, 150_u8,
            104_u8, 236_u8, 105_u8, 67_u8, 105_u8, 154_u8, 105_u8, 241_u8, 106_u8, 72_u8, 106_u8,
            159_u8, 106_u8, 247_u8, 107_u8, 79_u8, 107_u8, 167_u8, 107_u8, 255_u8, 108_u8, 87_u8,
            108_u8, 175_u8, 109_u8, 8_u8, 109_u8, 96_u8, 109_u8, 185_u8, 110_u8, 18_u8, 110_u8,
            107_u8, 110_u8, 196_u8, 111_u8, 30_u8, 111_u8, 120_u8, 111_u8, 209_u8, 112_u8, 43_u8,
            112_u8, 134_u8, 112_u8, 224_u8, 113_u8, 58_u8, 113_u8, 149_u8, 113_u8, 240_u8, 114_u8,
            75_u8, 114_u8, 166_u8, 115_u8, 1_u8, 115_u8, 93_u8, 115_u8, 184_u8, 116_u8, 20_u8,
            116_u8, 112_u8, 116_u8, 204_u8, 117_u8, 40_u8, 117_u8, 133_u8, 117_u8, 225_u8, 118_u8,
            62_u8, 118_u8, 155_u8, 118_u8, 248_u8, 119_u8, 86_u8, 119_u8, 179_u8, 120_u8, 17_u8,
            120_u8, 110_u8, 120_u8, 204_u8, 121_u8, 42_u8, 121_u8, 137_u8, 121_u8, 231_u8, 122_u8,
            70_u8, 122_u8, 165_u8, 123_u8, 4_u8, 123_u8, 99_u8, 123_u8, 194_u8, 124_u8, 33_u8,
            124_u8, 129_u8, 124_u8, 225_u8, 125_u8, 65_u8, 125_u8, 161_u8, 126_u8, 1_u8, 126_u8,
            98_u8, 126_u8, 194_u8, 127_u8, 35_u8, 127_u8, 132_u8, 127_u8, 229_u8, 128_u8, 71_u8,
            128_u8, 168_u8, 129_u8, 10_u8, 129_u8, 107_u8, 129_u8, 205_u8, 130_u8, 48_u8, 130_u8,
            146_u8, 130_u8, 244_u8, 131_u8, 87_u8, 131_u8, 186_u8, 132_u8, 29_u8, 132_u8, 128_u8,
            132_u8, 227_u8, 133_u8, 71_u8, 133_u8, 171_u8, 134_u8, 14_u8, 134_u8, 114_u8, 134_u8,
            215_u8, 135_u8, 59_u8, 135_u8, 159_u8, 136_u8, 4_u8, 136_u8, 105_u8, 136_u8, 206_u8,
            137_u8, 51_u8, 137_u8, 153_u8, 137_u8, 254_u8, 138_u8, 100_u8, 138_u8, 202_u8, 139_u8,
            48_u8, 139_u8, 150_u8, 139_u8, 252_u8, 140_u8, 99_u8, 140_u8, 202_u8, 141_u8, 49_u8,
            141_u8, 152_u8, 141_u8, 255_u8, 142_u8, 102_u8, 142_u8, 206_u8, 143_u8, 54_u8, 143_u8,
            158_u8, 144_u8, 6_u8, 144_u8, 110_u8, 144_u8, 214_u8, 145_u8, 63_u8, 145_u8, 168_u8,
            146_u8, 17_u8, 146_u8, 122_u8, 146_u8, 227_u8, 147_u8, 77_u8, 147_u8, 182_u8, 148_u8,
            32_u8, 148_u8, 138_u8, 148_u8, 244_u8, 149_u8, 95_u8, 149_u8, 201_u8, 150_u8, 52_u8,
            150_u8, 159_u8, 151_u8, 10_u8, 151_u8, 117_u8, 151_u8, 224_u8, 152_u8, 76_u8, 152_u8,
            184_u8, 153_u8, 36_u8, 153_u8, 144_u8, 153_u8, 252_u8, 154_u8, 104_u8, 154_u8, 213_u8,
            155_u8, 66_u8, 155_u8, 175_u8, 156_u8, 28_u8, 156_u8, 137_u8, 156_u8, 247_u8, 157_u8,
            100_u8, 157_u8, 210_u8, 158_u8, 64_u8, 158_u8, 174_u8, 159_u8, 29_u8, 159_u8, 139_u8,
            159_u8, 250_u8, 160_u8, 105_u8, 160_u8, 216_u8, 161_u8, 71_u8, 161_u8, 182_u8, 162_u8,
            38_u8, 162_u8, 150_u8, 163_u8, 6_u8, 163_u8, 118_u8, 163_u8, 230_u8, 164_u8, 86_u8,
            164_u8, 199_u8, 165_u8, 56_u8, 165_u8, 169_u8, 166_u8, 26_u8, 166_u8, 139_u8, 166_u8,
            253_u8, 167_u8, 110_u8, 167_u8, 224_u8, 168_u8, 82_u8, 168_u8, 196_u8, 169_u8, 55_u8,
            169_u8, 169_u8, 170_u8, 28_u8, 170_u8, 143_u8, 171_u8, 2_u8, 171_u8, 117_u8, 171_u8,
            233_u8, 172_u8, 92_u8, 172_u8, 208_u8, 173_u8, 68_u8, 173_u8, 184_u8, 174_u8, 45_u8,
            174_u8, 161_u8, 175_u8, 22_u8, 175_u8, 139_u8, 176_u8, 0_u8, 176_u8, 117_u8, 176_u8,
            234_u8, 177_u8, 96_u8, 177_u8, 214_u8, 178_u8, 75_u8, 178_u8, 194_u8, 179_u8, 56_u8,
            179_u8, 174_u8, 180_u8, 37_u8, 180_u8, 156_u8, 181_u8, 19_u8, 181_u8, 138_u8, 182_u8,
            1_u8, 182_u8, 121_u8, 182_u8, 240_u8, 183_u8, 104_u8, 183_u8, 224_u8, 184_u8, 89_u8,
            184_u8, 209_u8, 185_u8, 74_u8, 185_u8, 194_u8, 186_u8, 59_u8, 186_u8, 181_u8, 187_u8,
            46_u8, 187_u8, 167_u8, 188_u8, 33_u8, 188_u8, 155_u8, 189_u8, 21_u8, 189_u8, 143_u8,
            190_u8, 10_u8, 190_u8, 132_u8, 190_u8, 255_u8, 191_u8, 122_u8, 191_u8, 245_u8, 192_u8,
            112_u8, 192_u8, 236_u8, 193_u8, 103_u8, 193_u8, 227_u8, 194_u8, 95_u8, 194_u8, 219_u8,
            195_u8, 88_u8, 195_u8, 212_u8, 196_u8, 81_u8, 196_u8, 206_u8, 197_u8, 75_u8, 197_u8,
            200_u8, 198_u8, 70_u8, 198_u8, 195_u8, 199_u8, 65_u8, 199_u8, 191_u8, 200_u8, 61_u8,
            200_u8, 188_u8, 201_u8, 58_u8, 201_u8, 185_u8, 202_u8, 56_u8, 202_u8, 183_u8, 203_u8,
            54_u8, 203_u8, 182_u8, 204_u8, 53_u8, 204_u8, 181_u8, 205_u8, 53_u8, 205_u8, 181_u8,
            206_u8, 54_u8, 206_u8, 182_u8, 207_u8, 55_u8, 207_u8, 184_u8, 208_u8, 57_u8, 208_u8,
            186_u8, 209_u8, 60_u8, 209_u8, 190_u8, 210_u8, 63_u8, 210_u8, 193_u8, 211_u8, 68_u8,
            211_u8, 198_u8, 212_u8, 73_u8, 212_u8, 203_u8, 213_u8, 78_u8, 213_u8, 209_u8, 214_u8,
            85_u8, 214_u8, 216_u8, 215_u8, 92_u8, 215_u8, 224_u8, 216_u8, 100_u8, 216_u8, 232_u8,
            217_u8, 108_u8, 217_u8, 241_u8, 218_u8, 118_u8, 218_u8, 251_u8, 219_u8, 128_u8, 220_u8,
            5_u8, 220_u8, 138_u8, 221_u8, 16_u8, 221_u8, 150_u8, 222_u8, 28_u8, 222_u8, 162_u8,
            223_u8, 41_u8, 223_u8, 175_u8, 224_u8, 54_u8, 224_u8, 189_u8, 225_u8, 68_u8, 225_u8,
            204_u8, 226_u8, 83_u8, 226_u8, 219_u8, 227_u8, 99_u8, 227_u8, 235_u8, 228_u8, 115_u8,
            228_u8, 252_u8, 229_u8, 132_u8, 230_u8, 13_u8, 230_u8, 150_u8, 231_u8, 31_u8, 231_u8,
            169_u8, 232_u8, 50_u8, 232_u8, 188_u8, 233_u8, 70_u8, 233_u8, 208_u8, 234_u8, 91_u8,
            234_u8, 229_u8, 235_u8, 112_u8, 235_u8, 251_u8, 236_u8, 134_u8, 237_u8, 17_u8, 237_u8,
            156_u8, 238_u8, 40_u8, 238_u8, 180_u8, 239_u8, 64_u8, 239_u8, 204_u8, 240_u8, 88_u8,
            240_u8, 229_u8, 241_u8, 114_u8, 241_u8, 255_u8, 242_u8, 140_u8, 243_u8, 25_u8, 243_u8,
            167_u8, 244_u8, 52_u8, 244_u8, 194_u8, 245_u8, 80_u8, 245_u8, 222_u8, 246_u8, 109_u8,
            246_u8, 251_u8, 247_u8, 138_u8, 248_u8, 25_u8, 248_u8, 168_u8, 249_u8, 56_u8, 249_u8,
            199_u8, 250_u8, 87_u8, 250_u8, 231_u8, 251_u8, 119_u8, 252_u8, 7_u8, 252_u8, 152_u8,
            253_u8, 41_u8, 253_u8, 186_u8, 254_u8, 75_u8, 254_u8, 220_u8, 255_u8, 109_u8, 255_u8,
            255_u8,
        ]
    });
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGComponentScanInfo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGComponentScanInfo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_JPEGComponentScanInfo {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGQuantTable {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGHuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGComponent {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGScanInfo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGQuantTable {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGHuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGComponent {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        brunsli_JPEGComponent::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGScanInfo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        brunsli_JPEGScanInfo::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn BrunsliUnalignedRead16_66(mut p: *const ::libc::c_void) -> u16 {
    let mut t: u16 = 0_u16;
    {
        let mut __tmp_0 = { ((&mut t as *mut u16) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u16>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_0), (::std::mem::size_of::<u16>()))
        }
        (__tmp_0)
    };
    return t;
}
pub unsafe fn BrunsliUnalignedWrite16_67(mut p: *mut ::libc::c_void, mut v: u16) {
    {
        let mut __tmp_1 = { ((&mut v as *mut u16) as *const ::libc::c_void) };
        if (::std::mem::size_of::<u16>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (p), (::std::mem::size_of::<u16>()))
        }
        (p)
    };
}
pub unsafe fn BrunsliUnalignedRead32_68(mut p: *const ::libc::c_void) -> u32 {
    let mut t: u32 = 0_u32;
    {
        let mut __tmp_2 = { ((&mut t as *mut u32) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_2), (::std::mem::size_of::<u32>()))
        }
        (__tmp_2)
    };
    return t;
}
pub unsafe fn BrunsliUnalignedRead64_69(mut p: *const ::libc::c_void) -> u64 {
    let mut t: u64 = 0_u64;
    {
        let mut __tmp_3 = { ((&mut t as *mut u64) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_3), (::std::mem::size_of::<u64>()))
        }
        (__tmp_3)
    };
    return t;
}
pub unsafe fn BrunsliUnalignedWrite64_70(mut p: *mut ::libc::c_void, mut v: u64) {
    {
        let mut __tmp_4 = { ((&mut v as *mut u64) as *const ::libc::c_void) };
        if (::std::mem::size_of::<u64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_4), (p), (::std::mem::size_of::<u64>()))
        }
        (p)
    };
}
pub unsafe fn Append_71(mut dst: *mut CxxVector<u8>, mut begin: *const u8, mut end: *const u8) {
    {
        temporary!(__tmp_5: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *const u8 = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (dst).bind_lvalue(),
            (temporary!(
                __tmp_5,
                Constructor::construct(
                    (&raw mut __tmp_5),
                    ((&mut (CxxVector::end((dst).bind_lvalue()))).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_6 = begin)).bind_parameter_object(),
            (temporary!(__tmp_7 = end)).bind_parameter_object(),
        )
    };
}
pub unsafe fn Append_72(mut dst: *mut CxxVector<u8>, mut begin: *const u8, mut length: usize) {
    ({
        let _begin: *const u8 = begin;
        let _end: *const u8 = begin.offset((length) as isize);
        Append_71(dst, _begin, _end)
    });
}
pub unsafe fn Append_73(mut dst: *mut CxxVector<u8>, src: LvalueRef<Const<CxxVector<u8>>>) {
    let src = (src.as_ptr() as *const CxxVector<u8>);
    ({
        let _begin: *const u8 = CxxVector::data_const((src).bind_lvalue_const());
        let _length: usize = CxxVector::size((src).bind_lvalue_const());
        Append_72(dst, _begin, _length)
    });
}
pub unsafe fn Log2FloorNonZero_74(mut n: u32) -> i32 {
    return ((31) ^ ((n).leading_zeros() as i32));
}
pub unsafe fn BrunsliSuppressUnusedFunctions_75() {}
pub static mut kNormalizeThreshold_76: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 254_u8 });
pub static mut kDivLut17_77: std::cell::LazyCell<[u16; 255]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u16, 0_u16, 0_u16, 43690_u16, 32768_u16, 26214_u16, 21845_u16, 18724_u16, 16384_u16,
            14563_u16, 13107_u16, 11915_u16, 10922_u16, 10082_u16, 9362_u16, 8738_u16, 8192_u16,
            7710_u16, 7281_u16, 6898_u16, 6553_u16, 6241_u16, 5957_u16, 5698_u16, 5461_u16,
            5242_u16, 5041_u16, 4854_u16, 4681_u16, 4519_u16, 4369_u16, 4228_u16, 4096_u16,
            3971_u16, 3855_u16, 3744_u16, 3640_u16, 3542_u16, 3449_u16, 3360_u16, 3276_u16,
            3196_u16, 3120_u16, 3048_u16, 2978_u16, 2912_u16, 2849_u16, 2788_u16, 2730_u16,
            2674_u16, 2621_u16, 2570_u16, 2520_u16, 2473_u16, 2427_u16, 2383_u16, 2340_u16,
            2299_u16, 2259_u16, 2221_u16, 2184_u16, 2148_u16, 2114_u16, 2080_u16, 2048_u16,
            2016_u16, 1985_u16, 1956_u16, 1927_u16, 1899_u16, 1872_u16, 1846_u16, 1820_u16,
            1795_u16, 1771_u16, 1747_u16, 1724_u16, 1702_u16, 1680_u16, 1659_u16, 1638_u16,
            1618_u16, 1598_u16, 1579_u16, 1560_u16, 1542_u16, 1524_u16, 1506_u16, 1489_u16,
            1472_u16, 1456_u16, 1440_u16, 1424_u16, 1409_u16, 1394_u16, 1379_u16, 1365_u16,
            1351_u16, 1337_u16, 1323_u16, 1310_u16, 1297_u16, 1285_u16, 1272_u16, 1260_u16,
            1248_u16, 1236_u16, 1224_u16, 1213_u16, 1202_u16, 1191_u16, 1180_u16, 1170_u16,
            1159_u16, 1149_u16, 1139_u16, 1129_u16, 1120_u16, 1110_u16, 1101_u16, 1092_u16,
            1083_u16, 1074_u16, 1065_u16, 1057_u16, 1048_u16, 1040_u16, 1032_u16, 1024_u16,
            1016_u16, 1008_u16, 1000_u16, 992_u16, 985_u16, 978_u16, 970_u16, 963_u16, 956_u16,
            949_u16, 942_u16, 936_u16, 929_u16, 923_u16, 916_u16, 910_u16, 903_u16, 897_u16,
            891_u16, 885_u16, 879_u16, 873_u16, 868_u16, 862_u16, 856_u16, 851_u16, 845_u16,
            840_u16, 834_u16, 829_u16, 824_u16, 819_u16, 814_u16, 809_u16, 804_u16, 799_u16,
            794_u16, 789_u16, 784_u16, 780_u16, 775_u16, 771_u16, 766_u16, 762_u16, 757_u16,
            753_u16, 748_u16, 744_u16, 740_u16, 736_u16, 732_u16, 728_u16, 724_u16, 720_u16,
            716_u16, 712_u16, 708_u16, 704_u16, 700_u16, 697_u16, 693_u16, 689_u16, 686_u16,
            682_u16, 679_u16, 675_u16, 672_u16, 668_u16, 665_u16, 661_u16, 658_u16, 655_u16,
            652_u16, 648_u16, 645_u16, 642_u16, 639_u16, 636_u16, 633_u16, 630_u16, 627_u16,
            624_u16, 621_u16, 618_u16, 615_u16, 612_u16, 609_u16, 606_u16, 604_u16, 601_u16,
            598_u16, 595_u16, 593_u16, 590_u16, 587_u16, 585_u16, 582_u16, 579_u16, 577_u16,
            574_u16, 572_u16, 569_u16, 567_u16, 564_u16, 562_u16, 560_u16, 557_u16, 555_u16,
            553_u16, 550_u16, 548_u16, 546_u16, 543_u16, 541_u16, 539_u16, 537_u16, 534_u16,
            532_u16, 530_u16, 528_u16, 526_u16, 524_u16, 522_u16, 520_u16, 518_u16, 516_u16,
        ]
    });
pub unsafe fn FastDivide_78(mut numerator: u32, mut denominator: u8) -> u8 {
    let mut result: u32 = (((numerator).wrapping_mul(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDivLut17_77))[(denominator) as usize]
            as u32),
    )) >> (17));
    if !((result) < (256_u32)) {
        BrunsliDumpAndAbort_79(c"context.cc".as_ptr(), 55, c"FastDivide".as_ptr());
        'loop_: while true {}
    };
    return (result as u8);
}
pub static mut kInitProb_80: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 134_u8 });
pub static mut kInitProbCount_81: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 3_u8 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct brunsli_Prob {
    prob8: u8,
    total: u8,
    count: u16,
}
impl brunsli_Prob {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn Init(this: LvalueRef<Self>, mut probability: u8) {
        let this = (this.as_ptr() as *mut brunsli_Prob);
        (*this).prob8 = probability;
        (*this).total = (*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProbCount_81));
        (*this).count = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProbCount_81))
            as i32)
            * (probability as i32)) as u16);
    }
    pub unsafe fn Add(this: LvalueRef<Self>, mut val: i32) {
        let this = (this.as_ptr() as *mut brunsli_Prob);
        (*this).total.prefix_inc();
        if ((val) == (0)) {
            (*this).count = (((*this).count as i32) + 256) as u16;
        } else {
            (*this).count.prefix_inc();
        }
        (*this).prob8 = ({
            let _numerator: u32 = ((*this).count as u32);
            let _denominator: u8 = (*this).total;
            FastDivide_78(_numerator, _denominator)
        });
        if (((*this).total as i32)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNormalizeThreshold_76)) as i32))
        {
            (*this).count = (((*this).count as i32) >> 1) as u16;
            (*this).total =
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kNormalizeThreshold_76)) as i32)
                    >> (1)) as u8);
        }
    }
    pub unsafe fn get_proba(this: LvalueRef<Const<Self>>) -> u8 {
        let this = (this.as_ptr() as *const brunsli_Prob);
        return (*this).prob8;
    }
}
impl Destructible for brunsli_Prob {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_Prob);
    }
}
impl Default for brunsli_Prob {
    fn default() -> Self {
        unsafe {
            brunsli_Prob {
                prob8: (*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProb_80)),
                total: (*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProbCount_81)),
                count: ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProb_80)) as i32)
                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut kInitProbCount_81)) as i32))
                    as u16),
            }
        }
    }
}
pub static mut kMaxAverageContext_82: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 8_usize });
pub static mut kNumAvrgContexts_83: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82))
            .wrapping_add(1_usize)
    });
pub static mut kNumNonZeroBits_84: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 6_usize });
pub static mut kNumNonZeroTreeSize_85: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        (((((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroBits_84)))
            as u32)
            .wrapping_sub((1_u32 as u32))) as usize)
    });
pub static mut kNumNonZeroQuant_86: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 2_usize });
pub static mut kNumNonZeroContextMax_87: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroTreeSize_85))
            .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroQuant_86)))
    });
pub static mut kNumNonZeroContextCount_88: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroContextMax_87))
            .wrapping_add(1_usize)
    });
pub static mut kNonzeroBuckets_89: std::cell::LazyCell<[u8; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8,
            7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8,
            8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8,
            9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
            10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
        ]
    });
pub static mut kNumNonzeroBuckets_90: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 11_u8 });
pub static mut kNumSchemes_91: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 7 });
pub static mut kFreqContext_92: std::cell::LazyCell<[[u8; 64]; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [0_u8; 64],
            [
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8,
            ],
            [
                0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8,
                2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 1_u8, 1_u8, 1_u8,
            ],
            [
                0_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8,
                4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8,
                6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
                7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
                7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 2_u8, 2_u8, 2_u8,
            ],
            [
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 4_u8, 5_u8, 5_u8, 6_u8, 6_u8, 7_u8, 7_u8, 8_u8, 8_u8,
                8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8,
                11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
                13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8,
                15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
                15_u8, 15_u8,
            ],
            [
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
                13_u8, 14_u8, 15_u8, 16_u8, 16_u8, 17_u8, 17_u8, 18_u8, 18_u8, 19_u8, 19_u8, 20_u8,
                20_u8, 21_u8, 21_u8, 22_u8, 22_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8, 25_u8,
                25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8,
                28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8,
                31_u8, 31_u8, 31_u8,
            ],
            [
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
                13_u8, 14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
                25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
                37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
                49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
                61_u8, 62_u8, 63_u8,
            ],
        ]
    });
pub static mut kNumNonzeroContext_93: std::cell::LazyCell<[[u16; 64]; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                0_u16, 1_u16, 1_u16, 2_u16, 2_u16, 2_u16, 3_u16, 3_u16, 3_u16, 3_u16, 4_u16, 4_u16,
                4_u16, 4_u16, 4_u16, 4_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16,
                6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16,
                6_u16, 6_u16, 6_u16, 6_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16,
                7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16,
                7_u16, 7_u16, 7_u16, 7_u16,
            ],
            [
                0_u16, 2_u16, 2_u16, 4_u16, 4_u16, 4_u16, 6_u16, 6_u16, 6_u16, 6_u16, 8_u16, 8_u16,
                8_u16, 8_u16, 8_u16, 8_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16,
                10_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16,
                12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 14_u16, 14_u16, 14_u16,
                14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16,
                14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16,
                14_u16,
            ],
            [
                0_u16, 4_u16, 4_u16, 8_u16, 8_u16, 8_u16, 12_u16, 12_u16, 12_u16, 12_u16, 16_u16,
                16_u16, 16_u16, 16_u16, 16_u16, 16_u16, 20_u16, 20_u16, 20_u16, 20_u16, 20_u16,
                20_u16, 20_u16, 20_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16,
                24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 28_u16,
                28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16,
                28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16,
                28_u16, 28_u16, 28_u16,
            ],
            [
                0_u16, 8_u16, 8_u16, 16_u16, 16_u16, 16_u16, 24_u16, 24_u16, 24_u16, 24_u16,
                32_u16, 32_u16, 32_u16, 32_u16, 32_u16, 32_u16, 40_u16, 40_u16, 40_u16, 40_u16,
                40_u16, 40_u16, 40_u16, 40_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16,
                55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16,
                55_u16, 55_u16, 55_u16, 55_u16,
            ],
            [
                0_u16, 16_u16, 16_u16, 32_u16, 32_u16, 32_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                64_u16, 64_u16, 64_u16, 64_u16, 64_u16, 64_u16, 80_u16, 80_u16, 80_u16, 80_u16,
                80_u16, 80_u16, 80_u16, 80_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16,
                95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
            ],
            [
                0_u16, 32_u16, 32_u16, 64_u16, 64_u16, 64_u16, 96_u16, 96_u16, 96_u16, 96_u16,
                127_u16, 127_u16, 127_u16, 127_u16, 127_u16, 127_u16, 157_u16, 157_u16, 157_u16,
                157_u16, 157_u16, 157_u16, 157_u16, 157_u16, 185_u16, 185_u16, 185_u16, 185_u16,
                185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16,
                185_u16, 185_u16, 185_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
                211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
                211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
            ],
            [
                0_u16, 64_u16, 64_u16, 127_u16, 127_u16, 127_u16, 188_u16, 188_u16, 188_u16,
                188_u16, 246_u16, 246_u16, 246_u16, 246_u16, 246_u16, 246_u16, 300_u16, 300_u16,
                300_u16, 300_u16, 300_u16, 300_u16, 300_u16, 300_u16, 348_u16, 348_u16, 348_u16,
                348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16,
                348_u16, 348_u16, 348_u16, 348_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16,
            ],
        ]
    });
pub static mut kNumNonzeroContextSkip_94: std::cell::LazyCell<[u16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [8_u16, 15_u16, 31_u16, 61_u16, 120_u16, 231_u16, 412_u16]
    });
pub static mut kContextAlgorithm_95: std::cell::LazyCell<[u8; 128]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 2_u8, 3_u8, 1_u8, 1_u8, 1_u8, 0_u8,
            0_u8, 0_u8, 2_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 2_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8,
        ]
    });
pub unsafe fn ZeroDensityContext_96(
    mut nonzeros_left: usize,
    mut k: usize,
    mut bits: usize,
) -> u16 {
    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroContext_93))[(bits)]
        [(nonzeros_left)] as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFreqContext_92))[(bits)][(k)] as i32))
        as u16);
}
pub unsafe fn WeightedAverageContextDC_97(mut vals: *const i32, mut x: i32) -> i32 {
    let mut sum: i32 = (((((1) + (*vals.offset(((x) - (2)) as isize)))
        + (*vals.offset(((x) - (1)) as isize)))
        + (*vals.offset((x) as isize)))
        + (*vals.offset(((x) + (1)) as isize)));
    if (((sum) >> (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82))) != (0)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)) as i32);
    }
    return Log2FloorNonZero_74((sum as u32));
}
pub unsafe fn WeightedAverageContext_98(mut vals: *const i32, mut prev_row_delta: i32) -> i32 {
    let mut sum: i32 = ((((((4) + (*vals.offset((0) as isize)))
        + (((*vals.offset(
            (-(*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) as isize,
        )) + (*vals.offset((prev_row_delta) as isize)))
            * (2)))
        + (*vals.offset(
            ((-2_i32) * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) as isize,
        )))
        + (*vals.offset(
            ((prev_row_delta) - (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                as isize,
        )))
        + (*vals.offset(
            ((prev_row_delta) + (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                as isize,
        )));
    if (((sum)
        >> ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82))
            .wrapping_add(2_usize)))
        != (0))
    {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)) as i32);
    }
    return ((Log2FloorNonZero_74((sum as u32))) - (2));
}
pub static mut kACPredictPrecisionBits_99: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 13 });
pub static mut kACPredictPrecision_100: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        ((1) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kACPredictPrecisionBits_99)))
    });
pub unsafe fn ACPredictContext_101(mut p: i64, mut avg_ctx: *mut usize, mut sgn: *mut usize) {
    let mut multiplier: i32 = 0_i32;
    if ((p) >= (0_i64)) {
        multiplier = 1;
    } else {
        multiplier = -1_i32;
        p = -p;
    }
    let mut ctx: usize = 0_usize;
    if ((p)
        >= (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)))
            as i64))
    {
        ctx = (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82));
    } else {
        ctx =
            (Log2FloorNonZero_74(((2_u32).wrapping_mul((p as u32))).wrapping_add(1_u32)) as usize);
    }
    (*avg_ctx) = ctx;
    (*sgn) = (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82))
        .wrapping_add((multiplier as usize).wrapping_mul(ctx));
}
pub unsafe fn ACPredictContextCol_102(
    mut prev: *const i16,
    mut cur: *const i16,
    mut mult: *const i32,
    mut avg_ctx: *mut usize,
    mut sgn: *mut usize,
) {
    let mut terms: [i16; 8] = [0_i16; 8];
    terms[(0) as usize] = 0_i16;
    terms[(1) as usize] =
        ((((*cur.offset((1) as isize)) as i32) + ((*prev.offset((1) as isize)) as i32)) as i16);
    terms[(2) as usize] =
        ((((*cur.offset((2) as isize)) as i32) - ((*prev.offset((2) as isize)) as i32)) as i16);
    terms[(3) as usize] =
        ((((*cur.offset((3) as isize)) as i32) + ((*prev.offset((3) as isize)) as i32)) as i16);
    terms[(4) as usize] =
        ((((*cur.offset((4) as isize)) as i32) - ((*prev.offset((4) as isize)) as i32)) as i16);
    terms[(5) as usize] =
        ((((*cur.offset((5) as isize)) as i32) + ((*prev.offset((5) as isize)) as i32)) as i16);
    terms[(6) as usize] =
        ((((*cur.offset((6) as isize)) as i32) - ((*prev.offset((6) as isize)) as i32)) as i16);
    terms[(7) as usize] =
        ((((*cur.offset((7) as isize)) as i32) + ((*prev.offset((7) as isize)) as i32)) as i16);
    let mut delta: i64 = (((((((((terms[(0) as usize] as i64)
        * ((*mult.offset((0) as isize)) as i64))
        + ((terms[(1) as usize] as i64) * ((*mult.offset((1) as isize)) as i64)))
        + ((terms[(2) as usize] as i64) * ((*mult.offset((2) as isize)) as i64)))
        + ((terms[(3) as usize] as i64) * ((*mult.offset((3) as isize)) as i64)))
        + ((terms[(4) as usize] as i64) * ((*mult.offset((4) as isize)) as i64)))
        + ((terms[(5) as usize] as i64) * ((*mult.offset((5) as isize)) as i64)))
        + ((terms[(6) as usize] as i64) * ((*mult.offset((6) as isize)) as i64)))
        + ((terms[(7) as usize] as i64) * ((*mult.offset((7) as isize)) as i64)));
    ACPredictContext_101(
        (((*prev.offset((0) as isize)) as i64)
            - ((delta)
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut kACPredictPrecision_100))
                    as i64))),
        avg_ctx,
        sgn,
    );
}
pub unsafe fn ACPredictContextRow_103(
    mut prev: *const i16,
    mut cur: *const i16,
    mut mult: *const i32,
    mut avg_ctx: *mut usize,
    mut sgn: *mut usize,
) {
    let mut terms: [i16; 8] = [0_i16; 8];
    terms[(0) as usize] = 0_i16;
    terms[(1) as usize] =
        ((((*cur.offset((8) as isize)) as i32) + ((*prev.offset((8) as isize)) as i32)) as i16);
    terms[(2) as usize] =
        ((((*cur.offset((16) as isize)) as i32) - ((*prev.offset((16) as isize)) as i32)) as i16);
    terms[(3) as usize] =
        ((((*cur.offset((24) as isize)) as i32) + ((*prev.offset((24) as isize)) as i32)) as i16);
    terms[(4) as usize] =
        ((((*cur.offset((32) as isize)) as i32) - ((*prev.offset((32) as isize)) as i32)) as i16);
    terms[(5) as usize] =
        ((((*cur.offset((40) as isize)) as i32) + ((*prev.offset((40) as isize)) as i32)) as i16);
    terms[(6) as usize] =
        ((((*cur.offset((48) as isize)) as i32) - ((*prev.offset((48) as isize)) as i32)) as i16);
    terms[(7) as usize] =
        ((((*cur.offset((56) as isize)) as i32) + ((*prev.offset((56) as isize)) as i32)) as i16);
    let mut delta: i64 = (((((((((terms[(0) as usize] as i64)
        * ((*mult.offset((0) as isize)) as i64))
        + ((terms[(1) as usize] as i64) * ((*mult.offset((1) as isize)) as i64)))
        + ((terms[(2) as usize] as i64) * ((*mult.offset((2) as isize)) as i64)))
        + ((terms[(3) as usize] as i64) * ((*mult.offset((3) as isize)) as i64)))
        + ((terms[(4) as usize] as i64) * ((*mult.offset((4) as isize)) as i64)))
        + ((terms[(5) as usize] as i64) * ((*mult.offset((5) as isize)) as i64)))
        + ((terms[(6) as usize] as i64) * ((*mult.offset((6) as isize)) as i64)))
        + ((terms[(7) as usize] as i64) * ((*mult.offset((7) as isize)) as i64)));
    ACPredictContext_101(
        (((*prev.offset((0) as isize)) as i64)
            - ((delta)
                / ((*std::cell::LazyCell::force_mut(&mut *&raw mut kACPredictPrecision_100))
                    as i64))),
        avg_ctx,
        sgn,
    );
}
pub unsafe fn NumNonzerosContext_104(mut prev: *const u8, mut x: i32, mut y: i32) -> u8 {
    let mut prediction: usize = 0_usize;
    if ((y) == (0)) {
        if ((x) == (0)) {
            prediction = 0_usize;
        } else {
            prediction = ((*prev.offset(((x) - (1)) as isize)) as usize);
        }
    } else if ((x) == (0)) {
        prediction = ((*prev.offset((x) as isize)) as usize);
    } else {
        prediction = ((((((*prev.offset(((x) - (1)) as isize)) as i32)
            + ((*prev.offset((x) as isize)) as i32))
            + (1))
            / (2)) as usize);
    }
    if !((prediction) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroTreeSize_85))) {
        BrunsliDumpAndAbort_79(c"context.cc".as_ptr(), 305, c"NumNonzerosContext".as_ptr());
        'loop_: while true {}
    };
    return (((prediction)
        .wrapping_div((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroQuant_86))))
        as u8);
}
pub static mut kNumIsEmptyBlockContexts_105: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 3 });
pub unsafe fn IsEmptyBlockContext_106(mut prev: *const i32, mut x: i32) -> i32 {
    return ((*prev.offset(((x) - (1)) as isize)) + (*prev.offset((x) as isize)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_ComponentStateDC {
    pub width: i32,
    pub is_zero_prob: brunsli_Prob,
    pub is_empty_block_prob: CxxVector<brunsli_Prob>,
    pub sign_prob: CxxVector<brunsli_Prob>,
    pub first_extra_bit_prob: CxxVector<brunsli_Prob>,
    pub prev_is_nonempty: CxxVector<i32>,
    pub prev_abs_coeff: CxxVector<i32>,
    pub prev_sign: CxxVector<i32>,
}
impl brunsli_ComponentStateDC {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).width).write(0);
        (&raw mut (*this).is_zero_prob).write(<brunsli_Prob>::default());
        Constructor::construct(
            (&raw mut (*this).is_empty_block_prob),
            (
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumIsEmptyBlockContexts_105))
                    as usize),
            ),
        );
        Constructor::construct((&raw mut (*this).sign_prob), ((9_usize),));
        Constructor::construct((&raw mut (*this).first_extra_bit_prob), ((10_usize),));
        Constructor::construct((&raw mut (*this).prev_is_nonempty), ());
        Constructor::construct((&raw mut (*this).prev_abs_coeff), ());
        Constructor::construct((&raw mut (*this).prev_sign), ());
        brunsli_ComponentStateDC::InitAll(LvalueRef::bind(this));
    }
    pub unsafe fn SetWidth(this: LvalueRef<Self>, mut w: i32) {
        let this = (this.as_ptr() as *mut brunsli_ComponentStateDC);
        (*this).width = w;
        CxxVector::resize_value(
            (&mut (*this).prev_is_nonempty).bind_lvalue(),
            (((w) + (1)) as usize),
            (&mut (1)).bind_lvalue_const(),
        );
        CxxVector::resize(
            (&mut (*this).prev_abs_coeff).bind_lvalue(),
            (((w) + (3)) as usize),
        );
        CxxVector::resize(
            (&mut (*this).prev_sign).bind_lvalue(),
            (((w) + (1)) as usize),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_ComponentStateDC>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_ComponentStateDC);
        (&raw mut (*this).width).write((*_a0).width);
        (&raw mut (*this).is_zero_prob).write((*_a0).is_zero_prob.clone());
        Constructor::construct(
            (&raw mut (*this).is_empty_block_prob),
            ((&mut (*_a0).is_empty_block_prob).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).sign_prob),
            ((&mut (*_a0).sign_prob).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).first_extra_bit_prob),
            ((&mut (*_a0).first_extra_bit_prob).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_is_nonempty),
            ((&mut (*_a0).prev_is_nonempty).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_abs_coeff),
            ((&mut (*_a0).prev_abs_coeff).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_sign),
            ((&mut (*_a0).prev_sign).bind_rvalue(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_ComponentState {
    pub width: i32,
    pub context_offset: i32,
    pub order: [u32; 64],
    pub mult_row: [i32; 64],
    pub mult_col: [i32; 64],
    pub is_zero_prob: CxxVector<brunsli_Prob>,
    pub sign_prob: CxxVector<brunsli_Prob>,
    pub num_nonzero_prob: [brunsli_Prob; 2016],
    pub first_extra_bit_prob: CxxVector<brunsli_Prob>,
    pub prev_is_nonempty: CxxVector<i32>,
    pub prev_num_nonzeros: CxxVector<u8>,
    pub prev_abs_coeff: CxxVector<i32>,
    pub prev_sign: CxxVector<i32>,
}
impl brunsli_ComponentState {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).width).write(0);
        (&raw mut (*this).context_offset).write(0_i32);
        (&raw mut (*this).order).write([0_u32; 64]);
        (&raw mut (*this).mult_row).write([0_i32; 64]);
        (&raw mut (*this).mult_col).write([0_i32; 64]);
        Constructor::construct(
            (&raw mut (*this).is_zero_prob),
            (
                ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroBuckets_90)) as i32)
                    * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                    as usize),
            ),
        );
        Constructor::construct(
            (&raw mut (*this).sign_prob),
            ((((((2_usize).wrapping_mul(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)),
            ) as usize)
                .wrapping_add(1_usize)) as usize)
                .wrapping_mul(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),
                )),),
        );
        (&raw mut (*this).num_nonzero_prob).write(std::array::from_fn::<_, 2016, _>(|_| {
            <brunsli_Prob>::default()
        }));
        Constructor::construct(
            (&raw mut (*this).first_extra_bit_prob),
            (
                (((10) * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                    as usize),
            ),
        );
        Constructor::construct((&raw mut (*this).prev_is_nonempty), ());
        Constructor::construct((&raw mut (*this).prev_num_nonzeros), ());
        Constructor::construct((&raw mut (*this).prev_abs_coeff), ());
        Constructor::construct((&raw mut (*this).prev_sign), ());
        brunsli_ComponentState::InitAll(LvalueRef::bind(this));
    }
    pub unsafe fn SetWidth(this: LvalueRef<Self>, mut w: i32) {
        let this = (this.as_ptr() as *mut brunsli_ComponentState);
        (*this).width = w;
        CxxVector::resize_value(
            (&mut (*this).prev_is_nonempty).bind_lvalue(),
            (((w) + (1)) as usize),
            (&mut (1)).bind_lvalue_const(),
        );
        CxxVector::resize((&mut (*this).prev_num_nonzeros).bind_lvalue(), (w as usize));
        CxxVector::resize(
            (&mut (*this).prev_abs_coeff).bind_lvalue(),
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) * (2))
                * ((w) + (3))) as usize),
        );
        CxxVector::resize(
            (&mut (*this).prev_sign).bind_lvalue(),
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) * ((w) + (1)))
                as usize),
        );
    }
    pub unsafe fn SizeInBytes(mut w: i32) -> usize {
        return ((((((4)
            + (((10) + ((3) * (w)))
                * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))))
            + ((2) * (w))) as usize)
            .wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64)
            .wrapping_add(
                (((((((((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroBuckets_90))
                    as usize)
                    .wrapping_add(
                        ((2_usize).wrapping_mul(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)),
                        ) as usize),
                    ) as usize)
                    .wrapping_add(11_usize)) as usize)
                    .wrapping_mul(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize),
                    ) as usize)
                    .wrapping_add(
                        ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kNumNonZeroContextCount_88,
                        ))
                        .wrapping_mul(
                            (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kNumNonZeroTreeSize_85,
                            )),
                        ) as usize),
                    )) as u64)
                    .wrapping_mul((::std::mem::size_of::<brunsli_Prob>() as u64))
                    as u64),
            ) as usize);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_ComponentState>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_ComponentState);
        (&raw mut (*this).width).write((*_a0).width);
        (&raw mut (*this).context_offset).write((*_a0).context_offset);
        (&raw mut (*this).order).write(std::array::from_fn::<_, 64, _>(|__i: usize| {
            (*_a0).order[(__i)]
        }));
        (&raw mut (*this).mult_row).write(std::array::from_fn::<_, 64, _>(|__i: usize| {
            (*_a0).mult_row[(__i)]
        }));
        (&raw mut (*this).mult_col).write(std::array::from_fn::<_, 64, _>(|__i: usize| {
            (*_a0).mult_col[(__i)]
        }));
        Constructor::construct(
            (&raw mut (*this).is_zero_prob),
            ((&mut (*_a0).is_zero_prob).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).sign_prob),
            ((&mut (*_a0).sign_prob).bind_rvalue(),),
        );
        (&raw mut (*this).num_nonzero_prob).write(std::array::from_fn::<_, 2016, _>(
            |__i: usize| (*_a0).num_nonzero_prob[(__i)].clone(),
        ));
        Constructor::construct(
            (&raw mut (*this).first_extra_bit_prob),
            ((&mut (*_a0).first_extra_bit_prob).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_is_nonempty),
            ((&mut (*_a0).prev_is_nonempty).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_num_nonzeros),
            ((&mut (*_a0).prev_num_nonzeros).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_abs_coeff),
            ((&mut (*_a0).prev_abs_coeff).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).prev_sign),
            ((&mut (*_a0).prev_sign).bind_rvalue(),),
        );
    }
}
pub static mut kSqrt2_107: std::cell::LazyCell<f64> =
    std::cell::LazyCell::new(|| unsafe { 1.414213562_f64 });
pub static mut kSqrt2FixedPoint_108: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut kSqrt2_107))
            * ((*std::cell::LazyCell::force_mut(&mut *&raw mut kACPredictPrecision_100)) as f64))
            as i32)
    });
pub unsafe fn ComputeACPredictMultipliers_109(
    mut quant: *const i32,
    mut mult_row: *mut i32,
    mut mult_col: *mut i32,
) {
    {
        let mut y: usize = 0_usize;
        'loop_: while ((y) < (8_usize)) {
            'for_body: {
                {
                    let mut x: usize = 0_usize;
                    'loop_: while ((x) < (8_usize)) {
                        'for_body: {
                            (*mult_row
                                .offset(((x).wrapping_add((8_usize).wrapping_mul(y))) as isize)) =
                                (((*quant.offset(
                                    ((x).wrapping_add((8_usize).wrapping_mul(y))) as isize,
                                )) * (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kSqrt2FixedPoint_108,
                                ))) / (*quant.offset(((y).wrapping_mul(8_usize)) as isize)));
                            (*mult_col
                                .offset((((x).wrapping_mul(8_usize)).wrapping_add(y)) as isize)) =
                                (((*quant.offset(
                                    ((x).wrapping_add((8_usize).wrapping_mul(y))) as isize,
                                )) * (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kSqrt2FixedPoint_108,
                                ))) / (*quant.offset((x) as isize)));
                        }
                        x.prefix_inc();
                    }
                }
            }
            y.prefix_inc();
        }
    }
}
impl brunsli_ComponentStateDC {
    unsafe fn InitAll(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_ComponentStateDC);
        brunsli_Prob::Init(LvalueRef::bind(&raw mut (*this).is_zero_prob), 135_u8);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut (*this).sign_prob).bind_lvalue_const()))) {
                'for_body: {
                    brunsli_Prob::Init(
                        LvalueRef::bind(
                            &raw mut (*CxxVector::element(
                                (&mut (*this).sign_prob).bind_lvalue(),
                                (i),
                            )),
                        ),
                        128_u8,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (CxxVector::size((&mut (*this).is_empty_block_prob).bind_lvalue_const())))
            {
                'for_body: {
                    brunsli_Prob::Init(
                        LvalueRef::bind(
                            &raw mut (*CxxVector::element(
                                (&mut (*this).is_empty_block_prob).bind_lvalue(),
                                (i),
                            )),
                        ),
                        74_u8,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (CxxVector::size((&mut (*this).first_extra_bit_prob).bind_lvalue_const())))
            {
                'for_body: {
                    brunsli_Prob::Init(
                        LvalueRef::bind(
                            &raw mut (*CxxVector::element(
                                (&mut (*this).first_extra_bit_prob).bind_lvalue(),
                                (i),
                            )),
                        ),
                        150_u8,
                    );
                }
                i.prefix_inc();
            }
        }
    }
}
pub static mut kInitProb_110: std::cell::LazyCell<[u8; 64]> = std::cell::LazyCell::new(|| unsafe {
    [
        228_u8, 216_u8, 216_u8, 195_u8, 192_u8, 189_u8, 182_u8, 184_u8, 179_u8, 176_u8, 171_u8,
        168_u8, 166_u8, 159_u8, 156_u8, 151_u8, 151_u8, 150_u8, 150_u8, 146_u8, 144_u8, 138_u8,
        138_u8, 137_u8, 135_u8, 131_u8, 127_u8, 126_u8, 124_u8, 123_u8, 124_u8, 123_u8, 122_u8,
        121_u8, 118_u8, 117_u8, 114_u8, 115_u8, 116_u8, 116_u8, 115_u8, 115_u8, 114_u8, 111_u8,
        111_u8, 111_u8, 112_u8, 111_u8, 110_u8, 110_u8, 110_u8, 111_u8, 111_u8, 114_u8, 110_u8,
        111_u8, 112_u8, 113_u8, 116_u8, 120_u8, 126_u8, 131_u8, 147_u8, 160_u8,
    ]
});
pub static mut kInitProbNonzero_111: std::cell::LazyCell<[[u8; 63]; 32]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                251_u8, 252_u8, 117_u8, 249_u8, 161_u8, 136_u8, 83_u8, 238_u8, 184_u8, 126_u8,
                137_u8, 129_u8, 140_u8, 119_u8, 70_u8, 213_u8, 160_u8, 175_u8, 174_u8, 130_u8,
                166_u8, 134_u8, 122_u8, 125_u8, 131_u8, 144_u8, 136_u8, 133_u8, 139_u8, 123_u8,
                79_u8, 216_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                254_u8, 252_u8, 174_u8, 232_u8, 189_u8, 155_u8, 122_u8, 177_u8, 204_u8, 173_u8,
                146_u8, 149_u8, 141_u8, 133_u8, 103_u8, 109_u8, 167_u8, 187_u8, 168_u8, 142_u8,
                154_u8, 147_u8, 125_u8, 139_u8, 144_u8, 138_u8, 138_u8, 153_u8, 141_u8, 133_u8,
                90_u8, 121_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                251_u8, 240_u8, 197_u8, 176_u8, 184_u8, 177_u8, 114_u8, 89_u8, 194_u8, 165_u8,
                153_u8, 161_u8, 158_u8, 136_u8, 92_u8, 95_u8, 123_u8, 171_u8, 160_u8, 140_u8,
                148_u8, 136_u8, 129_u8, 139_u8, 145_u8, 136_u8, 143_u8, 134_u8, 138_u8, 124_u8,
                92_u8, 154_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                247_u8, 220_u8, 201_u8, 110_u8, 194_u8, 176_u8, 147_u8, 59_u8, 175_u8, 171_u8,
                156_u8, 157_u8, 152_u8, 146_u8, 115_u8, 114_u8, 88_u8, 151_u8, 164_u8, 141_u8,
                153_u8, 135_u8, 141_u8, 131_u8, 146_u8, 139_u8, 140_u8, 145_u8, 138_u8, 137_u8,
                112_u8, 184_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                238_u8, 179_u8, 203_u8, 63_u8, 194_u8, 173_u8, 149_u8, 71_u8, 139_u8, 169_u8,
                154_u8, 159_u8, 150_u8, 146_u8, 117_u8, 143_u8, 78_u8, 122_u8, 152_u8, 137_u8,
                149_u8, 138_u8, 138_u8, 133_u8, 134_u8, 142_u8, 142_u8, 142_u8, 148_u8, 128_u8,
                118_u8, 199_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                227_u8, 127_u8, 200_u8, 44_u8, 192_u8, 170_u8, 148_u8, 100_u8, 102_u8, 161_u8,
                156_u8, 153_u8, 148_u8, 149_u8, 124_u8, 160_u8, 88_u8, 101_u8, 134_u8, 132_u8,
                149_u8, 145_u8, 134_u8, 134_u8, 136_u8, 141_u8, 138_u8, 142_u8, 144_u8, 137_u8,
                116_u8, 208_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                214_u8, 86_u8, 195_u8, 44_u8, 187_u8, 163_u8, 148_u8, 126_u8, 81_u8, 147_u8,
                156_u8, 152_u8, 150_u8, 144_u8, 121_u8, 172_u8, 96_u8, 95_u8, 117_u8, 122_u8,
                145_u8, 152_u8, 136_u8, 133_u8, 135_u8, 135_u8, 131_u8, 142_u8, 141_u8, 135_u8,
                114_u8, 217_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                198_u8, 56_u8, 191_u8, 54_u8, 171_u8, 162_u8, 147_u8, 144_u8, 74_u8, 128_u8,
                152_u8, 149_u8, 150_u8, 142_u8, 119_u8, 177_u8, 101_u8, 100_u8, 106_u8, 111_u8,
                135_u8, 154_u8, 136_u8, 137_u8, 136_u8, 132_u8, 133_u8, 142_u8, 144_u8, 130_u8,
                117_u8, 222_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                176_u8, 40_u8, 189_u8, 73_u8, 147_u8, 159_u8, 148_u8, 152_u8, 79_u8, 106_u8,
                147_u8, 149_u8, 151_u8, 139_u8, 123_u8, 188_u8, 108_u8, 110_u8, 106_u8, 97_u8,
                125_u8, 151_u8, 137_u8, 138_u8, 135_u8, 135_u8, 134_u8, 136_u8, 140_u8, 131_u8,
                116_u8, 221_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ],
            [
                148_u8, 33_u8, 185_u8, 88_u8, 117_u8, 158_u8, 145_u8, 163_u8, 95_u8, 91_u8, 137_u8,
                146_u8, 150_u8, 140_u8, 120_u8, 197_u8, 115_u8, 116_u8, 114_u8, 92_u8, 114_u8,
                144_u8, 130_u8, 133_u8, 132_u8, 133_u8, 129_u8, 140_u8, 138_u8, 130_u8, 111_u8,
                224_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                117_u8, 31_u8, 180_u8, 104_u8, 93_u8, 150_u8, 143_u8, 166_u8, 99_u8, 85_u8, 124_u8,
                139_u8, 148_u8, 142_u8, 118_u8, 201_u8, 105_u8, 120_u8, 120_u8, 90_u8, 107_u8,
                135_u8, 127_u8, 130_u8, 131_u8, 131_u8, 132_u8, 140_u8, 142_u8, 133_u8, 114_u8,
                229_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                87_u8, 35_u8, 170_u8, 110_u8, 78_u8, 141_u8, 144_u8, 176_u8, 106_u8, 90_u8, 112_u8,
                132_u8, 143_u8, 138_u8, 119_u8, 204_u8, 111_u8, 121_u8, 125_u8, 90_u8, 105_u8,
                131_u8, 124_u8, 122_u8, 129_u8, 128_u8, 129_u8, 137_u8, 138_u8, 133_u8, 114_u8,
                227_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                63_u8, 42_u8, 159_u8, 123_u8, 73_u8, 127_u8, 142_u8, 191_u8, 105_u8, 91_u8, 105_u8,
                123_u8, 139_u8, 137_u8, 120_u8, 209_u8, 117_u8, 110_u8, 122_u8, 98_u8, 110_u8,
                125_u8, 115_u8, 123_u8, 122_u8, 126_u8, 128_u8, 134_u8, 141_u8, 129_u8, 113_u8,
                229_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                45_u8, 53_u8, 146_u8, 135_u8, 71_u8, 114_u8, 138_u8, 193_u8, 100_u8, 98_u8, 98_u8,
                113_u8, 133_u8, 135_u8, 118_u8, 222_u8, 113_u8, 111_u8, 139_u8, 103_u8, 107_u8,
                126_u8, 111_u8, 119_u8, 121_u8, 122_u8, 127_u8, 135_u8, 141_u8, 128_u8, 114_u8,
                242_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                33_u8, 60_u8, 132_u8, 138_u8, 75_u8, 100_u8, 134_u8, 203_u8, 112_u8, 99_u8, 98_u8,
                105_u8, 126_u8, 131_u8, 115_u8, 229_u8, 107_u8, 93_u8, 121_u8, 106_u8, 108_u8,
                122_u8, 106_u8, 109_u8, 114_u8, 116_u8, 127_u8, 133_u8, 143_u8, 128_u8, 110_u8,
                242_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                24_u8, 70_u8, 118_u8, 134_u8, 76_u8, 87_u8, 130_u8, 201_u8, 110_u8, 96_u8, 99_u8,
                97_u8, 119_u8, 130_u8, 111_u8, 229_u8, 97_u8, 104_u8, 125_u8, 102_u8, 112_u8,
                125_u8, 101_u8, 109_u8, 113_u8, 114_u8, 125_u8, 129_u8, 142_u8, 127_u8, 112_u8,
                241_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                17_u8, 65_u8, 100_u8, 121_u8, 80_u8, 75_u8, 124_u8, 174_u8, 117_u8, 100_u8, 94_u8,
                93_u8, 114_u8, 128_u8, 110_u8, 216_u8, 103_u8, 94_u8, 113_u8, 122_u8, 118_u8,
                126_u8, 113_u8, 108_u8, 105_u8, 108_u8, 122_u8, 128_u8, 141_u8, 125_u8, 113_u8,
                238_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                12_u8, 70_u8, 82_u8, 132_u8, 78_u8, 65_u8, 118_u8, 155_u8, 136_u8, 103_u8, 97_u8,
                89_u8, 106_u8, 124_u8, 111_u8, 215_u8, 115_u8, 123_u8, 129_u8, 99_u8, 104_u8,
                127_u8, 110_u8, 108_u8, 101_u8, 109_u8, 118_u8, 126_u8, 136_u8, 123_u8, 110_u8,
                233_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                8_u8, 66_u8, 61_u8, 117_u8, 91_u8, 59_u8, 108_u8, 195_u8, 101_u8, 112_u8, 99_u8,
                99_u8, 99_u8, 116_u8, 106_u8, 230_u8, 127_u8, 99_u8, 144_u8, 101_u8, 118_u8,
                137_u8, 117_u8, 111_u8, 106_u8, 104_u8, 116_u8, 121_u8, 134_u8, 122_u8, 110_u8,
                223_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                6_u8, 78_u8, 42_u8, 146_u8, 101_u8, 54_u8, 94_u8, 201_u8, 116_u8, 102_u8, 110_u8,
                94_u8, 92_u8, 108_u8, 103_u8, 214_u8, 108_u8, 111_u8, 127_u8, 102_u8, 121_u8,
                132_u8, 120_u8, 121_u8, 95_u8, 98_u8, 110_u8, 121_u8, 129_u8, 117_u8, 107_u8,
                235_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ],
            [
                5_u8, 93_u8, 29_u8, 145_u8, 102_u8, 52_u8, 77_u8, 216_u8, 108_u8, 115_u8, 108_u8,
                102_u8, 89_u8, 97_u8, 94_u8, 229_u8, 89_u8, 103_u8, 139_u8, 120_u8, 103_u8, 151_u8,
                102_u8, 100_u8, 97_u8, 96_u8, 99_u8, 111_u8, 125_u8, 116_u8, 104_u8, 242_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ],
            [
                4_u8, 105_u8, 21_u8, 145_u8, 100_u8, 54_u8, 64_u8, 217_u8, 100_u8, 122_u8, 128_u8,
                87_u8, 88_u8, 91_u8, 87_u8, 230_u8, 112_u8, 80_u8, 148_u8, 95_u8, 146_u8, 123_u8,
                96_u8, 140_u8, 90_u8, 91_u8, 98_u8, 106_u8, 122_u8, 111_u8, 100_u8, 249_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                4_u8, 130_u8, 14_u8, 142_u8, 104_u8, 56_u8, 51_u8, 208_u8, 116_u8, 135_u8, 100_u8,
                89_u8, 82_u8, 84_u8, 75_u8, 239_u8, 85_u8, 85_u8, 122_u8, 125_u8, 94_u8, 144_u8,
                151_u8, 136_u8, 92_u8, 97_u8, 104_u8, 109_u8, 113_u8, 110_u8, 91_u8, 246_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ],
            [
                3_u8, 126_u8, 9_u8, 172_u8, 105_u8, 57_u8, 39_u8, 219_u8, 95_u8, 120_u8, 118_u8,
                96_u8, 93_u8, 75_u8, 66_u8, 241_u8, 102_u8, 134_u8, 96_u8, 156_u8, 146_u8, 162_u8,
                130_u8, 112_u8, 82_u8, 89_u8, 97_u8, 101_u8, 116_u8, 103_u8, 82_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                3_u8, 149_u8, 7_u8, 182_u8, 122_u8, 54_u8, 29_u8, 224_u8, 103_u8, 100_u8, 113_u8,
                96_u8, 90_u8, 74_u8, 55_u8, 250_u8, 127_u8, 94_u8, 118_u8, 93_u8, 135_u8, 160_u8,
                113_u8, 130_u8, 95_u8, 117_u8, 106_u8, 96_u8, 111_u8, 97_u8, 77_u8, 242_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                3_u8, 150_u8, 4_u8, 170_u8, 138_u8, 59_u8, 20_u8, 229_u8, 91_u8, 150_u8, 107_u8,
                98_u8, 92_u8, 68_u8, 48_u8, 245_u8, 113_u8, 64_u8, 114_u8, 111_u8, 134_u8, 127_u8,
                102_u8, 104_u8, 85_u8, 118_u8, 103_u8, 107_u8, 102_u8, 91_u8, 72_u8, 245_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ],
            [
                3_u8, 171_u8, 3_u8, 165_u8, 137_u8, 62_u8, 14_u8, 211_u8, 96_u8, 127_u8, 132_u8,
                121_u8, 95_u8, 62_u8, 37_u8, 248_u8, 102_u8, 57_u8, 144_u8, 85_u8, 127_u8, 191_u8,
                102_u8, 97_u8, 127_u8, 104_u8, 91_u8, 102_u8, 107_u8, 81_u8, 64_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                2_u8, 166_u8, 2_u8, 196_u8, 122_u8, 65_u8, 10_u8, 243_u8, 102_u8, 93_u8, 117_u8,
                92_u8, 96_u8, 63_u8, 29_u8, 251_u8, 169_u8, 159_u8, 149_u8, 96_u8, 91_u8, 139_u8,
                157_u8, 40_u8, 100_u8, 89_u8, 120_u8, 92_u8, 109_u8, 79_u8, 58_u8, 247_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                2_u8, 176_u8, 2_u8, 189_u8, 118_u8, 48_u8, 7_u8, 219_u8, 68_u8, 43_u8, 109_u8,
                96_u8, 129_u8, 75_u8, 19_u8, 254_u8, 2_u8, 3_u8, 185_u8, 6_u8, 102_u8, 127_u8,
                127_u8, 127_u8, 1_u8, 131_u8, 83_u8, 99_u8, 107_u8, 80_u8, 45_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                1_u8, 205_u8, 2_u8, 208_u8, 64_u8, 89_u8, 4_u8, 223_u8, 29_u8, 169_u8, 29_u8,
                123_u8, 118_u8, 76_u8, 11_u8, 240_u8, 202_u8, 243_u8, 65_u8, 6_u8, 12_u8, 243_u8,
                96_u8, 55_u8, 102_u8, 102_u8, 114_u8, 102_u8, 107_u8, 74_u8, 31_u8, 247_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
            [
                1_u8, 216_u8, 1_u8, 214_u8, 127_u8, 94_u8, 2_u8, 234_u8, 145_u8, 3_u8, 127_u8,
                106_u8, 155_u8, 80_u8, 4_u8, 247_u8, 4_u8, 65_u8, 86_u8, 127_u8, 127_u8, 127_u8,
                127_u8, 102_u8, 127_u8, 143_u8, 143_u8, 108_u8, 113_u8, 80_u8, 16_u8, 216_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ],
            [
                2_u8, 199_u8, 1_u8, 222_u8, 93_u8, 94_u8, 1_u8, 232_u8, 2_u8, 65_u8, 74_u8, 139_u8,
                201_u8, 48_u8, 2_u8, 254_u8, 169_u8, 127_u8, 52_u8, 243_u8, 251_u8, 249_u8, 102_u8,
                86_u8, 202_u8, 153_u8, 65_u8, 65_u8, 146_u8, 69_u8, 8_u8, 238_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ],
        ]
    });
impl brunsli_ComponentState {
    unsafe fn InitAll(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_ComponentState);
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroBuckets_90)) as i32))
            {
                'for_body: {
                    {
                        let mut k: i32 = 0;
                        'loop_: while ((k)
                            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                        {
                            'for_body: {
                                let v: i32 = (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kInitProb_110,
                                ))[(k) as usize]
                                    as i32)
                                    + ((9) * ((i) - (7))));
                                if !((v) <= (255)) {
                                    BrunsliDumpAndAbort_79(
                                        c"context.cc".as_ptr(),
                                        227,
                                        c"InitAll".as_ptr(),
                                    );
                                    'loop_: while true {}
                                };
                                brunsli_Prob::Init(
                                    LvalueRef::bind(
                                        &raw mut (*CxxVector::element(
                                            (&mut (*this).is_zero_prob).bind_lvalue(),
                                            ((((i)
                                                * (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kDCTBlockSize_3,
                                                )))
                                                + (k))
                                                as usize),
                                        )),
                                    ),
                                    (v as u8),
                                );
                            }
                            k.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut (*this).sign_prob).bind_lvalue_const()))) {
                'for_body: {
                    if ((i)
                        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82))
                            .wrapping_mul(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                    as usize),
                            )))
                    {
                        brunsli_Prob::Init(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element(
                                    (&mut (*this).sign_prob).bind_lvalue(),
                                    (i),
                                )),
                            ),
                            108_u8,
                        );
                    } else if ((i)
                        < ((((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kMaxAverageContext_82,
                        ))
                        .wrapping_add(1_usize)) as usize)
                            .wrapping_mul(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                    as usize),
                            )))
                    {
                        brunsli_Prob::Init(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element(
                                    (&mut (*this).sign_prob).bind_lvalue(),
                                    (i),
                                )),
                            ),
                            128_u8,
                        );
                    } else {
                        brunsli_Prob::Init(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element(
                                    (&mut (*this).sign_prob).bind_lvalue(),
                                    (i),
                                )),
                            ),
                            148_u8,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (CxxVector::size((&mut (*this).first_extra_bit_prob).bind_lvalue_const())))
            {
                'for_body: {
                    brunsli_Prob::Init(
                        LvalueRef::bind(
                            &raw mut (*CxxVector::element(
                                (&mut (*this).first_extra_bit_prob).bind_lvalue(),
                                (i),
                            )),
                        ),
                        158_u8,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroContextCount_88)))
            {
                'for_body: {
                    let mut non_zero_probs: *mut brunsli_Prob =
                        (*this).num_nonzero_prob.as_mut_ptr().offset(
                            ((i).wrapping_mul(
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kNumNonZeroTreeSize_85,
                                )),
                            )) as isize,
                        );
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ((j)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kNumNonZeroTreeSize_85,
                            )))
                        {
                            'for_body: {
                                ({
                                    let _probability: u8 = (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kInitProbNonzero_111,
                                    ))[(i)][(j)];
                                    brunsli_Prob::Init(
                                        LvalueRef::bind(
                                            &raw mut (*non_zero_probs.offset((j) as isize)),
                                        ),
                                        _probability,
                                    )
                                });
                            }
                            j.prefix_inc();
                        }
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
impl Constructor<()> for brunsli_Prob {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_Prob {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_Prob {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_PermutationCoder {
    values_: CxxVector<u8>,
}
impl brunsli_PermutationCoder {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).values_), ());
    }
    pub unsafe fn Init(this: LvalueRef<Self>, values: ParameterObject<CxxVector<u8>>) {
        let values = (values.as_ptr() as *mut CxxVector<u8>);
        let this = (this.as_ptr() as *mut brunsli_PermutationCoder);
        MoveAssignable::move_assign((&mut (*this).values_).bind_lvalue(), (values).bind_rvalue())
            .as_ptr();
    }
    pub unsafe fn Clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_PermutationCoder);
        {
            temporary!(__tmp_0: CxxVector<u8> = ZeroInitialization::zero_init());
            Swappable::swap(
                (temporary!(__tmp_0, Constructor::construct((&raw mut __tmp_0), ()))).bind_lvalue(),
                (&mut (*this).values_).bind_lvalue(),
            )
        };
    }
    pub unsafe fn num_bits(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const brunsli_PermutationCoder);
        let mut num_values: u32 =
            ((CxxVector::size((&(*this).values_).bind_lvalue_const())) as u32);
        if !((num_values) > (0_u32)) {
            BrunsliDumpAndAbort_79(c"lehmer_code.cc".as_ptr(), 51, c"num_bits".as_ptr());
            'loop_: while true {}
        };
        if ((num_values) <= (1_u32)) {
            return 0;
        }
        return ((Log2FloorNonZero_74((num_values).wrapping_sub(1_u32))) + (1));
    }
    pub unsafe fn Remove(this: LvalueRef<Self>, mut code: usize, mut value: *mut u8) -> bool {
        let this = (this.as_ptr() as *mut brunsli_PermutationCoder);
        if ((code) >= (CxxVector::size((&mut (*this).values_).bind_lvalue_const()))) {
            return false;
        }
        (*value) = (*CxxVector::element((&mut (*this).values_).bind_lvalue(), (code)));
        {
            temporary!(__tmp_2: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            temporary!(__tmp_1: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            CxxVector::erase(
                (&mut (*this).values_).bind_lvalue(),
                (temporary!(
                    __tmp_1,
                    Constructor::construct(
                        (&raw mut __tmp_1),
                        ((temporary!(
                            __tmp_2,
                            Addition::addition(
                                (&raw mut __tmp_2),
                                (&mut (CxxVector::begin((&mut (*this).values_).bind_lvalue())))
                                    .bind_lvalue_const(),
                                (&(code as isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        return true;
    }
    pub unsafe fn RemoveValue(
        this: LvalueRef<Self>,
        mut value: u8,
        mut code: *mut i32,
        mut nbits: *mut i32,
    ) -> bool {
        let this = (this.as_ptr() as *mut brunsli_PermutationCoder);
        object!(it, (RandomAccessIterator<u8>), |it| {
            temporary!(__tmp_3: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            {
                let __it =
                    (temporary!(__tmp_3 = CxxVector::begin((&mut (*this).values_).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                let __last =
                    (temporary!(__tmp_4 = CxxVector::end((&mut (*this).values_).bind_lvalue())))
                        .bind_parameter_object()
                        .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(value)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct((it), (__it.bind_rvalue(),));
            }
        });
        if Cpp17EqualityComparable::is_equal(
            (&mut it).bind_lvalue_const(),
            (&mut (CxxVector::end((&mut (*this).values_).bind_lvalue()))).bind_lvalue_const(),
        ) {
            return false;
        }
        {
            temporary!(__tmp_6: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            (*code) = ((match ((temporary!(
                __tmp_6 = CxxVector::begin((&mut (*this).values_).bind_lvalue())
            ) as *const RandomAccessIterator<u8>),)
            {
                (__tmp_5,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut it).bind_lvalue_const(),
                        (__tmp_5).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32)
        };
        (*nbits) = brunsli_PermutationCoder::num_bits(LvalueRef::bind((this).cast_const()));
        {
            temporary!(__tmp_7: RandomAccessIterator<u8> = ZeroInitialization::zero_init());
            CxxVector::erase(
                (&mut (*this).values_).bind_lvalue(),
                (temporary!(
                    __tmp_7,
                    Constructor::construct((&raw mut __tmp_7), ((&mut it).bind_lvalue_const(),))
                ))
                .bind_parameter_object(),
            )
        };
        return true;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_PermutationCoder>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_PermutationCoder);
        Constructor::construct(
            (&raw mut (*this).values_),
            ((&mut (*_a0).values_).bind_rvalue(),),
        );
    }
}
pub unsafe fn ComputeLehmerCode_112(mut sigma: *const u32, len: usize, mut code: *mut u32) {
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items),
        ((len),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (*CxxVector::element((&mut items).bind_lvalue(), (i))) = (i as u32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                object!(it, (RandomAccessIterator<u32>), |it| {
                    temporary!(__tmp_8: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_9: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    {
                        let __it =
                            (temporary!(__tmp_8 = CxxVector::begin((&mut items).bind_lvalue())))
                                .bind_parameter_object()
                                .as_ptr();
                        let __last =
                            (temporary!(__tmp_9 = CxxVector::end((&mut items).bind_lvalue())))
                                .bind_parameter_object()
                                .as_ptr();
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.bind_lvalue_const()),
                            (&(*sigma.offset((i) as isize))).bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        Constructor::construct((it), (__it.bind_rvalue(),));
                    }
                });
                if !(NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (&mut (CxxVector::end((&mut items).bind_lvalue()))).bind_lvalue_const(),
                )) {
                    BrunsliDumpAndAbort_79(
                        c"lehmer_code.cc".as_ptr(),
                        21,
                        c"ComputeLehmerCode".as_ptr(),
                    );
                    'loop_: while true {}
                };
                {
                    temporary!(__tmp_11: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    (*code.offset((i) as isize)) = ((match ((temporary!(
                        __tmp_11 = CxxVector::begin((&mut items).bind_lvalue())
                    )
                        as *const RandomAccessIterator<u32>),)
                    {
                        (__tmp_10,) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut it).bind_lvalue_const(),
                                (__tmp_10).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as u32)
                };
                {
                    temporary!(__tmp_12: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    CxxVector::erase(
                        (&mut items).bind_lvalue(),
                        (temporary!(
                            __tmp_12,
                            Constructor::construct(
                                (&raw mut __tmp_12),
                                ((&mut it).bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn DecodeLehmerCode_113(
    mut code: *const u32,
    mut len: usize,
    mut sigma: *mut u32,
) -> bool {
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items),
        ((len),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (*CxxVector::element((&mut items).bind_lvalue(), (i))) = (i as u32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                let mut index: u32 = (*code.offset((i) as isize));
                if ((index as usize) >= (CxxVector::size((&mut items).bind_lvalue_const()))) {
                    return false;
                }
                let value: u32 =
                    (*CxxVector::element((&mut items).bind_lvalue(), (index as usize)));
                {
                    temporary!(__tmp_14: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_13: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
                    CxxVector::erase(
                        (&mut items).bind_lvalue(),
                        (temporary!(
                            __tmp_13,
                            Constructor::construct(
                                (&raw mut __tmp_13),
                                ((temporary!(
                                    __tmp_14,
                                    Addition::addition(
                                        (&raw mut __tmp_14),
                                        (&mut (CxxVector::begin((&mut items).bind_lvalue())))
                                            .bind_lvalue_const(),
                                        (&(index as isize)).bind_lvalue_const()
                                    )
                                ))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                    )
                };
                (*sigma.offset((i) as isize)) = value;
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn BrunsliDumpAndAbort_79(
    mut f: *const libc::c_char,
    mut l: i32,
    mut fn_: *const libc::c_char,
) {
    libc::fprintf(
        c_stderr() as *mut ::libc::FILE,
        c"%s:%d (%s)\n".as_ptr() as *const libc::c_char,
        (f),
        (l),
        (fn_),
    );
    libc::fflush((c_stderr()));
    std::process::abort();
}
pub unsafe fn AdaptiveMedian_114(mut w: i32, mut n: i32, mut nw: i32) -> i32 {
    let mx: i32 = if ((w) > (n)) { w } else { n };
    let mn: i32 = (((w) + (n)) - (mx));
    if ((nw) > (mx)) {
        return mn;
    } else if ((nw) < (mn)) {
        return mx;
    } else {
        return (((n) + (w)) - (nw));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn PredictWithAdaptiveMedian_115(
    mut coeffs: *const i16,
    mut x: i32,
    mut y: i32,
    mut stride: i32,
) -> i32 {
    let offset1: i32 = -(*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3));
    let offset2: i32 = -stride;
    let offset3: i32 = ((offset2) + (offset1));
    if ((y) != (0)) {
        if ((x) != (0)) {
            return ({
                let _w: i32 = ((*coeffs.offset((offset1) as isize)) as i32);
                let _n: i32 = ((*coeffs.offset((offset2) as isize)) as i32);
                let _nw: i32 = ((*coeffs.offset((offset3) as isize)) as i32);
                AdaptiveMedian_114(_w, _n, _nw)
            });
        } else {
            return ((*coeffs.offset((offset2) as isize)) as i32);
        }
    } else {
        return if (x != 0) {
            ((*coeffs.offset((offset1) as isize)) as i32)
        } else {
            0
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut kQFactorBits_116: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 6_usize });
pub static mut kQFactorLimit_117: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe {
        (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kQFactorBits_116))) as usize)
    });
pub unsafe fn FillQuantMatrix_118(mut is_chroma: bool, mut q: u32, mut dst: *mut u8) {
    if !(((q) >= (0_u32))
        && ((q as usize) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kQFactorLimit_117))))
    {
        BrunsliDumpAndAbort_79(c"quant_matrix.cc".as_ptr(), 18, c"FillQuantMatrix".as_ptr());
        'loop_: while true {}
    };
    let in_: *const u8 = (*std::cell::LazyCell::force_mut(&mut *&raw mut kDefaultQuantMatrix_12))
        [(is_chroma) as usize]
        .as_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                let v: u32 = (((((*in_.offset((i) as isize)) as u32).wrapping_mul(q))
                    .wrapping_add(32_u32))
                    >> (6));
                (*dst.offset((i) as isize)) = (if ((v) < (1_u32)) {
                    1_u32
                } else {
                    if ((v) > (255_u32)) { 255_u32 } else { v }
                } as u8);
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn FindBestMatrix_119(
    mut src: *const i32,
    mut is_chroma: bool,
    mut dst: *mut u8,
) -> u32 {
    let mut best_q: u32 = 0_u32;
    let kMaxDiffCost: usize = 33_usize;
    let kWorstLen: usize = (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
        + (1)) as usize)
        .wrapping_mul((((kMaxDiffCost).wrapping_add(1_usize)) as usize));
    let mut best_len: usize = kWorstLen;
    {
        let mut q: u32 = 0_u32;
        'loop_: while ((q as usize)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kQFactorLimit_117)))
        {
            'for_body: {
                FillQuantMatrix_118(is_chroma, q, dst);
                let mut last_diff: i32 = 0;
                let mut len: usize = 0_usize;
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                    {
                        'for_body: {
                            let j: i32 = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kJPEGNaturalOrder_13,
                            ))[(k) as usize] as i32);
                            let new_diff: i32 = ((*src.offset((j) as isize))
                                - ((*dst.offset((j) as isize)) as i32));
                            let mut diff: i32 = ((new_diff) - (last_diff));
                            last_diff = new_diff;
                            if ((diff) != (0)) {
                                len = (len).wrapping_add(1_usize);
                                if ((diff) < (0)) {
                                    diff = -diff;
                                }
                                diff -= 1;
                                if ((diff) == (0)) {
                                    len.postfix_inc();
                                } else if ((diff) > (65535)) {
                                    len = kWorstLen;
                                    break 'loop_;
                                } else {
                                    let mut diff_len: u32 =
                                        (((Log2FloorNonZero_74((diff as u32))) + (1)) as u32);
                                    if ((diff_len) == (16_u32)) {
                                        diff_len.postfix_dec();
                                    }
                                    len = (len).wrapping_add(
                                        ((((2_u32).wrapping_mul(diff_len)).wrapping_add(1_u32))
                                            as usize),
                                    );
                                }
                            }
                        }
                        k.prefix_inc();
                    }
                }
                if ((len) < (best_len)) {
                    best_len = len;
                    best_q = q;
                }
            }
            q.prefix_inc();
        }
    }
    FillQuantMatrix_118(is_chroma, best_q, dst);
    return best_q;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct brunsli_Storage {
    pub data: *mut u8,
    pub length: usize,
    pub pos: usize,
}
impl brunsli_Storage {
    pub unsafe fn GetBytesUsed(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const brunsli_Storage);
        return ((((*this).pos).wrapping_add(7_usize)) >> (3));
    }
}
pub unsafe fn WriteBits_120(mut n_bits: usize, mut bits: u64, mut storage: *mut brunsli_Storage) {
    {}
    if !(((bits) >> (n_bits)) == (0_u64)) {
        BrunsliDumpAndAbort_79(c"ans_encode.cc".as_ptr(), 58, c"WriteBits".as_ptr());
        'loop_: while true {}
    };
    if !((n_bits) <= (56_usize)) {
        BrunsliDumpAndAbort_79(c"ans_encode.cc".as_ptr(), 59, c"WriteBits".as_ptr());
        'loop_: while true {}
    };
    if !((((((*storage).pos).wrapping_add(n_bits)) >> (3)).wrapping_add(7_usize))
        < ((*storage).length))
    {
        BrunsliDumpAndAbort_79(c"ans_encode.cc".as_ptr(), 61, c"WriteBits".as_ptr());
        'loop_: while true {}
    };
    let mut p: *mut u8 = (*storage).data.offset((((*storage).pos) >> (3)) as isize);
    let mut v: u64 = ((*p) as u64);
    v |= ((bits) << (((*storage).pos) & (7_usize)));
    BrunsliUnalignedWrite64_70((p as *mut ::libc::c_void), v);
    (*storage).pos = ((*storage).pos).wrapping_add(n_bits);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_ANSEncSymbolInfo {
    pub freq_: u16,
    pub start_: u16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_ANSTable {
    pub info_: [brunsli_ANSEncSymbolInfo; 18],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_ANSCoder {
    state_: u32,
}
impl brunsli_ANSCoder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn PutSymbol(
        this: LvalueRef<Self>,
        t: brunsli_ANSEncSymbolInfo,
        mut nbits: *mut u8,
    ) -> u32 {
        let this = (this.as_ptr() as *mut brunsli_ANSCoder);
        let mut bits: u32 = 0_u32;
        (*nbits) = 0_u8;
        if ((((*this).state_)
            >> ((32)
                - (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))))
            >= (t.freq_ as u32))
        {
            bits = (((*this).state_) & (65535_u32));
            (*this).state_ >>= 16;
            (*nbits) = 16_u8;
        }
        (*this).state_ = (((((*this).state_).wrapping_div((t.freq_ as u32)))
            << (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)))
        .wrapping_add((((*this).state_).wrapping_rem((t.freq_ as u32)))))
        .wrapping_add((t.start_ as u32));
        return bits;
    }
    pub unsafe fn GetState(this: LvalueRef<Const<Self>>) -> u32 {
        let this = (this.as_ptr() as *const brunsli_ANSCoder);
        return (*this).state_;
    }
}
impl Default for brunsli_ANSCoder {
    fn default() -> Self {
        unsafe {
            brunsli_ANSCoder {
                state_: ((19_u32) << (16)),
            }
        }
    }
}
pub static mut kMaxNumSymbolsForSmallCode_121: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 4 });
pub unsafe fn ANSBuildInfoTable_122(
    mut counts: *const i32,
    mut alphabet_size: i32,
    mut info: *mut brunsli_ANSEncSymbolInfo,
) {
    let mut total: i32 = 0;
    {
        let mut s: i32 = 0;
        'loop_: while ((s) < (alphabet_size)) {
            'for_body: {
                let freq: u32 = ((*counts.offset((s) as isize)) as u32);
                (*info.offset((s) as isize)).freq_ = ((*counts.offset((s) as isize)) as u16);
                (*info.offset((s) as isize)).start_ = (total as u16);
                total = ((total as u32).wrapping_add(freq)) as i32;
            }
            s.prefix_inc();
        }
    }
}
pub unsafe fn BuildAndStoreANSEncodingData_123(
    mut histogram: *const i32,
    mut table: *mut brunsli_ANSTable,
    mut storage: *mut brunsli_Storage,
) {
    let mut num_symbols: i32 = 0_i32;
    let mut symbols: [i32; 4] = [0_i32; 4];
    object!(counts, (CxxVector<i32>), |counts| {
        temporary!(__tmp_0: *const i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: *const i32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((counts), ());
            let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((counts).bind_lvalue());
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (counts).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_0 = histogram)).bind_parameter_object(),
                (temporary!(__tmp_1 = histogram.offset((18) as isize))).bind_parameter_object(),
            );
        }
    });
    let mut omit_pos: i32 = 0;
    NormalizeCounts_124(
        (&mut (*CxxVector::element((&mut counts).bind_lvalue(), (0_usize))) as *mut i32),
        (&mut omit_pos as *mut i32),
        18,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)),
        (&mut num_symbols as *mut i32),
        symbols.as_mut_ptr(),
    );
    ANSBuildInfoTable_122(
        (&mut (*CxxVector::element((&mut counts).bind_lvalue(), (0_usize))) as *mut i32)
            .cast_const(),
        18,
        (*table).info_.as_mut_ptr(),
    );
    EncodeCounts_125(
        (&mut (*CxxVector::element((&mut counts).bind_lvalue(), (0_usize))) as *mut i32)
            .cast_const(),
        omit_pos,
        num_symbols,
        (symbols.as_mut_ptr()).cast_const(),
        storage,
    );
}
pub static mut kLog2Table_126: std::cell::LazyCell<[f32; 256]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_f32,
            0_f32,
            1_f32,
            1.5849625_f32,
            2_f32,
            2.321928_f32,
            2.5849626_f32,
            2.807355_f32,
            3_f32,
            3.169925_f32,
            3.321928_f32,
            3.4594316_f32,
            3.5849626_f32,
            3.7004397_f32,
            3.807355_f32,
            3.9068906_f32,
            4_f32,
            4.087463_f32,
            4.169925_f32,
            4.2479277_f32,
            4.321928_f32,
            4.3923173_f32,
            4.4594316_f32,
            4.523562_f32,
            4.5849624_f32,
            4.643856_f32,
            4.70044_f32,
            4.7548876_f32,
            4.807355_f32,
            4.857981_f32,
            4.9068904_f32,
            4.9541965_f32,
            5_f32,
            5.044394_f32,
            5.087463_f32,
            5.129283_f32,
            5.169925_f32,
            5.2094536_f32,
            5.2479277_f32,
            5.2854023_f32,
            5.321928_f32,
            5.357552_f32,
            5.3923173_f32,
            5.426265_f32,
            5.4594316_f32,
            5.491853_f32,
            5.523562_f32,
            5.554589_f32,
            5.5849624_f32,
            5.61471_f32,
            5.643856_f32,
            5.6724253_f32,
            5.70044_f32,
            5.7279205_f32,
            5.7548876_f32,
            5.7813597_f32,
            5.807355_f32,
            5.83289_f32,
            5.857981_f32,
            5.882643_f32,
            5.9068904_f32,
            5.9307375_f32,
            5.9541965_f32,
            5.97728_f32,
            6_f32,
            6.022368_f32,
            6.044394_f32,
            6.066089_f32,
            6.087463_f32,
            6.1085243_f32,
            6.129283_f32,
            6.149747_f32,
            6.169925_f32,
            6.1898246_f32,
            6.2094536_f32,
            6.228819_f32,
            6.2479277_f32,
            6.2667866_f32,
            6.2854023_f32,
            6.3037806_f32,
            6.321928_f32,
            6.33985_f32,
            6.357552_f32,
            6.3750396_f32,
            6.3923173_f32,
            6.409391_f32,
            6.426265_f32,
            6.4429436_f32,
            6.4594316_f32,
            6.4757333_f32,
            6.491853_f32,
            6.507795_f32,
            6.523562_f32,
            6.539159_f32,
            6.554589_f32,
            6.5698557_f32,
            6.5849624_f32,
            6.5999126_f32,
            6.61471_f32,
            6.6293564_f32,
            6.643856_f32,
            6.6582117_f32,
            6.6724253_f32,
            6.6865005_f32,
            6.70044_f32,
            6.7142453_f32,
            6.7279205_f32,
            6.741467_f32,
            6.7548876_f32,
            6.768184_f32,
            6.7813597_f32,
            6.794416_f32,
            6.807355_f32,
            6.820179_f32,
            6.83289_f32,
            6.84549_f32,
            6.857981_f32,
            6.8703647_f32,
            6.882643_f32,
            6.894818_f32,
            6.9068904_f32,
            6.9188633_f32,
            6.9307375_f32,
            6.9425144_f32,
            6.9541965_f32,
            6.965784_f32,
            6.97728_f32,
            6.9886847_f32,
            7_f32,
            7.011227_f32,
            7.022368_f32,
            7.033423_f32,
            7.044394_f32,
            7.0552826_f32,
            7.066089_f32,
            7.0768156_f32,
            7.087463_f32,
            7.098032_f32,
            7.1085243_f32,
            7.1189413_f32,
            7.129283_f32,
            7.139551_f32,
            7.149747_f32,
            7.159871_f32,
            7.169925_f32,
            7.179909_f32,
            7.1898246_f32,
            7.199672_f32,
            7.2094536_f32,
            7.2191687_f32,
            7.228819_f32,
            7.2384048_f32,
            7.2479277_f32,
            7.2573876_f32,
            7.2667866_f32,
            7.2761245_f32,
            7.2854023_f32,
            7.2946205_f32,
            7.3037806_f32,
            7.312883_f32,
            7.321928_f32,
            7.330917_f32,
            7.33985_f32,
            7.348728_f32,
            7.357552_f32,
            7.366322_f32,
            7.3750396_f32,
            7.383704_f32,
            7.3923173_f32,
            7.4008794_f32,
            7.409391_f32,
            7.4178524_f32,
            7.426265_f32,
            7.434628_f32,
            7.4429436_f32,
            7.451211_f32,
            7.4594316_f32,
            7.4676056_f32,
            7.4757333_f32,
            7.4838157_f32,
            7.491853_f32,
            7.499846_f32,
            7.507795_f32,
            7.5157_f32,
            7.523562_f32,
            7.5313816_f32,
            7.539159_f32,
            7.5468946_f32,
            7.554589_f32,
            7.5622425_f32,
            7.5698557_f32,
            7.577429_f32,
            7.5849624_f32,
            7.592457_f32,
            7.5999126_f32,
            7.6073303_f32,
            7.61471_f32,
            7.6220517_f32,
            7.6293564_f32,
            7.636625_f32,
            7.643856_f32,
            7.6510515_f32,
            7.6582117_f32,
            7.665336_f32,
            7.6724253_f32,
            7.67948_f32,
            7.6865005_f32,
            7.693487_f32,
            7.70044_f32,
            7.7073593_f32,
            7.7142453_f32,
            7.7210994_f32,
            7.7279205_f32,
            7.7347097_f32,
            7.741467_f32,
            7.748193_f32,
            7.7548876_f32,
            7.7615514_f32,
            7.768184_f32,
            7.774787_f32,
            7.7813597_f32,
            7.7879024_f32,
            7.794416_f32,
            7.8009_f32,
            7.807355_f32,
            7.8137813_f32,
            7.820179_f32,
            7.8265486_f32,
            7.83289_f32,
            7.839204_f32,
            7.84549_f32,
            7.851749_f32,
            7.857981_f32,
            7.8641863_f32,
            7.8703647_f32,
            7.876517_f32,
            7.882643_f32,
            7.8887434_f32,
            7.894818_f32,
            7.900867_f32,
            7.9068904_f32,
            7.9128895_f32,
            7.9188633_f32,
            7.9248123_f32,
            7.9307375_f32,
            7.936638_f32,
            7.9425144_f32,
            7.948367_f32,
            7.9541965_f32,
            7.960002_f32,
            7.965784_f32,
            7.971544_f32,
            7.97728_f32,
            7.9829936_f32,
            7.9886847_f32,
            7.9943533_f32,
        ]
    });
pub unsafe fn FastLog2_127(mut v: i32) -> f64 {
    if ((v)
        < (((::std::mem::size_of::<[f32; 256]>() as usize)
            .wrapping_div((::std::mem::size_of::<f32>() as usize))) as i32))
    {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut kLog2Table_126))[(v) as usize]
            as f64);
    }
    return (v as f64).log2();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_HistogramPair {
    pub idx1: usize,
    pub idx2: usize,
    pub cost_combo: f64,
    pub cost_diff: f64,
}
pub unsafe fn operator_lt_128(
    p1: LvalueRef<Const<brunsli_HistogramPair>>,
    p2: LvalueRef<Const<brunsli_HistogramPair>>,
) -> bool {
    let p1 = (p1.as_ptr() as *const brunsli_HistogramPair);
    let p2 = (p2.as_ptr() as *const brunsli_HistogramPair);
    if (((*p1).cost_diff) != ((*p2).cost_diff)) {
        return (((*p1).cost_diff) > ((*p2).cost_diff));
    }
    if !(((*p1).idx1) < ((*p1).idx2)) {
        BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 35, c"operator<".as_ptr());
        'loop_: while true {}
    };
    if !(((*p2).idx1) < ((*p2).idx2)) {
        BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 36, c"operator<".as_ptr());
        'loop_: while true {}
    };
    return ((((*p1).idx2).wrapping_sub((*p1).idx1)) > (((*p2).idx2).wrapping_sub((*p2).idx1)));
}
pub unsafe fn ClusterCostDiff_129(mut size_a: i32, mut size_b: i32) -> f64 {
    let mut size_c: i32 = ((size_a) + (size_b));
    return ((((size_a as f64) * (FastLog2_127(size_a)))
        + ((size_b as f64) * (FastLog2_127(size_b))))
        - ((size_c as f64) * (FastLog2_127(size_c))));
}
pub unsafe fn PopulationCost_130(h: LvalueRef<Const<brunsli_internal_enc_Histogram>>) -> f64 {
    let h = (h.as_ptr() as *const brunsli_internal_enc_Histogram);
    return ({
        let _data: *const i32 = (&(*h).data_[(0) as usize] as *const i32);
        let _total_count: i32 = (*h).total_count_;
        PopulationCost_131(_data, _total_count)
    });
}
pub unsafe fn CompareAndPushToQueue_132(
    mut out: *const brunsli_internal_enc_Histogram,
    mut cluster_size: *const i32,
    mut idx1: i32,
    mut idx2: i32,
    mut pairs: *mut CxxVector<brunsli_HistogramPair>,
) {
    if ((idx1) == (idx2)) {
        return;
    };
    if ((idx2) < (idx1)) {
        swap((&mut idx1).bind_lvalue(), (&mut idx2).bind_lvalue());
    }
    let mut store_pair: bool = false;
    let mut p: brunsli_HistogramPair = <brunsli_HistogramPair>::default();
    p.idx1 = (idx1 as usize);
    p.idx2 = (idx2 as usize);
    p.cost_diff = ((0.5_f64)
        * ({
            let _size_a: i32 = (*cluster_size.offset((idx1) as isize));
            let _size_b: i32 = (*cluster_size.offset((idx2) as isize));
            ClusterCostDiff_129(_size_a, _size_b)
        }));
    p.cost_diff -= (*out.offset((idx1) as isize)).bit_cost_;
    p.cost_diff -= (*out.offset((idx2) as isize)).bit_cost_;
    if (((*out.offset((idx1) as isize)).total_count_) == (0)) {
        p.cost_combo = (*out.offset((idx2) as isize)).bit_cost_;
        store_pair = true;
    } else if (((*out.offset((idx2) as isize)).total_count_) == (0)) {
        p.cost_combo = (*out.offset((idx1) as isize)).bit_cost_;
        store_pair = true;
    } else {
        let mut threshold: f64 = {
            temporary!(__tmp_0: f64 = ZeroInitialization::zero_init());
            if CxxVector::empty(((pairs).cast_const()).bind_lvalue_const()) {
                1e+99_f64
            } else {
                {
                    temporary!(__tmp_0 = 0_f64);
                    (*{
                        let __a: *const _ = (&mut __tmp_0);
                        let __b: *const _ =
                            (&mut (*CxxVector::element((pairs).bind_lvalue(), (0_usize)))
                                .cost_diff);
                        if LessThanComparable::is_less(
                            __a.bind_lvalue_const(),
                            __b.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    })
                }
            }
        };
        let mut combo: brunsli_internal_enc_Histogram = (*out.offset((idx1) as isize));
        brunsli_internal_enc_Histogram::AddHistogram(
            LvalueRef::bind(&raw mut combo),
            LvalueRef::bind(&(*out.offset((idx2) as isize))),
        );
        let mut cost_combo: f64 = PopulationCost_130(LvalueRef::bind(&combo));
        if ((cost_combo) < ((threshold) - (p.cost_diff))) {
            p.cost_combo = cost_combo;
            store_pair = true;
        }
    }
    if store_pair {
        p.cost_diff += p.cost_combo;
        if (!(CxxVector::empty(((pairs).cast_const()).bind_lvalue_const())))
            && ({
                let _p1: *const brunsli_HistogramPair =
                    &mut *CxxVector::front((pairs).bind_lvalue());
                operator_lt_128(LvalueRef::bind(_p1), LvalueRef::bind(&p))
            })
        {
            CxxVector::push_back(
                (pairs).bind_lvalue(),
                (&mut *CxxVector::front((pairs).bind_lvalue())).bind_lvalue_const(),
            );
            (*CxxVector::front((pairs).bind_lvalue())) = p;
        } else {
            CxxVector::push_back((pairs).bind_lvalue(), (&mut p).bind_lvalue_const());
        }
    }
}
pub unsafe fn HistogramCombine_133(
    mut out: *mut brunsli_internal_enc_Histogram,
    mut cluster_size: *mut i32,
    mut symbols: *mut u32,
    mut symbols_size: usize,
    mut max_clusters: usize,
) -> usize {
    let mut cost_diff_threshold: f64 = 0_f64;
    let mut min_cluster_size: usize = 1_usize;
    object!(clusters, (CxxVector<u64>), |clusters| {
        temporary!(__tmp_1: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((clusters), ());
            let mut __pos = CxxVector::<u64, CxxAllocator<u64>>::end((clusters).bind_lvalue());
            CxxVector::<u64, CxxAllocator<u64>>::insert_iterators(
                (clusters).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_1 = symbols)).bind_parameter_object(),
                (temporary!(__tmp_2 = symbols.offset((symbols_size) as isize)))
                    .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_3: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_3 = CxxVector::begin((&mut clusters).bind_lvalue())))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_4 = CxxVector::end((&mut clusters).bind_lvalue())))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut u64 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const u64;
                let __b = __at(__y) as *const u64;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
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
    {
        temporary!(__tmp_7: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::resize(
            (&mut clusters).bind_lvalue(),
            ((match (
                (temporary!(__tmp_6, {
                    let __it =
                        (temporary!(__tmp_7 = CxxVector::begin((&mut clusters).bind_lvalue())))
                            .bind_parameter_object()
                            .as_ptr();
                    let __last =
                        (temporary!(__tmp_8 = CxxVector::end((&mut clusters).bind_lvalue())))
                            .bind_parameter_object()
                            .as_ptr();
                    if Cpp17EqualityComparable::is_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        Constructor::construct((&raw mut __tmp_6), (__last.bind_rvalue(),));
                    } else {
                        Constructor::construct((&raw mut __tmp_6), (__it.bind_lvalue_const(),));
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection((&raw mut __tmp_6).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                PrefixIncrement::prefix_increment((&raw mut __tmp_6).bind_lvalue());
                                <u64 as AssignableFrom<_>>::assign_from(
                                    Indirection::indirection(
                                        (&raw mut __tmp_6).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment((&raw mut __tmp_6).bind_lvalue());
                    }
                }) as *const RandomAccessIterator<u64>),
                (&mut (CxxVector::begin((&mut clusters).bind_lvalue()))
                    as *const RandomAccessIterator<u64>),
            ) {
                (__tmp_5, __tmp_9) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_5).bind_lvalue_const(),
                        (__tmp_9).bind_lvalue_const(),
                    );
                    __r
                }
            }) as usize),
        )
    };
    object!(pairs, (CxxVector<brunsli_HistogramPair>), |pairs| {
        Constructor::construct((pairs), ())
    });
    CxxVector::reserve(
        (&mut pairs).bind_lvalue(),
        (((CxxVector::size((&mut clusters).bind_lvalue_const())).wrapping_mul(
            ((CxxVector::size((&mut clusters).bind_lvalue_const())).wrapping_add(1_usize)),
        ))
        .wrapping_div(2_usize)),
    );
    {
        let mut idx1: usize = 0_usize;
        'loop_: while ((idx1) < (CxxVector::size((&mut clusters).bind_lvalue_const()))) {
            'for_body: {
                {
                    let mut idx2: usize = (idx1).wrapping_add(1_usize);
                    'loop_: while ((idx2) < (CxxVector::size((&mut clusters).bind_lvalue_const())))
                    {
                        'for_body: {
                            ({
                                let _idx1: i32 =
                                    ((*CxxVector::element((&mut clusters).bind_lvalue(), (idx1)))
                                        as i32);
                                let _idx2: i32 =
                                    ((*CxxVector::element((&mut clusters).bind_lvalue(), (idx2)))
                                        as i32);
                                CompareAndPushToQueue_132(
                                    (out).cast_const(),
                                    (cluster_size).cast_const(),
                                    _idx1,
                                    _idx2,
                                    (&mut pairs as *mut CxxVector<brunsli_HistogramPair>),
                                )
                            });
                        }
                        idx2.prefix_inc();
                    }
                }
            }
            idx1.prefix_inc();
        }
    }
    'loop_: while ((CxxVector::size((&mut clusters).bind_lvalue_const())) > (min_cluster_size)) {
        if (((*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).cost_diff)
            >= (cost_diff_threshold))
        {
            cost_diff_threshold = 1e+99_f64;
            min_cluster_size = max_clusters;
            continue 'loop_;
        }
        let mut best_idx1: usize =
            (*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).idx1;
        let mut best_idx2: usize =
            (*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).idx2;
        ({
            let _other: *const brunsli_internal_enc_Histogram =
                &(*out.offset((best_idx2) as isize));
            brunsli_internal_enc_Histogram::AddHistogram(
                LvalueRef::bind(&raw mut (*out.offset((best_idx1) as isize))),
                LvalueRef::bind(_other),
            )
        });
        (*out.offset((best_idx1) as isize)).bit_cost_ =
            (*CxxVector::element((&mut pairs).bind_lvalue(), (0_usize))).cost_combo;
        (*cluster_size.offset((best_idx1) as isize)) +=
            (*cluster_size.offset((best_idx2) as isize));
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (symbols_size)) {
                'for_body: {
                    if (((*symbols.offset((i) as isize)) as usize) == (best_idx2)) {
                        (*symbols.offset((i) as isize)) = (best_idx1 as u32);
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut cluster: RandomAccessIterator<u64> =
                CxxVector::begin((&mut clusters).bind_lvalue());
            'loop_: while NotEqualComparable::is_not_equal(
                (&mut cluster).bind_lvalue_const(),
                (&mut (CxxVector::end((&mut clusters).bind_lvalue()))).bind_lvalue_const(),
            ) {
                'for_body: {
                    if (((*((Indirection::indirection((&mut cluster).bind_lvalue_const())).as_ptr()
                        as *mut u64)) as usize)
                        >= (best_idx2))
                    {
                        {
                            temporary!(__tmp_10: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
                            CxxVector::erase(
                                (&mut clusters).bind_lvalue(),
                                (temporary!(
                                    __tmp_10,
                                    Constructor::construct(
                                        (&raw mut __tmp_10),
                                        ((&mut cluster).bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object(),
                            )
                        };
                        break 'loop_;
                    }
                }
                PrefixIncrement::prefix_increment((&mut cluster).bind_lvalue()).as_ptr();
            }
        }
        let mut copy_to: RandomAccessIterator<brunsli_HistogramPair> =
            CxxVector::begin((&mut pairs).bind_lvalue());
        {
            let mut __begin3: RandomAccessIterator<brunsli_HistogramPair> =
                CxxVector::begin((&mut pairs).bind_lvalue());
            let mut __end3: RandomAccessIterator<brunsli_HistogramPair> =
                CxxVector::end((&mut pairs).bind_lvalue());
            'loop_: for _ in Iterator::new(
                (&mut __begin3).bind_lvalue(),
                (&mut __end3).bind_lvalue_const(),
            ) {
                let p: *const brunsli_HistogramPair =
                    &(*((Indirection::indirection((&mut __begin3).bind_lvalue_const())).as_ptr()
                        as *mut brunsli_HistogramPair));
                if (((((*p).idx1) == (best_idx1)) || (((*p).idx2) == (best_idx1)))
                    || (((*p).idx1) == (best_idx2)))
                    || (((*p).idx2) == (best_idx2))
                {
                    continue 'loop_;
                }
                if ({
                    let _p1: *const brunsli_HistogramPair =
                        &mut *CxxVector::front((&mut pairs).bind_lvalue());
                    operator_lt_128(LvalueRef::bind(_p1), LvalueRef::bind(p))
                }) {
                    let mut front: brunsli_HistogramPair =
                        (*CxxVector::front((&mut pairs).bind_lvalue()));
                    (*CxxVector::front((&mut pairs).bind_lvalue())) = (*p);
                    (*((Indirection::indirection((&mut copy_to).bind_lvalue_const())).as_ptr()
                        as *mut brunsli_HistogramPair)) = front;
                } else {
                    (*((Indirection::indirection((&mut copy_to).bind_lvalue_const())).as_ptr()
                        as *mut brunsli_HistogramPair)) = (*p);
                }
                PrefixIncrement::prefix_increment((&mut copy_to).bind_lvalue()).as_ptr();
            }
        }
        CxxVector::resize(
            (&mut pairs).bind_lvalue(),
            ((match ((&mut (CxxVector::begin((&mut pairs).bind_lvalue()))
                as *const RandomAccessIterator<brunsli_HistogramPair>),)
            {
                (__tmp_11,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut copy_to).bind_lvalue_const(),
                        (__tmp_11).bind_lvalue_const(),
                    );
                    __r
                }
            }) as usize),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut clusters).bind_lvalue_const()))) {
                'for_body: {
                    CompareAndPushToQueue_132(
                        (out).cast_const(),
                        (cluster_size).cast_const(),
                        (best_idx1 as i32),
                        ((*CxxVector::element((&mut clusters).bind_lvalue(), (i))) as i32),
                        (&mut pairs as *mut CxxVector<brunsli_HistogramPair>),
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return CxxVector::size((&mut clusters).bind_lvalue_const());
}
pub unsafe fn HistogramBitCostDistance_134(
    histogram: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
    candidate: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
) -> f64 {
    let histogram = (histogram.as_ptr() as *const brunsli_internal_enc_Histogram);
    let candidate = (candidate.as_ptr() as *const brunsli_internal_enc_Histogram);
    if (((*histogram).total_count_) == (0)) {
        return 0_f64;
    }
    let mut tmp: brunsli_internal_enc_Histogram = (*histogram);
    brunsli_internal_enc_Histogram::AddHistogram(
        LvalueRef::bind(&raw mut tmp),
        LvalueRef::bind(candidate),
    );
    return ((PopulationCost_130(LvalueRef::bind(&tmp))) - ((*candidate).bit_cost_));
}
pub unsafe fn HistogramRemap_135(
    mut in_: *const brunsli_internal_enc_Histogram,
    mut in_size: usize,
    mut out: *mut brunsli_internal_enc_Histogram,
    mut symbols: *mut u32,
) {
    object!(all_symbols, (CxxVector<i32>), |all_symbols| {
        temporary!(__tmp_12: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: *mut u32 = ZeroInitialization::zero_init());
        {
            Constructor::construct((all_symbols), ());
            let mut __pos = CxxVector::<i32, CxxAllocator<i32>>::end((all_symbols).bind_lvalue());
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (all_symbols).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_12 = symbols)).bind_parameter_object(),
                (temporary!(__tmp_13 = symbols.offset((in_size) as isize))).bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first =
                (temporary!(__tmp_14 = CxxVector::begin((&mut all_symbols).bind_lvalue())))
                    .bind_parameter_object()
                    .as_ptr();
            let __last = (temporary!(__tmp_15 = CxxVector::end((&mut all_symbols).bind_lvalue())))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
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
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::resize(
            (&mut all_symbols).bind_lvalue(),
            ((match (
                (temporary!(__tmp_17, {
                    let __it =
                        (temporary!(__tmp_18 = CxxVector::begin((&mut all_symbols).bind_lvalue())))
                            .bind_parameter_object()
                            .as_ptr();
                    let __last =
                        (temporary!(__tmp_19 = CxxVector::end((&mut all_symbols).bind_lvalue())))
                            .bind_parameter_object()
                            .as_ptr();
                    if Cpp17EqualityComparable::is_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        Constructor::construct((&raw mut __tmp_17), (__last.bind_rvalue(),));
                    } else {
                        Constructor::construct((&raw mut __tmp_17), (__it.bind_lvalue_const(),));
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            if !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection((&raw mut __tmp_17).bind_lvalue_const()),
                                Indirection::indirection(__it.bind_lvalue_const()),
                            ) {
                                PrefixIncrement::prefix_increment(
                                    (&raw mut __tmp_17).bind_lvalue(),
                                );
                                <i32 as AssignableFrom<_>>::assign_from(
                                    Indirection::indirection(
                                        (&raw mut __tmp_17).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment((&raw mut __tmp_17).bind_lvalue());
                    }
                }) as *const RandomAccessIterator<i32>),
                (&mut (CxxVector::begin((&mut all_symbols).bind_lvalue()))
                    as *const RandomAccessIterator<i32>),
            ) {
                (__tmp_16, __tmp_20) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_16).bind_lvalue_const(),
                        (__tmp_20).bind_lvalue_const(),
                    );
                    __r
                }
            }) as usize),
        )
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (in_size)) {
            'for_body: {
                let mut best_out: i32 = (if ((i) == (0_usize)) {
                    (*symbols.offset((0) as isize))
                } else {
                    (*symbols.offset(((i).wrapping_sub(1_usize)) as isize))
                } as i32);
                let mut best_bits: f64 = HistogramBitCostDistance_134(
                    LvalueRef::bind(&(*in_.offset((i) as isize))),
                    LvalueRef::bind(&(*out.offset((best_out) as isize))),
                );
                {
                    let mut __begin3: RandomAccessIterator<i32> =
                        CxxVector::begin((&mut all_symbols).bind_lvalue());
                    let mut __end3: RandomAccessIterator<i32> =
                        CxxVector::end((&mut all_symbols).bind_lvalue());
                    'loop_: for _ in Iterator::new(
                        (&mut __begin3).bind_lvalue(),
                        (&mut __end3).bind_lvalue_const(),
                    ) {
                        let mut k: i32 =
                            (*((Indirection::indirection((&mut __begin3).bind_lvalue_const()))
                                .as_ptr() as *mut i32));
                        let cur_bits: f64 = HistogramBitCostDistance_134(
                            LvalueRef::bind(&(*in_.offset((i) as isize))),
                            LvalueRef::bind(&(*out.offset((k) as isize))),
                        );
                        if ((cur_bits) < (best_bits)) {
                            best_bits = cur_bits;
                            best_out = k;
                        }
                    }
                }
                (*symbols.offset((i) as isize)) = (best_out as u32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut __begin2: RandomAccessIterator<i32> =
            CxxVector::begin((&mut all_symbols).bind_lvalue());
        let mut __end2: RandomAccessIterator<i32> =
            CxxVector::end((&mut all_symbols).bind_lvalue());
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut k: i32 = (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            brunsli_internal_enc_Histogram::Clear(LvalueRef::bind(
                &raw mut (*out.offset((k) as isize)),
            ));
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (in_size)) {
            'for_body: {
                ({
                    let _other: *const brunsli_internal_enc_Histogram =
                        &(*in_.offset((i) as isize));
                    brunsli_internal_enc_Histogram::AddHistogram(
                        LvalueRef::bind(
                            &raw mut (*out.offset((*symbols.offset((i) as isize)) as isize)),
                        ),
                        LvalueRef::bind(_other),
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn HistogramReindex_136(
    mut out: *mut CxxVector<brunsli_internal_enc_Histogram>,
    mut symbols: *mut CxxVector<u32>,
) {
    object!(tmp, (CxxVector<brunsli_internal_enc_Histogram>), |tmp| {
        Constructor::construct((tmp), ((out).bind_lvalue_const(),))
    });
    let mut new_index: Map<i32, (i32, i32)> = Map::new();
    let _dtor_new_index = DestroyGuard::new(&raw mut new_index);
    let mut next_index: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size(((symbols).cast_const()).bind_lvalue_const()))) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (&mut ((new_index)
                        .find(&((*CxxVector::element((symbols).bind_lvalue(), (i))) as i32))))
                        .bind_lvalue_const(),
                    (&mut ((new_index).end())).bind_lvalue_const(),
                ) {
                    (*(new_index).subscript_move(
                        (&mut ((*CxxVector::element((symbols).bind_lvalue(), (i))) as i32)),
                        || 0_i32,
                    )) = next_index;
                    (*CxxVector::element((out).bind_lvalue(), (next_index as usize))) =
                        (*CxxVector::element(
                            (&mut tmp).bind_lvalue(),
                            ((*CxxVector::element((symbols).bind_lvalue(), (i))) as usize),
                        ));
                    next_index.prefix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    CxxVector::resize((out).bind_lvalue(), (next_index as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size(((symbols).cast_const()).bind_lvalue_const()))) {
            'for_body: {
                (*CxxVector::element((symbols).bind_lvalue(), (i))) =
                    ((*(new_index).subscript_move(
                        (&mut ((*CxxVector::element((symbols).bind_lvalue(), (i))) as i32)),
                        || 0_i32,
                    )) as u32);
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn ClusterHistograms_137(
    in_: LvalueRef<Const<CxxVector<brunsli_internal_enc_Histogram>>>,
    mut num_contexts: usize,
    mut num_blocks: usize,
    block_group_offsets: ParameterObject<CxxVector<u64>>,
    mut max_histograms: usize,
    mut out: *mut CxxVector<brunsli_internal_enc_Histogram>,
    mut histogram_symbols: *mut CxxVector<u32>,
) {
    let block_group_offsets = (block_group_offsets.as_ptr() as *const CxxVector<u64>);
    let in_ = (in_.as_ptr() as *const CxxVector<brunsli_internal_enc_Histogram>);
    let in_size: usize = (num_contexts).wrapping_mul(num_blocks);
    object!(cluster_size, (CxxVector<i32>), |cluster_size| {
        Constructor::construct((cluster_size), ((in_size), (&mut (1)).bind_lvalue_const()))
    });
    CxxVector::resize((out).bind_lvalue(), (in_size));
    CxxVector::resize((histogram_symbols).bind_lvalue(), (in_size));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (in_size)) {
            'for_body: {
                (*CxxVector::element((out).bind_lvalue(), (i))) =
                    (*CxxVector::element_const((in_).bind_lvalue_const(), (i)));
                (*CxxVector::element((out).bind_lvalue(), (i))).bit_cost_ = PopulationCost_130(
                    LvalueRef::bind(&(*CxxVector::element_const((in_).bind_lvalue_const(), (i)))),
                );
                (*CxxVector::element((histogram_symbols).bind_lvalue(), (i))) = (i as u32);
            }
            i.prefix_inc();
        }
    }
    if ((num_contexts) > (1_usize)) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (num_blocks)) {
                'for_body: {
                    ({
                        let _symbols: *mut u32 = (&mut (*CxxVector::element(
                            (histogram_symbols).bind_lvalue(),
                            ((i).wrapping_mul(num_contexts)),
                        )) as *mut u32);
                        let _symbols_size: usize = num_contexts;
                        HistogramCombine_133(
                            (&mut (*CxxVector::element((out).bind_lvalue(), (0_usize)))
                                as *mut brunsli_internal_enc_Histogram),
                            (&mut (*CxxVector::element(
                                (&mut cluster_size).bind_lvalue(),
                                (0_usize),
                            )) as *mut i32),
                            _symbols,
                            _symbols_size,
                            max_histograms,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    };
    let mut num_clusters: usize = 0_usize;
    if ((CxxVector::size((block_group_offsets).bind_lvalue_const())) > (1_usize)) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((block_group_offsets).bind_lvalue_const()))) {
                'for_body: {
                    let mut offset: usize = ((*CxxVector::element_const(
                        (block_group_offsets).bind_lvalue_const(),
                        (i),
                    ))
                    .wrapping_mul((num_contexts as u64))
                        as usize);
                    let mut next_offset: usize = (if (((i).wrapping_add(1_usize))
                        < (CxxVector::size((block_group_offsets).bind_lvalue_const())))
                    {
                        (*CxxVector::element_const(
                            (block_group_offsets).bind_lvalue_const(),
                            ((i).wrapping_add(1_usize)),
                        ))
                        .wrapping_mul((num_contexts as u64))
                    } else {
                        (in_size as u64)
                    } as usize);
                    let mut length: usize = (next_offset).wrapping_sub(offset);
                    let mut nclusters: usize = HistogramCombine_133(
                        (&mut (*CxxVector::element((out).bind_lvalue(), (0_usize)))
                            as *mut brunsli_internal_enc_Histogram),
                        (&mut (*CxxVector::element((&mut cluster_size).bind_lvalue(), (0_usize)))
                            as *mut i32),
                        (&mut (*CxxVector::element((histogram_symbols).bind_lvalue(), (offset)))
                            as *mut u32),
                        length,
                        max_histograms,
                    );
                    if ((nclusters) >= (2_usize))
                        && ((nclusters)
                            < (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kMinClustersForHistogramRemap_138,
                            )))
                    {
                        ({
                            let _in_: *const brunsli_internal_enc_Histogram =
                                (&(*CxxVector::element_const((in_).bind_lvalue_const(), (offset)))
                                    as *const brunsli_internal_enc_Histogram);
                            let _symbols: *mut u32 = (&mut (*CxxVector::element(
                                (histogram_symbols).bind_lvalue(),
                                (offset),
                            )) as *mut u32);
                            HistogramRemap_135(
                                _in_,
                                length,
                                (&mut (*CxxVector::element((out).bind_lvalue(), (0_usize)))
                                    as *mut brunsli_internal_enc_Histogram),
                                _symbols,
                            )
                        });
                    }
                    num_clusters = (num_clusters).wrapping_add(nclusters);
                }
                i.prefix_inc();
            }
        }
    }
    if ((CxxVector::size((block_group_offsets).bind_lvalue_const())) <= (1_usize))
        || ((num_clusters) > (max_histograms))
    {
        num_clusters = HistogramCombine_133(
            (&mut (*CxxVector::element((out).bind_lvalue(), (0_usize)))
                as *mut brunsli_internal_enc_Histogram),
            (&mut (*CxxVector::element((&mut cluster_size).bind_lvalue(), (0_usize))) as *mut i32),
            (&mut (*CxxVector::element((histogram_symbols).bind_lvalue(), (0_usize))) as *mut u32),
            in_size,
            max_histograms,
        );
        if ((num_clusters) >= (2_usize))
            && ((num_clusters)
                < (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut kMinClustersForHistogramRemap_138,
                )))
        {
            HistogramRemap_135(
                (&(*CxxVector::element_const((in_).bind_lvalue_const(), (0_usize)))
                    as *const brunsli_internal_enc_Histogram),
                in_size,
                (&mut (*CxxVector::element((out).bind_lvalue(), (0_usize)))
                    as *mut brunsli_internal_enc_Histogram),
                (&mut (*CxxVector::element((histogram_symbols).bind_lvalue(), (0_usize)))
                    as *mut u32),
            );
        }
    }
    HistogramReindex_136(out, histogram_symbols);
}
static mut kMinClustersForHistogramRemap_138: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 24_usize });
pub type brunsli_JpegReadMode = u32;
pub const brunsli_JpegReadMode_JPEG_READ_HEADER: brunsli_JpegReadMode = 0;
pub const brunsli_JpegReadMode_JPEG_READ_TABLES: brunsli_JpegReadMode = 1;
pub const brunsli_JpegReadMode_JPEG_READ_ALL: brunsli_JpegReadMode = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_internal_enc_ComponentMeta {
    pub context_offset: usize,
    pub approx_total_nonzeros: usize,
    pub h_samp: i32,
    pub v_samp: i32,
    pub context_bits: i32,
    pub ac_stride: i32,
    pub dc_stride: i32,
    pub b_stride: i32,
    pub width_in_blocks: i32,
    pub height_in_blocks: i32,
    pub ac_coeffs: *const i16,
    pub dc_prediction_errors: *mut i16,
    pub block_state: *mut u8,
    pub num_zeros: [i32; 64],
    pub quant: [i32; 64],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_internal_enc_Histogram {
    pub data_: [i32; 18],
    pub total_count_: i32,
    pub bit_cost_: f64,
}
impl brunsli_internal_enc_Histogram {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write([0_i32; 18]);
        (&raw mut (*this).total_count_).write(0_i32);
        (&raw mut (*this).bit_cost_).write(0_f64);
        brunsli_internal_enc_Histogram::Clear(LvalueRef::bind(this));
    }
}
static mut kMaxNumberOfHistograms_139: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 256_usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_enc_EntropyCodes {
    clustered_: CxxVector<brunsli_internal_enc_Histogram>,
    context_map_: CxxVector<u32>,
    ans_tables_: CxxVector<brunsli_ANSTable>,
}
impl brunsli_internal_enc_EntropyCodes {
    pub unsafe fn constructor_1(
        this: *mut Self,
        histograms: LvalueRef<Const<CxxVector<brunsli_internal_enc_Histogram>>>,
        mut num_bands: usize,
        offsets: LvalueRef<Const<CxxVector<u64>>>,
    ) {
        let histograms = (histograms.as_ptr() as *const CxxVector<brunsli_internal_enc_Histogram>);
        let offsets = (offsets.as_ptr() as *const CxxVector<u64>);
        Constructor::construct((&raw mut (*this).clustered_), ());
        Constructor::construct((&raw mut (*this).context_map_), ());
        Constructor::construct((&raw mut (*this).ans_tables_), ());
        {
            temporary!(__tmp_21: CxxVector<u64> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_21,
                    Constructor::construct((&raw mut __tmp_21), ((offsets).bind_lvalue_const(),))
                );
                let _out: *mut CxxVector<brunsli_internal_enc_Histogram> =
                    (&mut (*this).clustered_ as *mut CxxVector<brunsli_internal_enc_Histogram>);
                let _histogram_symbols: *mut CxxVector<u32> =
                    (&mut (*this).context_map_ as *mut CxxVector<u32>);
                ClusterHistograms_137(
                    LvalueRef::bind(histograms),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83)),
                    num_bands,
                    ParameterObject::bind(&mut __tmp_21),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxNumberOfHistograms_139)),
                    _out,
                    _histogram_symbols,
                )
            })
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_enc_EntropyCodes>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_enc_EntropyCodes);
        Constructor::construct(
            (&raw mut (*this).clustered_),
            ((&mut (*_a0).clustered_).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).context_map_),
            ((&mut (*_a0).context_map_).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).ans_tables_),
            ((&mut (*_a0).ans_tables_).bind_rvalue(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_enc_EntropySource {
    num_bands_: usize,
    histograms_: CxxVector<brunsli_internal_enc_Histogram>,
}
impl brunsli_internal_enc_EntropySource {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).num_bands_).write(0_usize);
        Constructor::construct((&raw mut (*this).histograms_), ());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_enc_EntropySource>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_enc_EntropySource);
        (&raw mut (*this).num_bands_).write((*_a0).num_bands_);
        Constructor::construct(
            (&raw mut (*this).histograms_),
            ((&mut (*_a0).histograms_).bind_rvalue(),),
        );
    }
}
static mut kSlackForOneBlock_140: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 1024_usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct brunsli_internal_enc_DataStream_CodeWord {
    pub context: u32,
    pub value: u16,
    pub code: u8,
    pub nbits: u8,
}
impl brunsli_internal_enc_DataStream_CodeWord {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_enc_DataStream_CodeWord {
    fn default() -> Self {
        unsafe {
            brunsli_internal_enc_DataStream_CodeWord {
                context: 0_u32,
                value: 0_u16,
                code: 0_u8,
                nbits: 0_u8,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_enc_DataStream {
    pos_: i32,
    bw_pos_: i32,
    ac_pos0_: i32,
    ac_pos1_: i32,
    low_: u32,
    high_: u32,
    bw_val_: u32,
    bw_bitpos_: i32,
    code_words_: CxxVector<brunsli_internal_enc_DataStream_CodeWord>,
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pos_).write(3);
        (&raw mut (*this).bw_pos_).write(0);
        (&raw mut (*this).ac_pos0_).write(1);
        (&raw mut (*this).ac_pos1_).write(2);
        (&raw mut (*this).low_).write(0_u32);
        (&raw mut (*this).high_).write((!0 as u32));
        (&raw mut (*this).bw_val_).write(0_u32);
        (&raw mut (*this).bw_bitpos_).write(0);
        Constructor::construct((&raw mut (*this).code_words_), ());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<brunsli_internal_enc_DataStream>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_enc_DataStream);
        (&raw mut (*this).pos_).write((*_a0).pos_);
        (&raw mut (*this).bw_pos_).write((*_a0).bw_pos_);
        (&raw mut (*this).ac_pos0_).write((*_a0).ac_pos0_);
        (&raw mut (*this).ac_pos1_).write((*_a0).ac_pos1_);
        (&raw mut (*this).low_).write((*_a0).low_);
        (&raw mut (*this).high_).write((*_a0).high_);
        (&raw mut (*this).bw_val_).write((*_a0).bw_val_);
        (&raw mut (*this).bw_bitpos_).write((*_a0).bw_bitpos_);
        Constructor::construct(
            (&raw mut (*this).code_words_),
            ((&mut (*_a0).code_words_).bind_rvalue(),),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_enc_State {
    pub entropy_source: brunsli_internal_enc_EntropySource,
    pub entropy_codes: *mut brunsli_internal_enc_EntropyCodes,
    pub data_stream_dc: brunsli_internal_enc_DataStream,
    pub data_stream_ac: brunsli_internal_enc_DataStream,
    pub meta: CxxVector<brunsli_internal_enc_ComponentMeta>,
    pub num_contexts: usize,
    pub use_legacy_context_model: bool,
}
impl brunsli_internal_enc_State {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_internal_enc_State>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_enc_State);
        brunsli_internal_enc_EntropySource::constructor_4(
            &raw mut (*this).entropy_source,
            RvalueRef::bind(&mut (*_a0).entropy_source),
        );
        (&raw mut (*this).entropy_codes).write((*_a0).entropy_codes);
        brunsli_internal_enc_DataStream::constructor_4(
            &raw mut (*this).data_stream_dc,
            RvalueRef::bind(&mut (*_a0).data_stream_dc),
        );
        brunsli_internal_enc_DataStream::constructor_4(
            &raw mut (*this).data_stream_ac,
            RvalueRef::bind(&mut (*_a0).data_stream_ac),
        );
        Constructor::construct((&raw mut (*this).meta), ((&mut (*_a0).meta).bind_rvalue(),));
        (&raw mut (*this).num_contexts).write((*_a0).num_contexts);
        (&raw mut (*this).use_legacy_context_model).write((*_a0).use_legacy_context_model);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        brunsli_internal_enc_EntropySource::constructor_1(&raw mut (*this).entropy_source);
        (&raw mut (*this).entropy_codes).write(std::ptr::null_mut());
        brunsli_internal_enc_DataStream::constructor_1(&raw mut (*this).data_stream_dc);
        brunsli_internal_enc_DataStream::constructor_1(&raw mut (*this).data_stream_ac);
        Constructor::construct((&raw mut (*this).meta), ());
        (&raw mut (*this).num_contexts).write(0_usize);
        (&raw mut (*this).use_legacy_context_model).write(false);
    }
}
pub static mut kNumDirectCodes_141: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut kBrotliQuality_142: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 6 });
pub static mut kBrotliWindowBits_143: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 18 });
pub unsafe fn EstimateAuxDataSize_144(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> usize {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut size: usize = ((((CxxVector::size((&(*jpg).marker_order).bind_lvalue_const()))
        .wrapping_add(
            (272_usize).wrapping_mul(CxxVector::size((&(*jpg).huffman_code).bind_lvalue_const())),
        ))
    .wrapping_add(
        (7_usize).wrapping_mul(CxxVector::size((&(*jpg).scan_info).bind_lvalue_const())),
    ))
    .wrapping_add(16_usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).scan_info).bind_lvalue_const()))) {
            'for_body: {
                size = ((size as u64).wrapping_add(
                    ((7_usize).wrapping_mul(CxxVector::size(
                        (&(*CxxVector::element_const(
                            (&(*jpg).scan_info).bind_lvalue_const(),
                            (i),
                        ))
                        .reset_points)
                            .bind_lvalue_const(),
                    )) as u64),
                )) as usize;
                size = ((size as u64).wrapping_add(
                    ((7_usize).wrapping_mul(CxxVector::size(
                        (&(*CxxVector::element_const(
                            (&(*jpg).scan_info).bind_lvalue_const(),
                            (i),
                        ))
                        .extra_zero_runs)
                            .bind_lvalue_const(),
                    )) as u64),
                )) as usize;
            }
            i.prefix_inc();
        }
    }
    let mut nsize: usize = if (*jpg).has_zero_padding_bit {
        CxxVector::size((&(*jpg).padding_bits).bind_lvalue_const())
    } else {
        0_usize
    };
    size = (size).wrapping_add((((nsize).wrapping_add(43_usize)) >> (3)));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).inter_marker_data).bind_lvalue_const()))) {
            'for_body: {
                size = ((size as u64).wrapping_add(
                    ((5_usize).wrapping_add(CxxVector::size(
                        (&*CxxVector::element_const(
                            (&(*jpg).inter_marker_data).bind_lvalue_const(),
                            (i),
                        ))
                            .bind_lvalue_const(),
                    )) as u64),
                )) as usize;
            }
            i.prefix_inc();
        }
    }
    return size;
}
pub unsafe fn GetMaximumBrunsliEncodedSize_145(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> usize {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut hdr_size: usize = (((1) << (20)) as usize);
    hdr_size = (hdr_size).wrapping_add(EstimateAuxDataSize_144(LvalueRef::bind(jpg)));
    {
        let mut __begin1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::begin_const((&(*jpg).app_data).bind_lvalue_const());
        let mut __end1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::end_const((&(*jpg).app_data).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let data: *const CxxVector<u8> =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const CxxVector<u8>));
            hdr_size = ((hdr_size as u64)
                .wrapping_add((CxxVector::size((data).bind_lvalue_const()) as u64)))
                as usize;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::begin_const((&(*jpg).com_data).bind_lvalue_const());
        let mut __end1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::end_const((&(*jpg).com_data).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let data: *const CxxVector<u8> =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const CxxVector<u8>));
            hdr_size = ((hdr_size as u64)
                .wrapping_add((CxxVector::size((data).bind_lvalue_const()) as u64)))
                as usize;
        }
    }
    hdr_size = ((hdr_size as u64)
        .wrapping_add((CxxVector::size((&(*jpg).tail_data).bind_lvalue_const()) as u64)))
        as usize;
    let mut num_pixels: usize = ((((*jpg).width) * ((*jpg).height)) as usize)
        .wrapping_mul(CxxVector::size((&(*jpg).components).bind_lvalue_const()));
    return (((num_pixels as f64) * (1.2_f64)) as usize).wrapping_add(hdr_size);
}
pub unsafe fn Base128Size_146(mut val: usize) -> usize {
    let mut size: usize = 1_usize;
    'loop_: while ((val) >= (128_usize)) {
        'for_body: {
            size.prefix_inc();
        }
        val >>= 7;
    }
    return size;
}
pub unsafe fn EncodeBase128_147(mut val: usize, mut data: *mut u8) -> usize {
    let mut len: usize = 0_usize;
    let mut __do_while = true;
    'loop_: while __do_while || ((val) > (0_usize)) {
        __do_while = false;
        (*data.offset((len.postfix_inc()) as isize)) = ((((val) & (127_usize))
            | ((if ((val) >= (128_usize)) { 128 } else { 0 }) as usize))
            as u8);
        val >>= 7;
    }
    return len;
}
pub unsafe fn EncodeBase128Fix_148(mut val: usize, mut len: usize, mut data: *mut u8) {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                (*(data.postfix_inc())) = ((((val) & (127_usize))
                    | ((if (((i).wrapping_add(1_usize)) < (len)) {
                        128
                    } else {
                        0
                    }) as usize)) as u8);
                val >>= 7;
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn TransformApp0Marker_149(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: *mut CxxVector<u8>,
) -> bool {
    let s = (s.as_ptr() as *const CxxVector<u8>);
    if ((CxxVector::size((s).bind_lvalue_const())) != (17_usize)) {
        return false;
    }
    if (({
        let sa = core::slice::from_raw_parts(
            (CxxVector::data_const((s).bind_lvalue_const()) as *const ::libc::c_void) as *const u8,
            (9_usize),
        );
        let sb = core::slice::from_raw_parts(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe0_62)).as_ptr()
                as *const ::libc::c_void) as *const u8,
            (9_usize),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0))
    {
        return false;
    }
    if ((((((*CxxVector::element_const((s).bind_lvalue_const(), (9_usize))) as i32) == (1))
        || (((*CxxVector::element_const((s).bind_lvalue_const(), (9_usize))) as i32) == (2)))
        && (((*CxxVector::element_const((s).bind_lvalue_const(), (10_usize))) as i32) < (4)))
        && (((*CxxVector::element_const((s).bind_lvalue_const(), (15_usize))) as i32) == (0)))
        && (((*CxxVector::element_const((s).bind_lvalue_const(), (16_usize))) as i32) == (0))
    {
        let x_dens_hi: u8 = (*CxxVector::element_const((s).bind_lvalue_const(), (11_usize)));
        let x_dens_lo: u8 = (*CxxVector::element_const((s).bind_lvalue_const(), (12_usize)));
        let mut x_dens: i32 = (((x_dens_hi as i32) << (8)) + (x_dens_lo as i32));
        let y_dens_hi: u8 = (*CxxVector::element_const((s).bind_lvalue_const(), (13_usize)));
        let y_dens_lo: u8 = (*CxxVector::element_const((s).bind_lvalue_const(), (14_usize)));
        let mut y_dens: i32 = (((y_dens_hi as i32) << (8)) + (y_dens_lo as i32));
        let mut density_ix: i32 = -1_i32;
        {
            let mut k: usize = 0_usize;
            'loop_: while ((k)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxApp0Densities_45)))
            {
                'for_body: {
                    if ((x_dens)
                        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kApp0Densities_46))[(k)]
                            as i32))
                        && ((y_dens) == (x_dens))
                    {
                        density_ix = (k as i32);
                    }
                }
                k.prefix_inc();
            }
        }
        if ((density_ix) >= (0)) {
            let mut app0_status: u8 =
                ((((((*CxxVector::element_const((s).bind_lvalue_const(), (9_usize))) as i32)
                    - (1))
                    | (((*CxxVector::element_const((s).bind_lvalue_const(), (10_usize))) as i32)
                        << (1)))
                    | ((density_ix) << (3))) as u8);
            {
                temporary!(__tmp_22: CxxVector<u8> = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (out).bind_lvalue(),
                    (temporary!(
                        __tmp_22,
                        Constructor::construct((&raw mut __tmp_22), ((1_usize),))
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
            (*CxxVector::at((out).bind_lvalue(), (0_usize))) = app0_status;
            return true;
        }
    }
    return false;
}
pub unsafe fn TransformApp2Marker_150(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: *mut CxxVector<u8>,
) -> bool {
    let s = (s.as_ptr() as *const CxxVector<u8>);
    if (((CxxVector::size((s).bind_lvalue_const())) == (3161_usize))
        && (!({
            let sa = core::slice::from_raw_parts(
                (CxxVector::data_const((s).bind_lvalue_const()) as *const ::libc::c_void)
                    as *const u8,
                (84_usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe2_63)).as_ptr()
                    as *const ::libc::c_void) as *const u8,
                (84_usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0)))
        && (!({
            let sa = core::slice::from_raw_parts(
                (CxxVector::data_const((s).bind_lvalue_const()).offset((85) as isize)
                    as *const ::libc::c_void) as *const u8,
                (((3161) - (85)) as usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe2_63))
                    .as_ptr()
                    .offset((85) as isize) as *const ::libc::c_void) as *const u8,
                (((3161) - (85)) as usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code),
            ((2_usize),)
        ));
        (*CxxVector::element((&mut code).bind_lvalue(), (0_usize))) = 128_u8;
        (*CxxVector::element((&mut code).bind_lvalue(), (1_usize))) =
            (*CxxVector::element_const((s).bind_lvalue_const(), (84_usize)));
        CopyAssignable::copy_assign((out).bind_lvalue(), (&mut code).bind_lvalue_const()).as_ptr();
        return true;
    }
    return false;
}
pub unsafe fn TransformApp12Marker_151(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: *mut CxxVector<u8>,
) -> bool {
    let s = (s.as_ptr() as *const CxxVector<u8>);
    if (((CxxVector::size((s).bind_lvalue_const())) == (18_usize))
        && (!({
            let sa = core::slice::from_raw_parts(
                (CxxVector::data_const((s).bind_lvalue_const()) as *const ::libc::c_void)
                    as *const u8,
                (15_usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xec_64)).as_ptr()
                    as *const ::libc::c_void) as *const u8,
                (15_usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0)))
        && (!({
            let sa = core::slice::from_raw_parts(
                (CxxVector::data_const((s).bind_lvalue_const()).offset((16) as isize)
                    as *const ::libc::c_void) as *const u8,
                (((18) - (16)) as usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xec_64))
                    .as_ptr()
                    .offset((16) as isize) as *const ::libc::c_void) as *const u8,
                (((18) - (16)) as usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code),
            ((2_usize),)
        ));
        (*CxxVector::element((&mut code).bind_lvalue(), (0_usize))) = 129_u8;
        (*CxxVector::element((&mut code).bind_lvalue(), (1_usize))) =
            (*CxxVector::element_const((s).bind_lvalue_const(), (15_usize)));
        CopyAssignable::copy_assign((out).bind_lvalue(), (&mut code).bind_lvalue_const()).as_ptr();
        return true;
    }
    return false;
}
pub unsafe fn TransformApp14Marker_152(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: *mut CxxVector<u8>,
) -> bool {
    let s = (s.as_ptr() as *const CxxVector<u8>);
    if (((CxxVector::size((s).bind_lvalue_const())) == (15_usize))
        && (!({
            let sa = core::slice::from_raw_parts(
                ((&(*CxxVector::element_const((s).bind_lvalue_const(), (0_usize))) as *const u8)
                    as *const ::libc::c_void) as *const u8,
                (10_usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xee_65)).as_ptr()
                    as *const ::libc::c_void) as *const u8,
                (10_usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0)))
        && (!({
            let sa = core::slice::from_raw_parts(
                ((&(*CxxVector::element_const((s).bind_lvalue_const(), (11_usize))) as *const u8)
                    as *const ::libc::c_void) as *const u8,
                (((15) - (11)) as usize),
            );
            let sb = core::slice::from_raw_parts(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xee_65))
                    .as_ptr()
                    .offset((11) as isize) as *const ::libc::c_void) as *const u8,
                (((15) - (11)) as usize),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        } != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code),
            ((2_usize),)
        ));
        (*CxxVector::element((&mut code).bind_lvalue(), (0_usize))) = 130_u8;
        (*CxxVector::element((&mut code).bind_lvalue(), (1_usize))) =
            (*CxxVector::element_const((s).bind_lvalue_const(), (10_usize)));
        CopyAssignable::copy_assign((out).bind_lvalue(), (&mut code).bind_lvalue_const()).as_ptr();
        return true;
    }
    return false;
}
pub unsafe fn TransformAppMarker_153(
    __return: *mut CxxVector<u8>,
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut transformed_marker_count: *mut usize,
) {
    let s = (s.as_ptr() as *const CxxVector<u8>);
    object!(out, (CxxVector<u8>), |out| Constructor::construct(
        (out),
        ()
    ));
    if TransformApp0Marker_149(LvalueRef::bind(s), (&mut out as *mut CxxVector<u8>)) {
        (*transformed_marker_count).postfix_inc();
        Constructor::construct((__return), ((&mut out).bind_rvalue(),));
        return;
    }
    if TransformApp2Marker_150(LvalueRef::bind(s), (&mut out as *mut CxxVector<u8>)) {
        (*transformed_marker_count).postfix_inc();
        Constructor::construct((__return), ((&mut out).bind_rvalue(),));
        return;
    }
    if TransformApp12Marker_151(LvalueRef::bind(s), (&mut out as *mut CxxVector<u8>)) {
        (*transformed_marker_count).postfix_inc();
        Constructor::construct((__return), ((&mut out).bind_rvalue(),));
        return;
    }
    if TransformApp14Marker_152(LvalueRef::bind(s), (&mut out as *mut CxxVector<u8>)) {
        (*transformed_marker_count).postfix_inc();
        Constructor::construct((__return), ((&mut out).bind_rvalue(),));
        return;
    }
    Constructor::construct((__return), ((s).bind_lvalue_const(),));
    return;
}
pub unsafe fn GetQuantTableId_154(
    q: LvalueRef<Const<brunsli_JPEGQuantTable>>,
    mut is_chroma: bool,
    mut dst: *mut u8,
) -> i32 {
    let q = (q.as_ptr() as *const brunsli_JPEGQuantTable);
    {
        let mut j: i32 = 0;
        'loop_: while ((j)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockQuantTables_47)))
        {
            'for_body: {
                let mut match_found: bool = true;
                {
                    let mut k: i32 = 0;
                    'loop_: while (match_found)
                        && ((k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                    {
                        'for_body: {
                            if (((&(*q)).values[(k as usize)])
                                != ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kStockQuantizationTables_48,
                                ))[(is_chroma) as usize][(j) as usize]
                                    [(k) as usize] as i32))
                            {
                                match_found = false;
                            }
                        }
                        k.prefix_inc();
                    }
                }
                if match_found {
                    return j;
                }
            }
            j.prefix_inc();
        }
    }
    return ((((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockQuantTables_47)) as u32)
        .wrapping_add(FindBestMatrix_119(
            (&(&(*q)).values[(0_usize)] as *const i32),
            is_chroma,
            dst,
        ))) as i32);
}
pub unsafe fn EncodeVarint_155(mut n: i32, mut max_bits: i32, mut storage: *mut brunsli_Storage) {
    let mut b: i32 = 0_i32;
    if !((n) < ((1) << (max_bits))) {
        BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 215, c"EncodeVarint".as_ptr());
        'loop_: while true {}
    };
    b = 0;
    'loop_: while ((n) != (0)) && ((b) < (max_bits)) {
        'for_body: {
            if (((b) + (1)) != (max_bits)) {
                WriteBits_120(1_usize, 1_u64, storage);
            }
            WriteBits_120(1_usize, (((n) & (1)) as u64), storage);
            n >>= 1;
        }
        b.prefix_inc();
    }
    if ((b) < (max_bits)) {
        WriteBits_120(1_usize, 0_u64, storage);
    }
}
pub unsafe fn EncodeLimitedVarint_156(
    mut bits: usize,
    mut nbits: i32,
    mut max_symbols: i32,
    mut storage: *mut brunsli_Storage,
) {
    let mask: usize = ((1_usize) << (nbits)).wrapping_sub(1_usize);
    {
        let mut b: i32 = 0;
        'loop_: while ((b) < (max_symbols)) {
            'for_body: {
                WriteBits_120(1_usize, (((bits) != (0_usize)) as u64), storage);
                if ((bits) == (0_usize)) {
                    break 'loop_;
                }
                WriteBits_120((nbits as usize), (((bits) & (mask)) as u64), storage);
                bits >>= nbits;
            }
            b.prefix_inc();
        }
    }
}
pub unsafe fn EncodeQuantTables_157(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut storage: *mut brunsli_Storage,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    if (CxxVector::empty((&(*jpg).quant).bind_lvalue_const()))
        || ((CxxVector::size((&(*jpg).quant).bind_lvalue_const())) > (4_usize))
    {
        return false;
    }
    WriteBits_120(
        2_usize,
        ((CxxVector::size((&(*jpg).quant).bind_lvalue_const())).wrapping_sub(1_usize) as u64),
        storage,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).quant).bind_lvalue_const()))) {
            'for_body: {
                let q: *const brunsli_JPEGQuantTable =
                    &(*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i)));
                {
                    let mut k: i32 = 0;
                    'loop_: while ((k)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                    {
                        'for_body: {
                            let j: i32 = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kJPEGNaturalOrder_13,
                            ))[(k) as usize] as i32);
                            if (((&(*q)).values[(j as usize)]) == (0)) {
                                return false;
                            }
                        }
                        k.prefix_inc();
                    }
                }
                let mut quant_approx: [u8; 64] = [0_u8; 64];
                let code: i32 = GetQuantTableId_154(
                    LvalueRef::bind(q),
                    ((i) > (0_usize)),
                    quant_approx.as_mut_ptr(),
                );
                WriteBits_120(
                    1_usize,
                    (((code)
                        >= (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kNumStockQuantTables_47,
                        ))) as u64),
                    storage,
                );
                if ((code)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockQuantTables_47)))
                {
                    WriteBits_120(3_usize, (code as u64), storage);
                } else {
                    let mut q_factor: usize = (((code)
                        - (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockQuantTables_47)))
                        as usize);
                    if !((q_factor)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut kQFactorLimit_117)))
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_encode.cc".as_ptr(),
                            264,
                            c"EncodeQuantTables".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    WriteBits_120(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kQFactorBits_116)),
                        (q_factor as u64),
                        storage,
                    );
                    let mut last_diff: i32 = 0;
                    {
                        let mut k: i32 = 0;
                        'loop_: while ((k)
                            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                        {
                            'for_body: {
                                let j: i32 = ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kJPEGNaturalOrder_13,
                                ))[(k) as usize]
                                    as i32);
                                let new_diff: i32 = (((&(*q)).values[(j as usize)])
                                    - (quant_approx[(j) as usize] as i32));
                                let mut diff: i32 = ((new_diff) - (last_diff));
                                last_diff = new_diff;
                                WriteBits_120(1_usize, (((diff) != (0)) as u64), storage);
                                if (diff != 0) {
                                    WriteBits_120(1_usize, (((diff) < (0)) as u64), storage);
                                    if ((diff) < (0)) {
                                        diff = -diff;
                                    }
                                    diff -= 1;
                                    if ((diff) > (65535)) {
                                        return false;
                                    }
                                    EncodeVarint_155(diff, 16, storage);
                                }
                            }
                            k.prefix_inc();
                        }
                    }
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                WriteBits_120(
                    2_usize,
                    ((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                        .quant_idx as u64),
                    storage,
                );
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn EncodeHuffmanCode_158(
    huff: LvalueRef<Const<brunsli_JPEGHuffmanCode>>,
    mut is_known_last: bool,
    mut storage: *mut brunsli_Storage,
) -> bool {
    let huff = (huff.as_ptr() as *const brunsli_JPEGHuffmanCode);
    WriteBits_120(2_usize, ((((*huff).slot_id) & (15)) as u64), storage);
    WriteBits_120(1_usize, ((((*huff).slot_id) >> (4)) as u64), storage);
    if !(is_known_last) {
        WriteBits_120(1_usize, ((*huff).is_last as u64), storage);
    } else if !((*huff).is_last) {
        return false;
    }
    let mut is_dc_table: i32 = (((((*huff).slot_id) >> (4)) == (0)) as i32);
    let mut total_count: i32 = 0;
    let mut space: i32 =
        ((1) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)));
    let mut max_len: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7));
    let mut max_count: i32 = if (is_dc_table != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegDCAlphabetSize_9))
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8))
    };
    let mut found_match: i32 = 0;
    let mut stock_table_idx: i32 = 0;
    if (is_dc_table != 0) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockDCHuffmanCodes_53)))
                && (!(found_match != 0))
            {
                'for_body: {
                    if (({
                        let sa = core::slice::from_raw_parts(
                            ((&(&(*huff)).counts[(1_usize)] as *const i32) as *const ::libc::c_void)
                                as *const u8,
                            (::std::mem::size_of::<[i32; 16]>()),
                        );
                        let sb = core::slice::from_raw_parts(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kStockDCHuffmanCodeCounts_54,
                            ))[(i) as usize]
                                .as_ptr() as *const ::libc::c_void)
                                as *const u8,
                            (::std::mem::size_of::<[i32; 16]>()),
                        );
                        let mut diff = 0_i32;
                        for (x, y) in sa.iter().zip(sb.iter()) {
                            if x != y {
                                diff = (*x as i32) - (*y as i32);
                                break;
                            }
                        }
                        diff
                    }) == (0))
                        && (({
                            let sa = core::slice::from_raw_parts(
                                ((&(&(*huff)).values[(0_usize)] as *const i32)
                                    as *const ::libc::c_void)
                                    as *const u8,
                                (::std::mem::size_of::<[i32; 13]>()),
                            );
                            let sb = core::slice::from_raw_parts(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kStockDCHuffmanCodeValues_55,
                                ))[(i) as usize]
                                    .as_ptr()
                                    as *const ::libc::c_void)
                                    as *const u8,
                                (::std::mem::size_of::<[i32; 13]>()),
                            );
                            let mut diff = 0_i32;
                            for (x, y) in sa.iter().zip(sb.iter()) {
                                if x != y {
                                    diff = (*x as i32) - (*y as i32);
                                    break;
                                }
                            }
                            diff
                        }) == (0))
                    {
                        found_match = 1;
                        stock_table_idx = i;
                    }
                }
                i.prefix_inc();
            }
        }
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while ((i)
                < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumStockACHuffmanCodes_56)))
                && (!(found_match != 0))
            {
                'for_body: {
                    if (({
                        let sa = core::slice::from_raw_parts(
                            ((&(&(*huff)).counts[(1_usize)] as *const i32) as *const ::libc::c_void)
                                as *const u8,
                            (::std::mem::size_of::<[i32; 16]>()),
                        );
                        let sb = core::slice::from_raw_parts(
                            ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kStockACHuffmanCodeCounts_57,
                            ))[(i) as usize]
                                .as_ptr() as *const ::libc::c_void)
                                as *const u8,
                            (::std::mem::size_of::<[i32; 16]>()),
                        );
                        let mut diff = 0_i32;
                        for (x, y) in sa.iter().zip(sb.iter()) {
                            if x != y {
                                diff = (*x as i32) - (*y as i32);
                                break;
                            }
                        }
                        diff
                    }) == (0))
                        && (({
                            let sa = core::slice::from_raw_parts(
                                ((&(&(*huff)).values[(0_usize)] as *const i32)
                                    as *const ::libc::c_void)
                                    as *const u8,
                                (::std::mem::size_of::<[i32; 163]>()),
                            );
                            let sb = core::slice::from_raw_parts(
                                ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kStockACHuffmanCodeValues_59,
                                ))[(i) as usize]
                                    .as_ptr()
                                    as *const ::libc::c_void)
                                    as *const u8,
                                (::std::mem::size_of::<[i32; 163]>()),
                            );
                            let mut diff = 0_i32;
                            for (x, y) in sa.iter().zip(sb.iter()) {
                                if x != y {
                                    diff = (*x as i32) - (*y as i32);
                                    break;
                                }
                            }
                            diff
                        }) == (0))
                    {
                        found_match = 1;
                        stock_table_idx = i;
                    }
                }
                i.prefix_inc();
            }
        }
    }
    WriteBits_120(1_usize, (found_match as u64), storage);
    if (found_match != 0) {
        WriteBits_120(1_usize, (stock_table_idx as u64), storage);
        return true;
    }
    'loop_: while ((max_len) > (0)) && (((&(*huff)).counts[(max_len as usize)]) == (0)) {
        max_len.prefix_dec();
    }
    if (((&(*huff)).counts[(0_usize)]) != (0)) || ((max_len) == (0)) {
        return false;
    }
    WriteBits_120(4_usize, (((max_len) - (1)) as u64), storage);
    space -= ((1)
        << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7))
            - (max_len)));
    {
        let mut i: i32 = 1;
        'loop_: while ((i) <= (max_len)) {
            'for_body: {
                let mut count: i32 =
                    (((&(*huff)).counts[(i as usize)]) - (if ((i) == (max_len)) { 1 } else { 0 }));
                let mut count_limit: i32 = {
                    temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_23 = ((max_count) - (total_count)));
                        temporary!(
                            __tmp_24 = ((space)
                                >> ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kJpegHuffmanMaxBitLength_7
                                )) - (i)))
                        );
                        (*{
                            let __a: *const _ = (&mut __tmp_23);
                            let __b: *const _ = (&mut __tmp_24);
                            if LessThanComparable::is_less(
                                __b.bind_lvalue_const(),
                                __a.bind_lvalue_const(),
                            ) {
                                __b
                            } else {
                                __a
                            }
                        })
                    }
                };
                if ((count) > (count_limit)) {
                    {}
                    return false;
                }
                if ((count_limit) > (0)) {
                    let mut nbits: i32 = ((Log2FloorNonZero_74((count_limit as u32))) + (1));
                    WriteBits_120((nbits as usize), (count as u64), storage);
                    total_count += count;
                    space -= ((count)
                        * ((1)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kJpegHuffmanMaxBitLength_7,
                            )) - (i))));
                }
            }
            i.prefix_inc();
        }
    }
    if (((&(*huff)).values[(total_count as usize)])
        != (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8)))
    {
        return false;
    }
    object!(p, brunsli_PermutationCoder::constructor_1());
    {
        temporary!(__tmp_26: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_29: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: CxxVector<u8> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_25,
                if (is_dc_table != 0) {
                    {
                        Constructor::construct((&raw mut __tmp_25), ());
                        let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                            (&raw mut __tmp_25).bind_lvalue(),
                        );
                        CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                            (&raw mut __tmp_25).bind_lvalue(),
                            ParameterObject::bind(&raw mut __pos),
                            (temporary!(
                                __tmp_26 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDefaultDCValues_60
                                ))
                                .as_ptr()
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_27 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDefaultDCValues_60
                                ))
                                .as_ptr()
                                .add(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kDefaultDCValues_60
                                    ))
                                    .len()
                                )
                            ))
                            .bind_parameter_object(),
                        );
                    };
                } else {
                    {
                        Constructor::construct((&raw mut __tmp_25), ());
                        let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                            (&raw mut __tmp_25).bind_lvalue(),
                        );
                        CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                            (&raw mut __tmp_25).bind_lvalue(),
                            ParameterObject::bind(&raw mut __pos),
                            (temporary!(
                                __tmp_28 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDefaultACValues_61
                                ))
                                .as_ptr()
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_29 = (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDefaultACValues_61
                                ))
                                .as_ptr()
                                .add(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kDefaultACValues_61
                                    ))
                                    .len()
                                )
                            ))
                            .bind_parameter_object(),
                        );
                    };
                }
            );
            brunsli_PermutationCoder::Init(
                LvalueRef::bind(&raw mut p),
                ParameterObject::bind(&mut __tmp_25),
            )
        })
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (total_count)) {
            'for_body: {
                let val: i32 = (&(*huff)).values[(i as usize)];
                let mut code: i32 = 0_i32;
                let mut nbits: i32 = 0_i32;
                if !(brunsli_PermutationCoder::RemoveValue(
                    LvalueRef::bind(&raw mut p),
                    (val as u8),
                    (&mut code as *mut i32),
                    (&mut nbits as *mut i32),
                )) {
                    return false;
                }
                EncodeLimitedVarint_156((code as usize), 2, (((nbits) + (1)) >> (1)), storage);
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn EncodeScanInfo_159(
    si: LvalueRef<Const<brunsli_JPEGScanInfo>>,
    mut storage: *mut brunsli_Storage,
) -> bool {
    let si = (si.as_ptr() as *const brunsli_JPEGScanInfo);
    WriteBits_120(6_usize, ((*si).Ss as u64), storage);
    WriteBits_120(6_usize, ((*si).Se as u64), storage);
    WriteBits_120(4_usize, ((*si).Ah as u64), storage);
    WriteBits_120(4_usize, ((*si).Al as u64), storage);
    WriteBits_120(
        2_usize,
        (((*si).num_components).wrapping_sub(1_usize) as u64),
        storage,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*si).num_components)) {
            'for_body: {
                let csi: *const brunsli_JPEGComponentScanInfo = &(&(*si)).components[(i)];
                WriteBits_120(2_usize, ((*csi).comp_idx as u64), storage);
                WriteBits_120(2_usize, ((*csi).dc_tbl_idx as u64), storage);
                WriteBits_120(2_usize, ((*csi).ac_tbl_idx as u64), storage);
            }
            i.prefix_inc();
        }
    }
    let mut last_block_idx: i32 = -1_i32;
    {
        let mut __begin1: RandomAccessIterator<i32> =
            CxxVector::begin_const((&(*si).reset_points).bind_lvalue_const());
        let mut __end1: RandomAccessIterator<i32> =
            CxxVector::end_const((&(*si).reset_points).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let block_idx: *const i32 =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const i32));
            WriteBits_120(1_usize, 1_u64, storage);
            if !((*block_idx) >= ((last_block_idx) + (1))) {
                BrunsliDumpAndAbort_79(
                    c"brunsli_encode.cc".as_ptr(),
                    391,
                    c"EncodeScanInfo".as_ptr(),
                );
                'loop_: while true {}
            };
            EncodeVarint_155((((*block_idx) - (last_block_idx)) - (1)), 28, storage);
            last_block_idx = (*block_idx);
        }
    }
    WriteBits_120(1_usize, 0_u64, storage);
    last_block_idx = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*si).extra_zero_runs).bind_lvalue_const()))) {
            'for_body: {
                let mut block_idx: i32 =
                    (*CxxVector::element_const((&(*si).extra_zero_runs).bind_lvalue_const(), (i)))
                        .block_idx;
                let mut num: i32 =
                    (*CxxVector::element_const((&(*si).extra_zero_runs).bind_lvalue_const(), (i)))
                        .num_extra_zero_runs;
                if !((block_idx) >= (last_block_idx)) {
                    BrunsliDumpAndAbort_79(
                        c"brunsli_encode.cc".as_ptr(),
                        401,
                        c"EncodeScanInfo".as_ptr(),
                    );
                    'loop_: while true {}
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while ((j) < (num)) {
                        'for_body: {
                            WriteBits_120(1_usize, 1_u64, storage);
                            EncodeVarint_155(((block_idx) - (last_block_idx)), 28, storage);
                            last_block_idx = block_idx;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    WriteBits_120(1_usize, 0_u64, storage);
    return true;
}
pub unsafe fn MatchComponentIds_160(
    comps: LvalueRef<Const<CxxVector<brunsli_JPEGComponent>>>,
) -> i32 {
    let comps = (comps.as_ptr() as *const CxxVector<brunsli_JPEGComponent>);
    if ((CxxVector::size((comps).bind_lvalue_const())) == (1_usize))
        && (((*CxxVector::element_const((comps).bind_lvalue_const(), (0_usize))).id) == (1))
    {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsGray_50));
    }
    if ((CxxVector::size((comps).bind_lvalue_const())) == (3_usize)) {
        if ((((*CxxVector::element_const((comps).bind_lvalue_const(), (0_usize))).id) == (1))
            && (((*CxxVector::element_const((comps).bind_lvalue_const(), (1_usize))).id) == (2)))
            && (((*CxxVector::element_const((comps).bind_lvalue_const(), (2_usize))).id) == (3))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIds123_49));
        } else if ((((*CxxVector::element_const((comps).bind_lvalue_const(), (0_usize))).id)
            == (('R' as libc::c_char) as i32))
            && (((*CxxVector::element_const((comps).bind_lvalue_const(), (1_usize))).id)
                == (('G' as libc::c_char) as i32)))
            && (((*CxxVector::element_const((comps).bind_lvalue_const(), (2_usize))).id)
                == (('B' as libc::c_char) as i32))
        {
            return (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsRGB_51));
        }
    }
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsCustom_52));
}
pub unsafe fn JumpToByteBoundary_161(mut storage: *mut brunsli_Storage) {
    let mut nbits: i32 = ((((*storage).pos) & (7_usize)) as i32);
    if ((nbits) > (0)) {
        WriteBits_120((((8) - (nbits)) as usize), 0_u64, storage);
    }
}
pub unsafe fn EncodeAuxData_162(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut storage: *mut brunsli_Storage,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    if (CxxVector::empty((&(*jpg).marker_order).bind_lvalue_const()))
        || (((*CxxVector::back_const((&(*jpg).marker_order).bind_lvalue_const())) as i32) != (217))
    {
        return false;
    }
    let mut have_dri: bool = false;
    let mut num_scans: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).marker_order).bind_lvalue_const()))) {
            'for_body: {
                let mut marker: u8 =
                    (*CxxVector::element_const((&(*jpg).marker_order).bind_lvalue_const(), (i)));
                if ((marker as i32) < (192)) {
                    return false;
                }
                WriteBits_120(6_usize, (((marker as i32) - (192)) as u64), storage);
                if ((marker as i32) == (221)) {
                    have_dri = true;
                }
                if ((marker as i32) == (218)) {
                    num_scans.prefix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    if have_dri {
        WriteBits_120(16_usize, ((*jpg).restart_interval as u64), storage);
    }
    if !((CxxVector::size((&(*jpg).huffman_code).bind_lvalue_const()))
        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDHTMarkers_10)) as usize))
    {
        BrunsliDumpAndAbort_79(
            c"brunsli_encode.cc".as_ptr(),
            453,
            c"EncodeAuxData".as_ptr(),
        );
        'loop_: while true {}
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).huffman_code).bind_lvalue_const()))) {
            'for_body: {
                let is_known_last: bool = (((i).wrapping_add(1_usize))
                    == (CxxVector::size((&(*jpg).huffman_code).bind_lvalue_const())));
                WriteBits_120(1_usize, (is_known_last as u64), storage);
                if !(EncodeHuffmanCode_158(
                    LvalueRef::bind(
                        &(*CxxVector::element_const(
                            (&(*jpg).huffman_code).bind_lvalue_const(),
                            (i),
                        )),
                    ),
                    is_known_last,
                    storage,
                )) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    if ((num_scans) != (CxxVector::size((&(*jpg).scan_info).bind_lvalue_const()))) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).scan_info).bind_lvalue_const()))) {
            'for_body: {
                if !(EncodeScanInfo_159(
                    LvalueRef::bind(
                        &(*CxxVector::element_const((&(*jpg).scan_info).bind_lvalue_const(), (i))),
                    ),
                    storage,
                )) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    WriteBits_120(
        2_usize,
        ((CxxVector::size((&(*jpg).quant).bind_lvalue_const())).wrapping_sub(1_usize) as u64),
        storage,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).quant).bind_lvalue_const()))) {
            'for_body: {
                WriteBits_120(
                    2_usize,
                    ((*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i))).index
                        as u64),
                    storage,
                );
                if ((i)
                    != ((CxxVector::size((&(*jpg).quant).bind_lvalue_const()))
                        .wrapping_sub(1_usize)))
                {
                    WriteBits_120(
                        1_usize,
                        ((*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i)))
                            .is_last as u64),
                        storage,
                    );
                } else if !((*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i)))
                    .is_last)
                {
                    return false;
                }
                WriteBits_120(
                    4_usize,
                    ((*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i))).precision
                        as u64),
                    storage,
                );
            }
            i.prefix_inc();
        }
    }
    let mut comp_ids: i32 = MatchComponentIds_160(LvalueRef::bind(&(*jpg).components));
    WriteBits_120(2_usize, (comp_ids as u64), storage);
    if ((comp_ids) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsCustom_52))) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&(*jpg).components).bind_lvalue_const()))) {
                'for_body: {
                    WriteBits_120(
                        8_usize,
                        ((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                            .id as u64),
                        storage,
                    );
                }
                i.prefix_inc();
            }
        }
    }
    let mut nsize: usize = if (*jpg).has_zero_padding_bit {
        CxxVector::size((&(*jpg).padding_bits).bind_lvalue_const())
    } else {
        0_usize
    };
    if ((nsize) > (PaddingBitsLimit_17(LvalueRef::bind(jpg)) as usize)) {
        return false;
    }
    EncodeLimitedVarint_156(nsize, 8, 4, storage);
    if ((nsize) > (0_usize)) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (nsize)) {
                'for_body: {
                    WriteBits_120(
                        1_usize,
                        ((*CxxVector::element_const(
                            (&(*jpg).padding_bits).bind_lvalue_const(),
                            (i),
                        )) as u64),
                        storage,
                    );
                }
                i.prefix_inc();
            }
        }
    }
    JumpToByteBoundary_161(storage);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).inter_marker_data).bind_lvalue_const()))) {
            'for_body: {
                let s: *const CxxVector<u8> = &(*CxxVector::element_const(
                    (&(*jpg).inter_marker_data).bind_lvalue_const(),
                    (i),
                ));
                let mut buffer: [u8; 10] = [0_u8; 10];
                let mut len: usize = EncodeBase128_147(
                    CxxVector::size((s).bind_lvalue_const()),
                    buffer.as_mut_ptr(),
                );
                brunsli_Storage::AppendBytes(
                    LvalueRef::bind(&raw mut (*storage)),
                    (buffer.as_mut_ptr()).cast_const(),
                    len,
                );
                ({
                    let _src: *const u8 = CxxVector::data_const((s).bind_lvalue_const());
                    let _len: usize = CxxVector::size((s).bind_lvalue_const());
                    brunsli_Storage::AppendBytes(LvalueRef::bind(&raw mut (*storage)), _src, _len)
                });
            }
            i.prefix_inc();
        }
    }
    return true;
}
impl brunsli_internal_enc_Histogram {}
impl brunsli_internal_enc_Histogram {
    pub unsafe fn Clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_Histogram);
        {
            let mut __tmp_30 = { ((*this).data_.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_30) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[i32; 18]>()) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_30)
        };
        (*this).total_count_ = 0;
    }
}
impl brunsli_internal_enc_Histogram {
    pub unsafe fn AddHistogram(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_Histogram);
        let other = (other.as_ptr() as *const brunsli_internal_enc_Histogram);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (18)) {
                'for_body: {
                    (*this).data_[(i) as usize] += (*other).data_[(i) as usize];
                }
                i.prefix_inc();
            }
        }
        (*this).total_count_ += (*other).total_count_;
    }
}
impl brunsli_internal_enc_Histogram {
    pub unsafe fn Add(this: LvalueRef<Self>, mut val: usize) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_Histogram);
        if !((val) < (18_usize)) {
            BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 522, c"Add".as_ptr());
            'loop_: while true {}
        };
        (*this).data_[(val)].prefix_inc();
        (*this).total_count_.prefix_inc();
    }
}
impl brunsli_internal_enc_Histogram {
    pub unsafe fn Merge(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_Histogram);
        let other = (other.as_ptr() as *const brunsli_internal_enc_Histogram);
        if (((*other).total_count_) == (0)) {
            return;
        }
        (*this).total_count_ += (*other).total_count_;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (18_usize)) {
                'for_body: {
                    (*this).data_[(i)] += (*other).data_[(i)];
                }
                i.prefix_inc();
            }
        }
    }
}
pub unsafe fn ComputeCoeffOrder_163(num_zeros: LvalueRef<Const<[i32; 64]>>, mut order: *mut u32) {
    let num_zeros = (num_zeros.as_ptr() as *const [i32; 64]);
    object!(pos_and_val, (CxxVector<(i32, i32)>), |pos_and_val| {
        Constructor::construct(
            (pos_and_val),
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                (*CxxVector::element((&mut pos_and_val).bind_lvalue(), (i as usize))).0 = i;
                (*CxxVector::element((&mut pos_and_val).bind_lvalue(), (i as usize))).1 =
                    (&(*num_zeros))[((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kJPEGNaturalOrder_13,
                    ))[(i) as usize] as usize)];
            }
            i.prefix_inc();
        }
    }
    stable_sort((& mut (CxxVector::begin((& mut pos_and_val ).bind_lvalue()) )).bind_parameter_object(), (& mut (CxxVector::end((& mut pos_and_val ).bind_lvalue()) )).bind_parameter_object(), (& mut (FnPtr::<fn(LvalueRef<Const<(i32, i32) >>,LvalueRef<Const<(i32, i32) >>,) -> bool >::new ( | a: LvalueRef<Const<(i32, i32) >>, b: LvalueRef<Const<(i32, i32) >>, | -> bool { unsafe { let a = (a.as_ptr() as *const (i32, i32) ); let b = (b.as_ptr() as *const (i32, i32) ); return ( ( (( * a ) ).1 ) < ( (( * b ) ).1 ) ) ;
} } ) )).bind_parameter_object()) ;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
        {
            'for_body: {
                (*order.offset((i) as isize)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                        [((*CxxVector::element((&mut pos_and_val).bind_lvalue(), (i))).0) as usize];
            }
            i.prefix_inc();
        }
    }
}
impl brunsli_internal_enc_EntropySource {
    pub unsafe fn Resize(this: LvalueRef<Self>, mut num_bands: usize) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_EntropySource);
        (*this).num_bands_ = num_bands;
        CxxVector::resize(
            (&mut (*this).histograms_).bind_lvalue(),
            ((num_bands).wrapping_mul(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83)),
            )),
        );
    }
}
impl brunsli_internal_enc_EntropySource {
    pub unsafe fn AddCode(this: LvalueRef<Self>, mut code: usize, mut histo_ix: usize) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_EntropySource);
        brunsli_internal_enc_Histogram::Add(
            LvalueRef::bind(
                &raw mut (*CxxVector::element(
                    (&mut (*this).histograms_).bind_lvalue(),
                    (histo_ix),
                )),
            ),
            code,
        );
    }
}
impl brunsli_internal_enc_EntropySource {
    pub unsafe fn Finish(
        this: LvalueRef<Self>,
        __return: *mut Option<Box<brunsli_internal_enc_EntropyCodes>>,
        offsets: LvalueRef<Const<CxxVector<u64>>>,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_EntropySource);
        let offsets = (offsets.as_ptr() as *const CxxVector<u64>);
        object!(
            histograms,
            (CxxVector<brunsli_internal_enc_Histogram>),
            |histograms| Constructor::construct((histograms), ())
        );
        Swappable::swap(
            (&mut histograms).bind_lvalue(),
            (&mut (*this).histograms_).bind_lvalue(),
        );
        __return.write(Some(Box::from_raw(
            ({
                let __p: *mut brunsli_internal_enc_EntropyCodes =
                    Box::leak(Box::new(<brunsli_internal_enc_EntropyCodes>::zero_init()));
                brunsli_internal_enc_EntropyCodes::constructor_1(
                    __p,
                    LvalueRef::bind(&histograms),
                    (*this).num_bands_,
                    LvalueRef::bind(offsets),
                );
                __p
            }),
        )));
        return;
    }
}
impl brunsli_internal_enc_EntropySource {
    pub unsafe fn Merge(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<brunsli_internal_enc_EntropySource>>,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_EntropySource);
        let other = (other.as_ptr() as *const brunsli_internal_enc_EntropySource);
        if !((CxxVector::size((&mut (*this).histograms_).bind_lvalue_const()))
            >= (CxxVector::size((&(*other).histograms_).bind_lvalue_const())))
        {
            BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 568, c"Merge".as_ptr());
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&(*other).histograms_).bind_lvalue_const()))) {
                'for_body: {
                    ({
                        let _other: *const brunsli_internal_enc_Histogram =
                            &(*CxxVector::element_const(
                                (&(*other).histograms_).bind_lvalue_const(),
                                (i),
                            ));
                        brunsli_internal_enc_Histogram::Merge(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element(
                                    (&mut (*this).histograms_).bind_lvalue(),
                                    (i),
                                )),
                            ),
                            LvalueRef::bind(_other),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
}
impl brunsli_internal_enc_EntropyCodes {}
impl brunsli_internal_enc_EntropyCodes {
    pub unsafe fn EncodeContextMap(
        this: LvalueRef<Const<Self>>,
        mut storage: *mut brunsli_Storage,
    ) {
        let this = (this.as_ptr() as *const brunsli_internal_enc_EntropyCodes);
        ({
            let _context_map: *const CxxVector<u32> = &(*this).context_map_;
            let _num_clusters: usize = CxxVector::size((&(*this).clustered_).bind_lvalue_const());
            EncodeContextMap_164(LvalueRef::bind(_context_map), _num_clusters, storage)
        });
    }
}
impl brunsli_internal_enc_EntropyCodes {
    pub unsafe fn BuildAndStoreEntropyCodes(
        this: LvalueRef<Self>,
        mut storage: *mut brunsli_Storage,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_EntropyCodes);
        CxxVector::resize(
            (&mut (*this).ans_tables_).bind_lvalue(),
            (CxxVector::size((&mut (*this).clustered_).bind_lvalue_const())),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((&mut (*this).clustered_).bind_lvalue_const()))) {
                'for_body: {
                    ({
                        let _histogram: *const i32 = (&mut (*CxxVector::element(
                            (&mut (*this).clustered_).bind_lvalue(),
                            (i),
                        ))
                        .data_[(0) as usize]
                            as *mut i32)
                            .cast_const();
                        let _table: *mut brunsli_ANSTable = (&mut (*CxxVector::element(
                            (&mut (*this).ans_tables_).bind_lvalue(),
                            (i),
                        ))
                            as *mut brunsli_ANSTable);
                        BuildAndStoreANSEncodingData_123(_histogram, _table, storage)
                    });
                }
                i.prefix_inc();
            }
        }
    }
}
impl brunsli_internal_enc_EntropyCodes {
    pub unsafe fn GetANSTable(
        this: LvalueRef<Const<Self>>,
        mut context: i32,
    ) -> *const brunsli_ANSTable {
        let this = (this.as_ptr() as *const brunsli_internal_enc_EntropyCodes);
        let entropy_ix: i32 = ((*CxxVector::element_const(
            (&(*this).context_map_).bind_lvalue_const(),
            (context as usize),
        )) as i32);
        return (&(*CxxVector::element_const(
            (&(*this).ans_tables_).bind_lvalue_const(),
            (entropy_ix as usize),
        )) as *const brunsli_ANSTable);
    }
}
impl brunsli_internal_enc_DataStream {}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn Resize(this: LvalueRef<Self>, mut max_num_code_words: usize) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        CxxVector::resize(
            (&mut (*this).code_words_).bind_lvalue(),
            (max_num_code_words),
        );
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn ResizeForBlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        if ((((*this).pos_ as usize)
            .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kSlackForOneBlock_140))))
            > (CxxVector::size((&mut (*this).code_words_).bind_lvalue_const())))
        {
            let new_size: usize = (((*std::cell::LazyCell::force_mut(&mut *&raw mut kGrowMult_165))
                * ((CxxVector::capacity((&mut (*this).code_words_).bind_lvalue_const())) as f64))
                as usize)
                .wrapping_add(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kSlackForOneBlock_140)),
                );
            CxxVector::resize((&mut (*this).code_words_).bind_lvalue(), (new_size));
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn AddCode(
        this: LvalueRef<Self>,
        mut code: usize,
        mut band: usize,
        mut context: usize,
        mut s: *mut brunsli_internal_enc_EntropySource,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        let mut histo_ix: usize = ((band)
            .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83))))
        .wrapping_add(context);
        let mut word: brunsli_internal_enc_DataStream_CodeWord =
            <brunsli_internal_enc_DataStream_CodeWord>::default();
        word.context = (histo_ix as u32);
        word.code = ((code as u32) as u8);
        word.nbits = 0_u8;
        word.value = 0_u16;
        if !(((*this).pos_ as usize)
            < (CxxVector::size((&mut (*this).code_words_).bind_lvalue_const())))
        {
            BrunsliDumpAndAbort_79(c"brunsli_encode.cc".as_ptr(), 631, c"AddCode".as_ptr());
            'loop_: while true {}
        };
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).pos_.postfix_inc() as usize),
        )) = word;
        brunsli_internal_enc_EntropySource::AddCode(LvalueRef::bind(&raw mut (*s)), code, histo_ix);
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn AddBits(this: LvalueRef<Self>, mut nbits: i32, mut bits: i32) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        (*this).bw_val_ |= (((bits) << ((*this).bw_bitpos_)) as u32);
        (*this).bw_bitpos_ += nbits;
        if (((*this).bw_bitpos_) > (16)) {
            let mut word: brunsli_internal_enc_DataStream_CodeWord =
                <brunsli_internal_enc_DataStream_CodeWord>::default();
            word.context = 0_u32;
            word.code = 0_u8;
            word.nbits = 16_u8;
            word.value = ((((*this).bw_val_) & (65535_u32)) as u16);
            (*CxxVector::element(
                (&mut (*this).code_words_).bind_lvalue(),
                ((*this).bw_pos_ as usize),
            )) = word;
            (*this).bw_pos_ = (*this).pos_;
            (*this).pos_.prefix_inc();
            (*this).bw_val_ >>= 16;
            (*this).bw_bitpos_ -= 16;
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn FlushArithmeticCoder(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).ac_pos0_ as usize),
        ))
        .value = ((((*this).high_) >> (16)) as u16);
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).ac_pos1_ as usize),
        ))
        .value = ((((*this).high_) & (65535_u32)) as u16);
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).ac_pos0_ as usize),
        ))
        .nbits = 16_u8;
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).ac_pos1_ as usize),
        ))
        .nbits = 16_u8;
        (*this).low_ = 0_u32;
        (*this).high_ = (!0 as u32);
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn FlushBitWriter(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).bw_pos_ as usize),
        ))
        .nbits = 16_u8;
        (*CxxVector::element(
            (&mut (*this).code_words_).bind_lvalue(),
            ((*this).bw_pos_ as usize),
        ))
        .value = ((((*this).bw_val_) & (65535_u32)) as u16);
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn AddBit(this: LvalueRef<Self>, p: *mut brunsli_Prob, mut bit: i32) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        let prob: u8 = brunsli_Prob::get_proba(LvalueRef::bind(&raw const (*(p).cast_const())));
        brunsli_Prob::Add(LvalueRef::bind(&raw mut (*p)), bit);
        let diff: u32 = ((*this).high_).wrapping_sub((*this).low_);
        let split: u32 = ((((*this).low_ as u64)
            .wrapping_add((((diff as u64).wrapping_mul((prob as u64))) >> (8))))
            as u32);
        if (bit != 0) {
            (*this).low_ = (split).wrapping_add(1_u32);
        } else {
            (*this).high_ = split;
        }
        if (((((*this).low_) ^ ((*this).high_)) >> (16)) == (0_u32)) {
            (*CxxVector::element(
                (&mut (*this).code_words_).bind_lvalue(),
                ((*this).ac_pos0_ as usize),
            ))
            .value = ((((*this).high_) >> (16)) as u16);
            (*CxxVector::element(
                (&mut (*this).code_words_).bind_lvalue(),
                ((*this).ac_pos0_ as usize),
            ))
            .nbits = 16_u8;
            (*this).ac_pos0_ = (*this).ac_pos1_;
            (*this).ac_pos1_ = (*this).pos_;
            (*this).pos_.prefix_inc();
            (*this).low_ <<= 16;
            (*this).high_ <<= 16;
            (*this).high_ |= 65535_u32;
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub unsafe fn EncodeCodeWords(
        this: LvalueRef<Self>,
        mut s: *mut brunsli_internal_enc_EntropyCodes,
        mut storage: *mut brunsli_Storage,
    ) {
        let this = (this.as_ptr() as *mut brunsli_internal_enc_DataStream);
        brunsli_internal_enc_DataStream::FlushBitWriter(LvalueRef::bind(this));
        brunsli_internal_enc_DataStream::FlushArithmeticCoder(LvalueRef::bind(this));
        let mut ans: brunsli_ANSCoder = <brunsli_ANSCoder>::default();
        {
            let mut i: i32 = (((*this).pos_) - (1));
            'loop_: while ((i) >= (0)) {
                'for_body: {
                    let word: *mut brunsli_internal_enc_DataStream_CodeWord =
                        (&mut (*CxxVector::element(
                            (&mut (*this).code_words_).bind_lvalue(),
                            (i as usize),
                        ))
                            as *mut brunsli_internal_enc_DataStream_CodeWord);
                    if (((*word).nbits as i32) == (0)) {
                        let info: brunsli_ANSEncSymbolInfo =
                            (*brunsli_internal_enc_EntropyCodes::GetANSTable(
                                LvalueRef::bind(&raw const (*(s).cast_const())),
                                ((*word).context as i32),
                            ))
                            .info_[((*word).code) as usize];
                        (*word).value = (brunsli_ANSCoder::PutSymbol(
                            LvalueRef::bind(&raw mut ans),
                            info,
                            (&mut (*word).nbits as *mut u8),
                        ) as u16);
                    }
                }
                i.prefix_dec();
            }
        }
        let state: u32 = brunsli_ANSCoder::GetState(LvalueRef::bind(&raw const ans));
        let mut out: *mut u16 = ((*storage).data as *mut u16);
        let mut out_start: *const u16 = (out).cast_const();
        BrunsliUnalignedWrite16_67(
            (out.postfix_inc() as *mut ::libc::c_void),
            (((state) >> (16)) as u16),
        );
        BrunsliUnalignedWrite16_67((out.postfix_inc() as *mut ::libc::c_void), (state as u16));
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).pos_)) {
                'for_body: {
                    let word: *const brunsli_internal_enc_DataStream_CodeWord =
                        &(*CxxVector::element(
                            (&mut (*this).code_words_).bind_lvalue(),
                            (i as usize),
                        ));
                    if ((*word).nbits != 0) {
                        BrunsliUnalignedWrite16_67(
                            (out.postfix_inc() as *mut ::libc::c_void),
                            (*word).value,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        (*storage).pos = ((*storage).pos).wrapping_add(
            (((((out as usize)
                .wrapping_sub(out_start as usize)
                .cast_signed()
                / ::std::mem::size_of::<u16>().cast_signed()) as i64)
                * (16_i64)) as usize),
        );
    }
}
pub unsafe fn EncodeNumNonzeros_166(
    mut val: usize,
    mut p: *mut brunsli_Prob,
    mut data_stream: *mut brunsli_internal_enc_DataStream,
) {
    if !((val)
        < (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroBits_84)))
            as usize))
    {
        BrunsliDumpAndAbort_79(
            c"brunsli_encode.cc".as_ptr(),
            719,
            c"EncodeNumNonzeros".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut bst: *mut brunsli_Prob = p.offset(-((1) as isize));
    let mut ctx: usize = 1_usize;
    {
        let mut mask: usize = (((1)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroBits_84))
                .wrapping_sub(1_usize))) as usize);
        'loop_: while ((mask) != (0_usize)) {
            'for_body: {
                let bit: i32 = ((((val) & (mask)) != (0_usize)) as i32);
                brunsli_internal_enc_DataStream::AddBit(
                    LvalueRef::bind(&raw mut (*data_stream)),
                    bst.offset((ctx) as isize),
                    bit,
                );
                ctx = ((2_usize).wrapping_mul(ctx)).wrapping_add((bit as usize));
            }
            mask >>= 1;
        }
    }
}
pub unsafe fn CollectAllCoeffs_167(mut coeffs: *const i16) -> i16 {
    let mut all_coeffs: i16 = 0_i16;
    {
        let mut k: i32 = 1;
        'loop_: while ((all_coeffs as i32) == (0))
            && ((k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
        {
            'for_body: {
                all_coeffs = ((all_coeffs as i32) | ((*coeffs.offset((k) as isize)) as i32)) as i16;
            }
            k.prefix_inc();
        }
    }
    return all_coeffs;
}
pub unsafe fn EncodeCoeffOrder_168(
    mut order: *const u32,
    mut data_stream: *mut brunsli_internal_enc_DataStream,
) {
    let mut order_zigzag: [u32; 64] = [0_u32; 64];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
        {
            'for_body: {
                order_zigzag[(i)] =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGZigZagOrder_14))
                        [(*order.offset((i) as isize)) as usize];
            }
            i.prefix_inc();
        }
    }
    let mut lehmer: [u32; 64] = [0_u32; 64];
    ComputeLehmerCode_112(
        (order_zigzag.as_mut_ptr()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),
        lehmer.as_mut_ptr(),
    );
    let mut tail: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) - (1));
    'loop_: while ((tail) >= (1)) && ((lehmer[(tail) as usize]) == (0_u32)) {
        tail.prefix_dec();
    }
    {
        let mut i: i32 = 1;
        'loop_: while ((i) <= (tail)) {
            'for_body: {
                lehmer[(i) as usize].prefix_inc();
            }
            i.prefix_inc();
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                let start: i32 = if ((i) > (0)) { i } else { 1 };
                let end: i32 = ((i) + (*std::cell::LazyCell::force_mut(&mut *&raw mut kSpan_169)));
                let mut has_non_zero: i32 = 0;
                {
                    let mut j: i32 = start;
                    'loop_: while ((j) < (end)) {
                        'for_body: {
                            has_non_zero = ((has_non_zero as u32) | lehmer[(j) as usize]) as i32;
                        }
                        j.prefix_inc();
                    }
                }
                if !(has_non_zero != 0) {
                    brunsli_internal_enc_DataStream::AddBits(
                        LvalueRef::bind(&raw mut (*data_stream)),
                        1,
                        0,
                    );
                    break 'for_body;
                } else {
                    brunsli_internal_enc_DataStream::AddBits(
                        LvalueRef::bind(&raw mut (*data_stream)),
                        1,
                        1,
                    );
                }
                {
                    let mut j: i32 = start;
                    'loop_: while ((j) < (end)) {
                        'for_body: {
                            let mut v: i32 = 0_i32;
                            if !((lehmer[(j) as usize])
                                <= ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDCTBlockSize_3,
                                )) as u32))
                            {
                                BrunsliDumpAndAbort_79(
                                    c"brunsli_encode.cc".as_ptr(),
                                    769,
                                    c"EncodeCoeffOrder".as_ptr(),
                                );
                                'loop_: while true {}
                            };
                            v = (lehmer[(j) as usize] as i32);
                            'loop_: while ((v) >= (7)) {
                                'for_body: {
                                    brunsli_internal_enc_DataStream::AddBits(
                                        LvalueRef::bind(&raw mut (*data_stream)),
                                        3,
                                        7,
                                    );
                                }
                                v -= 7;
                            }
                            brunsli_internal_enc_DataStream::AddBits(
                                LvalueRef::bind(&raw mut (*data_stream)),
                                3,
                                v,
                            );
                        }
                        j.prefix_inc();
                    }
                }
            }
            i += (*std::cell::LazyCell::force_mut(&mut *&raw mut kSpan_169));
        }
    }
}
pub unsafe fn FrameTypeCode_170(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> u32 {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut code: u32 = 0_u32;
    let mut shift: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).components).bind_lvalue_const())))
            && ((i) < (4_usize))
        {
            'for_body: {
                let mut h_samp: u32 =
                    ((((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                        .h_samp_factor)
                        - (1)) as u32);
                let mut v_samp: u32 =
                    ((((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                        .v_samp_factor)
                        - (1)) as u32);
                code |= (((h_samp) << ((shift) + (4))) | ((v_samp) << (shift)));
                shift += 8;
            }
            i.prefix_inc();
        }
    }
    return code;
}
pub unsafe fn EncodeSignature_171(mut len: usize, mut data: *mut u8, mut pos: *mut usize) -> bool {
    if ((len) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)))
        || ((*pos)
            > ((len).wrapping_sub(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)),
            )))
    {
        return false;
    }
    {
        let mut __tmp_31 =
            { ((&mut (*data.offset((*pos) as isize)) as *mut u8) as *mut ::libc::c_void) };
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)) != 0 {
            ::std::ptr::copy_nonoverlapping(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignature_44)).as_ptr()
                    as *const ::libc::c_void),
                (__tmp_31),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)),
            )
        }
        (__tmp_31)
    };
    (*pos) = (*pos)
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)));
    return true;
}
pub unsafe fn EncodeValue_172(
    mut tag: u8,
    mut value: usize,
    mut data: *mut u8,
    mut pos: *mut usize,
) {
    (*data.offset(((*pos).postfix_inc()) as isize)) = ValueMarker_28(tag);
    {
        let __tmp_32 = EncodeBase128_147(value, data.offset((*pos) as isize));
        (*pos) = (*pos).wrapping_add(__tmp_32)
    };
}
pub unsafe fn EncodeHeader_173(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut version: usize = ((*jpg).version as usize);
    let mut is_fallback: bool = (((version) & (1_usize))
        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2)) as usize));
    if (is_fallback)
        && ((version)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2)) as usize))
    {
        return false;
    }
    if (((!(is_fallback)) && ((((*jpg).width) == (0)) || (((*jpg).height) == (0))))
        || (CxxVector::empty((&(*jpg).components).bind_lvalue_const())))
        || ((CxxVector::size((&(*jpg).components).bind_lvalue_const()))
            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxComponents_4)) as usize))
    {
        return false;
    }
    if (((version) & (!7_u32 as usize)) != 0) {
        return false;
    }
    let mut version_comp: usize = (((((CxxVector::size((&(*jpg).components).bind_lvalue_const()))
        .wrapping_sub(1_usize)) as u64)
        | (((version) << (2)) as u64)) as usize);
    let mut subsampling: usize = (FrameTypeCode_170(LvalueRef::bind(jpg)) as usize);
    let mut pos: usize = 0_usize;
    EncodeValue_172(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderWidthTag_39)),
        ((*jpg).width as usize),
        data,
        (&mut pos as *mut usize),
    );
    EncodeValue_172(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderHeightTag_40)),
        ((*jpg).height as usize),
        data,
        (&mut pos as *mut usize),
    );
    EncodeValue_172(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderVersionCompTag_41)),
        version_comp,
        data,
        (&mut pos as *mut usize),
    );
    EncodeValue_172(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderSubsamplingTag_42)),
        subsampling,
        data,
        (&mut pos as *mut usize),
    );
    (*len) = pos;
    return true;
}
pub unsafe fn EncodeMetaData_174(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(
        metadata,
        (CxxVector<u8>),
        |metadata| Constructor::construct((metadata), ())
    );
    let mut transformed_marker_count: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).app_data).bind_lvalue_const()))) {
            'for_body: {
                let s: *const CxxVector<u8> =
                    &(*CxxVector::element_const((&(*jpg).app_data).bind_lvalue_const(), (i)));
                {
                    temporary!(__tmp_33: CxxVector<u8> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_33,
                            TransformAppMarker_153(
                                &raw mut __tmp_33,
                                LvalueRef::bind(s),
                                (&mut transformed_marker_count as *mut usize),
                            )
                        );
                        Append_73(
                            (&mut metadata as *mut CxxVector<u8>),
                            LvalueRef::bind(&mut __tmp_33),
                        )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    if ((transformed_marker_count)
        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliShortMarkerLimit_23)) as usize))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Too many short markers: {:}\n",
            transformed_marker_count,
        );
        return false;
    }
    let mut other_app_count: usize =
        ((CxxVector::size((&(*jpg).app_data).bind_lvalue_const()) as u64)
            .wrapping_sub((transformed_marker_count as u64)) as usize);
    if ((other_app_count)
        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMultibyteMarkerLimit_24))
            as usize))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Too many app markers: {:}\n",
            other_app_count,
        );
        return false;
    }
    let mut com_count: usize = CxxVector::size((&(*jpg).com_data).bind_lvalue_const());
    if ((com_count)
        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMultibyteMarkerLimit_24))
            as usize))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Too many com markers: {:}\n",
            com_count,
        );
        return false;
    }
    {
        let mut __begin1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::begin_const((&(*jpg).com_data).bind_lvalue_const());
        let mut __end1: RandomAccessIterator<CxxVector<u8>> =
            CxxVector::end_const((&(*jpg).com_data).bind_lvalue_const());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *const CxxVector<u8> =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const CxxVector<u8>));
            Append_73((&mut metadata as *mut CxxVector<u8>), LvalueRef::bind(s));
        }
    }
    if !(CxxVector::empty((&(*jpg).tail_data).bind_lvalue_const())) {
        let marker: [u8; 1] = [217_u8];
        Append_72(
            (&mut metadata as *mut CxxVector<u8>),
            marker.as_ptr(),
            1_usize,
        );
        Append_73(
            (&mut metadata as *mut CxxVector<u8>),
            LvalueRef::bind(&(*jpg).tail_data),
        );
    }
    if CxxVector::empty((&mut metadata).bind_lvalue_const()) {
        (*len) = 0_usize;
        return true;
    } else if ((CxxVector::size((&mut metadata).bind_lvalue_const())) == (1_usize)) {
        (*len) = 1_usize;
        (*data.offset((0) as isize)) =
            (*CxxVector::element((&mut metadata).bind_lvalue(), (0_usize)));
        return true;
    }
    let mut pos: usize =
        EncodeBase128_147(CxxVector::size((&mut metadata).bind_lvalue_const()), data);
    let mut compressed_size: usize = (*len).wrapping_sub(pos);
    if !(BrotliEncoderCompress(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrotliQuality_142)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrotliWindowBits_143)),
        (BROTLI_MODE_GENERIC),
        (CxxVector::size((&mut metadata).bind_lvalue_const())),
        ((CxxVector::data((&mut metadata).bind_lvalue())).cast_const()),
        (&mut compressed_size as *mut usize),
        (&mut (*data.offset((pos) as isize)) as *mut u8),
    ) != 0)
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Brotli compression failed: input size = {:} pos = {:} len = {:}\n",
            CxxVector::size((&mut metadata).bind_lvalue_const()),
            pos,
            (*len),
        );
        return false;
    }
    pos = (pos).wrapping_add(compressed_size);
    (*len) = pos;
    return true;
}
pub unsafe fn EncodeJPEGInternals_175(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(storage, brunsli_Storage::constructor_1(data, (*len)));
    if !(EncodeAuxData_162(LvalueRef::bind(jpg), (&mut storage as *mut brunsli_Storage))) {
        return false;
    }
    (*len) = brunsli_Storage::GetBytesUsed(LvalueRef::bind(&raw const storage));
    return true;
}
pub unsafe fn EncodeQuantData_176(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(storage, brunsli_Storage::constructor_1(data, (*len)));
    if !(EncodeQuantTables_157(LvalueRef::bind(jpg), (&mut storage as *mut brunsli_Storage))) {
        return false;
    }
    (*len) = brunsli_Storage::GetBytesUsed(LvalueRef::bind(&raw const storage));
    return true;
}
pub unsafe fn EncodeHistogramData_177(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(storage, brunsli_Storage::constructor_1(data, (*len)));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&(*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                WriteBits_120(
                    3_usize,
                    ((*CxxVector::element((&mut (*state).meta).bind_lvalue(), (i))).context_bits
                        as u64),
                    (&mut storage as *mut brunsli_Storage),
                );
            }
            i.prefix_inc();
        }
    }
    brunsli_internal_enc_EntropyCodes::EncodeContextMap(
        LvalueRef::bind(&raw const (*((*state).entropy_codes).cast_const())),
        (&mut storage as *mut brunsli_Storage),
    );
    brunsli_internal_enc_EntropyCodes::BuildAndStoreEntropyCodes(
        LvalueRef::bind(&raw mut (*(*state).entropy_codes)),
        (&mut storage as *mut brunsli_Storage),
    );
    (*len) = brunsli_Storage::GetBytesUsed(LvalueRef::bind(&raw const storage));
    return true;
}
pub unsafe fn EncodeDCData_178(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(storage, brunsli_Storage::constructor_1(data, (*len)));
    ({
        let _s: *mut brunsli_internal_enc_EntropyCodes = (*state).entropy_codes;
        brunsli_internal_enc_DataStream::EncodeCodeWords(
            LvalueRef::bind(&raw mut (*state).data_stream_dc),
            _s,
            (&mut storage as *mut brunsli_Storage),
        )
    });
    (*len) = brunsli_Storage::GetBytesUsed(LvalueRef::bind(&raw const storage));
    return true;
}
pub unsafe fn EncodeACData_179(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(storage, brunsli_Storage::constructor_1(data, (*len)));
    ({
        let _s: *mut brunsli_internal_enc_EntropyCodes = (*state).entropy_codes;
        brunsli_internal_enc_DataStream::EncodeCodeWords(
            LvalueRef::bind(&raw mut (*state).data_stream_ac),
            _s,
            (&mut storage as *mut brunsli_Storage),
        )
    });
    (*len) = brunsli_Storage::GetBytesUsed(LvalueRef::bind(&raw const storage));
    return true;
}
pub unsafe fn EncodeSection_180(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut s: *mut brunsli_internal_enc_State,
    mut tag: u8,
    mut write_section: Option<
        unsafe fn(
            LvalueRef<Const<brunsli_JPEGData>>,
            *mut brunsli_internal_enc_State,
            *mut u8,
            *mut usize,
        ) -> bool,
    >,
    mut section_size_bytes: usize,
    mut len: usize,
    mut data: *mut u8,
    mut pos: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let pos_start: usize = (*pos);
    let marker: u8 = SectionMarker_29(tag);
    (*data.offset(((*pos).postfix_inc()) as isize)) = marker;
    (*pos) = (*pos).wrapping_add(section_size_bytes);
    let mut section_size: usize = (len).wrapping_sub((*pos));
    if !((write_section).unwrap()(
        LvalueRef::bind(jpg),
        s,
        (&mut (*data.offset((*pos) as isize)) as *mut u8),
        (&mut section_size as *mut usize),
    )) {
        return false;
    }
    (*pos) = (*pos).wrapping_add(section_size);
    if (((section_size) >> ((7_usize).wrapping_mul(section_size_bytes))) > (0_usize)) {
        write!((*libcc2rs::cerr_unsafe()), "Section 0x",);
        (*libcc2rs::cerr_unsafe())
            .write_all(&([(&[marker as u8] as &[u8]), (b" size " as &[u8])].concat()));
        write!(
            (*libcc2rs::cerr_unsafe()),
            "{:} too large for {:} bytes base128 number.\n",
            section_size,
            section_size_bytes,
        );
        return false;
    }
    EncodeBase128Fix_148(
        section_size,
        section_size_bytes,
        (&mut (*data.offset(((pos_start).wrapping_add(1_usize)) as isize)) as *mut u8),
    );
    return true;
}
pub unsafe fn SampleNumNonZeros_181(mut m: *mut brunsli_internal_enc_ComponentMeta) -> usize {
    let mut num_blocks: usize = ((((*m).width_in_blocks) * ((*m).height_in_blocks)) as usize);
    if ((num_blocks) < (((32) * (32)) as usize)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize)
            .wrapping_mul(num_blocks);
    }
    let mut coeffs: *const i16 = (*m).ac_coeffs;
    let mut stride: usize = ((*m).ac_stride as usize);
    let mut width_in_blocks: usize = ((*m).width_in_blocks as usize);
    let num_zeros: *mut [i32; 64] = &mut (*m).num_zeros;
    let mut total_nonzeros: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_blocks)) {
            'for_body: {
                let mut x: usize = (i).wrapping_rem(width_in_blocks);
                let mut y: usize = (i).wrapping_div(width_in_blocks);
                let mut block: *const i16 = coeffs
                    .offset(
                        ((x).wrapping_mul(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                as usize),
                        )) as isize,
                    )
                    .offset(((y).wrapping_mul(stride)) as isize);
                {
                    let mut k: usize = 0_usize;
                    'loop_: while ((k)
                        < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize))
                    {
                        'for_body: {
                            if (((*block.offset((k) as isize)) as i32) == (0)) {
                                (&mut (*num_zeros))[(k)].prefix_inc();
                            }
                        }
                        k.prefix_inc();
                    }
                }
                total_nonzeros = (total_nonzeros).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),
                );
            }
            i = (i).wrapping_add(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStride_182)) as usize),
            );
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
        {
            'for_body: {
                total_nonzeros = (total_nonzeros).wrapping_sub(((&mut (*num_zeros))[(i)] as usize));
            }
            i.prefix_inc();
        }
    }
    (&mut (*num_zeros))[(0_usize)] = 0;
    return (total_nonzeros)
        .wrapping_mul(((*std::cell::LazyCell::force_mut(&mut *&raw mut kStride_182)) as usize));
}
pub unsafe fn SelectContextBits_183(mut num_symbols: usize) -> i32 {
    let mut log2_size: usize = (Log2FloorNonZero_74((num_symbols as u32)) as usize);
    let mut scheme: i32 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kContextBits_184))[(log2_size)];
    if !((scheme) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumSchemes_91))) {
        BrunsliDumpAndAbort_79(
            c"brunsli_encode.cc".as_ptr(),
            1029,
            c"SelectContextBits".as_ptr(),
        );
        'loop_: while true {}
    };
    return scheme;
}
pub unsafe fn PredictDCCoeffs_185(mut state: *mut brunsli_internal_enc_State) -> bool {
    let meta: *mut CxxVector<brunsli_internal_enc_ComponentMeta> = &mut (*state).meta;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((meta).bind_lvalue_const()))) {
            'for_body: {
                let m: *mut brunsli_internal_enc_ComponentMeta =
                    &mut (*CxxVector::element((meta).bind_lvalue(), (i)));
                let width: i32 = (*m).width_in_blocks;
                let height: i32 = (*m).height_in_blocks;
                let ac_stride: i32 = (*m).ac_stride;
                let dc_stride: i32 = (*m).dc_stride;
                {
                    let mut y: i32 = 0;
                    'loop_: while ((y) < (height)) {
                        'for_body: {
                            let mut coeffs: *const i16 =
                                (*m).ac_coeffs.offset(((ac_stride) * (y)) as isize);
                            let mut pred_errors: *mut i16 = (*m)
                                .dc_prediction_errors
                                .offset(((dc_stride) * (y)) as isize);
                            {
                                let mut x: i32 = 0;
                                'loop_: while ((x) < (width)) {
                                    'for_body: {
                                        let mut err: i32 = (((*coeffs.offset((0) as isize))
                                            as i32)
                                            - (PredictWithAdaptiveMedian_115(
                                                coeffs, x, y, ac_stride,
                                            )));
                                        if (((err).abs())
                                            > (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kBrunsliMaxDCAbsVal_19,
                                            )))
                                        {
                                            write!(
                                                (*libcc2rs::cerr_unsafe()),
                                                "Invalid DC coefficient: {:} after prediction: {:}\n",
                                                (*coeffs.offset((0) as isize)),
                                                err,
                                            );
                                            return false;
                                        }
                                        coeffs = (coeffs).wrapping_add(
                                            (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            )) as usize,
                                        );
                                        (*(pred_errors.postfix_inc())) = (err as i16);
                                    }
                                    x.prefix_inc();
                                }
                            }
                        }
                        y.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn CalculateMeta_186(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let num_components: usize = CxxVector::size((&(*jpg).components).bind_lvalue_const());
    let meta: *mut CxxVector<brunsli_internal_enc_ComponentMeta> = &mut (*state).meta;
    CxxVector::resize((meta).bind_lvalue(), (num_components));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                let c: *const brunsli_JPEGComponent =
                    &(*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)));
                let m: *mut brunsli_internal_enc_ComponentMeta =
                    &mut (*CxxVector::element((meta).bind_lvalue(), (i)));
                if (((*c).quant_idx as usize)
                    >= (CxxVector::size((&(*jpg).quant).bind_lvalue_const())))
                {
                    return false;
                }
                let q: *const brunsli_JPEGQuantTable = &(*CxxVector::element_const(
                    (&(*jpg).quant).bind_lvalue_const(),
                    ((*c).quant_idx as usize),
                ));
                (*m).h_samp = (*c).h_samp_factor;
                (*m).v_samp = (*c).v_samp_factor;
                (*m).width_in_blocks = (((*jpg).MCU_cols) * ((*m).h_samp));
                (*m).height_in_blocks = (((*jpg).MCU_rows) * ((*m).v_samp));
                (*m).ac_coeffs =
                    (&(*CxxVector::element_const((&(*c).coeffs).bind_lvalue_const(), (0_usize)))
                        as *const i16);
                (*m).ac_stride = (((*m).width_in_blocks)
                    * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)));
                (*m).dc_stride = (*m).width_in_blocks;
                (*m).b_stride = (*m).width_in_blocks;
                {
                    let mut __tmp_34 = { (((*m).quant).as_mut_ptr() as *mut ::libc::c_void) };
                    let mut __tmp_35 =
                        { ((&(&(*q)).values[(0_usize)] as *const i32) as *const ::libc::c_void) };
                    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                        as usize)
                        .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                        != 0
                    {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_35),
                            (__tmp_34),
                            (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                as usize)
                                .wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                        )
                    }
                    (__tmp_34)
                };
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn EncodeDC_187(mut state: *mut brunsli_internal_enc_State) {
    let meta: *const CxxVector<brunsli_internal_enc_ComponentMeta> = &(*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    let mcu_rows: i32 = (((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize)))
        .height_in_blocks)
        / ((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize))).v_samp));
    let entropy_source: *mut brunsli_internal_enc_EntropySource = &mut (*state).entropy_source;
    let data_stream: *mut brunsli_internal_enc_DataStream = &mut (*state).data_stream_dc;
    object!(comps, (CxxVector<brunsli_ComponentStateDC>), |comps| {
        Constructor::construct((comps), ((num_components),))
    });
    let mut total_num_blocks: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                let m: *const brunsli_internal_enc_ComponentMeta =
                    &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                brunsli_ComponentStateDC::SetWidth(
                    LvalueRef::bind(
                        &raw mut (*CxxVector::element((&mut comps).bind_lvalue(), (i))),
                    ),
                    (*m).width_in_blocks,
                );
                total_num_blocks = (total_num_blocks)
                    .wrapping_add(((((*m).width_in_blocks) * ((*m).height_in_blocks)) as usize));
            }
            i.prefix_inc();
        }
    }
    brunsli_internal_enc_EntropySource::Resize(
        LvalueRef::bind(&raw mut (*entropy_source)),
        num_components,
    );
    brunsli_internal_enc_DataStream::Resize(
        LvalueRef::bind(&raw mut (*data_stream)),
        ((3_usize).wrapping_mul(total_num_blocks)).wrapping_add(128_usize),
    );
    {
        let mut mcu_y: i32 = 0;
        'loop_: while ((mcu_y) < (mcu_rows)) {
            'for_body: {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ((i) < (num_components)) {
                        'for_body: {
                            let mut c: *mut brunsli_ComponentStateDC =
                                (&mut (*CxxVector::element((&mut comps).bind_lvalue(), (i)))
                                    as *mut brunsli_ComponentStateDC);
                            let m: *const brunsli_internal_enc_ComponentMeta =
                                &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                            let width: i32 = (*c).width;
                            let ac_stride: i32 = (*m).ac_stride;
                            let dc_stride: i32 = (*m).dc_stride;
                            let b_stride: i32 = (*m).b_stride;
                            let mut y: i32 = ((mcu_y) * ((*m).v_samp));
                            let mut prev_sgn: *mut i32 = (&mut (*CxxVector::element(
                                (&mut (*c).prev_sign).bind_lvalue(),
                                (1_usize),
                            ))
                                as *mut i32);
                            let mut prev_abs: *mut i32 = (&mut (*CxxVector::element(
                                (&mut (*c).prev_abs_coeff).bind_lvalue(),
                                (2_usize),
                            ))
                                as *mut i32);
                            {
                                let mut iy: i32 = 0;
                                'loop_: while ((iy) < ((*m).v_samp)) {
                                    'for_body: {
                                        let mut dc_coeffs_in: *const i16 = ((*m)
                                            .dc_prediction_errors
                                            .offset(((y) * (dc_stride)) as isize))
                                        .cast_const();
                                        let mut ac_coeffs_in: *const i16 =
                                            (*m).ac_coeffs.offset(((y) * (ac_stride)) as isize);
                                        let mut block_state: *mut u8 =
                                            (*m).block_state.offset(((y) * (b_stride)) as isize);
                                        {
                                            let mut x: i32 = 0;
                                            'loop_: while ((x) < (width)) {
                                                'for_body: {
                                                    brunsli_internal_enc_DataStream::ResizeForBlock(
                                                        LvalueRef::bind(&raw mut (*data_stream)),
                                                    );
                                                    let coeff: i16 =
                                                        (*dc_coeffs_in.offset((0) as isize));
                                                    let sign: i32 = if ((coeff as i32) > (0)) {
                                                        1
                                                    } else {
                                                        if ((coeff as i32) < (0)) { 2 } else { 0 }
                                                    };
                                                    let absval: i32 = if ((sign) == (2)) {
                                                        -(coeff as i32)
                                                    } else {
                                                        (coeff as i32)
                                                    };
                                                    let all_coeffs: i16 = (((coeff as i32)
                                                        | (CollectAllCoeffs_167(ac_coeffs_in)
                                                            as i32))
                                                        as i16);
                                                    let is_empty_block: bool =
                                                        ((all_coeffs as i32) == (0));
                                                    let is_empty_ctx: i32 = IsEmptyBlockContext_106(
                                                        (&mut (*CxxVector::element(
                                                            (&mut (*c).prev_is_nonempty)
                                                                .bind_lvalue(),
                                                            (1_usize),
                                                        ))
                                                            as *mut i32)
                                                            .cast_const(),
                                                        x,
                                                    );
                                                    brunsli_internal_enc_DataStream::AddBit(
                                                        LvalueRef::bind(&raw mut (*data_stream)),
                                                        (&mut (*CxxVector::element(
                                                            (&mut (*c).is_empty_block_prob)
                                                                .bind_lvalue(),
                                                            (is_empty_ctx as usize),
                                                        ))
                                                            as *mut brunsli_Prob),
                                                        (!(is_empty_block) as i32),
                                                    );
                                                    (*CxxVector::element(
                                                        (&mut (*c).prev_is_nonempty).bind_lvalue(),
                                                        (((x) + (1)) as usize),
                                                    )) = (!(is_empty_block) as i32);
                                                    (*block_state) = (is_empty_block as u8);
                                                    if !(is_empty_block) {
                                                        let is_zero: i32 =
                                                            (((coeff as i32) == (0)) as i32);
                                                        brunsli_internal_enc_DataStream::AddBit(
                                                            LvalueRef::bind(
                                                                &raw mut (*data_stream),
                                                            ),
                                                            (&mut (*c).is_zero_prob
                                                                as *mut brunsli_Prob),
                                                            is_zero,
                                                        );
                                                        if !(is_zero != 0) {
                                                            let avrg_ctx: i32 =
                                                                WeightedAverageContextDC_97(
                                                                    (prev_abs).cast_const(),
                                                                    x,
                                                                );
                                                            let sign_ctx: i32 = (((*prev_sgn
                                                                .offset((x) as isize))
                                                                * (3))
                                                                + (*prev_sgn
                                                                    .offset(((x) - (1)) as isize)));
                                                            brunsli_internal_enc_DataStream::AddBit(
                                                                LvalueRef::bind(
                                                                    &raw mut (*data_stream),
                                                                ),
                                                                (&mut (*CxxVector::element(
                                                                    (&mut (*c).sign_prob)
                                                                        .bind_lvalue(),
                                                                    (sign_ctx as usize),
                                                                ))
                                                                    as *mut brunsli_Prob),
                                                                ((sign) - (1)),
                                                            );
                                                            let zdens_ctx: usize = i;
                                                            if ( ( absval ) <= ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) ) { brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind(&raw mut ( * data_stream ) ) , ( ( ( ( absval ) - ( 1 ) ) ) as usize ) , zdens_ctx , ( ( avrg_ctx as u32 ) as usize ) , ( entropy_source ) , ) ;
} else { let mut nbits : i32 = ( ( Log2FloorNonZero_74 ( ( ( ( ( ( ( absval ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) ) ) + ( 1 ) ) ) as u32 ) , ) ) - ( 1 ) ) ;
;
;
brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind(&raw mut ( * data_stream ) ) , ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) + ( nbits ) ) ) as usize ) , zdens_ctx , ( avrg_ctx as usize ) , ( entropy_source ) , ) ;
let mut extra_bits : i32 = ( ( absval ) - ( ( ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) - ( 1 ) ) ) + ( ( ( ( 2 ) << ( nbits ) ) ) ) ) ) ) ) ;
;
;
let mut first_extra_bit : i32 = ( ( ( ( ( extra_bits ) >> ( nbits ) ) ) ) & ( 1 ) ) ;
;
;
brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind(&raw mut ( * data_stream ) ) , ( & mut (*CxxVector::element((& mut ( * c ) . first_extra_bit_prob ).bind_lvalue(), (( nbits as usize ) ))) as *mut brunsli_Prob ) , first_extra_bit , ) ;
if ( ( nbits ) > ( 0 ) ) { extra_bits &= ( ( ( ( ( 1 ) << ( nbits ) ) ) ) - ( 1 ) ) ;
brunsli_internal_enc_DataStream :: AddBits ( LvalueRef::bind(&raw mut ( * data_stream ) ) , nbits , extra_bits , ) ;
} }
                                                        }
                                                    }
                                                    (*prev_sgn.offset((x) as isize)) = sign;
                                                    (*prev_abs.offset((x) as isize)) = absval;
                                                    block_state.prefix_inc();
                                                    dc_coeffs_in.prefix_inc();
                                                    ac_coeffs_in = (ac_coeffs_in).wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                }
                                                x.prefix_inc();
                                            }
                                        }
                                    }
                                    {
                                        iy.prefix_inc();
                                        y.prefix_inc()
                                    };
                                }
                            }
                        }
                        i.prefix_inc();
                    }
                }
            }
            mcu_y.prefix_inc();
        }
    }
}
pub unsafe fn EncodeAC_188(mut state: *mut brunsli_internal_enc_State) {
    let meta: *const CxxVector<brunsli_internal_enc_ComponentMeta> = &(*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    let mcu_rows: i32 = (((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize)))
        .height_in_blocks)
        / ((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize))).v_samp));
    let entropy_source: *mut brunsli_internal_enc_EntropySource = &mut (*state).entropy_source;
    let data_stream: *mut brunsli_internal_enc_DataStream = &mut (*state).data_stream_ac;
    let mut context_modes: *const u8 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kContextAlgorithm_95))
            .as_ptr()
            .offset(
                (if (*state).use_legacy_context_model {
                    64
                } else {
                    0
                }) as isize,
            );
    let mut num_code_words: usize = 0_usize;
    object!(comps, (CxxVector<brunsli_ComponentState>), |comps| {
        Constructor::construct((comps), ((num_components),))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                let m: *const brunsli_internal_enc_ComponentMeta =
                    &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                let num_blocks: usize =
                    ((((*m).width_in_blocks) * ((*m).height_in_blocks)) as usize);
                num_code_words = (num_code_words).wrapping_add(
                    (((2_usize).wrapping_mul((*m).approx_total_nonzeros)).wrapping_add(1024_usize))
                        .wrapping_add((3_usize).wrapping_mul(num_blocks)),
                );
                ComputeCoeffOrder_163(
                    LvalueRef::bind(&(*m).num_zeros),
                    (&mut (*CxxVector::element((&mut comps).bind_lvalue(), (i))).order[(0) as usize]
                        as *mut u32),
                );
                ({
                    let _mult_row: *mut i32 =
                        (&mut (*CxxVector::element((&mut comps).bind_lvalue(), (i))).mult_row
                            [(0) as usize] as *mut i32);
                    let _mult_col: *mut i32 =
                        (&mut (*CxxVector::element((&mut comps).bind_lvalue(), (i))).mult_col
                            [(0) as usize] as *mut i32);
                    ComputeACPredictMultipliers_109(((*m).quant).as_ptr(), _mult_row, _mult_col)
                });
                brunsli_ComponentState::SetWidth(
                    LvalueRef::bind(
                        &raw mut (*CxxVector::element((&mut comps).bind_lvalue(), (i))),
                    ),
                    (*m).width_in_blocks,
                );
            }
            i.prefix_inc();
        }
    }
    brunsli_internal_enc_EntropySource::Resize(
        LvalueRef::bind(&raw mut (*entropy_source)),
        (*state).num_contexts,
    );
    brunsli_internal_enc_DataStream::Resize(
        LvalueRef::bind(&raw mut (*data_stream)),
        num_code_words,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                EncodeCoeffOrder_168 ( ( ( & mut (*CxxVector::element((& mut comps ).bind_lvalue(), (i ))) . order [ ( 0 ) as usize ] as *mut u32 ) ) .cast_const() , ( data_stream ) , ) ;
            }
            i.prefix_inc();
        }
    }
    {
        let mut mcu_y: i32 = 0;
        'loop_: while ((mcu_y) < (mcu_rows)) {
            'for_body: {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ((i) < (num_components)) {
                        'for_body: {
                            let c: *mut brunsli_ComponentState =
                                (&mut (*CxxVector::element((&mut comps).bind_lvalue(), (i)))
                                    as *mut brunsli_ComponentState);
                            let m: *const brunsli_internal_enc_ComponentMeta =
                                &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                            let cur_ctx_bits: i32 = (*m).context_bits;
                            let mut cur_order: *const u32 = ((*c).order.as_mut_ptr()).cast_const();
                            let width: i32 = (*c).width;
                            let mut y: i32 = ((mcu_y) * ((*m).v_samp));
                            let ac_stride: i32 = (*m).ac_stride;
                            let b_stride: i32 = (*m).b_stride;
                            let mut prev_row_delta: i32 = ((((1) - ((2) * ((y) & (1))))
                                * ((width) + (3)))
                                * (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDCTBlockSize_3,
                                )));
                            {
                                let mut iy: i32 = 0;
                                'loop_: while ((iy) < ((*m).v_samp)) {
                                    'for_body: {
                                        let mut coeffs_in: *const i16 =
                                            (*m).ac_coeffs.offset(((y) * (ac_stride)) as isize);
                                        let mut block_state: *const u8 =
                                            ((*m).block_state.offset(((y) * (b_stride)) as isize))
                                                .cast_const();
                                        let mut prev_row_coeffs: *const i16 =
                                            coeffs_in.offset(-((ac_stride) as isize));
                                        let mut prev_col_coeffs: *const i16 = coeffs_in.offset(
                                            -((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            ))
                                                as isize),
                                        );
                                        let mut prev_sgn: *mut i32 = (&mut (*CxxVector::element(
                                            (&mut (*c).prev_sign).bind_lvalue(),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            ))
                                                as usize),
                                        ))
                                            as *mut i32);
                                        let mut prev_abs: *mut i32 = (&mut (*CxxVector::element(
                                            (&mut (*c).prev_abs_coeff).bind_lvalue(),
                                            ((((((y) & (1)) * ((width) + (3))) + (2))
                                                * (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kDCTBlockSize_3,
                                                )))
                                                as usize),
                                        ))
                                            as *mut i32);
                                        {
                                            let mut x: i32 = 0;
                                            'loop_: while ((x) < (width)) {
                                                'for_body: {
                                                    brunsli_internal_enc_DataStream::ResizeForBlock(
                                                        LvalueRef::bind(&raw mut (*data_stream)),
                                                    );
                                                    let mut coeffs: [i16; 64] = [0_i16; 64];
                                                    let mut last_nz: i32 = 0;
                                                    let is_empty_block: bool =
                                                        ((*block_state) != 0);
                                                    if !(is_empty_block) {
                                                        {
                                                            let mut k: i32 = 1;
                                                            'loop_: while ((k)
                                                                < (*std::cell::LazyCell::force_mut(
                                                                    &mut *&raw mut kDCTBlockSize_3,
                                                                )))
                                                            {
                                                                'for_body: {
                                                                    let k_nat: i32 = ((*cur_order
                                                                        .offset((k) as isize))
                                                                        as i32);
                                                                    coeffs[(k) as usize] =
                                                                        (*coeffs_in.offset(
                                                                            (k_nat) as isize,
                                                                        ));
                                                                    if (coeffs[(k) as usize] != 0) {
                                                                        last_nz = k;
                                                                    }
                                                                }
                                                                k.prefix_inc();
                                                            }
                                                        }
                                                        let nzero_context: u8 =
                                                            NumNonzerosContext_104(
                                                                (CxxVector::data(
                                                                    (&mut (*c).prev_num_nonzeros)
                                                                        .bind_lvalue(),
                                                                ))
                                                                .cast_const(),
                                                                x,
                                                                y,
                                                            );
                                                        EncodeNumNonzeros_166 ( ( last_nz as usize ) , ( * c ) . num_nonzero_prob .as_mut_ptr() . offset ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroTreeSize_85)) ) . wrapping_mul ( ( nzero_context as usize ) ) ) as isize ) , ( data_stream ) , ) ;
                                                    }
                                                    {
                                                        let mut k: i32 =
                                                            ((*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut kDCTBlockSize_3,
                                                            )) - (1));
                                                        'loop_: while ((k) > (last_nz)) {
                                                            'for_body: {
                                                                (*prev_sgn.offset((k) as isize)) =
                                                                    0;
                                                                (*prev_abs.offset((k) as isize)) =
                                                                    0;
                                                            }
                                                            k.prefix_dec();
                                                        }
                                                    }
                                                    let mut num_nzeros: usize = 0_usize;
                                                    let mut encoded_coeffs: [i16; 64] = [0_i16; 64];
                                                    {
                                                        let mut k: i32 = last_nz;
                                                        'loop_: while ((k) >= (1)) {
                                                            'for_body: {
                                                                let mut coeff: i16 =
                                                                    coeffs[(k) as usize];
                                                                let is_zero: i32 = (((coeff as i32)
                                                                    == (0))
                                                                    as i32);
                                                                if ((k) < (last_nz)) {
                                                                    let bucket : i32 = ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNonzeroBuckets_89)) [ ( ( num_nzeros ) . wrapping_sub ( 1_usize ) ) ] as i32 ) ;
                                                                    let is_zero_ctx : i32 = ( ( ( ( bucket ) * ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) ) ) ) + ( k ) ) ;
                                                                    let p: *mut brunsli_Prob =
                                                                        (&mut (*CxxVector::element(
                                                                            (&mut (*c)
                                                                                .is_zero_prob)
                                                                                .bind_lvalue(),
                                                                            (is_zero_ctx as usize),
                                                                        ))
                                                                            as *mut brunsli_Prob);
                                                                    brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind(&raw mut ( * data_stream ) ) , p , is_zero , ) ;
                                                                }
                                                                if !(is_zero != 0) {
                                                                    let sign: i32 = (if ((coeff
                                                                        as i32)
                                                                        > (0))
                                                                    {
                                                                        0
                                                                    } else {
                                                                        1
                                                                    });
                                                                    let absval: i32 = if (sign != 0)
                                                                    {
                                                                        -(coeff as i32)
                                                                    } else {
                                                                        (coeff as i32)
                                                                    };
                                                                    let k_nat: i32 = ((*cur_order
                                                                        .offset((k) as isize))
                                                                        as i32);
                                                                    let mut context_type: usize =
                                                                        ((*context_modes.offset(
                                                                            (k_nat) as isize,
                                                                        ))
                                                                            as usize);
                                                                    let mut avg_ctx: usize =
                                                                        0_usize;
                                                                    let mut sign_ctx : usize = (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82)) ;
                                                                    if (((context_type)
                                                                        & (1_usize))
                                                                        != 0)
                                                                        && ((y) > (0))
                                                                    {
                                                                        if ((y) > (0)) {
                                                                            let mut offset: usize =
                                                                                (((k_nat) & (7))
                                                                                    as usize);
                                                                            ({
                                                                                let _prev: *const i16  = prev_row_coeffs . offset ( ( offset ) as isize ) ;
                                                                                let _cur: *const i16  = ( encoded_coeffs .as_mut_ptr() . offset ( ( offset ) as isize ) ) .cast_const() ;
                                                                                let _mult: *const i32  = ( ( & mut ( * c ) . mult_col [ ( ( offset ) . wrapping_mul ( 8_usize ) ) ] as *mut i32 ) ) .cast_const() ;
                                                                                ACPredictContextRow_103 ( _prev , _cur , _mult , ( & mut avg_ctx as *mut usize ) , ( & mut sign_ctx as *mut usize ) , )
                                                                            });
                                                                        }
                                                                    } else if (((context_type)
                                                                        & (2_usize))
                                                                        != 0)
                                                                        && ((x) > (0))
                                                                    {
                                                                        if ((x) > (0)) {
                                                                            let mut offset: usize =
                                                                                (((k_nat) & (!7))
                                                                                    as usize);
                                                                            ({
                                                                                let _prev: *const i16  = prev_col_coeffs . offset ( ( offset ) as isize ) ;
                                                                                let _cur: *const i16  = ( encoded_coeffs .as_mut_ptr() . offset ( ( offset ) as isize ) ) .cast_const() ;
                                                                                let _mult: *const i32  = ( ( & mut ( * c ) . mult_row [ ( offset ) ] as *mut i32 ) ) .cast_const() ;
                                                                                ACPredictContextCol_102 ( _prev , _cur , _mult , ( & mut avg_ctx as *mut usize ) , ( & mut sign_ctx as *mut usize ) , )
                                                                            });
                                                                        }
                                                                    } else if !(context_type != 0) {
                                                                        avg_ctx = ( WeightedAverageContext_98 ( ( prev_abs . offset ( ( k ) as isize ) ) .cast_const() , prev_row_delta , ) as usize ) ;
                                                                        sign_ctx = ( ( ( ( ( ( ( * prev_sgn . offset ( ( k ) as isize ) ) ) * ( 3 ) ) ) + ( ( * prev_sgn . offset ( ( ( ( k ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) ) ) ) as isize ) ) ) ) ) as usize ) ;
                                                                    }
                                                                    sign_ctx = ( ( sign_ctx ) . wrapping_mul ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize ) ) ) . wrapping_add ( ( k as usize ) ) ;
                                                                    let sign_p: *mut brunsli_Prob =
                                                                        (&mut (*CxxVector::element(
                                                                            (&mut (*c).sign_prob)
                                                                                .bind_lvalue(),
                                                                            (sign_ctx),
                                                                        ))
                                                                            as *mut brunsli_Prob);
                                                                    brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind(&raw mut ( * data_stream ) ) , sign_p , sign , ) ;
                                                                    (*prev_sgn
                                                                        .offset((k) as isize)) =
                                                                        ((sign) + (1));
                                                                    let zdens_ctx: usize = ((*m)
                                                                        .context_offset)
                                                                        .wrapping_add(
                                                                            (ZeroDensityContext_96(
                                                                                num_nzeros,
                                                                                (k as usize),
                                                                                (cur_ctx_bits
                                                                                    as usize),
                                                                            )
                                                                                as usize),
                                                                        );
                                                                    if ( ( absval ) <= ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) ) { brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind(&raw mut ( * data_stream ) ) , ( ( ( ( absval ) - ( 1 ) ) ) as usize ) , zdens_ctx , avg_ctx , ( entropy_source ) , ) ;
} else { let base_code : i32 = ( ( ( ( absval ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) ) ) + ( 1 ) ) ;
;
;
let nbits : i32 = ( ( Log2FloorNonZero_74 ( ( base_code as u32 ) , ) ) - ( 1 ) ) ;
;
;
brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind(&raw mut ( * data_stream ) ) , ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_141)) ) + ( nbits ) ) ) as usize ) , zdens_ctx , ( ( avg_ctx as u32 ) as usize ) , ( entropy_source ) , ) ;
let extra_bits : i32 = ( ( base_code ) - ( ( ( ( 2 ) << ( nbits ) ) ) ) ) ;
;
;
let first_extra_bit : i32 = ( ( ( ( ( extra_bits ) >> ( nbits ) ) ) ) & ( 1 ) ) ;
;
;
let p : *mut brunsli_Prob = ( & mut (*CxxVector::element((& mut ( * c ) . first_extra_bit_prob ).bind_lvalue(), (( ( ( ( ( ( k ) * ( 10 ) ) ) + ( nbits ) ) ) as usize ) ))) as *mut brunsli_Prob ) ;
;
;
brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind(&raw mut ( * data_stream ) ) , p , first_extra_bit , ) ;
if ( ( nbits ) > ( 0 ) ) { let left_over_bits : i32 = ( ( extra_bits ) & ( ( ( ( ( ( ( 1 ) << ( nbits ) ) ) ) - ( 1 ) ) ) ) ) ;
;
;
brunsli_internal_enc_DataStream :: AddBits ( LvalueRef::bind(&raw mut ( * data_stream ) ) , nbits , left_over_bits , ) ;
} }
                                                                    num_nzeros.prefix_inc();
                                                                    encoded_coeffs
                                                                        [(k_nat) as usize] = coeff;
                                                                    (*prev_abs
                                                                        .offset((k) as isize)) =
                                                                        absval;
                                                                } else {
                                                                    (*prev_sgn
                                                                        .offset((k) as isize)) = 0;
                                                                    (*prev_abs
                                                                        .offset((k) as isize)) = 0;
                                                                }
                                                            }
                                                            k.prefix_dec();
                                                        }
                                                    }
                                                    if !((num_nzeros)
                                                        <= (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kNumNonZeroTreeSize_85,
                                                        )))
                                                    {
                                                        BrunsliDumpAndAbort_79(
                                                            c"brunsli_encode.cc".as_ptr(),
                                                            1329,
                                                            c"EncodeAC".as_ptr(),
                                                        );
                                                        'loop_: while true {}
                                                    };
                                                    (*CxxVector::element(
                                                        (&mut (*c).prev_num_nonzeros).bind_lvalue(),
                                                        (x as usize),
                                                    )) = (num_nzeros as u8);
                                                    block_state.prefix_inc();
                                                    coeffs_in = (coeffs_in).wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                    prev_sgn = (prev_sgn).wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                    prev_abs = (prev_abs).wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                    prev_row_coeffs = (prev_row_coeffs)
                                                        .wrapping_add(
                                                            (*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut kDCTBlockSize_3,
                                                            ))
                                                                as usize,
                                                        );
                                                    prev_col_coeffs = (prev_col_coeffs)
                                                        .wrapping_add(
                                                            (*std::cell::LazyCell::force_mut(
                                                                &mut *&raw mut kDCTBlockSize_3,
                                                            ))
                                                                as usize,
                                                        );
                                                }
                                                x.prefix_inc();
                                            }
                                        }
                                        prev_row_delta *= -1_i32;
                                    }
                                    {
                                        iy.prefix_inc();
                                        y.prefix_inc()
                                    };
                                }
                            }
                        }
                        i.prefix_inc();
                    }
                }
            }
            mcu_y.prefix_inc();
        }
    }
}
pub unsafe fn PrepareEntropyCodes_189(
    __return: *mut Option<Box<brunsli_internal_enc_EntropyCodes>>,
    mut state: *mut brunsli_internal_enc_State,
) {
    let meta: *mut CxxVector<brunsli_internal_enc_ComponentMeta> = &mut (*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    object!(
        group_context_offsets,
        (CxxVector<u64>),
        |group_context_offsets| Constructor::construct(
            (group_context_offsets),
            (((1_usize).wrapping_add(num_components)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                (*CxxVector::element(
                    (&mut group_context_offsets).bind_lvalue(),
                    ((i).wrapping_add(1_usize)),
                )) = ((*CxxVector::element((meta).bind_lvalue(), (i))).context_offset as u64);
            }
            i.prefix_inc();
        }
    }
    brunsli_internal_enc_EntropySource::Finish(
        LvalueRef::bind(&raw mut (*state).entropy_source),
        __return,
        LvalueRef::bind(&group_context_offsets),
    );
    return;
}
pub unsafe fn BrunsliSerialize_190(
    mut state: *mut brunsli_internal_enc_State,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut skip_sections: u32,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut pos: usize = 0_usize;
    let mut ok: bool = true;
    let encode_section: FnPtr<
        fn(
            u8,
            Option<
                unsafe fn(
                    LvalueRef<Const<brunsli_JPEGData>>,
                    *mut brunsli_internal_enc_State,
                    *mut u8,
                    *mut usize,
                ) -> bool,
            >,
            usize,
        ) -> bool,
    > = lambda!(
        {
            let jpg: *const brunsli_JPEGData = jpg;
            let state: *mut *mut brunsli_internal_enc_State = &mut state;
            let len: *mut *mut usize = &mut len;
            let data: *mut *mut u8 = &mut data;
            let pos: *mut usize = &mut pos;
        },
        |mut tag: u8,
         mut fn_: Option<
            unsafe fn(
                LvalueRef<Const<brunsli_JPEGData>>,
                *mut brunsli_internal_enc_State,
                *mut u8,
                *mut usize,
            ) -> bool,
        >,
         mut size: usize|
         -> bool {
            return EncodeSection_180(
                LvalueRef::bind(jpg),
                (*state),
                tag,
                fn_,
                size,
                (*(*len)),
                (*data),
                (pos),
            );
        }
    );
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureTag_30)) as i32)))
        != 0)
    {
        ok = EncodeSignature_171((*len), data, (&mut pos as *mut usize));
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderTag_31)) as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderTag_31)),
            Some(
                EncodeHeader_173
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            1_usize,
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33))
                as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33)),
            Some(
                EncodeJPEGInternals_175
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            Base128Size_146(EstimateAuxDataSize_144(LvalueRef::bind(jpg))),
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMetaDataTag_32)) as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMetaDataTag_32)),
            Some(
                EncodeMetaData_174
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            Base128Size_146((*len).wrapping_sub(pos)),
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliQuantDataTag_34)) as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliQuantDataTag_34)),
            Some(
                EncodeQuantData_176
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            2_usize,
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35))
                as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35)),
            Some(
                EncodeHistogramData_177
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            Base128Size_146((*len).wrapping_sub(pos)),
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36)) as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36)),
            Some(
                EncodeDCData_178
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            Base128Size_146((*len).wrapping_sub(pos)),
        );
        if !(ok) {
            return false;
        }
    }
    if !(((skip_sections)
        & ((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)) as i32)))
        != 0)
    {
        ok = encode_section.call(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)),
            Some(
                EncodeACData_179
                    as unsafe fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        *mut brunsli_internal_enc_State,
                        *mut u8,
                        *mut usize,
                    ) -> bool,
            ),
            Base128Size_146((*len).wrapping_sub(pos)),
        );
        if !(ok) {
            return false;
        }
    }
    (*len) = pos;
    return true;
}
pub unsafe fn BrunsliEncodeJpeg_191(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(state, brunsli_internal_enc_State::constructor_1());
    let meta: *mut CxxVector<brunsli_internal_enc_ComponentMeta> = &mut state.meta;
    let mut num_components: usize = CxxVector::size((&(*jpg).components).bind_lvalue_const());
    state.use_legacy_context_model = !((((*jpg).version) & (2)) != 0);
    if !(CalculateMeta_186(
        LvalueRef::bind(jpg),
        (&mut state as *mut brunsli_internal_enc_State),
    )) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                (*CxxVector::element((meta).bind_lvalue(), (i))).approx_total_nonzeros =
                    SampleNumNonZeros_181(
                        (&mut (*CxxVector::element((&mut state.meta).bind_lvalue(), (i)))
                            as *mut brunsli_internal_enc_ComponentMeta),
                    );
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                (*CxxVector::element((meta).bind_lvalue(), (i))).context_bits =
                    SelectContextBits_183(
                        ((*CxxVector::element((meta).bind_lvalue(), (i))).approx_total_nonzeros)
                            .wrapping_add(1_usize),
                    );
            }
            i.prefix_inc();
        }
    }
    let mut num_contexts: usize = num_components;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                (*CxxVector::element((meta).bind_lvalue(), (i))).context_offset = num_contexts;
                num_contexts = (num_contexts).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroContextSkip_94))
                        [((*CxxVector::element((meta).bind_lvalue(), (i))).context_bits) as usize]
                        as usize),
                );
            }
            i.prefix_inc();
        }
    }
    state.num_contexts = num_contexts;
    object!(
        dc_prediction_errors,
        (CxxVector<CxxVector<i16>>),
        |dc_prediction_errors| Constructor::construct((dc_prediction_errors), ((num_components),))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                CxxVector::resize(
                    (&mut *CxxVector::element((&mut dc_prediction_errors).bind_lvalue(), (i)))
                        .bind_lvalue(),
                    ((((*CxxVector::element((meta).bind_lvalue(), (i))).width_in_blocks)
                        * ((*CxxVector::element((meta).bind_lvalue(), (i))).height_in_blocks))
                        as usize),
                );
                (*CxxVector::element((meta).bind_lvalue(), (i))).dc_prediction_errors =
                    CxxVector::data(
                        (&mut *CxxVector::element((&mut dc_prediction_errors).bind_lvalue(), (i)))
                            .bind_lvalue(),
                    );
            }
            i.prefix_inc();
        }
    }
    if !(PredictDCCoeffs_185((&mut state as *mut brunsli_internal_enc_State))) {
        return false;
    }
    object!(block_state, (CxxVector<CxxVector<u8>>), |block_state| {
        Constructor::construct((block_state), ((num_components),))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                CxxVector::resize(
                    (&mut *CxxVector::element((&mut block_state).bind_lvalue(), (i))).bind_lvalue(),
                    ((((*CxxVector::element((meta).bind_lvalue(), (i))).width_in_blocks)
                        * ((*CxxVector::element((meta).bind_lvalue(), (i))).height_in_blocks))
                        as usize),
                );
                (*CxxVector::element((meta).bind_lvalue(), (i))).block_state = CxxVector::data(
                    (&mut *CxxVector::element((&mut block_state).bind_lvalue(), (i))).bind_lvalue(),
                );
            }
            i.prefix_inc();
        }
    }
    EncodeDC_187((&mut state as *mut brunsli_internal_enc_State));
    EncodeAC_188((&mut state as *mut brunsli_internal_enc_State));
    object!(
        entropy_codes,
        (Option<Box<brunsli_internal_enc_EntropyCodes>>),
        |entropy_codes| PrepareEntropyCodes_189(
            entropy_codes,
            (&mut state as *mut brunsli_internal_enc_State),
        )
    );
    state.entropy_codes = (entropy_codes)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *mut brunsli_internal_enc_EntropyCodes
        });
    return BrunsliSerialize_190(
        (&mut state as *mut brunsli_internal_enc_State),
        LvalueRef::bind(jpg),
        0_u32,
        data,
        len,
    );
}
pub static mut kMaxBypassHeaderSize_192: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (((5) * (6)) as usize) });
pub unsafe fn GetBrunsliBypassSize_193(mut jpg_size: usize) -> usize {
    return ((jpg_size)
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43))))
    .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxBypassHeaderSize_192)));
}
pub unsafe fn EncodeOriginalJpg_194(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_enc_State,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    if (((*jpg).original_jpg).is_null()) || (((*jpg).original_jpg_size) > (*len)) {
        return false;
    }
    {
        let mut __tmp_36 = { (data as *mut ::libc::c_void) };
        let mut __tmp_37 = { ((*jpg).original_jpg as *const ::libc::c_void) };
        let mut __tmp_38 = { (*jpg).original_jpg_size };
        if (__tmp_38) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_37), (__tmp_36), (__tmp_38))
        }
        (__tmp_36)
    };
    (*len) = (*jpg).original_jpg_size;
    return true;
}
pub unsafe fn BrunsliEncodeJpegBypass_195(
    mut jpg_data: *const u8,
    mut jpg_data_len: usize,
    mut data: *mut u8,
    mut len: *mut usize,
) -> bool {
    let mut pos: usize = 0_usize;
    if !(EncodeSignature_171((*len), data, (&mut pos as *mut usize))) {
        return false;
    }
    object!(jpg, brunsli_JPEGData::constructor_1());
    if !(ReadJpeg_196(
        jpg_data,
        jpg_data_len,
        brunsli_JpegReadMode_JPEG_READ_HEADER,
        (&mut jpg as *mut brunsli_JPEGData),
    )) {
        jpg.width = 0;
        jpg.height = 0;
        CxxVector::resize((&mut jpg.components).bind_lvalue(), (1_usize));
        (*CxxVector::element((&mut jpg.components).bind_lvalue(), (0_usize))).h_samp_factor = 1;
        (*CxxVector::element((&mut jpg.components).bind_lvalue(), (0_usize))).v_samp_factor = 1;
    }
    jpg.version = (*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2));
    jpg.original_jpg = jpg_data;
    jpg.original_jpg_size = jpg_data_len;
    object!(state, brunsli_internal_enc_State::constructor_1());
    if !(EncodeSection_180(
        LvalueRef::bind(&jpg),
        (&mut state as *mut brunsli_internal_enc_State),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderTag_31)),
        Some(
            EncodeHeader_173
                as unsafe fn(
                    LvalueRef<Const<brunsli_JPEGData>>,
                    *mut brunsli_internal_enc_State,
                    *mut u8,
                    *mut usize,
                ) -> bool,
        ),
        1_usize,
        (*len),
        data,
        (&mut pos as *mut usize),
    )) {
        return false;
    }
    if !(EncodeSection_180(
        LvalueRef::bind(&jpg),
        (&mut state as *mut brunsli_internal_enc_State),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliOriginalJpgTag_38)),
        Some(
            EncodeOriginalJpg_194
                as unsafe fn(
                    LvalueRef<Const<brunsli_JPEGData>>,
                    *mut brunsli_internal_enc_State,
                    *mut u8,
                    *mut usize,
                ) -> bool,
        ),
        Base128Size_146(jpg_data_len),
        (*len),
        data,
        (&mut pos as *mut usize),
    )) {
        return false;
    }
    (*len) = pos;
    return true;
}
static mut kGrowMult_165: std::cell::LazyCell<f64> =
    std::cell::LazyCell::new(|| unsafe { 1.2_f64 });
static mut kSpan_169: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 16 });
static mut kStride_182: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 5 });
static mut kContextBits_184: std::cell::LazyCell<[i32; 33]> = std::cell::LazyCell::new(|| unsafe {
    [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 6, 6, 6,
        6, 6, 6,
    ]
});
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HistogramPair {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HistogramPair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_HistogramPair {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_Histogram {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_internal_enc_Histogram {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_internal_enc_Histogram::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_Histogram {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ANSTable {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_DataStream_CodeWord {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_ComponentMeta {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<()> for brunsli_ANSTable {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ANSTable {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_internal_enc_DataStream_CodeWord {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_DataStream_CodeWord {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_internal_enc_ComponentMeta {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_ComponentMeta {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Constructor<()> for brunsli_ComponentStateDC {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_ComponentStateDC::constructor_1(__return);
    }
}
impl Constructor<()> for brunsli_ComponentState {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_ComponentState::constructor_1(__return);
    }
}
impl Constructor<()> for brunsli_JPEGComponent {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_JPEGComponent::constructor_1(__return);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_HuffmanTree {
    pub total_count: u32,
    pub index_left: i16,
    pub index_right_or_value: i16,
}
impl brunsli_HuffmanTree {
    pub unsafe fn constructor_1(this: *mut Self, mut count: u32, mut left: i16, mut right: i16) {
        (&raw mut (*this).total_count).write(count);
        (&raw mut (*this).index_left).write(left);
        (&raw mut (*this).index_right_or_value).write(right);
    }
}
pub unsafe fn StoreVarLenUint8_197(mut n: usize, mut storage: *mut brunsli_Storage) {
    if ((n) == (0_usize)) {
        WriteBits_120(1_usize, 0_u64, storage);
    } else {
        WriteBits_120(1_usize, 1_u64, storage);
        let mut nbits: usize = (Log2FloorNonZero_74((n as u32)) as usize);
        WriteBits_120(3_usize, (nbits as u64), storage);
        ({
            let _n_bits: usize = nbits;
            let _bits: u64 = ((n).wrapping_sub(((1_usize) << (nbits))) as u64);
            WriteBits_120(_n_bits, _bits, storage)
        });
    }
}
pub unsafe fn IndexOf_198(v: LvalueRef<Const<CxxVector<u32>>>, mut value: u32) -> usize {
    let v = (v.as_ptr() as *const CxxVector<u32>);
    let mut i: usize = 0_usize;
    'loop_: while ((i) < (CxxVector::size((v).bind_lvalue_const()))) {
        'for_body: {
            if ((*CxxVector::element_const((v).bind_lvalue_const(), (i))) == (value)) {
                return i;
            }
        }
        i.prefix_inc();
    }
    return i;
}
pub unsafe fn MoveToFront_199(mut v: *mut CxxVector<u32>, mut index: usize) {
    let mut value: u32 = (*CxxVector::element((v).bind_lvalue(), (index)));
    {
        let mut i: usize = index;
        'loop_: while ((i) != (0_usize)) {
            'for_body: {
                (*CxxVector::element((v).bind_lvalue(), (i))) =
                    (*CxxVector::element((v).bind_lvalue(), ((i).wrapping_sub(1_usize))));
            }
            i.prefix_dec();
        }
    }
    (*CxxVector::element((v).bind_lvalue(), (0_usize))) = value;
}
pub unsafe fn MoveToFrontTransform_200(
    __return: *mut CxxVector<u32>,
    v: LvalueRef<Const<CxxVector<u32>>>,
) {
    let v = (v.as_ptr() as *const CxxVector<u32>);
    if CxxVector::empty((v).bind_lvalue_const()) {
        Constructor::construct((__return), ((v).bind_lvalue_const(),));
        return;
    }
    let mut max_value: u32 = {
        temporary!(__tmp_1: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_0: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        (*((Indirection::indirection(
            (temporary!(__tmp_0, {
                let __it = (temporary!(__tmp_1 = CxxVector::begin_const((v).bind_lvalue_const())))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_2 = CxxVector::end_const((v).bind_lvalue_const())))
                    .bind_parameter_object()
                    .as_ptr();
                Constructor::construct((&raw mut __tmp_0), (__it.bind_lvalue_const(),));
                if NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.bind_lvalue_const(),
                        __last.bind_lvalue_const(),
                    ) {
                        if LessThanComparable::is_less(
                            Indirection::indirection((&raw mut __tmp_0).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const()),
                        ) {
                            CopyAssignable::copy_assign(
                                (&raw mut __tmp_0).bind_lvalue(),
                                __it.bind_lvalue_const(),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                    }
                }
            }))
            .bind_lvalue_const(),
        ))
        .as_ptr() as *const u32))
    };
    object!(mtf, (CxxVector<u32>), |mtf| Constructor::construct(
        (mtf),
        ((((max_value).wrapping_add(1_u32)) as usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) <= (max_value)) {
            'for_body: {
                (*CxxVector::element((&mut mtf).bind_lvalue(), (i as usize))) = i;
            }
            i.prefix_inc();
        }
    }
    object!(result, (CxxVector<u32>), |result| Constructor::construct(
        (result),
        ((CxxVector::size((v).bind_lvalue_const())),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((v).bind_lvalue_const()))) {
            'for_body: {
                let mut index: usize = IndexOf_198(
                    LvalueRef::bind(&mtf),
                    (*CxxVector::element_const((v).bind_lvalue_const(), (i))),
                );
                if !((index) < (CxxVector::size((&mut mtf).bind_lvalue_const()))) {
                    BrunsliDumpAndAbort_79(
                        c"context_map_encode.cc".as_ptr(),
                        60,
                        c"MoveToFrontTransform".as_ptr(),
                    );
                    'loop_: while true {}
                };
                (*CxxVector::element((&mut result).bind_lvalue(), (i))) = (index as u32);
                MoveToFront_199((&mut mtf as *mut CxxVector<u32>), index);
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn RunLengthCodeZeros_201(
    v_in: LvalueRef<Const<CxxVector<u32>>>,
    mut max_run_length_prefix: *mut u32,
    mut v_out: *mut CxxVector<u32>,
    mut extra_bits: *mut CxxVector<u32>,
) {
    let v_in = (v_in.as_ptr() as *const CxxVector<u32>);
    let mut max_reps: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((v_in).bind_lvalue_const()))) {
            'loop_: while ((i) < (CxxVector::size((v_in).bind_lvalue_const())))
                && ((*CxxVector::element_const((v_in).bind_lvalue_const(), (i))) != (0_u32))
            {
                i.prefix_inc();
            }
            let mut i0: usize = i;
            'loop_: while ((i) < (CxxVector::size((v_in).bind_lvalue_const())))
                && ((*CxxVector::element_const((v_in).bind_lvalue_const(), (i))) == (0_u32))
            {
                i.prefix_inc();
            }
            {
                temporary!(__tmp_3: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_4: u64 = ZeroInitialization::zero_init());
                max_reps = (({
                    temporary!(__tmp_3 = ((i).wrapping_sub(i0) as u64));
                    temporary!(__tmp_4 = (max_reps as u64));
                    (*{
                        let __a: *const _ = (&mut __tmp_3);
                        let __b: *const _ = (&mut __tmp_4);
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
    let mut max_prefix: u32 = (if ((max_reps) > (0_usize)) {
        Log2FloorNonZero_74((max_reps as u32))
    } else {
        0
    } as u32);
    max_prefix = (*{
        let __a: *const _ = (&mut max_prefix);
        let __b: *const _ = (max_run_length_prefix);
        if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
            __b
        } else {
            __a
        }
    });
    (*max_run_length_prefix) = max_prefix;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((v_in).bind_lvalue_const()))) {
            if ((*CxxVector::element_const((v_in).bind_lvalue_const(), (i))) != (0_u32)) {
                CxxVector::push_back_rvalue(
                    (v_out).bind_lvalue(),
                    (&mut ((*CxxVector::element_const((v_in).bind_lvalue_const(), (i)))
                        .wrapping_add((*max_run_length_prefix))))
                        .bind_rvalue(),
                );
                CxxVector::push_back_rvalue(
                    (extra_bits).bind_lvalue(),
                    (&mut (0_u32)).bind_rvalue(),
                );
                i.prefix_inc();
            } else {
                let mut reps: u32 = 1_u32;
                {
                    let mut k: usize = (i).wrapping_add(1_usize);
                    'loop_: while ((k) < (CxxVector::size((v_in).bind_lvalue_const())))
                        && ((*CxxVector::element_const((v_in).bind_lvalue_const(), (k))) == (0_u32))
                    {
                        'for_body: {
                            reps.prefix_inc();
                        }
                        k.prefix_inc();
                    }
                }
                i = (i).wrapping_add((reps as usize));
                'loop_: while ((reps) != (0_u32)) {
                    if ((reps) < ((2_u32) << (max_prefix))) {
                        let mut run_length_prefix: u32 = (Log2FloorNonZero_74(reps) as u32);
                        CxxVector::push_back(
                            (v_out).bind_lvalue(),
                            (&mut run_length_prefix).bind_lvalue_const(),
                        );
                        CxxVector::push_back_rvalue(
                            (extra_bits).bind_lvalue(),
                            (&mut ((reps).wrapping_sub(((1_u32) << (run_length_prefix)))))
                                .bind_rvalue(),
                        );
                        break;
                    } else {
                        CxxVector::push_back(
                            (v_out).bind_lvalue(),
                            (&mut max_prefix).bind_lvalue_const(),
                        );
                        CxxVector::push_back_rvalue(
                            (extra_bits).bind_lvalue(),
                            (&mut (((1_u32) << (max_prefix)).wrapping_sub((1_u32 as u32))))
                                .bind_rvalue(),
                        );
                        reps = (reps)
                            .wrapping_sub(((2_u32) << (max_prefix)).wrapping_sub((1_u32 as u32)));
                    }
                }
            };
        }
    }
}
pub unsafe fn EncodeContextMap_164(
    context_map: LvalueRef<Const<CxxVector<u32>>>,
    mut num_clusters: usize,
    mut storage: *mut brunsli_Storage,
) {
    let context_map = (context_map.as_ptr() as *const CxxVector<u32>);
    StoreVarLenUint8_197((num_clusters).wrapping_sub(1_usize), storage);
    if ((num_clusters) == (1_usize)) {
        return;
    }
    object!(
        transformed_symbols,
        (CxxVector<u32>),
        |transformed_symbols| MoveToFrontTransform_200(
            transformed_symbols,
            LvalueRef::bind(context_map),
        )
    );
    object!(rle_symbols, (CxxVector<u32>), |rle_symbols| {
        Constructor::construct((rle_symbols), ())
    });
    object!(extra_bits, (CxxVector<u32>), |extra_bits| {
        Constructor::construct((extra_bits), ())
    });
    let mut max_run_length_prefix: u32 = 6_u32;
    RunLengthCodeZeros_201(
        LvalueRef::bind(&transformed_symbols),
        (&mut max_run_length_prefix as *mut u32),
        (&mut rle_symbols as *mut CxxVector<u32>),
        (&mut extra_bits as *mut CxxVector<u32>),
    );
    let mut symbol_histogram: [u32; 272] = [0_u32; 272];
    {
        let mut __tmp_5 = { (symbol_histogram.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_5) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[u32; 272]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_5)
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut rle_symbols).bind_lvalue_const()))) {
            'for_body: {
                symbol_histogram
                    [(*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i))) as usize]
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    let mut use_rle: bool = ((max_run_length_prefix) > (0_u32));
    WriteBits_120(1_usize, (use_rle as u64), storage);
    if use_rle {
        WriteBits_120(
            4_usize,
            (((max_run_length_prefix).wrapping_sub(1_u32)) as u64),
            storage,
        );
    }
    let mut bit_depths: [u8; 272] = [0_u8; 272];
    let mut bit_codes: [u16; 272] = [0_u16; 272];
    {
        let mut __tmp_6 = { (bit_depths.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_6) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[u8; 272]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_6)
    };
    {
        let mut __tmp_7 = { (bit_codes.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_7) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[u16; 272]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_7)
    };
    BuildAndStoreHuffmanTree_202(
        (symbol_histogram.as_mut_ptr()).cast_const(),
        (num_clusters).wrapping_add((max_run_length_prefix as usize)),
        bit_depths.as_mut_ptr(),
        bit_codes.as_mut_ptr(),
        storage,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut rle_symbols).bind_lvalue_const()))) {
            'for_body: {
                ({
                    let _n_bits: usize = (bit_depths
                        [(*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i))) as usize]
                        as usize);
                    let _bits: u64 = (bit_codes
                        [(*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i))) as usize]
                        as u64);
                    WriteBits_120(_n_bits, _bits, storage)
                });
                if ((*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i))) > (0_u32))
                    && ((*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i)))
                        <= (max_run_length_prefix))
                {
                    ({
                        let _n_bits: usize =
                            ((*CxxVector::element((&mut rle_symbols).bind_lvalue(), (i))) as usize);
                        let _bits: u64 =
                            ((*CxxVector::element((&mut extra_bits).bind_lvalue(), (i))) as u64);
                        WriteBits_120(_n_bits, _bits, storage)
                    });
                }
            }
            i.prefix_inc();
        }
    }
    WriteBits_120(1_usize, 1_u64, storage);
}
pub unsafe fn GetPopulationCountPrecision_203(mut logcount: u32) -> u32 {
    return (((logcount).wrapping_add(1_u32)) >> (1));
}
pub static mut kHistogramLengthBitLengths_204: std::cell::LazyCell<[u8; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            8_u8, 8_u8, 6_u8, 6_u8, 6_u8, 5_u8, 4_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8,
            5_u8, 7_u8,
        ]
    });
pub static mut kHistogramLengthSymbols_205: std::cell::LazyCell<[u16; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            127_u16, 255_u16, 15_u16, 47_u16, 31_u16, 7_u16, 3_u16, 0_u16, 4_u16, 2_u16, 6_u16,
            1_u16, 5_u16, 11_u16, 23_u16, 63_u16,
        ]
    });
pub static mut kLogCountBitLengths_206: std::cell::LazyCell<[u8; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            5_u8, 4_u8, 4_u8, 4_u8, 3_u8, 3_u8, 2_u8, 3_u8, 3_u8, 6_u8, 6_u8,
        ]
    });
pub static mut kLogCountSymbols_207: std::cell::LazyCell<[u16; 11]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            15_u16, 3_u16, 11_u16, 7_u16, 2_u16, 6_u16, 0_u16, 1_u16, 5_u16, 31_u16, 63_u16,
        ]
    });
pub unsafe fn SmallestIncrement_208(mut count: i32) -> i32 {
    if !((count) > (0)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            39,
            c"SmallestIncrement".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut bits: i32 = Log2FloorNonZero_74((count as u32));
    let mut drop_bits: i32 =
        (((bits as u32).wrapping_sub(GetPopulationCountPrecision_203((bits as u32)))) as i32);
    return ((1) << (drop_bits));
}
pub unsafe fn RebalanceHistogram_209(
    mut targets: *const f32,
    mut max_symbol: i32,
    mut table_size: i32,
    mut omit_pos: *mut i32,
    mut counts: *mut i32,
) -> bool {
    if !((table_size) >= (2)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            48,
            c"RebalanceHistogram".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut sum: i32 = 0;
    let mut sum_nonrounded: f32 = (0_f64 as f32);
    let mut remainder_pos: i32 = -1_i32;
    let mut remainder_log: i32 = -1_i32;
    {
        let mut n: i32 = 0;
        'loop_: while ((n) < (max_symbol)) {
            'for_body: {
                if ((*targets.offset((n) as isize)) > (0_f32)) {
                    sum_nonrounded += (*targets.offset((n) as isize));
                    (*counts.offset((n) as isize)) =
                        (((((*targets.offset((n) as isize)) as f64) + (0.5_f64)) as u32) as i32);
                    if ((*counts.offset((n) as isize)) == (0)) {
                        (*counts.offset((n) as isize)) = 1;
                    }
                    if ((*counts.offset((n) as isize)) == (table_size)) {
                        (*counts.offset((n) as isize)) = ((table_size) - (1));
                    }
                    let mut inc: i32 = SmallestIncrement_208((*counts.offset((n) as isize)));
                    (*counts.offset((n) as isize)) -=
                        ((*counts.offset((n) as isize)) & ((inc) - (1)));
                    let target: f32 = if false {
                        ((sum_nonrounded) - (sum as f32))
                    } else {
                        (*targets.offset((n) as isize))
                    };
                    if ((*counts.offset((n) as isize)) == (0))
                        || (((target) > (((*counts.offset((n) as isize)) + ((inc) / (2))) as f32))
                            && (((*counts.offset((n) as isize)) + (inc)) < (table_size)))
                    {
                        (*counts.offset((n) as isize)) += inc;
                    }
                    sum += (*counts.offset((n) as isize));
                    let count_log: i32 =
                        Log2FloorNonZero_74(((*counts.offset((n) as isize)) as u32));
                    if ((count_log) > (remainder_log)) {
                        remainder_pos = n;
                        remainder_log = count_log;
                    }
                }
            }
            n.prefix_inc();
        }
    }
    if !((remainder_pos) != (-1_i32)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            81,
            c"RebalanceHistogram".as_ptr(),
        );
        'loop_: while true {}
    };
    (*counts.offset((remainder_pos) as isize)) -= ((sum) - (table_size));
    (*omit_pos) = remainder_pos;
    return ((*counts.offset((remainder_pos) as isize)) > (0));
}
pub unsafe fn RebalanceHistogram_210(
    mut targets: *const f32,
    mut max_symbol: i32,
    mut table_size: i32,
    mut omit_pos: *mut i32,
    mut counts: *mut i32,
) -> bool {
    if !((table_size) >= (2)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            48,
            c"RebalanceHistogram".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut sum: i32 = 0;
    let mut sum_nonrounded: f32 = (0_f64 as f32);
    let mut remainder_pos: i32 = -1_i32;
    let mut remainder_log: i32 = -1_i32;
    {
        let mut n: i32 = 0;
        'loop_: while ((n) < (max_symbol)) {
            'for_body: {
                if ((*targets.offset((n) as isize)) > (0_f32)) {
                    sum_nonrounded += (*targets.offset((n) as isize));
                    (*counts.offset((n) as isize)) =
                        (((((*targets.offset((n) as isize)) as f64) + (0.5_f64)) as u32) as i32);
                    if ((*counts.offset((n) as isize)) == (0)) {
                        (*counts.offset((n) as isize)) = 1;
                    }
                    if ((*counts.offset((n) as isize)) == (table_size)) {
                        (*counts.offset((n) as isize)) = ((table_size) - (1));
                    }
                    let mut inc: i32 = SmallestIncrement_208((*counts.offset((n) as isize)));
                    (*counts.offset((n) as isize)) -=
                        ((*counts.offset((n) as isize)) & ((inc) - (1)));
                    let target: f32 = if true {
                        ((sum_nonrounded) - (sum as f32))
                    } else {
                        (*targets.offset((n) as isize))
                    };
                    if ((*counts.offset((n) as isize)) == (0))
                        || (((target) > (((*counts.offset((n) as isize)) + ((inc) / (2))) as f32))
                            && (((*counts.offset((n) as isize)) + (inc)) < (table_size)))
                    {
                        (*counts.offset((n) as isize)) += inc;
                    }
                    sum += (*counts.offset((n) as isize));
                    let count_log: i32 =
                        Log2FloorNonZero_74(((*counts.offset((n) as isize)) as u32));
                    if ((count_log) > (remainder_log)) {
                        remainder_pos = n;
                        remainder_log = count_log;
                    }
                }
            }
            n.prefix_inc();
        }
    }
    if !((remainder_pos) != (-1_i32)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            81,
            c"RebalanceHistogram".as_ptr(),
        );
        'loop_: while true {}
    };
    (*counts.offset((remainder_pos) as isize)) -= ((sum) - (table_size));
    (*omit_pos) = remainder_pos;
    return ((*counts.offset((remainder_pos) as isize)) > (0));
}
pub unsafe fn NormalizeCounts_124(
    mut counts: *mut i32,
    mut omit_pos: *mut i32,
    length: i32,
    precision_bits: i32,
    mut num_symbols: *mut i32,
    mut symbols: *mut i32,
) {
    if !((precision_bits) > (0)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            89,
            c"NormalizeCounts".as_ptr(),
        );
        'loop_: while true {}
    };
    let table_size: i32 = ((1) << (precision_bits));
    let mut total: u64 = 0_u64;
    let mut max_symbol: i32 = 0;
    let mut symbol_count: i32 = 0;
    {
        let mut n: i32 = 0;
        'loop_: while ((n) < (length)) {
            'for_body: {
                total = (total).wrapping_add(((*counts.offset((n) as isize)) as u64));
                if ((*counts.offset((n) as isize)) > (0)) {
                    if ((symbol_count)
                        < (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kMaxNumSymbolsForSmallCode_121,
                        )))
                    {
                        (*symbols.offset((symbol_count) as isize)) = n;
                    }
                    symbol_count.prefix_inc();
                    max_symbol = ((n) + (1));
                }
            }
            n.prefix_inc();
        }
    }
    (*num_symbols) = symbol_count;
    if ((symbol_count) == (0)) {
        return;
    }
    if ((symbol_count) == (1)) {
        (*counts.offset((*symbols.offset((0) as isize)) as isize)) = table_size;
        return;
    }
    if !((symbol_count) <= (table_size)) {
        BrunsliDumpAndAbort_79(
            c"histogram_encode.cc".as_ptr(),
            112,
            c"NormalizeCounts".as_ptr(),
        );
        'loop_: while true {}
    };
    let norm: f32 = (((1_f32) * (table_size as f32)) / (total as f32));
    let mut targets: [f32; 18] = [0_f32; 18];
    {
        let mut n: i32 = 0;
        'loop_: while ((n) < (max_symbol)) {
            'for_body: {
                targets[(n) as usize] = ((norm) * ((*counts.offset((n) as isize)) as f32));
            }
            n.prefix_inc();
        }
    }
    if !(RebalanceHistogram_209(
        (targets.as_mut_ptr()).cast_const(),
        max_symbol,
        table_size,
        omit_pos,
        counts,
    )) {
        if !(RebalanceHistogram_210(
            (targets.as_mut_ptr()).cast_const(),
            max_symbol,
            table_size,
            omit_pos,
            counts,
        )) {
            BrunsliDumpAndAbort_79(
                c"histogram_encode.cc".as_ptr(),
                126,
                c"NormalizeCounts".as_ptr(),
            );
            'loop_: while true {}
        };
    }
}
pub unsafe fn EncodeCounts_125(
    mut counts: *const i32,
    omit_pos: i32,
    num_symbols: i32,
    mut symbols: *const i32,
    mut storage: *mut brunsli_Storage,
) {
    let mut max_bits: i32 = 5;
    if ((num_symbols) <= (2)) {
        WriteBits_120(1_usize, 1_u64, storage);
        if ((num_symbols) == (0)) {
            WriteBits_120((((max_bits) + (1)) as usize), 0_u64, storage);
        } else {
            WriteBits_120(1_usize, (((num_symbols) - (1)) as u64), storage);
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (num_symbols)) {
                    'for_body: {
                        WriteBits_120(
                            (max_bits as usize),
                            ((*symbols.offset((i) as isize)) as u64),
                            storage,
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        if ((num_symbols) == (2)) {
            WriteBits_120(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                    as usize),
                ((*counts.offset((*symbols.offset((0) as isize)) as isize)) as u64),
                storage,
            );
        }
    } else {
        WriteBits_120(1_usize, 0_u64, storage);
        let mut length: i32 = 0;
        let mut logcounts: [i32; 18] = [0_i32; 18];
        let mut omit_log: i32 = 0;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (18)) {
                'for_body: {
                    if !((*counts.offset((i) as isize))
                        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_TAB_SIZE_1)))
                    {
                        BrunsliDumpAndAbort_79(
                            c"histogram_encode.cc".as_ptr(),
                            155,
                            c"EncodeCounts".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    if !((*counts.offset((i) as isize)) >= (0)) {
                        BrunsliDumpAndAbort_79(
                            c"histogram_encode.cc".as_ptr(),
                            156,
                            c"EncodeCounts".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    if ((i) == (omit_pos)) {
                        length = ((i) + (1));
                    } else if ((*counts.offset((i) as isize)) > (0)) {
                        logcounts[(i) as usize] =
                            ((Log2FloorNonZero_74(((*counts.offset((i) as isize)) as u32))) + (1));
                        length = ((i) + (1));
                        if ((i) < (omit_pos)) {
                            {
                                temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
                                omit_log = {
                                    temporary!(__tmp_0 = ((logcounts[(i) as usize]) + (1)));
                                    (*{
                                        let __a: *const _ = (&mut omit_log);
                                        let __b: *const _ = (&mut __tmp_0);
                                        if LessThanComparable::is_less(
                                            __a.bind_lvalue_const(),
                                            __b.bind_lvalue_const(),
                                        ) {
                                            __b
                                        } else {
                                            __a
                                        }
                                    })
                                }
                            };
                        } else {
                            omit_log = (*{
                                let __a: *const _ = (&mut omit_log);
                                let __b: *const _ = (&mut logcounts[(i) as usize]);
                                if LessThanComparable::is_less(
                                    __a.bind_lvalue_const(),
                                    __b.bind_lvalue_const(),
                                ) {
                                    __b
                                } else {
                                    __a
                                }
                            });
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        logcounts[(omit_pos) as usize] = omit_log;
        ({
            let _n_bits: usize =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHistogramLengthBitLengths_204))
                    [((length) - (3)) as usize] as usize);
            let _bits: u64 =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHistogramLengthSymbols_205))
                    [((length) - (3)) as usize] as u64);
            WriteBits_120(_n_bits, _bits, storage)
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (length)) {
                'for_body: {
                    ({
                        let _n_bits: usize = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kLogCountBitLengths_206,
                        ))[(logcounts[(i) as usize]) as usize]
                            as usize);
                        let _bits: u64 =
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kLogCountSymbols_207))
                                [(logcounts[(i) as usize]) as usize]
                                as u64);
                        WriteBits_120(_n_bits, _bits, storage)
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (length)) {
                'for_body: {
                    if ((logcounts[(i) as usize]) > (1)) && ((i) != (omit_pos)) {
                        let mut bitcount: i32 = (GetPopulationCountPrecision_203(
                            (((logcounts[(i) as usize]) - (1)) as u32),
                        ) as i32);
                        let mut drop_bits: i32 = (((logcounts[(i) as usize]) - (1)) - (bitcount));
                        if !(((*counts.offset((i) as isize)) & (((1) << (drop_bits)) - (1))) == (0))
                        {
                            BrunsliDumpAndAbort_79(
                                c"histogram_encode.cc".as_ptr(),
                                184,
                                c"EncodeCounts".as_ptr(),
                            );
                            'loop_: while true {}
                        };
                        ({
                            let _n_bits: usize = (bitcount as usize);
                            let _bits: u64 = ((((*counts.offset((i) as isize)) >> (drop_bits))
                                - ((1) << (bitcount)))
                                as u64);
                            WriteBits_120(_n_bits, _bits, storage)
                        });
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
pub unsafe fn PopulationCost_131(mut data: *const i32, mut total_count: i32) -> f64 {
    if ((total_count) == (0)) {
        return 7_f64;
    }
    let mut entropy_bits: f64 = (((total_count)
        * (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)))
        as f64);
    let mut histogram_bits: i32 = 0;
    let mut count: i32 = 0;
    let mut length: i32 = 0;
    if ((total_count) > (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_TAB_SIZE_1))) {
        let mut total: u64 = (total_count as u64);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (18)) {
                'for_body: {
                    if ((*data.offset((i) as isize)) > (0)) {
                        count.prefix_inc();
                        length = i;
                    }
                }
                i.prefix_inc();
            }
        }
        if ((count) == (1)) {
            return 7_f64;
        }
        length.prefix_inc();
        let max0: u64 = (((total).wrapping_mul((length as u64)))
            >> ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                as u64));
        let max1: u64 = (((max0).wrapping_mul((length as u64)))
            >> ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                as u64));
        let min_base: u64 = ((((total).wrapping_add(max0)).wrapping_add(max1))
            >> ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                as u64));
        total = (total).wrapping_add((min_base).wrapping_mul((count as u64)));
        let kFixBits: i64 = 32_i64;
        let kFixOne: i64 = ((1_i64) << (kFixBits));
        let kDescaleBits: i64 = ((kFixBits)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                as i64));
        let kDescaleOne: i64 = ((1_i64) << (kDescaleBits));
        let kDescaleMask: i64 = ((kDescaleOne) - (1_i64));
        let mult: u32 = (((kFixOne as u64).wrapping_div(total)) as u32);
        let error: u32 = (((kFixOne as u64).wrapping_rem(total)) as u32);
        let mut cumul: u32 = error;
        if ((error as i64) < (kDescaleOne)) {
            cumul = ((cumul as i64) + (((kDescaleOne) - (error as i64)) >> (1))) as u32;
        }
        if ((*data.offset((0) as isize)) > (0)) {
            let mut c: u64 = ((((*data.offset((0) as isize)) as u64).wrapping_add(min_base))
                .wrapping_mul((mult as u64)))
            .wrapping_add((cumul as u64));
            let mut c_descaled: u64 = ((c) >> (kDescaleBits));
            if !((c_descaled) < ((1_u64) << (31))) {
                BrunsliDumpAndAbort_79(
                    c"histogram_encode.cc".as_ptr(),
                    236,
                    c"PopulationCost".as_ptr(),
                );
                'loop_: while true {}
            };
            let mut log2count: f64 = FastLog2_127((c_descaled as i32));
            entropy_bits -= (((*data.offset((0) as isize)) as f64) * (log2count));
            cumul = (((c) & (kDescaleMask as u64)) as u32);
        }
        {
            let mut i: i32 = 1;
            'loop_: while ((i) < (length)) {
                'for_body: {
                    if ((*data.offset((i) as isize)) > (0)) {
                        let mut c: u64 = ((((*data.offset((i) as isize)) as u64)
                            .wrapping_add(min_base))
                        .wrapping_mul((mult as u64)))
                        .wrapping_add((cumul as u64));
                        let mut c_descaled: u64 = ((c) >> (kDescaleBits));
                        if !((c_descaled) < ((1_u64) << (31))) {
                            BrunsliDumpAndAbort_79(
                                c"histogram_encode.cc".as_ptr(),
                                245,
                                c"PopulationCost".as_ptr(),
                            );
                            'loop_: while true {}
                        };
                        let mut log2count: f64 = FastLog2_127((c_descaled as i32));
                        let mut log2floor: i32 = (log2count as i32);
                        entropy_bits -= (((*data.offset((i) as isize)) as f64) * (log2count));
                        histogram_bits += log2floor;
                        histogram_bits += ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kLogCountBitLengths_206,
                        ))[((log2floor) + (1)) as usize]
                            as i32);
                        cumul = (((c) & (kDescaleMask as u64)) as u32);
                    } else {
                        histogram_bits += ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kLogCountBitLengths_206,
                        ))[(0) as usize] as i32);
                    }
                }
                i.prefix_inc();
            }
        }
    } else {
        let mut log2norm: f64 =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)) as f64)
                - (FastLog2_127(total_count)));
        if ((*data.offset((0) as isize)) > (0)) {
            let mut log2count: f64 = ((FastLog2_127((*data.offset((0) as isize)))) + (log2norm));
            entropy_bits -= (((*data.offset((0) as isize)) as f64) * (log2count));
            length = 0;
            count.prefix_inc();
        }
        {
            let mut i: i32 = 1;
            'loop_: while ((i) < (18)) {
                'for_body: {
                    if ((*data.offset((i) as isize)) > (0)) {
                        let mut log2count: f64 =
                            ((FastLog2_127((*data.offset((i) as isize)))) + (log2norm));
                        let mut log2floor: i32 = (log2count as i32);
                        entropy_bits -= (((*data.offset((i) as isize)) as f64) * (log2count));
                        if ((log2floor)
                            >= (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0,
                            )))
                        {
                            log2floor = ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0,
                            )) - (1));
                        }
                        histogram_bits = ((histogram_bits as u32)
                            .wrapping_add(GetPopulationCountPrecision_203((log2floor as u32))))
                            as i32;
                        histogram_bits += ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kLogCountBitLengths_206,
                        ))[((log2floor) + (1)) as usize]
                            as i32);
                        length = i;
                        count.prefix_inc();
                    } else {
                        histogram_bits += ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kLogCountBitLengths_206,
                        ))[(0) as usize] as i32);
                    }
                }
                i.prefix_inc();
            }
        }
        length.prefix_inc();
    }
    if ((count) == (1)) {
        return 7_f64;
    }
    if ((count) == (2)) {
        return (((((entropy_bits as i32) + (1)) + (12))
            + (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0)))
            as f64);
    }
    histogram_bits +=
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHistogramLengthBitLengths_204))
            [((length) - (3)) as usize] as i32);
    return ((((histogram_bits) + (entropy_bits as i32)) + (1)) as f64);
}
pub static mut kCodeLengthCodes_211: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 18 });
pub unsafe fn StoreHuffmanTreeOfHuffmanTreeToBitMask_212(
    num_codes: i32,
    mut code_length_bitdepth: *const u8,
    mut storage: *mut brunsli_Storage,
) {
    let mut codes_to_store: usize =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_211)) as usize);
    if ((num_codes) > (1)) {
        'loop_: while ((codes_to_store) > (0_usize)) {
            'for_body: {
                if (((*code_length_bitdepth.offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStorageOrder_213))
                        [((codes_to_store).wrapping_sub(1_usize))]) as isize,
                )) as i32)
                    != (0))
                {
                    break 'loop_;
                }
            }
            codes_to_store.prefix_dec();
        }
    }
    let mut skip_some: usize = 0_usize;
    if (((*code_length_bitdepth.offset(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStorageOrder_213))[(0) as usize])
            as isize,
    )) as i32)
        == (0))
        && (((*code_length_bitdepth.offset(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStorageOrder_213))[(1) as usize])
                as isize,
        )) as i32)
            == (0))
    {
        skip_some = 2_usize;
        if (((*code_length_bitdepth.offset(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStorageOrder_213))[(2) as usize])
                as isize,
        )) as i32)
            == (0))
        {
            skip_some = 3_usize;
        }
    }
    WriteBits_120(2_usize, (skip_some as u64), storage);
    {
        let mut i: usize = skip_some;
        'loop_: while ((i) < (codes_to_store)) {
            'for_body: {
                let mut l: usize = ((*code_length_bitdepth.offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kStorageOrder_213))[(i)])
                        as isize,
                )) as usize);
                ({
                    let _n_bits: usize = ((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kHuffmanBitLengthHuffmanCodeBitLengths_215,
                    ))[(l)] as usize);
                    let _bits: u64 = ((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kHuffmanBitLengthHuffmanCodeSymbols_214,
                    ))[(l)] as u64);
                    WriteBits_120(_n_bits, _bits, storage)
                });
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn StoreHuffmanTreeToBitMask_216(
    huffman_tree_size: usize,
    mut huffman_tree: *const u8,
    mut huffman_tree_extra_bits: *const u8,
    mut code_length_bitdepth: *const u8,
    mut code_length_bitdepth_symbols: *const u16,
    mut storage: *mut brunsli_Storage,
) {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (huffman_tree_size)) {
            'for_body: {
                let mut ix: usize = ((*huffman_tree.offset((i) as isize)) as usize);
                ({
                    let _n_bits: usize = ((*code_length_bitdepth.offset((ix) as isize)) as usize);
                    let _bits: u64 = ((*code_length_bitdepth_symbols.offset((ix) as isize)) as u64);
                    WriteBits_120(_n_bits, _bits, storage)
                });
                'switch: {
                    match { ix } {
                        __v if __v == 16_usize => {
                            WriteBits_120(
                                2_usize,
                                ((*huffman_tree_extra_bits.offset((i) as isize)) as u64),
                                storage,
                            );
                            break 'switch;
                        }
                        __v if __v == 17_usize => {
                            WriteBits_120(
                                3_usize,
                                ((*huffman_tree_extra_bits.offset((i) as isize)) as u64),
                                storage,
                            );
                            break 'switch;
                        }
                        _ => {}
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn StoreSimpleHuffmanTree_217(
    mut depths: *const u8,
    mut symbols: *mut usize,
    mut num_symbols: usize,
    mut max_bits: usize,
    mut storage: *mut brunsli_Storage,
) {
    WriteBits_120(2_usize, 1_u64, storage);
    WriteBits_120(
        2_usize,
        ((num_symbols).wrapping_sub(1_usize) as u64),
        storage,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_symbols)) {
            'for_body: {
                {
                    let mut j: usize = (i).wrapping_add(1_usize);
                    'loop_: while ((j) < (num_symbols)) {
                        'for_body: {
                            if (((*depths.offset((*symbols.offset((j) as isize)) as isize)) as i32)
                                < ((*depths.offset((*symbols.offset((i) as isize)) as isize))
                                    as i32))
                            {
                                swap(
                                    ((symbols.offset((j) as isize) as *mut usize).cast::<u64>())
                                        .bind_lvalue(),
                                    ((symbols.offset((i) as isize) as *mut usize).cast::<u64>())
                                        .bind_lvalue(),
                                );
                            }
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    if ((num_symbols) == (2_usize)) {
        WriteBits_120(max_bits, ((*symbols.offset((0) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((1) as isize)) as u64), storage);
    } else if ((num_symbols) == (3_usize)) {
        WriteBits_120(max_bits, ((*symbols.offset((0) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((1) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((2) as isize)) as u64), storage);
    } else {
        WriteBits_120(max_bits, ((*symbols.offset((0) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((1) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((2) as isize)) as u64), storage);
        WriteBits_120(max_bits, ((*symbols.offset((3) as isize)) as u64), storage);
        WriteBits_120(
            1_usize,
            (if (((*depths.offset((*symbols.offset((0) as isize)) as isize)) as i32) == (1)) {
                1
            } else {
                0
            } as u64),
            storage,
        );
    }
}
pub unsafe fn StoreHuffmanTree_218(
    mut depths: *const u8,
    mut num: usize,
    mut storage: *mut brunsli_Storage,
) {
    let mut arena: Option<Box<[u8]>> = Some(Box::from_raw(
        (Box::leak(
            (0..(2_usize).wrapping_mul(num))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        )),
    ));
    let _dtor_arena = DestroyGuard::new(&raw mut arena);
    let mut huffman_tree: *mut u8 = (arena)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    let mut huffman_tree_extra_bits: *mut u8 = (arena)
        .as_deref_mut()
        .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr())
        .offset((num) as isize);
    let mut huffman_tree_size: usize = 0_usize;
    WriteHuffmanTree_219(
        depths,
        num,
        (&mut huffman_tree_size as *mut usize),
        huffman_tree,
        huffman_tree_extra_bits,
    );
    let mut huffman_tree_histogram: [u32; 18] = [0_u32; 18];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (huffman_tree_size)) {
            'for_body: {
                huffman_tree_histogram[(*huffman_tree.offset((i) as isize)) as usize].prefix_inc();
            }
            i.prefix_inc();
        }
    }
    let mut num_codes: i32 = 0;
    let mut code: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_211)))
        {
            'for_body: {
                if (huffman_tree_histogram[(i) as usize] != 0) {
                    if ((num_codes) == (0)) {
                        code = i;
                        num_codes = 1;
                    } else if ((num_codes) == (1)) {
                        num_codes = 2;
                        break 'loop_;
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let mut code_length_bitdepth: [u8; 18] = [0_u8; 18];
    let mut code_length_bitdepth_symbols: [u16; 18] = [0_u16; 18];
    CreateHuffmanTree_220(
        (&mut huffman_tree_histogram[(0) as usize] as *mut u32).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_211)) as usize),
        5,
        (&mut code_length_bitdepth[(0) as usize] as *mut u8),
    );
    ConvertBitDepthsToSymbols_221(
        (code_length_bitdepth.as_mut_ptr()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_211)) as usize),
        (&mut code_length_bitdepth_symbols[(0) as usize] as *mut u16),
    );
    StoreHuffmanTreeOfHuffmanTreeToBitMask_212(
        num_codes,
        (code_length_bitdepth.as_mut_ptr()).cast_const(),
        storage,
    );
    if ((num_codes) == (1)) {
        code_length_bitdepth[(code) as usize] = 0_u8;
    }
    StoreHuffmanTreeToBitMask_216(
        huffman_tree_size,
        (huffman_tree).cast_const(),
        (huffman_tree_extra_bits).cast_const(),
        (&mut code_length_bitdepth[(0) as usize] as *mut u8).cast_const(),
        (code_length_bitdepth_symbols.as_mut_ptr()).cast_const(),
        storage,
    );
}
pub unsafe fn BuildAndStoreHuffmanTree_202(
    mut histogram: *const u32,
    length: usize,
    mut depth: *mut u8,
    mut bits: *mut u16,
    mut storage: *mut brunsli_Storage,
) {
    let mut count: usize = 0_usize;
    let mut s4: [usize; 4] = [0_usize; 4];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (length)) {
            'for_body: {
                if ((*histogram.offset((i) as isize)) != 0) {
                    if ((count) < (4_usize)) {
                        s4[(count)] = i;
                    } else if ((count) > (4_usize)) {
                        break 'loop_;
                    }
                    count.postfix_inc();
                }
            }
            i.postfix_inc();
        }
    }
    let mut max_bits_counter: usize = (length).wrapping_sub(1_usize);
    let mut max_bits: usize = 0_usize;
    'loop_: while (max_bits_counter != 0) {
        max_bits_counter >>= 1;
        max_bits.prefix_inc();
    }
    if ((count) <= (1_usize)) {
        WriteBits_120(4_usize, 1_u64, storage);
        WriteBits_120(max_bits, (s4[(0) as usize] as u64), storage);
        return;
    }
    CreateHuffmanTree_220(histogram, length, 15, depth);
    ConvertBitDepthsToSymbols_221((depth).cast_const(), length, bits);
    if ((count) <= (4_usize)) {
        StoreSimpleHuffmanTree_217(
            (depth).cast_const(),
            s4.as_mut_ptr(),
            count,
            max_bits,
            storage,
        );
    } else {
        StoreHuffmanTree_218((depth).cast_const(), length, storage);
    }
}
static mut kStorageOrder_213: std::cell::LazyCell<[u8; 18]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u8, 2_u8, 3_u8, 4_u8, 0_u8, 5_u8, 17_u8, 6_u8, 16_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8,
        12_u8, 13_u8, 14_u8, 15_u8,
    ]
});
static mut kHuffmanBitLengthHuffmanCodeSymbols_214: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8, 7_u8, 3_u8, 2_u8, 1_u8, 15_u8] });
static mut kHuffmanBitLengthHuffmanCodeBitLengths_215: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe { [2_u8, 4_u8, 3_u8, 2_u8, 2_u8, 4_u8] });
pub unsafe fn SetDepth_222(
    p: LvalueRef<Const<brunsli_HuffmanTree>>,
    mut pool: *mut brunsli_HuffmanTree,
    mut depth: *mut u8,
    mut level: u8,
) {
    let p = (p.as_ptr() as *const brunsli_HuffmanTree);
    if (((*p).index_left as i32) >= (0)) {
        level.prefix_inc();
        ({
            let _p: *const brunsli_HuffmanTree = &(*pool.offset(((*p).index_left) as isize));
            let _pool: *mut brunsli_HuffmanTree = pool;
            SetDepth_222(LvalueRef::bind(_p), _pool, depth, level)
        });
        ({
            let _p: *const brunsli_HuffmanTree =
                &(*pool.offset(((*p).index_right_or_value) as isize));
            let _pool: *mut brunsli_HuffmanTree = pool;
            SetDepth_222(LvalueRef::bind(_p), _pool, depth, level)
        });
    } else {
        (*depth.offset(((*p).index_right_or_value) as isize)) = level;
    }
}
pub unsafe fn Compare_223(
    v0: LvalueRef<Const<brunsli_HuffmanTree>>,
    v1: LvalueRef<Const<brunsli_HuffmanTree>>,
) -> bool {
    let v0 = (v0.as_ptr() as *const brunsli_HuffmanTree);
    let v1 = (v1.as_ptr() as *const brunsli_HuffmanTree);
    return (((*v0).total_count) < ((*v1).total_count));
}
pub unsafe fn CreateHuffmanTree_220(
    mut data: *const u32,
    length: usize,
    tree_limit: i32,
    mut depth: *mut u8,
) {
    {
        let mut count_limit: u32 = 1_u32;
        'loop_: while true {
            'for_body: {
                object!(tree, (CxxVector<brunsli_HuffmanTree>), |tree| {
                    Constructor::construct((tree), ())
                });
                CxxVector::reserve(
                    (&mut tree).bind_lvalue(),
                    (((2_usize).wrapping_mul(length)).wrapping_add(1_usize)),
                );
                {
                    let mut i: usize = length;
                    'loop_: while ((i) != (0_usize)) {
                        i.prefix_dec();
                        if ((*data.offset((i) as isize)) != 0) {
                            let count: u32 = {
                                temporary!(__tmp_0: u32 = ZeroInitialization::zero_init());
                                {
                                    temporary!(__tmp_0 = (count_limit).wrapping_sub(1_u32));
                                    (*{
                                        let __a: *const _ = (data.offset((i) as isize));
                                        let __b: *const _ = (&mut __tmp_0);
                                        if LessThanComparable::is_less(
                                            __a.bind_lvalue_const(),
                                            __b.bind_lvalue_const(),
                                        ) {
                                            __b
                                        } else {
                                            __a
                                        }
                                    })
                                }
                            };
                            {
                                temporary!(__tmp_1: brunsli_HuffmanTree = ZeroInitialization::zero_init());
                                CxxVector::push_back_rvalue(
                                    (&mut tree).bind_lvalue(),
                                    (temporary!(
                                        __tmp_1,
                                        brunsli_HuffmanTree::constructor_1(
                                            &raw mut __tmp_1,
                                            count,
                                            (-1_i32 as i16),
                                            (i as i16)
                                        )
                                    ))
                                    .bind_rvalue(),
                                )
                            };
                        };
                    }
                }
                let n: usize = CxxVector::size((&mut tree).bind_lvalue_const());
                if ((n) == (1_usize)) {
                    (*depth.offset(
                        ((*CxxVector::element((&mut tree).bind_lvalue(), (0_usize)))
                            .index_right_or_value) as isize,
                    )) = 1_u8;
                    break 'loop_;
                }
                stable_sort(
                    (&mut (CxxVector::begin((&mut tree).bind_lvalue()))).bind_parameter_object(),
                    (&mut (CxxVector::end((&mut tree).bind_lvalue()))).bind_parameter_object(),
                    (&mut (Some(
                        Compare_223
                            as unsafe fn(
                                LvalueRef<Const<brunsli_HuffmanTree>>,
                                LvalueRef<Const<brunsli_HuffmanTree>>,
                            ) -> bool,
                    )))
                        .bind_parameter_object(),
                );
                object!(
                    sentinel,
                    brunsli_HuffmanTree::constructor_1(
                        <u32>::MAX,
                        (-1_i32 as i16),
                        (-1_i32 as i16)
                    )
                );
                CxxVector::push_back((&mut tree).bind_lvalue(), (&sentinel).bind_lvalue_const());
                CxxVector::push_back((&mut tree).bind_lvalue(), (&sentinel).bind_lvalue_const());
                let mut i: usize = 0_usize;
                let mut j: usize = (n).wrapping_add(1_usize);
                {
                    let mut k: usize = (n).wrapping_sub(1_usize);
                    'loop_: while ((k) != (0_usize)) {
                        'for_body: {
                            let mut left: usize = 0_usize;
                            let mut right: usize = 0_usize;
                            if (((*CxxVector::element((&mut tree).bind_lvalue(), (i))).total_count)
                                <= ((*CxxVector::element((&mut tree).bind_lvalue(), (j)))
                                    .total_count))
                            {
                                left = i;
                                i.prefix_inc();
                            } else {
                                left = j;
                                j.prefix_inc();
                            }
                            if (((*CxxVector::element((&mut tree).bind_lvalue(), (i))).total_count)
                                <= ((*CxxVector::element((&mut tree).bind_lvalue(), (j)))
                                    .total_count))
                            {
                                right = i;
                                i.prefix_inc();
                            } else {
                                right = j;
                                j.prefix_inc();
                            }
                            let mut j_end: usize =
                                (CxxVector::size((&mut tree).bind_lvalue_const()))
                                    .wrapping_sub(1_usize);
                            (*CxxVector::element((&mut tree).bind_lvalue(), (j_end))).total_count =
                                ((*CxxVector::element((&mut tree).bind_lvalue(), (left)))
                                    .total_count)
                                    .wrapping_add(
                                        (*CxxVector::element((&mut tree).bind_lvalue(), (right)))
                                            .total_count,
                                    );
                            (*CxxVector::element((&mut tree).bind_lvalue(), (j_end))).index_left =
                                (left as i16);
                            (*CxxVector::element((&mut tree).bind_lvalue(), (j_end)))
                                .index_right_or_value = (right as i16);
                            CxxVector::push_back(
                                (&mut tree).bind_lvalue(),
                                (&sentinel).bind_lvalue_const(),
                            );
                        }
                        k.prefix_dec();
                    }
                }
                if !((CxxVector::size((&mut tree).bind_lvalue_const()))
                    == (((2_usize).wrapping_mul(n)).wrapping_add(1_usize)))
                {
                    BrunsliDumpAndAbort_79(
                        c"huffman_tree.cc".as_ptr(),
                        121,
                        c"CreateHuffmanTree".as_ptr(),
                    );
                    'loop_: while true {}
                };
                ({
                    let _p: *const brunsli_HuffmanTree = &(*CxxVector::element(
                        (&mut tree).bind_lvalue(),
                        (((2_usize).wrapping_mul(n)).wrapping_sub(1_usize)),
                    ));
                    let _pool: *mut brunsli_HuffmanTree =
                        (&mut (*CxxVector::element((&mut tree).bind_lvalue(), (0_usize)))
                            as *mut brunsli_HuffmanTree);
                    SetDepth_222(LvalueRef::bind(_p), _pool, depth, 0_u8)
                });
                if {
                    temporary!(__tmp_2: *mut u8 = ZeroInitialization::zero_init());
                    temporary!(__tmp_3: *mut u8 = ZeroInitialization::zero_init());
                    (((*{
                        let mut __v: *mut u8 = ZeroInitialization::zero_init();
                        {
                            let __it = (temporary!(
                                __tmp_2 = (&mut (*depth.offset((0) as isize)) as *mut u8)
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            let __last = (temporary!(
                                __tmp_3 = (&mut (*depth.offset((length) as isize)) as *mut u8)
                            ))
                            .bind_parameter_object()
                            .as_ptr();
                            Constructor::construct((&raw mut __v), (__it.bind_lvalue_const(),));
                            if NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            (&raw mut __v).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            (&raw mut __v).bind_lvalue(),
                                            __it.bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                            }
                        };
                        __v
                    }) as i32)
                        <= (tree_limit))
                } {
                    break 'loop_;
                }
            }
            count_limit = (count_limit).wrapping_mul(2_u32);
        }
    }
}
pub unsafe fn Reverse_224(mut v: *mut u8, mut start: usize, mut end: usize) {
    end.prefix_dec();
    'loop_: while ((start) < (end)) {
        let mut tmp: u8 = (*v.offset((start) as isize));
        (*v.offset((start) as isize)) = (*v.offset((end) as isize));
        (*v.offset((end) as isize)) = tmp;
        start.prefix_inc();
        end.prefix_dec();
    }
}
pub unsafe fn WriteHuffmanTreeRepetitions_225(
    previous_value: u8,
    value: u8,
    mut repetitions: usize,
    mut tree_size: *mut usize,
    mut tree: *mut u8,
    mut extra_bits_data: *mut u8,
) {
    if !((repetitions) > (0_usize)) {
        BrunsliDumpAndAbort_79(
            c"huffman_tree.cc".as_ptr(),
            151,
            c"WriteHuffmanTreeRepetitions".as_ptr(),
        );
        'loop_: while true {}
    };
    if ((previous_value as i32) != (value as i32)) {
        (*tree.offset((*tree_size) as isize)) = value;
        (*extra_bits_data.offset((*tree_size) as isize)) = 0_u8;
        (*tree_size).prefix_inc();
        repetitions.prefix_dec();
    }
    if ((repetitions) == (7_usize)) {
        (*tree.offset((*tree_size) as isize)) = value;
        (*extra_bits_data.offset((*tree_size) as isize)) = 0_u8;
        (*tree_size).prefix_inc();
        repetitions.prefix_dec();
    }
    if ((repetitions) < (3_usize)) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (repetitions)) {
                'for_body: {
                    (*tree.offset((*tree_size) as isize)) = value;
                    (*extra_bits_data.offset((*tree_size) as isize)) = 0_u8;
                    (*tree_size).prefix_inc();
                }
                i.prefix_inc();
            }
        }
    } else {
        repetitions = (repetitions).wrapping_sub(3_usize);
        let mut start: usize = (*tree_size);
        'loop_: while true {
            (*tree.offset((*tree_size) as isize)) = 16_u8;
            (*extra_bits_data.offset((*tree_size) as isize)) = (((repetitions) & (3_usize)) as u8);
            (*tree_size).prefix_inc();
            repetitions >>= 2;
            if ((repetitions) == (0_usize)) {
                break;
            }
            repetitions.prefix_dec();
        }
        Reverse_224(tree, start, (*tree_size));
        Reverse_224(extra_bits_data, start, (*tree_size));
    }
}
pub unsafe fn WriteHuffmanTreeRepetitionsZeros_226(
    mut repetitions: usize,
    mut tree_size: *mut usize,
    mut tree: *mut u8,
    mut extra_bits_data: *mut u8,
) {
    if ((repetitions) == (11_usize)) {
        (*tree.offset((*tree_size) as isize)) = 0_u8;
        (*extra_bits_data.offset((*tree_size) as isize)) = 0_u8;
        (*tree_size).prefix_inc();
        repetitions.prefix_dec();
    }
    if ((repetitions) < (3_usize)) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (repetitions)) {
                'for_body: {
                    (*tree.offset((*tree_size) as isize)) = 0_u8;
                    (*extra_bits_data.offset((*tree_size) as isize)) = 0_u8;
                    (*tree_size).prefix_inc();
                }
                i.prefix_inc();
            }
        }
    } else {
        repetitions = (repetitions).wrapping_sub(3_usize);
        let mut start: usize = (*tree_size);
        'loop_: while true {
            (*tree.offset((*tree_size) as isize)) = 17_u8;
            (*extra_bits_data.offset((*tree_size) as isize)) = (((repetitions) & (7_usize)) as u8);
            (*tree_size).prefix_inc();
            repetitions >>= 3;
            if ((repetitions) == (0_usize)) {
                break;
            }
            repetitions.prefix_dec();
        }
        Reverse_224(tree, start, (*tree_size));
        Reverse_224(extra_bits_data, start, (*tree_size));
    }
}
pub unsafe fn DecideOverRleUse_227(
    mut depth: *const u8,
    length: usize,
    mut use_rle_for_non_zero: *mut bool,
    mut use_rle_for_zero: *mut bool,
) {
    let mut total_reps_zero: usize = 0_usize;
    let mut total_reps_non_zero: usize = 0_usize;
    let mut count_reps_zero: usize = 1_usize;
    let mut count_reps_non_zero: usize = 1_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (length)) {
            let value: u8 = (*depth.offset((i) as isize));
            let mut reps: usize = 1_usize;
            {
                let mut k: usize = (i).wrapping_add(1_usize);
                'loop_: while ((k) < (length))
                    && (((*depth.offset((k) as isize)) as i32) == (value as i32))
                {
                    'for_body: {
                        reps.prefix_inc();
                    }
                    k.prefix_inc();
                }
            }
            if ((reps) >= (3_usize)) && ((value as i32) == (0)) {
                total_reps_zero = (total_reps_zero).wrapping_add(reps);
                count_reps_zero.prefix_inc();
            }
            if ((reps) >= (4_usize)) && ((value as i32) != (0)) {
                total_reps_non_zero = (total_reps_non_zero).wrapping_add(reps);
                count_reps_non_zero.prefix_inc();
            }
            i = (i).wrapping_add(reps);
        }
    }
    (*use_rle_for_non_zero) =
        ((total_reps_non_zero) > ((count_reps_non_zero).wrapping_mul(2_usize)));
    (*use_rle_for_zero) = ((total_reps_zero) > ((count_reps_zero).wrapping_mul(2_usize)));
}
pub unsafe fn WriteHuffmanTree_219(
    mut depth: *const u8,
    mut length: usize,
    mut tree_size: *mut usize,
    mut tree: *mut u8,
    mut extra_bits_data: *mut u8,
) {
    let mut previous_value: u8 = 8_u8;
    let mut new_length: usize = length;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (length)) {
            'for_body: {
                if (((*depth.offset((((length).wrapping_sub(i)).wrapping_sub(1_usize)) as isize))
                    as i32)
                    == (0))
                {
                    new_length.prefix_dec();
                } else {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    let mut use_rle_for_non_zero: bool = false;
    let mut use_rle_for_zero: bool = false;
    if ((length) > (50_usize)) {
        DecideOverRleUse_227(
            depth,
            new_length,
            (&mut use_rle_for_non_zero as *mut bool),
            (&mut use_rle_for_zero as *mut bool),
        );
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (new_length)) {
            let value: u8 = (*depth.offset((i) as isize));
            let mut reps: usize = 1_usize;
            if (((value as i32) != (0)) && (use_rle_for_non_zero))
                || (((value as i32) == (0)) && (use_rle_for_zero))
            {
                {
                    let mut k: usize = (i).wrapping_add(1_usize);
                    'loop_: while ((k) < (new_length))
                        && (((*depth.offset((k) as isize)) as i32) == (value as i32))
                    {
                        'for_body: {
                            reps.prefix_inc();
                        }
                        k.prefix_inc();
                    }
                }
            }
            if ((value as i32) == (0)) {
                WriteHuffmanTreeRepetitionsZeros_226(reps, tree_size, tree, extra_bits_data);
            } else {
                WriteHuffmanTreeRepetitions_225(
                    previous_value,
                    value,
                    reps,
                    tree_size,
                    tree,
                    extra_bits_data,
                );
                previous_value = value;
            }
            i = (i).wrapping_add(reps);
        }
    }
}
pub unsafe fn ReverseBits_228(mut num_bits: i32, mut bits: u16) -> u16 {
    let mut retval: usize =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLut_229))[((bits as i32) & (15)) as usize];
    {
        let mut i: i32 = 4;
        'loop_: while ((i) < (num_bits)) {
            'for_body: {
                retval <<= 4;
                bits = (((bits as i32) >> (4)) as u16);
                retval |= (*std::cell::LazyCell::force_mut(&mut *&raw mut kLut_229))
                    [((bits as i32) & (15)) as usize];
            }
            i += 4;
        }
    }
    retval >>= ((-num_bits) & (3));
    return (retval as u16);
}
pub unsafe fn ConvertBitDepthsToSymbols_221(
    mut depth: *const u8,
    mut len: usize,
    mut bits: *mut u16,
) {
    let kMaxBits: i32 = 16;
    let mut bl_count: [u16; 16] = [0_u16; 16];
    {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (len)) {
                'for_body: {
                    bl_count[(*depth.offset((i) as isize)) as usize].prefix_inc();
                }
                i.prefix_inc();
            }
        }
        bl_count[(0) as usize] = 0_u16;
    }
    let mut next_code: [u16; 16] = [0_u16; 16];
    next_code[(0) as usize] = 0_u16;
    {
        let mut code: i32 = 0;
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i) < (kMaxBits as usize)) {
                'for_body: {
                    code = (((code) + (bl_count[((i).wrapping_sub(1_usize))] as i32)) << (1));
                    next_code[(i)] = (code as u16);
                }
                i.prefix_inc();
            }
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (len)) {
            'for_body: {
                if ((*depth.offset((i) as isize)) != 0) {
                    (*bits.offset((i) as isize)) = ({
                        let _num_bits: i32 = ((*depth.offset((i) as isize)) as i32);
                        let _bits: u16 =
                            next_code[(*depth.offset((i) as isize)) as usize].postfix_inc();
                        ReverseBits_228(_num_bits, _bits)
                    });
                }
            }
            i.prefix_inc();
        }
    }
}
static mut kLut_229: std::cell::LazyCell<[usize; 16]> = std::cell::LazyCell::new(|| unsafe {
    [
        0_usize, 8_usize, 4_usize, 12_usize, 2_usize, 10_usize, 6_usize, 14_usize, 1_usize,
        9_usize, 5_usize, 13_usize, 3_usize, 11_usize, 7_usize, 15_usize,
    ]
});
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanTree {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HuffmanTree {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
pub static mut kJpegHuffmanRootTableBits_230: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut kJpegHuffmanLutSize_231: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1024 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_HuffmanTableEntry {
    pub bits: u8,
    pub value: u16,
}
impl brunsli_HuffmanTableEntry {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_HuffmanTableEntry {
    fn default() -> Self {
        unsafe {
            brunsli_HuffmanTableEntry {
                bits: 0_u8,
                value: 65535_u16,
            }
        }
    }
}
pub unsafe fn DivCeil_232(mut a: i32, mut b: i32) -> i32 {
    return ((((a) + (b)) - (1)) / (b));
}
pub unsafe fn ReadUint8_233(mut data: *const u8, mut pos: *mut usize) -> i32 {
    return ((*data.offset(((*pos).postfix_inc()) as isize)) as i32);
}
pub unsafe fn ReadUint16_234(mut data: *const u8, mut pos: *mut usize) -> i32 {
    let mut v: i32 = ((((*data.offset((*pos) as isize)) as i32) << (8))
        + ((*data.offset(((*pos).wrapping_add(1_usize)) as isize)) as i32));
    (*pos) = (*pos).wrapping_add(2_usize);
    return v;
}
pub unsafe fn ProcessSOF_235(
    mut data: *const u8,
    len: usize,
    mut mode: brunsli_JpegReadMode,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    if (((*jpg).width) != (0)) {
        write!((*libcc2rs::cerr_unsafe()), "Duplicate SOF marker.\n",);
        (*jpg).error = brunsli_JPEGReadError_DUPLICATE_SOF;
        return false;
    }
    let start_pos: usize = (*pos);
    if (((*pos).wrapping_add(((8) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (8),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    let mut precision: i32 = ReadUint8_233(data, pos);
    let mut height: i32 = ReadUint16_234(data, pos);
    let mut width: i32 = ReadUint16_234(data, pos);
    let mut num_components: i32 = ReadUint8_233(data, pos);
    if ((precision) < (8)) || ((precision) > (8)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid precision: {:}\n",
            precision,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_PRECISION;
        return false;
    };
    if ((height) < (1))
        || ((height) > (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDimPixels_11)))
    {
        write!((*libcc2rs::cerr_unsafe()), "Invalid height: {:}\n", height,);
        (*jpg).error = brunsli_JPEGReadError_INVALID_HEIGHT;
        return false;
    };
    if ((width) < (1))
        || ((width) > (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDimPixels_11)))
    {
        write!((*libcc2rs::cerr_unsafe()), "Invalid width: {:}\n", width,);
        (*jpg).error = brunsli_JPEGReadError_INVALID_WIDTH;
        return false;
    };
    if ((num_components) < (1))
        || ((num_components) > (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxComponents_4)))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid num_components: {:}\n",
            num_components,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_NUMCOMP;
        return false;
    };
    if (((*pos).wrapping_add((((3) * (num_components)) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            ((3) * (num_components)),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    (*jpg).height = height;
    (*jpg).width = width;
    CxxVector::resize(
        (&mut (*jpg).components).bind_lvalue(),
        (num_components as usize),
    );
    object!(ids_seen, (CxxVector<bool>), |ids_seen| {
        Constructor::construct(
            (ids_seen),
            ((256_usize), (&mut (false)).bind_lvalue_const()),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                let id: i32 = ReadUint8_233(data, pos);
                if *(CxxVector::element((&mut ids_seen).bind_lvalue(), (id as usize))) {
                    write!((*libcc2rs::cerr_unsafe()), "Duplicate ID {:} in SOF.\n", id,);
                    (*jpg).error = brunsli_JPEGReadError_DUPLICATE_COMPONENT_ID;
                    return false;
                }
                {
                    temporary!(__tmp_1: *mut bool = ZeroInitialization::zero_init());
                    match ((temporary!(
                        __tmp_1 = CxxVector::element((&mut ids_seen).bind_lvalue(), (id as usize))
                    ) as *mut *mut bool),)
                    {
                        (__tmp_0,) => {
                            *(*__tmp_0) = (true);
                            (*__tmp_0)
                        }
                    }
                };
                (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i))).id = id;
                let mut factor: i32 = ReadUint8_233(data, pos);
                let mut h_samp_factor: i32 = ((factor) >> (4));
                let mut v_samp_factor: i32 = ((factor) & (15));
                if ((h_samp_factor) < (1))
                    || ((h_samp_factor)
                        > (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMaxSampling_27)))
                {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid h_samp_factor: {:}\n",
                        h_samp_factor,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_SAMP_FACTOR;
                    return false;
                };
                if ((v_samp_factor) < (1))
                    || ((v_samp_factor)
                        > (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMaxSampling_27)))
                {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid v_samp_factor: {:}\n",
                        v_samp_factor,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_SAMP_FACTOR;
                    return false;
                };
                (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i))).h_samp_factor =
                    h_samp_factor;
                (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i))).v_samp_factor =
                    v_samp_factor;
                (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i))).quant_idx =
                    (ReadUint8_233(data, pos) as u8);
                (*jpg).max_h_samp_factor = (*{
                    let __a: *const _ = (&mut (*jpg).max_h_samp_factor);
                    let __b: *const _ = (&mut h_samp_factor);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
                (*jpg).max_v_samp_factor = (*{
                    let __a: *const _ = (&mut (*jpg).max_v_samp_factor);
                    let __b: *const _ = (&mut v_samp_factor);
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
    (*jpg).MCU_rows = ({
        let _a: i32 = (*jpg).height;
        let _b: i32 = (((*jpg).max_v_samp_factor) * (8));
        DivCeil_232(_a, _b)
    });
    (*jpg).MCU_cols = ({
        let _a: i32 = (*jpg).width;
        let _b: i32 = (((*jpg).max_h_samp_factor) * (8));
        DivCeil_232(_a, _b)
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                let mut c: *mut brunsli_JPEGComponent =
                    (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i)))
                        as *mut brunsli_JPEGComponent);
                if ((((*jpg).max_h_samp_factor) % ((*c).h_samp_factor)) != (0))
                    || ((((*jpg).max_v_samp_factor) % ((*c).v_samp_factor)) != (0))
                {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Non-integral subsampling ratios.\n",
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_SAMPLING_FACTORS;
                    return false;
                }
                (*c).width_in_blocks = ((((*jpg).MCU_cols) * ((*c).h_samp_factor)) as u32);
                (*c).height_in_blocks = ((((*jpg).MCU_rows) * ((*c).v_samp_factor)) as u32);
                let num_blocks: u64 =
                    ((*c).width_in_blocks as u64).wrapping_mul(((*c).height_in_blocks as u64));
                if ((num_blocks as usize)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMaxNumBlocks_18)))
                {
                    write!((*libcc2rs::cerr_unsafe()), "Image too large.\n",);
                    (*jpg).error = brunsli_JPEGReadError_IMAGE_TOO_LARGE;
                    return false;
                }
                (*c).num_blocks = ((num_blocks as i32) as u32);
                if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
                    CxxVector::resize(
                        (&mut (*c).coeffs).bind_lvalue(),
                        ((((*c).num_blocks).wrapping_mul(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                as u32),
                        )) as usize),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    if (((start_pos).wrapping_add(marker_len)) != (*pos)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((*pos).wrapping_sub(start_pos)),
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_MARKER_SIZE;
        return false;
    };
    return true;
}
pub unsafe fn ProcessSOS_236(
    mut data: *const u8,
    len: usize,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let start_pos: usize = (*pos);
    if (((*pos).wrapping_add(((3) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (3),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    let mut comps_in_scan: i32 = ReadUint8_233(data, pos);
    if ((comps_in_scan as usize) < (1_usize))
        || ((comps_in_scan as usize)
            > (CxxVector::size((&mut (*jpg).components).bind_lvalue_const())))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid static_cast<size_t>(comps_in_scan): {:}\n",
            (comps_in_scan as usize),
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_COMPS_IN_SCAN;
        return false;
    };
    object!(scan_info, brunsli_JPEGScanInfo::constructor_1());
    scan_info.num_components = (comps_in_scan as usize);
    if (((*pos).wrapping_add((((2) * (comps_in_scan)) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            ((2) * (comps_in_scan)),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    object!(ids_seen, (CxxVector<bool>), |ids_seen| {
        Constructor::construct(
            (ids_seen),
            ((256_usize), (&mut (false)).bind_lvalue_const()),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (comps_in_scan)) {
            'for_body: {
                let mut id: i32 = ReadUint8_233(data, pos);
                if *(CxxVector::element((&mut ids_seen).bind_lvalue(), (id as usize))) {
                    write!((*libcc2rs::cerr_unsafe()), "Duplicate ID {:} in SOS.\n", id,);
                    (*jpg).error = brunsli_JPEGReadError_DUPLICATE_COMPONENT_ID;
                    return false;
                }
                {
                    temporary!(__tmp_3: *mut bool = ZeroInitialization::zero_init());
                    match ((temporary!(
                        __tmp_3 = CxxVector::element((&mut ids_seen).bind_lvalue(), (id as usize))
                    ) as *mut *mut bool),)
                    {
                        (__tmp_2,) => {
                            *(*__tmp_2) = (true);
                            (*__tmp_2)
                        }
                    }
                };
                let mut found_index: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ((j)
                        < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const())))
                    {
                        'for_body: {
                            if (((*CxxVector::element(
                                (&mut (*jpg).components).bind_lvalue(),
                                (j),
                            ))
                            .id) == (id))
                            {
                                scan_info.components[(i as usize)].comp_idx = (j as u8);
                                found_index = true;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if !(found_index) {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "SOS marker: Could not find component with id {:}\n",
                        id,
                    );
                    (*jpg).error = brunsli_JPEGReadError_COMPONENT_NOT_FOUND;
                    return false;
                }
                let mut c: i32 = ReadUint8_233(data, pos);
                let mut dc_tbl_idx: i32 = ((c) >> (4));
                let mut ac_tbl_idx: i32 = ((c) & (15));
                if ((dc_tbl_idx) < (0)) || ((dc_tbl_idx) > (3)) {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid dc_tbl_idx: {:}\n",
                        dc_tbl_idx,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX;
                    return false;
                };
                if ((ac_tbl_idx) < (0)) || ((ac_tbl_idx) > (3)) {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid ac_tbl_idx: {:}\n",
                        ac_tbl_idx,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX;
                    return false;
                };
                scan_info.components[(i as usize)].dc_tbl_idx = dc_tbl_idx;
                scan_info.components[(i as usize)].ac_tbl_idx = ac_tbl_idx;
            }
            i.prefix_inc();
        }
    }
    if (((*pos).wrapping_add(((3) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (3),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    scan_info.Ss = ReadUint8_233(data, pos);
    scan_info.Se = ReadUint8_233(data, pos);
    if ((scan_info.Ss) < (0)) || ((scan_info.Ss) > (63)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid scan_info.Ss: {:}\n",
            scan_info.Ss,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_START_OF_SCAN;
        return false;
    };
    if ((scan_info.Se) < (scan_info.Ss)) || ((scan_info.Se) > (63)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid scan_info.Se: {:}\n",
            scan_info.Se,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_END_OF_SCAN;
        return false;
    };
    let mut c: i32 = ReadUint8_233(data, pos);
    scan_info.Ah = ((c) >> (4));
    scan_info.Al = ((c) & (15));
    if ((scan_info.Ah) != (0)) && ((scan_info.Al) != ((scan_info.Ah) - (1))) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid progressive parameters:  Al = {:} Ah = {:}\n",
            scan_info.Al,
            scan_info.Ah,
        );
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (comps_in_scan)) {
            'for_body: {
                let mut found_dc_table: bool = false;
                let mut found_ac_table: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ((j)
                        < (CxxVector::size((&mut (*jpg).huffman_code).bind_lvalue_const())))
                    {
                        'for_body: {
                            let mut slot_id: i32 = (*CxxVector::element(
                                (&mut (*jpg).huffman_code).bind_lvalue(),
                                (j),
                            ))
                            .slot_id;
                            if ((slot_id) == (scan_info.components[(i as usize)].dc_tbl_idx)) {
                                found_dc_table = true;
                            } else if ((slot_id)
                                == ((scan_info.components[(i as usize)].ac_tbl_idx) + (16)))
                            {
                                found_ac_table = true;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if ((scan_info.Ss) == (0)) && (!(found_dc_table)) {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "SOS marker: Could not find DC Huffman table with index {:}\n",
                        scan_info.components[(i as usize)].dc_tbl_idx,
                    );
                    (*jpg).error = brunsli_JPEGReadError_HUFFMAN_TABLE_NOT_FOUND;
                    return false;
                }
                if ((scan_info.Se) > (0)) && (!(found_ac_table)) {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "SOS marker: Could not find AC Huffman table with index {:}\n",
                        scan_info.components[(i as usize)].ac_tbl_idx,
                    );
                    (*jpg).error = brunsli_JPEGReadError_HUFFMAN_TABLE_NOT_FOUND;
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    CxxVector::push_back(
        (&mut (*jpg).scan_info).bind_lvalue(),
        (&mut scan_info).bind_lvalue_const(),
    );
    if (((start_pos).wrapping_add(marker_len)) != (*pos)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((*pos).wrapping_sub(start_pos)),
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_MARKER_SIZE;
        return false;
    };
    return true;
}
pub unsafe fn ProcessDHT_237(
    mut data: *const u8,
    len: usize,
    mut mode: brunsli_JpegReadMode,
    mut dc_huff_lut: *mut CxxVector<brunsli_HuffmanTableEntry>,
    mut ac_huff_lut: *mut CxxVector<brunsli_HuffmanTableEntry>,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let start_pos: usize = (*pos);
    if (((*pos).wrapping_add(((2) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (2),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    if ((marker_len) == (2_usize)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "DHT marker: no Huffman table found\n",
        );
        (*jpg).error = brunsli_JPEGReadError_EMPTY_DHT;
        return false;
    }
    'loop_: while ((*pos) < ((start_pos).wrapping_add(marker_len))) {
        if (((*pos).wrapping_add(
            (((1) + (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)))
                as usize),
        )) > (len))
        {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (*pos),
                ((1) + (*std::cell::LazyCell::force_mut(
                    &mut *&raw mut kJpegHuffmanMaxBitLength_7
                ))),
                len,
            );
            (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
            return false;
        };
        object!(huff, brunsli_JPEGHuffmanCode::constructor_1());
        huff.slot_id = ReadUint8_233(data, pos);
        let mut huffman_index: i32 = huff.slot_id;
        let mut is_ac_table: i32 = ((((huff.slot_id) & (16)) != (0)) as i32);
        let mut huff_lut: *mut brunsli_HuffmanTableEntry = std::ptr::null_mut();
        if (is_ac_table != 0) {
            huffman_index -= 16;
            if ((huffman_index) < (0)) || ((huffman_index) > (3)) {
                write!(
                    (*libcc2rs::cerr_unsafe()),
                    "Invalid huffman_index: {:}\n",
                    huffman_index,
                );
                (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX;
                return false;
            };
            huff_lut = (&mut (*CxxVector::element(
                (ac_huff_lut).bind_lvalue(),
                (((huffman_index)
                    * (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanLutSize_231)))
                    as usize),
            )) as *mut brunsli_HuffmanTableEntry);
        } else {
            if ((huffman_index) < (0)) || ((huffman_index) > (3)) {
                write!(
                    (*libcc2rs::cerr_unsafe()),
                    "Invalid huffman_index: {:}\n",
                    huffman_index,
                );
                (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX;
                return false;
            };
            huff_lut = (&mut (*CxxVector::element(
                (dc_huff_lut).bind_lvalue(),
                (((huffman_index)
                    * (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanLutSize_231)))
                    as usize),
            )) as *mut brunsli_HuffmanTableEntry);
        }
        huff.counts[(0_usize)] = 0;
        let mut total_count: i32 = 0;
        let mut space: i32 =
            ((1) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)));
        let mut max_depth: i32 = 1;
        {
            let mut i: i32 = 1;
            'loop_: while ((i)
                <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)))
            {
                'for_body: {
                    let mut count: i32 = ReadUint8_233(data, pos);
                    if ((count) != (0)) {
                        max_depth = i;
                    }
                    huff.counts[(i as usize)] = count;
                    total_count += count;
                    space -= ((count)
                        * ((1)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kJpegHuffmanMaxBitLength_7,
                            )) - (i))));
                }
                i.prefix_inc();
            }
        }
        if (is_ac_table != 0) {
            if ((total_count) < (0))
                || ((total_count)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8)))
            {
                write!(
                    (*libcc2rs::cerr_unsafe()),
                    "Invalid total_count: {:}\n",
                    total_count,
                );
                (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_CODE;
                return false;
            };
        } else {
            if ((total_count) < (0))
                || ((total_count)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegDCAlphabetSize_9)))
            {
                write!(
                    (*libcc2rs::cerr_unsafe()),
                    "Invalid total_count: {:}\n",
                    total_count,
                );
                (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_CODE;
                return false;
            };
        }
        if (((*pos).wrapping_add(((total_count) as usize))) > (len)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (*pos),
                (total_count),
                len,
            );
            (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
            return false;
        };
        object!(values_seen, (CxxVector<bool>), |values_seen| {
            Constructor::construct(
                (values_seen),
                ((256_usize), (&mut (false)).bind_lvalue_const()),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (total_count)) {
                'for_body: {
                    let mut value: u8 = (ReadUint8_233(data, pos) as u8);
                    if !(is_ac_table != 0) {
                        if ((value as i32) < (0))
                            || ((value as i32)
                                > ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kJpegDCAlphabetSize_9,
                                )) - (1)))
                        {
                            write!((*libcc2rs::cerr_unsafe()), "Invalid value: ",);
                            (*libcc2rs::cerr_unsafe()).write_all(
                                &([(&[value as u8] as &[u8]), (b"\n" as &[u8])].concat()),
                            );
                            (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_CODE;
                            return false;
                        };
                    }
                    if *(CxxVector::element((&mut values_seen).bind_lvalue(), (value as usize))) {
                        write!((*libcc2rs::cerr_unsafe()), "Duplicate Huffman code value ",);
                        (*libcc2rs::cerr_unsafe())
                            .write_all(&([(&[value as u8] as &[u8]), (b"\n" as &[u8])].concat()));
                        (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_CODE;
                        return false;
                    }
                    {
                        temporary!(__tmp_5: *mut bool = ZeroInitialization::zero_init());
                        match ((temporary!(
                            __tmp_5 = CxxVector::element(
                                (&mut values_seen).bind_lvalue(),
                                (value as usize)
                            )
                        ) as *mut *mut bool),)
                        {
                            (__tmp_4,) => {
                                *(*__tmp_4) = (true);
                                (*__tmp_4)
                            }
                        }
                    };
                    huff.values[(i as usize)] = (value as i32);
                }
                i.prefix_inc();
            }
        }
        huff.counts[(max_depth as usize)].prefix_inc();
        huff.values[(total_count as usize)] =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8));
        space -= ((1)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7))
                - (max_depth)));
        if ((space) < (0)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid Huffman code lengths.\n",
            );
            (*jpg).error = brunsli_JPEGReadError_INVALID_HUFFMAN_CODE;
            return false;
        } else if ((space) > (0)) && (((*huff_lut.offset((0) as isize)).value as i32) != (65535)) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i)
                    < (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanLutSize_231)))
                {
                    'for_body: {
                        (*huff_lut.offset((i) as isize)).bits = 0_u8;
                        (*huff_lut.offset((i) as isize)).value = 65535_u16;
                    }
                    i.prefix_inc();
                }
            }
        }
        huff.is_last = ((*pos) == ((start_pos).wrapping_add(marker_len)));
        if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
            ({
                let _counts: *const i32 = (&mut huff.counts[(0_usize)] as *mut i32).cast_const();
                let _symbols: *const i32 = (&mut huff.values[(0_usize)] as *mut i32).cast_const();
                BuildJpegHuffmanTable_238(_counts, _symbols, huff_lut)
            });
        }
        CxxVector::push_back(
            (&mut (*jpg).huffman_code).bind_lvalue(),
            (&mut huff).bind_lvalue_const(),
        );
    }
    if (((start_pos).wrapping_add(marker_len)) != (*pos)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((*pos).wrapping_sub(start_pos)),
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_MARKER_SIZE;
        return false;
    };
    return true;
}
pub unsafe fn ProcessDQT_239(
    mut data: *const u8,
    len: usize,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let start_pos: usize = (*pos);
    if (((*pos).wrapping_add(((2) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (2),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    if ((marker_len) == (2_usize)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "DQT marker: no quantization table found\n",
        );
        (*jpg).error = brunsli_JPEGReadError_EMPTY_DQT;
        return false;
    }
    'loop_: while ((*pos) < ((start_pos).wrapping_add(marker_len)))
        && ((CxxVector::size((&mut (*jpg).quant).bind_lvalue_const()))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxQuantTables_5)) as usize))
    {
        if (((*pos).wrapping_add(((1) as usize))) > (len)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (*pos),
                (1),
                len,
            );
            (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
            return false;
        };
        let mut quant_table_index: i32 = ReadUint8_233(data, pos);
        let mut quant_table_precision: i32 = ((quant_table_index) >> (4));
        if ((quant_table_precision) < (0)) || ((quant_table_precision) > (1)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid quant_table_precision: {:}\n",
                quant_table_precision,
            );
            (*jpg).error = brunsli_JPEGReadError_INVALID_QUANT_TBL_PRECISION;
            return false;
        };
        quant_table_index &= 15;
        if ((quant_table_index) < (0)) || ((quant_table_index) > (3)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid quant_table_index: {:}\n",
                quant_table_index,
            );
            (*jpg).error = brunsli_JPEGReadError_INVALID_QUANT_TBL_INDEX;
            return false;
        };
        if (((*pos).wrapping_add(
            ((((quant_table_precision) + (1))
                * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
                as usize),
        )) > (len))
        {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (*pos),
                (((quant_table_precision) + (1))
                    * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))),
                len,
            );
            (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
            return false;
        };
        object!(table, brunsli_JPEGQuantTable::constructor_1());
        table.index = quant_table_index;
        table.precision = quant_table_precision;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)))
            {
                'for_body: {
                    let mut quant_val: i32 = if (quant_table_precision != 0) {
                        ReadUint16_234(data, pos)
                    } else {
                        ReadUint8_233(data, pos)
                    };
                    if ((quant_val) < (1)) || ((quant_val) > (65535)) {
                        write!(
                            (*libcc2rs::cerr_unsafe()),
                            "Invalid quant_val: {:}\n",
                            quant_val,
                        );
                        (*jpg).error = brunsli_JPEGReadError_INVALID_QUANT_VAL;
                        return false;
                    };
                    table.values[((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kJPEGNaturalOrder_13,
                    ))[(i) as usize] as usize)] = quant_val;
                }
                i.prefix_inc();
            }
        }
        table.is_last = ((*pos) == ((start_pos).wrapping_add(marker_len)));
        CxxVector::push_back(
            (&mut (*jpg).quant).bind_lvalue(),
            (&mut table).bind_lvalue_const(),
        );
    }
    if (((start_pos).wrapping_add(marker_len)) != (*pos)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((*pos).wrapping_sub(start_pos)),
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_MARKER_SIZE;
        return false;
    };
    return true;
}
pub unsafe fn ProcessDRI_240(
    mut data: *const u8,
    len: usize,
    mut pos: *mut usize,
    mut found_dri: *mut bool,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    if (*found_dri) {
        write!((*libcc2rs::cerr_unsafe()), "Duplicate DRI marker.\n",);
        (*jpg).error = brunsli_JPEGReadError_DUPLICATE_DRI;
        return false;
    }
    (*found_dri) = true;
    let start_pos: usize = (*pos);
    if (((*pos).wrapping_add(((4) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (4),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    let mut restart_interval: i32 = ReadUint16_234(data, pos);
    (*jpg).restart_interval = restart_interval;
    if (((start_pos).wrapping_add(marker_len)) != (*pos)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((*pos).wrapping_sub(start_pos)),
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_MARKER_SIZE;
        return false;
    };
    return true;
}
pub unsafe fn ProcessAPP_241(
    mut data: *const u8,
    len: usize,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    if (((*pos).wrapping_add(((2) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (2),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    if ((marker_len) < (2_usize)) || ((marker_len) > (65535_usize)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker_len: {:}\n",
            marker_len,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_MARKER_LEN;
        return false;
    };
    if (((*pos).wrapping_add(((marker_len).wrapping_sub(2_usize)))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            ((marker_len).wrapping_sub(2_usize)),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut app_str_start: *const u8 = data.offset((*pos) as isize).offset(-((3) as isize));
    object!(app_str, (CxxVector<u8>), |app_str| {
        temporary!(__tmp_6: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_7: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::construct((app_str), ());
            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((app_str).bind_lvalue());
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (app_str).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_6 = app_str_start)).bind_parameter_object(),
                (temporary!(
                    __tmp_7 = app_str_start
                        .offset((marker_len) as isize)
                        .offset((1) as isize)
                ))
                .bind_parameter_object(),
            );
        }
    });
    (*pos) = (*pos).wrapping_add((marker_len).wrapping_sub(2_usize));
    CxxVector::push_back(
        (&mut (*jpg).app_data).bind_lvalue(),
        (&mut app_str).bind_lvalue_const(),
    );
    return true;
}
pub unsafe fn ProcessCOM_242(
    mut data: *const u8,
    len: usize,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    if (((*pos).wrapping_add(((2) as usize))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            (2),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut marker_len: usize = (ReadUint16_234(data, pos) as usize);
    if ((marker_len) < (2_usize)) || ((marker_len) > (65535_usize)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Invalid marker_len: {:}\n",
            marker_len,
        );
        (*jpg).error = brunsli_JPEGReadError_INVALID_MARKER_LEN;
        return false;
    };
    if (((*pos).wrapping_add(((marker_len).wrapping_sub(2_usize)))) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (*pos),
            ((marker_len).wrapping_sub(2_usize)),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    };
    let mut com_str_start: *const u8 = data.offset((*pos) as isize).offset(-((3) as isize));
    object!(com_str, (CxxVector<u8>), |com_str| {
        temporary!(__tmp_8: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::construct((com_str), ());
            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((com_str).bind_lvalue());
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (com_str).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(__tmp_8 = com_str_start)).bind_parameter_object(),
                (temporary!(
                    __tmp_9 = com_str_start
                        .offset((marker_len) as isize)
                        .offset((1) as isize)
                ))
                .bind_parameter_object(),
            );
        }
    });
    (*pos) = (*pos).wrapping_add((marker_len).wrapping_sub(2_usize));
    CxxVector::push_back(
        (&mut (*jpg).com_data).bind_lvalue(),
        (&mut com_str).bind_lvalue_const(),
    );
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct BitReaderState_243 {
    pub data_: *const u8,
    pub len_: usize,
    pub pos_: usize,
    pub val_: u64,
    pub bits_left_: i32,
    pub next_marker_pos_: usize,
}
impl BitReaderState_243 {
    pub unsafe fn constructor_1(this: *mut Self, mut data: *const u8, len: usize, mut pos: usize) {
        (&raw mut (*this).data_).write(data);
        (&raw mut (*this).len_).write(len);
        (&raw mut (*this).pos_).write(0_usize);
        (&raw mut (*this).val_).write(0_u64);
        (&raw mut (*this).bits_left_).write(0_i32);
        (&raw mut (*this).next_marker_pos_).write(0_usize);
        BitReaderState_243::Reset(LvalueRef::bind(this), pos);
    }
    pub unsafe fn Reset(this: LvalueRef<Self>, mut pos: usize) {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        (*this).pos_ = pos;
        (*this).val_ = 0_u64;
        (*this).bits_left_ = 0;
        (*this).next_marker_pos_ = ((*this).len_).wrapping_sub(2_usize);
        BitReaderState_243::FillBitWindow(LvalueRef::bind(this));
    }
    pub unsafe fn GetNextByte(this: LvalueRef<Self>) -> u8 {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        if (((*this).pos_) >= ((*this).next_marker_pos_)) {
            (*this).pos_.prefix_inc();
            return 0_u8;
        }
        let mut c: u8 = (*(*this).data_.offset(((*this).pos_.postfix_inc()) as isize));
        if ((c as i32) == (255)) {
            let mut escape: u8 = (*(*this).data_.offset(((*this).pos_) as isize));
            if ((escape as i32) == (0)) {
                (*this).pos_.prefix_inc();
            } else {
                (*this).next_marker_pos_ = ((*this).pos_).wrapping_sub(1_usize);
            }
        }
        return c;
    }
    pub unsafe fn FillBitWindow(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        if (((*this).bits_left_) <= (16)) {
            'loop_: while (((*this).bits_left_) <= (56)) {
                (*this).val_ <<= 8;
                (*this).val_ |= (BitReaderState_243::GetNextByte(LvalueRef::bind(this)) as u64);
                (*this).bits_left_ += 8;
            }
        }
    }
    pub unsafe fn ReadBits(this: LvalueRef<Self>, mut nbits: i32) -> i32 {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        BitReaderState_243::FillBitWindow(LvalueRef::bind(this));
        let mut val: u64 = ((((*this).val_) >> (((*this).bits_left_) - (nbits)))
            & (((1_u64) << (nbits)).wrapping_sub(1_u64)));
        (*this).bits_left_ -= nbits;
        if !((val) < (((1_u32) << (31)) as u64)) {
            BrunsliDumpAndAbort_79(c"jpeg_data_reader.cc".as_ptr(), 471, c"ReadBits".as_ptr());
            'loop_: while true {}
        };
        return (val as i32);
    }
    pub unsafe fn IsUnhealthy(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        return (((*this).pos_) > (((*this).next_marker_pos_).wrapping_add(32_usize)));
    }
    pub unsafe fn FinishStream(
        this: LvalueRef<Self>,
        mut jpg: *mut brunsli_JPEGData,
        mut pos: *mut usize,
    ) -> bool {
        let this = (this.as_ptr() as *mut BitReaderState_243);
        let mut npadbits: i32 = (((*this).bits_left_) & (7));
        if ((npadbits) > (0)) {
            let mut padmask: u64 = ((1_u64) << (npadbits)).wrapping_sub(1_u64);
            let mut padbits: u64 =
                ((((*this).val_) >> (((*this).bits_left_) - (npadbits))) & (padmask));
            if ((padbits) != (padmask)) {
                (*jpg).has_zero_padding_bit = true;
            }
            {
                let mut i: i32 = ((npadbits) - (1));
                'loop_: while ((i) >= (0)) {
                    'for_body: {
                        CxxVector::push_back_rvalue(
                            (&mut (*jpg).padding_bits).bind_lvalue(),
                            (&mut ((((padbits) >> (i)) & (1_u64)) as i32)).bind_rvalue(),
                        );
                    }
                    i.prefix_dec();
                }
            }
        }
        let mut unused_bytes_left: i32 = (((*this).bits_left_) >> (3));
        'loop_: while ((unused_bytes_left.postfix_dec()) > (0)) {
            (*this).pos_.prefix_dec();
            if ((((*this).pos_) < ((*this).next_marker_pos_))
                && (((*(*this).data_.offset(((*this).pos_) as isize)) as i32) == (0)))
                && (((*(*this)
                    .data_
                    .offset((((*this).pos_).wrapping_sub(1_usize)) as isize))
                    as i32)
                    == (255))
            {
                (*this).pos_.prefix_dec();
            }
        }
        if (((*this).pos_) > ((*this).next_marker_pos_)) {
            write!((*libcc2rs::cerr_unsafe()), "Unexpected end of scan.\n",);
            return false;
        }
        (*pos) = (*this).pos_;
        return true;
    }
}
pub unsafe fn ReadSymbol_244(
    mut table: *const brunsli_HuffmanTableEntry,
    mut br: *mut BitReaderState_243,
) -> i32 {
    let mut nbits: i32 = 0_i32;
    BitReaderState_243::FillBitWindow(LvalueRef::bind(&raw mut (*br)));
    let mut val: i32 = (((((*br).val_) >> (((*br).bits_left_) - (8))) & (255_u64)) as i32);
    table = (table).wrapping_add(val as usize);
    nbits = (((*table).bits as i32) - (8));
    if ((nbits) > (0)) {
        (*br).bits_left_ -= 8;
        table = (table).wrapping_add(((*table).value as i32) as usize);
        val = (((((*br).val_) >> (((*br).bits_left_) - (nbits)))
            & ((((1) << (nbits)) - (1)) as u64)) as i32);
        table = (table).wrapping_add(val as usize);
    }
    (*br).bits_left_ -= ((*table).bits as i32);
    return ((*table).value as i32);
}
pub unsafe fn HuffExtend_245(mut x: i32, mut s: i32) -> i32 {
    if !((s) >= (1)) {
        BrunsliDumpAndAbort_79(c"jpeg_data_reader.cc".as_ptr(), 575, c"HuffExtend".as_ptr());
        'loop_: while true {}
    };
    let mut half: i32 = ((1) << ((s) - (1)));
    if ((x) >= (half)) {
        if !((x) < ((1) << (s))) {
            BrunsliDumpAndAbort_79(c"jpeg_data_reader.cc".as_ptr(), 578, c"HuffExtend".as_ptr());
            'loop_: while true {}
        };
        return x;
    } else {
        return (((x) - ((1) << (s))) + (1));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn DecodeDCTBlock_246(
    mut dc_huff: *const brunsli_HuffmanTableEntry,
    mut ac_huff: *const brunsli_HuffmanTableEntry,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut eobrun: *mut i32,
    mut reset_state: *mut bool,
    mut num_zero_runs: *mut i32,
    mut br: *mut BitReaderState_243,
    mut jpg: *mut brunsli_JPEGData,
    mut last_dc_coeff: *mut i16,
    mut coeffs: *mut i16,
) -> bool {
    let mut Am: i32 = ((1) << (Al));
    let mut eobrun_allowed: bool = ((Ss) > (0));
    if ((Ss) == (0)) {
        let mut s: i32 = ReadSymbol_244(dc_huff, br);
        if ((s) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegDCAlphabetSize_9))) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid Huffman symbol {:} for DC coefficient.\n",
                s,
            );
            (*jpg).error = brunsli_JPEGReadError_INVALID_SYMBOL;
            return false;
        }
        let mut diff: i32 = 0;
        if ((s) > (0)) {
            let mut bits: i32 = BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), s);
            diff = HuffExtend_245(bits, s);
        }
        let mut coeff: i32 = ((diff) + ((*last_dc_coeff) as i32));
        let dc_coeff: i32 = ((coeff) * (Am));
        (*coeffs.offset((0) as isize)) = (dc_coeff as i16);
        if ((dc_coeff) != ((*coeffs.offset((0) as isize)) as i32)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid DC coefficient {:}\n",
                dc_coeff,
            );
            (*jpg).error = brunsli_JPEGReadError_NON_REPRESENTABLE_DC_COEFF;
            return false;
        }
        (*last_dc_coeff) = (coeff as i16);
        Ss.prefix_inc();
    }
    if ((Ss) > (Se)) {
        return true;
    }
    if ((*eobrun) > (0)) {
        (*eobrun).prefix_dec();
        return true;
    }
    (*num_zero_runs) = 0;
    {
        let mut k: i32 = Ss;
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                let mut sr: i32 = ReadSymbol_244(ac_huff, br);
                if ((sr)
                    >= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8)))
                {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                        sr,
                        k,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_SYMBOL;
                    return false;
                }
                let mut r: i32 = ((sr) >> (4));
                let mut s: i32 = ((sr) & (15));
                if ((s) > (0)) {
                    k += r;
                    if ((k) > (Se)) {
                        write!(
                            (*libcc2rs::cerr_unsafe()),
                            "Out-of-band coefficient {:} band was {:}-{:}\n",
                            k,
                            Ss,
                            Se,
                        );
                        (*jpg).error = brunsli_JPEGReadError_OUT_OF_BAND_COEFF;
                        return false;
                    }
                    if (((s) + (Al))
                        >= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegDCAlphabetSize_9)))
                    {
                        write!(
                            (*libcc2rs::cerr_unsafe()),
                            "Out of range AC coefficient value: s = {:} Al = {:} k = {:}\n",
                            s,
                            Al,
                            k,
                        );
                        (*jpg).error = brunsli_JPEGReadError_NON_REPRESENTABLE_AC_COEFF;
                        return false;
                    }
                    let mut bits: i32 =
                        BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), s);
                    let mut coeff: i32 = HuffExtend_245(bits, s);
                    (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    )) = (((coeff) * (Am)) as i16);
                    (*num_zero_runs) = 0;
                } else if ((r) == (15)) {
                    k += 15;
                    (*num_zero_runs).prefix_inc();
                } else {
                    if ((eobrun_allowed) && ((k) == (Ss))) && ((*eobrun) == (0)) {
                        (*reset_state) = true;
                    }
                    (*eobrun) = ((1) << (r));
                    if ((r) > (0)) {
                        if !(eobrun_allowed) {
                            write!(
                                (*libcc2rs::cerr_unsafe()),
                                "End-of-block run crossing DC coeff.\n",
                            );
                            (*jpg).error = brunsli_JPEGReadError_EOB_RUN_TOO_LONG;
                            return false;
                        }
                        (*eobrun) +=
                            BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), r);
                    }
                    break 'loop_;
                }
            }
            k.postfix_inc();
        }
    }
    (*eobrun).prefix_dec();
    return true;
}
pub unsafe fn RefineDCTBlock_247(
    mut ac_huff: *const brunsli_HuffmanTableEntry,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut eobrun: *mut i32,
    mut reset_state: *mut bool,
    mut br: *mut BitReaderState_243,
    mut jpg: *mut brunsli_JPEGData,
    mut coeffs: *mut i16,
) -> bool {
    let mut Am: i32 = ((1) << (Al));
    let mut eobrun_allowed: bool = ((Ss) > (0));
    if ((Ss) == (0)) {
        let mut s: i32 = BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), 1);
        let mut dc_coeff: i16 = (*coeffs.offset((0) as isize));
        dc_coeff = ((dc_coeff as i32) | ((s) * (Am))) as i16;
        (*coeffs.offset((0) as isize)) = dc_coeff;
        Ss.prefix_inc();
    }
    if ((Ss) > (Se)) {
        return true;
    }
    let mut p1: i32 = Am;
    let mut m1: i32 = -Am;
    let mut k: i32 = Ss;
    let mut r: i32 = 0_i32;
    let mut s: i32 = 0_i32;
    let mut in_zero_run: bool = false;
    if ((*eobrun) <= (0)) {
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                s = ReadSymbol_244(ac_huff, br);
                if ((s)
                    >= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8)))
                {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                        s,
                        k,
                    );
                    (*jpg).error = brunsli_JPEGReadError_INVALID_SYMBOL;
                    return false;
                }
                r = ((s) >> (4));
                s &= 15;
                if (s != 0) {
                    if ((s) != (1)) {
                        write!(
                            (*libcc2rs::cerr_unsafe()),
                            "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                            s,
                            k,
                        );
                        (*jpg).error = brunsli_JPEGReadError_INVALID_SYMBOL;
                        return false;
                    }
                    s = if (BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), 1) != 0) {
                        p1
                    } else {
                        m1
                    };
                    in_zero_run = false;
                } else {
                    if ((r) != (15)) {
                        if ((eobrun_allowed) && ((k) == (Ss))) && ((*eobrun) == (0)) {
                            (*reset_state) = true;
                        }
                        (*eobrun) = ((1) << (r));
                        if ((r) > (0)) {
                            if !(eobrun_allowed) {
                                write!(
                                    (*libcc2rs::cerr_unsafe()),
                                    "End-of-block run crossing DC coeff.\n",
                                );
                                (*jpg).error = brunsli_JPEGReadError_EOB_RUN_TOO_LONG;
                                return false;
                            }
                            (*eobrun) +=
                                BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), r);
                        }
                        break 'loop_;
                    }
                    in_zero_run = true;
                }
                let mut __do_while = true;
                'loop_: while __do_while || ((k) <= (Se)) {
                    __do_while = false;
                    let mut thiscoef: i16 = (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    ));
                    if ((thiscoef as i32) != (0)) {
                        if (BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), 1) != 0) {
                            if (((thiscoef as i32) & (p1)) == (0)) {
                                if ((thiscoef as i32) >= (0)) {
                                    thiscoef = ((thiscoef as i32) + p1) as i16;
                                } else {
                                    thiscoef = ((thiscoef as i32) + m1) as i16;
                                }
                            }
                        }
                        (*coeffs.offset(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                                [(k) as usize]) as isize,
                        )) = thiscoef;
                    } else {
                        if ((*r.prefix_dec()) < (0)) {
                            break;
                        }
                    }
                    k.postfix_inc();
                }
                if (s != 0) {
                    if ((k) > (Se)) {
                        write!(
                            (*libcc2rs::cerr_unsafe()),
                            "Out-of-band coefficient {:} band was {:}-{:}\n",
                            k,
                            Ss,
                            Se,
                        );
                        (*jpg).error = brunsli_JPEGReadError_OUT_OF_BAND_COEFF;
                        return false;
                    }
                    (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    )) = (s as i16);
                }
            }
            k.postfix_inc();
        }
    }
    if in_zero_run {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Extra zero run before end-of-block.\n",
        );
        (*jpg).error = brunsli_JPEGReadError_EXTRA_ZERO_RUN;
        return false;
    }
    if ((*eobrun) > (0)) {
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                let mut thiscoef: i16 = (*coeffs.offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                        [(k) as usize]) as isize,
                ));
                if ((thiscoef as i32) != (0)) {
                    if (BitReaderState_243::ReadBits(LvalueRef::bind(&raw mut (*br)), 1) != 0) {
                        if (((thiscoef as i32) & (p1)) == (0)) {
                            if ((thiscoef as i32) >= (0)) {
                                thiscoef = ((thiscoef as i32) + p1) as i16;
                            } else {
                                thiscoef = ((thiscoef as i32) + m1) as i16;
                            }
                        }
                    }
                    (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    )) = thiscoef;
                }
            }
            k.postfix_inc();
        }
    }
    (*eobrun).prefix_dec();
    return true;
}
pub unsafe fn ProcessRestart_248(
    mut data: *const u8,
    len: usize,
    mut next_restart_marker: *mut i32,
    mut br: *mut BitReaderState_243,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let mut pos: usize = 0_usize;
    if !(BitReaderState_243::FinishStream(
        LvalueRef::bind(&raw mut (*br)),
        jpg,
        (&mut pos as *mut usize),
    )) {
        (*jpg).error = brunsli_JPEGReadError_INVALID_SCAN;
        return false;
    }
    let mut expected_marker: i32 = ((208) + (*next_restart_marker));
    if (((pos).wrapping_add(2_usize)) > (len)) || (((*data.offset((pos) as isize)) as i32) != (255))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
            (if ((pos) < (len)) {
                ((*data.offset((pos) as isize)) as i32)
            } else {
                0
            }),
            pos,
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND;
        return false;
    };
    let mut marker: i32 = ((*data.offset(((pos).wrapping_add(1_usize)) as isize)) as i32);
    if ((marker) != (expected_marker)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Did not find expected restart marker {:} actual={:}\n",
            expected_marker,
            marker,
        );
        (*jpg).error = brunsli_JPEGReadError_WRONG_RESTART_MARKER;
        return false;
    }
    BitReaderState_243::Reset(LvalueRef::bind(&raw mut (*br)), (pos).wrapping_add(2_usize));
    (*next_restart_marker) += 1;
    (*next_restart_marker) &= 7;
    return true;
}
pub unsafe fn ProcessScan_249(
    mut data: *const u8,
    len: usize,
    dc_huff_lut: LvalueRef<Const<CxxVector<brunsli_HuffmanTableEntry>>>,
    ac_huff_lut: LvalueRef<Const<CxxVector<brunsli_HuffmanTableEntry>>>,
    mut scan_progression: *mut [u16; 64],
    mut is_progressive: bool,
    mut pos: *mut usize,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let dc_huff_lut = (dc_huff_lut.as_ptr() as *const CxxVector<brunsli_HuffmanTableEntry>);
    let ac_huff_lut = (ac_huff_lut.as_ptr() as *const CxxVector<brunsli_HuffmanTableEntry>);
    if !(ProcessSOS_236(data, len, pos, jpg)) {
        return false;
    }
    let mut scan_info: *mut brunsli_JPEGScanInfo =
        (&mut *CxxVector::back((&mut (*jpg).scan_info).bind_lvalue()));
    let mut is_interleaved: bool = (((*scan_info).num_components) > (1_usize));
    let mut MCUs_per_row: i32 = 0_i32;
    let mut MCU_rows: i32 = 0_i32;
    if is_interleaved {
        MCUs_per_row = (*jpg).MCU_cols;
        MCU_rows = (*jpg).MCU_rows;
    } else {
        let c: *const brunsli_JPEGComponent = &(*CxxVector::element(
            (&mut (*jpg).components).bind_lvalue(),
            ((&mut (*scan_info)).components[(0_usize)].comp_idx as usize),
        ));
        MCUs_per_row = ({
            let _a: i32 = (((*jpg).width) * ((*c).h_samp_factor));
            let _b: i32 = ((8) * ((*jpg).max_h_samp_factor));
            DivCeil_232(_a, _b)
        });
        MCU_rows = ({
            let _a: i32 = (((*jpg).height) * ((*c).v_samp_factor));
            let _b: i32 = ((8) * ((*jpg).max_v_samp_factor));
            DivCeil_232(_a, _b)
        });
    }
    let mut last_dc_coeff: [i16; 4] = [0_i16; 4];
    object!(br, BitReaderState_243::constructor_1(data, len, (*pos)));
    let mut restarts_to_go: i32 = (*jpg).restart_interval;
    let mut next_restart_marker: i32 = 0;
    let mut eobrun: i32 = -1_i32;
    let mut block_scan_index: i32 = 0;
    let Al: i32 = if is_progressive { (*scan_info).Al } else { 0 };
    let Ah: i32 = if is_progressive { (*scan_info).Ah } else { 0 };
    let Ss: i32 = if is_progressive { (*scan_info).Ss } else { 0 };
    let Se: i32 = if is_progressive { (*scan_info).Se } else { 63 };
    let scan_bitmask: u16 = (if ((Ah) == (0)) {
        (((65535) << (Al)) as u32)
    } else {
        ((1_u32) << (Al))
    } as u16);
    let refinement_bitmask: u16 = ((((1) << (Al)) - (1)) as u16);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((*scan_info).num_components)) {
            'for_body: {
                let mut comp_idx: i32 = ((&mut (*scan_info)).components[(i)].comp_idx as i32);
                {
                    let mut k: i32 = Ss;
                    'loop_: while ((k) <= (Se)) {
                        'for_body: {
                            if ((((*scan_progression.offset((comp_idx) as isize))[(k) as usize]
                                as i32)
                                & (scan_bitmask as i32))
                                != 0)
                            {
                                write!(
                                    (*libcc2rs::cerr_unsafe()),
                                    "Overlapping scans: component = {:} k = {:} prev_mask: {:} cur_mask: {:}\n",
                                    comp_idx,
                                    k,
                                    (*scan_progression.offset((i) as isize))[(k) as usize],
                                    scan_bitmask,
                                );
                                (*jpg).error = brunsli_JPEGReadError_OVERLAPPING_SCANS;
                                return false;
                            }
                            if ((((*scan_progression.offset((comp_idx) as isize))[(k) as usize]
                                as i32)
                                & (refinement_bitmask as i32))
                                != 0)
                            {
                                write!(
                                    (*libcc2rs::cerr_unsafe()),
                                    "Invalid scan order, a more refined scan was already done: component = {:} k = {:} prev_mask: {:} cur_mask: {:}\n",
                                    comp_idx,
                                    k,
                                    (*scan_progression.offset((i) as isize))[(k) as usize],
                                    scan_bitmask,
                                );
                                (*jpg).error = brunsli_JPEGReadError_INVALID_SCAN_ORDER;
                                return false;
                            }
                            (*scan_progression.offset((comp_idx) as isize))[(k) as usize] =
                                (((*scan_progression.offset((comp_idx) as isize))[(k) as usize]
                                    as i32)
                                    | (scan_bitmask as i32)) as u16;
                        }
                        k.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    if ((Al) > (10)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Scan parameter Al = {:} is not supported in brunsli.\n",
            Al,
        );
        (*jpg).error = brunsli_JPEGReadError_NON_REPRESENTABLE_AC_COEFF;
        return false;
    }
    {
        let mut mcu_y: i32 = 0;
        'loop_: while ((mcu_y) < (MCU_rows)) {
            'for_body: {
                {
                    let mut mcu_x: i32 = 0;
                    'loop_: while ((mcu_x) < (MCUs_per_row)) {
                        'for_body: {
                            if (((*jpg).restart_interval) > (0)) {
                                if ((restarts_to_go) == (0)) {
                                    if ProcessRestart_248(
                                        data,
                                        len,
                                        (&mut next_restart_marker as *mut i32),
                                        (&mut br as *mut BitReaderState_243),
                                        jpg,
                                    ) {
                                        restarts_to_go = (*jpg).restart_interval;
                                        {
                                            let mut __tmp_10 = {
                                                (last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void)
                                            };
                                            let byte_0 = (__tmp_10) as *mut u8;
                                            for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                                                *byte_0.offset(offset as isize) = (0) as u8;
                                            }
                                            (__tmp_10)
                                        };
                                        if ((eobrun) > (0)) {
                                            write!(
                                                (*libcc2rs::cerr_unsafe()),
                                                "End-of-block run too long.\n",
                                            );
                                            (*jpg).error = brunsli_JPEGReadError_EOB_RUN_TOO_LONG;
                                            return false;
                                        }
                                        eobrun = -1_i32;
                                    } else {
                                        return false;
                                    }
                                }
                                restarts_to_go.prefix_dec();
                            }
                            if BitReaderState_243::IsUnhealthy(LvalueRef::bind(&raw mut br)) {
                                write!((*libcc2rs::cerr_unsafe()), "Unexpected end of scan.\n",);
                                (*jpg).error = brunsli_JPEGReadError_INVALID_SCAN;
                                return false;
                            }
                            {
                                let mut i: usize = 0_usize;
                                'loop_: while ((i) < ((*scan_info).num_components)) {
                                    'for_body: {
                                        let mut si: *mut brunsli_JPEGComponentScanInfo =
                                            (&mut (&mut (*scan_info)).components[(i)]
                                                as *mut brunsli_JPEGComponentScanInfo);
                                        let mut c: *mut brunsli_JPEGComponent =
                                            (&mut (*CxxVector::element(
                                                (&mut (*jpg).components).bind_lvalue(),
                                                ((*si).comp_idx as usize),
                                            ))
                                                as *mut brunsli_JPEGComponent);
                                        let mut dc_lut: *const brunsli_HuffmanTableEntry =
                                            (&(*CxxVector::element_const(
                                                (dc_huff_lut).bind_lvalue_const(),
                                                ((((*si).dc_tbl_idx)
                                                    * (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kJpegHuffmanLutSize_231,
                                                    )))
                                                    as usize),
                                            ))
                                                as *const brunsli_HuffmanTableEntry);
                                        let mut ac_lut: *const brunsli_HuffmanTableEntry =
                                            (&(*CxxVector::element_const(
                                                (ac_huff_lut).bind_lvalue_const(),
                                                ((((*si).ac_tbl_idx)
                                                    * (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kJpegHuffmanLutSize_231,
                                                    )))
                                                    as usize),
                                            ))
                                                as *const brunsli_HuffmanTableEntry);
                                        let mut nblocks_y: i32 = if is_interleaved {
                                            (*c).v_samp_factor
                                        } else {
                                            1
                                        };
                                        let mut nblocks_x: i32 = if is_interleaved {
                                            (*c).h_samp_factor
                                        } else {
                                            1
                                        };
                                        {
                                            let mut iy: i32 = 0;
                                            'loop_: while ((iy) < (nblocks_y)) {
                                                'for_body: {
                                                    {
                                                        let mut ix: i32 = 0;
                                                        'loop_: while ((ix) < (nblocks_x)) {
                                                            'for_body: {
                                                                let mut block_y: i32 = (((mcu_y)
                                                                    * (nblocks_y))
                                                                    + (iy));
                                                                let mut block_x: i32 = (((mcu_x)
                                                                    * (nblocks_x))
                                                                    + (ix));
                                                                let mut block_idx: i32 =
                                                                    ((((block_y as u32)
                                                                        .wrapping_mul(
                                                                            (*c).width_in_blocks,
                                                                        ))
                                                                    .wrapping_add((block_x as u32)))
                                                                        as i32);
                                                                let mut reset_state: bool = false;
                                                                let mut num_zero_runs: i32 = 0;
                                                                let mut coeffs : *mut i16 = ( & mut (*CxxVector::element((& mut ( * c ) . coeffs ).bind_lvalue(), (( ( ( ( block_idx ) * ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) ) ) ) as usize ) ))) as *mut i16 ) ;
                                                                if ((Ah) == (0)) {
                                                                    if ! ( DecodeDCTBlock_246 ( dc_lut , ac_lut , Ss , Se , Al , ( & mut eobrun as *mut i32 ) , ( & mut reset_state as *mut bool ) , ( & mut num_zero_runs as *mut i32 ) , ( & mut br as *mut BitReaderState_243 ) , jpg , ( & mut last_dc_coeff [ ( ( * si ) . comp_idx ) as usize ] as *mut i16 ) , coeffs , ) ) { return false ;
}
                                                                } else {
                                                                    if ! ( RefineDCTBlock_247 ( ac_lut , Ss , Se , Al , ( & mut eobrun as *mut i32 ) , ( & mut reset_state as *mut bool ) , ( & mut br as *mut BitReaderState_243 ) , jpg , coeffs , ) ) { return false ;
}
                                                                }
                                                                if reset_state {
                                                                    CxxVector::emplace_back(
                                                                        (&mut (*scan_info)
                                                                            .reset_points)
                                                                            .bind_lvalue(),
                                                                        block_scan_index,
                                                                    );
                                                                }
                                                                if ((num_zero_runs) > (0)) {
                                                                    let mut info : brunsli_JPEGScanInfo_ExtraZeroRunInfo = <brunsli_JPEGScanInfo_ExtraZeroRunInfo >::default() ;
                                                                    info.block_idx =
                                                                        block_scan_index;
                                                                    info.num_extra_zero_runs =
                                                                        num_zero_runs;
                                                                    CxxVector::push_back(
                                                                        (&mut (*scan_info)
                                                                            .extra_zero_runs)
                                                                            .bind_lvalue(),
                                                                        (&mut info)
                                                                            .bind_lvalue_const(),
                                                                    );
                                                                }
                                                                block_scan_index.prefix_inc();
                                                            }
                                                            ix.prefix_inc();
                                                        }
                                                    }
                                                }
                                                iy.prefix_inc();
                                            }
                                        }
                                    }
                                    i.prefix_inc();
                                }
                            }
                        }
                        mcu_x.prefix_inc();
                    }
                }
            }
            mcu_y.prefix_inc();
        }
    }
    if ((eobrun) > (0)) {
        write!((*libcc2rs::cerr_unsafe()), "End-of-block run too long.\n",);
        (*jpg).error = brunsli_JPEGReadError_EOB_RUN_TOO_LONG;
        return false;
    }
    if !(BitReaderState_243::FinishStream(LvalueRef::bind(&raw mut br), jpg, pos)) {
        (*jpg).error = brunsli_JPEGReadError_INVALID_SCAN;
        return false;
    }
    if ((*pos) > (len)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Unexpected end of file during scan. pos={:} len={:}\n",
            (*pos),
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_UNEXPECTED_EOF;
        return false;
    }
    return true;
}
pub unsafe fn FixupIndexes_250(mut jpg: *mut brunsli_JPEGData) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                let mut c: *mut brunsli_JPEGComponent =
                    (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i)))
                        as *mut brunsli_JPEGComponent);
                let mut found_index: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ((j) < (CxxVector::size((&mut (*jpg).quant).bind_lvalue_const())))
                    {
                        'for_body: {
                            if (((*CxxVector::element((&mut (*jpg).quant).bind_lvalue(), (j)))
                                .index)
                                == ((*c).quant_idx as i32))
                            {
                                (*c).quant_idx = (j as u8);
                                found_index = true;
                                break 'loop_;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if !(found_index) {
                    write!((*libcc2rs::cerr_unsafe()), "Quantization table with index ",);
                    (*libcc2rs::cerr_unsafe()).write_all(
                        &([
                            (&[(*c).quant_idx as u8] as &[u8]),
                            (b" not found." as &[u8]),
                            (b"\n" as &[u8]),
                        ]
                        .concat()),
                    );
                    (*jpg).error = brunsli_JPEGReadError_QUANT_TABLE_NOT_FOUND;
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn FindNextMarker_251(mut data: *const u8, len: usize, mut pos: usize) -> usize {
    let mut num_skipped: usize = 0_usize;
    'loop_: while (((pos).wrapping_add(1_usize)) < (len))
        && (((((*data.offset((pos) as isize)) as i32) != (255))
            || (((*data.offset(((pos).wrapping_add(1_usize)) as isize)) as i32) < (192)))
            || (!((*std::cell::LazyCell::force_mut(&mut *&raw mut kIsValidMarker_252))[(((*data
                .offset(((pos).wrapping_add(1_usize)) as isize))
                as i32)
                - (192))
                as usize]
                != 0)))
    {
        pos.prefix_inc();
        num_skipped.prefix_inc();
    }
    return num_skipped;
}
pub unsafe fn ReadJpeg_196(
    mut data: *const u8,
    len: usize,
    mut mode: brunsli_JpegReadMode,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let mut pos: usize = 0_usize;
    if (((pos).wrapping_add(2_usize)) > (len)) || (((*data.offset((pos) as isize)) as i32) != (255))
    {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
            (if ((pos) < (len)) {
                ((*data.offset((pos) as isize)) as i32)
            } else {
                0
            }),
            pos,
            len,
        );
        (*jpg).error = brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND;
        return false;
    };
    let mut marker: i32 = ((*data.offset(((pos).wrapping_add(1_usize)) as isize)) as i32);
    pos = (pos).wrapping_add(2_usize);
    if ((marker) != (216)) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Did not find expected SOI marker, actual={:}\n",
            marker,
        );
        (*jpg).error = brunsli_JPEGReadError_SOI_NOT_FOUND;
        return false;
    }
    let mut lut_size: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanTables_6))
        * (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanLutSize_231)));
    object!(
        dc_huff_lut,
        (CxxVector<brunsli_HuffmanTableEntry>),
        |dc_huff_lut| Constructor::construct((dc_huff_lut), ((lut_size as usize),))
    );
    object!(
        ac_huff_lut,
        (CxxVector<brunsli_HuffmanTableEntry>),
        |ac_huff_lut| Constructor::construct((ac_huff_lut), ((lut_size as usize),))
    );
    let mut found_sof: bool = false;
    let mut found_dri: bool = false;
    let mut scan_progression: [[u16; 64]; 4] = [[0_u16; 64], [0; 64], [0; 64], [0; 64]];
    CxxVector::resize((&mut (*jpg).padding_bits).bind_lvalue(), (0_usize));
    let mut is_progressive: bool = false;
    let mut __do_while = true;
    'loop_: while __do_while || ((marker) != (217)) {
        __do_while = false;
        let mut num_skipped: usize = FindNextMarker_251(data, len, pos);
        if ((num_skipped) > (0_usize)) {
            CxxVector::push_back_rvalue(
                (&mut (*jpg).marker_order).bind_lvalue(),
                (&mut (255_u8)).bind_rvalue(),
            );
            {
                temporary!(__tmp_12: *const u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_13: *const u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_11: CxxVector<u8> = ZeroInitialization::zero_init());
                CxxVector::push_back_rvalue(
                    (&mut (*jpg).inter_marker_data).bind_lvalue(),
                    (temporary!(__tmp_11, {
                        Constructor::construct((&raw mut __tmp_11), ());
                        let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                            (&raw mut __tmp_11).bind_lvalue(),
                        );
                        CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                            (&raw mut __tmp_11).bind_lvalue(),
                            ParameterObject::bind(&raw mut __pos),
                            (temporary!(__tmp_12 = data.offset((pos) as isize)))
                                .bind_parameter_object(),
                            (temporary!(
                                __tmp_13 =
                                    data.offset((pos) as isize).offset((num_skipped) as isize)
                            ))
                            .bind_parameter_object(),
                        );
                    }))
                    .bind_rvalue(),
                )
            };
            pos = (pos).wrapping_add(num_skipped);
        }
        if (((pos).wrapping_add(2_usize)) > (len))
            || (((*data.offset((pos) as isize)) as i32) != (255))
        {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
                (if ((pos) < (len)) {
                    ((*data.offset((pos) as isize)) as i32)
                } else {
                    0
                }),
                pos,
                len,
            );
            (*jpg).error = brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND;
            return false;
        };
        marker = ((*data.offset(((pos).wrapping_add(1_usize)) as isize)) as i32);
        pos = (pos).wrapping_add(2_usize);
        let mut ok: bool = true;
        'switch: {
            match { marker } {
                __v if __v == 192 || __v == 193 || __v == 194 => {
                    is_progressive = ((marker) == (194));
                    ok = ProcessSOF_235(data, len, mode, (&mut pos as *mut usize), jpg);
                    found_sof = true;
                    break 'switch;
                }
                __v if __v == 196 => {
                    ok = ProcessDHT_237(
                        data,
                        len,
                        mode,
                        (&mut dc_huff_lut as *mut CxxVector<brunsli_HuffmanTableEntry>),
                        (&mut ac_huff_lut as *mut CxxVector<brunsli_HuffmanTableEntry>),
                        (&mut pos as *mut usize),
                        jpg,
                    );
                    break 'switch;
                }
                __v if __v == 208
                    || __v == 209
                    || __v == 210
                    || __v == 211
                    || __v == 212
                    || __v == 213
                    || __v == 214
                    || __v == 215 =>
                {
                    break 'switch;
                }
                __v if __v == 217 => {
                    break 'switch;
                }
                __v if __v == 218 => {
                    if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
                        ok = ProcessScan_249(
                            data,
                            len,
                            LvalueRef::bind(&dc_huff_lut),
                            LvalueRef::bind(&ac_huff_lut),
                            scan_progression.as_mut_ptr(),
                            is_progressive,
                            (&mut pos as *mut usize),
                            jpg,
                        );
                    }
                    break 'switch;
                }
                __v if __v == 219 => {
                    ok = ProcessDQT_239(data, len, (&mut pos as *mut usize), jpg);
                    break 'switch;
                }
                __v if __v == 221 => {
                    ok = ProcessDRI_240(
                        data,
                        len,
                        (&mut pos as *mut usize),
                        (&mut found_dri as *mut bool),
                        jpg,
                    );
                    break 'switch;
                }
                __v if __v == 224
                    || __v == 225
                    || __v == 226
                    || __v == 227
                    || __v == 228
                    || __v == 229
                    || __v == 230
                    || __v == 231
                    || __v == 232
                    || __v == 233
                    || __v == 234
                    || __v == 235
                    || __v == 236
                    || __v == 237
                    || __v == 238
                    || __v == 239 =>
                {
                    if ((mode as i32) != (brunsli_JpegReadMode_JPEG_READ_TABLES as i32)) {
                        ok = ProcessAPP_241(data, len, (&mut pos as *mut usize), jpg);
                    }
                    break 'switch;
                }
                __v if __v == 254 => {
                    if ((mode as i32) != (brunsli_JpegReadMode_JPEG_READ_TABLES as i32)) {
                        ok = ProcessCOM_242(data, len, (&mut pos as *mut usize), jpg);
                    }
                    break 'switch;
                }
                _ => {
                    write!(
                        (*libcc2rs::cerr_unsafe()),
                        "Unsupported marker: {:} pos={:} len={:}\n",
                        marker,
                        pos,
                        len,
                    );
                    (*jpg).error = brunsli_JPEGReadError_UNSUPPORTED_MARKER;
                    ok = false;
                    break 'switch;
                }
            }
        };
        if !(ok) {
            return false;
        }
        CxxVector::push_back_rvalue(
            (&mut (*jpg).marker_order).bind_lvalue(),
            (&mut (marker as u8)).bind_rvalue(),
        );
        if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_HEADER as i32)) && (found_sof) {
            break;
        }
    }
    if !(found_sof) {
        write!((*libcc2rs::cerr_unsafe()), "Missing SOF marker.\n",);
        (*jpg).error = brunsli_JPEGReadError_SOF_NOT_FOUND;
        return false;
    }
    if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
        if ((pos) < (len)) {
            {
                temporary!(__tmp_15: *const u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_16: *const u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_14: CxxVector<u8> = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut (*jpg).tail_data).bind_lvalue(),
                    (temporary!(__tmp_14, {
                        Constructor::construct((&raw mut __tmp_14), ());
                        let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                            (&raw mut __tmp_14).bind_lvalue(),
                        );
                        CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                            (&raw mut __tmp_14).bind_lvalue(),
                            ParameterObject::bind(&raw mut __pos),
                            (temporary!(__tmp_15 = data.offset((pos) as isize)))
                                .bind_parameter_object(),
                            (temporary!(__tmp_16 = data.offset((len) as isize)))
                                .bind_parameter_object(),
                        );
                    }))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        if !(FixupIndexes_250(jpg)) {
            return false;
        }
        if CxxVector::empty((&mut (*jpg).huffman_code).bind_lvalue_const()) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Need at least one Huffman code table.\n",
            );
            (*jpg).error = brunsli_JPEGReadError_HUFFMAN_TABLE_ERROR;
            return false;
        }
        if ((CxxVector::size((&mut (*jpg).huffman_code).bind_lvalue_const()))
            >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDHTMarkers_10)) as usize))
        {
            write!((*libcc2rs::cerr_unsafe()), "Too many Huffman tables.\n",);
            (*jpg).error = brunsli_JPEGReadError_HUFFMAN_TABLE_ERROR;
            return false;
        }
    }
    return true;
}
static mut kIsValidMarker_252: std::cell::LazyCell<[u8; 64]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_u8, 1_u8, 1_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 1_u8, 1_u8, 1_u8,
            0_u8, 1_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
            1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
            0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 0_u8,
        ]
    });
impl Constructor<()> for brunsli_HuffmanTableEntry {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn NextTableBitSize_253(mut count: *const i32, mut len: i32) -> i32 {
    let mut left: i32 = ((1)
        << ((len)
            - (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanRootTableBits_230))));
    'loop_: while ((len)
        < (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)))
    {
        left -= (*count.offset((len) as isize));
        if ((left) <= (0)) {
            break;
        }
        len.prefix_inc();
        left <<= 1;
    }
    return ((len)
        - (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanRootTableBits_230)));
}
pub unsafe fn BuildJpegHuffmanTable_238(
    mut count: *const i32,
    mut symbols: *const i32,
    mut lut: *mut brunsli_HuffmanTableEntry,
) {
    let mut code: brunsli_HuffmanTableEntry = <brunsli_HuffmanTableEntry>::default();
    let mut table: *mut brunsli_HuffmanTableEntry = std::ptr::null_mut();
    let mut len: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut key: i32 = 0_i32;
    let mut reps: i32 = 0_i32;
    let mut low: i32 = 0_i32;
    let mut table_bits: i32 = 0_i32;
    let mut table_size: i32 = 0_i32;
    let mut tmp_count: [i32; 17] = [0_i32; 17];
    let mut total_count: i32 = 0;
    len = 1;
    'loop_: while ((len)
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)))
    {
        'for_body: {
            tmp_count[(len) as usize] = (*count.offset((len) as isize));
            total_count += tmp_count[(len) as usize];
        }
        len.prefix_inc();
    }
    table = lut;
    table_bits = (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanRootTableBits_230));
    table_size = ((1) << (table_bits));
    if ((total_count) == (1)) {
        code.bits = 0_u8;
        code.value = ((*symbols.offset((0) as isize)) as u16);
        key = 0;
        'loop_: while ((key) < (table_size)) {
            'for_body: {
                (*table.offset((key) as isize)) = code;
            }
            key.prefix_inc();
        }
        return;
    }
    key = 0;
    idx = 0;
    len = 1;
    'loop_: while ((len)
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanRootTableBits_230)))
    {
        'for_body: {
            'loop_: while ((tmp_count[(len) as usize]) > (0)) {
                'for_body: {
                    code.bits = (len as u8);
                    code.value = ((*symbols.offset((idx.postfix_inc()) as isize)) as u16);
                    reps = ((1)
                        << ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kJpegHuffmanRootTableBits_230,
                        )) - (len)));
                    'loop_: while (reps.postfix_dec() != 0) {
                        (*table.offset((key.postfix_inc()) as isize)) = code;
                    }
                }
                tmp_count[(len) as usize].prefix_dec();
            }
        }
        len.prefix_inc();
    }
    table = (table).wrapping_add(table_size as usize);
    table_size = 0;
    low = 0;
    len = ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanRootTableBits_230)) + (1));
    'loop_: while ((len)
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7)))
    {
        'for_body: {
            'loop_: while ((tmp_count[(len) as usize]) > (0)) {
                'for_body: {
                    if ((low) >= (table_size)) {
                        table = (table).wrapping_add(table_size as usize);
                        table_bits =
                            NextTableBitSize_253((tmp_count.as_mut_ptr()).cast_const(), len);
                        table_size = ((1) << (table_bits));
                        low = 0;
                        (*lut.offset((key) as isize)).bits = (((table_bits)
                            + (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kJpegHuffmanRootTableBits_230,
                            )))
                            as u8);
                        (*lut.offset((key) as isize)).value =
                            (((((table as usize).wrapping_sub(lut as usize).cast_signed()
                                / ::std::mem::size_of::<brunsli_HuffmanTableEntry>().cast_signed())
                                as i64)
                                - (key as i64)) as u16);
                        key.prefix_inc();
                    }
                    code.bits = (((len)
                        - (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kJpegHuffmanRootTableBits_230,
                        ))) as u8);
                    code.value = ((*symbols.offset((idx.postfix_inc()) as isize)) as u16);
                    reps = ((1) << ((table_bits) - (code.bits as i32)));
                    'loop_: while (reps.postfix_dec() != 0) {
                        (*table.offset((low.postfix_inc()) as isize)) = code;
                    }
                }
                tmp_count[(len) as usize].prefix_dec();
            }
        }
        len.prefix_inc();
    }
}
impl brunsli_Storage {
    pub unsafe fn constructor_1(this: *mut Self, mut data: *mut u8, mut length: usize) {
        (&raw mut (*this).data).write(data);
        (&raw mut (*this).length).write(length);
        (&raw mut (*this).pos).write(0_usize);
        if !((length) > (0_usize)) {
            BrunsliDumpAndAbort_79(c"write_bits.cc".as_ptr(), 14, c"Storage".as_ptr());
            'loop_: while true {}
        };
        (*data.offset((0) as isize)) = 0_u8;
    }
}
impl brunsli_Storage {}
impl brunsli_Storage {
    pub unsafe fn AppendBytes(this: LvalueRef<Self>, mut src: *const u8, mut len: usize) {
        let this = (this.as_ptr() as *mut brunsli_Storage);
        if !((((*this).pos) & (7_usize)) == (0_usize)) {
            BrunsliDumpAndAbort_79(c"write_bits.cc".as_ptr(), 19, c"AppendBytes".as_ptr());
            'loop_: while true {}
        };
        if !(((brunsli_Storage::GetBytesUsed(LvalueRef::bind((this).cast_const())))
            .wrapping_add(len))
            <= ((*this).length))
        {
            BrunsliDumpAndAbort_79(c"write_bits.cc".as_ptr(), 20, c"AppendBytes".as_ptr());
            'loop_: while true {}
        };
        {
            let mut __tmp_0 =
                { ((*this).data.offset((((*this).pos) >> (3)) as isize) as *mut ::libc::c_void) };
            let mut __tmp_1 = { (src as *const ::libc::c_void) };
            if (len) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (len))
            }
            (__tmp_0)
        };
        (*this).pos = ((*this).pos).wrapping_add((8_usize).wrapping_mul(len));
    }
}
impl Destructible for brunsli_Storage {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_Storage);
        if !((brunsli_Storage::GetBytesUsed(LvalueRef::bind((this).cast_const())))
            <= ((*this).length))
        {
            BrunsliDumpAndAbort_79(c"write_bits.cc".as_ptr(), 26, c"~Storage".as_ptr());
            'loop_: while true {}
        };
    }
}
pub unsafe fn ReadFileInternal_254(
    mut file: *mut ::libc::FILE,
    mut content: *mut Vec<libc::c_char>,
) -> bool {
    if ((libc::fseek((file), (0_i64) as ::libc::c_long, (::libc::SEEK_END))) != (0)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Failed to seek end of input file.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    let mut input_size: i32 = ((libc::ftell((file)) as i64) as i32);
    if ((input_size) == (0)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Input file is empty.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    if ((libc::fseek((file), (0_i64) as ::libc::c_long, (::libc::SEEK_SET))) != (0)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Failed to rewind input file to the beginning.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    {
        (*content).pop();
        (*content).resize((input_size as usize) as usize, 0);
        (*content).push(0)
    };
    let mut read_pos: usize = 0_usize;
    'loop_: while ((read_pos) < ((*(content).cast_const()).len() - 1)) {
        let bytes_read: usize = c_fread(
            (({
                if (read_pos) >= (*content).len() - 1 {
                    panic!("out of bounds access")
                }
                &raw mut (&mut (*content))[(read_pos)]
            }) as *mut ::libc::c_void),
            (1_usize),
            ((((*(content).cast_const()).len() - 1) as u64).wrapping_sub((read_pos as u64))
                as usize),
            (file),
        );
        if ((bytes_read) == (0_usize)) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to read input file\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
        read_pos = (read_pos).wrapping_add(bytes_read);
    }
    return true;
}
pub unsafe fn ReadFile_255(
    file_name: LvalueRef<Const<Vec<libc::c_char>>>,
    mut content: *mut Vec<libc::c_char>,
) -> bool {
    let file_name = (file_name.as_ptr() as *const Vec<libc::c_char>);
    let mut file: *mut ::libc::FILE = libc::fopen(((*file_name).as_ptr()), (c"rb".as_ptr()));
    if (file).is_null() {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Failed to open input file.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    let mut ok: bool = ReadFileInternal_254(file, content);
    if ((libc::fclose((file))) != (0)) {
        if ok {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to close input file.\n".as_ptr() as *const libc::c_char,
            );
        }
        return false;
    }
    return ok;
}
pub unsafe fn WriteFileInternal_256(
    mut file: *mut ::libc::FILE,
    content: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let content = (content.as_ptr() as *const Vec<libc::c_char>);
    let mut write_pos: usize = 0_usize;
    'loop_: while ((write_pos) < ((*content).len() - 1)) {
        let bytes_written: usize = c_fwrite(
            ((&(&(*content))[(write_pos)] as *const libc::c_char) as *const ::libc::c_void),
            (1_usize),
            ((((*content).len() - 1) as u64).wrapping_sub((write_pos as u64)) as usize),
            (file),
        );
        if ((bytes_written) == (0_usize)) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to write output.\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
        write_pos = (write_pos).wrapping_add(bytes_written);
    }
    return true;
}
pub unsafe fn WriteFile_257(
    file_name: LvalueRef<Const<Vec<libc::c_char>>>,
    content: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let file_name = (file_name.as_ptr() as *const Vec<libc::c_char>);
    let content = (content.as_ptr() as *const Vec<libc::c_char>);
    let mut file: *mut ::libc::FILE = libc::fopen(((*file_name).as_ptr()), (c"wb".as_ptr()));
    if (file).is_null() {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Failed to open file for writing.\n".as_ptr() as *const libc::c_char,
        );
        return false;
    }
    let mut ok: bool = WriteFileInternal_256(file, LvalueRef::bind(content));
    if ((libc::fclose((file))) != (0)) {
        if ok {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to close output file.\n".as_ptr() as *const libc::c_char,
            );
        }
        return false;
    }
    return ok;
}
pub unsafe fn ProcessFile_258(
    file_name: LvalueRef<Const<Vec<libc::c_char>>>,
    outfile_name: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let file_name = (file_name.as_ptr() as *const Vec<libc::c_char>);
    let outfile_name = (outfile_name.as_ptr() as *const Vec<libc::c_char>);
    let mut input: Vec<libc::c_char> = vec![0];
    let _dtor_input = DestroyGuard::new(&raw mut input);
    let mut ok: bool = ReadFile_255(
        LvalueRef::bind(file_name),
        (&mut input as *mut Vec<libc::c_char>),
    );
    if !(ok) {
        return false;
    }
    let mut output: Vec<libc::c_char> = vec![0];
    let _dtor_output = DestroyGuard::new(&raw mut output);
    {
        object!(jpg, brunsli_JPEGData::constructor_1());
        let mut input_data: *const u8 = (((input).as_ptr()) as *const u8);
        ok = ReadJpeg_196(
            input_data,
            ((input).len() - 1),
            brunsli_JpegReadMode_JPEG_READ_ALL,
            (&mut jpg as *mut brunsli_JPEGData),
        );
        {
            (input).clear();
            (input).push(0)
        };
        (input).shrink_to_fit();
        if !(ok) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to parse JPEG input.\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
        let mut output_size: usize = GetMaximumBrunsliEncodedSize_145(LvalueRef::bind(&jpg));
        {
            (output).pop();
            (output).resize((output_size) as usize, 0);
            (output).push(0)
        };
        let mut output_data: *mut u8 =
            ((&mut output[(0_usize)] as *mut libc::c_char) as *mut libc::c_char as *mut u8);
        ok = BrunsliEncodeJpeg_191(
            LvalueRef::bind(&jpg),
            output_data,
            (&mut output_size as *mut usize),
        );
        if !(ok) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to transform JPEG to Brunsli\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
        {
            (output).pop();
            (output).resize((output_size) as usize, 0);
            (output).push(0)
        };
    }
    ok = WriteFile_257(LvalueRef::bind(outfile_name), LvalueRef::bind(&output));
    return ok;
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
    if ((argc) != (2)) && ((argc) != (3)) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Usage: cbrunsli FILE [OUTPUT_FILE, default=FILE.brn]\n".as_ptr()
                as *const libc::c_char,
        );
        return 1;
    }
    let mut file_name: Vec<libc::c_char> = {
        let mut __tmp_0 = { (*argv.offset((1) as isize)).cast_const() };
        std::slice::from_raw_parts(
            (__tmp_0),
            (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_file_name = DestroyGuard::new(&raw mut file_name);
    if (file_name).len() <= 1 {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            c"Empty input file name.\n".as_ptr() as *const libc::c_char,
        );
        return 1;
    }
    let mut outfile_name: Vec<libc::c_char> = if ((argc) == (2)) {
        {
            let mut __tmp2 = ((file_name).clone());
            __tmp2.pop();
            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                (c".brn".as_ptr()),
                (0..).position(|i| *(c".brn".as_ptr()).add(i) == 0).unwrap(),
            ));
            __tmp2.push(0);
            __tmp2
        }
    } else {
        {
            let mut __tmp_1 = { (*argv.offset((2) as isize)).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_1),
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
            )
            .to_vec()
        }
    };
    let _dtor_outfile_name = DestroyGuard::new(&raw mut outfile_name);
    let mut ok: bool = ProcessFile_258(LvalueRef::bind(&file_name), LvalueRef::bind(&outfile_name));
    return if ok { 0 } else { 1 };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const BRUNSLI_ANS_LOG_TAB_SIZE_0);
    std::cell::LazyCell::force(&*&raw const BRUNSLI_ANS_TAB_SIZE_1);
    std::cell::LazyCell::force(&*&raw const kFallbackVersion_2);
    std::cell::LazyCell::force(&*&raw const kDCTBlockSize_3);
    std::cell::LazyCell::force(&*&raw const kMaxComponents_4);
    std::cell::LazyCell::force(&*&raw const kMaxQuantTables_5);
    std::cell::LazyCell::force(&*&raw const kMaxHuffmanTables_6);
    std::cell::LazyCell::force(&*&raw const kJpegHuffmanMaxBitLength_7);
    std::cell::LazyCell::force(&*&raw const kJpegHuffmanAlphabetSize_8);
    std::cell::LazyCell::force(&*&raw const kJpegDCAlphabetSize_9);
    std::cell::LazyCell::force(&*&raw const kMaxDHTMarkers_10);
    std::cell::LazyCell::force(&*&raw const kMaxDimPixels_11);
    std::cell::LazyCell::force(&*&raw const kDefaultQuantMatrix_12);
    std::cell::LazyCell::force(&*&raw const kJPEGNaturalOrder_13);
    std::cell::LazyCell::force(&*&raw const kJPEGZigZagOrder_14);
    std::cell::LazyCell::force(&*&raw const kBrunsliMaxNumBlocks_18);
    std::cell::LazyCell::force(&*&raw const kBrunsliMaxDCAbsVal_19);
    std::cell::LazyCell::force(&*&raw const kMaxContextMapAlphabetSize_20);
    std::cell::LazyCell::force(&*&raw const kHuffmanTableBits_21);
    std::cell::LazyCell::force(&*&raw const kMaxHuffmanBits_22);
    std::cell::LazyCell::force(&*&raw const kBrunsliShortMarkerLimit_23);
    std::cell::LazyCell::force(&*&raw const kBrunsliMultibyteMarkerLimit_24);
    std::cell::LazyCell::force(&*&raw const kBrunsliWiringTypeVarint_25);
    std::cell::LazyCell::force(&*&raw const kBrunsliWiringTypeLengthDelimited_26);
    std::cell::LazyCell::force(&*&raw const kBrunsliMaxSampling_27);
    std::cell::LazyCell::force(&*&raw const kBrunsliSignatureTag_30);
    std::cell::LazyCell::force(&*&raw const kBrunsliHeaderTag_31);
    std::cell::LazyCell::force(&*&raw const kBrunsliMetaDataTag_32);
    std::cell::LazyCell::force(&*&raw const kBrunsliJPEGInternalsTag_33);
    std::cell::LazyCell::force(&*&raw const kBrunsliQuantDataTag_34);
    std::cell::LazyCell::force(&*&raw const kBrunsliHistogramDataTag_35);
    std::cell::LazyCell::force(&*&raw const kBrunsliDCDataTag_36);
    std::cell::LazyCell::force(&*&raw const kBrunsliACDataTag_37);
    std::cell::LazyCell::force(&*&raw const kBrunsliOriginalJpgTag_38);
    std::cell::LazyCell::force(&*&raw const kBrunsliHeaderWidthTag_39);
    std::cell::LazyCell::force(&*&raw const kBrunsliHeaderHeightTag_40);
    std::cell::LazyCell::force(&*&raw const kBrunsliHeaderVersionCompTag_41);
    std::cell::LazyCell::force(&*&raw const kBrunsliHeaderSubsamplingTag_42);
    std::cell::LazyCell::force(&*&raw const kBrunsliSignatureSize_43);
    std::cell::LazyCell::force(&*&raw const kMaxApp0Densities_45);
    std::cell::LazyCell::force(&*&raw const kApp0Densities_46);
    std::cell::LazyCell::force(&*&raw const kNumStockQuantTables_47);
    std::cell::LazyCell::force(&*&raw const kStockQuantizationTables_48);
    std::cell::LazyCell::force(&*&raw const kComponentIds123_49);
    std::cell::LazyCell::force(&*&raw const kComponentIdsGray_50);
    std::cell::LazyCell::force(&*&raw const kComponentIdsRGB_51);
    std::cell::LazyCell::force(&*&raw const kComponentIdsCustom_52);
    std::cell::LazyCell::force(&*&raw const kNumStockDCHuffmanCodes_53);
    std::cell::LazyCell::force(&*&raw const kStockDCHuffmanCodeCounts_54);
    std::cell::LazyCell::force(&*&raw const kStockDCHuffmanCodeValues_55);
    std::cell::LazyCell::force(&*&raw const kNumStockACHuffmanCodes_56);
    std::cell::LazyCell::force(&*&raw const kStockACHuffmanCodeCounts_57);
    std::cell::LazyCell::force(&*&raw const kStockACHuffmanCodeTotalCount_58);
    std::cell::LazyCell::force(&*&raw const kStockACHuffmanCodeValues_59);
    std::cell::LazyCell::force(&*&raw const kDefaultDCValues_60);
    std::cell::LazyCell::force(&*&raw const kDefaultACValues_61);
    std::cell::LazyCell::force(&*&raw const kBrunsliSignature_44);
    std::cell::LazyCell::force(&*&raw const AppData_0xe0_62);
    std::cell::LazyCell::force(&*&raw const AppData_0xec_64);
    std::cell::LazyCell::force(&*&raw const AppData_0xee_65);
    std::cell::LazyCell::force(&*&raw const AppData_0xe2_63);
    std::cell::LazyCell::force(&*&raw const kNormalizeThreshold_76);
    std::cell::LazyCell::force(&*&raw const kDivLut17_77);
    std::cell::LazyCell::force(&*&raw const kInitProb_80);
    std::cell::LazyCell::force(&*&raw const kInitProbCount_81);
    std::cell::LazyCell::force(&*&raw const kMaxAverageContext_82);
    std::cell::LazyCell::force(&*&raw const kNumAvrgContexts_83);
    std::cell::LazyCell::force(&*&raw const kNumNonZeroBits_84);
    std::cell::LazyCell::force(&*&raw const kNumNonZeroTreeSize_85);
    std::cell::LazyCell::force(&*&raw const kNumNonZeroQuant_86);
    std::cell::LazyCell::force(&*&raw const kNumNonZeroContextMax_87);
    std::cell::LazyCell::force(&*&raw const kNumNonZeroContextCount_88);
    std::cell::LazyCell::force(&*&raw const kNonzeroBuckets_89);
    std::cell::LazyCell::force(&*&raw const kNumNonzeroBuckets_90);
    std::cell::LazyCell::force(&*&raw const kNumSchemes_91);
    std::cell::LazyCell::force(&*&raw const kFreqContext_92);
    std::cell::LazyCell::force(&*&raw const kNumNonzeroContext_93);
    std::cell::LazyCell::force(&*&raw const kNumNonzeroContextSkip_94);
    std::cell::LazyCell::force(&*&raw const kContextAlgorithm_95);
    std::cell::LazyCell::force(&*&raw const kACPredictPrecisionBits_99);
    std::cell::LazyCell::force(&*&raw const kACPredictPrecision_100);
    std::cell::LazyCell::force(&*&raw const kNumIsEmptyBlockContexts_105);
    std::cell::LazyCell::force(&*&raw const kSqrt2_107);
    std::cell::LazyCell::force(&*&raw const kSqrt2FixedPoint_108);
    std::cell::LazyCell::force(&*&raw const kInitProb_110);
    std::cell::LazyCell::force(&*&raw const kInitProbNonzero_111);
    std::cell::LazyCell::force(&*&raw const kQFactorBits_116);
    std::cell::LazyCell::force(&*&raw const kQFactorLimit_117);
    std::cell::LazyCell::force(&*&raw const kMaxNumSymbolsForSmallCode_121);
    std::cell::LazyCell::force(&*&raw const kLog2Table_126);
    std::cell::LazyCell::force(&*&raw const kMaxNumberOfHistograms_139);
    std::cell::LazyCell::force(&*&raw const kSlackForOneBlock_140);
    std::cell::LazyCell::force(&*&raw const kNumDirectCodes_141);
    std::cell::LazyCell::force(&*&raw const kBrotliQuality_142);
    std::cell::LazyCell::force(&*&raw const kBrotliWindowBits_143);
    std::cell::LazyCell::force(&*&raw const kMaxBypassHeaderSize_192);
    std::cell::LazyCell::force(&*&raw const kHistogramLengthBitLengths_204);
    std::cell::LazyCell::force(&*&raw const kHistogramLengthSymbols_205);
    std::cell::LazyCell::force(&*&raw const kLogCountBitLengths_206);
    std::cell::LazyCell::force(&*&raw const kLogCountSymbols_207);
    std::cell::LazyCell::force(&*&raw const kCodeLengthCodes_211);
    std::cell::LazyCell::force(&*&raw const kJpegHuffmanRootTableBits_230);
    std::cell::LazyCell::force(&*&raw const kJpegHuffmanLutSize_231);
}

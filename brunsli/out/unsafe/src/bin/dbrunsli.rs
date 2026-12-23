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
pub static mut kBitMask_120: std::cell::LazyCell<[i32; 17]> = std::cell::LazyCell::new(|| unsafe {
    [
        0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_WordSource {
    pub data_: *const u8,
    pub len_: usize,
    pub pos_: usize,
    pub error_: bool,
    pub optimistic_: bool,
}
impl brunsli_WordSource {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut data: *const u8,
        mut len: usize,
        mut optimistic: bool,
    ) {
        (&raw mut (*this).data_).write(data);
        (&raw mut (*this).len_).write(((len) & (!1 as usize)));
        (&raw mut (*this).pos_).write(0_usize);
        (&raw mut (*this).error_).write(false);
        (&raw mut (*this).optimistic_).write(optimistic);
    }
    pub unsafe fn GetNextWord(this: LvalueRef<Self>) -> u16 {
        let this = (this.as_ptr() as *mut brunsli_WordSource);
        let mut val: u16 = 0_u16;
        if (((*this).pos_) < ((*this).len_)) {
            val = BrunsliUnalignedRead16_66(
                ((*this).data_.offset(((*this).pos_) as isize) as *const ::libc::c_void),
            );
        } else {
            (*this).error_ = true;
        }
        (*this).pos_ = ((*this).pos_).wrapping_add(2_usize);
        return val;
    }
    pub unsafe fn CanRead(this: LvalueRef<Self>, mut n: usize) -> bool {
        let this = (this.as_ptr() as *mut brunsli_WordSource);
        if (*this).optimistic_ {
            return true;
        }
        let mut delta: usize = (2_usize).wrapping_mul(n);
        let mut projected_end: usize = ((*this).pos_).wrapping_add(delta);
        if ((projected_end) < ((*this).pos_)) {
            return false;
        }
        return ((projected_end) <= ((*this).len_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_BitSource {
    pub val_: u32,
    pub bit_pos_: i32,
}
impl brunsli_BitSource {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn Init(this: LvalueRef<Self>, mut in_: *mut brunsli_WordSource) {
        let this = (this.as_ptr() as *mut brunsli_BitSource);
        (*this).val_ = (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32);
        (*this).bit_pos_ = 0;
    }
    pub unsafe fn ReadBits(
        this: LvalueRef<Self>,
        mut nbits: i32,
        mut in_: *mut brunsli_WordSource,
    ) -> u32 {
        let this = (this.as_ptr() as *mut brunsli_BitSource);
        if ((((*this).bit_pos_) + (nbits)) > (16)) {
            let mut new_bits: u32 =
                (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32);
            (*this).val_ |= ((new_bits) << (16));
        }
        let mut result: u32 = ((((*this).val_) >> ((*this).bit_pos_))
            & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBitMask_120))[(nbits) as usize]
                as u32));
        (*this).bit_pos_ += nbits;
        if (((*this).bit_pos_) > (16)) {
            (*this).bit_pos_ -= 16;
            (*this).val_ >>= 16;
        }
        return result;
    }
    pub unsafe fn Finish(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut brunsli_BitSource);
        let mut n_bits: usize = (((16) - ((*this).bit_pos_)) as usize);
        if ((n_bits) > (0_usize)) {
            let mut padding_bits: i32 = (((((*this).val_) >> ((*this).bit_pos_))
                & ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBitMask_120))[(n_bits)] as u32))
                as i32);
            if ((padding_bits) != (0)) {
                return false;
            }
        }
        return true;
    }
}
impl Default for brunsli_BitSource {
    fn default() -> Self {
        unsafe {
            brunsli_BitSource {
                val_: 0_u32,
                bit_pos_: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_ANSSymbolInfo {
    pub offset_: u16,
    pub freq_: u16,
    pub symbol_: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_ANSDecodingData {
    pub map_: [brunsli_ANSSymbolInfo; 1024],
}
impl brunsli_ANSDecodingData {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_ANSDecodingData {
    fn default() -> Self {
        unsafe {
            brunsli_ANSDecodingData {
                map_: [<brunsli_ANSSymbolInfo>::default(); 1024],
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_ANSDecoder {
    state_: u32,
}
impl brunsli_ANSDecoder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn Init(this: LvalueRef<Self>, mut in_: *mut brunsli_WordSource) {
        let this = (this.as_ptr() as *mut brunsli_ANSDecoder);
        (*this).state_ = (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32);
        (*this).state_ = ((((*this).state_) << (16_u32))
            | (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32));
    }
    pub unsafe fn ReadSymbol(
        this: LvalueRef<Self>,
        code: LvalueRef<Const<brunsli_ANSDecodingData>>,
        mut in_: *mut brunsli_WordSource,
    ) -> i32 {
        let this = (this.as_ptr() as *mut brunsli_ANSDecoder);
        let code = (code.as_ptr() as *const brunsli_ANSDecodingData);
        let res: u32 = (((*this).state_)
            & (((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_TAB_SIZE_1)) - (1))
                as u32));
        let s: *const brunsli_ANSSymbolInfo = &(*code).map_[(res) as usize];
        (*this).state_ = (((*s).freq_ as u32).wrapping_mul(
            (((*this).state_)
                >> (*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))),
        ))
        .wrapping_add(((*s).offset_ as u32));
        if (((*this).state_) < ((1_u32) << (16_u32))) {
            (*this).state_ = ((((*this).state_) << (16_u32))
                | (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32));
        }
        return ((*s).symbol_ as i32);
    }
    pub unsafe fn CheckCRC(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const brunsli_ANSDecoder);
        return (((*this).state_) == ((19_u32) << (16_u32)));
    }
}
impl Default for brunsli_ANSDecoder {
    fn default() -> Self {
        unsafe { brunsli_ANSDecoder { state_: 0_u32 } }
    }
}
impl brunsli_ANSDecodingData {
    pub unsafe fn Init(this: LvalueRef<Self>, counts: LvalueRef<Const<CxxVector<u32>>>) -> bool {
        let this = (this.as_ptr() as *mut brunsli_ANSDecodingData);
        let counts = (counts.as_ptr() as *const CxxVector<u32>);
        let mut pos: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (CxxVector::size((counts).bind_lvalue_const()))) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ((j)
                            < ((*CxxVector::element_const((counts).bind_lvalue_const(), (i)))
                                as usize))
                        {
                            'for_body: {
                                (*this).map_[(pos)].symbol_ = (i as u8);
                                (*this).map_[(pos)].freq_ =
                                    ((*CxxVector::element_const((counts).bind_lvalue_const(), (i)))
                                        as u16);
                                (*this).map_[(pos)].offset_ = (j as u16);
                            }
                            {
                                j.prefix_inc();
                                pos.prefix_inc()
                            };
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        return ((pos)
            == ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_TAB_SIZE_1))
                as usize));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_BrunsliBitReader {
    pub next_: *const u8,
    pub end_: *const u8,
    pub num_bits_: u32,
    pub bits_: u32,
    pub num_debt_bytes_: u32,
    pub is_healthy_: bool,
    pub is_optimistic_: bool,
}
pub unsafe fn BrunsliBitReaderBitMask_121(mut n: u32) -> u32 {
    return !((4294967295_u32) << (n));
}
pub unsafe fn BrunsliBitReaderOweByte_122(mut br: *mut brunsli_BrunsliBitReader) {
    (*br).num_bits_ = ((*br).num_bits_).wrapping_add(8_u32);
    (*br).num_debt_bytes_.postfix_inc();
}
pub unsafe fn BrunsliBitReaderMaybeFetchByte_123(
    mut br: *mut brunsli_BrunsliBitReader,
    mut n_bits: u32,
) {
    if (((*br).num_bits_) < (n_bits)) {
        if (((((*br).next_) >= ((*br).end_)) as i64) != 0) {
            BrunsliBitReaderOweByte_122(br);
        } else {
            (*br).bits_ |= (((*(*br).next_) as u32) << ((*br).num_bits_));
            (*br).num_bits_ = ((*br).num_bits_).wrapping_add(8_u32);
            (*br).next_.postfix_inc();
        }
    }
}
pub unsafe fn BrunsliBitReaderGet_124(
    mut br: *mut brunsli_BrunsliBitReader,
    mut n_bits: u32,
) -> u32 {
    if !((n_bits) <= (24_u32)) {
        BrunsliDumpAndAbort_79(
            c"bit_reader.cc".as_ptr(),
            110,
            c"BrunsliBitReaderGet".as_ptr(),
        );
        'loop_: while true {}
    };
    BrunsliBitReaderMaybeFetchByte_123(br, n_bits);
    if ((n_bits) > (8_u32)) {
        BrunsliBitReaderMaybeFetchByte_123(br, n_bits);
        if ((n_bits) > (16_u32)) {
            BrunsliBitReaderMaybeFetchByte_123(br, n_bits);
        }
    }
    return (((*br).bits_) & (BrunsliBitReaderBitMask_121(n_bits)));
}
pub unsafe fn BrunsliBitReaderDrop_125(mut br: *mut brunsli_BrunsliBitReader, mut n_bits: u32) {
    if !((n_bits) <= ((*br).num_bits_)) {
        BrunsliDumpAndAbort_79(
            c"bit_reader.cc".as_ptr(),
            121,
            c"BrunsliBitReaderDrop".as_ptr(),
        );
        'loop_: while true {}
    };
    (*br).bits_ >>= n_bits;
    (*br).num_bits_ = ((*br).num_bits_).wrapping_sub(n_bits);
}
pub unsafe fn BrunsliBitReaderRead_126(
    mut br: *mut brunsli_BrunsliBitReader,
    mut n_bits: u32,
) -> u32 {
    let mut result: u32 = BrunsliBitReaderGet_124(br, n_bits);
    BrunsliBitReaderDrop_125(br, n_bits);
    return result;
}
pub unsafe fn BrunsliBitReaderInit_127(mut br: *mut brunsli_BrunsliBitReader) {
    (*br).num_bits_ = 0_u32;
    (*br).bits_ = 0_u32;
    (*br).num_debt_bytes_ = 0_u32;
    (*br).is_healthy_ = true;
    (*br).is_optimistic_ = false;
}
pub unsafe fn BrunsliBitReaderResume_128(
    mut br: *mut brunsli_BrunsliBitReader,
    mut buffer: *const u8,
    mut length: usize,
) {
    (*br).next_ = buffer;
    (*br).end_ = buffer.offset((length) as isize);
    (*br).is_optimistic_ = false;
}
pub unsafe fn BrunsliBitReaderUnload_129(mut br: *mut brunsli_BrunsliBitReader) {
    'loop_: while (((*br).num_debt_bytes_) > (0_u32)) && (((*br).num_bits_) >= (8_u32)) {
        (*br).num_debt_bytes_.postfix_dec();
        (*br).num_bits_ = ((*br).num_bits_).wrapping_sub(8_u32);
    }
    'loop_: while (((*br).num_bits_) >= (8_u32)) {
        (*br).next_.postfix_dec();
        (*br).num_bits_ = ((*br).num_bits_).wrapping_sub(8_u32);
    }
    (*br).bits_ &= BrunsliBitReaderBitMask_121((*br).num_bits_);
}
pub unsafe fn BrunsliBitReaderSuspend_130(mut br: *mut brunsli_BrunsliBitReader) -> usize {
    BrunsliBitReaderUnload_129(br);
    let mut unused_bytes: usize = (((((*br).end_ as usize)
        .wrapping_sub((*br).next_ as usize)
        .cast_signed()
        / ::std::mem::size_of::<u8>().cast_signed()) as i64)
        as usize);
    (*br).next_ = std::ptr::null();
    (*br).end_ = std::ptr::null();
    return unused_bytes;
}
pub unsafe fn BrunsliBitReaderFinish_131(mut br: *mut brunsli_BrunsliBitReader) {
    let mut n_bits: u32 = (*br).num_bits_;
    if ((n_bits) >= (8_u32)) {
        (*br).is_healthy_ = false;
        return;
    }
    if ((n_bits) > (0_u32)) {
        let mut padding_bits: u32 = BrunsliBitReaderRead_126(br, n_bits);
        if ((padding_bits) != (0_u32)) {
            (*br).is_healthy_ = false;
        }
    }
}
pub unsafe fn BrunsliBitReaderIsHealthy_132(mut br: *mut brunsli_BrunsliBitReader) -> bool {
    BrunsliBitReaderUnload_129(br);
    return (((*br).num_debt_bytes_) == (0_u32)) && ((*br).is_healthy_);
}
pub unsafe fn BrunsliBitReaderSetOptimistic_133(mut br: *mut brunsli_BrunsliBitReader) {
    (*br).is_optimistic_ = true;
}
pub unsafe fn BrunsliBitReaderCanRead_134(
    mut br: *mut brunsli_BrunsliBitReader,
    mut n_bits: usize,
) -> bool {
    if (*br).is_optimistic_ {
        return true;
    }
    if (((*br).num_debt_bytes_) != (0_u32)) {
        return false;
    }
    if (((*br).num_bits_ as usize) >= (n_bits)) {
        return true;
    }
    let mut num_extra_bytes: usize =
        ((((n_bits).wrapping_sub(((*br).num_bits_ as usize))).wrapping_add(7_usize)) >> (3));
    return (((*br).next_.offset((num_extra_bytes) as isize)) <= ((*br).end_));
}
pub type brunsli_BrunsliStatus = u32;
pub const brunsli_BrunsliStatus_BRUNSLI_OK: brunsli_BrunsliStatus = 0;
pub const brunsli_BrunsliStatus_BRUNSLI_NON_REPRESENTABLE: brunsli_BrunsliStatus = 1;
pub const brunsli_BrunsliStatus_BRUNSLI_MEMORY_ERROR: brunsli_BrunsliStatus = 2;
pub const brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM: brunsli_BrunsliStatus = 3;
pub const brunsli_BrunsliStatus_BRUNSLI_COMPRESSION_ERROR: brunsli_BrunsliStatus = 4;
pub const brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN: brunsli_BrunsliStatus = 5;
pub const brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR: brunsli_BrunsliStatus = 6;
pub const brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA: brunsli_BrunsliStatus = 7;
pub type brunsli_BrunsliDecoder_Status = u32;
pub const brunsli_BrunsliDecoder_Status_NEEDS_MORE_INPUT: brunsli_BrunsliDecoder_Status = 0;
pub const brunsli_BrunsliDecoder_Status_NEEDS_MORE_OUTPUT: brunsli_BrunsliDecoder_Status = 1;
pub const brunsli_BrunsliDecoder_Status_ERROR: brunsli_BrunsliDecoder_Status = 2;
pub const brunsli_BrunsliDecoder_Status_DONE: brunsli_BrunsliDecoder_Status = 3;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct brunsli_BrunsliDecoder {
    jpg_: Option<Box<brunsli_JPEGData>>,
    state_: Option<Box<brunsli_internal_dec_State>>,
}
impl brunsli_BrunsliDecoder {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).jpg_).write(None);
        (&raw mut (*this).state_).write(None);
        {
            let mut __tmp_0 = {
                {
                    let __p: *mut brunsli_JPEGData =
                        Box::leak(Box::new(<brunsli_JPEGData>::zero_init()));
                    brunsli_JPEGData::constructor_1(__p);
                    __p
                }
            };
            ((*this).jpg_) = if (__tmp_0).is_null() {
                None
            } else {
                Some(Box::from_raw((__tmp_0)))
            }
        };
        {
            let mut __tmp_1 = {
                {
                    let __p: *mut brunsli_internal_dec_State =
                        Box::leak(Box::new(<brunsli_internal_dec_State>::zero_init()));
                    brunsli_internal_dec_State::constructor_1(__p);
                    __p
                }
            };
            ((*this).state_) = if (__tmp_1).is_null() {
                None
            } else {
                Some(Box::from_raw((__tmp_1)))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_BinaryArithmeticDecoder {
    low_: u32,
    high_: u32,
    value_: u32,
}
impl brunsli_BinaryArithmeticDecoder {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn Init(this: LvalueRef<Self>, mut in_: *mut brunsli_WordSource) {
        let this = (this.as_ptr() as *mut brunsli_BinaryArithmeticDecoder);
        (*this).low_ = 0_u32;
        (*this).high_ = !0_u32;
        (*this).value_ = (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32);
        (*this).value_ = ((((*this).value_) << (16_u32))
            | (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32));
    }
    pub unsafe fn ReadBit(
        this: LvalueRef<Self>,
        mut prob: i32,
        mut in_: *mut brunsli_WordSource,
    ) -> i32 {
        let this = (this.as_ptr() as *mut brunsli_BinaryArithmeticDecoder);
        let diff: u32 = ((*this).high_).wrapping_sub((*this).low_);
        let split: u32 = ((((*this).low_ as u64)
            .wrapping_add((((diff as u64).wrapping_mul((prob as u64))) >> (8_u32))))
            as u32);
        let mut bit: i32 = 0_i32;
        if (((*this).value_) > (split)) {
            (*this).low_ = (split).wrapping_add(1_u32);
            bit = 1;
        } else {
            (*this).high_ = split;
            bit = 0;
        }
        if (((((*this).low_) ^ ((*this).high_)) >> (16_u32)) == (0_u32)) {
            (*this).value_ = ((((*this).value_) << (16_u32))
                | (brunsli_WordSource::GetNextWord(LvalueRef::bind(&raw mut (*in_))) as u32));
            (*this).low_ <<= 16_u32;
            (*this).high_ <<= 16_u32;
            (*this).high_ |= 65535_u32;
        }
        return bit;
    }
}
impl Default for brunsli_BinaryArithmeticDecoder {
    fn default() -> Self {
        unsafe {
            brunsli_BinaryArithmeticDecoder {
                low_: 0_u32,
                high_: 0_u32,
                value_: 0_u32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_HuffmanCode {
    pub bits: u8,
    pub value: u16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_JPEGOutput {
    cb: Option<unsafe fn(*mut ::libc::c_void, *const u8, usize) -> usize>,
    data: *mut ::libc::c_void,
}
impl brunsli_JPEGOutput {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut cb: Option<unsafe fn(*mut ::libc::c_void, *const u8, usize) -> usize>,
        mut data: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).cb).write(cb);
        (&raw mut (*this).data).write(data);
    }
    pub unsafe fn Write(this: LvalueRef<Const<Self>>, mut buf: *const u8, mut len: usize) -> bool {
        let this = (this.as_ptr() as *const brunsli_JPEGOutput);
        if ((len) == (0_usize)) {
            return true;
        }
        let mut bytes_written: usize = ({
            let _arg0: *mut ::libc::c_void = (*this).data;
            ((*this).cb).unwrap()(_arg0, buf, len)
        });
        return ((bytes_written) == (len));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_internal_dec_ComponentMeta {
    pub context_offset: usize,
    pub h_samp: i32,
    pub v_samp: i32,
    pub context_bits: usize,
    pub ac_stride: i32,
    pub b_stride: i32,
    pub width_in_blocks: i32,
    pub height_in_blocks: i32,
    pub ac_coeffs: *mut i16,
    pub block_state: *mut u8,
    pub quant: [i32; 64],
}
pub type brunsli_internal_dec_Stage = i32;
pub const brunsli_internal_dec_Stage_SIGNATURE: brunsli_internal_dec_Stage = 0;
pub const brunsli_internal_dec_Stage_HEADER: brunsli_internal_dec_Stage = 1;
pub const brunsli_internal_dec_Stage_FALLBACK: brunsli_internal_dec_Stage = 2;
pub const brunsli_internal_dec_Stage_SECTION: brunsli_internal_dec_Stage = 3;
pub const brunsli_internal_dec_Stage_SECTION_BODY: brunsli_internal_dec_Stage = 4;
pub const brunsli_internal_dec_Stage_DONE: brunsli_internal_dec_Stage = 5;
pub const brunsli_internal_dec_Stage_ERROR: brunsli_internal_dec_Stage = 6;
pub type brunsli_internal_dec_SerializationStatus = i32;
pub const brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT:
    brunsli_internal_dec_SerializationStatus = 0;
pub const brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT:
    brunsli_internal_dec_SerializationStatus = 1;
pub const brunsli_internal_dec_SerializationStatus_ERROR: brunsli_internal_dec_SerializationStatus =
    2;
pub const brunsli_internal_dec_SerializationStatus_DONE: brunsli_internal_dec_SerializationStatus =
    3;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct brunsli_internal_dec_State {
    pub stage: brunsli_internal_dec_Stage,
    pub tags_met: u32,
    pub skip_tags: u32,
    pub data: *const u8,
    pub len: usize,
    pub pos: usize,
    pub context_map: *const u8,
    pub entropy_codes: *const brunsli_ANSDecodingData,
    pub use_legacy_context_model: bool,
    pub is_storage_allocated: bool,
    pub meta: CxxVector<brunsli_internal_dec_ComponentMeta>,
    pub internal: Option<Box<brunsli_internal_dec_InternalState>>,
}
impl brunsli_internal_dec_State {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_Arena_brunsli_HuffmanCode_ {
    pub capacity: usize,
    pub storage: Option<Box<[brunsli_HuffmanCode]>>,
}
impl brunsli_Arena_brunsli_HuffmanCode_ {
    pub unsafe fn reserve(this: LvalueRef<Self>, mut limit: usize) {
        let this = (this.as_ptr() as *mut brunsli_Arena_brunsli_HuffmanCode_);
        if (((*this).capacity) < (limit)) {
            (*this).capacity = limit;
            ((*this).storage) = Some(Box::from_raw(
                (Box::leak(
                    (0..(*this).capacity)
                        .map(|_| <brunsli_HuffmanCode>::default())
                        .collect::<Box<[brunsli_HuffmanCode]>>(),
                )),
            ));
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_Arena_brunsli_HuffmanCode_);
        (*this).capacity = 0_usize;
        ((*this).storage) = None;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_Arena_brunsli_HuffmanCode_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_Arena_brunsli_HuffmanCode_);
        (&raw mut (*this).capacity).write((*_a0).capacity);
        (&raw mut (*this).storage).write(((*_a0).storage).take());
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).capacity).write(0_usize);
        (&raw mut (*this).storage).write(None);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_HuffmanDecodingData {
    pub table_: CxxVector<brunsli_HuffmanCode>,
}
impl brunsli_HuffmanDecodingData {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_HuffmanDecodingData>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_HuffmanDecodingData);
        Constructor::construct(
            (&raw mut (*this).table_),
            ((&mut (*_a0).table_).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).table_), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_OutputChunk {
    pub next: *const u8,
    pub len: usize,
    pub buffer: Option<Box<CxxVector<u8>>>,
}
impl brunsli_internal_dec_OutputChunk {
    pub unsafe fn constructor_2(this: *mut Self, mut data: *const u8, mut size: usize) {
        (&raw mut (*this).next).write(data);
        (&raw mut (*this).len).write(size);
        (&raw mut (*this).buffer).write(None);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut size: usize) {
        (&raw mut (*this).next).write(std::ptr::null());
        (&raw mut (*this).len).write(0_usize);
        (&raw mut (*this).buffer).write(None);
        {
            let mut __tmp_2 = {
                {
                    let __p: *mut CxxVector<u8> = Box::leak(Box::new(<CxxVector<u8>>::zero_init()));
                    Constructor::construct((__p), ((size),));
                    __p
                }
            };
            ((*this).buffer) = if (__tmp_2).is_null() {
                None
            } else {
                Some(Box::from_raw((__tmp_2)))
            }
        };
        (*this).next = (CxxVector::data(
            (((*this).buffer)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const CxxVector<u8> as *mut CxxVector<u8>
                }))
            .bind_lvalue(),
        ))
        .cast_const();
        (*this).len = size;
    }
    pub unsafe fn constructor_4(this: *mut Self, bytes: ParameterObject<CxxInitializerList<u8>>) {
        let bytes = (bytes.as_ptr() as *mut CxxInitializerList<u8>);
        (&raw mut (*this).next).write(std::ptr::null());
        (&raw mut (*this).len).write(0_usize);
        (&raw mut (*this).buffer).write(None);
        {
            let mut __tmp_3 = {
                {
                    let __p: *mut CxxVector<u8> = Box::leak(Box::new(<CxxVector<u8>>::zero_init()));
                    Constructor::construct(
                        (__p),
                        ((&mut ((*bytes).clone())).bind_parameter_object(),),
                    );
                    __p
                }
            };
            ((*this).buffer) = if (__tmp_3).is_null() {
                None
            } else {
                Some(Box::from_raw((__tmp_3)))
            }
        };
        (*this).next = (CxxVector::data(
            (((*this).buffer)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const CxxVector<u8> as *mut CxxVector<u8>
                }))
            .bind_lvalue(),
        ))
        .cast_const();
        (*this).len = CxxInitializerList::size((bytes).bind_lvalue_const());
    }
    pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<brunsli_internal_dec_OutputChunk>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_OutputChunk);
        (&raw mut (*this).next).write((*_a0).next);
        (&raw mut (*this).len).write((*_a0).len);
        (&raw mut (*this).buffer).write(((*_a0).buffer).take());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_HuffmanCodeTable {
    pub depth: [i32; 256],
    pub code: [i32; 256],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_BitWriter {
    pub healthy: bool,
    pub output: *mut Vec<brunsli_internal_dec_OutputChunk>,
    pub chunk: brunsli_internal_dec_OutputChunk,
    pub data: *mut u8,
    pub pos: usize,
    pub put_buffer: u64,
    pub put_bits: i32,
}
impl brunsli_internal_dec_BitWriter {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_internal_dec_BitWriter>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_BitWriter);
        (&raw mut (*this).healthy).write((*_a0).healthy);
        (&raw mut (*this).output).write((*_a0).output);
        brunsli_internal_dec_OutputChunk::constructor_7(
            &raw mut (*this).chunk,
            RvalueRef::bind(&mut (*_a0).chunk),
        );
        (&raw mut (*this).data).write((*_a0).data);
        (&raw mut (*this).pos).write((*_a0).pos);
        (&raw mut (*this).put_buffer).write((*_a0).put_buffer);
        (&raw mut (*this).put_bits).write((*_a0).put_bits);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).healthy).write(false);
        (&raw mut (*this).output).write(std::ptr::null_mut());
        brunsli_internal_dec_OutputChunk::constructor_3(&raw mut (*this).chunk, 0_usize);
        (&raw mut (*this).data).write(std::ptr::null_mut());
        (&raw mut (*this).pos).write(0_usize);
        (&raw mut (*this).put_buffer).write(0_u64);
        (&raw mut (*this).put_bits).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_DCTCodingState {
    pub eob_run_: i32,
    pub cur_ac_huff_: *const brunsli_HuffmanCodeTable,
    pub refinement_bits_: CxxVector<u16>,
    pub refinement_bits_count_: usize,
}
impl brunsli_internal_dec_DCTCodingState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_DCTCodingState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_DCTCodingState);
        (&raw mut (*this).eob_run_).write((*_a0).eob_run_);
        (&raw mut (*this).cur_ac_huff_).write((*_a0).cur_ac_huff_);
        Constructor::construct(
            (&raw mut (*this).refinement_bits_),
            ((&mut (*_a0).refinement_bits_).bind_rvalue(),),
        );
        (&raw mut (*this).refinement_bits_count_).write((*_a0).refinement_bits_count_);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).eob_run_).write(0_i32);
        (&raw mut (*this).cur_ac_huff_).write(std::ptr::null());
        Constructor::construct((&raw mut (*this).refinement_bits_), ());
        (&raw mut (*this).refinement_bits_count_).write(0_usize);
    }
}
pub type brunsli_internal_dec_EncodeScanState_Stage = u32;
pub const brunsli_internal_dec_EncodeScanState_Stage_HEAD:
    brunsli_internal_dec_EncodeScanState_Stage = 0;
pub const brunsli_internal_dec_EncodeScanState_Stage_BODY:
    brunsli_internal_dec_EncodeScanState_Stage = 1;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_EncodeScanState {
    pub stage: brunsli_internal_dec_EncodeScanState_Stage,
    pub mcu_y: i32,
    pub bw: brunsli_internal_dec_BitWriter,
    pub last_dc_coeff: [i16; 4],
    pub restarts_to_go: i32,
    pub next_restart_marker: i32,
    pub block_scan_index: i32,
    pub coding_state: brunsli_internal_dec_DCTCodingState,
    pub extra_zero_runs_pos: usize,
    pub next_extra_zero_run_index: i32,
    pub next_reset_point_pos: usize,
    pub next_reset_point: i32,
}
impl brunsli_internal_dec_EncodeScanState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_EncodeScanState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_EncodeScanState);
        (&raw mut (*this).stage).write((*_a0).stage);
        (&raw mut (*this).mcu_y).write((*_a0).mcu_y);
        brunsli_internal_dec_BitWriter::constructor_3(
            &raw mut (*this).bw,
            RvalueRef::bind(&mut (*_a0).bw),
        );
        (&raw mut (*this).last_dc_coeff).write(std::array::from_fn::<_, 4, _>(|__i: usize| {
            (*_a0).last_dc_coeff[(__i)]
        }));
        (&raw mut (*this).restarts_to_go).write((*_a0).restarts_to_go);
        (&raw mut (*this).next_restart_marker).write((*_a0).next_restart_marker);
        (&raw mut (*this).block_scan_index).write((*_a0).block_scan_index);
        brunsli_internal_dec_DCTCodingState::constructor_3(
            &raw mut (*this).coding_state,
            RvalueRef::bind(&mut (*_a0).coding_state),
        );
        (&raw mut (*this).extra_zero_runs_pos).write((*_a0).extra_zero_runs_pos);
        (&raw mut (*this).next_extra_zero_run_index).write((*_a0).next_extra_zero_run_index);
        (&raw mut (*this).next_reset_point_pos).write((*_a0).next_reset_point_pos);
        (&raw mut (*this).next_reset_point).write((*_a0).next_reset_point);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_EncodeScanState_Stage_HEAD);
        (&raw mut (*this).mcu_y).write(0_i32);
        brunsli_internal_dec_BitWriter::constructor_1(&raw mut (*this).bw);
        (&raw mut (*this).last_dc_coeff).write([0_i16; 4]);
        (&raw mut (*this).restarts_to_go).write(0_i32);
        (&raw mut (*this).next_restart_marker).write(0_i32);
        (&raw mut (*this).block_scan_index).write(0_i32);
        brunsli_internal_dec_DCTCodingState::constructor_1(&raw mut (*this).coding_state);
        (&raw mut (*this).extra_zero_runs_pos).write(0_usize);
        (&raw mut (*this).next_extra_zero_run_index).write(0_i32);
        (&raw mut (*this).next_reset_point_pos).write(0_usize);
        (&raw mut (*this).next_reset_point).write(0_i32);
    }
}
pub type brunsli_internal_dec_SerializationState_Stage = u32;
pub const brunsli_internal_dec_SerializationState_Stage_INIT:
    brunsli_internal_dec_SerializationState_Stage = 0;
pub const brunsli_internal_dec_SerializationState_Stage_SERIALIZE_SECTION:
    brunsli_internal_dec_SerializationState_Stage = 1;
pub const brunsli_internal_dec_SerializationState_Stage_DONE:
    brunsli_internal_dec_SerializationState_Stage = 2;
pub const brunsli_internal_dec_SerializationState_Stage_ERROR:
    brunsli_internal_dec_SerializationState_Stage = 3;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_SerializationState {
    pub stage: brunsli_internal_dec_SerializationState_Stage,
    pub output_queue: Vec<brunsli_internal_dec_OutputChunk>,
    pub section_index: usize,
    pub dht_index: i32,
    pub dqt_index: i32,
    pub app_index: i32,
    pub com_index: i32,
    pub data_index: i32,
    pub scan_index: i32,
    pub dc_huff_table: CxxVector<brunsli_HuffmanCodeTable>,
    pub ac_huff_table: CxxVector<brunsli_HuffmanCodeTable>,
    pub pad_bits: *const i32,
    pub pad_bits_end: *const i32,
    pub seen_dri_marker: bool,
    pub is_progressive: bool,
    pub scan_state: brunsli_internal_dec_EncodeScanState,
}
impl brunsli_internal_dec_SerializationState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_SerializationState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_SerializationState);
        (&raw mut (*this).stage).write((*_a0).stage);
        Constructor::construct(
            (&raw mut (*this).output_queue),
            ((&raw mut ((*_a0).output_queue)).bind_rvalue(),),
        );
        (&raw mut (*this).section_index).write((*_a0).section_index);
        (&raw mut (*this).dht_index).write((*_a0).dht_index);
        (&raw mut (*this).dqt_index).write((*_a0).dqt_index);
        (&raw mut (*this).app_index).write((*_a0).app_index);
        (&raw mut (*this).com_index).write((*_a0).com_index);
        (&raw mut (*this).data_index).write((*_a0).data_index);
        (&raw mut (*this).scan_index).write((*_a0).scan_index);
        Constructor::construct(
            (&raw mut (*this).dc_huff_table),
            ((&mut (*_a0).dc_huff_table).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).ac_huff_table),
            ((&mut (*_a0).ac_huff_table).bind_rvalue(),),
        );
        (&raw mut (*this).pad_bits).write((*_a0).pad_bits);
        (&raw mut (*this).pad_bits_end).write((*_a0).pad_bits_end);
        (&raw mut (*this).seen_dri_marker).write((*_a0).seen_dri_marker);
        (&raw mut (*this).is_progressive).write((*_a0).is_progressive);
        brunsli_internal_dec_EncodeScanState::constructor_3(
            &raw mut (*this).scan_state,
            RvalueRef::bind(&mut (*_a0).scan_state),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_SerializationState_Stage_INIT);
        (&raw mut (*this).output_queue).write(Vec::new());
        (&raw mut (*this).section_index).write(0_usize);
        (&raw mut (*this).dht_index).write(0);
        (&raw mut (*this).dqt_index).write(0);
        (&raw mut (*this).app_index).write(0);
        (&raw mut (*this).com_index).write(0);
        (&raw mut (*this).data_index).write(0);
        (&raw mut (*this).scan_index).write(0);
        Constructor::construct((&raw mut (*this).dc_huff_table), ());
        Constructor::construct((&raw mut (*this).ac_huff_table), ());
        (&raw mut (*this).pad_bits).write(std::ptr::null());
        (&raw mut (*this).pad_bits_end).write(std::ptr::null());
        (&raw mut (*this).seen_dri_marker).write(false);
        (&raw mut (*this).is_progressive).write(false);
        brunsli_internal_dec_EncodeScanState::constructor_1(&raw mut (*this).scan_state);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_AcDcState {
    pub next_mcu_y: i32,
    pub next_component: usize,
    pub next_iy: i32,
    pub next_x: i32,
    pub ac_coeffs_order_decoded: bool,
    pub ac: CxxVector<brunsli_ComponentState>,
    pub dc: CxxVector<brunsli_ComponentStateDC>,
}
impl brunsli_internal_dec_AcDcState {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_internal_dec_AcDcState>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_AcDcState);
        (&raw mut (*this).next_mcu_y).write((*_a0).next_mcu_y);
        (&raw mut (*this).next_component).write((*_a0).next_component);
        (&raw mut (*this).next_iy).write((*_a0).next_iy);
        (&raw mut (*this).next_x).write((*_a0).next_x);
        (&raw mut (*this).ac_coeffs_order_decoded).write((*_a0).ac_coeffs_order_decoded);
        Constructor::construct((&raw mut (*this).ac), ((&mut (*_a0).ac).bind_rvalue(),));
        Constructor::construct((&raw mut (*this).dc), ((&mut (*_a0).dc).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).next_mcu_y).write(0);
        (&raw mut (*this).next_component).write(0_usize);
        (&raw mut (*this).next_iy).write(0);
        (&raw mut (*this).next_x).write(0);
        (&raw mut (*this).ac_coeffs_order_decoded).write(false);
        Constructor::construct((&raw mut (*this).ac), ());
        Constructor::construct((&raw mut (*this).dc), ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_internal_dec_SectionState {
    pub tag: usize,
    pub is_active: bool,
    pub is_section: bool,
    pub tags_met: u32,
    pub remaining: usize,
    pub milestone: usize,
    pub projected_end: usize,
}
impl brunsli_internal_dec_SectionState {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_SectionState {
    fn default() -> Self {
        unsafe {
            brunsli_internal_dec_SectionState {
                tag: 0_usize,
                is_active: false,
                is_section: false,
                tags_met: 0_u32,
                remaining: 0_usize,
                milestone: 0_usize,
                projected_end: 0_usize,
            }
        }
    }
}
pub type brunsli_internal_dec_HeaderState_Stage = u32;
pub const brunsli_internal_dec_HeaderState_Stage_READ_TAG: brunsli_internal_dec_HeaderState_Stage =
    0;
pub const brunsli_internal_dec_HeaderState_Stage_ENTER_SECTION:
    brunsli_internal_dec_HeaderState_Stage = 1;
pub const brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG:
    brunsli_internal_dec_HeaderState_Stage = 2;
pub const brunsli_internal_dec_HeaderState_Stage_ITEM_ENTER_SECTION:
    brunsli_internal_dec_HeaderState_Stage = 3;
pub const brunsli_internal_dec_HeaderState_Stage_ITEM_SKIP_CONTENTS:
    brunsli_internal_dec_HeaderState_Stage = 4;
pub const brunsli_internal_dec_HeaderState_Stage_ITEM_READ_VALUE:
    brunsli_internal_dec_HeaderState_Stage = 5;
pub const brunsli_internal_dec_HeaderState_Stage_FINALE: brunsli_internal_dec_HeaderState_Stage = 6;
pub const brunsli_internal_dec_HeaderState_Stage_DONE: brunsli_internal_dec_HeaderState_Stage = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_internal_dec_HeaderState {
    pub stage: usize,
    pub section: brunsli_internal_dec_SectionState,
    pub remaining_skip_length: usize,
    pub varint_values: [u64; 16],
}
impl brunsli_internal_dec_HeaderState {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write((brunsli_internal_dec_HeaderState_Stage_READ_TAG as usize));
        (&raw mut (*this).section).write(<brunsli_internal_dec_SectionState>::default());
        (&raw mut (*this).remaining_skip_length).write(0_usize);
        (&raw mut (*this).varint_values).write(std::array::from_fn::<_, 16, _>(|_| 0_u64));
    }
}
pub type brunsli_internal_dec_FallbackState_Stage = u32;
pub const brunsli_internal_dec_FallbackState_Stage_READ_TAG:
    brunsli_internal_dec_FallbackState_Stage = 0;
pub const brunsli_internal_dec_FallbackState_Stage_ENTER_SECTION:
    brunsli_internal_dec_FallbackState_Stage = 1;
pub const brunsli_internal_dec_FallbackState_Stage_READ_CONTENTS:
    brunsli_internal_dec_FallbackState_Stage = 2;
pub const brunsli_internal_dec_FallbackState_Stage_DONE: brunsli_internal_dec_FallbackState_Stage =
    3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_FallbackState {
    pub stage: usize,
    pub storage: CxxVector<u8>,
}
impl brunsli_internal_dec_FallbackState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_FallbackState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_FallbackState);
        (&raw mut (*this).stage).write((*_a0).stage);
        Constructor::construct(
            (&raw mut (*this).storage),
            ((&mut (*_a0).storage).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage)
            .write((brunsli_internal_dec_FallbackState_Stage_READ_TAG as usize));
        Constructor::construct((&raw mut (*this).storage), ());
    }
}
pub type brunsli_internal_dec_SectionHeaderState_Stage = u32;
pub const brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG:
    brunsli_internal_dec_SectionHeaderState_Stage = 0;
pub const brunsli_internal_dec_SectionHeaderState_Stage_READ_VALUE:
    brunsli_internal_dec_SectionHeaderState_Stage = 1;
pub const brunsli_internal_dec_SectionHeaderState_Stage_ENTER_SECTION:
    brunsli_internal_dec_SectionHeaderState_Stage = 2;
pub const brunsli_internal_dec_SectionHeaderState_Stage_DONE:
    brunsli_internal_dec_SectionHeaderState_Stage = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_internal_dec_SectionHeaderState {
    pub stage: usize,
}
impl brunsli_internal_dec_SectionHeaderState {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_SectionHeaderState {
    fn default() -> Self {
        unsafe {
            brunsli_internal_dec_SectionHeaderState {
                stage: (brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG as usize),
            }
        }
    }
}
pub type brunsli_internal_dec_MetadataDecompressionStage = i32;
pub const brunsli_internal_dec_MetadataDecompressionStage_INITIAL:
    brunsli_internal_dec_MetadataDecompressionStage = 0;
pub const brunsli_internal_dec_MetadataDecompressionStage_READ_LENGTH:
    brunsli_internal_dec_MetadataDecompressionStage = 1;
pub const brunsli_internal_dec_MetadataDecompressionStage_DECOMPRESSING:
    brunsli_internal_dec_MetadataDecompressionStage = 2;
pub const brunsli_internal_dec_MetadataDecompressionStage_DONE:
    brunsli_internal_dec_MetadataDecompressionStage = 3;
pub type brunsli_internal_dec_MetadataState_Stage = u32;
pub const brunsli_internal_dec_MetadataState_Stage_READ_MARKER:
    brunsli_internal_dec_MetadataState_Stage = 0;
pub const brunsli_internal_dec_MetadataState_Stage_READ_TAIL:
    brunsli_internal_dec_MetadataState_Stage = 1;
pub const brunsli_internal_dec_MetadataState_Stage_READ_CODE:
    brunsli_internal_dec_MetadataState_Stage = 2;
pub const brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_HI:
    brunsli_internal_dec_MetadataState_Stage = 3;
pub const brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_LO:
    brunsli_internal_dec_MetadataState_Stage = 4;
pub const brunsli_internal_dec_MetadataState_Stage_READ_MULTIBYTE:
    brunsli_internal_dec_MetadataState_Stage = 5;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct brunsli_internal_dec_MetadataState {
    pub short_marker_count: usize,
    pub marker: u8,
    pub length_hi: u8,
    pub remaining_multibyte_length: usize,
    pub multibyte_sink: *mut CxxVector<u8>,
    pub stage: usize,
    pub brotli: *mut BrotliDecoderState,
    pub metadata_size: usize,
    pub decompressed_size: usize,
    pub result: brunsli_BrunsliStatus,
    pub decompression_stage: brunsli_internal_dec_MetadataDecompressionStage,
}
impl brunsli_internal_dec_MetadataState {
    pub unsafe fn CanFinish(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut brunsli_internal_dec_MetadataState);
        return (((*this).stage)
            == (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize))
            || (((*this).stage) == (brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_MetadataState {
    fn default() -> Self {
        unsafe {
            brunsli_internal_dec_MetadataState {
                short_marker_count: 0_usize,
                marker: 0_u8,
                length_hi: 0_u8,
                remaining_multibyte_length: 0_usize,
                multibyte_sink: std::ptr::null_mut(),
                stage: (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize),
                brotli: std::ptr::null_mut(),
                metadata_size: 0_usize,
                decompressed_size: 0_usize,
                result: brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR,
                decompression_stage: brunsli_internal_dec_MetadataDecompressionStage_INITIAL,
            }
        }
    }
}
pub type brunsli_internal_dec_VarintState_Stage = u32;
pub const brunsli_internal_dec_VarintState_Stage_INIT: brunsli_internal_dec_VarintState_Stage = 0;
pub const brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION:
    brunsli_internal_dec_VarintState_Stage = 1;
pub const brunsli_internal_dec_VarintState_Stage_READ_DATA: brunsli_internal_dec_VarintState_Stage =
    2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct brunsli_internal_dec_VarintState {
    pub stage: brunsli_internal_dec_VarintState_Stage,
    pub value: usize,
    pub i: usize,
}
impl brunsli_internal_dec_VarintState {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_VarintState {
    fn default() -> Self {
        unsafe {
            brunsli_internal_dec_VarintState {
                stage: brunsli_internal_dec_VarintState_Stage_INIT,
                value: 0_usize,
                i: 0_usize,
            }
        }
    }
}
pub type brunsli_internal_dec_JpegInternalsState_Stage = u32;
pub const brunsli_internal_dec_JpegInternalsState_Stage_INIT:
    brunsli_internal_dec_JpegInternalsState_Stage = 0;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_MARKERS:
    brunsli_internal_dec_JpegInternalsState_Stage = 1;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_DRI:
    brunsli_internal_dec_JpegInternalsState_Stage = 2;
pub const brunsli_internal_dec_JpegInternalsState_Stage_DECODE_HUFFMAN_MASK:
    brunsli_internal_dec_JpegInternalsState_Stage = 16;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST:
    brunsli_internal_dec_JpegInternalsState_Stage = 17;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_SIMPLE:
    brunsli_internal_dec_JpegInternalsState_Stage = 18;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_MAX_LEN:
    brunsli_internal_dec_JpegInternalsState_Stage = 19;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_COUNT:
    brunsli_internal_dec_JpegInternalsState_Stage = 20;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_PERMUTATION:
    brunsli_internal_dec_JpegInternalsState_Stage = 21;
pub const brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE:
    brunsli_internal_dec_JpegInternalsState_Stage = 22;
pub const brunsli_internal_dec_JpegInternalsState_Stage_PREPARE_READ_SCANS:
    brunsli_internal_dec_JpegInternalsState_Stage = 32;
pub const brunsli_internal_dec_JpegInternalsState_Stage_DECODE_SCAN_MASK:
    brunsli_internal_dec_JpegInternalsState_Stage = 64;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON:
    brunsli_internal_dec_JpegInternalsState_Stage = 65;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMPONENT:
    brunsli_internal_dec_JpegInternalsState_Stage = 66;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION:
    brunsli_internal_dec_JpegInternalsState_Stage = 67;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_DATA:
    brunsli_internal_dec_JpegInternalsState_Stage = 68;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION:
    brunsli_internal_dec_JpegInternalsState_Stage = 69;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_DATA:
    brunsli_internal_dec_JpegInternalsState_Stage = 70;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT:
    brunsli_internal_dec_JpegInternalsState_Stage = 128;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_QUANT:
    brunsli_internal_dec_JpegInternalsState_Stage = 129;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID_SCHEME:
    brunsli_internal_dec_JpegInternalsState_Stage = 130;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID:
    brunsli_internal_dec_JpegInternalsState_Stage = 131;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS:
    brunsli_internal_dec_JpegInternalsState_Stage = 132;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_PADDING_BITS:
    brunsli_internal_dec_JpegInternalsState_Stage = 133;
pub const brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS:
    brunsli_internal_dec_JpegInternalsState_Stage = 134;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_LENGTH:
    brunsli_internal_dec_JpegInternalsState_Stage = 135;
pub const brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_DATA:
    brunsli_internal_dec_JpegInternalsState_Stage = 136;
pub const brunsli_internal_dec_JpegInternalsState_Stage_DONE:
    brunsli_internal_dec_JpegInternalsState_Stage = 137;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_JpegInternalsState {
    pub stage: brunsli_internal_dec_JpegInternalsState_Stage,
    pub have_dri: bool,
    pub num_scans: usize,
    pub dht_count: usize,
    pub br: brunsli_BrunsliBitReader,
    pub is_known_last_huffman_code: usize,
    pub terminal_huffman_code_count: usize,
    pub is_dc_table: bool,
    pub total_count: usize,
    pub space: usize,
    pub max_len: usize,
    pub max_count: usize,
    pub i: usize,
    pub p: brunsli_PermutationCoder,
    pub varint: brunsli_internal_dec_VarintState,
    pub j: usize,
    pub last_block_idx: i32,
    pub last_num: i32,
    pub num_padding_bits: usize,
    pub intermarker_length: usize,
}
impl brunsli_internal_dec_JpegInternalsState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_JpegInternalsState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_JpegInternalsState);
        (&raw mut (*this).stage).write((*_a0).stage);
        (&raw mut (*this).have_dri).write((*_a0).have_dri);
        (&raw mut (*this).num_scans).write((*_a0).num_scans);
        (&raw mut (*this).dht_count).write((*_a0).dht_count);
        (&raw mut (*this).br).write((*_a0).br);
        (&raw mut (*this).is_known_last_huffman_code).write((*_a0).is_known_last_huffman_code);
        (&raw mut (*this).terminal_huffman_code_count).write((*_a0).terminal_huffman_code_count);
        (&raw mut (*this).is_dc_table).write((*_a0).is_dc_table);
        (&raw mut (*this).total_count).write((*_a0).total_count);
        (&raw mut (*this).space).write((*_a0).space);
        (&raw mut (*this).max_len).write((*_a0).max_len);
        (&raw mut (*this).max_count).write((*_a0).max_count);
        (&raw mut (*this).i).write((*_a0).i);
        brunsli_PermutationCoder::constructor_4(&raw mut (*this).p, RvalueRef::bind(&mut (*_a0).p));
        (&raw mut (*this).varint).write((*_a0).varint);
        (&raw mut (*this).j).write((*_a0).j);
        (&raw mut (*this).last_block_idx).write((*_a0).last_block_idx);
        (&raw mut (*this).last_num).write((*_a0).last_num);
        (&raw mut (*this).num_padding_bits).write((*_a0).num_padding_bits);
        (&raw mut (*this).intermarker_length).write((*_a0).intermarker_length);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_JpegInternalsState_Stage_INIT);
        (&raw mut (*this).have_dri).write(false);
        (&raw mut (*this).num_scans).write(0_usize);
        (&raw mut (*this).dht_count).write(0_usize);
        (&raw mut (*this).br).write(<brunsli_BrunsliBitReader>::default());
        (&raw mut (*this).is_known_last_huffman_code).write(0_usize);
        (&raw mut (*this).terminal_huffman_code_count).write(0_usize);
        (&raw mut (*this).is_dc_table).write(false);
        (&raw mut (*this).total_count).write(0_usize);
        (&raw mut (*this).space).write(0_usize);
        (&raw mut (*this).max_len).write(0_usize);
        (&raw mut (*this).max_count).write(0_usize);
        (&raw mut (*this).i).write(0_usize);
        brunsli_PermutationCoder::constructor_1(&raw mut (*this).p);
        (&raw mut (*this).varint).write(<brunsli_internal_dec_VarintState>::default());
        (&raw mut (*this).j).write(0_usize);
        (&raw mut (*this).last_block_idx).write(0_i32);
        (&raw mut (*this).last_num).write(0_i32);
        (&raw mut (*this).num_padding_bits).write(0_usize);
        (&raw mut (*this).intermarker_length).write(0_usize);
    }
}
pub type brunsli_internal_dec_QuantDataState_Stage = u32;
pub const brunsli_internal_dec_QuantDataState_Stage_INIT:
    brunsli_internal_dec_QuantDataState_Stage = 0;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_NUM_QUANT:
    brunsli_internal_dec_QuantDataState_Stage = 1;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_STOCK:
    brunsli_internal_dec_QuantDataState_Stage = 2;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_Q_FACTOR:
    brunsli_internal_dec_QuantDataState_Stage = 3;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO:
    brunsli_internal_dec_QuantDataState_Stage = 4;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_SIGN:
    brunsli_internal_dec_QuantDataState_Stage = 5;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_DIFF:
    brunsli_internal_dec_QuantDataState_Stage = 6;
pub const brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF:
    brunsli_internal_dec_QuantDataState_Stage = 7;
pub const brunsli_internal_dec_QuantDataState_Stage_UPDATE:
    brunsli_internal_dec_QuantDataState_Stage = 8;
pub const brunsli_internal_dec_QuantDataState_Stage_READ_QUANT_IDX:
    brunsli_internal_dec_QuantDataState_Stage = 9;
pub const brunsli_internal_dec_QuantDataState_Stage_FINISH:
    brunsli_internal_dec_QuantDataState_Stage = 10;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_QuantDataState {
    pub stage: brunsli_internal_dec_QuantDataState_Stage,
    pub br: brunsli_BrunsliBitReader,
    pub i: usize,
    pub j: usize,
    pub data_precision: u8,
    pub vs: brunsli_internal_dec_VarintState,
    pub delta: i32,
    pub sign: i32,
    pub predictor: CxxVector<u8>,
}
impl brunsli_internal_dec_QuantDataState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_QuantDataState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_QuantDataState);
        (&raw mut (*this).stage).write((*_a0).stage);
        (&raw mut (*this).br).write((*_a0).br);
        (&raw mut (*this).i).write((*_a0).i);
        (&raw mut (*this).j).write((*_a0).j);
        (&raw mut (*this).data_precision).write((*_a0).data_precision);
        (&raw mut (*this).vs).write((*_a0).vs);
        (&raw mut (*this).delta).write((*_a0).delta);
        (&raw mut (*this).sign).write((*_a0).sign);
        Constructor::construct(
            (&raw mut (*this).predictor),
            ((&mut (*_a0).predictor).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_QuantDataState_Stage_INIT);
        (&raw mut (*this).br).write(<brunsli_BrunsliBitReader>::default());
        (&raw mut (*this).i).write(0_usize);
        (&raw mut (*this).j).write(0_usize);
        (&raw mut (*this).data_precision).write(0_u8);
        (&raw mut (*this).vs).write(<brunsli_internal_dec_VarintState>::default());
        (&raw mut (*this).delta).write(0_i32);
        (&raw mut (*this).sign).write(0_i32);
        Constructor::construct((&raw mut (*this).predictor), ());
    }
}
pub type brunsli_internal_dec_HistogramDataState_Stage = u32;
pub const brunsli_internal_dec_HistogramDataState_Stage_INIT:
    brunsli_internal_dec_HistogramDataState_Stage = 0;
pub const brunsli_internal_dec_HistogramDataState_Stage_READ_SCHEME:
    brunsli_internal_dec_HistogramDataState_Stage = 1;
pub const brunsli_internal_dec_HistogramDataState_Stage_READ_NUM_HISTOGRAMS:
    brunsli_internal_dec_HistogramDataState_Stage = 2;
pub const brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP_CODE:
    brunsli_internal_dec_HistogramDataState_Stage = 3;
pub const brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP:
    brunsli_internal_dec_HistogramDataState_Stage = 4;
pub const brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS:
    brunsli_internal_dec_HistogramDataState_Stage = 5;
pub const brunsli_internal_dec_HistogramDataState_Stage_SKIP_CONTENT:
    brunsli_internal_dec_HistogramDataState_Stage = 6;
pub const brunsli_internal_dec_HistogramDataState_Stage_DONE:
    brunsli_internal_dec_HistogramDataState_Stage = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_HistogramDataState {
    pub stage: brunsli_internal_dec_HistogramDataState_Stage,
    pub br: brunsli_BrunsliBitReader,
    pub max_run_length_prefix: usize,
    pub entropy: Option<Box<brunsli_HuffmanDecodingData>>,
    pub i: usize,
    pub counts: CxxVector<u32>,
    pub arena: brunsli_Arena_brunsli_HuffmanCode_,
}
impl brunsli_internal_dec_HistogramDataState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_HistogramDataState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_HistogramDataState);
        (&raw mut (*this).stage).write((*_a0).stage);
        (&raw mut (*this).br).write((*_a0).br);
        (&raw mut (*this).max_run_length_prefix).write((*_a0).max_run_length_prefix);
        (&raw mut (*this).entropy).write(((*_a0).entropy).take());
        (&raw mut (*this).i).write((*_a0).i);
        Constructor::construct(
            (&raw mut (*this).counts),
            ((&mut (*_a0).counts).bind_rvalue(),),
        );
        brunsli_Arena_brunsli_HuffmanCode_::constructor_3(
            &raw mut (*this).arena,
            RvalueRef::bind(&mut (*_a0).arena),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_HistogramDataState_Stage_INIT);
        (&raw mut (*this).br).write(<brunsli_BrunsliBitReader>::default());
        (&raw mut (*this).max_run_length_prefix).write(0_usize);
        (&raw mut (*this).entropy).write(None);
        (&raw mut (*this).i).write(0_usize);
        Constructor::construct((&raw mut (*this).counts), ());
        brunsli_Arena_brunsli_HuffmanCode_::constructor_1(&raw mut (*this).arena);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct brunsli_internal_dec_Buffer {
    pub data_len: usize,
    pub borrowed_len: usize,
    pub data: CxxVector<u8>,
    pub external_data: *const u8,
    pub external_pos: usize,
    pub external_len: usize,
}
impl brunsli_internal_dec_Buffer {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<brunsli_internal_dec_Buffer>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_Buffer);
        (&raw mut (*this).data_len).write((*_a0).data_len);
        (&raw mut (*this).borrowed_len).write((*_a0).borrowed_len);
        Constructor::construct((&raw mut (*this).data), ((&mut (*_a0).data).bind_rvalue(),));
        (&raw mut (*this).external_data).write((*_a0).external_data);
        (&raw mut (*this).external_pos).write((*_a0).external_pos);
        (&raw mut (*this).external_len).write((*_a0).external_len);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_len).write(0_usize);
        (&raw mut (*this).borrowed_len).write(0_usize);
        Constructor::construct((&raw mut (*this).data), ());
        (&raw mut (*this).external_data).write(std::ptr::null());
        (&raw mut (*this).external_pos).write(0_usize);
        (&raw mut (*this).external_len).write(0_usize);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct brunsli_internal_dec_InternalState {
    pub ac_dc: brunsli_internal_dec_AcDcState,
    pub section: brunsli_internal_dec_SectionState,
    pub header: brunsli_internal_dec_HeaderState,
    pub fallback: brunsli_internal_dec_FallbackState,
    pub section_header: brunsli_internal_dec_SectionHeaderState,
    pub metadata: brunsli_internal_dec_MetadataState,
    pub internals: brunsli_internal_dec_JpegInternalsState,
    pub quant: brunsli_internal_dec_QuantDataState,
    pub histogram: brunsli_internal_dec_HistogramDataState,
    pub context_map_: CxxVector<u8>,
    pub entropy_codes_: CxxVector<brunsli_ANSDecodingData>,
    pub block_state_: CxxVector<CxxVector<u8>>,
    pub is_meta_warm: bool,
    pub shallow_histograms: bool,
    pub num_contexts: usize,
    pub num_histograms: usize,
    pub subdecoders_initialized: bool,
    pub ans_decoder: brunsli_ANSDecoder,
    pub bit_reader: brunsli_BitSource,
    pub arith_decoder: brunsli_BinaryArithmeticDecoder,
    pub result: brunsli_BrunsliStatus,
    pub last_stage: brunsli_internal_dec_Stage,
    pub buffer: brunsli_internal_dec_Buffer,
    pub serialization: brunsli_internal_dec_SerializationState,
}
impl brunsli_internal_dec_InternalState {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<brunsli_internal_dec_InternalState>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_InternalState);
        brunsli_internal_dec_AcDcState::constructor_3(
            &raw mut (*this).ac_dc,
            RvalueRef::bind(&mut (*_a0).ac_dc),
        );
        (&raw mut (*this).section).write((*_a0).section);
        (&raw mut (*this).header).write((*_a0).header.clone());
        brunsli_internal_dec_FallbackState::constructor_3(
            &raw mut (*this).fallback,
            RvalueRef::bind(&mut (*_a0).fallback),
        );
        (&raw mut (*this).section_header).write((*_a0).section_header);
        (&raw mut (*this).metadata).write((*_a0).metadata.clone());
        brunsli_internal_dec_JpegInternalsState::constructor_3(
            &raw mut (*this).internals,
            RvalueRef::bind(&mut (*_a0).internals),
        );
        brunsli_internal_dec_QuantDataState::constructor_3(
            &raw mut (*this).quant,
            RvalueRef::bind(&mut (*_a0).quant),
        );
        brunsli_internal_dec_HistogramDataState::constructor_3(
            &raw mut (*this).histogram,
            RvalueRef::bind(&mut (*_a0).histogram),
        );
        Constructor::construct(
            (&raw mut (*this).context_map_),
            ((&mut (*_a0).context_map_).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).entropy_codes_),
            ((&mut (*_a0).entropy_codes_).bind_rvalue(),),
        );
        Constructor::construct(
            (&raw mut (*this).block_state_),
            ((&mut (*_a0).block_state_).bind_rvalue(),),
        );
        (&raw mut (*this).is_meta_warm).write((*_a0).is_meta_warm);
        (&raw mut (*this).shallow_histograms).write((*_a0).shallow_histograms);
        (&raw mut (*this).num_contexts).write((*_a0).num_contexts);
        (&raw mut (*this).num_histograms).write((*_a0).num_histograms);
        (&raw mut (*this).subdecoders_initialized).write((*_a0).subdecoders_initialized);
        (&raw mut (*this).ans_decoder).write((*_a0).ans_decoder);
        (&raw mut (*this).bit_reader).write((*_a0).bit_reader);
        (&raw mut (*this).arith_decoder).write((*_a0).arith_decoder);
        (&raw mut (*this).result).write((*_a0).result);
        (&raw mut (*this).last_stage).write((*_a0).last_stage);
        brunsli_internal_dec_Buffer::constructor_3(
            &raw mut (*this).buffer,
            RvalueRef::bind(&mut (*_a0).buffer),
        );
        brunsli_internal_dec_SerializationState::constructor_3(
            &raw mut (*this).serialization,
            RvalueRef::bind(&mut (*_a0).serialization),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        brunsli_internal_dec_AcDcState::constructor_1(&raw mut (*this).ac_dc);
        (&raw mut (*this).section).write(<brunsli_internal_dec_SectionState>::default());
        brunsli_internal_dec_HeaderState::constructor_1(&raw mut (*this).header);
        brunsli_internal_dec_FallbackState::constructor_1(&raw mut (*this).fallback);
        (&raw mut (*this).section_header)
            .write(<brunsli_internal_dec_SectionHeaderState>::default());
        (&raw mut (*this).metadata).write(<brunsli_internal_dec_MetadataState>::default());
        brunsli_internal_dec_JpegInternalsState::constructor_1(&raw mut (*this).internals);
        brunsli_internal_dec_QuantDataState::constructor_1(&raw mut (*this).quant);
        brunsli_internal_dec_HistogramDataState::constructor_1(&raw mut (*this).histogram);
        Constructor::construct((&raw mut (*this).context_map_), ());
        Constructor::construct((&raw mut (*this).entropy_codes_), ());
        Constructor::construct((&raw mut (*this).block_state_), ());
        (&raw mut (*this).is_meta_warm).write(false);
        (&raw mut (*this).shallow_histograms).write(false);
        (&raw mut (*this).num_contexts).write(0_usize);
        (&raw mut (*this).num_histograms).write(0_usize);
        (&raw mut (*this).subdecoders_initialized).write(false);
        (&raw mut (*this).ans_decoder).write(<brunsli_ANSDecoder>::default());
        (&raw mut (*this).bit_reader).write(<brunsli_BitSource>::default());
        (&raw mut (*this).arith_decoder).write(<brunsli_BinaryArithmeticDecoder>::default());
        (&raw mut (*this).result).write(brunsli_BrunsliStatus_BRUNSLI_OK);
        (&raw mut (*this).last_stage).write(brunsli_internal_dec_Stage_ERROR);
        brunsli_internal_dec_Buffer::constructor_1(&raw mut (*this).buffer);
        brunsli_internal_dec_SerializationState::constructor_1(&raw mut (*this).serialization);
    }
}
pub static mut kNumDirectCodes_135: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut kCoeffAlphabetSize_136: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_135)) + (10))
    });
pub static mut kKnownSectionTags_137: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe {
        ((((((((((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureTag_30))
                as i32))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderTag_31))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMetaDataTag_32))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliQuantDataTag_34))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliOriginalJpgTag_38))
                    as i32)))
    });
pub static mut kKnownHeaderVarintTags_138: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe {
        (((((1_u32)
            << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderWidthTag_39))
                as i32))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderHeightTag_40))
                    as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut kBrunsliHeaderVersionCompTag_41,
                )) as i32)))
            | ((1_u32)
                << ((*std::cell::LazyCell::force_mut(
                    &mut *&raw mut kBrunsliHeaderSubsamplingTag_42,
                )) as i32)))
    });
pub unsafe fn IsBrunsli_139(mut data: *const u8, len: usize) -> bool {
    if ((len) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kSignatureLen_141))) {
        return false;
    }
    return (({
        let sa = core::slice::from_raw_parts(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kSignature_140)).as_ptr()
                as *const ::libc::c_void) as *const u8,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kSignatureLen_141)),
        );
        let sb = core::slice::from_raw_parts(
            (data as *const ::libc::c_void) as *const u8,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kSignatureLen_141)),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) == (0));
}
pub unsafe fn DivCeil_142(mut a: i32, mut b: i32) -> i32 {
    return ((((a) + (b)) - (1)) / (b));
}
pub unsafe fn DecodeVarLenUint8_143(mut br: *mut brunsli_BrunsliBitReader) -> u32 {
    if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
        let mut nbits: u32 = BrunsliBitReaderRead_126(br, 3_u32);
        if ((nbits) == (0_u32)) {
            return 1_u32;
        } else {
            return (BrunsliBitReaderRead_126(br, nbits)).wrapping_add(((1_u32) << (nbits)));
        }
    }
    return 0_u32;
}
pub unsafe fn DecodeVarint_144(
    mut s: *mut brunsli_internal_dec_VarintState,
    mut br: *mut brunsli_BrunsliBitReader,
    mut max_bits: usize,
) -> bool {
    if (((*s).stage as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        (*s).value = 0_usize;
        (*s).i = 0_usize;
        (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
    }
    'loop_: while true {
        'switch: {
            match { ((*s).stage as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if (((*s).i) >= (max_bits)) {
                        (*s).stage = brunsli_internal_dec_VarintState_Stage_INIT;
                        return true;
                    }
                    if ((((*s).i).wrapping_add(1_usize)) != (max_bits)) {
                        if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                            return false;
                        }
                        if !(BrunsliBitReaderRead_126(br, 1_u32) != 0) {
                            (*s).stage = brunsli_internal_dec_VarintState_Stage_INIT;
                            return true;
                        }
                    }
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_DATA;
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                        return false;
                    }
                    let mut next_bit: usize = (BrunsliBitReaderRead_126(br, 1_u32) as usize);
                    (*s).value |= ((next_bit) << ((*s).i));
                    (*s).i.prefix_inc();
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
                    continue 'loop_;
                }
                _ => {
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            132,
                            c"DecodeVarint".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn DecodeLimitedVarint_145(
    mut s: *mut brunsli_internal_dec_VarintState,
    mut br: *mut brunsli_BrunsliBitReader,
    mut max_symbols: usize,
) -> bool {
    if (((*s).stage as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        (*s).value = 0_usize;
        (*s).i = 0_usize;
        (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
    }
    'loop_: while true {
        'switch: {
            match { ((*s).stage as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if (((*s).i) < (max_symbols)) {
                        if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                            return false;
                        }
                        if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
                            (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_DATA;
                            continue 'loop_;
                        }
                    }
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_INIT;
                    return true;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !(BrunsliBitReaderCanRead_134(br, (2_u64 as usize))) {
                        return false;
                    }
                    let mut next_bits: usize =
                        (BrunsliBitReaderRead_126(br, (2_u64 as u32)) as usize);
                    (*s).value |= ((next_bits) << (((*s).i as u64).wrapping_mul((2_u64 as u64))));
                    (*s).i.prefix_inc();
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
                    continue 'loop_;
                }
                _ => {
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            169,
                            c"DecodeLimitedVarint".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn DecodeLimitedVarint_146(
    mut s: *mut brunsli_internal_dec_VarintState,
    mut br: *mut brunsli_BrunsliBitReader,
    mut max_symbols: usize,
) -> bool {
    if (((*s).stage as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        (*s).value = 0_usize;
        (*s).i = 0_usize;
        (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
    }
    'loop_: while true {
        'switch: {
            match { ((*s).stage as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if (((*s).i) < (max_symbols)) {
                        if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                            return false;
                        }
                        if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
                            (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_DATA;
                            continue 'loop_;
                        }
                    }
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_INIT;
                    return true;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !(BrunsliBitReaderCanRead_134(br, (8_u64 as usize))) {
                        return false;
                    }
                    let mut next_bits: usize =
                        (BrunsliBitReaderRead_126(br, (8_u64 as u32)) as usize);
                    (*s).value |= ((next_bits) << (((*s).i as u64).wrapping_mul((8_u64 as u64))));
                    (*s).i.prefix_inc();
                    (*s).stage = brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION;
                    continue 'loop_;
                }
                _ => {
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            169,
                            c"DecodeLimitedVarint".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn GenerateApp0Marker_147(__return: *mut CxxVector<u8>, mut app0_status: u8) {
    object!(app0_marker, (CxxVector<u8>), |app0_marker| {
        temporary!(__tmp_4: *const u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: *const u8 = ZeroInitialization::zero_init());
        {
            Constructor::construct((app0_marker), ());
            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((app0_marker).bind_lvalue());
            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                (app0_marker).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_4 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe0_62)).as_ptr()
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_5 = (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe0_62))
                        .as_ptr()
                        .offset((17) as isize)
                ))
                .bind_parameter_object(),
            );
        }
    });
    (*CxxVector::element((&mut app0_marker).bind_lvalue(), (9_usize))) =
        (if (((app0_status as u32) & (1_u32)) != 0) {
            2
        } else {
            1
        } as u8);
    app0_status = ((app0_status as i32) >> 1_u32) as u8;
    (*CxxVector::element((&mut app0_marker).bind_lvalue(), (10_usize))) =
        (((app0_status as u32) & (3_u32)) as u8);
    app0_status = ((app0_status as i32) >> 2_u32) as u8;
    let mut x_dens: u16 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kApp0Densities_46))[(app0_status) as usize];
    (*CxxVector::element((&mut app0_marker).bind_lvalue(), (11_usize))) = match (
        { (((x_dens as i32) >> (8_u32)) as u8) },
        &mut (*CxxVector::element((&mut app0_marker).bind_lvalue(), (13_usize))),
    ) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7) = __tmp_6;
            (*__tmp_7)
        }
    };
    (*CxxVector::element((&mut app0_marker).bind_lvalue(), (12_usize))) = match (
        { (((x_dens as u32) & (255_u32)) as u8) },
        &mut (*CxxVector::element((&mut app0_marker).bind_lvalue(), (14_usize))),
    ) {
        (__tmp_8, __tmp_9) => {
            (*__tmp_9) = __tmp_8;
            (*__tmp_9)
        }
    };
    Constructor::construct((__return), ((&mut app0_marker).bind_rvalue(),));
    return;
}
pub unsafe fn GenerateAppMarker_148(__return: *mut CxxVector<u8>, mut marker: u8, mut code: u8) {
    object!(s, (CxxVector<u8>), |s| Constructor::construct((s), ()));
    if ((marker as i32) == (128)) {
        {
            temporary!(__tmp_11: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_12: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_10: CxxVector<u8> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (&mut s).bind_lvalue(),
                (temporary!(__tmp_10, {
                    Constructor::construct((&raw mut __tmp_10), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __tmp_10).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __tmp_10).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(
                            __tmp_11 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe2_63))
                                    .as_ptr()
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_12 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xe2_63))
                                    .as_ptr()
                                    .offset((3161) as isize)
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_ptr()
        };
        (*CxxVector::element((&mut s).bind_lvalue(), (84_usize))) = code;
    } else if ((marker as i32) == (129)) {
        {
            temporary!(__tmp_14: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_15: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_13: CxxVector<u8> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (&mut s).bind_lvalue(),
                (temporary!(__tmp_13, {
                    Constructor::construct((&raw mut __tmp_13), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __tmp_13).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __tmp_13).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(
                            __tmp_14 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xec_64))
                                    .as_ptr()
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_15 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xec_64))
                                    .as_ptr()
                                    .offset((18) as isize)
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_ptr()
        };
        (*CxxVector::element((&mut s).bind_lvalue(), (15_usize))) = code;
    } else {
        if !((marker as i32) == (130)) {
            BrunsliDumpAndAbort_79(
                c"brunsli_decode.cc".as_ptr(),
                197,
                c"GenerateAppMarker".as_ptr(),
            );
            'loop_: while true {}
        };
        {
            temporary!(__tmp_17: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_18: *const u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_16: CxxVector<u8> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (&mut s).bind_lvalue(),
                (temporary!(__tmp_16, {
                    Constructor::construct((&raw mut __tmp_16), ());
                    let mut __pos =
                        CxxVector::<u8, CxxAllocator<u8>>::end((&raw mut __tmp_16).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (&raw mut __tmp_16).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(
                            __tmp_17 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xee_65))
                                    .as_ptr()
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_18 =
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut AppData_0xee_65))
                                    .as_ptr()
                                    .offset((15) as isize)
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_ptr()
        };
        (*CxxVector::element((&mut s).bind_lvalue(), (10_usize))) = code;
    }
    Constructor::construct((__return), ((&mut s).bind_rvalue(),));
    return;
}
pub unsafe fn ProcessMetaData_149(
    mut data: *const u8,
    mut len: usize,
    mut state: *mut brunsli_internal_dec_MetadataState,
    mut jpg: *mut brunsli_JPEGData,
) -> bool {
    let mut pos: usize = 0_usize;
    'loop_: while ((pos) < (len)) {
        'switch: {
            match { (*state).stage } {
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize) => {
                    (*state).marker = (*data.offset((pos.postfix_inc()) as isize));
                    if (((*state).marker as i32) == (217)) {
                        {
                            temporary!(__tmp_19: CxxVector<u8> = ZeroInitialization::zero_init());
                            MoveAssignable::move_assign(
                                (&mut (*jpg).tail_data).bind_lvalue(),
                                (temporary!(
                                    __tmp_19,
                                    Constructor::construct((&raw mut __tmp_19), ())
                                ))
                                .bind_rvalue(),
                            )
                            .as_ptr()
                        };
                        (*state).stage =
                            (brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize);
                        continue 'loop_;
                    } else if (((*state).marker as i32) < (64)) {
                        (*state).short_marker_count.postfix_inc();
                        if (((*state).short_marker_count)
                            > ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliShortMarkerLimit_23,
                            )) as usize))
                        {
                            return false;
                        }
                        {
                            temporary!(__tmp_20: CxxVector<u8> = ZeroInitialization::zero_init());
                            CxxVector::push_back_rvalue(
                                (&mut (*jpg).app_data).bind_lvalue(),
                                (temporary!(
                                    __tmp_20,
                                    GenerateApp0Marker_147(&raw mut __tmp_20, (*state).marker,)
                                ))
                                .bind_rvalue(),
                            )
                        };
                        continue 'loop_;
                    } else if (((*state).marker as i32) >= (128))
                        && (((*state).marker as i32) <= (130))
                    {
                        (*state).short_marker_count.postfix_inc();
                        if (((*state).short_marker_count)
                            > ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliShortMarkerLimit_23,
                            )) as usize))
                        {
                            return false;
                        }
                        (*state).stage =
                            (brunsli_internal_dec_MetadataState_Stage_READ_CODE as usize);
                        continue 'loop_;
                    }
                    if (((*state).marker as i32) != (254))
                        && ((((*state).marker as i32) >> (4_u32)) != (14))
                    {
                        return false;
                    }
                    (*state).stage =
                        (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_HI as usize);
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize) => {
                    ({
                        let _begin: *const u8 = data.offset((pos) as isize);
                        let _end: *const u8 = data.offset((len) as isize);
                        Append_71((&mut (*jpg).tail_data as *mut CxxVector<u8>), _begin, _end)
                    });
                    pos = len;
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_CODE as usize) => {
                    let code: u8 = (*data.offset((pos.postfix_inc()) as isize));
                    {
                        temporary!(__tmp_21: CxxVector<u8> = ZeroInitialization::zero_init());
                        CxxVector::push_back_rvalue(
                            (&mut (*jpg).app_data).bind_lvalue(),
                            (temporary!(
                                __tmp_21,
                                GenerateAppMarker_148(&raw mut __tmp_21, (*state).marker, code,)
                            ))
                            .bind_rvalue(),
                        )
                    };
                    (*state).stage =
                        (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_HI as usize) =>
                {
                    (*state).length_hi = (*data.offset((pos.postfix_inc()) as isize));
                    (*state).stage =
                        (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_LO as usize);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_LO as usize) =>
                {
                    let lo: u8 = (*data.offset((pos.postfix_inc()) as isize));
                    let mut marker_len: usize =
                        (((((*state).length_hi as i32) << (8_u32)) + (lo as i32)) as usize);
                    if ((marker_len) < (2_usize)) {
                        return false;
                    }
                    (*state).remaining_multibyte_length = (marker_len).wrapping_sub(2_usize);
                    let mut head: [u8; 3] = [(*state).marker, (*state).length_hi, lo];
                    let mut dest: *mut CxxVector<CxxVector<u8>> =
                        if (((*state).marker as i32) == (254)) {
                            (&mut (*jpg).com_data as *mut CxxVector<CxxVector<u8>>)
                        } else {
                            (&mut (*jpg).app_data as *mut CxxVector<CxxVector<u8>>)
                        };
                    let mut delta: usize = if (((*state).marker as i32) == (254)) {
                        0_usize
                    } else {
                        (*state).short_marker_count
                    };
                    if (((CxxVector::size(((dest).cast_const()).bind_lvalue_const()) as u64)
                        .wrapping_sub((delta as u64)))
                        >= ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliMultibyteMarkerLimit_24,
                        )) as u64))
                    {
                        return false;
                    }
                    {
                        temporary!(__tmp_22: *mut u8 = ZeroInitialization::zero_init());
                        CxxVector::emplace_back(
                            (dest).bind_lvalue(),
                            (
                                (&mut head as *mut [u8; 3]),
                                <RvalueRef<*mut u8>>::bind(temporary!(
                                    __tmp_22 = head.as_mut_ptr().offset((3) as isize)
                                )),
                            ),
                        );
                    };
                    (*state).multibyte_sink = (&mut *CxxVector::back((dest).bind_lvalue()));
                    (*state).stage = (if (((*state).remaining_multibyte_length) > (0_usize)) {
                        brunsli_internal_dec_MetadataState_Stage_READ_MULTIBYTE
                    } else {
                        brunsli_internal_dec_MetadataState_Stage_READ_MARKER
                    } as usize);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_MULTIBYTE as usize) =>
                {
                    let mut chunk_size: usize = (({
                        temporary!(__tmp_23: u64 = ZeroInitialization::zero_init());
                        temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
                        {
                            temporary!(__tmp_23 = ((*state).remaining_multibyte_length as u64));
                            temporary!(__tmp_24 = ((len).wrapping_sub(pos) as u64));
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
                    }) as usize);
                    Append_72(
                        (*state).multibyte_sink,
                        data.offset((pos) as isize),
                        chunk_size,
                    );
                    (*state).remaining_multibyte_length =
                        ((*state).remaining_multibyte_length).wrapping_sub(chunk_size);
                    pos = (pos).wrapping_add(chunk_size);
                    if (((*state).remaining_multibyte_length) == (0_usize)) {
                        (*state).stage =
                            (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize);
                    }
                    continue 'loop_;
                }
                _ => {
                    return false;
                }
            }
        };
    }
    return true;
}
pub unsafe fn DecodeHuffmanCode_150(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let js: *mut brunsli_internal_dec_JpegInternalsState = &mut (*s).internals;
    let mut br: *mut brunsli_BrunsliBitReader = (&mut (*js).br as *mut brunsli_BrunsliBitReader);
    'loop_: while true {
        'switch: {
            match { ((*js).stage as i32) } {
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST as i32) =>
                {
                    if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    (*js).is_known_last_huffman_code =
                        (BrunsliBitReaderRead_126(br, 1_u32) as usize);
                    CxxVector::emplace_back((&mut (*jpg).huffman_code).bind_lvalue(), {
                        let mut __v: brunsli_JPEGHuffmanCode = ZeroInitialization::zero_init();
                        brunsli_JPEGHuffmanCode::constructor_1(&raw mut __v);
                        __v
                    });
                    (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_SIMPLE;
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_SIMPLE
                        as i32) =>
                {
                    if !(BrunsliBitReaderCanRead_134(
                        br,
                        (((5) + (!((*js).is_known_last_huffman_code != 0) as i32)) as usize),
                    )) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    let mut huff: *mut brunsli_JPEGHuffmanCode =
                        (&mut *CxxVector::back((&mut (*jpg).huffman_code).bind_lvalue()));
                    (*huff).slot_id = (BrunsliBitReaderRead_126(br, 2_u32) as i32);
                    (*js).is_dc_table = ((BrunsliBitReaderRead_126(br, 1_u32)) == (0_u32));
                    (*huff).slot_id += if (*js).is_dc_table { 0 } else { 16 };
                    (*huff).is_last = ((*js).is_known_last_huffman_code != 0)
                        || (BrunsliBitReaderRead_126(br, 1_u32) != 0);
                    (&mut (*huff)).counts[(0_usize)] = 0;
                    let mut found_match: i32 = (BrunsliBitReaderRead_126(br, 1_u32) as i32);
                    if (found_match != 0) {
                        if (*js).is_dc_table {
                            let mut huff_table_idx: i32 =
                                (BrunsliBitReaderRead_126(br, 1_u32) as i32);
                            {
                                let mut __tmp_25 = {
                                    ((&mut (&mut (*huff)).counts[(1_usize)] as *mut i32)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_26 = {
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kStockDCHuffmanCodeCounts_54,
                                    ))[(huff_table_idx) as usize]
                                        .as_ptr()
                                        as *const ::libc::c_void)
                                };
                                if (::std::mem::size_of::<[i32; 16]>()) != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        (__tmp_26),
                                        (__tmp_25),
                                        (::std::mem::size_of::<[i32; 16]>()),
                                    )
                                }
                                (__tmp_25)
                            };
                            {
                                let mut __tmp_27 = {
                                    ((&mut (&mut (*huff)).values[(0_usize)] as *mut i32)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_28 = {
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kStockDCHuffmanCodeValues_55,
                                    ))[(huff_table_idx) as usize]
                                        .as_ptr()
                                        as *const ::libc::c_void)
                                };
                                if (::std::mem::size_of::<[i32; 13]>()) != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        (__tmp_28),
                                        (__tmp_27),
                                        (::std::mem::size_of::<[i32; 13]>()),
                                    )
                                }
                                (__tmp_27)
                            };
                        } else {
                            let mut huff_table_idx: i32 =
                                (BrunsliBitReaderRead_126(br, 1_u32) as i32);
                            {
                                let mut __tmp_29 = {
                                    ((&mut (&mut (*huff)).counts[(1_usize)] as *mut i32)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_30 = {
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kStockACHuffmanCodeCounts_57,
                                    ))[(huff_table_idx) as usize]
                                        .as_ptr()
                                        as *const ::libc::c_void)
                                };
                                if (::std::mem::size_of::<[i32; 16]>()) != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        (__tmp_30),
                                        (__tmp_29),
                                        (::std::mem::size_of::<[i32; 16]>()),
                                    )
                                }
                                (__tmp_29)
                            };
                            {
                                let mut __tmp_31 = {
                                    ((&mut (&mut (*huff)).values[(0_usize)] as *mut i32)
                                        as *mut ::libc::c_void)
                                };
                                let mut __tmp_32 = {
                                    ((*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kStockACHuffmanCodeValues_59,
                                    ))[(huff_table_idx) as usize]
                                        .as_ptr()
                                        as *const ::libc::c_void)
                                };
                                if (::std::mem::size_of::<[i32; 163]>()) != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        (__tmp_32),
                                        (__tmp_31),
                                        (::std::mem::size_of::<[i32; 163]>()),
                                    )
                                }
                                (__tmp_31)
                            };
                        }
                        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE;
                    } else {
                        {
                            temporary!(__tmp_34: *const u8 = ZeroInitialization::zero_init());
                            temporary!(__tmp_35: *const u8 = ZeroInitialization::zero_init());
                            temporary!(__tmp_36: *const u8 = ZeroInitialization::zero_init());
                            temporary!(__tmp_37: *const u8 = ZeroInitialization::zero_init());
                            temporary!(__tmp_33: CxxVector<u8> = ZeroInitialization::zero_init());
                            ({
                                temporary!(
                                    __tmp_33,
                                    if (*js).is_dc_table {
                                        {
                                            Constructor::construct((&raw mut __tmp_33), ());
                                            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                                                (&raw mut __tmp_33).bind_lvalue(),
                                            );
                                            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                                                (&raw mut __tmp_33).bind_lvalue(),
                                                ParameterObject::bind(&raw mut __pos),
                                                (temporary!(
                                                    __tmp_34 = (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDefaultDCValues_60
                                                    ))
                                                    .as_ptr()
                                                ))
                                                .bind_parameter_object(),
                                                (temporary!(
                                                    __tmp_35 = (*std::cell::LazyCell::force_mut(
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
                                            Constructor::construct((&raw mut __tmp_33), ());
                                            let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end(
                                                (&raw mut __tmp_33).bind_lvalue(),
                                            );
                                            CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                                                (&raw mut __tmp_33).bind_lvalue(),
                                                ParameterObject::bind(&raw mut __pos),
                                                (temporary!(
                                                    __tmp_36 = (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDefaultACValues_61
                                                    ))
                                                    .as_ptr()
                                                ))
                                                .bind_parameter_object(),
                                                (temporary!(
                                                    __tmp_37 = (*std::cell::LazyCell::force_mut(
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
                                    LvalueRef::bind(&raw mut (*js).p),
                                    ParameterObject::bind(&mut __tmp_33),
                                )
                            })
                        };
                        (*js).stage =
                            brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_MAX_LEN;
                    }
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_MAX_LEN
                        as i32) =>
                {
                    if !(BrunsliBitReaderCanRead_134(br, 4_usize)) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    (*js).max_len =
                        (((BrunsliBitReaderRead_126(br, 4_u32)).wrapping_add(1_u32)) as usize);
                    (*js).total_count = 0_usize;
                    (*js).max_count = (if (*js).is_dc_table {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegDCAlphabetSize_9))
                    } else {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanAlphabetSize_8))
                    } as usize);
                    (*js).space = (((((1_u32)
                        << (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kJpegHuffmanMaxBitLength_7,
                        ))) as u32)
                        .wrapping_sub(
                            ((1_u32)
                                << (((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kJpegHuffmanMaxBitLength_7,
                                )) as usize)
                                    .wrapping_sub((*js).max_len))),
                        )) as usize);
                    (*js).i = 1_usize;
                    (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_COUNT;
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_COUNT
                        as i32) =>
                {
                    let mut huff: *mut brunsli_JPEGHuffmanCode =
                        (&mut *CxxVector::back((&mut (*jpg).huffman_code).bind_lvalue()));
                    if (((*js).i) <= ((*js).max_len)) {
                        let mut shift: usize = ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kJpegHuffmanMaxBitLength_7,
                        )) as usize)
                            .wrapping_sub((*js).i);
                        let mut count_limit: usize = (({
                            temporary!(__tmp_38: u64 = ZeroInitialization::zero_init());
                            temporary!(__tmp_39: u64 = ZeroInitialization::zero_init());
                            {
                                temporary!(
                                    __tmp_38 =
                                        (((*js).max_count).wrapping_sub((*js).total_count) as u64)
                                );
                                temporary!(__tmp_39 = ((((*js).space) >> (shift)) as u64));
                                (*{
                                    let __a: *const _ = (&mut __tmp_38);
                                    let __b: *const _ = (&mut __tmp_39);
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
                        }) as usize);
                        if ((count_limit) > (0_usize)) {
                            let mut nbits: i32 =
                                ((Log2FloorNonZero_74((count_limit as u32))) + (1));
                            if !(BrunsliBitReaderCanRead_134(br, (nbits as usize))) {
                                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                            }
                            let mut count: usize =
                                (BrunsliBitReaderRead_126(br, (nbits as u32)) as usize);
                            if ((count) > (count_limit)) {
                                return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                            }
                            (&mut (*huff)).counts[((*js).i)] = (count as i32);
                            (*js).total_count = ((*js).total_count).wrapping_add(count);
                            (*js).space = ((*js).space)
                                .wrapping_sub((count).wrapping_mul(((1_usize) << (shift))));
                        }
                        (*js).i.prefix_inc();
                        continue 'loop_;
                    }
                    (&mut (*huff)).counts[((*js).max_len)].prefix_inc();
                    (*js).i = 0_usize;
                    (*js).stage =
                        brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_PERMUTATION;
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_PERMUTATION
                        as i32) =>
                {
                    let mut huff: *mut brunsli_JPEGHuffmanCode =
                        (&mut *CxxVector::back((&mut (*jpg).huffman_code).bind_lvalue()));
                    if (((*js).i) < ((*js).total_count)) {
                        let nbits: i32 =
                            brunsli_PermutationCoder::num_bits(LvalueRef::bind(&raw const (*js).p));
                        if !(DecodeLimitedVarint_145(
                            (&mut (*js).varint as *mut brunsli_internal_dec_VarintState),
                            br,
                            ((((nbits) + (1)) >> (1_u32)) as usize),
                        )) {
                            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                        }
                        let mut value: u8 = 0_u8;
                        if !({
                            let _code: usize = (*js).varint.value;
                            brunsli_PermutationCoder::Remove(
                                LvalueRef::bind(&raw mut (*js).p),
                                _code,
                                (&mut value as *mut u8),
                            )
                        }) {
                            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                        }
                        (&mut (*huff)).values[((*js).i)] = (value as i32);
                        (*js).i.prefix_inc();
                        continue 'loop_;
                    }
                    (&mut (*huff)).values[((*js).total_count)] = (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kJpegHuffmanAlphabetSize_8,
                    ));
                    (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE;
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE as i32) =>
                {
                    if (*CxxVector::back((&mut (*jpg).huffman_code).bind_lvalue())).is_last {
                        (*js).terminal_huffman_code_count.postfix_inc();
                    }
                    if ((*js).is_known_last_huffman_code != 0) {
                        brunsli_PermutationCoder::Clear(LvalueRef::bind(&raw mut (*js).p));
                        return brunsli_BrunsliStatus_BRUNSLI_OK;
                    }
                    if ((CxxVector::size((&mut (*jpg).huffman_code).bind_lvalue_const()))
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDHTMarkers_10))
                            as usize))
                    {
                        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                    }
                    (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST;
                    continue 'loop_;
                }
                _ => {
                    return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR;
                }
            }
        };
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn DecodeScanInfo_151(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let js: *mut brunsli_internal_dec_JpegInternalsState = &mut (*s).internals;
    let mut br: *mut brunsli_BrunsliBitReader = (&mut (*js).br as *mut brunsli_BrunsliBitReader);
    let maybe_add_zero_run: FnPtr<fn()> = lambda!(
        {
            let js: *mut brunsli_internal_dec_JpegInternalsState = js;
            let jpg: *mut brunsli_JPEGData = jpg;
        },
        || {
            if (((*js).last_num) > (0)) {
                let mut info: brunsli_JPEGScanInfo_ExtraZeroRunInfo =
                    <brunsli_JPEGScanInfo_ExtraZeroRunInfo>::default();
                info.block_idx = (*js).last_block_idx;
                info.num_extra_zero_runs = (*js).last_num;
                CxxVector::push_back(
                    (&mut (*CxxVector::element((&mut (*jpg).scan_info).bind_lvalue(), ((*js).i)))
                        .extra_zero_runs)
                        .bind_lvalue(),
                    (&mut info).bind_lvalue_const(),
                );
                (*js).last_num = 0;
            }
        }
    );
    'loop_: while true {
        'switch: {
            match { ( ( * js ) . stage as i32 )  } { __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON as i32 )  => { { let mut si : *mut brunsli_JPEGScanInfo = ( & mut (*CxxVector::element((& mut ( * jpg ) . scan_info ).bind_lvalue(), (( * js ) . i ))) as *mut brunsli_JPEGScanInfo ) ;
;
;
if ! ( BrunsliBitReaderCanRead_134 ( br , 22_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} ( * si ) . Ss = ( BrunsliBitReaderRead_126 ( br , 6_u32 , ) as i32 ) ;
( * si ) . Se = ( BrunsliBitReaderRead_126 ( br , 6_u32 , ) as i32 ) ;
( * si ) . Ah = ( BrunsliBitReaderRead_126 ( br , 4_u32 , ) as i32 ) ;
( * si ) . Al = ( BrunsliBitReaderRead_126 ( br , 4_u32 , ) as i32 ) ;
( * si ) . num_components = ( ( ( BrunsliBitReaderRead_126 ( br , 2_u32 , ) ) . wrapping_add ( 1_u32 ) ) as usize ) ;
( * js ) . j = 0_usize ;
( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMPONENT ;
continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMPONENT as i32 )  => { { let mut si : *mut brunsli_JPEGScanInfo = ( & mut (*CxxVector::element((& mut ( * jpg ) . scan_info ).bind_lvalue(), (( * js ) . i ))) as *mut brunsli_JPEGScanInfo ) ;
;
;
if ( ( ( * js ) . j ) < ( ( * si ) . num_components ) ) { if ! ( BrunsliBitReaderCanRead_134 ( br , 6_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} ( &mut ( * si ) ) . components [ ( ( * js ) . j ) ] . comp_idx = ( BrunsliBitReaderRead_126 ( br , 2_u32 , ) as u8 ) ;
( &mut ( * si ) ) . components [ ( ( * js ) . j ) ] . dc_tbl_idx = ( BrunsliBitReaderRead_126 ( br , 2_u32 , ) as i32 ) ;
( &mut ( * si ) ) . components [ ( ( * js ) . j ) ] . ac_tbl_idx = ( BrunsliBitReaderRead_126 ( br , 2_u32 , ) as i32 ) ;
( * js ) . j .postfix_inc() ;
} else { ( * js ) . last_block_idx = - 1_i32 ;
( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION as i32 )  => { { if ! ( BrunsliBitReaderCanRead_134 ( br , 1_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} if ( BrunsliBitReaderRead_126 ( br , 1_u32 , ) != 0 ) { ( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_DATA ;
} else { ( * js ) . last_block_idx = 0 ;
( * js ) . last_num = 0 ;
( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_DATA as i32 )  => { { let mut si : *mut brunsli_JPEGScanInfo = ( & mut (*CxxVector::element((& mut ( * jpg ) . scan_info ).bind_lvalue(), (( * js ) . i ))) as *mut brunsli_JPEGScanInfo ) ;
;
;
if ! ( DecodeVarint_144 ( ( & mut ( * js ) . varint as *mut brunsli_internal_dec_VarintState ) , br , 28_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let mut block_idx : i32 = ( ( ( ( ( * js ) . last_block_idx ) + ( ( ( * js ) . varint . value as i32 ) ) ) ) + ( 1 ) ) ;
;
;
CxxVector::emplace_back((& mut ( * si ) . reset_points ).bind_lvalue(), block_idx ); ;
( * js ) . last_block_idx = block_idx ;
if ( ( ( * js ) . last_block_idx ) > ( ( ( ( 1 ) << ( 30 ) ) ) ) ) { return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN ;
} ( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION ;
continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION as i32 )  => { { if ! ( BrunsliBitReaderCanRead_134 ( br , 1_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} if ( BrunsliBitReaderRead_126 ( br , 1_u32 , ) != 0 ) { ( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_DATA ;
} else { maybe_add_zero_run .call ( ) ;
( * js ) . i .prefix_inc() ;
if ( ( ( * js ) . i ) < ( ( * js ) . num_scans ) ) { ( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON ;
continue 'loop_ ;
} return brunsli_BrunsliStatus_BRUNSLI_OK ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_DATA as i32 )  => { { if ! ( DecodeVarint_144 ( ( & mut ( * js ) . varint as *mut brunsli_internal_dec_VarintState ) , br , 28_usize , ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let mut block_idx : i32 = ( ( ( * js ) . last_block_idx ) + ( ( ( * js ) . varint . value as i32 ) ) ) ;
;
;
if ( ( block_idx ) > ( ( * js ) . last_block_idx ) ) { maybe_add_zero_run .call ( ) ;
} ( * js ) . last_num .prefix_inc() ;
( * js ) . last_block_idx = block_idx ;
if ( ( ( * js ) . last_block_idx ) > ( ( ( ( 1 ) << ( 30 ) ) ) ) ) { return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN ;
} ( * js ) . stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION ;
continue 'loop_ ;
} }, _ => { return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR ;
}, }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn DecodeCoeffOrder_152(
    mut order: *mut u32,
    mut br: *mut brunsli_BitSource,
    mut in_: *mut brunsli_WordSource,
) -> bool {
    let mut lehmer: [u32; 64] = [0_u32; 64];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                if !(brunsli_BitSource::ReadBits(LvalueRef::bind(&raw mut (*br)), 1, in_) != 0) {
                    break 'for_body;
                }
                let start: i32 = if ((i) > (0)) { i } else { 1 };
                let end: i32 = ((i) + (*std::cell::LazyCell::force_mut(&mut *&raw mut kSpan_153)));
                {
                    let mut j: i32 = start;
                    'loop_: while ((j) < (end)) {
                        'for_body: {
                            let mut v: u32 = 0_u32;
                            'loop_: while ((v)
                                <= ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut kDCTBlockSize_3,
                                )) as u32))
                            {
                                let bits: u32 = brunsli_BitSource::ReadBits(
                                    LvalueRef::bind(&raw mut (*br)),
                                    3,
                                    in_,
                                );
                                v = (v).wrapping_add(bits);
                                if ((bits) < (7_u32)) {
                                    break;
                                }
                            }
                            if ((v)
                                > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                    as u32))
                            {
                                return false;
                            }
                            lehmer[(j) as usize] = v;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i += (*std::cell::LazyCell::force_mut(&mut *&raw mut kSpan_153));
        }
    }
    let mut end: i32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) - (1));
    'loop_: while ((end) >= (1)) && ((lehmer[(end) as usize]) == (0_u32)) {
        end.prefix_dec();
    }
    if ((lehmer[(end) as usize]) == (1_u32)) {
        return false;
    }
    {
        let mut i: i32 = 1;
        'loop_: while ((i) <= (end)) {
            'for_body: {
                if ((lehmer[(i) as usize]) == (0_u32)) {
                    return false;
                }
                lehmer[(i) as usize].prefix_dec();
            }
            i.prefix_inc();
        }
    }
    if !(DecodeLehmerCode_113(
        (lehmer.as_mut_ptr()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),
        order,
    )) {
        return false;
    }
    {
        let mut k: i32 = 0;
        'loop_: while ((k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                (*order.offset((k) as isize)) =
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                        [(*order.offset((k) as isize)) as usize];
            }
            k.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn DecodeNumNonzeros_154(
    mut p: *mut brunsli_Prob,
    mut ac: *mut brunsli_BinaryArithmeticDecoder,
    mut in_: *mut brunsli_WordSource,
) -> usize {
    let mut bst: *mut brunsli_Prob = p.offset(-((1) as isize));
    let mut ctx: usize = 1_usize;
    {
        let mut b: usize = 0_usize;
        'loop_: while ((b) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroBits_84))) {
            'for_body: {
                let bit: i32 = brunsli_BinaryArithmeticDecoder::ReadBit(
                    LvalueRef::bind(&raw mut (*ac)),
                    (brunsli_Prob::get_proba(LvalueRef::bind(
                        &raw const (*bst.offset((ctx) as isize)),
                    )) as i32),
                    in_,
                );
                brunsli_Prob::Add(LvalueRef::bind(&raw mut (*bst.offset((ctx) as isize))), bit);
                ctx = ((2_usize).wrapping_mul(ctx)).wrapping_add((bit as usize));
            }
            b.prefix_inc();
        }
    }
    let mut val: usize = (ctx).wrapping_sub(
        (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroBits_84)))
            as usize),
    );
    if !((val) <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroTreeSize_85))) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            593,
            c"DecodeNumNonzeros".as_ptr(),
        );
        'loop_: while true {}
    };
    return val;
}
pub unsafe fn EnsureSubdecodersInitialized_155(
    mut state: *mut brunsli_internal_dec_State,
    mut in_: *mut brunsli_WordSource,
) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    if !((*s).subdecoders_initialized) {
        brunsli_ANSDecoder::Init(LvalueRef::bind(&raw mut (*s).ans_decoder), in_);
        brunsli_BitSource::Init(LvalueRef::bind(&raw mut (*s).bit_reader), in_);
        brunsli_BinaryArithmeticDecoder::Init(LvalueRef::bind(&raw mut (*s).arith_decoder), in_);
        (*s).subdecoders_initialized = true;
    }
}
pub unsafe fn FinalizeSubdecoders_156(mut state: *mut brunsli_internal_dec_State) -> bool {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    if !(brunsli_ANSDecoder::CheckCRC(LvalueRef::bind(&raw const (*s).ans_decoder))) {
        return false;
    }
    if !(brunsli_BitSource::Finish(LvalueRef::bind(&raw mut (*s).bit_reader))) {
        return false;
    }
    (*s).subdecoders_initialized = false;
    return true;
}
pub unsafe fn DecodeDC_157(
    mut state: *mut brunsli_internal_dec_State,
    mut in_: *mut brunsli_WordSource,
) -> brunsli_BrunsliStatus {
    let meta: *const CxxVector<brunsli_internal_dec_ComponentMeta> = &(*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    let mcu_rows: i32 = (((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize)))
        .height_in_blocks)
        / ((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize))).v_samp));
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let ac_dc_state: *mut brunsli_internal_dec_AcDcState = &mut (*s).ac_dc;
    let comps: *mut CxxVector<brunsli_ComponentStateDC> = &mut (*ac_dc_state).dc;
    if CxxVector::empty((comps).bind_lvalue_const()) {
        CxxVector::resize((comps).bind_lvalue(), (num_components));
        {
            let mut c: usize = 0_usize;
            'loop_: while ((c) < (num_components)) {
                'for_body: {
                    ({
                        let _w: i32 = (*CxxVector::element_const((meta).bind_lvalue_const(), (c)))
                            .width_in_blocks;
                        brunsli_ComponentStateDC::SetWidth(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element((comps).bind_lvalue(), (c))),
                            ),
                            _w,
                        )
                    });
                }
                c.prefix_inc();
            }
        }
    }
    if !(brunsli_WordSource::CanRead(LvalueRef::bind(&raw mut (*in_)), 5_usize)) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    EnsureSubdecodersInitialized_155(state, in_);
    let mut ans: brunsli_ANSDecoder = (*s).ans_decoder;
    let mut br: brunsli_BitSource = (*s).bit_reader;
    let mut ac: brunsli_BinaryArithmeticDecoder = (*s).arith_decoder;
    {
        let mut mcu_y: i32 = (*ac_dc_state).next_mcu_y;
        'loop_: while ((mcu_y) < (mcu_rows)) {
            'for_body: {
                {
                    let mut i: usize = (*ac_dc_state).next_component;
                    'loop_: while ((i) < (num_components)) {
                        'for_body: {
                            let mut c: *mut brunsli_ComponentStateDC =
                                (&mut (*CxxVector::element((comps).bind_lvalue(), (i)))
                                    as *mut brunsli_ComponentStateDC);
                            let m: *const brunsli_internal_dec_ComponentMeta =
                                &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                            let mut context_map: *const u8 = (*state).context_map.offset(
                                ((i).wrapping_mul(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kNumAvrgContexts_83,
                                    )),
                                )) as isize,
                            );
                            let ac_stride: i32 = ((*m).ac_stride as i32);
                            let b_stride: usize = ((*m).b_stride as usize);
                            let width: i32 = (*m).width_in_blocks;
                            let mut y: i32 = (((mcu_y) * ((*m).v_samp)) + ((*ac_dc_state).next_iy));
                            let prev_sgn: *mut i32 = (&mut (*CxxVector::element(
                                (&mut (*c).prev_sign).bind_lvalue(),
                                (1_usize),
                            )) as *mut i32);
                            let prev_abs: *mut i32 = (&mut (*CxxVector::element(
                                (&mut (*c).prev_abs_coeff).bind_lvalue(),
                                (2_usize),
                            )) as *mut i32);
                            {
                                let mut iy: i32 = (*ac_dc_state).next_iy;
                                'loop_: while ((iy) < ((*m).v_samp)) {
                                    'for_body: {
                                        let mut coeffs: *mut i16 = (*m)
                                            .ac_coeffs
                                            .offset(((y) * (ac_stride)) as isize)
                                            .offset(
                                                (((*ac_dc_state).next_x)
                                                    * (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDCTBlockSize_3,
                                                    )))
                                                    as isize,
                                            );
                                        let mut block_state: *mut u8 = (*m)
                                            .block_state
                                            .offset(((y as usize).wrapping_mul(b_stride)) as isize)
                                            .offset(((*ac_dc_state).next_x) as isize);
                                        {
                                            let mut x: i32 = (*ac_dc_state).next_x;
                                            'loop_: while ((x) < (width)) {
                                                'for_body: {
                                                    if ((!(brunsli_WordSource::CanRead(
                                                        LvalueRef::bind(&raw mut (*in_)),
                                                        6_usize,
                                                    ))
                                                        as i64)
                                                        != 0)
                                                    {
                                                        (*ac_dc_state).next_mcu_y = mcu_y;
                                                        (*ac_dc_state).next_component = i;
                                                        (*ac_dc_state).next_iy = iy;
                                                        (*ac_dc_state).next_x = x;
                                                        (*s).ans_decoder = ans;
                                                        (*s).bit_reader = br;
                                                        (*s).arith_decoder = ac;
                                                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
                                                    }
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
                                                    let mut is_empty_p: *mut brunsli_Prob =
                                                        (&mut (*CxxVector::element(
                                                            (&mut (*c).is_empty_block_prob)
                                                                .bind_lvalue(),
                                                            (is_empty_ctx as usize),
                                                        ))
                                                            as *mut brunsli_Prob);
                                                    let is_empty_block: bool =
                                                        !(brunsli_BinaryArithmeticDecoder::ReadBit(
                                                            LvalueRef::bind(&raw mut ac),
                                                            (brunsli_Prob::get_proba(
                                                                LvalueRef::bind(
                                                                    &raw const (*(is_empty_p)
                                                                        .cast_const()),
                                                                ),
                                                            )
                                                                as i32),
                                                            in_,
                                                        ) != 0);
                                                    brunsli_Prob::Add(
                                                        LvalueRef::bind(&raw mut (*is_empty_p)),
                                                        (!(is_empty_block) as i32),
                                                    );
                                                    (*CxxVector::element(
                                                        (&mut (*c).prev_is_nonempty).bind_lvalue(),
                                                        (((x) + (1)) as usize),
                                                    )) = (!(is_empty_block) as i32);
                                                    (*block_state) = (is_empty_block as u8);
                                                    let mut abs_val: i32 = 0;
                                                    let mut sign: i32 = 0;
                                                    if !(is_empty_block) {
                                                        let mut p_is_zero: *mut brunsli_Prob =
                                                            (&mut (*c).is_zero_prob
                                                                as *mut brunsli_Prob);
                                                        let mut is_zero : i32 = brunsli_BinaryArithmeticDecoder :: ReadBit ( LvalueRef::bind(&raw mut ac ) , ( brunsli_Prob :: get_proba ( LvalueRef::bind(&raw const ( * ( p_is_zero ) .cast_const() ) ) , ) as i32 ) , in_ , ) ;
                                                        brunsli_Prob::Add(
                                                            LvalueRef::bind(&raw mut (*p_is_zero)),
                                                            is_zero,
                                                        );
                                                        if !(is_zero != 0) {
                                                            let avg_ctx: i32 =
                                                                WeightedAverageContextDC_97(
                                                                    (prev_abs).cast_const(),
                                                                    x,
                                                                );
                                                            let sign_ctx: i32 = (((*prev_sgn
                                                                .offset((x) as isize))
                                                                * (3))
                                                                + (*prev_sgn
                                                                    .offset(((x) - (1)) as isize)));
                                                            let mut sign_p: *mut brunsli_Prob =
                                                                (&mut (*CxxVector::element(
                                                                    (&mut (*c).sign_prob)
                                                                        .bind_lvalue(),
                                                                    (sign_ctx as usize),
                                                                ))
                                                                    as *mut brunsli_Prob);
                                                            sign = brunsli_BinaryArithmeticDecoder :: ReadBit ( LvalueRef::bind(&raw mut ac ) , ( brunsli_Prob :: get_proba ( LvalueRef::bind(&raw const ( * ( sign_p ) .cast_const() ) ) , ) as i32 ) , in_ , ) ;
                                                            brunsli_Prob::Add(
                                                                LvalueRef::bind(&raw mut (*sign_p)),
                                                                sign,
                                                            );
                                                            let entropy_ix: i32 = ((*context_map
                                                                .offset((avg_ctx) as isize))
                                                                as i32);
                                                            let mut code: i32 =
                                                                brunsli_ANSDecoder::ReadSymbol(
                                                                    LvalueRef::bind(&raw mut ans),
                                                                    LvalueRef::bind(
                                                                        &(*(*state)
                                                                            .entropy_codes
                                                                            .offset(
                                                                                (entropy_ix)
                                                                                    as isize,
                                                                            )),
                                                                    ),
                                                                    in_,
                                                                );
                                                            if ( ( code ) < ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_135)) ) ) { abs_val = ( ( code ) + ( 1 ) ) ;
} else { let mut nbits : i32 = ( ( code ) - ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_135)) ) ) ;
;
;
let mut p_first_extra_bit : *mut brunsli_Prob = ( & mut (*CxxVector::element((& mut ( * c ) . first_extra_bit_prob ).bind_lvalue(), (( nbits as usize ) ))) as *mut brunsli_Prob ) ;
;
;
let mut first_extra_bit : i32 = brunsli_BinaryArithmeticDecoder :: ReadBit ( LvalueRef::bind(&raw mut ac ) , ( brunsli_Prob :: get_proba ( LvalueRef::bind(&raw const ( * ( p_first_extra_bit ) .cast_const() ) ) , ) as i32 ) , in_ , ) ;
;
;
brunsli_Prob :: Add ( LvalueRef::bind(&raw mut ( * p_first_extra_bit ) ) , first_extra_bit , ) ;
let mut extra_bits_val : i32 = ( ( first_extra_bit ) << ( nbits ) ) ;
;
;
if ( ( nbits ) > ( 0 ) ) { extra_bits_val |= ( brunsli_BitSource :: ReadBits ( LvalueRef::bind(&raw mut br ) , nbits , in_ , ) as i32 ) ;
} abs_val = ( ( ( ( ( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_135)) ) - ( 1 ) ) ) + ( ( ( ( 2 ) << ( nbits ) ) ) ) ) ) + ( extra_bits_val ) ) ;
}
                                                        }
                                                    }
                                                    (*prev_abs.offset((x) as isize)) = abs_val;
                                                    (*prev_sgn.offset((x) as isize)) =
                                                        if (abs_val != 0) {
                                                            ((sign) + (1))
                                                        } else {
                                                            0
                                                        };
                                                    (*coeffs.offset((0) as isize)) =
                                                        (((((1) - ((2) * (sign))) * (abs_val))
                                                            + (PredictWithAdaptiveMedian_115(
                                                                (coeffs).cast_const(),
                                                                x,
                                                                y,
                                                                ac_stride,
                                                            )))
                                                            as i16);
                                                    block_state.postfix_inc();
                                                    coeffs = (coeffs).wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                }
                                                x.prefix_inc();
                                            }
                                        }
                                        (*ac_dc_state).next_x = 0;
                                    }
                                    {
                                        iy.prefix_inc();
                                        y.prefix_inc()
                                    };
                                }
                            }
                            (*ac_dc_state).next_iy = 0;
                        }
                        i.prefix_inc();
                    }
                }
                (*ac_dc_state).next_component = 0_usize;
            }
            mcu_y.prefix_inc();
        }
    }
    (*ac_dc_state).next_mcu_y = 0;
    (*ac_dc_state).next_component = 0_usize;
    (*ac_dc_state).next_iy = 0;
    (*ac_dc_state).next_x = 0;
    CxxVector::clear((comps).bind_lvalue());
    CxxVector::shrink_to_fit((comps).bind_lvalue());
    (*s).ans_decoder = ans;
    (*s).bit_reader = br;
    (*s).arith_decoder = ac;
    if !(FinalizeSubdecoders_156(state)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn DecodeEmptyAcBlock_158(mut prev_sgn: *mut i32, mut prev_abs: *mut i32) {
    {
        let mut k: i32 = 1;
        'loop_: while ((k) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))) {
            'for_body: {
                (*prev_sgn.offset((k) as isize)) = 0;
                (*prev_abs.offset((k) as isize)) = 0;
            }
            k.prefix_inc();
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct brunsli_AcBlockCookie {
    pub x: i32,
    pub y: i32,
    pub prev_num_nonzeros: *mut u8,
    pub prev_sgn: *mut i32,
    pub prev_abs: *mut i32,
    pub num_nonzero_prob: *mut brunsli_Prob,
    pub ac: *mut brunsli_BinaryArithmeticDecoder,
    pub in_: *mut brunsli_WordSource,
    pub ans: *mut brunsli_ANSDecoder,
    pub br: *mut brunsli_BitSource,
    pub coeffs: *mut i16,
    pub prev_row_coeffs: *const i16,
    pub prev_col_coeffs: *const i16,
    pub is_zero_prob: *mut brunsli_Prob,
    pub order: *const u32,
    pub context_modes: *const u8,
    pub mult_col: *const i32,
    pub mult_row: *const i32,
    pub prev_row_delta: i32,
    pub sign_prob: *mut brunsli_Prob,
    pub context_bits: usize,
    pub context_map: *const u8,
    pub entropy_codes: *const brunsli_ANSDecodingData,
    pub first_extra_bit_prob: *mut brunsli_Prob,
}
pub unsafe fn DecodeAcBlock_159(cookie: LvalueRef<Const<brunsli_AcBlockCookie>>) -> usize {
    let cookie = (cookie.as_ptr() as *const brunsli_AcBlockCookie);
    let mut c: brunsli_AcBlockCookie = (*cookie);
    let mut ac: brunsli_BinaryArithmeticDecoder = (*c.ac);
    let mut in_: *mut brunsli_WordSource = c.in_;
    let mut ans: brunsli_ANSDecoder = (*c.ans);
    let mut br: brunsli_BitSource = (*c.br);
    let mut num_nonzeros: usize = 0_usize;
    let nonzero_ctx: u8 = ({
        let _prev: *const u8 = (c.prev_num_nonzeros).cast_const();
        let _x: i32 = c.x;
        let _y: i32 = c.y;
        NumNonzerosContext_104(_prev, _x, _y)
    });
    let mut last_nz: usize = DecodeNumNonzeros_154(
        c.num_nonzero_prob.offset(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonZeroTreeSize_85))
                .wrapping_mul((nonzero_ctx as usize))) as isize,
        ),
        (&mut ac as *mut brunsli_BinaryArithmeticDecoder),
        in_,
    );
    {
        let mut k: usize = (last_nz).wrapping_add(1_usize);
        'loop_: while ((k)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
        {
            'for_body: {
                (*c.prev_sgn.offset((k) as isize)) = 0;
                (*c.prev_abs.offset((k) as isize)) = 0;
            }
            k.prefix_inc();
        }
    }
    {
        let mut k: usize = last_nz;
        'loop_: while ((k) > (0_usize)) {
            'for_body: {
                let mut is_zero: i32 = 0;
                if ((k) < (last_nz)) {
                    let mut bucket: usize =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNonzeroBuckets_89))
                            [((num_nonzeros).wrapping_sub(1_usize))]
                            as usize);
                    let mut is_zero_ctx: usize = ((bucket).wrapping_mul(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize),
                    ))
                    .wrapping_add(k);
                    let p: *mut brunsli_Prob =
                        &mut (*c.is_zero_prob.offset((is_zero_ctx) as isize));
                    is_zero = brunsli_BinaryArithmeticDecoder::ReadBit(
                        LvalueRef::bind(&raw mut ac),
                        (brunsli_Prob::get_proba(LvalueRef::bind(&raw const (*p))) as i32),
                        in_,
                    );
                    brunsli_Prob::Add(LvalueRef::bind(&raw mut (*p)), is_zero);
                }
                let mut abs_val: i32 = 0;
                let mut sign: i32 = 1;
                let k_nat: i32 = ((*c.order.offset((k) as isize)) as i32);
                if !(is_zero != 0) {
                    let mut context_type: usize =
                        ((*c.context_modes.offset((k_nat) as isize)) as usize);
                    let mut avg_ctx: usize = 0_usize;
                    let mut sign_ctx: usize =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxAverageContext_82));
                    if (((context_type) & (1_usize)) != 0) && ((c.y) > (0)) {
                        let mut offset: usize = (((k_nat) & (7)) as usize);
                        ({
                            let _prev: *const i16 = c.prev_row_coeffs.offset((offset) as isize);
                            let _cur: *const i16 =
                                (c.coeffs.offset((offset) as isize)).cast_const();
                            let _mult: *const i32 =
                                c.mult_col.offset(((offset).wrapping_mul(8_usize)) as isize);
                            ACPredictContextRow_103(
                                _prev,
                                _cur,
                                _mult,
                                (&mut avg_ctx as *mut usize),
                                (&mut sign_ctx as *mut usize),
                            )
                        });
                    } else if (((context_type) & (2_usize)) != 0) && ((c.x) > (0)) {
                        let mut offset: usize = (((k_nat) & (!7)) as usize);
                        ({
                            let _prev: *const i16 = c.prev_col_coeffs.offset((offset) as isize);
                            let _cur: *const i16 =
                                (c.coeffs.offset((offset) as isize)).cast_const();
                            let _mult: *const i32 = c.mult_row.offset((offset) as isize);
                            ACPredictContextCol_102(
                                _prev,
                                _cur,
                                _mult,
                                (&mut avg_ctx as *mut usize),
                                (&mut sign_ctx as *mut usize),
                            )
                        });
                    } else if !(context_type != 0) {
                        avg_ctx = (({
                            let _vals: *const i32 = (c.prev_abs.offset((k) as isize)).cast_const();
                            let _prev_row_delta: i32 = c.prev_row_delta;
                            WeightedAverageContext_98(_vals, _prev_row_delta)
                        }) as usize);
                        sign_ctx = ((((*c.prev_sgn.offset((k) as isize)) * (3))
                            + (*c.prev_sgn.offset(
                                ((k as i32)
                                    - (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kDCTBlockSize_3,
                                    ))) as isize,
                            ))) as usize);
                    }
                    sign_ctx = ((sign_ctx).wrapping_mul(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize),
                    ))
                    .wrapping_add(k);
                    let sign_p: *mut brunsli_Prob = &mut (*c.sign_prob.offset((sign_ctx) as isize));
                    sign = brunsli_BinaryArithmeticDecoder::ReadBit(
                        LvalueRef::bind(&raw mut ac),
                        (brunsli_Prob::get_proba(LvalueRef::bind(&raw const (*sign_p))) as i32),
                        in_,
                    );
                    brunsli_Prob::Add(LvalueRef::bind(&raw mut (*sign_p)), sign);
                    (*c.prev_sgn.offset((k) as isize)) = ((sign) + (1));
                    sign = ((1) - ((2) * (sign)));
                    let z_dens_ctx: usize =
                        (ZeroDensityContext_96(num_nonzeros, k, c.context_bits) as usize);
                    let mut histo_ix: usize = ((z_dens_ctx).wrapping_mul(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83)),
                    ))
                    .wrapping_add(avg_ctx);
                    let mut entropy_ix: usize =
                        ((*c.context_map.offset((histo_ix) as isize)) as usize);
                    let mut code: i32 = brunsli_ANSDecoder::ReadSymbol(
                        LvalueRef::bind(&raw mut ans),
                        LvalueRef::bind(&(*c.entropy_codes.offset((entropy_ix) as isize))),
                        in_,
                    );
                    if ((code)
                        < (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumDirectCodes_135)))
                    {
                        abs_val = ((code) + (1));
                    } else {
                        let mut nbits: i32 = ((code)
                            - (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kNumDirectCodes_135,
                            )));
                        let p: *mut brunsli_Prob = &mut (*c.first_extra_bit_prob.offset(
                            (((k).wrapping_mul(10_usize)).wrapping_add((nbits as usize))) as isize,
                        ));
                        let mut first_extra_bit: i32 = brunsli_BinaryArithmeticDecoder::ReadBit(
                            LvalueRef::bind(&raw mut ac),
                            (brunsli_Prob::get_proba(LvalueRef::bind(&raw const (*p))) as i32),
                            in_,
                        );
                        brunsli_Prob::Add(LvalueRef::bind(&raw mut (*p)), first_extra_bit);
                        let mut extra_bits_val: i32 = ((first_extra_bit) << (nbits));
                        if ((nbits) > (0)) {
                            extra_bits_val = ((extra_bits_val as u32)
                                | brunsli_BitSource::ReadBits(
                                    LvalueRef::bind(&raw mut br),
                                    nbits,
                                    in_,
                                )) as i32;
                        }
                        abs_val = ((((((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kNumDirectCodes_135,
                        )) - (1)) as u32)
                            .wrapping_add(((2_u32) << (nbits))))
                        .wrapping_add((extra_bits_val as u32)))
                            as i32);
                    }
                    num_nonzeros.prefix_inc();
                } else {
                    (*c.prev_sgn.offset((k) as isize)) = 0;
                }
                let mut coeff: i32 = ((sign) * (abs_val));
                (*c.coeffs.offset((k_nat) as isize)) = (coeff as i16);
                (*c.prev_abs.offset((k) as isize)) = abs_val;
            }
            k.prefix_dec();
        }
    }
    (*c.ans) = ans;
    (*c.br) = br;
    (*c.ac) = ac;
    return num_nonzeros;
}
pub unsafe fn DecodeAC_160(
    mut state: *mut brunsli_internal_dec_State,
    mut in_: *mut brunsli_WordSource,
) -> brunsli_BrunsliStatus {
    let meta: *const CxxVector<brunsli_internal_dec_ComponentMeta> = &(*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    let mcu_rows: i32 = (((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize)))
        .height_in_blocks)
        / ((*CxxVector::element_const((meta).bind_lvalue_const(), (0_usize))).v_samp));
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let ac_dc_state: *mut brunsli_internal_dec_AcDcState = &mut (*s).ac_dc;
    let comps: *mut CxxVector<brunsli_ComponentState> = &mut (*ac_dc_state).ac;
    if CxxVector::empty((comps).bind_lvalue_const()) {
        CxxVector::resize((comps).bind_lvalue(), (num_components));
        {
            let mut c: usize = 0_usize;
            'loop_: while ((c) < (num_components)) {
                'for_body: {
                    ({
                        let _w: i32 = (*CxxVector::element_const((meta).bind_lvalue_const(), (c)))
                            .width_in_blocks;
                        brunsli_ComponentState::SetWidth(
                            LvalueRef::bind(
                                &raw mut (*CxxVector::element((comps).bind_lvalue(), (c))),
                            ),
                            _w,
                        )
                    });
                    ({
                        let _quant: *const i32 =
                            (&(&(*CxxVector::element_const((meta).bind_lvalue_const(), (c)))).quant
                                [(0_usize)] as *const i32);
                        let _mult_row: *mut i32 = (*CxxVector::element((comps).bind_lvalue(), (c)))
                            .mult_row
                            .as_mut_ptr();
                        let _mult_col: *mut i32 = (*CxxVector::element((comps).bind_lvalue(), (c)))
                            .mult_col
                            .as_mut_ptr();
                        ComputeACPredictMultipliers_109(_quant, _mult_row, _mult_col)
                    });
                }
                c.prefix_inc();
            }
        }
    }
    if !(brunsli_WordSource::CanRead(LvalueRef::bind(&raw mut (*in_)), 5_usize)) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    EnsureSubdecodersInitialized_155(state, in_);
    if !((*ac_dc_state).ac_coeffs_order_decoded) {
        'loop_: while (((*ac_dc_state).next_component) < (num_components)) {
            if !(brunsli_WordSource::CanRead(LvalueRef::bind(&raw mut (*in_)), 121_usize)) {
                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
            }
            if !(DecodeCoeffOrder_152(
                (*CxxVector::element((comps).bind_lvalue(), ((*ac_dc_state).next_component)))
                    .order
                    .as_mut_ptr(),
                (&mut (*s).bit_reader as *mut brunsli_BitSource),
                in_,
            )) {
                return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
            }
            (*ac_dc_state).next_component.postfix_inc();
        }
        (*ac_dc_state).next_component = 0_usize;
        (*ac_dc_state).ac_coeffs_order_decoded = true;
    }
    let mut c: brunsli_AcBlockCookie = <brunsli_AcBlockCookie>::default();
    c.ac = (&mut (*s).arith_decoder as *mut brunsli_BinaryArithmeticDecoder);
    c.in_ = in_;
    c.ans = (&mut (*s).ans_decoder as *mut brunsli_ANSDecoder);
    c.br = (&mut (*s).bit_reader as *mut brunsli_BitSource);
    c.entropy_codes = (*state).entropy_codes;
    c.context_modes = (*std::cell::LazyCell::force_mut(&mut *&raw mut kContextAlgorithm_95))
        .as_ptr()
        .offset(
            (if (*state).use_legacy_context_model {
                64
            } else {
                0
            }) as isize,
        );
    {
        let mut mcu_y: i32 = (*ac_dc_state).next_mcu_y;
        'loop_: while ((mcu_y) < (mcu_rows)) {
            'for_body: {
                {
                    let mut i: usize = (*ac_dc_state).next_component;
                    'loop_: while ((i) < (num_components)) {
                        'for_body: {
                            let cst: *mut brunsli_ComponentState =
                                &mut (*CxxVector::element((comps).bind_lvalue(), (i)));
                            c.prev_num_nonzeros =
                                CxxVector::data((&mut (*cst).prev_num_nonzeros).bind_lvalue());
                            c.num_nonzero_prob = (*cst).num_nonzero_prob.as_mut_ptr();
                            c.is_zero_prob =
                                CxxVector::data((&mut (*cst).is_zero_prob).bind_lvalue());
                            c.order = ((*cst).order.as_mut_ptr()).cast_const();
                            c.mult_col = ((*cst).mult_col.as_mut_ptr()).cast_const();
                            c.mult_row = ((*cst).mult_row.as_mut_ptr()).cast_const();
                            c.sign_prob = CxxVector::data((&mut (*cst).sign_prob).bind_lvalue());
                            c.first_extra_bit_prob =
                                CxxVector::data((&mut (*cst).first_extra_bit_prob).bind_lvalue());
                            let m: *const brunsli_internal_dec_ComponentMeta =
                                &(*CxxVector::element_const((meta).bind_lvalue_const(), (i)));
                            c.context_map = (*state).context_map.offset(
                                (((*m).context_offset).wrapping_mul(
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kNumAvrgContexts_83,
                                    )),
                                )) as isize,
                            );
                            c.context_bits = (*m).context_bits;
                            let width: i32 = (*m).width_in_blocks;
                            let ac_stride: usize = ((*m).ac_stride as usize);
                            let b_stride: usize = ((*m).b_stride as usize);
                            let next_iy: i32 = (*ac_dc_state).next_iy;
                            c.y = (((mcu_y) * ((*m).v_samp)) + (next_iy));
                            c.prev_row_delta = (((((1_u32)
                                .wrapping_sub((2_u32).wrapping_mul(((c.y as u32) & (1_u32)))))
                            .wrapping_mul((((width) + (3)) as u32)))
                            .wrapping_mul(
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                    as u32),
                            )) as i32);
                            {
                                let mut iy: i32 = next_iy;
                                'loop_: while ((iy) < ((*m).v_samp)) {
                                    'for_body: {
                                        let next_x: i32 = (*ac_dc_state).next_x;
                                        let block_offset: usize = (((next_x)
                                            * (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            )))
                                            as usize);
                                        c.coeffs = (*m)
                                            .ac_coeffs
                                            .offset(
                                                ((c.y as usize).wrapping_mul(ac_stride)) as isize,
                                            )
                                            .offset((block_offset) as isize);
                                        c.prev_row_coeffs =
                                            (c.coeffs.offset(-((ac_stride) as isize))).cast_const();
                                        c.prev_col_coeffs = (c.coeffs.offset(
                                            -((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            ))
                                                as isize),
                                        ))
                                        .cast_const();
                                        let mut block_state: *const u8 = ((*m)
                                            .block_state
                                            .offset(
                                                ((c.y as usize).wrapping_mul(b_stride)) as isize,
                                            )
                                            .offset((next_x) as isize))
                                        .cast_const();
                                        c.prev_sgn = (&mut (*CxxVector::element(
                                            (&mut (*cst).prev_sign).bind_lvalue(),
                                            ((*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut kDCTBlockSize_3,
                                            ))
                                                as usize),
                                        ))
                                            as *mut i32)
                                            .offset((block_offset) as isize);
                                        c.prev_abs = (&mut (*CxxVector::element(
                                            (&mut (*cst).prev_abs_coeff).bind_lvalue(),
                                            ((((((c.y as u32) & (1_u32))
                                                .wrapping_mul((((width) + (3)) as u32)))
                                            .wrapping_add(2_u32))
                                            .wrapping_mul(
                                                ((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kDCTBlockSize_3,
                                                ))
                                                    as u32),
                                            ))
                                                as usize),
                                        ))
                                            as *mut i32)
                                            .offset((block_offset) as isize);
                                        c.x = next_x;
                                        'loop_: while ((c.x) < (width)) {
                                            'for_body: {
                                                let mut is_empty: bool =
                                                    ((*(block_state.postfix_inc())) != 0);
                                                if !(is_empty) {
                                                    if ((!(brunsli_WordSource::CanRead(
                                                        LvalueRef::bind(&raw mut (*in_)),
                                                        297_usize,
                                                    ))
                                                        as i64)
                                                        != 0)
                                                    {
                                                        (*ac_dc_state).next_mcu_y = mcu_y;
                                                        (*ac_dc_state).next_component = i;
                                                        (*ac_dc_state).next_iy = iy;
                                                        (*ac_dc_state).next_x = c.x;
                                                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
                                                    }
                                                    let mut num_nonzeros: usize =
                                                        DecodeAcBlock_159(LvalueRef::bind(&c));
                                                    if !((num_nonzeros)
                                                        <= (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kNumNonZeroTreeSize_85,
                                                        )))
                                                    {
                                                        BrunsliDumpAndAbort_79(
                                                            c"brunsli_decode.cc".as_ptr(),
                                                            949,
                                                            c"DecodeAC".as_ptr(),
                                                        );
                                                        'loop_: while true {}
                                                    };
                                                    (*c.prev_num_nonzeros.offset((c.x) as isize)) =
                                                        (num_nonzeros as u8);
                                                } else {
                                                    ({
                                                        let _prev_sgn: *mut i32 = c.prev_sgn;
                                                        let _prev_abs: *mut i32 = c.prev_abs;
                                                        DecodeEmptyAcBlock_158(_prev_sgn, _prev_abs)
                                                    });
                                                    (*c.prev_num_nonzeros.offset((c.x) as isize)) =
                                                        0_u8;
                                                }
                                                c.coeffs = (c.coeffs).wrapping_add(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDCTBlockSize_3,
                                                    ))
                                                        as usize,
                                                );
                                                c.prev_sgn = (c.prev_sgn).wrapping_add(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDCTBlockSize_3,
                                                    ))
                                                        as usize,
                                                );
                                                c.prev_abs = (c.prev_abs).wrapping_add(
                                                    (*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut kDCTBlockSize_3,
                                                    ))
                                                        as usize,
                                                );
                                                c.prev_row_coeffs = (c.prev_row_coeffs)
                                                    .wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                                c.prev_col_coeffs = (c.prev_col_coeffs)
                                                    .wrapping_add(
                                                        (*std::cell::LazyCell::force_mut(
                                                            &mut *&raw mut kDCTBlockSize_3,
                                                        ))
                                                            as usize,
                                                    );
                                            }
                                            c.x.prefix_inc();
                                        }
                                        c.prev_row_delta *= -1_i32;
                                        (*ac_dc_state).next_x = 0;
                                    }
                                    {
                                        iy.prefix_inc();
                                        c.y.prefix_inc()
                                    };
                                }
                            }
                            (*ac_dc_state).next_iy = 0;
                        }
                        i.prefix_inc();
                    }
                }
                (*ac_dc_state).next_component = 0_usize;
            }
            mcu_y.prefix_inc();
        }
    }
    (*ac_dc_state).next_mcu_y = 0;
    CxxVector::clear((comps).bind_lvalue());
    CxxVector::shrink_to_fit((comps).bind_lvalue());
    if !(FinalizeSubdecoders_156(state)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn CheckCanRead_161(
    mut state: *mut brunsli_internal_dec_State,
    mut required: usize,
) -> bool {
    let mut available: usize = ((*state).len).wrapping_sub((*state).pos);
    return ((required) <= (available));
}
pub unsafe fn CheckCanReadByte_162(mut state: *mut brunsli_internal_dec_State) -> bool {
    return (((*state).pos) != ((*state).len));
}
pub unsafe fn ReadByte_163(mut state: *mut brunsli_internal_dec_State) -> u8 {
    return (*(*state).data.offset(((*state).pos.postfix_inc()) as isize));
}
pub unsafe fn PeekByte_164(mut state: *mut brunsli_internal_dec_State, mut offset: usize) -> u8 {
    return (*(*state)
        .data
        .offset((((*state).pos).wrapping_add(offset)) as isize));
}
pub unsafe fn SkipBytes_165(mut state: *mut brunsli_internal_dec_State, mut len: usize) {
    (*state).pos = ((*state).pos).wrapping_add(len);
}
pub unsafe fn GetBytesAvailable_166(mut state: *mut brunsli_internal_dec_State) -> usize {
    return ((*state).len).wrapping_sub((*state).pos);
}
pub unsafe fn SkipAvailableBytes_167(
    mut state: *mut brunsli_internal_dec_State,
    mut len: usize,
) -> usize {
    let mut available: usize = GetBytesAvailable_166(state);
    let mut skip_bytes: usize = {
        temporary!(__tmp_40: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_41: u64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_40 = (available as u64));
            temporary!(__tmp_41 = (len as u64));
            (*{
                let __a: *const _ = (&mut __tmp_40);
                let __b: *const _ = (&mut __tmp_41);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    (*state).pos = ((*state).pos).wrapping_add(skip_bytes);
    return skip_bytes;
}
pub unsafe fn DecodeBase128_168(
    mut state: *mut brunsli_internal_dec_State,
    mut val: *mut usize,
) -> brunsli_BrunsliStatus {
    (*val) = 0_usize;
    let mut b: u64 = 128_u64;
    let mut i: usize = 0_usize;
    'loop_: while ((i) < (9_usize)) && (((b) & (128_u64)) != 0) {
        if !(CheckCanRead_161(state, (i).wrapping_add(1_usize))) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        b = (PeekByte_164(state, i) as u64);
        (*val) = (((*val) as u64) | (((b) & (127_u64)) << ((i).wrapping_mul(7_usize)))) as usize;
        i.prefix_inc();
    }
    SkipBytes_165(state, i);
    return if (((b) & (128_u64)) == (0_u64)) {
        brunsli_BrunsliStatus_BRUNSLI_OK
    } else {
        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
    };
}
pub unsafe fn Fail_169(
    mut state: *mut brunsli_internal_dec_State,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    (*s).result = result;
    (*s).last_stage = (*state).stage;
    return brunsli_internal_dec_Stage_ERROR;
}
pub unsafe fn ReadTag_170(
    mut state: *mut brunsli_internal_dec_State,
    mut section: *mut brunsli_internal_dec_SectionState,
) -> brunsli_BrunsliStatus {
    if !(CheckCanReadByte_162(state)) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    let marker: u8 = ReadByte_163(state);
    let tag: usize = (((marker as i32) >> (3_u32)) as usize);
    if ((tag) == (0_usize)) || ((tag) > (15_usize)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    (*section).tag = tag;
    let wiring_type: usize = (((marker as u32) & (7_u32)) as usize);
    if ((wiring_type)
        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliWiringTypeVarint_25)) as usize))
        && ((wiring_type)
            != ((*std::cell::LazyCell::force_mut(
                &mut *&raw mut kBrunsliWiringTypeLengthDelimited_26,
            )) as usize))
    {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    (*section).is_section = ((wiring_type)
        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliWiringTypeLengthDelimited_26))
            as usize));
    let tag_bit: u32 = ((1_u32) << (tag));
    if ((((*section).tags_met) & (tag_bit)) != 0) {
        write!(
            (*libcc2rs::cerr_unsafe()),
            "Duplicate marker {:x}\n",
            (marker as i32),
        );
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    (*section).tags_met |= tag_bit;
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn EnterSection_171(
    mut state: *mut brunsli_internal_dec_State,
    mut section: *mut brunsli_internal_dec_SectionState,
) -> brunsli_BrunsliStatus {
    let mut section_size: usize = 0_usize;
    let mut status: brunsli_BrunsliStatus =
        DecodeBase128_168(state, (&mut section_size as *mut usize));
    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
        return status;
    }
    (*section).is_active = true;
    (*section).remaining = section_size;
    (*section).milestone = (*state).pos;
    (*section).projected_end = ((*state).pos).wrapping_add((*section).remaining);
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn LeaveSection_172(mut section: *mut brunsli_internal_dec_SectionState) {
    (*section).is_active = false;
}
pub unsafe fn IsOutOfSectionBounds_173(mut state: *mut brunsli_internal_dec_State) -> bool {
    return (((*state).pos)
        > ((*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }))
        .section
        .projected_end));
}
pub unsafe fn RemainingSectionLength_174(mut state: *mut brunsli_internal_dec_State) -> usize {
    if IsOutOfSectionBounds_173(state) {
        return 0_usize;
    }
    return ((*((*state).internal)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *const brunsli_internal_dec_InternalState
                as *mut brunsli_internal_dec_InternalState
        }))
    .section
    .projected_end)
        .wrapping_sub((*state).pos);
}
pub unsafe fn IsAtSectionBoundary_175(mut state: *mut brunsli_internal_dec_State) -> bool {
    return (((*state).pos)
        == ((*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }))
        .section
        .projected_end));
}
pub unsafe fn VerifySignature_176(
    mut state: *mut brunsli_internal_dec_State,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    if !(CheckCanRead_161(
        state,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)),
    )) {
        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
    }
    let is_signature_ok: bool = (({
        let sa = core::slice::from_raw_parts(
            ((*state).data.offset(((*state).pos) as isize) as *const ::libc::c_void) as *const u8,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)),
        );
        let sb = core::slice::from_raw_parts(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignature_44)).as_ptr()
                as *const ::libc::c_void) as *const u8,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0));
    (*state).pos = ((*state).pos)
        .wrapping_add((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureSize_43)));
    (*s).section.tags_met |= ((1_u32)
        << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliSignatureTag_30)) as i32));
    if is_signature_ok {
        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
    }
    return brunsli_internal_dec_Stage_HEADER;
}
pub unsafe fn DecodeHeader_177(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let hs: *mut brunsli_internal_dec_HeaderState = &mut (*s).header;
    'loop_: while (((*hs).stage) != (brunsli_internal_dec_HeaderState_Stage_DONE as usize)) {
        'switch: {
            match { (*hs).stage } {
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus = ReadTag_170(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    if (((*s).section.tag)
                        != ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHeaderTag_31))
                            as usize))
                        || (!((*s).section.is_section))
                    {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_ENTER_SECTION as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ENTER_SECTION as usize) => {
                    let mut status: brunsli_BrunsliStatus = EnterSection_171(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize) => {
                    if IsAtSectionBoundary_175(state) {
                        (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_FINALE as usize);
                        break 'switch;
                    }
                    let mut status: brunsli_BrunsliStatus = ReadTag_170(
                        state,
                        (&mut (*hs).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    let tag_bit: u32 = ((1_u32) << ((*hs).section.tag));
                    if (*hs).section.is_section {
                        if (((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kKnownHeaderVarintTags_138,
                        )) & (tag_bit))
                            != 0)
                        {
                            Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                        }
                        (*hs).stage =
                            (brunsli_internal_dec_HeaderState_Stage_ITEM_ENTER_SECTION as usize);
                        break 'switch;
                    }
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_VALUE as usize);
                    break 'switch;
                }
                __v if __v
                    == (brunsli_internal_dec_HeaderState_Stage_ITEM_ENTER_SECTION as usize) =>
                {
                    let mut status: brunsli_BrunsliStatus =
                        DecodeBase128_168(state, (&mut (*hs).remaining_skip_length as *mut usize));
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    (*hs).stage =
                        (brunsli_internal_dec_HeaderState_Stage_ITEM_SKIP_CONTENTS as usize);
                    break 'switch;
                }
                __v if __v
                    == (brunsli_internal_dec_HeaderState_Stage_ITEM_SKIP_CONTENTS as usize) =>
                {
                    let mut bytes_skipped: usize =
                        SkipAvailableBytes_167(state, (*hs).remaining_skip_length);
                    (*hs).remaining_skip_length =
                        ((*hs).remaining_skip_length).wrapping_sub(bytes_skipped);
                    if (((*hs).remaining_skip_length) > (0_usize)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_VALUE as usize) => {
                    let mut value: usize = 0_usize;
                    let mut status: brunsli_BrunsliStatus =
                        DecodeBase128_168(state, (&mut value as *mut usize));
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    (&mut (*hs)).varint_values[((*hs).section.tag)] = (value as u64);
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_FINALE as usize) => {
                    let has_version: bool = ((((*hs).section.tags_met)
                        & ((1_u32)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliHeaderVersionCompTag_41,
                            )) as i32)))
                        != 0);
                    if !(has_version) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    let version_and_comp_count: usize =
                        ((&mut (*hs)).varint_values[((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliHeaderVersionCompTag_41,
                        )) as usize)] as usize);
                    let version: usize = ((version_and_comp_count) >> (2_u32));
                    (*jpg).version = (version as i32);
                    if ((version) == (1_usize)) {
                        (*jpg).width = 0;
                        (*jpg).height = 0;
                        (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_DONE as usize);
                        break 'switch;
                    }
                    if (((version) & (1_usize)) != (0_usize)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    if (((version) & (!7_u32 as usize)) != (0_usize)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*state).use_legacy_context_model = !(((version) & (2_usize)) != 0);
                    (*s).section.tags_met |= ((1_u32)
                        << ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliOriginalJpgTag_38,
                        )) as i32));
                    let has_width: bool = ((((*hs).section.tags_met)
                        & ((1_u32)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliHeaderWidthTag_39,
                            )) as i32)))
                        != 0);
                    if !(has_width) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    let width: usize = ((&mut (*hs)).varint_values
                        [((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliHeaderWidthTag_39,
                        )) as usize)] as usize);
                    let has_height: bool = ((((*hs).section.tags_met)
                        & ((1_u32)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliHeaderHeightTag_40,
                            )) as i32)))
                        != 0);
                    if !(has_height) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    let height: usize = ((&mut (*hs)).varint_values
                        [((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliHeaderHeightTag_40,
                        )) as usize)] as usize);
                    if ((width) == (0_usize)) || ((height) == (0_usize)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    if ((width)
                        > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDimPixels_11))
                            as usize))
                        || ((height)
                            > ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxDimPixels_11))
                                as usize))
                    {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*jpg).width = (width as i32);
                    (*jpg).height = (height as i32);
                    let num_components: usize =
                        ((version_and_comp_count) & (3_usize)).wrapping_add(1_usize);
                    CxxVector::resize((&mut (*jpg).components).bind_lvalue(), (num_components));
                    let has_subsampling: bool = ((((*hs).section.tags_met)
                        & ((1_u32)
                            << ((*std::cell::LazyCell::force_mut(
                                &mut *&raw mut kBrunsliHeaderSubsamplingTag_42,
                            )) as i32)))
                        != 0);
                    if !(has_subsampling) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    let mut subsampling_code: usize =
                        ((&mut (*hs)).varint_values[((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliHeaderSubsamplingTag_42,
                        )) as usize)] as usize);
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while ((i)
                            < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const())))
                        {
                            'for_body: {
                                let mut c: *mut brunsli_JPEGComponent = (&mut (*CxxVector::element(
                                    (&mut (*jpg).components).bind_lvalue(),
                                    (i),
                                ))
                                    as *mut brunsli_JPEGComponent);
                                (*c).v_samp_factor = ((((subsampling_code) & (15_usize))
                                    .wrapping_add(1_usize))
                                    as i32);
                                subsampling_code >>= 4_u32;
                                (*c).h_samp_factor = ((((subsampling_code) & (15_usize))
                                    .wrapping_add(1_usize))
                                    as i32);
                                subsampling_code >>= 4_u32;
                                if (((*c).v_samp_factor)
                                    > (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kBrunsliMaxSampling_27,
                                    )))
                                {
                                    return Fail_169(
                                        state,
                                        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN,
                                    );
                                }
                                if (((*c).h_samp_factor)
                                    > (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut kBrunsliMaxSampling_27,
                                    )))
                                {
                                    return Fail_169(
                                        state,
                                        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN,
                                    );
                                }
                            }
                            i.prefix_inc();
                        }
                    }
                    if !(UpdateSubsamplingDerivatives_178(jpg)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    PrepareMeta_179((jpg).cast_const(), state);
                    (*hs).stage = (brunsli_internal_dec_HeaderState_Stage_DONE as usize);
                    break 'switch;
                }
                _ => {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR);
                }
            }
        };
    }
    LeaveSection_172((&mut (*s).section as *mut brunsli_internal_dec_SectionState));
    return if (((*jpg).version)
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2)))
    {
        brunsli_internal_dec_Stage_FALLBACK
    } else {
        brunsli_internal_dec_Stage_SECTION
    };
}
pub unsafe fn DecodeMetaDataSection_180(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let ms: *mut brunsli_internal_dec_MetadataState = &mut (*s).metadata;
    if (((*ms).decompression_stage) == (brunsli_internal_dec_MetadataDecompressionStage_DONE)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if (((*ms).decompression_stage) == (brunsli_internal_dec_MetadataDecompressionStage_INITIAL)) {
        if IsAtSectionBoundary_175(state) {
            (*ms).decompression_stage = brunsli_internal_dec_MetadataDecompressionStage_DONE;
            return brunsli_BrunsliStatus_BRUNSLI_OK;
        }
        if ((RemainingSectionLength_174(state)) == (1_usize)) {
            if !(CheckCanReadByte_162(state)) {
                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
            }
            let mut data: [u8; 1] = [0_u8; 1];
            data[(0) as usize] = ReadByte_163(state);
            let mut ok: bool =
                (ProcessMetaData_149((data.as_mut_ptr()).cast_const(), 1_usize, (ms), jpg))
                    && (brunsli_internal_dec_MetadataState::CanFinish(LvalueRef::bind(
                        &raw mut (*ms),
                    )));
            (*ms).decompression_stage = brunsli_internal_dec_MetadataDecompressionStage_DONE;
            return if ok {
                brunsli_BrunsliStatus_BRUNSLI_OK
            } else {
                brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
            };
        }
        (*ms).decompression_stage = brunsli_internal_dec_MetadataDecompressionStage_READ_LENGTH;
    }
    if (((*ms).decompression_stage)
        == (brunsli_internal_dec_MetadataDecompressionStage_READ_LENGTH))
    {
        let mut status: brunsli_BrunsliStatus =
            DecodeBase128_168(state, (&mut (*ms).metadata_size as *mut usize));
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return status;
        }
        if IsOutOfSectionBounds_173(state) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        if ((RemainingSectionLength_174(state)) == (0_usize)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        (*ms).brotli = BrotliDecoderCreateInstance();
        if ((*ms).brotli).is_null() {
            return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR;
        }
        (*ms).decompression_stage = brunsli_internal_dec_MetadataDecompressionStage_DECOMPRESSING;
    }
    if (((*ms).decompression_stage)
        == (brunsli_internal_dec_MetadataDecompressionStage_DECOMPRESSING))
    {
        let finish_decompression: FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus> = lambda!(
            {
                let ms: *mut brunsli_internal_dec_MetadataState = ms;
            },
            |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
                if !(!(((*ms).brotli).is_null())) {
                    BrunsliDumpAndAbort_79(
                        c"brunsli_decode.cc".as_ptr(),
                        1312,
                        c"operator()".as_ptr(),
                    );
                    'loop_: while true {}
                };
                BrotliDecoderDestroyInstance(((*ms).brotli));
                (*ms).brotli = std::ptr::null_mut();
                (*ms).decompression_stage = brunsli_internal_dec_MetadataDecompressionStage_DONE;
                return result;
            }
        );
        'loop_: while true {
            let mut available_bytes: usize = (({
                temporary!(__tmp_43: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_45: u64 = ZeroInitialization::zero_init());
                (*match (
                    (temporary!(__tmp_43 = (GetBytesAvailable_166(state,) as u64)) as *const u64),
                    (temporary!(__tmp_45 = (RemainingSectionLength_174(state,) as u64))
                        as *const u64),
                ) {
                    (__tmp_42, __tmp_44) => {
                        let __a: *const _ = (__tmp_42);
                        let __b: *const _ = (__tmp_44);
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
            }) as usize);
            let mut available_in: usize = available_bytes;
            let mut next_in: *const u8 = (*state).data.offset(((*state).pos) as isize);
            let mut available_out: usize = 0_usize;
            let mut result: BrotliDecoderResult = BrotliDecoderDecompressStream(
                ((*ms).brotli),
                (&mut available_in as *mut usize),
                (&mut next_in as *mut *const u8),
                (&mut available_out as *mut usize),
                (std::ptr::null_mut()),
                (std::ptr::null_mut()),
            );
            if ((result as i32) == ((BROTLI_DECODER_RESULT_ERROR) as i32)) {
                return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            let mut chunk_size: usize = 0_usize;
            let mut chunk_data: *const u8 =
                BrotliDecoderTakeOutput(((*ms).brotli), (&mut chunk_size as *mut usize));
            (*ms).decompressed_size = ((*ms).decompressed_size).wrapping_add(chunk_size);
            if (((*ms).decompressed_size) > ((*ms).metadata_size)) {
                return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            let mut consumed_bytes: usize = (available_bytes).wrapping_sub(available_in);
            SkipBytes_165(state, consumed_bytes);
            let mut chunk_ok: bool = ProcessMetaData_149(chunk_data, chunk_size, (ms), jpg);
            if !(chunk_ok) {
                return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            if ((result as i32) == ((BROTLI_DECODER_RESULT_SUCCESS) as i32)) {
                if ((RemainingSectionLength_174(state)) != (0_usize)) {
                    return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                if (((*ms).decompressed_size) != ((*ms).metadata_size)) {
                    return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                if !(brunsli_internal_dec_MetadataState::CanFinish(LvalueRef::bind(&raw mut (*ms))))
                {
                    return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_OK);
            }
            if ((result as i32) == ((BROTLI_DECODER_RESULT_NEEDS_MORE_OUTPUT) as i32)) {
                continue 'loop_;
            }
            if !((result as i32) == ((BROTLI_DECODER_RESULT_NEEDS_MORE_INPUT) as i32)) {
                BrunsliDumpAndAbort_79(
                    c"brunsli_decode.cc".as_ptr(),
                    1352,
                    c"DecodeMetaDataSection".as_ptr(),
                );
                'loop_: while true {}
            };
            if ((RemainingSectionLength_174(state)) == (0_usize)) {
                return finish_decompression.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
    }
    {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1361,
            c"DecodeMetaDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR;
}
pub unsafe fn CheckBoundary_181(
    mut state: *mut brunsli_internal_dec_State,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_BrunsliStatus {
    if ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        let mut last: bool =
            ((RemainingSectionLength_174(state)) <= (GetBytesAvailable_166(state)));
        return if last {
            brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
        } else {
            brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA
        };
    } else {
        return result;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn PrepareBitReader_182(
    mut br: *mut brunsli_BrunsliBitReader,
    mut state: *mut brunsli_internal_dec_State,
) {
    let mut chunk_len: usize = (({
        temporary!(__tmp_47: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_49: u64 = ZeroInitialization::zero_init());
        (*match (
            (temporary!(__tmp_47 = (GetBytesAvailable_166(state,) as u64)) as *const u64),
            (temporary!(__tmp_49 = (RemainingSectionLength_174(state,) as u64)) as *const u64),
        ) {
            (__tmp_46, __tmp_48) => {
                let __a: *const _ = (__tmp_46);
                let __b: *const _ = (__tmp_48);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        })
    }) as usize);
    BrunsliBitReaderResume_128(br, (*state).data.offset(((*state).pos) as isize), chunk_len);
    if !(BrunsliBitReaderIsHealthy_132(br)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1384,
            c"PrepareBitReader".as_ptr(),
        );
        'loop_: while true {}
    };
}
pub unsafe fn SuspendBitReader_183(
    mut br: *mut brunsli_BrunsliBitReader,
    mut state: *mut brunsli_internal_dec_State,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_BrunsliStatus {
    let mut chunk_len: usize = (({
        temporary!(__tmp_51: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_53: u64 = ZeroInitialization::zero_init());
        (*match (
            (temporary!(__tmp_51 = (GetBytesAvailable_166(state,) as u64)) as *const u64),
            (temporary!(__tmp_53 = (RemainingSectionLength_174(state,) as u64)) as *const u64),
        ) {
            (__tmp_50, __tmp_52) => {
                let __a: *const _ = (__tmp_50);
                let __b: *const _ = (__tmp_52);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            }
        })
    }) as usize);
    let mut unused_bytes: usize = BrunsliBitReaderSuspend_130(br);
    let mut consumed_bytes: usize = (chunk_len).wrapping_sub(unused_bytes);
    SkipBytes_165(state, consumed_bytes);
    result = CheckBoundary_181(state, result);
    if !((BrunsliBitReaderIsHealthy_132(br))
        || (((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32))
            && ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))))
    {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1401,
            c"SuspendBitReader".as_ptr(),
        );
        'loop_: while true {}
    };
    return result;
}
pub unsafe fn DecodeJPEGInternalsSection_184(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let js: *mut brunsli_internal_dec_JpegInternalsState = &mut (*s).internals;
    let mut br: *mut brunsli_BrunsliBitReader = (&mut (*js).br as *mut brunsli_BrunsliBitReader);
    if (((*js).stage as i32) == (brunsli_internal_dec_JpegInternalsState_Stage_INIT as i32)) {
        BrunsliBitReaderInit_127(br);
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_MARKERS;
    }
    PrepareBitReader_182(br, state);
    let suspend_bit_reader: FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus> = lambda!(
        {
            let br: *mut *mut brunsli_BrunsliBitReader = &mut br;
            let state: *mut *mut brunsli_internal_dec_State = &mut state;
        },
        |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
            return SuspendBitReader_183((*br), (*state), result);
        }
    );
    if (((*js).stage as i32) == (brunsli_internal_dec_JpegInternalsState_Stage_READ_MARKERS as i32))
    {
        'loop_: while true {
            if !(BrunsliBitReaderCanRead_134(br, 6_usize)) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
            }
            let mut marker: u8 =
                (((192_u32).wrapping_add(BrunsliBitReaderRead_126(br, 6_u32))) as u8);
            CxxVector::push_back(
                (&mut (*jpg).marker_order).bind_lvalue(),
                (&mut marker).bind_lvalue_const(),
            );
            if ((marker as i32) == (196)) {
                (*js).dht_count.prefix_inc();
            }
            if ((marker as i32) == (221)) {
                (*js).have_dri = true;
            }
            if ((marker as i32) == (218)) {
                (*js).num_scans.prefix_inc();
            }
            if ((marker as i32) == (217)) {
                break;
            }
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_DRI;
    }
    if (((*js).stage as i32) == (brunsli_internal_dec_JpegInternalsState_Stage_READ_DRI as i32)) {
        if (*js).have_dri {
            if !(BrunsliBitReaderCanRead_134(br, 16_usize)) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
            }
            (*jpg).restart_interval = (BrunsliBitReaderRead_126(br, 16_u32) as i32);
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST;
    }
    if ((((*js).stage as i32)
        & (brunsli_internal_dec_JpegInternalsState_Stage_DECODE_HUFFMAN_MASK as i32))
        != 0)
    {
        let mut status: brunsli_BrunsliStatus = DecodeHuffmanCode_150(state, jpg);
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return suspend_bit_reader.call(status);
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_PREPARE_READ_SCANS;
    }
    if (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_PREPARE_READ_SCANS as i32))
    {
        if (((*js).dht_count) != ((*js).terminal_huffman_code_count)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid number of DHT markers\n",
            );
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        if (((*js).num_scans) > (0_usize)) {
            CxxVector::resize((&mut (*jpg).scan_info).bind_lvalue(), ((*js).num_scans));
            (*js).i = 0_usize;
            (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON;
        } else {
            (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT;
        }
    }
    if ((((*js).stage as i32)
        & (brunsli_internal_dec_JpegInternalsState_Stage_DECODE_SCAN_MASK as i32))
        != 0)
    {
        let mut status: brunsli_BrunsliStatus = DecodeScanInfo_151(state, jpg);
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return suspend_bit_reader.call(status);
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT;
    }
    if (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT as i32))
    {
        if !(BrunsliBitReaderCanRead_134(br, 2_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        let mut num_quant_tables: i32 =
            (((BrunsliBitReaderRead_126(br, 2_u32)).wrapping_add(1_u32)) as i32);
        CxxVector::resize(
            (&mut (*jpg).quant).bind_lvalue(),
            (num_quant_tables as usize),
        );
        (*js).i = 0_usize;
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_QUANT;
    }
    'loop_: while (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_QUANT as i32))
    {
        if (((*js).i) >= (CxxVector::size((&mut (*jpg).quant).bind_lvalue_const()))) {
            (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID_SCHEME;
            break;
        }
        if !(BrunsliBitReaderCanRead_134(br, 7_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        let mut q: *mut brunsli_JPEGQuantTable =
            (&mut (*CxxVector::element((&mut (*jpg).quant).bind_lvalue(), ((*js).i)))
                as *mut brunsli_JPEGQuantTable);
        (*q).index = (BrunsliBitReaderRead_126(br, 2_u32) as i32);
        (*q).is_last = (((*js).i)
            == ((CxxVector::size((&mut (*jpg).quant).bind_lvalue_const())).wrapping_sub(1_usize)))
            || (BrunsliBitReaderRead_126(br, 1_u32) != 0);
        (*q).precision = (BrunsliBitReaderRead_126(br, 4_u32) as i32);
        if (((*q).precision) > (1)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Invalid quantization table precision: {:}\n",
                (*q).precision,
            );
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*js).i.prefix_inc();
    }
    if (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID_SCHEME as i32))
    {
        if !(BrunsliBitReaderCanRead_134(br, 2_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        let mut comp_ids: i32 = (BrunsliBitReaderRead_126(br, 2_u32) as i32);
        if ((CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMinRequiredComponents_185))
                [(comp_ids) as usize]))
        {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Insufficient number of components for ColorId #{:}\n",
                comp_ids,
            );
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS;
        if ((comp_ids) == (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIds123_49))) {
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (0_usize))).id = 1;
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (1_usize))).id = 2;
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (2_usize))).id = 3;
        } else if ((comp_ids)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsGray_50)))
        {
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (0_usize))).id = 1;
        } else if ((comp_ids)
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsRGB_51)))
        {
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (0_usize))).id =
                (('R' as libc::c_char) as i32);
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (1_usize))).id =
                (('G' as libc::c_char) as i32);
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (2_usize))).id =
                (('B' as libc::c_char) as i32);
        } else {
            if !((comp_ids)
                == (*std::cell::LazyCell::force_mut(&mut *&raw mut kComponentIdsCustom_52)))
            {
                BrunsliDumpAndAbort_79(
                    c"brunsli_decode.cc".as_ptr(),
                    1529,
                    c"DecodeJPEGInternalsSection".as_ptr(),
                );
                'loop_: while true {}
            };
            (*js).i = 0_usize;
            (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID;
        }
    }
    if (((*js).stage as i32) == (brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID as i32))
    {
        'loop_: while (((*js).i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const())))
        {
            if !(BrunsliBitReaderCanRead_134(br, 8_usize)) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
            }
            (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), ((*js).i))).id =
                (BrunsliBitReaderRead_126(br, 8_u32) as i32);
            (*js).i.prefix_inc();
        }
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS;
    }
    if (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS as i32))
    {
        if !(DecodeLimitedVarint_146(
            (&mut (*js).varint as *mut brunsli_internal_dec_VarintState),
            br,
            4_usize,
        )) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        (*js).num_padding_bits = (*js).varint.value;
        (*jpg).has_zero_padding_bit = (((*js).num_padding_bits) > (0_usize));
        if (((*js).num_padding_bits) > (PaddingBitsLimit_17(LvalueRef::bind(&(*jpg))) as usize)) {
            write!(
                (*libcc2rs::cerr_unsafe()),
                "Suspicious number of padding bits {:}\n",
                (*js).num_padding_bits,
            );
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*js).i = 0_usize;
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_READ_PADDING_BITS;
    }
    if (((*js).stage as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_PADDING_BITS as i32))
    {
        'loop_: while (((*js).i) < ((*js).num_padding_bits)) {
            if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
            }
            CxxVector::emplace_back(
                (&mut (*jpg).padding_bits).bind_lvalue(),
                (BrunsliBitReaderRead_126(br, 1_u32) as i32),
            );
            (*js).i.prefix_inc();
        }
        suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_OK);
        BrunsliBitReaderFinish_131(br);
        if !(BrunsliBitReaderIsHealthy_132(br)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        (*js).i = 0_usize;
        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS;
    } else {
        suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_OK);
    }
    'loop_: while true {
        switch!(match ((*js).stage as i32) {
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS as i32) =>
            {
                {
                    if (((*js).i)
                        >= (CxxVector::size((&mut (*jpg).marker_order).bind_lvalue_const())))
                    {
                        (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_DONE;
                    } else if (((*CxxVector::element(
                        (&mut (*jpg).marker_order).bind_lvalue(),
                        ((*js).i),
                    )) as i32)
                        == (255))
                    {
                        (*js).stage =
                            brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_LENGTH;
                    } else {
                        (*js).i.prefix_inc();
                    }
                    continue 'loop_;
                }
            }
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_LENGTH
                    as i32) =>
            {
                {
                    let mut status: brunsli_BrunsliStatus =
                        DecodeBase128_168(state, (&mut (*js).intermarker_length as *mut usize));
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return CheckBoundary_181(state, status);
                    }
                    if (((*js).intermarker_length) > (RemainingSectionLength_174(state))) {
                        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                    }
                    CxxVector::emplace_back((&mut (*jpg).inter_marker_data).bind_lvalue(), ());
                    (*js).stage =
                        brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_DATA;
                    continue 'loop_;
                }
            }
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_DATA as i32) =>
            {
                {
                    let dest: *mut CxxVector<u8> =
                        &mut *CxxVector::back((&mut (*jpg).inter_marker_data).bind_lvalue());
                    let mut piece_limit: usize = (((*js).intermarker_length as u64)
                        .wrapping_sub((CxxVector::size((dest).bind_lvalue_const()) as u64))
                        as usize);
                    let mut piece_size: usize = (({
                        temporary!(__tmp_55: u64 = ZeroInitialization::zero_init());
                        temporary!(__tmp_56: u64 = ZeroInitialization::zero_init());
                        {
                            temporary!(__tmp_56 = (piece_limit as u64));
                            (*match (
                                (temporary!(__tmp_55 = (GetBytesAvailable_166(state,) as u64))
                                    as *const u64),
                            ) {
                                (__tmp_54,) => {
                                    let __a: *const _ = (&mut __tmp_56);
                                    let __b: *const _ = (__tmp_54);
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
                        }
                    }) as usize);
                    Append_72(
                        (dest),
                        (*state).data.offset(((*state).pos) as isize),
                        piece_size,
                    );
                    SkipBytes_165(state, piece_size);
                    if ((CxxVector::size((dest).bind_lvalue_const())) < ((*js).intermarker_length))
                    {
                        if !((GetBytesAvailable_166(state)) == (0_usize)) {
                            BrunsliDumpAndAbort_79(
                                c"brunsli_decode.cc".as_ptr(),
                                1613,
                                c"DecodeJPEGInternalsSection".as_ptr(),
                            );
                            'loop_: while true {}
                        };
                        if !((RemainingSectionLength_174(state)) > (0_usize)) {
                            BrunsliDumpAndAbort_79(
                                c"brunsli_decode.cc".as_ptr(),
                                1614,
                                c"DecodeJPEGInternalsSection".as_ptr(),
                            );
                            'loop_: while true {}
                        };
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    (*js).i.prefix_inc();
                    (*js).stage = brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS;
                    continue 'loop_;
                }
            }
            _ => {
                {}
            }
        });
        break;
    }
    if !(IsAtSectionBoundary_175(state)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn DecodeQuantDataSection_186(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let qs: *mut brunsli_internal_dec_QuantDataState = &mut (*s).quant;
    let mut br: *mut brunsli_BrunsliBitReader = (&mut (*qs).br as *mut brunsli_BrunsliBitReader);
    if (((*qs).stage as i32) == (brunsli_internal_dec_QuantDataState_Stage_INIT as i32)) {
        BrunsliBitReaderInit_127(br);
        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_NUM_QUANT;
    }
    PrepareBitReader_182(br, state);
    let suspend_bit_reader: FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus> = lambda!(
        {
            let br: *mut *mut brunsli_BrunsliBitReader = &mut br;
            let state: *mut *mut brunsli_internal_dec_State = &mut state;
        },
        |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
            return SuspendBitReader_183((*br), (*state), result);
        }
    );
    if (((*qs).stage as i32) == (brunsli_internal_dec_QuantDataState_Stage_READ_NUM_QUANT as i32)) {
        if !(BrunsliBitReaderCanRead_134(br, 2_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        let mut num_quant_tables: usize =
            (((BrunsliBitReaderRead_126(br, 2_u32)).wrapping_add(1_u32)) as usize);
        if ((CxxVector::size((&mut (*jpg).quant).bind_lvalue_const())) != (num_quant_tables)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        CxxVector::resize(
            (&mut (*qs).predictor).bind_lvalue(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize),
        );
        (*qs).i = 0_usize;
        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_STOCK;
    }
    'loop_: while true {
        switch!(match ((*qs).stage as i32) {
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_STOCK as i32) => {
                {
                    if (((*qs).i) >= (CxxVector::size((&mut (*jpg).quant).bind_lvalue_const()))) {
                        {
                            temporary!(__tmp_57: CxxVector<u8> = ZeroInitialization::zero_init());
                            Swappable::swap(
                                (temporary!(
                                    __tmp_57,
                                    Constructor::construct((&raw mut __tmp_57), ())
                                ))
                                .bind_lvalue(),
                                (&mut (*qs).predictor).bind_lvalue(),
                            )
                        };
                        (*qs).i = 0_usize;
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_QUANT_IDX;
                        continue 'loop_;
                    }
                    if !(BrunsliBitReaderCanRead_134(br, 4_usize)) {
                        return suspend_bit_reader
                            .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    (*qs).data_precision = 0_u8;
                    let mut is_short: bool = !(BrunsliBitReaderRead_126(br, 1_u32) != 0);
                    if is_short {
                        let short_code: usize = (BrunsliBitReaderRead_126(br, 3_u32) as usize);
                        let mut table: *mut i32 =
                            ((*CxxVector::element((&mut (*jpg).quant).bind_lvalue(), ((*qs).i)))
                                .values)
                                .as_mut_ptr();
                        let mut selector: usize =
                            (if (((*qs).i) > (0_usize)) { 1 } else { 0 } as usize);
                        {
                            let mut k: usize = 0_usize;
                            'loop_: while ((k)
                                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                    as usize))
                            {
                                'for_body: {
                                    (*table.offset((k) as isize)) =
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut kStockQuantizationTables_48,
                                        ))[(selector)][(short_code)][(k)]
                                            as i32);
                                }
                                k.prefix_inc();
                            }
                        }
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_UPDATE;
                    } else {
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_Q_FACTOR;
                    }
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_Q_FACTOR as i32) => {
                {
                    if !(BrunsliBitReaderCanRead_134(br, 6_usize)) {
                        return suspend_bit_reader
                            .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    let q_factor: u32 = BrunsliBitReaderRead_126(br, 6_u32);
                    ({
                        let _is_chroma: bool = (((*qs).i) > (0_usize));
                        let _dst: *mut u8 = CxxVector::data((&mut (*qs).predictor).bind_lvalue());
                        FillQuantMatrix_118(_is_chroma, q_factor, _dst)
                    });
                    (*qs).j = 0_usize;
                    (*qs).delta = 0;
                    (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO;
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO as i32) => {
                {
                    if (((*qs).j)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize))
                    {
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_UPDATE;
                        continue 'loop_;
                    }
                    if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                        return suspend_bit_reader
                            .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_SIGN;
                    } else {
                        (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF;
                    }
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_SIGN as i32) => {
                {
                    if !(BrunsliBitReaderCanRead_134(br, 1_usize)) {
                        return suspend_bit_reader
                            .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    (*qs).sign = if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
                        -1_i32
                    } else {
                        1
                    };
                    (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_DIFF;
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF as i32) => {
                {
                    if !(DecodeVarint_144(
                        (&mut (*qs).vs as *mut brunsli_internal_dec_VarintState),
                        br,
                        16_usize,
                    )) {
                        return suspend_bit_reader
                            .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    let mut diff: i32 = (((*qs).vs.value as i32) + (1));
                    (*qs).delta += (((*qs).sign) * (diff));
                    (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF;
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF as i32) => {
                {
                    let k: i32 =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [((*qs).j)] as i32);
                    let quant_value: i32 =
                        (((*CxxVector::element((&mut (*qs).predictor).bind_lvalue(), (k as usize)))
                            as i32)
                            + ((*qs).delta));
                    (*CxxVector::element((&mut (&mut (*jpg)).quant).bind_lvalue(), ((*qs).i)))
                        .values[(k as usize)] = quant_value;
                    if ((quant_value) <= (0)) {
                        return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    if ((quant_value) >= (256)) {
                        (*qs).data_precision = 1_u8;
                    }
                    if ((quant_value) >= (65536)) {
                        return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*qs).j.prefix_inc();
                    (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO;
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_UPDATE as i32) => {
                {
                    if (((*CxxVector::element((&mut (*jpg).quant).bind_lvalue(), ((*qs).i)))
                        .precision)
                        < ((*qs).data_precision as i32))
                    {
                        return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*qs).i.prefix_inc();
                    (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_READ_STOCK;
                    continue 'loop_;
                }
            }
            _ => {
                {}
            }
        });
        break;
    }
    'loop_: while (((*qs).stage as i32)
        == (brunsli_internal_dec_QuantDataState_Stage_READ_QUANT_IDX as i32))
    {
        if (((*qs).i) >= (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            (*qs).stage = brunsli_internal_dec_QuantDataState_Stage_FINISH;
            continue 'loop_;
        }
        let mut c: *mut brunsli_JPEGComponent =
            (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), ((*qs).i)))
                as *mut brunsli_JPEGComponent);
        if !(BrunsliBitReaderCanRead_134(br, 2_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        (*c).quant_idx = (BrunsliBitReaderRead_126(br, 2_u32) as u8);
        if (((*c).quant_idx as usize) >= (CxxVector::size((&mut (*jpg).quant).bind_lvalue_const())))
        {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*qs).i.prefix_inc();
    }
    if !(((*qs).stage as i32) == (brunsli_internal_dec_QuantDataState_Stage_FINISH as i32)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1787,
            c"DecodeQuantDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_OK);
    BrunsliBitReaderFinish_131(br);
    if !(BrunsliBitReaderIsHealthy_132(br)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !(IsAtSectionBoundary_175(state)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn DecodeHistogramDataSection_187(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let hs: *mut brunsli_internal_dec_HistogramDataState = &mut (*s).histogram;
    let mut br: *mut brunsli_BrunsliBitReader = (&mut (*hs).br as *mut brunsli_BrunsliBitReader);
    if (((*hs).stage as i32) == (brunsli_internal_dec_HistogramDataState_Stage_INIT as i32)) {
        BrunsliBitReaderInit_127(br);
        if !(!(CxxVector::empty((&mut (*jpg).components).bind_lvalue_const()))) {
            BrunsliDumpAndAbort_79(
                c"brunsli_decode.cc".as_ptr(),
                1802,
                c"DecodeHistogramDataSection".as_ptr(),
            );
            'loop_: while true {}
        };
        (*s).num_contexts = CxxVector::size((&mut (*jpg).components).bind_lvalue_const());
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_SCHEME;
        brunsli_Arena_brunsli_HuffmanCode_::reserve(
            LvalueRef::bind(&raw mut (*hs).arena),
            648_usize,
        );
    }
    PrepareBitReader_182(br, state);
    if ((RemainingSectionLength_174(state)) <= (GetBytesAvailable_166(state))) {
        BrunsliBitReaderSetOptimistic_133(br);
    }
    let suspend_bit_reader: FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus> = lambda!(
        {
            let br: *mut *mut brunsli_BrunsliBitReader = &mut br;
            let state: *mut *mut brunsli_internal_dec_State = &mut state;
        },
        |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
            return SuspendBitReader_183((*br), (*state), result);
        }
    );
    if (((*hs).stage as i32) == (brunsli_internal_dec_HistogramDataState_Stage_READ_SCHEME as i32))
    {
        let num_components: usize = CxxVector::size((&mut (*jpg).components).bind_lvalue_const());
        if !((num_components) <= (4_usize)) {
            BrunsliDumpAndAbort_79(
                c"brunsli_decode.cc".as_ptr(),
                1822,
                c"DecodeHistogramDataSection".as_ptr(),
            );
            'loop_: while true {}
        };
        if !(BrunsliBitReaderCanRead_134(br, (3_usize).wrapping_mul(num_components))) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (num_components)) {
                'for_body: {
                    let mut scheme: usize = (BrunsliBitReaderRead_126(br, 3_u32) as usize);
                    if ((scheme)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumSchemes_91))
                            as usize))
                    {
                        return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    let m: *mut brunsli_internal_dec_ComponentMeta =
                        &mut (*CxxVector::element((&mut (*state).meta).bind_lvalue(), (i)));
                    (*m).context_bits = scheme;
                    (*m).context_offset = (*s).num_contexts;
                    (*s).num_contexts = ((*s).num_contexts).wrapping_add(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumNonzeroContextSkip_94))
                            [(scheme)] as usize),
                    );
                }
                i.prefix_inc();
            }
        }
        if !(BrunsliBitReaderIsHealthy_132(br)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_NUM_HISTOGRAMS;
    }
    if (((*hs).stage as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_NUM_HISTOGRAMS as i32))
    {
        if !(BrunsliBitReaderCanRead_134(br, 11_usize)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        (*s).num_histograms = (((DecodeVarLenUint8_143(br)).wrapping_add(1_u32)) as usize);
        if !(BrunsliBitReaderIsHealthy_132(br)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        if (*s).shallow_histograms {
            (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_SKIP_CONTENT;
        } else {
            CxxVector::resize(
                (&mut (*s).context_map_).bind_lvalue(),
                (((*s).num_contexts).wrapping_mul(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83)),
                )),
            );
            (*state).context_map =
                (CxxVector::data((&mut (*s).context_map_).bind_lvalue())).cast_const();
            CxxVector::resize(
                (&mut (*s).entropy_codes_).bind_lvalue(),
                ((*s).num_histograms),
            );
            (*state).entropy_codes =
                (CxxVector::data((&mut (*s).entropy_codes_).bind_lvalue())).cast_const();
            if (((*s).num_histograms) > (1_usize)) {
                (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP_CODE;
            } else {
                (*hs).i = 0_usize;
                CxxVector::resize(
                    (&mut (*hs).counts).bind_lvalue(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCoeffAlphabetSize_136))
                        as usize),
                );
                (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS;
            }
        }
    }
    if (((*hs).stage as i32) == (brunsli_internal_dec_HistogramDataState_Stage_SKIP_CONTENT as i32))
    {
        suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_OK);
        if !(BrunsliBitReaderIsHealthy_132(br)) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        ({
            let _state: *mut brunsli_internal_dec_State = state;
            let _len: usize = RemainingSectionLength_174(state);
            SkipAvailableBytes_167(_state, _len)
        });
        if !(IsAtSectionBoundary_175(state)) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_DONE;
    }
    if (((*hs).stage as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP_CODE as i32))
    {
        if !(BrunsliBitReaderCanRead_134(
            br,
            (207_usize).wrapping_add(((*s).num_histograms).wrapping_mul(8_usize)),
        )) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        (*hs).max_run_length_prefix = 0_usize;
        let mut use_rle_for_zeros: bool = !(!(BrunsliBitReaderRead_126(br, 1_u32) != 0));
        if use_rle_for_zeros {
            (*hs).max_run_length_prefix =
                (((BrunsliBitReaderRead_126(br, 4_u32)).wrapping_add(1_u32)) as usize);
        }
        let mut alphabet_size: usize =
            ((*s).num_histograms).wrapping_add((*hs).max_run_length_prefix);
        {
            let mut __tmp_58 = {
                {
                    let __p: *mut brunsli_HuffmanDecodingData =
                        Box::leak(Box::new(<brunsli_HuffmanDecodingData>::zero_init()));
                    brunsli_HuffmanDecodingData::constructor_1(__p);
                    __p
                }
            };
            ((*hs).entropy) = if (__tmp_58).is_null() {
                None
            } else {
                Some(Box::from_raw((__tmp_58)))
            }
        };
        if !({
            let _arena: *mut brunsli_Arena_brunsli_HuffmanCode_ =
                (&mut (*hs).arena as *mut brunsli_Arena_brunsli_HuffmanCode_);
            brunsli_HuffmanDecodingData::ReadFromBitStream(
                LvalueRef::bind(
                    &raw mut (*((*hs).entropy)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const brunsli_HuffmanDecodingData
                                as *mut brunsli_HuffmanDecodingData
                        })),
                ),
                alphabet_size,
                br,
                _arena,
            )
        }) {
            return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
        }
        (*hs).i = 0_usize;
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP;
    }
    if (((*hs).stage as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP as i32))
    {
        let mut status: brunsli_BrunsliStatus = ({
            let _entropy: *const brunsli_HuffmanDecodingData = &(*((*hs).entropy)
                .as_deref()
                .map_or(::std::ptr::null_mut(), |v| {
                    v as *const brunsli_HuffmanDecodingData as *mut brunsli_HuffmanDecodingData
                }));
            let _max_run_length_prefix: usize = (*hs).max_run_length_prefix;
            let _index: *mut usize = (&mut (*hs).i as *mut usize);
            DecodeContextMap_188(
                LvalueRef::bind(_entropy),
                _max_run_length_prefix,
                _index,
                (&mut (*s).context_map_ as *mut CxxVector<u8>),
                br,
            )
        });
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return suspend_bit_reader.call(status);
        }
        (*hs).i = 0_usize;
        CxxVector::resize(
            (&mut (*hs).counts).bind_lvalue(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCoeffAlphabetSize_136)) as usize),
        );
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS;
    }
    if (((*hs).stage as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS as i32))
    {
        'loop_: while (((*hs).i) < ((*s).num_histograms)) {
            if !(BrunsliBitReaderCanRead_134(
                br,
                (((9)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCoeffAlphabetSize_136))
                        * (11))) as usize),
            )) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
            }
            if !(ReadHistogram_189(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut BRUNSLI_ANS_LOG_TAB_SIZE_0))
                    as u32),
                (&mut (*hs).counts as *mut CxxVector<u32>),
                br,
            )) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            if !({
                let _counts: *const CxxVector<u32> = &(*hs).counts;
                brunsli_ANSDecodingData::Init(
                    LvalueRef::bind(
                        &raw mut (*CxxVector::element(
                            (&mut (*s).entropy_codes_).bind_lvalue(),
                            ((*hs).i),
                        )),
                    ),
                    LvalueRef::bind(_counts),
                )
            }) {
                return suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
            (*hs).i.prefix_inc();
        }
        ((*hs).entropy) = None;
        {
            temporary!(__tmp_59: CxxVector<u32> = ZeroInitialization::zero_init());
            Swappable::swap(
                (temporary!(__tmp_59, Constructor::construct((&raw mut __tmp_59), ())))
                    .bind_lvalue(),
                (&mut (*hs).counts).bind_lvalue(),
            )
        };
        suspend_bit_reader.call(brunsli_BrunsliStatus_BRUNSLI_OK);
        BrunsliBitReaderFinish_131(br);
        if !(BrunsliBitReaderIsHealthy_132(br)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        if !(IsAtSectionBoundary_175(state)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        (*hs).stage = brunsli_internal_dec_HistogramDataState_Stage_DONE;
    }
    brunsli_Arena_brunsli_HuffmanCode_::reset(LvalueRef::bind(&raw mut (*hs).arena));
    if !(((*hs).stage as i32) == (brunsli_internal_dec_HistogramDataState_Stage_DONE as i32)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1925,
            c"DecodeHistogramDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub unsafe fn DecodeDCDataSection_190(
    mut state: *mut brunsli_internal_dec_State,
) -> brunsli_BrunsliStatus {
    let mut available: usize = ((GetBytesAvailable_166(state)) & (!1 as usize));
    let mut limit: usize = RemainingSectionLength_174(state);
    if !(((limit) & (1_usize)) == (0_usize)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1932,
            c"DecodeDCDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut chunk_len: usize = {
        temporary!(__tmp_60: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_61: u64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_60 = (available as u64));
            temporary!(__tmp_61 = (limit as u64));
            (*{
                let __a: *const _ = (&mut __tmp_60);
                let __b: *const _ = (&mut __tmp_61);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    let mut is_last_chunk: bool = ((chunk_len) == (limit));
    object!(
        in_,
        brunsli_WordSource::constructor_1(
            (*state).data.offset(((*state).pos) as isize),
            chunk_len,
            is_last_chunk
        )
    );
    let mut status: brunsli_BrunsliStatus =
        DecodeDC_157(state, (&mut in_ as *mut brunsli_WordSource));
    if !(((in_.pos_) & (1_usize)) == (0_usize)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1941,
            c"DecodeDCDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    if in_.error_ {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !((in_.pos_) <= (chunk_len)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1943,
            c"DecodeDCDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    SkipBytes_165(state, in_.pos_);
    if is_last_chunk {
        if !((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            BrunsliDumpAndAbort_79(
                c"brunsli_decode.cc".as_ptr(),
                1946,
                c"DecodeDCDataSection".as_ptr(),
            );
            'loop_: while true {}
        };
        if !(IsAtSectionBoundary_175(state)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
    }
    return status;
}
pub unsafe fn DecodeACDataSection_191(
    mut state: *mut brunsli_internal_dec_State,
) -> brunsli_BrunsliStatus {
    let mut available: usize = ((GetBytesAvailable_166(state)) & (!1 as usize));
    let mut limit: usize = RemainingSectionLength_174(state);
    if !(((limit) & (1_usize)) == (0_usize)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1955,
            c"DecodeACDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut chunk_len: usize = {
        temporary!(__tmp_62: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_63: u64 = ZeroInitialization::zero_init());
        (({
            temporary!(__tmp_62 = (available as u64));
            temporary!(__tmp_63 = (limit as u64));
            (*{
                let __a: *const _ = (&mut __tmp_62);
                let __b: *const _ = (&mut __tmp_63);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    let mut is_last_chunk: bool = ((chunk_len) == (limit));
    object!(
        in_,
        brunsli_WordSource::constructor_1(
            (*state).data.offset(((*state).pos) as isize),
            chunk_len,
            is_last_chunk
        )
    );
    let mut status: brunsli_BrunsliStatus =
        DecodeAC_160(state, (&mut in_ as *mut brunsli_WordSource));
    if !(((in_.pos_) & (1_usize)) == (0_usize)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1964,
            c"DecodeACDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    if in_.error_ {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !((in_.pos_) <= (chunk_len)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            1966,
            c"DecodeACDataSection".as_ptr(),
        );
        'loop_: while true {}
    };
    SkipBytes_165(state, in_.pos_);
    if is_last_chunk {
        if !((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            BrunsliDumpAndAbort_79(
                c"brunsli_decode.cc".as_ptr(),
                1969,
                c"DecodeACDataSection".as_ptr(),
            );
            'loop_: while true {}
        };
        if !(IsAtSectionBoundary_175(state)) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
    }
    return status;
}
pub unsafe fn DecodeOriginalJpg_192(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let fs: *mut brunsli_internal_dec_FallbackState = &mut (*s).fallback;
    'loop_: while (((*fs).stage) != (brunsli_internal_dec_FallbackState_Stage_DONE as usize)) {
        'switch: {
            match { (*fs).stage } {
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus = ReadTag_170(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    if (((*s).section.tag)
                        != ((*std::cell::LazyCell::force_mut(
                            &mut *&raw mut kBrunsliOriginalJpgTag_38,
                        )) as usize))
                        || (!((*s).section.is_section))
                    {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*fs).stage = (brunsli_internal_dec_FallbackState_Stage_ENTER_SECTION as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_ENTER_SECTION as usize) => {
                    let mut status: brunsli_BrunsliStatus = EnterSection_171(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    (*jpg).original_jpg_size = (*s).section.remaining;
                    if (((*jpg).original_jpg_size) == (0_usize)) {
                        (*jpg).original_jpg = std::ptr::null();
                        (*fs).stage = (brunsli_internal_dec_FallbackState_Stage_DONE as usize);
                        break 'switch;
                    }
                    (*fs).stage = (brunsli_internal_dec_FallbackState_Stage_READ_CONTENTS as usize);
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_READ_CONTENTS as usize) => {
                    let mut chunk_size: usize = GetBytesAvailable_166(state);
                    if ((chunk_size) == (0_usize)) {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                    }
                    let mut src: *const u8 = (*state).data.offset(((*state).pos) as isize);
                    if CxxVector::empty((&mut (*fs).storage).bind_lvalue_const()) {
                        if ((chunk_size) >= ((*jpg).original_jpg_size)) {
                            (*jpg).original_jpg = src;
                            SkipBytes_165(state, (*jpg).original_jpg_size);
                            (*fs).stage = (brunsli_internal_dec_FallbackState_Stage_DONE as usize);
                            break 'switch;
                        }
                    }
                    let mut remaining: usize = (((*jpg).original_jpg_size as u64).wrapping_sub(
                        (CxxVector::size((&mut (*fs).storage).bind_lvalue_const()) as u64),
                    ) as usize);
                    let mut to_copy: usize = {
                        temporary!(__tmp_64: u64 = ZeroInitialization::zero_init());
                        temporary!(__tmp_65: u64 = ZeroInitialization::zero_init());
                        (({
                            temporary!(__tmp_64 = (chunk_size as u64));
                            temporary!(__tmp_65 = (remaining as u64));
                            (*{
                                let __a: *const _ = (&mut __tmp_64);
                                let __b: *const _ = (&mut __tmp_65);
                                if LessThanComparable::is_less(
                                    __b.bind_lvalue_const(),
                                    __a.bind_lvalue_const(),
                                ) {
                                    __b
                                } else {
                                    __a
                                }
                            })
                        }) as usize)
                    };
                    {
                        temporary!(__tmp_66: *const u8 = ZeroInitialization::zero_init());
                        CxxVector::insert_iterators(
                            (&mut (*fs).storage).bind_lvalue(),
                            (&mut (CxxVector::end_const((&mut (*fs).storage).bind_lvalue_const())))
                                .bind_parameter_object(),
                            (temporary!(__tmp_66 = src)).bind_parameter_object(),
                            (&mut (src.offset((to_copy) as isize))).bind_parameter_object(),
                        )
                    };
                    SkipBytes_165(state, to_copy);
                    if ((CxxVector::size((&mut (*fs).storage).bind_lvalue_const()))
                        == ((*jpg).original_jpg_size))
                    {
                        (*jpg).original_jpg =
                            (CxxVector::data((&mut (*fs).storage).bind_lvalue())).cast_const();
                        (*fs).stage = (brunsli_internal_dec_FallbackState_Stage_DONE as usize);
                        break 'switch;
                    }
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
                }
                _ => {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR);
                }
            }
        };
    }
    LeaveSection_172((&mut (*s).section as *mut brunsli_internal_dec_SectionState));
    return brunsli_internal_dec_Stage_DONE;
}
pub unsafe fn ParseSection_193(
    mut state: *mut brunsli_internal_dec_State,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let sh: *mut brunsli_internal_dec_SectionHeaderState = &mut (*s).section_header;
    let mut result: brunsli_internal_dec_Stage = brunsli_internal_dec_Stage_ERROR;
    'loop_: while (((*sh).stage) != (brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize)) {
        'switch: {
            match { (*sh).stage } {
                __v if __v == (brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus = ReadTag_170(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
                        if HasSection_194(
                            (state).cast_const(),
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37))
                                as u32),
                        ) {
                            return brunsli_internal_dec_Stage_DONE;
                        }
                    }
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    if (*s).section.is_section {
                        (*sh).stage =
                            (brunsli_internal_dec_SectionHeaderState_Stage_ENTER_SECTION as usize);
                        continue 'loop_;
                    }
                    let tag_bit: u32 = ((1_u32) << ((*s).section.tag));
                    let is_known_section_tag: bool =
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownSectionTags_137))
                            & (tag_bit))
                            != 0);
                    if is_known_section_tag {
                        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                    }
                    (*sh).stage =
                        (brunsli_internal_dec_SectionHeaderState_Stage_READ_VALUE as usize);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_SectionHeaderState_Stage_READ_VALUE as usize) =>
                {
                    let mut sink: usize = 0_usize;
                    let mut status: brunsli_BrunsliStatus =
                        DecodeBase128_168(state, (&mut sink as *mut usize));
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    result = brunsli_internal_dec_Stage_SECTION;
                    (*sh).stage = (brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_SectionHeaderState_Stage_ENTER_SECTION as usize) =>
                {
                    let mut status: brunsli_BrunsliStatus = EnterSection_171(
                        state,
                        (&mut (*s).section as *mut brunsli_internal_dec_SectionState),
                    );
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return Fail_169(state, status);
                    }
                    result = brunsli_internal_dec_Stage_SECTION_BODY;
                    (*sh).stage = (brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize);
                    continue 'loop_;
                }
                _ => {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR);
                }
            }
        };
    }
    (*sh).stage = (brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG as usize);
    if !((result) != (brunsli_internal_dec_Stage_ERROR)) {
        BrunsliDumpAndAbort_79(
            c"brunsli_decode.cc".as_ptr(),
            2091,
            c"ParseSection".as_ptr(),
        );
        'loop_: while true {}
    };
    return result;
}
pub unsafe fn ProcessSection_195(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_internal_dec_Stage {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let tag_bit: i32 = (((1_u32) << ((*s).section.tag)) as i32);
    let is_known_section_tag: bool =
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut kKnownSectionTags_137))
            & (tag_bit as u32))
            != 0);
    let skip_section: bool =
        (!(is_known_section_tag)) || ((((*state).skip_tags) & (tag_bit as u32)) != 0);
    if skip_section {
        let mut to_skip: usize = (({
            temporary!(__tmp_68: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_70: u64 = ZeroInitialization::zero_init());
            (*match (
                (temporary!(__tmp_68 = (GetBytesAvailable_166(state,) as u64)) as *const u64),
                (temporary!(__tmp_70 = (RemainingSectionLength_174(state,) as u64)) as *const u64),
            ) {
                (__tmp_67, __tmp_69) => {
                    let __a: *const _ = (__tmp_67);
                    let __b: *const _ = (__tmp_69);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            })
        }) as usize);
        (*state).pos = ((*state).pos).wrapping_add(to_skip);
        if ((RemainingSectionLength_174(state)) != (0_usize)) {
            if !((GetBytesAvailable_166(state)) == (0_usize)) {
                BrunsliDumpAndAbort_79(
                    c"brunsli_decode.cc".as_ptr(),
                    2110,
                    c"ProcessSection".as_ptr(),
                );
                'loop_: while true {}
            };
            return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA);
        }
        return brunsli_internal_dec_Stage_SECTION;
    }
    'switch: {
        match { (*s).section.tag } {
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMetaDataTag_32))
                    as usize) =>
            {
                let mut status: brunsli_BrunsliStatus = DecodeMetaDataSection_180(state, jpg);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33))
                    as usize) =>
            {
                let mut status: brunsli_BrunsliStatus = DecodeJPEGInternalsSection_184(state, jpg);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliQuantDataTag_34))
                    as usize) =>
            {
                if !(HasSection_194(
                    (state).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33))
                        as u32),
                )) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                let mut status: brunsli_BrunsliStatus = DecodeQuantDataSection_186(state, jpg);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35))
                    as usize) =>
            {
                if !(HasSection_194(
                    (state).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliJPEGInternalsTag_33))
                        as u32),
                )) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                let mut status: brunsli_BrunsliStatus = DecodeHistogramDataSection_187(state, jpg);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36))
                    as usize) =>
            {
                if !(HasSection_194(
                    (state).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35))
                        as u32),
                )) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                if !(HasSection_194(
                    (state).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliQuantDataTag_34))
                        as u32),
                )) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                if (((RemainingSectionLength_174(state)) & (1_usize)) != (0_usize)) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                WarmupMeta_196(jpg, state);
                let mut status: brunsli_BrunsliStatus = DecodeDCDataSection_190(state);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            __v if __v
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37))
                    as usize) =>
            {
                if !(HasSection_194(
                    (state).cast_const(),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36)) as u32),
                )) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                if (((RemainingSectionLength_174(state)) & (1_usize)) != (0_usize)) {
                    return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                }
                WarmupMeta_196(jpg, state);
                let mut status: brunsli_BrunsliStatus = DecodeACDataSection_191(state);
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return Fail_169(state, status);
                }
                break 'switch;
            }
            _ => {
                return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
            }
        }
    };
    if !(IsAtSectionBoundary_175(state)) {
        return Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
    }
    if (((*s).section.tag)
        == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)) as usize))
    {
        return brunsli_internal_dec_Stage_DONE;
    }
    return brunsli_internal_dec_Stage_SECTION;
}
pub unsafe fn UpdateSubsamplingDerivatives_178(mut jpg: *mut brunsli_JPEGData) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                let mut c: *mut brunsli_JPEGComponent =
                    (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i)))
                        as *mut brunsli_JPEGComponent);
                (*jpg).max_h_samp_factor = (*{
                    let __a: *const _ = (&mut (*jpg).max_h_samp_factor);
                    let __b: *const _ = (&mut (*c).h_samp_factor);
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                });
                (*jpg).max_v_samp_factor = (*{
                    let __a: *const _ = (&mut (*jpg).max_v_samp_factor);
                    let __b: *const _ = (&mut (*c).v_samp_factor);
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
        DivCeil_142(_a, _b)
    });
    (*jpg).MCU_cols = ({
        let _a: i32 = (*jpg).width;
        let _b: i32 = (((*jpg).max_h_samp_factor) * (8));
        DivCeil_142(_a, _b)
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut (*jpg).components).bind_lvalue_const()))) {
            'for_body: {
                let mut c: *mut brunsli_JPEGComponent =
                    (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i)))
                        as *mut brunsli_JPEGComponent);
                (*c).width_in_blocks = ((((*jpg).MCU_cols) * ((*c).h_samp_factor)) as u32);
                (*c).height_in_blocks = ((((*jpg).MCU_rows) * ((*c).v_samp_factor)) as u32);
                if !(((*c).width_in_blocks) <= (8205_u32)) {
                    BrunsliDumpAndAbort_79(
                        c"brunsli_decode.cc".as_ptr(),
                        2211,
                        c"UpdateSubsamplingDerivatives".as_ptr(),
                    );
                    'loop_: while true {}
                };
                if !(((*c).height_in_blocks) <= (8205_u32)) {
                    BrunsliDumpAndAbort_79(
                        c"brunsli_decode.cc".as_ptr(),
                        2212,
                        c"UpdateSubsamplingDerivatives".as_ptr(),
                    );
                    'loop_: while true {}
                };
                let mut num_blocks: u32 =
                    ((*c).width_in_blocks).wrapping_mul((*c).height_in_blocks);
                if ((num_blocks as usize)
                    > (*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliMaxNumBlocks_18)))
                {
                    return false;
                }
                (*c).num_blocks = num_blocks;
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn PrepareMeta_179(
    mut jpg: *const brunsli_JPEGData,
    mut state: *mut brunsli_internal_dec_State,
) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let mut num_components: usize = CxxVector::size((&(*jpg).components).bind_lvalue_const());
    CxxVector::resize((&mut (*s).block_state_).bind_lvalue(), (num_components));
    let meta: *mut CxxVector<brunsli_internal_dec_ComponentMeta> = &mut (*state).meta;
    CxxVector::resize((meta).bind_lvalue(), (num_components));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_components)) {
            'for_body: {
                let c: *const brunsli_JPEGComponent =
                    &(*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)));
                let m: *mut brunsli_internal_dec_ComponentMeta =
                    &mut (*CxxVector::element((meta).bind_lvalue(), (i)));
                (*m).h_samp = (*c).h_samp_factor;
                (*m).v_samp = (*c).v_samp_factor;
                (*m).width_in_blocks = (((*jpg).MCU_cols) * ((*m).h_samp));
                (*m).height_in_blocks = (((*jpg).MCU_rows) * ((*m).v_samp));
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn WarmupMeta_196(
    mut jpg: *mut brunsli_JPEGData,
    mut state: *mut brunsli_internal_dec_State,
) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let meta: *mut CxxVector<brunsli_internal_dec_ComponentMeta> = &mut (*state).meta;
    let num_components: usize = CxxVector::size((meta).bind_lvalue_const());
    if !((*state).is_storage_allocated) {
        (*state).is_storage_allocated = true;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (num_components)) {
                'for_body: {
                    let mut num_blocks: usize =
                        ((((*CxxVector::element((meta).bind_lvalue(), (i))).width_in_blocks)
                            * ((*CxxVector::element((meta).bind_lvalue(), (i))).height_in_blocks))
                            as usize);
                    CxxVector::resize(
                        (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (i)))
                            .coeffs)
                            .bind_lvalue(),
                        ((num_blocks).wrapping_mul(
                            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                                as usize),
                        )),
                    );
                    CxxVector::resize(
                        (&mut *CxxVector::element((&mut (*s).block_state_).bind_lvalue(), (i)))
                            .bind_lvalue(),
                        (num_blocks),
                    );
                    (*CxxVector::element((meta).bind_lvalue(), (i))).block_state = CxxVector::data(
                        (&mut *CxxVector::element((&mut (*s).block_state_).bind_lvalue(), (i)))
                            .bind_lvalue(),
                    );
                }
                i.prefix_inc();
            }
        }
    }
    if !((*s).is_meta_warm) {
        (*s).is_meta_warm = true;
        {
            let mut c: usize = 0_usize;
            'loop_: while ((c) < (num_components)) {
                'for_body: {
                    let m: *mut brunsli_internal_dec_ComponentMeta =
                        &mut (*CxxVector::element((meta).bind_lvalue(), (c)));
                    let q: *const brunsli_JPEGQuantTable = &(*CxxVector::element(
                        (&mut (*jpg).quant).bind_lvalue(),
                        ((*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (c)))
                            .quant_idx as usize),
                    ));
                    (*m).ac_coeffs = CxxVector::data(
                        (&mut (*CxxVector::element((&mut (*jpg).components).bind_lvalue(), (c)))
                            .coeffs)
                            .bind_lvalue(),
                    );
                    (*m).ac_stride = (((*m).width_in_blocks)
                        * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)));
                    (*m).b_stride = (*m).width_in_blocks;
                    {
                        let mut __tmp_71 = { (((*m).quant).as_mut_ptr() as *mut ::libc::c_void) };
                        let mut __tmp_72 = { (((*q).values).as_ptr() as *const ::libc::c_void) };
                        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))
                            as usize)
                            .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                            != 0
                        {
                            ::std::ptr::copy_nonoverlapping((__tmp_72 ), (__tmp_71 ), (( ( (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize ) ) . wrapping_mul ( ( ::std::mem::size_of::<i32>() as usize ) ) ))
                        }
                        (__tmp_71)
                    };
                }
                c.prefix_inc();
            }
        }
    }
}
pub unsafe fn DoProcessJpeg_197(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    'loop_: while true {
        'switch: {
            match { (*state).stage } {
                __v if __v == brunsli_internal_dec_Stage_SIGNATURE => {
                    (*state).stage = VerifySignature_176(state);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_HEADER => {
                    (*state).stage = DecodeHeader_177(state, jpg);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_FALLBACK => {
                    (*state).stage = DecodeOriginalJpg_192(state, jpg);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_SECTION => {
                    (*state).stage = ParseSection_193(state);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_SECTION_BODY => {
                    (*state).stage = ProcessSection_195(state, jpg);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_DONE => {
                    if (((*state).pos) != ((*state).len)) {
                        (*state).stage = Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN);
                        break 'switch;
                    }
                    return brunsli_BrunsliStatus_BRUNSLI_OK;
                }
                __v if __v == brunsli_internal_dec_Stage_ERROR => {
                    return (*((*state).internal)
                        .as_deref()
                        .map_or(::std::ptr::null_mut(), |v| {
                            v as *const brunsli_internal_dec_InternalState
                                as *mut brunsli_internal_dec_InternalState
                        }))
                    .result;
                }
                _ => {
                    (*state).stage =
                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR);
                    break 'switch;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn ChargeBuffer_198(mut state: *mut brunsli_internal_dec_State) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let b: *mut brunsli_internal_dec_Buffer = &mut (*s).buffer;
    (*b).borrowed_len = 0_usize;
    (*b).external_data = (*state).data;
    (*b).external_pos = (*state).pos;
    (*b).external_len = (*state).len;
}
pub static mut kBufferMaxReadAhead_199: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 600_usize });
pub unsafe fn LoadInput_200(mut state: *mut brunsli_internal_dec_State) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let b: *mut brunsli_internal_dec_Buffer = &mut (*s).buffer;
    if (((*b).data_len) == (0_usize)) {
        (*state).data = (*b).external_data;
        (*state).pos = (*b).external_pos;
        (*state).len = (*b).external_len;
        return;
    }
    if !(((*b).data_len)
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199)))
    {
        BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2337, c"LoadInput".as_ptr());
        'loop_: while true {}
    };
    let mut available: usize = ((*b).external_len).wrapping_sub((*b).external_pos);
    {
        temporary!(__tmp_73: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_74: u64 = ZeroInitialization::zero_init());
        (*b).borrowed_len = (({
            temporary!(
                __tmp_73 =
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199))
                        as u64)
            );
            temporary!(__tmp_74 = (available as u64));
            (*{
                let __a: *const _ = (&mut __tmp_73);
                let __b: *const _ = (&mut __tmp_74);
                if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        }) as usize)
    };
    {
        let mut __tmp_75 = {
            (CxxVector::data((&mut (*b).data).bind_lvalue()).offset(((*b).data_len) as isize)
                as *mut ::libc::c_void)
        };
        let mut __tmp_76 =
            { ((*b).external_data.offset(((*b).external_pos) as isize) as *const ::libc::c_void) };
        let mut __tmp_77 = { (*b).borrowed_len };
        if (__tmp_77) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_76), (__tmp_75), (__tmp_77))
        }
        (__tmp_75)
    };
    (*state).data = (CxxVector::data((&mut (*b).data).bind_lvalue())).cast_const();
    (*state).pos = 0_usize;
    (*state).len = ((*b).data_len).wrapping_add((*b).borrowed_len);
}
pub unsafe fn UnloadInput_201(
    mut state: *mut brunsli_internal_dec_State,
    mut result: brunsli_BrunsliStatus,
) -> bool {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let b: *mut brunsli_internal_dec_Buffer = &mut (*s).buffer;
    if (((*state).data) == ((*b).external_data)) {
        (*b).external_pos = (*state).pos;
        if !(((*b).external_pos) <= ((*b).external_len)) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2364, c"UnloadInput".as_ptr());
            'loop_: while true {}
        };
        if ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            return true;
        }
        if !(((*b).data_len) == (0_usize)) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2366, c"UnloadInput".as_ptr());
            'loop_: while true {}
        };
        let mut available: usize = ((*b).external_len).wrapping_sub((*b).external_pos);
        if !((available)
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199)))
        {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2368, c"UnloadInput".as_ptr());
            'loop_: while true {}
        };
        if CxxVector::empty((&mut (*b).data).bind_lvalue_const()) {
            CxxVector::resize(
                (&mut (*b).data).bind_lvalue(),
                ((2_usize).wrapping_mul(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199)),
                )),
            );
        }
        (*b).data_len = available;
        {
            let mut __tmp_78 =
                { (CxxVector::data((&mut (*b).data).bind_lvalue()) as *mut ::libc::c_void) };
            let mut __tmp_79 = {
                ((*b).external_data.offset(((*b).external_pos) as isize) as *const ::libc::c_void)
            };
            let mut __tmp_80 = { (*b).data_len };
            if (__tmp_80) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_79), (__tmp_78), (__tmp_80))
            }
            (__tmp_78)
        };
        (*b).external_pos = ((*b).external_pos).wrapping_add(available);
        return false;
    }
    if (((*state).pos) >= ((*b).data_len)) {
        let mut used_borrowed_bytes: usize = ((*state).pos).wrapping_sub((*b).data_len);
        (*b).data_len = 0_usize;
        (*b).external_pos = ((*b).external_pos).wrapping_add(used_borrowed_bytes);
        return true;
    }
    (*b).data_len = ((*b).data_len).wrapping_sub((*state).pos);
    if ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        if !((((*b).external_pos).wrapping_add((*b).borrowed_len)) == ((*b).external_len)) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2389, c"UnloadInput".as_ptr());
            'loop_: while true {}
        };
        if !((((*b).data_len).wrapping_add((*b).borrowed_len))
            < (*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199)))
        {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2391, c"UnloadInput".as_ptr());
            'loop_: while true {}
        };
        (*b).data_len = ((*b).data_len).wrapping_add((*b).borrowed_len);
        (*b).external_pos = ((*b).external_pos).wrapping_add((*b).borrowed_len);
    }
    if !(!(CxxVector::empty((&mut (*b).data).bind_lvalue_const()))) {
        BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2395, c"UnloadInput".as_ptr());
        'loop_: while true {}
    };
    if (((*state).pos) > (0_usize)) && (((*b).data_len) > (0_usize)) {
        {
            let mut __tmp_81 =
                { (CxxVector::data((&mut (*b).data).bind_lvalue()) as *mut ::libc::c_void) };
            let mut __tmp_82 = {
                (CxxVector::data((&mut (*b).data).bind_lvalue()).offset(((*state).pos) as isize)
                    as *const ::libc::c_void)
            };
            let mut __tmp_83 = { (*b).data_len };
            if (__tmp_83) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_82), (__tmp_81), (__tmp_83))
            }
            (__tmp_81)
        };
    }
    if !(((*b).data_len)
        <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kBufferMaxReadAhead_199)))
    {
        BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2399, c"UnloadInput".as_ptr());
        'loop_: while true {}
    };
    return ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32));
}
pub unsafe fn UnchargeBuffer_202(mut state: *mut brunsli_internal_dec_State) {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    let b: *mut brunsli_internal_dec_Buffer = &mut (*s).buffer;
    (*state).data = (*b).external_data;
    (*state).pos = (*b).external_pos;
    (*state).len = (*b).external_len;
}
pub unsafe fn ProcessJpeg_203(
    mut state: *mut brunsli_internal_dec_State,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*((*state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    if (((*state).pos) > ((*state).len)) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM;
    }
    ChargeBuffer_198(state);
    let mut result: brunsli_BrunsliStatus = brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    'loop_: while ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        if (((*state).stage) == (brunsli_internal_dec_Stage_ERROR)) {
            if (((*s).result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
                return (*s).result;
            }
            (*s).result = brunsli_BrunsliStatus_BRUNSLI_OK;
            (*state).stage = (*s).last_stage;
            (*s).last_stage = brunsli_internal_dec_Stage_ERROR;
        }
        LoadInput_200(state);
        if (*s).section.is_active {
            (*s).section.milestone = (*state).pos;
            (*s).section.projected_end =
                ((*s).section.milestone).wrapping_add((*s).section.remaining);
        }
        (*s).section.tags_met |= (*state).tags_met;
        result = DoProcessJpeg_197(state, jpg);
        if (*s).section.is_active {
            let mut processed_len: usize = ((*state).pos).wrapping_sub((*s).section.milestone);
            (*s).section.remaining = ((*s).section.remaining).wrapping_sub(processed_len);
        }
        if !(UnloadInput_201(state, result)) {
            break;
        }
    }
    UnchargeBuffer_202(state);
    return result;
}
pub unsafe fn BrunsliDecodeJpeg_204(
    mut data: *const u8,
    len: usize,
    mut jpg: *mut brunsli_JPEGData,
) -> brunsli_BrunsliStatus {
    if !(!(data).is_null()) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM;
    }
    object!(state, brunsli_internal_dec_State::constructor_1());
    state.data = data;
    state.len = len;
    return ProcessJpeg_203((&mut state as *mut brunsli_internal_dec_State), jpg);
}
pub unsafe fn BrunsliEstimateDecoderPeakMemoryUsage_205(mut data: *const u8, len: usize) -> usize {
    if !(!(data).is_null()) {
        return (brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM as usize);
    }
    object!(state, brunsli_internal_dec_State::constructor_1());
    state.data = data;
    state.len = len;
    state.skip_tags = !((1_u32)
        << ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliHistogramDataTag_35)) as i32));
    let s: *mut brunsli_internal_dec_InternalState =
        &mut (*(state.internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }));
    (*s).shallow_histograms = true;
    object!(jpg, brunsli_JPEGData::constructor_1());
    let mut status: brunsli_BrunsliStatus = ProcessJpeg_203(
        (&mut state as *mut brunsli_internal_dec_State),
        (&mut jpg as *mut brunsli_JPEGData),
    );
    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
        return 0_usize;
    }
    let mut out_size: usize = (2_usize).wrapping_mul(len);
    let mut total_num_blocks: usize = 0_usize;
    let mut component_state_size: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (CxxVector::size((&mut jpg.components).bind_lvalue_const()))) {
            'for_body: {
                let c: *const brunsli_JPEGComponent =
                    &(*CxxVector::element((&mut jpg.components).bind_lvalue(), (i)));
                total_num_blocks = (total_num_blocks).wrapping_add(((*c).num_blocks as usize));
                component_state_size = (component_state_size).wrapping_add(
                    brunsli_ComponentState::SizeInBytes(((*c).width_in_blocks as i32)),
                );
            }
            i.prefix_inc();
        }
    }
    let mut jpeg_data_size: usize = (((total_num_blocks)
        .wrapping_mul(((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
        as u64)
        .wrapping_mul((::std::mem::size_of::<i16>() as u64))
        as usize);
    let mut context_map_size: usize = ((((*s).num_contexts)
        .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut kNumAvrgContexts_83)))
        as u64)
        .wrapping_mul((::std::mem::size_of::<i32>() as u64))
        as usize);
    let mut histogram_size: usize = (((*s).num_histograms as u64)
        .wrapping_mul((::std::mem::size_of::<brunsli_ANSDecodingData>() as u64))
        as usize);
    let mut decode_peak: usize =
        ((context_map_size).wrapping_add(histogram_size)).wrapping_add(component_state_size);
    let mut jpeg_writer_size: usize = (((1_u32) << (17_u32)) as usize).wrapping_add(
        ((((1_u32) << (16_u32)) as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))
            as usize),
    );
    {
        temporary!(__tmp_84: u64 = ZeroInitialization::zero_init());
        temporary!(__tmp_85: u64 = ZeroInitialization::zero_init());
        return ((((out_size).wrapping_add(jpeg_data_size) as u64).wrapping_add({
            temporary!(__tmp_84 = (decode_peak as u64));
            temporary!(__tmp_85 = (jpeg_writer_size as u64));
            (*{
                let __a: *const _ = (&mut __tmp_84);
                let __b: *const _ = (&mut __tmp_85);
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    __b
                } else {
                    __a
                }
            })
        })) as usize);
    };
}
impl brunsli_BrunsliDecoder {}
impl Destructible for brunsli_BrunsliDecoder {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_BrunsliDecoder);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).jpg_));
    }
}
impl brunsli_BrunsliDecoder {
    pub unsafe fn Decode(
        this: LvalueRef<Self>,
        mut available_in: *mut usize,
        mut next_in: *mut *const u8,
        mut available_out: *mut usize,
        mut next_out: *mut *mut u8,
    ) -> brunsli_BrunsliDecoder_Status {
        let this = (this.as_ptr() as *mut brunsli_BrunsliDecoder);
        let mut jpg: *mut brunsli_JPEGData = ((*this).jpg_)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| v as *mut brunsli_JPEGData);
        if !(!(jpg).is_null()) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2511, c"Decode".as_ptr());
            'loop_: while true {}
        };
        let mut state: *mut brunsli_internal_dec_State = ((*this).state_)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *mut brunsli_internal_dec_State
            });
        if !(!(state).is_null()) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2513, c"Decode".as_ptr());
            'loop_: while true {}
        };
        (*state).data = (*next_in);
        (*state).pos = 0_usize;
        (*state).len = (*available_in);
        let mut parse_status: brunsli_BrunsliStatus = ProcessJpeg_203(state, jpg);
        let mut consumed_bytes: usize = (*state).pos;
        (*available_in) = (*available_in).wrapping_sub(consumed_bytes);
        (*next_in) = (*next_in).wrapping_add(consumed_bytes as usize);
        if ((parse_status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32))
            && ((parse_status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))
        {
            return brunsli_BrunsliDecoder_Status_ERROR;
        }
        if !((*available_in) == (0_usize)) {
            BrunsliDumpAndAbort_79(c"brunsli_decode.cc".as_ptr(), 2529, c"Decode".as_ptr());
            'loop_: while true {}
        };
        let mut serialization_status: brunsli_internal_dec_SerializationStatus =
            SerializeJpeg_206(state, LvalueRef::bind(&(*jpg)), available_out, next_out);
        if ((serialization_status) == (brunsli_internal_dec_SerializationStatus_ERROR)) {
            return brunsli_BrunsliDecoder_Status_ERROR;
        }
        'switch: {
            match { serialization_status } {
                __v if __v == brunsli_internal_dec_SerializationStatus_DONE => {
                    if !((parse_status as i32) == (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            2540,
                            c"Decode".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_DONE;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT => {
                    if !((parse_status as i32)
                        == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            2545,
                            c"Decode".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_NEEDS_MORE_INPUT;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT => {
                    if !((*available_out) == (0_usize)) {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            2551,
                            c"Decode".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_NEEDS_MORE_OUTPUT;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_ERROR => {
                    return brunsli_BrunsliDecoder_Status_ERROR;
                }
                _ => {
                    {
                        BrunsliDumpAndAbort_79(
                            c"brunsli_decode.cc".as_ptr(),
                            2559,
                            c"Decode".as_ptr(),
                        );
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_ERROR;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
static mut kSignature_140: std::cell::LazyCell<[u8; 6]> =
    std::cell::LazyCell::new(|| unsafe { [10_u8, 4_u8, 66_u8, 210_u8, 213_u8, 78_u8] });
static mut kSignatureLen_141: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { ::std::mem::size_of::<[u8; 6]>() });
static mut kSpan_153: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 16 });
static mut kMinRequiredComponents_185: std::cell::LazyCell<[usize; 4]> =
    std::cell::LazyCell::new(|| unsafe { [3_usize, 1_usize, 3_usize, 0_usize] });
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (*mut [u8; 3], RvalueRef<*mut u8>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (*mut [u8; 3], RvalueRef<*mut u8>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>);
        let args_3 = (args_3.as_ptr() as *mut *mut u8);
        &({
            let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_86: *mut u8 = ZeroInitialization::zero_init());
                temporary!(__tmp_87: *mut u8 = ZeroInitialization::zero_init());
                {
                    Constructor::construct((__p), ());
                    let mut __pos = CxxVector::<u8, CxxAllocator<u8>>::end((__p).bind_lvalue());
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_86 = (*args_2).as_mut_ptr())).bind_parameter_object(),
                        (temporary!(__tmp_87 = (*args_3))).bind_parameter_object(),
                    );
                }
            };
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<CxxVector<u8>>, (), OrphanRuleMarker>
    for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (),
    ) {
        let () = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>);
        &({
            let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ());
            __p
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ComponentState {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ComponentStateDC {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<()> for brunsli_ComponentStateDC {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_ComponentStateDC::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ComponentStateDC {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        brunsli_ComponentStateDC::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for brunsli_ComponentState {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_ComponentState::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ComponentState {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        brunsli_ComponentState::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for brunsli_JPEGComponent {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_JPEGComponent::constructor_1(__return);
    }
}
impl Constructor<()> for brunsli_JPEGScanInfo {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_JPEGScanInfo::constructor_1(__return);
    }
}
impl Constructor<()> for brunsli_JPEGQuantTable {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        brunsli_JPEGQuantTable::constructor_1(__return);
    }
}
impl Constructor<()> for brunsli_ANSDecodingData {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ANSDecodingData {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_internal_dec_ComponentMeta {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_dec_ComponentMeta {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn MoveToFront_207(mut v: *mut u8, mut index: u8) {
    let mut value: u8 = (*v.offset((index) as isize));
    let mut i: u8 = index;
    'loop_: while (i != 0) {
        'for_body: {
            (*v.offset((i) as isize)) = (*v.offset(((i as i32) - (1)) as isize));
        }
        i.prefix_dec();
    }
    (*v.offset((0) as isize)) = value;
}
pub unsafe fn InverseMoveToFrontTransform_208(mut v: *mut u8, mut v_len: usize) {
    let mut mtf: [u8; 256] = [0_u8; 256];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (256_usize)) {
            'for_body: {
                mtf[(i)] = (i as u8);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (v_len)) {
            'for_body: {
                let mut index: u8 = (*v.offset((i) as isize));
                (*v.offset((i) as isize)) = mtf[(index) as usize];
                if (index != 0) {
                    MoveToFront_207(mtf.as_mut_ptr(), index);
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn DecodeContextMap_188(
    entropy: LvalueRef<Const<brunsli_HuffmanDecodingData>>,
    mut max_run_length_prefix: usize,
    mut index: *mut usize,
    mut context_map: *mut CxxVector<u8>,
    mut br: *mut brunsli_BrunsliBitReader,
) -> brunsli_BrunsliStatus {
    let entropy = (entropy.as_ptr() as *const brunsli_HuffmanDecodingData);
    let i: *mut usize = &mut (*index);
    let mut map: *mut u8 = CxxVector::data((context_map).bind_lvalue());
    let length: usize = CxxVector::size(((context_map).cast_const()).bind_lvalue_const());
    'loop_: while ((*i) < (length)) {
        if !(BrunsliBitReaderCanRead_134(
            br,
            ((15_usize).wrapping_add(max_run_length_prefix)).wrapping_add(1_usize),
        )) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        let mut code: u32 =
            (brunsli_HuffmanDecodingData::ReadSymbol(LvalueRef::bind(&raw const (*entropy)), br)
                as u32);
        if ((code) == (0_u32)) {
            (*map.offset((*i) as isize)) = 0_u8;
            (*i).prefix_inc();
        } else if ((code as usize) <= (max_run_length_prefix)) {
            let mut reps: usize = ((((1_u32 as u32).wrapping_add(((1_u32) << (code))))
                .wrapping_add(((BrunsliBitReaderRead_126(br, code) as i32) as u32)))
                as usize);
            'loop_: while ((*reps.prefix_dec()) != 0) {
                if ((*i) >= (length)) {
                    return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                }
                (*map.offset((*i) as isize)) = 0_u8;
                (*i).prefix_inc();
            }
        } else {
            (*map.offset((*i) as isize)) =
                (((code as usize).wrapping_sub(max_run_length_prefix)) as u8);
            (*i).prefix_inc();
        }
    }
    if (BrunsliBitReaderRead_126(br, 1_u32) != 0) {
        InverseMoveToFrontTransform_208(map, length);
    }
    return if BrunsliBitReaderIsHealthy_132(br) {
        brunsli_BrunsliStatus_BRUNSLI_OK
    } else {
        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
    };
}
pub unsafe fn GetPopulationCountPrecision_209(mut logcount: u32) -> u32 {
    return (((logcount).wrapping_add(1_u32)) >> (1));
}
pub static mut kLengthTree_210: std::cell::LazyCell<[i8; 31]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i8,
            2_i8,
            3_i8,
            4_i8,
            5_i8,
            6_i8,
            7_i8,
            (-10_i32 as i8),
            (-11_i32 as i8),
            (-12_i32 as i8),
            (-13_i32 as i8),
            (-14_i32 as i8),
            (-15_i32 as i8),
            2_i8,
            3_i8,
            (-9_i32 as i8),
            (-16_i32 as i8),
            2_i8,
            3_i8,
            (-8_i32 as i8),
            (-17_i32 as i8),
            2_i8,
            3_i8,
            (-5_i32 as i8),
            (-6_i32 as i8),
            (-7_i32 as i8),
            1_i8,
            (-18_i32 as i8),
            1_i8,
            (-3_i32 as i8),
            (-4_i32 as i8),
        ]
    });
pub static mut kLogCountTree_211: std::cell::LazyCell<[i8; 21]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_i8,
            2_i8,
            3_i8,
            (-6_i32 as i8),
            3_i8,
            4_i8,
            5_i8,
            (-4_i32 as i8),
            (-5_i32 as i8),
            (-7_i32 as i8),
            (-8_i32 as i8),
            2_i8,
            3_i8,
            (-1_i32 as i8),
            (-2_i32 as i8),
            (-3_i32 as i8),
            1_i8,
            0_i8,
            1_i8,
            (-9_i32 as i8),
            (-10_i32 as i8),
        ]
    });
pub unsafe fn ReadShortHuffmanCode_212(
    mut br: *mut brunsli_BrunsliBitReader,
    mut tree: *const i8,
) -> usize {
    let mut pos: usize = 0_usize;
    let mut delta: i8 = 1_i8;
    'loop_: while ((delta as i32) > (0)) {
        pos = (pos).wrapping_add(
            (((delta as u32).wrapping_add(BrunsliBitReaderRead_126(br, 1_u32))) as usize),
        );
        delta = (*tree.offset((pos) as isize));
    }
    return (-(delta as i32) as usize);
}
pub unsafe fn ReadHistogram_189(
    mut precision_bits: u32,
    mut counts: *mut CxxVector<u32>,
    mut br: *mut brunsli_BrunsliBitReader,
) -> bool {
    if !(!(CxxVector::empty(((counts).cast_const()).bind_lvalue_const()))) {
        BrunsliDumpAndAbort_79(
            c"histogram_decode.cc".as_ptr(),
            41,
            c"ReadHistogram".as_ptr(),
        );
        'loop_: while true {}
    };
    let mut space: u32 = ((1_u32) << (precision_bits));
    let length: usize = CxxVector::size(((counts).cast_const()).bind_lvalue_const());
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_1 = 0) as *const i32),) {
            (__tmp_0,) => {
                let __it = (temporary!(__tmp_2 = CxxVector::begin((counts).bind_lvalue())))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_3 = CxxVector::end((counts).bind_lvalue())))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <u32 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(*__tmp_0)).bind_lvalue_const(),
                    );
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    };
    let mut histogram: *mut u32 = CxxVector::data((counts).bind_lvalue());
    let mut simple_code: i32 = (BrunsliBitReaderRead_126(br, 1_u32) as i32);
    if ((simple_code) == (1)) {
        let mut max_bits_counter: usize = (length).wrapping_sub(1_usize);
        let mut max_bits: u32 = 0_u32;
        let mut symbols: [i32; 2] = [0_i32; 2];
        let num_symbols: usize =
            (((BrunsliBitReaderRead_126(br, 1_u32)).wrapping_add((1_u32 as u32))) as usize);
        'loop_: while (max_bits_counter != 0) {
            max_bits_counter >>= 1;
            max_bits.prefix_inc();
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (num_symbols)) {
                'for_body: {
                    symbols[(i)] = (((BrunsliBitReaderRead_126(br, max_bits) as usize)
                        .wrapping_rem(length)) as i32);
                }
                i.prefix_inc();
            }
        }
        if ((num_symbols) == (1_usize)) {
            (*histogram.offset((symbols[(0) as usize]) as isize)) = space;
        } else {
            if ((symbols[(0) as usize]) == (symbols[(1) as usize])) {
                return false;
            }
            let mut value: u32 = BrunsliBitReaderRead_126(br, precision_bits);
            (*histogram.offset((symbols[(0) as usize]) as isize)) = value;
            (*histogram.offset((symbols[(1) as usize]) as isize)) = (space).wrapping_sub(value);
        }
    } else {
        let mut real_length: usize = ReadShortHuffmanCode_212(
            br,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kLengthTree_210)).as_ptr(),
        );
        let mut total_count: u32 = 0_u32;
        let mut log_counts: [u32; 18] = [0_u32; 18];
        let mut omit_pos: usize = 0_usize;
        if !((real_length) > (2_usize)) {
            BrunsliDumpAndAbort_79(
                c"histogram_decode.cc".as_ptr(),
                74,
                c"ReadHistogram".as_ptr(),
            );
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (real_length)) {
                'for_body: {
                    log_counts[(i)] = (ReadShortHuffmanCode_212(
                        br,
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut kLogCountTree_211))
                            .as_ptr(),
                    ) as u32);
                    if ((log_counts[(i)]) > (log_counts[(omit_pos)])) {
                        omit_pos = i;
                    }
                }
                i.prefix_inc();
            }
        }
        if !((omit_pos) >= (0_usize)) {
            BrunsliDumpAndAbort_79(
                c"histogram_decode.cc".as_ptr(),
                80,
                c"ReadHistogram".as_ptr(),
            );
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (real_length)) {
                'for_body: {
                    let mut code: u32 = log_counts[(i)];
                    if ((i) == (omit_pos)) {
                        break 'for_body;
                    } else if ((code) == (0_u32)) {
                        break 'for_body;
                    } else if ((code) == (1_u32)) {
                        (*histogram.offset((i) as isize)) = 1_u32;
                    } else {
                        let mut bit_count: u32 =
                            GetPopulationCountPrecision_209((code).wrapping_sub(1_u32));
                        (*histogram.offset((i) as isize)) =
                            ((1_u32) << ((code).wrapping_sub(1_u32))).wrapping_add(
                                ((BrunsliBitReaderRead_126(br, bit_count))
                                    << (((code).wrapping_sub(1_u32)).wrapping_sub(bit_count))),
                            );
                    }
                    total_count = (total_count).wrapping_add((*histogram.offset((i) as isize)));
                }
                i.prefix_inc();
            }
        }
        if ((total_count) >= (space)) {
            return false;
        }
        (*histogram.offset((omit_pos) as isize)) = (space).wrapping_sub(total_count);
    }
    return BrunsliBitReaderIsHealthy_132(br);
}
impl brunsli_Arena_brunsli_HuffmanCode_ {
    pub unsafe fn data(this: LvalueRef<Self>) -> *mut brunsli_HuffmanCode {
        let this = (this.as_ptr() as *mut brunsli_Arena_brunsli_HuffmanCode_);
        return ((*this).storage)
            .as_deref_mut()
            .map_or(::std::ptr::null_mut(), |s| s.as_mut_ptr());
    }
}
pub static mut kCodeLengthCodes_213: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 18 });
pub static mut kCodeLengthCodeOrder_214: std::cell::LazyCell<[u8; 18]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            1_u8, 2_u8, 3_u8, 4_u8, 0_u8, 5_u8, 17_u8, 6_u8, 16_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8,
            12_u8, 13_u8, 14_u8, 15_u8,
        ]
    });
pub static mut kDefaultCodeLength_215: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 8_u8 });
pub static mut kCodeLengthRepeatCode_216: std::cell::LazyCell<u8> =
    std::cell::LazyCell::new(|| unsafe { 16_u8 });
pub unsafe fn ReadHuffmanCodeLengths_217(
    mut code_length_code_lengths: *const u8,
    mut num_symbols: usize,
    mut code_lengths: *mut u8,
    mut br: *mut brunsli_BrunsliBitReader,
) -> bool {
    let mut symbol: usize = 0_usize;
    let mut prev_code_len: u8 =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut kDefaultCodeLength_215));
    let mut repeat: usize = 0_usize;
    let mut repeat_code_len: u8 = 0_u8;
    let kFullSpace: i32 = ((1) << (15));
    let mut space: i32 = kFullSpace;
    let mut table: [brunsli_HuffmanCode; 32] = [<brunsli_HuffmanCode>::default(); 32];
    let mut counts: [u16; 16] = [0_u16; 16];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_213)))
        {
            'for_body: {
                counts[(*code_length_code_lengths.offset((i) as isize)) as usize].prefix_inc();
            }
            i.prefix_inc();
        }
    }
    if !(BuildHuffmanTable_218(
        table.as_mut_ptr(),
        5_usize,
        code_length_code_lengths,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_213)) as usize),
        (&mut counts[(0) as usize] as *mut u16),
    ) != 0)
    {
        return false;
    }
    'loop_: while ((symbol) < (num_symbols)) && ((space) > (0)) {
        let mut p: *const brunsli_HuffmanCode = (table.as_mut_ptr()).cast_const();
        let mut code_len: u8 = 0_u8;
        p = (p).wrapping_add(BrunsliBitReaderGet_124(br, 5_u32) as usize);
        BrunsliBitReaderDrop_125(br, ((*p).bits as u32));
        code_len = ((*p).value as u8);
        if ((code_len as i32)
            < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthRepeatCode_216)) as i32))
        {
            repeat = 0_usize;
            (*code_lengths.offset((symbol.postfix_inc()) as isize)) = code_len;
            if ((code_len as i32) != (0)) {
                prev_code_len = code_len;
                space -= ((kFullSpace) >> (code_len as i32));
            }
        } else {
            let mut extra_bits: u32 = (((code_len as i32) - (14)) as u32);
            let mut old_repeat: usize = 0_usize;
            let mut repeat_delta: usize = 0_usize;
            let mut new_len: u8 = 0_u8;
            if ((code_len as i32)
                == ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthRepeatCode_216))
                    as i32))
            {
                new_len = prev_code_len;
            }
            if ((repeat_code_len as i32) != (new_len as i32)) {
                repeat = 0_usize;
                repeat_code_len = new_len;
            }
            old_repeat = repeat;
            if ((repeat) > (0_usize)) {
                repeat = (repeat).wrapping_sub(2_usize);
                repeat <<= extra_bits;
            }
            repeat = (repeat).wrapping_add(
                (((BrunsliBitReaderRead_126(br, extra_bits)).wrapping_add((3_u32 as u32)))
                    as usize),
            );
            repeat_delta = (repeat).wrapping_sub(old_repeat);
            if (((symbol).wrapping_add(repeat_delta)) > (num_symbols)) {
                return false;
            }
            {
                let mut __tmp_0 = {
                    ((&mut (*code_lengths.offset((symbol) as isize)) as *mut u8)
                        as *mut ::libc::c_void)
                };
                let mut __tmp_1 = { (repeat_code_len as i32) };
                let byte_0 = (__tmp_0) as *mut u8;
                for offset in 0..(repeat_delta) {
                    *byte_0.offset(offset as isize) = (__tmp_1) as u8;
                }
                (__tmp_0)
            };
            symbol = (symbol).wrapping_add(repeat_delta);
            if ((repeat_code_len as i32) != (0)) {
                space -= ((((repeat_delta).wrapping_mul((kFullSpace as usize))) as i32)
                    >> (repeat_code_len as i32));
            }
        }
    }
    if ((space) != (0)) {
        return false;
    }
    {
        let mut __tmp_2 = {
            ((&mut (*code_lengths.offset((symbol) as isize)) as *mut u8) as *mut ::libc::c_void)
        };
        let byte_0 = (__tmp_2) as *mut u8;
        for offset in 0..((num_symbols).wrapping_sub(symbol)) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_2)
    };
    return BrunsliBitReaderIsHealthy_132(br);
}
pub unsafe fn ReadSimpleCode_219(
    mut alphabet_size: u16,
    mut br: *mut brunsli_BrunsliBitReader,
    mut table: *mut brunsli_HuffmanCode,
) -> bool {
    let mut max_bits: u32 = (if ((alphabet_size as u32) > (1_u32)) {
        ((Log2FloorNonZero_74((alphabet_size as u32).wrapping_sub((1_u32 as u32)))) + (1))
    } else {
        0
    } as u32);
    let mut num_symbols: usize =
        (((BrunsliBitReaderRead_126(br, 2_u32)).wrapping_add(1_u32)) as usize);
    let mut symbols: [u16; 4] = [0_u16; 4];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_symbols)) {
            'for_body: {
                let mut symbol: u16 = (BrunsliBitReaderRead_126(br, max_bits) as u16);
                if ((symbol as i32) >= (alphabet_size as i32)) {
                    return false;
                }
                symbols[(i)] = symbol;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < ((num_symbols).wrapping_sub(1_usize))) {
            'for_body: {
                {
                    let mut j: usize = (i).wrapping_add(1_usize);
                    'loop_: while ((j) < (num_symbols)) {
                        'for_body: {
                            if ((symbols[(i)] as i32) == (symbols[(j)] as i32)) {
                                return false;
                            }
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    if ((num_symbols) == (4_usize)) {
        num_symbols = (num_symbols).wrapping_add((BrunsliBitReaderRead_126(br, 1_u32) as usize));
    }
    let swap_symbols: FnPtr<fn(usize, usize)> = lambda!(
        {
            let symbols: *mut [u16; 4] = &mut symbols;
        },
        |mut i: usize, mut j: usize| {
            let mut t: u16 = (*symbols)[(j)];
            (*symbols)[(j)] = (*symbols)[(i)];
            (*symbols)[(i)] = t;
        }
    );
    let mut table_size: usize = 1_usize;
    'switch: {
        match { num_symbols } {
            __v if __v == 1_usize => {
                (*table.offset((0) as isize)) = brunsli_HuffmanCode {
                    bits: 0_u8,
                    value: symbols[(0) as usize],
                };
                break 'switch;
            }
            __v if __v == 2_usize => {
                if ((symbols[(0) as usize] as i32) > (symbols[(1) as usize] as i32)) {
                    swap_symbols.call(0_usize, 1_usize);
                }
                (*table.offset((0) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((1) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(1) as usize],
                };
                table_size = 2_usize;
                break 'switch;
            }
            __v if __v == 3_usize => {
                if ((symbols[(1) as usize] as i32) > (symbols[(2) as usize] as i32)) {
                    swap_symbols.call(1_usize, 2_usize);
                }
                (*table.offset((0) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((2) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((1) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(1) as usize],
                };
                (*table.offset((3) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(2) as usize],
                };
                table_size = 4_usize;
                break 'switch;
            }
            __v if __v == 4_usize => {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ((i) < (3_usize)) {
                        'for_body: {
                            {
                                let mut j: usize = (i).wrapping_add(1_usize);
                                'loop_: while ((j) < (4_usize)) {
                                    'for_body: {
                                        if ((symbols[(i)] as i32) > (symbols[(j)] as i32)) {
                                            swap_symbols.call(i, j);
                                        }
                                    }
                                    j.prefix_inc();
                                }
                            }
                        }
                        i.prefix_inc();
                    }
                }
                (*table.offset((0) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((2) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(1) as usize],
                };
                (*table.offset((1) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(2) as usize],
                };
                (*table.offset((3) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(3) as usize],
                };
                table_size = 4_usize;
                break 'switch;
            }
            __v if __v == 5_usize => {
                if ((symbols[(2) as usize] as i32) > (symbols[(3) as usize] as i32)) {
                    swap_symbols.call(2_usize, 3_usize);
                }
                (*table.offset((0) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((1) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(1) as usize],
                };
                (*table.offset((2) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((3) as isize)) = brunsli_HuffmanCode {
                    bits: 3_u8,
                    value: symbols[(2) as usize],
                };
                (*table.offset((4) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((5) as isize)) = brunsli_HuffmanCode {
                    bits: 2_u8,
                    value: symbols[(1) as usize],
                };
                (*table.offset((6) as isize)) = brunsli_HuffmanCode {
                    bits: 1_u8,
                    value: symbols[(0) as usize],
                };
                (*table.offset((7) as isize)) = brunsli_HuffmanCode {
                    bits: 3_u8,
                    value: symbols[(3) as usize],
                };
                table_size = 8_usize;
                break 'switch;
            }
            _ => {
                return false;
            }
        }
    };
    let goal_size: u32 =
        ((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)));
    'loop_: while ((table_size) != (goal_size as usize)) {
        {
            let mut __tmp_3 = {
                ((&mut (*table.offset((table_size) as isize)) as *mut brunsli_HuffmanCode)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_4 = {
                ((&mut (*table.offset((0) as isize)) as *mut brunsli_HuffmanCode)
                    as *const ::libc::c_void)
            };
            let mut __tmp_5 = {
                ((table_size as u64)
                    .wrapping_mul((::std::mem::size_of::<brunsli_HuffmanCode>() as u64))
                    as usize)
            };
            if (__tmp_5) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_4), (__tmp_3), (__tmp_5))
            }
            (__tmp_3)
        };
        table_size <<= 1;
    }
    return BrunsliBitReaderIsHealthy_132(br);
}
impl brunsli_HuffmanDecodingData {
    pub unsafe fn ReadFromBitStream(
        this: LvalueRef<Self>,
        mut alphabet_size: usize,
        mut br: *mut brunsli_BrunsliBitReader,
        mut arena: *mut brunsli_Arena_brunsli_HuffmanCode_,
    ) -> bool {
        let this = (this.as_ptr() as *mut brunsli_HuffmanDecodingData);
        object!(
            local_arena,
            brunsli_Arena_brunsli_HuffmanCode_::constructor_1()
        );
        if (arena).is_null() {
            arena = (&mut local_arena as *mut brunsli_Arena_brunsli_HuffmanCode_);
        }
        if ((alphabet_size)
            > (((1) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanBits_22)))
                as usize))
        {
            return false;
        }
        object!(code_lengths, (CxxVector<u8>), |code_lengths| {
            Constructor::construct(
                (code_lengths),
                ((alphabet_size), (&mut (0_u8)).bind_lvalue_const()),
            )
        });
        let mut simple_code_or_skip: u32 = BrunsliBitReaderRead_126(br, 2_u32);
        if ((simple_code_or_skip) == (1_u32)) {
            CxxVector::resize(
                (&mut (*this).table_).bind_lvalue(),
                (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)))
                    as usize),
            );
            return ReadSimpleCode_219(
                (alphabet_size as u16),
                br,
                CxxVector::data((&mut (*this).table_).bind_lvalue()),
            );
        }
        let mut code_length_code_lengths: [u8; 18] = [0_u8; 18];
        let mut space: i32 = 32;
        let mut num_codes: i32 = 0;
        {
            let mut i: usize = (simple_code_or_skip as usize);
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodes_213)) as usize))
                && ((space) > (0))
            {
                'for_body: {
                    let code_len_idx: i32 =
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kCodeLengthCodeOrder_214))
                            [(i)] as i32);
                    let mut p: *const brunsli_HuffmanCode =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut huff_220)).as_ptr();
                    let mut v: u8 = 0_u8;
                    p = (p).wrapping_add(BrunsliBitReaderGet_124(br, 4_u32) as usize);
                    BrunsliBitReaderDrop_125(br, ((*p).bits as u32));
                    v = ((*p).value as u8);
                    code_length_code_lengths[(code_len_idx) as usize] = v;
                    if ((v as i32) != (0)) {
                        space = ((space as u32).wrapping_sub(((32_u32) >> (v as i32)))) as i32;
                        num_codes.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        let mut ok: bool = (((num_codes) == (1)) || ((space) == (0)))
            && (ReadHuffmanCodeLengths_217(
                (code_length_code_lengths.as_mut_ptr()).cast_const(),
                alphabet_size,
                (&mut (*CxxVector::element((&mut code_lengths).bind_lvalue(), (0_usize)))
                    as *mut u8),
                br,
            ));
        if (!(ok)) || (!(BrunsliBitReaderIsHealthy_132(br))) {
            return false;
        }
        let mut counts: [u16; 16] = [0_u16; 16];
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (alphabet_size)) {
                'for_body: {
                    counts[(*CxxVector::element((&mut code_lengths).bind_lvalue(), (i))) as usize]
                        .prefix_inc();
                }
                i.prefix_inc();
            }
        }
        brunsli_Arena_brunsli_HuffmanCode_::reserve(
            LvalueRef::bind(&raw mut (*arena)),
            (alphabet_size).wrapping_add(376_usize),
        );
        let mut table_size: u32 = BuildHuffmanTable_218(
            brunsli_Arena_brunsli_HuffmanCode_::data(LvalueRef::bind(&raw mut (*arena))),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)) as usize),
            (&mut (*CxxVector::element((&mut code_lengths).bind_lvalue(), (0_usize))) as *mut u8)
                .cast_const(),
            alphabet_size,
            (&mut counts[(0) as usize] as *mut u16),
        );
        {
            temporary!(__tmp_7: *mut brunsli_HuffmanCode = ZeroInitialization::zero_init());
            temporary!(__tmp_8: *mut brunsli_HuffmanCode = ZeroInitialization::zero_init());
            temporary!(__tmp_6: CxxVector<brunsli_HuffmanCode> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign((& mut ( * this ) . table_ ).bind_lvalue(), (temporary!(__tmp_6, {Constructor::construct((&raw mut __tmp_6), ()); let mut __pos = CxxVector::<brunsli_HuffmanCode , CxxAllocator<brunsli_HuffmanCode> >::end((&raw mut __tmp_6).bind_lvalue()); CxxVector::<brunsli_HuffmanCode , CxxAllocator<brunsli_HuffmanCode> >::insert_iterators( (&raw mut __tmp_6).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_7 = brunsli_Arena_brunsli_HuffmanCode_ :: data ( LvalueRef::bind(&raw mut ( * arena ) ) , ) )).bind_parameter_object(), (temporary!(__tmp_8 = brunsli_Arena_brunsli_HuffmanCode_ :: data ( LvalueRef::bind(&raw mut ( * arena ) ) , ) . offset ( ( table_size ) as isize ) )).bind_parameter_object(), );} )).bind_rvalue()).as_ptr()
        };
        return ((table_size) > (0_u32));
    }
}
impl brunsli_HuffmanDecodingData {
    pub unsafe fn ReadSymbol(
        this: LvalueRef<Const<Self>>,
        mut br: *mut brunsli_BrunsliBitReader,
    ) -> u16 {
        let this = (this.as_ptr() as *const brunsli_HuffmanDecodingData);
        let mut n_bits: u32 = 0_u32;
        let mut table: *const brunsli_HuffmanCode =
            CxxVector::data_const((&(*this).table_).bind_lvalue_const());
        table = (table).wrapping_add(BrunsliBitReaderGet_124(
            br,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)),
        ) as usize);
        n_bits = ((*table).bits as u32);
        if ((n_bits) > (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21))) {
            BrunsliBitReaderDrop_125(
                br,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)),
            );
            n_bits = (n_bits).wrapping_sub(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut kHuffmanTableBits_21)),
            );
            table = (table).wrapping_add(((*table).value as i32) as usize);
            table = (table).wrapping_add(BrunsliBitReaderGet_124(br, n_bits) as usize);
        }
        BrunsliBitReaderDrop_125(br, ((*table).bits as u32));
        return (*table).value;
    }
}
static mut huff_220: std::cell::LazyCell<[brunsli_HuffmanCode; 16]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 0_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 4_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 3_u16,
            },
            brunsli_HuffmanCode {
                bits: 3_u8,
                value: 2_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 0_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 4_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 3_u16,
            },
            brunsli_HuffmanCode {
                bits: 4_u8,
                value: 1_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 0_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 4_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 3_u16,
            },
            brunsli_HuffmanCode {
                bits: 3_u8,
                value: 2_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 0_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 4_u16,
            },
            brunsli_HuffmanCode {
                bits: 2_u8,
                value: 3_u16,
            },
            brunsli_HuffmanCode {
                bits: 4_u8,
                value: 5_u16,
            },
        ]
    });
impl Constructor<(LvalueRef<Self>,)> for brunsli_HuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<()> for brunsli_HuffmanCode {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub unsafe fn GetNextKey_221(mut key: i32, mut len: usize) -> i32 {
    let mut step: i32 = (((1_u32) << ((len).wrapping_sub(1_usize))) as i32);
    'loop_: while (((key) & (step)) != 0) {
        step >>= 1;
    }
    return (((key) & ((step) - (1))) + (step));
}
pub unsafe fn ReplicateValue_222(
    mut table: *mut brunsli_HuffmanCode,
    mut step: i32,
    mut end: i32,
    mut code: brunsli_HuffmanCode,
) {
    let mut __do_while = true;
    'loop_: while __do_while || ((end) > (0)) {
        __do_while = false;
        end -= step;
        (*table.offset((end) as isize)) = code;
    }
}
pub unsafe fn NextTableBitSize_223(
    count: *const u16,
    mut len: usize,
    mut root_bits: usize,
) -> usize {
    let mut left: usize = ((1_usize) << ((len).wrapping_sub(root_bits)));
    'loop_: while ((len) < (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanBits_22))) {
        if ((left) <= ((*count.offset((len) as isize)) as usize)) {
            break;
        }
        left = (left).wrapping_sub(((*count.offset((len) as isize)) as usize));
        len.prefix_inc();
        left <<= 1;
    }
    return (len).wrapping_sub(root_bits);
}
pub unsafe fn BuildHuffmanTable_218(
    mut root_table: *mut brunsli_HuffmanCode,
    mut root_bits: usize,
    code_lengths: *const u8,
    mut code_lengths_size: usize,
    mut count: *mut u16,
) -> u32 {
    let mut code: brunsli_HuffmanCode = <brunsli_HuffmanCode>::default();
    let mut table: *mut brunsli_HuffmanCode = std::ptr::null_mut();
    let mut len: usize = 0_usize;
    let mut symbol: usize = 0_usize;
    let mut key: i32 = 0_i32;
    let mut step: i32 = 0_i32;
    let mut low: i32 = 0_i32;
    let mut mask: i32 = 0_i32;
    let mut table_bits: usize = 0_usize;
    let mut table_size: i32 = 0_i32;
    let mut total_size: i32 = 0_i32;
    let mut offset: [u16; 16] = [0_u16; 16];
    let mut max_length: usize = 1_usize;
    if ((code_lengths_size)
        > (((1_u32) << (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanBits_22)))
            as usize))
    {
        return 0_u32;
    }
    object!(sorted_storage, (CxxVector<u16>), |sorted_storage| {
        Constructor::construct((sorted_storage), ((code_lengths_size),))
    });
    let mut sorted: *mut u16 = CxxVector::data((&mut sorted_storage).bind_lvalue());
    {
        let mut sum: u16 = 0_u16;
        len = 1_usize;
        'loop_: while ((len)
            <= (*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanBits_22)))
        {
            'for_body: {
                offset[(len)] = sum;
                if ((*count.offset((len) as isize)) != 0) {
                    sum = (((sum as i32) + ((*count.offset((len) as isize)) as i32)) as u16);
                    max_length = len;
                }
            }
            len.postfix_inc();
        }
    }
    symbol = 0_usize;
    'loop_: while ((symbol) < (code_lengths_size)) {
        'for_body: {
            if (((*code_lengths.offset((symbol) as isize)) as i32) != (0)) {
                (*sorted.offset(
                    (offset[(*code_lengths.offset((symbol) as isize)) as usize].postfix_inc())
                        as isize,
                )) = (symbol as u16);
            }
        }
        symbol.postfix_inc();
    }
    table = root_table;
    table_bits = root_bits;
    table_size = (((1_u32) << (table_bits)) as i32);
    total_size = table_size;
    if ((offset[(*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanBits_22))] as i32)
        == (1))
    {
        code.bits = 0_u8;
        code.value = (*sorted.offset((0) as isize));
        key = 0;
        'loop_: while ((key) < (total_size)) {
            'for_body: {
                (*table.offset((key) as isize)) = code;
            }
            key.prefix_inc();
        }
        return (total_size as u32);
    }
    if ((table_bits) > (max_length)) {
        table_bits = max_length;
        table_size = (((1_u32) << (table_bits)) as i32);
    }
    key = 0;
    symbol = 0_usize;
    code.bits = 1_u8;
    step = 2;
    let mut __do_while = true;
    'loop_: while __do_while || (((*code.bits.prefix_inc()) as usize) <= (table_bits)) {
        __do_while = false;
        'loop_: while (((*count.offset((code.bits) as isize)) as i32) != (0)) {
            'for_body: {
                code.value = (*sorted.offset((symbol.postfix_inc()) as isize));
                ReplicateValue_222(
                    (&mut (*table.offset((key) as isize)) as *mut brunsli_HuffmanCode),
                    step,
                    table_size,
                    code,
                );
                key = GetNextKey_221(key, (code.bits as usize));
            }
            (*count.offset((code.bits) as isize)).prefix_dec();
        }
        step <<= 1;
    }
    'loop_: while ((total_size) != (table_size)) {
        {
            let mut __tmp_0 = {
                ((&mut (*table.offset((table_size) as isize)) as *mut brunsli_HuffmanCode)
                    as *mut ::libc::c_void)
            };
            let mut __tmp_1 = {
                ((&mut (*table.offset((0) as isize)) as *mut brunsli_HuffmanCode)
                    as *const ::libc::c_void)
            };
            let mut __tmp_2 = {
                (table_size as usize)
                    .wrapping_mul((::std::mem::size_of::<brunsli_HuffmanCode>() as usize))
            };
            if (__tmp_2) != 0 {
                ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (__tmp_2))
            }
            (__tmp_0)
        };
        table_size <<= 1;
    }
    mask = ((total_size) - (1));
    low = -1_i32;
    {
        len = (root_bits).wrapping_add(1_usize);
        step = 2
    };
    'loop_: while ((len) <= (max_length)) {
        'for_body: {
            'loop_: while (((*count.offset((len) as isize)) as i32) != (0)) {
                'for_body: {
                    if (((key) & (mask)) != (low)) {
                        table = (table).wrapping_add(table_size as usize);
                        table_bits = NextTableBitSize_223((count).cast_const(), len, root_bits);
                        table_size = (((1_u32) << (table_bits)) as i32);
                        total_size += table_size;
                        low = ((key) & (mask));
                        (*root_table.offset((low) as isize)).bits =
                            (((table_bits).wrapping_add(root_bits)) as u8);
                        (*root_table.offset((low) as isize)).value = (((((table as usize)
                            .wrapping_sub(root_table as usize)
                            .cast_signed()
                            / ::std::mem::size_of::<brunsli_HuffmanCode>().cast_signed())
                            as i64)
                            - (low as i64))
                            as u16);
                    }
                    code.bits = (((len).wrapping_sub(root_bits)) as u8);
                    code.value = (*sorted.offset((symbol.postfix_inc()) as isize));
                    ReplicateValue_222(
                        (&mut (*table.offset(((key) >> (root_bits)) as isize))
                            as *mut brunsli_HuffmanCode),
                        step,
                        table_size,
                        code,
                    );
                    key = GetNextKey_221(key, len);
                }
                (*count.offset((len) as isize)).prefix_dec();
            }
        }
        {
            len.prefix_inc();
            step <<= 1
        };
    }
    return (total_size as u32);
}
impl brunsli_internal_dec_OutputChunk {
    pub unsafe fn constructor_1_1(this: *mut Self, bytes: LvalueRef<Const<CxxVector<u8>>>) {
        let bytes = (bytes.as_ptr() as *const CxxVector<u8>);
        (&raw mut (*this).next).write(std::ptr::null());
        (&raw mut (*this).len).write(CxxVector::size((bytes).bind_lvalue_const()));
        (&raw mut (*this).buffer).write(None);
        let mut src: *const ::libc::c_void =
            (CxxVector::data_const((bytes).bind_lvalue_const()) as *const ::libc::c_void);
        (*this).next = (src as *const u8);
    }
}
pub static mut kJpegPrecision_224: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut kBitWriterChunkSize_225: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 16384_usize });
pub unsafe fn DivCeil_226(mut a: i32, mut b: i32) -> i32 {
    return ((((a) + (b)) - (1)) / (b));
}
pub unsafe fn HasZeroByte_227(mut x: u64) -> u64 {
    return ((((x).wrapping_sub((72340172838076673_u64 as u64))) & (!x))
        & (9259542123273814144_u64));
}
pub unsafe fn BitWriterInit_228(
    mut bw: *mut brunsli_internal_dec_BitWriter,
    mut output_queue: *mut Vec<brunsli_internal_dec_OutputChunk>,
) {
    (*bw).output = output_queue;
    {
        temporary!(__tmp_0: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0,
                brunsli_internal_dec_OutputChunk::constructor_3(
                    &raw mut __tmp_0,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kBitWriterChunkSize_225))
                )
            );
            assign!((*bw).chunk = RvalueRef(__tmp_0))
        })
    };
    (*bw).pos = 0_usize;
    (*bw).put_buffer = 0_u64;
    (*bw).put_bits = 64;
    (*bw).healthy = true;
    (*bw).data = CxxVector::data(
        (((*bw).chunk.buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
}
pub unsafe fn SwapBuffer_229(mut bw: *mut brunsli_internal_dec_BitWriter) {
    (*bw).chunk.len = (*bw).pos;
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (*(*bw).output).as_mut(),
        (<RvalueRef<brunsli_internal_dec_OutputChunk>>::bind(
            &mut (*bw).chunk,
        ),),
    );
    {
        temporary!(__tmp_1: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_1,
                brunsli_internal_dec_OutputChunk::constructor_3(
                    &raw mut __tmp_1,
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut kBitWriterChunkSize_225))
                )
            );
            assign!((*bw).chunk = RvalueRef(__tmp_1))
        })
    };
    (*bw).data = CxxVector::data(
        (((*bw).chunk.buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
    (*bw).pos = 0_usize;
}
pub unsafe fn Reserve_230(mut bw: *mut brunsli_internal_dec_BitWriter, mut n_bytes: usize) {
    if ((((((*bw).pos).wrapping_add(n_bytes))
        > (*std::cell::LazyCell::force_mut(&mut *&raw mut kBitWriterChunkSize_225)))
        as i64)
        != 0)
    {
        SwapBuffer_229(bw);
    }
}
pub unsafe fn EmitByte_231(mut bw: *mut brunsli_internal_dec_BitWriter, mut byte: i32) {
    (*(*bw).data.offset(((*bw).pos.postfix_inc()) as isize)) = (byte as u8);
    if ((byte) == (255)) {
        (*(*bw).data.offset(((*bw).pos.postfix_inc()) as isize)) = 0_u8;
    }
}
pub unsafe fn DischargeBitBuffer_232(mut bw: *mut brunsli_internal_dec_BitWriter) {
    Reserve_230(bw, 12_usize);
    if (HasZeroByte_227(((!(*bw).put_buffer) | (65535_u64))) != 0) {
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (56)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (48)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (40)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (32)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (24)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
        ({
            let _bw: *mut brunsli_internal_dec_BitWriter = bw;
            let _byte: i32 = (((((*bw).put_buffer) >> (16)) & (255_u64)) as i32);
            EmitByte_231(_bw, _byte)
        });
    } else {
        (*(*bw).data.offset(((*bw).pos) as isize)) =
            (((((*bw).put_buffer) >> (56)) & (255_u64)) as u8);
        (*(*bw)
            .data
            .offset((((*bw).pos).wrapping_add(1_usize)) as isize)) =
            (((((*bw).put_buffer) >> (48)) & (255_u64)) as u8);
        (*(*bw)
            .data
            .offset((((*bw).pos).wrapping_add(2_usize)) as isize)) =
            (((((*bw).put_buffer) >> (40)) & (255_u64)) as u8);
        (*(*bw)
            .data
            .offset((((*bw).pos).wrapping_add(3_usize)) as isize)) =
            (((((*bw).put_buffer) >> (32)) & (255_u64)) as u8);
        (*(*bw)
            .data
            .offset((((*bw).pos).wrapping_add(4_usize)) as isize)) =
            (((((*bw).put_buffer) >> (24)) & (255_u64)) as u8);
        (*(*bw)
            .data
            .offset((((*bw).pos).wrapping_add(5_usize)) as isize)) =
            (((((*bw).put_buffer) >> (16)) & (255_u64)) as u8);
        (*bw).pos = ((*bw).pos).wrapping_add(6_usize);
    }
    (*bw).put_buffer <<= 48;
    (*bw).put_bits += 48;
}
pub unsafe fn WriteBits_233(
    mut bw: *mut brunsli_internal_dec_BitWriter,
    mut nbits: i32,
    mut bits: u64,
) {
    if ((nbits) == (0)) {
        (*bw).healthy = false;
        return;
    }
    (*bw).put_bits -= nbits;
    (*bw).put_buffer |= ((bits) << ((*bw).put_bits));
    if (((*bw).put_bits) <= (16)) {
        DischargeBitBuffer_232(bw);
    }
}
pub unsafe fn EmitMarker_234(mut bw: *mut brunsli_internal_dec_BitWriter, mut marker: i32) {
    Reserve_230(bw, 2_usize);
    if !((marker) != (255)) {
        BrunsliDumpAndAbort_79(c"jpeg_data_writer.cc".as_ptr(), 133, c"EmitMarker".as_ptr());
        'loop_: while true {}
    };
    (*(*bw).data.offset(((*bw).pos.postfix_inc()) as isize)) = 255_u8;
    (*(*bw).data.offset(((*bw).pos.postfix_inc()) as isize)) = (marker as u8);
}
pub unsafe fn JumpToByteBoundary_235(
    mut bw: *mut brunsli_internal_dec_BitWriter,
    mut pad_bits: *mut *const i32,
    mut pad_bits_end: *const i32,
) -> bool {
    let mut n_bits: usize = ((((*bw).put_bits as u32) & (7_u32)) as usize);
    let mut pad_pattern: u8 = 0_u8;
    if (*pad_bits).is_null() {
        pad_pattern = ((((1_u32) << (n_bits)).wrapping_sub(1_u32)) as u8);
    } else {
        pad_pattern = 0_u8;
        let mut src: *const i32 = (*pad_bits);
        'loop_: while (n_bits.postfix_dec() != 0) {
            pad_pattern = ((pad_pattern as i32) << 1) as u8;
            if ((src) >= (pad_bits_end)) {
                return false;
            }
            pad_pattern = ((pad_pattern as i32) | (!(!((*(src.postfix_inc())) != 0)) as i32)) as u8;
        }
        (*pad_bits) = src;
    }
    Reserve_230(bw, 16_usize);
    'loop_: while (((*bw).put_bits) <= (56)) {
        let mut c: i32 = (((((*bw).put_buffer) >> (56)) & (255_u64)) as i32);
        EmitByte_231(bw, c);
        (*bw).put_buffer <<= 8;
        (*bw).put_bits += 8;
    }
    if (((*bw).put_bits) < (64)) {
        let mut pad_mask: i32 = (((255_u32) >> ((64) - ((*bw).put_bits))) as i32);
        let mut c: i32 =
            ((((((*bw).put_buffer) >> (56)) & (!pad_mask as u64)) | (pad_pattern as u64)) as i32);
        EmitByte_231(bw, c);
    }
    (*bw).put_buffer = 0_u64;
    (*bw).put_bits = 64;
    return true;
}
pub unsafe fn BitWriterFinish_236(mut bw: *mut brunsli_internal_dec_BitWriter) {
    if (((*bw).pos) == (0_usize)) {
        return;
    }
    (*bw).chunk.len = (*bw).pos;
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (*(*bw).output).as_mut(),
        (<RvalueRef<brunsli_internal_dec_OutputChunk>>::bind(
            &mut (*bw).chunk,
        ),),
    );
    {
        temporary!(__tmp_2: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2,
                brunsli_internal_dec_OutputChunk::constructor_2(
                    &raw mut __tmp_2,
                    std::ptr::null(),
                    0_usize
                )
            );
            assign!((*bw).chunk = RvalueRef(__tmp_2))
        })
    };
    (*bw).data = std::ptr::null_mut();
    (*bw).pos = 0_usize;
}
pub unsafe fn DCTCodingStateInit_237(mut s: *mut brunsli_internal_dec_DCTCodingState) {
    (*s).eob_run_ = 0;
    (*s).cur_ac_huff_ = std::ptr::null();
    CxxVector::clear((&mut (*s).refinement_bits_).bind_lvalue());
    CxxVector::reserve((&mut (*s).refinement_bits_).bind_lvalue(), (64_usize));
    (*s).refinement_bits_count_ = 0_usize;
}
pub unsafe fn Flush_238(
    mut s: *mut brunsli_internal_dec_DCTCodingState,
    mut bw: *mut brunsli_internal_dec_BitWriter,
) {
    if (((*s).eob_run_) > (0)) {
        let mut nbits: i32 = Log2FloorNonZero_74(((*s).eob_run_ as u32));
        let mut symbol: i32 = ((nbits) << (4_u32));
        ({
            let _nbits: i32 = (*(*s).cur_ac_huff_).depth[(symbol) as usize];
            let _bits: u64 = ((*(*s).cur_ac_huff_).code[(symbol) as usize] as u64);
            WriteBits_233(bw, _nbits, _bits)
        });
        if ((nbits) > (0)) {
            ({
                let _nbits: i32 = nbits;
                let _bits: u64 = ((((*s).eob_run_) & (((1) << (nbits)) - (1))) as u64);
                WriteBits_233(bw, _nbits, _bits)
            });
        }
        (*s).eob_run_ = 0;
    }
    let mut num_words: usize = (((*s).refinement_bits_count_) >> (4));
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (num_words)) {
            'for_body: {
                WriteBits_233(
                    bw,
                    16,
                    ((*CxxVector::element((&mut (*s).refinement_bits_).bind_lvalue(), (i))) as u64),
                );
            }
            i.prefix_inc();
        }
    }
    let mut tail: usize = (((*s).refinement_bits_count_) & (15_usize));
    if (tail != 0) {
        WriteBits_233(
            bw,
            (tail as i32),
            ((*CxxVector::back((&mut (*s).refinement_bits_).bind_lvalue())) as u64),
        );
    }
    CxxVector::clear((&mut (*s).refinement_bits_).bind_lvalue());
    (*s).refinement_bits_count_ = 0_usize;
}
pub unsafe fn BufferEndOfBand_239(
    mut s: *mut brunsli_internal_dec_DCTCodingState,
    mut ac_huff: *const brunsli_HuffmanCodeTable,
    mut new_bits_array: *const i32,
    mut new_bits_count: usize,
    mut bw: *mut brunsli_internal_dec_BitWriter,
) -> bool {
    if (((*s).eob_run_) == (0)) {
        (*s).cur_ac_huff_ = ac_huff;
    }
    (*s).eob_run_.prefix_inc();
    if (new_bits_count != 0) {
        let mut new_bits: u64 = 0_u64;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (new_bits_count)) {
                'for_body: {
                    new_bits =
                        (((new_bits) << (1)) | ((*new_bits_array.offset((i) as isize)) as u64));
                }
                i.prefix_inc();
            }
        }
        let mut tail: usize = (((*s).refinement_bits_count_) & (15_usize));
        if (tail != 0) {
            let mut stuff_bits_count: usize = (({
                temporary!(__tmp_3: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_4: u64 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_3 = ((16_usize).wrapping_sub(tail) as u64));
                    temporary!(__tmp_4 = (new_bits_count as u64));
                    (*{
                        let __a: *const _ = (&mut __tmp_3);
                        let __b: *const _ = (&mut __tmp_4);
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
            }) as usize);
            let mut stuff_bits: u16 =
                (((new_bits) >> ((new_bits_count).wrapping_sub(stuff_bits_count))) as u16);
            stuff_bits = ((stuff_bits as u32)
                & (((1_u32) << (stuff_bits_count)).wrapping_sub(1_u32)))
                as u16;
            (*CxxVector::back((&mut (*s).refinement_bits_).bind_lvalue())) =
                (((((*CxxVector::back((&mut (*s).refinement_bits_).bind_lvalue())) as i32)
                    << (stuff_bits_count))
                    | (stuff_bits as i32)) as u16);
            new_bits_count = (new_bits_count).wrapping_sub(stuff_bits_count);
            (*s).refinement_bits_count_ =
                ((*s).refinement_bits_count_).wrapping_add(stuff_bits_count);
        }
        'loop_: while ((new_bits_count) >= (16_usize)) {
            CxxVector::push_back_rvalue(
                (&mut (*s).refinement_bits_).bind_lvalue(),
                (&mut (((new_bits) >> ((new_bits_count).wrapping_sub(16_usize))) as u16))
                    .bind_rvalue(),
            );
            new_bits_count = (new_bits_count).wrapping_sub(16_usize);
            (*s).refinement_bits_count_ = ((*s).refinement_bits_count_).wrapping_add(16_usize);
        }
        if (new_bits_count != 0) {
            CxxVector::push_back_rvalue(
                (&mut (*s).refinement_bits_).bind_lvalue(),
                (&mut (((new_bits) & ((((1_u32) << (new_bits_count)).wrapping_sub(1_u32)) as u64))
                    as u16))
                    .bind_rvalue(),
            );
            (*s).refinement_bits_count_ =
                ((*s).refinement_bits_count_).wrapping_add(new_bits_count);
        }
    }
    if (((*s).refinement_bits_count_)
        > (((32767) * ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) - (1)))
            as usize))
    {
        return false;
    }
    if (((*s).eob_run_) == (32767)) {
        Flush_238(s, bw);
    }
    return true;
}
pub unsafe fn BuildHuffmanCodeTable_240(
    huff: LvalueRef<Const<brunsli_JPEGHuffmanCode>>,
    mut table: *mut brunsli_HuffmanCodeTable,
) -> bool {
    let huff = (huff.as_ptr() as *const brunsli_JPEGHuffmanCode);
    let mut huff_code: [i32; 256] = [0_i32; 256];
    let mut huff_size: [u32; 257] = [0_u32; 257];
    let mut p: i32 = 0;
    {
        let mut l: usize = 1_usize;
        'loop_: while ((l)
            <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7))
                as usize))
        {
            'for_body: {
                let mut i: i32 = (&(*huff)).counts[(l)];
                if (((p) + (i))
                    > ((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kJpegHuffmanAlphabetSize_8,
                    )) + (1)))
                {
                    return false;
                }
                'loop_: while (i.postfix_dec() != 0) {
                    huff_size[(p.postfix_inc()) as usize] = (l as u32);
                }
            }
            l.prefix_inc();
        }
    }
    if ((p) == (0)) {
        return true;
    }
    let mut last_p: i32 = ((p) - (1));
    huff_size[(last_p) as usize] = 0_u32;
    let mut code: i32 = 0;
    let mut si: u32 = huff_size[(0) as usize];
    p = 0;
    'loop_: while (huff_size[(p) as usize] != 0) {
        'loop_: while ((huff_size[(p) as usize]) == (si)) {
            huff_code[(p.postfix_inc()) as usize] = code;
            code.postfix_inc();
        }
        code <<= 1;
        si.postfix_inc();
    }
    p = 0;
    'loop_: while ((p) < (last_p)) {
        'for_body: {
            let mut i: i32 = (&(*huff)).values[(p as usize)];
            (*table).depth[(i) as usize] = (huff_size[(p) as usize] as i32);
            (*table).code[(i) as usize] = huff_code[(p) as usize];
        }
        p.postfix_inc();
    }
    return true;
}
pub unsafe fn EncodeSOI_241(mut state: *mut brunsli_internal_dec_SerializationState) -> bool {
    {
        temporary!(__tmp_7: [ u8 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_6: CxxInitializerList<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ((*state).output_queue).push(
            ({
                let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
                brunsli_internal_dec_OutputChunk::constructor_7(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_5,
                        brunsli_internal_dec_OutputChunk::constructor_4(
                            &raw mut __tmp_5,
                            ParameterObject::bind(temporary!(
                                __tmp_6 = CxxInitializerList::new(
                                    (temporary!(__tmp_7 = [255_u8, 216_u8,]) as *const u8),
                                    2
                                )
                            ))
                        )
                    )),
                );
                __v
            }),
        )
    };
    return true;
}
pub unsafe fn EncodeEOI_242(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    {
        temporary!(__tmp_10: [ u8 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_9: CxxInitializerList<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ((*state).output_queue).push(
            ({
                let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
                brunsli_internal_dec_OutputChunk::constructor_7(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_8,
                        brunsli_internal_dec_OutputChunk::constructor_4(
                            &raw mut __tmp_8,
                            ParameterObject::bind(temporary!(
                                __tmp_9 = CxxInitializerList::new(
                                    (temporary!(__tmp_10 = [255_u8, 217_u8,]) as *const u8),
                                    2
                                )
                            ))
                        )
                    )),
                );
                __v
            }),
        )
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        ((*state).output_queue).as_mut(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(&(*jpg).tail_data),),
    );
    return true;
}
pub unsafe fn EncodeSOF_243(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut marker: u8,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    if ((marker as i32) <= (194)) {
        (*state).is_progressive = ((marker as i32) == (194));
    }
    let n_comps: usize = CxxVector::size((&(*jpg).components).bind_lvalue_const());
    let marker_len: usize = (8_usize).wrapping_add((3_usize).wrapping_mul(n_comps));
    {
        temporary!(__tmp_11: u64 = ZeroInitialization::zero_init());
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            ((*state).output_queue).as_mut(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_11 = ((marker_len).wrapping_add(2_usize) as u64)
            )),),
        );
    };
    let mut data: *mut u8 = CxxVector::data(
        (((*{
            let __n = ((*state).output_queue).len() - 1;
            &mut ((&mut (*state)).output_queue)[__n]
        })
        .buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    (*data.offset((pos.postfix_inc()) as isize)) = 255_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = marker;
    (*data.offset((pos.postfix_inc()) as isize)) = (((marker_len) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (marker_len as u8);
    (*data.offset((pos.postfix_inc()) as isize)) =
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegPrecision_224)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = ((((*jpg).height) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = ((((*jpg).height as u32) & (255_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = ((((*jpg).width) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = ((((*jpg).width as u32) & (255_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (n_comps as u8);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (n_comps)) {
            'for_body: {
                (*data.offset((pos.postfix_inc()) as isize)) =
                    ((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i))).id
                        as u8);
                (*data.offset((pos.postfix_inc()) as isize)) = (((((*CxxVector::element_const(
                    (&(*jpg).components).bind_lvalue_const(),
                    (i),
                ))
                .h_samp_factor)
                    << (4_u32))
                    | ((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                        .v_samp_factor))
                    as u8);
                let quant_idx: usize =
                    ((*CxxVector::element_const((&(*jpg).components).bind_lvalue_const(), (i)))
                        .quant_idx as usize);
                if ((quant_idx) >= (CxxVector::size((&(*jpg).quant).bind_lvalue_const()))) {
                    return false;
                }
                (*data.offset((pos.postfix_inc()) as isize)) =
                    ((*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (quant_idx)))
                        .index as u8);
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub unsafe fn EncodeSOS_244(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    scan_info: LvalueRef<Const<brunsli_JPEGScanInfo>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let scan_info = (scan_info.as_ptr() as *const brunsli_JPEGScanInfo);
    let n_scans: usize = (*scan_info).num_components;
    let marker_len: usize = (6_usize).wrapping_add((2_usize).wrapping_mul(n_scans));
    {
        temporary!(__tmp_12: u64 = ZeroInitialization::zero_init());
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            ((*state).output_queue).as_mut(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_12 = ((marker_len).wrapping_add(2_usize) as u64)
            )),),
        );
    };
    let mut data: *mut u8 = CxxVector::data(
        (((*{
            let __n = ((*state).output_queue).len() - 1;
            &mut ((&mut (*state)).output_queue)[__n]
        })
        .buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    (*data.offset((pos.postfix_inc()) as isize)) = 255_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = 218_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = (((marker_len) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (marker_len as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (n_scans as u8);
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i) < (n_scans)) {
            'for_body: {
                let si: *const brunsli_JPEGComponentScanInfo = &(&(*scan_info)).components[(i)];
                if (((*si).comp_idx as usize)
                    >= (CxxVector::size((&(*jpg).components).bind_lvalue_const())))
                {
                    return false;
                }
                (*data.offset((pos.postfix_inc()) as isize)) = ((*CxxVector::element_const(
                    (&(*jpg).components).bind_lvalue_const(),
                    ((*si).comp_idx as usize),
                ))
                .id as u8);
                (*data.offset((pos.postfix_inc()) as isize)) =
                    (((((*si).dc_tbl_idx) << (4_u32)) + ((*si).ac_tbl_idx)) as u8);
            }
            i.prefix_inc();
        }
    }
    (*data.offset((pos.postfix_inc()) as isize)) = ((*scan_info).Ss as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = ((*scan_info).Se as u8);
    (*data.offset((pos.postfix_inc()) as isize)) =
        (((((*scan_info).Ah) << (4_u32)) | ((*scan_info).Al)) as u8);
    return true;
}
pub unsafe fn EncodeDHT_245(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let huffman_code: *const CxxVector<brunsli_JPEGHuffmanCode> = &(*jpg).huffman_code;
    let mut marker_len: usize = 2_usize;
    {
        let mut i: usize = ((*state).dht_index as usize);
        'loop_: while ((i) < (CxxVector::size((huffman_code).bind_lvalue_const()))) {
            'for_body: {
                let huff: *const brunsli_JPEGHuffmanCode =
                    &(*CxxVector::element_const((huffman_code).bind_lvalue_const(), (i)));
                marker_len = (marker_len).wrapping_add(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7))
                        as usize),
                );
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ((j) < (17)) {
                        'for_body: {
                            marker_len =
                                (marker_len).wrapping_add(((&(*huff)).counts[(j)] as usize));
                        }
                        j.prefix_inc();
                    }
                }
                if (*huff).is_last {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_13: u64 = ZeroInitialization::zero_init());
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            ((*state).output_queue).as_mut(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_13 = ((marker_len).wrapping_add(2_usize) as u64)
            )),),
        );
    };
    let mut data: *mut u8 = CxxVector::data(
        (((*{
            let __n = ((*state).output_queue).len() - 1;
            &mut ((&mut (*state)).output_queue)[__n]
        })
        .buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    (*data.offset((pos.postfix_inc()) as isize)) = 255_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = 196_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = (((marker_len) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (marker_len as u8);
    'loop_: while true {
        let huffman_code_index: usize = ((*state).dht_index.postfix_inc() as usize);
        if ((huffman_code_index) >= (CxxVector::size((huffman_code).bind_lvalue_const()))) {
            return false;
        }
        let huff: *const brunsli_JPEGHuffmanCode =
            &(*CxxVector::element_const((huffman_code).bind_lvalue_const(), (huffman_code_index)));
        let mut index: usize = ((*huff).slot_id as usize);
        let mut huff_table: *mut brunsli_HuffmanCodeTable = std::ptr::null_mut();
        if (((index) & (16_usize)) != 0) {
            index = (index).wrapping_sub(16_usize);
            huff_table =
                (&mut (*CxxVector::element((&mut (*state).ac_huff_table).bind_lvalue(), (index)))
                    as *mut brunsli_HuffmanCodeTable);
        } else {
            huff_table =
                (&mut (*CxxVector::element((&mut (*state).dc_huff_table).bind_lvalue(), (index)))
                    as *mut brunsli_HuffmanCodeTable);
        }
        if !(BuildHuffmanCodeTable_240(LvalueRef::bind(huff), huff_table)) {
            return false;
        }
        let mut total_count: usize = 0_usize;
        let mut max_length: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (17)) {
                'for_body: {
                    if (((&(*huff)).counts[(i)]) != (0)) {
                        max_length = i;
                    }
                    total_count = (total_count).wrapping_add(((&(*huff)).counts[(i)] as usize));
                }
                i.prefix_inc();
            }
        }
        total_count.prefix_dec();
        (*data.offset((pos.postfix_inc()) as isize)) = ((*huff).slot_id as u8);
        {
            let mut i: usize = 1_usize;
            'loop_: while ((i)
                <= ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJpegHuffmanMaxBitLength_7))
                    as usize))
            {
                'for_body: {
                    (*data.offset((pos.postfix_inc()) as isize)) = ((if ((i) == (max_length)) {
                        (((&(*huff)).counts[(i)]) - (1))
                    } else {
                        (&(*huff)).counts[(i)]
                    }) as u8);
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (total_count)) {
                'for_body: {
                    (*data.offset((pos.postfix_inc()) as isize)) = ((&(*huff)).values[(i)] as u8);
                }
                i.prefix_inc();
            }
        }
        if (*huff).is_last {
            break;
        }
    }
    return true;
}
pub unsafe fn EncodeDQT_246(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut marker_len: i32 = 2;
    {
        let mut i: usize = ((*state).dqt_index as usize);
        'loop_: while ((i) < (CxxVector::size((&(*jpg).quant).bind_lvalue_const()))) {
            'for_body: {
                let table: *const brunsli_JPEGQuantTable =
                    &(*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (i)));
                marker_len += ((1)
                    + ((if ((*table).precision != 0) { 2 } else { 1 })
                        * (*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3))));
                if (*table).is_last {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            ((*state).output_queue).as_mut(),
            (<RvalueRef<i32>>::bind(temporary!(
                __tmp_14 = ((marker_len) + (2))
            )),),
        );
    };
    let mut data: *mut u8 = CxxVector::data(
        (((*{
            let __n = ((*state).output_queue).len() - 1;
            &mut ((&mut (*state)).output_queue)[__n]
        })
        .buffer)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const CxxVector<u8> as *mut CxxVector<u8>
            }))
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    (*data.offset((pos.postfix_inc()) as isize)) = 255_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = 219_u8;
    (*data.offset((pos.postfix_inc()) as isize)) = (((marker_len) >> (8_u32)) as u8);
    (*data.offset((pos.postfix_inc()) as isize)) = (((marker_len as u32) & (255_u32)) as u8);
    'loop_: while true {
        let idx: usize = ((*state).dqt_index.postfix_inc() as usize);
        if ((idx) >= (CxxVector::size((&(*jpg).quant).bind_lvalue_const()))) {
            return false;
        }
        let table: *const brunsli_JPEGQuantTable =
            &(*CxxVector::element_const((&(*jpg).quant).bind_lvalue_const(), (idx)));
        (*data.offset((pos.postfix_inc()) as isize)) =
            (((((*table).precision) << (4_u32)) + ((*table).index)) as u8);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i)
                < ((*std::cell::LazyCell::force_mut(&mut *&raw mut kDCTBlockSize_3)) as usize))
            {
                'for_body: {
                    let mut val_idx: i32 = ((*std::cell::LazyCell::force_mut(
                        &mut *&raw mut kJPEGNaturalOrder_13,
                    ))[(i)] as i32);
                    let mut val: i32 = (&(*table)).values[(val_idx as usize)];
                    if ((*table).precision != 0) {
                        (*data.offset((pos.postfix_inc()) as isize)) = (((val) >> (8_u32)) as u8);
                    }
                    (*data.offset((pos.postfix_inc()) as isize)) =
                        (((val as u32) & (255_u32)) as u8);
                }
                i.prefix_inc();
            }
        }
        if (*table).is_last {
            break;
        }
    }
    return true;
}
pub unsafe fn EncodeDRI_247(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    (*state).seen_dri_marker = true;
    object!(
        dri_marker,
        (brunsli_internal_dec_OutputChunk),
        |dri_marker| {
            temporary!(__tmp_16: [ u8 ; 6] = ZeroInitialization::zero_init());
            temporary!(__tmp_15: CxxInitializerList<u8> = ZeroInitialization::zero_init());
            brunsli_internal_dec_OutputChunk::constructor_4(
                dri_marker,
                ParameterObject::bind(temporary!(
                    __tmp_15 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_16 = [
                                255_u8,
                                221_u8,
                                0_u8,
                                4_u8,
                                ((((*jpg).restart_interval) >> (8)) as u8),
                                ((((*jpg).restart_interval) & (255)) as u8),
                            ]
                        ) as *const u8),
                        6
                    )
                )),
            )
        }
    );
    ((*state).output_queue).push(
        ({
            let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
            brunsli_internal_dec_OutputChunk::constructor_7(
                &raw mut __v,
                RvalueRef::bind(&mut dri_marker),
            );
            __v
        }),
    );
    return true;
}
pub unsafe fn EncodeRestart_248(
    mut marker: u8,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    {
        temporary!(__tmp_19: [ u8 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_18: CxxInitializerList<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ((*state).output_queue).push(
            ({
                let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
                brunsli_internal_dec_OutputChunk::constructor_7(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_17,
                        brunsli_internal_dec_OutputChunk::constructor_4(
                            &raw mut __tmp_17,
                            ParameterObject::bind(temporary!(
                                __tmp_18 = CxxInitializerList::new(
                                    (temporary!(__tmp_19 = [255_u8, marker,]) as *const u8),
                                    2
                                )
                            ))
                        )
                    )),
                );
                __v
            }),
        )
    };
    return true;
}
pub unsafe fn EncodeAPP_249(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut marker: u8,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut app_index: usize = ((*state).app_index.postfix_inc() as usize);
    if ((app_index) >= (CxxVector::size((&(*jpg).app_data).bind_lvalue_const()))) {
        return false;
    }
    {
        temporary!(__tmp_22: [ u8 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_21: CxxInitializerList<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ((*state).output_queue).push(
            ({
                let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
                brunsli_internal_dec_OutputChunk::constructor_7(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_20,
                        brunsli_internal_dec_OutputChunk::constructor_4(
                            &raw mut __tmp_20,
                            ParameterObject::bind(temporary!(
                                __tmp_21 = CxxInitializerList::new(
                                    (temporary!(__tmp_22 = [255_u8,]) as *const u8),
                                    1
                                )
                            ))
                        )
                    )),
                );
                __v
            }),
        )
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        ((*state).output_queue).as_mut(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            &(*CxxVector::element_const((&(*jpg).app_data).bind_lvalue_const(), (app_index))),
        ),),
    );
    return true;
}
pub unsafe fn EncodeCOM_250(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut com_index: usize = ((*state).com_index.postfix_inc() as usize);
    if ((com_index) >= (CxxVector::size((&(*jpg).com_data).bind_lvalue_const()))) {
        return false;
    }
    {
        temporary!(__tmp_25: [ u8 ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_24: CxxInitializerList<u8> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init());
        ((*state).output_queue).push(
            ({
                let mut __v: brunsli_internal_dec_OutputChunk = ZeroInitialization::zero_init();
                brunsli_internal_dec_OutputChunk::constructor_7(
                    &raw mut __v,
                    RvalueRef::bind(temporary!(
                        __tmp_23,
                        brunsli_internal_dec_OutputChunk::constructor_4(
                            &raw mut __tmp_23,
                            ParameterObject::bind(temporary!(
                                __tmp_24 = CxxInitializerList::new(
                                    (temporary!(__tmp_25 = [255_u8,]) as *const u8),
                                    1
                                )
                            ))
                        )
                    )),
                );
                __v
            }),
        )
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        ((*state).output_queue).as_mut(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            &(*CxxVector::element_const((&(*jpg).com_data).bind_lvalue_const(), (com_index))),
        ),),
    );
    return true;
}
pub unsafe fn EncodeInterMarkerData_251(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let mut index: usize = ((*state).data_index.postfix_inc() as usize);
    if ((index) >= (CxxVector::size((&(*jpg).inter_marker_data).bind_lvalue_const()))) {
        return false;
    }
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        ((*state).output_queue).as_mut(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            &(*CxxVector::element_const((&(*jpg).inter_marker_data).bind_lvalue_const(), (index))),
        ),),
    );
    return true;
}
pub unsafe fn EncodeDCTBlockSequential_252(
    mut coeffs: *const i16,
    dc_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut num_zero_runs: i32,
    mut last_dc_coeff: *mut i16,
    mut bw: *mut brunsli_internal_dec_BitWriter,
) -> bool {
    let dc_huff = (dc_huff.as_ptr() as *const brunsli_HuffmanCodeTable);
    let ac_huff = (ac_huff.as_ptr() as *const brunsli_HuffmanCodeTable);
    let mut temp2: i16 = 0_i16;
    let mut temp: i16 = 0_i16;
    temp2 = (*coeffs.offset((0) as isize));
    temp = (((temp2 as i32) - ((*last_dc_coeff) as i32)) as i16);
    (*last_dc_coeff) = temp2;
    temp2 = temp;
    if ((temp as i32) < (0)) {
        temp = (-(temp as i32) as i16);
        temp2.postfix_dec();
    }
    let mut dc_nbits: i32 = if ((temp as i32) == (0)) {
        0
    } else {
        ((Log2FloorNonZero_74((temp as u32))) + (1))
    };
    ({
        let _nbits: i32 = (*dc_huff).depth[(dc_nbits) as usize];
        let _bits: u64 = ((*dc_huff).code[(dc_nbits) as usize] as u64);
        WriteBits_233(bw, _nbits, _bits)
    });
    if ((dc_nbits) > (0)) {
        ({
            let _nbits: i32 = dc_nbits;
            let _bits: u64 =
                (((temp2 as u32) & (((1_u32) << (dc_nbits)).wrapping_sub(1_u32))) as u64);
            WriteBits_233(bw, _nbits, _bits)
        });
    }
    let mut r: i32 = 0;
    {
        let mut k: i32 = 1;
        'loop_: while ((k) < (64)) {
            'for_body: {
                if ((({
                    temp = (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    ));
                    temp
                }) as i32)
                    == (0))
                {
                    r.postfix_inc();
                    break 'for_body;
                }
                if ((temp as i32) < (0)) {
                    temp = (-(temp as i32) as i16);
                    temp2 = (!(temp as i32) as i16);
                } else {
                    temp2 = temp;
                }
                'loop_: while ((r) > (15)) {
                    ({
                        let _nbits: i32 = (*ac_huff).depth[(240) as usize];
                        let _bits: u64 = ((*ac_huff).code[(240) as usize] as u64);
                        WriteBits_233(bw, _nbits, _bits)
                    });
                    r -= 16;
                }
                let mut ac_nbits: i32 = ((Log2FloorNonZero_74((temp as u32))) + (1));
                let mut symbol: i32 = (((r) << (4_u32)) + (ac_nbits));
                ({
                    let _nbits: i32 = (*ac_huff).depth[(symbol) as usize];
                    let _bits: u64 = ((*ac_huff).code[(symbol) as usize] as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                ({
                    let _nbits: i32 = ac_nbits;
                    let _bits: u64 = (((temp2 as i32) & (((1) << (ac_nbits)) - (1))) as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                r = 0;
            }
            k.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (num_zero_runs)) {
            'for_body: {
                ({
                    let _nbits: i32 = (*ac_huff).depth[(240) as usize];
                    let _bits: u64 = ((*ac_huff).code[(240) as usize] as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                r -= 16;
            }
            i.prefix_inc();
        }
    }
    if ((r) > (0)) {
        ({
            let _nbits: i32 = (*ac_huff).depth[(0) as usize];
            let _bits: u64 = ((*ac_huff).code[(0) as usize] as u64);
            WriteBits_233(bw, _nbits, _bits)
        });
    }
    return true;
}
pub unsafe fn EncodeDCTBlockProgressive_253(
    mut coeffs: *const i16,
    dc_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut num_zero_runs: i32,
    mut coding_state: *mut brunsli_internal_dec_DCTCodingState,
    mut last_dc_coeff: *mut i16,
    mut bw: *mut brunsli_internal_dec_BitWriter,
) -> bool {
    let dc_huff = (dc_huff.as_ptr() as *const brunsli_HuffmanCodeTable);
    let ac_huff = (ac_huff.as_ptr() as *const brunsli_HuffmanCodeTable);
    let mut eob_run_allowed: bool = ((Ss) > (0));
    let mut temp2: i16 = 0_i16;
    let mut temp: i16 = 0_i16;
    if ((Ss) == (0)) {
        temp2 = ((((*coeffs.offset((0) as isize)) as i32) >> (Al)) as i16);
        temp = (((temp2 as i32) - ((*last_dc_coeff) as i32)) as i16);
        (*last_dc_coeff) = temp2;
        temp2 = temp;
        if ((temp as i32) < (0)) {
            temp = (-(temp as i32) as i16);
            temp2.postfix_dec();
        }
        let mut nbits: i32 = if ((temp as i32) == (0)) {
            0
        } else {
            ((Log2FloorNonZero_74((temp as u32))) + (1))
        };
        ({
            let _nbits: i32 = (*dc_huff).depth[(nbits) as usize];
            let _bits: u64 = ((*dc_huff).code[(nbits) as usize] as u64);
            WriteBits_233(bw, _nbits, _bits)
        });
        if ((nbits) > (0)) {
            ({
                let _nbits: i32 = nbits;
                let _bits: u64 = (((temp2 as i32) & (((1) << (nbits)) - (1))) as u64);
                WriteBits_233(bw, _nbits, _bits)
            });
        }
        Ss.prefix_inc();
    }
    if ((Ss) > (Se)) {
        return true;
    }
    let mut r: i32 = 0;
    {
        let mut k: i32 = Ss;
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                if ((({
                    temp = (*coeffs.offset(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                            [(k) as usize]) as isize,
                    ));
                    temp
                }) as i32)
                    == (0))
                {
                    r.postfix_inc();
                    break 'for_body;
                }
                if ((temp as i32) < (0)) {
                    temp = (-(temp as i32) as i16);
                    temp = ((temp as i32) >> Al) as i16;
                    temp2 = (!(temp as i32) as i16);
                } else {
                    temp = ((temp as i32) >> Al) as i16;
                    temp2 = temp;
                }
                if ((temp as i32) == (0)) {
                    r.postfix_inc();
                    break 'for_body;
                }
                Flush_238(coding_state, bw);
                'loop_: while ((r) > (15)) {
                    ({
                        let _nbits: i32 = (*ac_huff).depth[(240) as usize];
                        let _bits: u64 = ((*ac_huff).code[(240) as usize] as u64);
                        WriteBits_233(bw, _nbits, _bits)
                    });
                    r -= 16;
                }
                let mut nbits: i32 = ((Log2FloorNonZero_74((temp as u32))) + (1));
                let mut symbol: i32 = (((r) << (4_u32)) + (nbits));
                ({
                    let _nbits: i32 = (*ac_huff).depth[(symbol) as usize];
                    let _bits: u64 = ((*ac_huff).code[(symbol) as usize] as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                ({
                    let _nbits: i32 = nbits;
                    let _bits: u64 = (((temp2 as i32) & (((1) << (nbits)) - (1))) as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                r = 0;
            }
            k.prefix_inc();
        }
    }
    if ((num_zero_runs) > (0)) {
        Flush_238(coding_state, bw);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (num_zero_runs)) {
                'for_body: {
                    ({
                        let _nbits: i32 = (*ac_huff).depth[(240) as usize];
                        let _bits: u64 = ((*ac_huff).code[(240) as usize] as u64);
                        WriteBits_233(bw, _nbits, _bits)
                    });
                    r -= 16;
                }
                i.prefix_inc();
            }
        }
    }
    if ((r) > (0)) {
        BufferEndOfBand_239(coding_state, (ac_huff), std::ptr::null(), 0_usize, bw);
        if !(eob_run_allowed) {
            Flush_238(coding_state, bw);
        }
    }
    return true;
}
pub unsafe fn EncodeRefinementBits_254(
    mut coeffs: *const i16,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut coding_state: *mut brunsli_internal_dec_DCTCodingState,
    mut bw: *mut brunsli_internal_dec_BitWriter,
) -> bool {
    let ac_huff = (ac_huff.as_ptr() as *const brunsli_HuffmanCodeTable);
    let mut eob_run_allowed: bool = ((Ss) > (0));
    if ((Ss) == (0)) {
        WriteBits_233(
            bw,
            1,
            (((((*coeffs.offset((0) as isize)) as i32) >> (Al)) & (1)) as u64),
        );
        Ss.prefix_inc();
    }
    if ((Ss) > (Se)) {
        return true;
    }
    let mut abs_values: [i32; 64] = [0_i32; 64];
    let mut eob: i32 = 0;
    {
        let mut k: i32 = Ss;
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                let abs_val: i16 = ((((*coeffs.offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                        [(k) as usize]) as isize,
                )) as i32)
                    .abs()) as i16);
                abs_values[(k) as usize] = ((abs_val as i32) >> (Al));
                if ((abs_values[(k) as usize]) == (1)) {
                    eob = k;
                }
            }
            k.postfix_inc();
        }
    }
    let mut r: i32 = 0;
    let mut refinement_bits: [i32; 64] = [0_i32; 64];
    let mut refinement_bits_count: usize = 0_usize;
    {
        let mut k: i32 = Ss;
        'loop_: while ((k) <= (Se)) {
            'for_body: {
                if ((abs_values[(k) as usize]) == (0)) {
                    r.postfix_inc();
                    break 'for_body;
                }
                'loop_: while ((r) > (15)) && ((k) <= (eob)) {
                    Flush_238(coding_state, bw);
                    ({
                        let _nbits: i32 = (*ac_huff).depth[(240) as usize];
                        let _bits: u64 = ((*ac_huff).code[(240) as usize] as u64);
                        WriteBits_233(bw, _nbits, _bits)
                    });
                    r -= 16;
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while ((i) < (refinement_bits_count)) {
                            'for_body: {
                                WriteBits_233(bw, 1, (refinement_bits[(i)] as u64));
                            }
                            i.prefix_inc();
                        }
                    }
                    refinement_bits_count = 0_usize;
                }
                if ((abs_values[(k) as usize]) > (1)) {
                    refinement_bits[(refinement_bits_count.postfix_inc())] =
                        (((abs_values[(k) as usize] as u32) & (1_u32)) as i32);
                    break 'for_body;
                }
                Flush_238(coding_state, bw);
                let mut symbol: i32 = (((r) << (4_u32)) + (1));
                let mut new_non_zero_bit: i32 = if (((*coeffs.offset(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut kJPEGNaturalOrder_13))
                        [(k) as usize]) as isize,
                )) as i32)
                    < (0))
                {
                    0
                } else {
                    1
                };
                ({
                    let _nbits: i32 = (*ac_huff).depth[(symbol) as usize];
                    let _bits: u64 = ((*ac_huff).code[(symbol) as usize] as u64);
                    WriteBits_233(bw, _nbits, _bits)
                });
                WriteBits_233(bw, 1, (new_non_zero_bit as u64));
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ((i) < (refinement_bits_count)) {
                        'for_body: {
                            WriteBits_233(bw, 1, (refinement_bits[(i)] as u64));
                        }
                        i.prefix_inc();
                    }
                }
                refinement_bits_count = 0_usize;
                r = 0;
            }
            k.postfix_inc();
        }
    }
    if ((r) > (0)) || (refinement_bits_count != 0) {
        if !(BufferEndOfBand_239(
            coding_state,
            (ac_huff),
            (refinement_bits.as_mut_ptr()).cast_const(),
            refinement_bits_count,
            bw,
        )) {
            return false;
        }
        if !(eob_run_allowed) {
            Flush_238(coding_state, bw);
        }
    }
    return true;
}
pub unsafe fn DoEncodeScan_255(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let parsing_state = (parsing_state.as_ptr() as *const brunsli_internal_dec_State);
    let scan_info: *const brunsli_JPEGScanInfo = &(*CxxVector::element_const(
        (&(*jpg).scan_info).bind_lvalue_const(),
        ((*state).scan_index as usize),
    ));
    let ss: *mut brunsli_internal_dec_EncodeScanState = &mut (*state).scan_state;
    let restart_interval: i32 = if (*state).seen_dri_marker {
        (*jpg).restart_interval
    } else {
        0
    };
    let get_next_extra_zero_run_index: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).extra_zero_runs_pos)
                < (CxxVector::size((&(*scan_info).extra_zero_runs).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).extra_zero_runs).bind_lvalue_const(),
                    ((*ss).extra_zero_runs_pos),
                ))
                .block_idx;
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    let get_next_reset_point: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).next_reset_point_pos)
                < (CxxVector::size((&(*scan_info).reset_points).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).reset_points).bind_lvalue_const(),
                    ((*ss).next_reset_point_pos.postfix_inc()),
                ));
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    if (((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32)) {
        if !(EncodeSOS_244(LvalueRef::bind(jpg), LvalueRef::bind(scan_info), state)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        BitWriterInit_228(
            (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter),
            (&mut (*state).output_queue as *mut Vec<brunsli_internal_dec_OutputChunk>),
        );
        DCTCodingStateInit_237(
            (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState),
        );
        (*ss).restarts_to_go = restart_interval;
        (*ss).next_restart_marker = 0;
        (*ss).block_scan_index = 0;
        (*ss).extra_zero_runs_pos = 0_usize;
        (*ss).next_extra_zero_run_index = (get_next_extra_zero_run_index.call()).clone();
        (*ss).next_reset_point_pos = 0_usize;
        (*ss).next_reset_point = (get_next_reset_point.call()).clone();
        (*ss).mcu_y = 0;
        {
            let mut __tmp_26 = { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_26) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_26)
        };
        (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_BODY;
    }
    let mut bw: *mut brunsli_internal_dec_BitWriter =
        (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter);
    let mut coding_state: *mut brunsli_internal_dec_DCTCodingState =
        (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState);
    if !(((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32)) {
        BrunsliDumpAndAbort_79(
            c"jpeg_data_writer.cc".as_ptr(),
            741,
            c"DoEncodeScan".as_ptr(),
        );
        'loop_: while true {}
    };
    let is_interleaved: bool = (((*scan_info).num_components) > (1_usize));
    let base_component: *const brunsli_JPEGComponent = &(*CxxVector::element_const(
        (&(*jpg).components).bind_lvalue_const(),
        ((&(*scan_info)).components[(0_usize)].comp_idx as usize),
    ));
    let h_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).h_samp_factor
    };
    let v_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).v_samp_factor
    };
    let MCUs_per_row: i32 = ({
        let _a: i32 = (((*jpg).width) * (h_group));
        let _b: i32 = ((8) * ((*jpg).max_h_samp_factor));
        DivCeil_226(_a, _b)
    });
    let MCU_rows: i32 = ({
        let _a: i32 = (((*jpg).height) * (v_group));
        let _b: i32 = ((8) * ((*jpg).max_v_samp_factor));
        DivCeil_226(_a, _b)
    });
    let is_progressive: bool = (*state).is_progressive;
    let Al: i32 = if is_progressive { (*scan_info).Al } else { 0 };
    let Ss: i32 = if is_progressive { (*scan_info).Ss } else { 0 };
    let Se: i32 = if is_progressive { (*scan_info).Se } else { 63 };
    let want_ac: bool = (((Ss) != (0)) || ((Se) != (0)));
    let complete_ac: bool = (((*parsing_state).stage) == (brunsli_internal_dec_Stage_DONE));
    let has_ac: bool = (complete_ac)
        || (HasSection_194(
            (parsing_state),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)) as u32),
        ));
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let complete_dc: bool = has_ac;
    let complete: bool = if want_ac { complete_ac } else { complete_dc };
    let last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        (((*((*parsing_state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }))
        .ac_dc
        .next_mcu_y)
            * (v_group))
    };
    'loop_: while (((*ss).mcu_y) < (last_mcu_y)) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while ((mcu_x) < (MCUs_per_row)) {
                    'for_body: {
                        if ((restart_interval) > (0)) && (((*ss).restarts_to_go) == (0)) {
                            Flush_238(coding_state, bw);
                            if !({
                                let _pad_bits: *mut *const i32 =
                                    (&mut (*state).pad_bits as *mut *const i32);
                                let _pad_bits_end: *const i32 = (*state).pad_bits_end;
                                JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            EmitMarker_234(bw, ((208) + ((*ss).next_restart_marker)));
                            (*ss).next_restart_marker += 1;
                            (*ss).next_restart_marker &= 7;
                            (*ss).restarts_to_go = restart_interval;
                            {
                                let mut __tmp_27 =
                                    { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
                                let byte_0 = (__tmp_27) as *mut u8;
                                for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                                    *byte_0.offset(offset as isize) = (0) as u8;
                                }
                                (__tmp_27)
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ((i) < ((*scan_info).num_components)) {
                                'for_body: {
                                    let si: *const brunsli_JPEGComponentScanInfo =
                                        &(&(*scan_info)).components[(i)];
                                    let c: *const brunsli_JPEGComponent =
                                        &(*CxxVector::element_const(
                                            (&(*jpg).components).bind_lvalue_const(),
                                            ((*si).comp_idx as usize),
                                        ));
                                    let dc_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).dc_huff_table).bind_lvalue(),
                                            ((*si).dc_tbl_idx as usize),
                                        ));
                                    let ac_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).ac_huff_table).bind_lvalue(),
                                            ((*si).ac_tbl_idx as usize),
                                        ));
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        (*c).v_samp_factor
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        (*c).h_samp_factor
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while ((iy) < (n_blocks_y)) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while ((ix) < (n_blocks_x)) {
                                                        'for_body: {
                                                            let mut block_y: i32 =
                                                                ((((*ss).mcu_y) * (n_blocks_y))
                                                                    + (iy));
                                                            let mut block_x: i32 =
                                                                (((mcu_x) * (n_blocks_x)) + (ix));
                                                            let mut block_idx: i32 =
                                                                ((((block_y as u32).wrapping_mul(
                                                                    (*c).width_in_blocks,
                                                                ))
                                                                .wrapping_add((block_x as u32)))
                                                                    as i32);
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss).next_reset_point))
                                                            {
                                                                Flush_238(coding_state, bw);
                                                                (*ss).next_reset_point =
                                                                    (get_next_reset_point.call())
                                                                        .clone();
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss)
                                                                    .next_extra_zero_run_index))
                                                            {
                                                                num_zero_runs =
                                                                    (*CxxVector::element_const(
                                                                        (&(*scan_info)
                                                                            .extra_zero_runs)
                                                                            .bind_lvalue_const(),
                                                                        ((*ss).extra_zero_runs_pos),
                                                                    ))
                                                                    .num_extra_zero_runs;
                                                                (*ss)
                                                                    .extra_zero_runs_pos
                                                                    .prefix_inc();
                                                                (*ss).next_extra_zero_run_index =
                                                                    (get_next_extra_zero_run_index
                                                                        .call())
                                                                    .clone();
                                                            }
                                                            let mut coeffs: *const i16 =
                                                                (&(*CxxVector::element_const(
                                                                    (&(*c).coeffs)
                                                                        .bind_lvalue_const(),
                                                                    (((block_idx) << (6)) as usize),
                                                                ))
                                                                    as *const i16);
                                                            let mut ok: bool = false;
                                                            {
                                                                ok = EncodeDCTBlockSequential_252(
                                                                    coeffs,
                                                                    LvalueRef::bind(dc_huff),
                                                                    LvalueRef::bind(ac_huff),
                                                                    num_zero_runs,
                                                                    (*ss)
                                                                        .last_dc_coeff
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            ((*si).comp_idx as i32)
                                                                                as isize,
                                                                        ),
                                                                    bw,
                                                                );
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            (*ss).block_scan_index.prefix_inc();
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
                        (*ss).restarts_to_go.prefix_dec();
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        (*ss).mcu_y.prefix_inc();
    }
    if (((*ss).mcu_y) < (MCU_rows)) {
        if !((*bw).healthy) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    Flush_238(coding_state, bw);
    if !({
        let _pad_bits: *mut *const i32 = (&mut (*state).pad_bits as *mut *const i32);
        let _pad_bits_end: *const i32 = (*state).pad_bits_end;
        JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    BitWriterFinish_236(bw);
    (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_HEAD;
    (*state).scan_index.postfix_inc();
    if !((*bw).healthy) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub unsafe fn DoEncodeScan_256(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let parsing_state = (parsing_state.as_ptr() as *const brunsli_internal_dec_State);
    let scan_info: *const brunsli_JPEGScanInfo = &(*CxxVector::element_const(
        (&(*jpg).scan_info).bind_lvalue_const(),
        ((*state).scan_index as usize),
    ));
    let ss: *mut brunsli_internal_dec_EncodeScanState = &mut (*state).scan_state;
    let restart_interval: i32 = if (*state).seen_dri_marker {
        (*jpg).restart_interval
    } else {
        0
    };
    let get_next_extra_zero_run_index: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).extra_zero_runs_pos)
                < (CxxVector::size((&(*scan_info).extra_zero_runs).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).extra_zero_runs).bind_lvalue_const(),
                    ((*ss).extra_zero_runs_pos),
                ))
                .block_idx;
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    let get_next_reset_point: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).next_reset_point_pos)
                < (CxxVector::size((&(*scan_info).reset_points).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).reset_points).bind_lvalue_const(),
                    ((*ss).next_reset_point_pos.postfix_inc()),
                ));
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    if (((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32)) {
        if !(EncodeSOS_244(LvalueRef::bind(jpg), LvalueRef::bind(scan_info), state)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        BitWriterInit_228(
            (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter),
            (&mut (*state).output_queue as *mut Vec<brunsli_internal_dec_OutputChunk>),
        );
        DCTCodingStateInit_237(
            (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState),
        );
        (*ss).restarts_to_go = restart_interval;
        (*ss).next_restart_marker = 0;
        (*ss).block_scan_index = 0;
        (*ss).extra_zero_runs_pos = 0_usize;
        (*ss).next_extra_zero_run_index = (get_next_extra_zero_run_index.call()).clone();
        (*ss).next_reset_point_pos = 0_usize;
        (*ss).next_reset_point = (get_next_reset_point.call()).clone();
        (*ss).mcu_y = 0;
        {
            let mut __tmp_28 = { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_28) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_28)
        };
        (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_BODY;
    }
    let mut bw: *mut brunsli_internal_dec_BitWriter =
        (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter);
    let mut coding_state: *mut brunsli_internal_dec_DCTCodingState =
        (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState);
    if !(((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32)) {
        BrunsliDumpAndAbort_79(
            c"jpeg_data_writer.cc".as_ptr(),
            741,
            c"DoEncodeScan".as_ptr(),
        );
        'loop_: while true {}
    };
    let is_interleaved: bool = (((*scan_info).num_components) > (1_usize));
    let base_component: *const brunsli_JPEGComponent = &(*CxxVector::element_const(
        (&(*jpg).components).bind_lvalue_const(),
        ((&(*scan_info)).components[(0_usize)].comp_idx as usize),
    ));
    let h_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).h_samp_factor
    };
    let v_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).v_samp_factor
    };
    let MCUs_per_row: i32 = ({
        let _a: i32 = (((*jpg).width) * (h_group));
        let _b: i32 = ((8) * ((*jpg).max_h_samp_factor));
        DivCeil_226(_a, _b)
    });
    let MCU_rows: i32 = ({
        let _a: i32 = (((*jpg).height) * (v_group));
        let _b: i32 = ((8) * ((*jpg).max_v_samp_factor));
        DivCeil_226(_a, _b)
    });
    let is_progressive: bool = (*state).is_progressive;
    let Al: i32 = if is_progressive { (*scan_info).Al } else { 0 };
    let Ss: i32 = if is_progressive { (*scan_info).Ss } else { 0 };
    let Se: i32 = if is_progressive { (*scan_info).Se } else { 63 };
    let want_ac: bool = (((Ss) != (0)) || ((Se) != (0)));
    let complete_ac: bool = (((*parsing_state).stage) == (brunsli_internal_dec_Stage_DONE));
    let has_ac: bool = (complete_ac)
        || (HasSection_194(
            (parsing_state),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)) as u32),
        ));
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let complete_dc: bool = has_ac;
    let complete: bool = if want_ac { complete_ac } else { complete_dc };
    let last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        (((*((*parsing_state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }))
        .ac_dc
        .next_mcu_y)
            * (v_group))
    };
    'loop_: while (((*ss).mcu_y) < (last_mcu_y)) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while ((mcu_x) < (MCUs_per_row)) {
                    'for_body: {
                        if ((restart_interval) > (0)) && (((*ss).restarts_to_go) == (0)) {
                            Flush_238(coding_state, bw);
                            if !({
                                let _pad_bits: *mut *const i32 =
                                    (&mut (*state).pad_bits as *mut *const i32);
                                let _pad_bits_end: *const i32 = (*state).pad_bits_end;
                                JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            EmitMarker_234(bw, ((208) + ((*ss).next_restart_marker)));
                            (*ss).next_restart_marker += 1;
                            (*ss).next_restart_marker &= 7;
                            (*ss).restarts_to_go = restart_interval;
                            {
                                let mut __tmp_29 =
                                    { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
                                let byte_0 = (__tmp_29) as *mut u8;
                                for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                                    *byte_0.offset(offset as isize) = (0) as u8;
                                }
                                (__tmp_29)
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ((i) < ((*scan_info).num_components)) {
                                'for_body: {
                                    let si: *const brunsli_JPEGComponentScanInfo =
                                        &(&(*scan_info)).components[(i)];
                                    let c: *const brunsli_JPEGComponent =
                                        &(*CxxVector::element_const(
                                            (&(*jpg).components).bind_lvalue_const(),
                                            ((*si).comp_idx as usize),
                                        ));
                                    let dc_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).dc_huff_table).bind_lvalue(),
                                            ((*si).dc_tbl_idx as usize),
                                        ));
                                    let ac_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).ac_huff_table).bind_lvalue(),
                                            ((*si).ac_tbl_idx as usize),
                                        ));
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        (*c).v_samp_factor
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        (*c).h_samp_factor
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while ((iy) < (n_blocks_y)) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while ((ix) < (n_blocks_x)) {
                                                        'for_body: {
                                                            let mut block_y: i32 =
                                                                ((((*ss).mcu_y) * (n_blocks_y))
                                                                    + (iy));
                                                            let mut block_x: i32 =
                                                                (((mcu_x) * (n_blocks_x)) + (ix));
                                                            let mut block_idx: i32 =
                                                                ((((block_y as u32).wrapping_mul(
                                                                    (*c).width_in_blocks,
                                                                ))
                                                                .wrapping_add((block_x as u32)))
                                                                    as i32);
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss).next_reset_point))
                                                            {
                                                                Flush_238(coding_state, bw);
                                                                (*ss).next_reset_point =
                                                                    (get_next_reset_point.call())
                                                                        .clone();
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss)
                                                                    .next_extra_zero_run_index))
                                                            {
                                                                num_zero_runs =
                                                                    (*CxxVector::element_const(
                                                                        (&(*scan_info)
                                                                            .extra_zero_runs)
                                                                            .bind_lvalue_const(),
                                                                        ((*ss).extra_zero_runs_pos),
                                                                    ))
                                                                    .num_extra_zero_runs;
                                                                (*ss)
                                                                    .extra_zero_runs_pos
                                                                    .prefix_inc();
                                                                (*ss).next_extra_zero_run_index =
                                                                    (get_next_extra_zero_run_index
                                                                        .call())
                                                                    .clone();
                                                            }
                                                            let mut coeffs: *const i16 =
                                                                (&(*CxxVector::element_const(
                                                                    (&(*c).coeffs)
                                                                        .bind_lvalue_const(),
                                                                    (((block_idx) << (6)) as usize),
                                                                ))
                                                                    as *const i16);
                                                            let mut ok: bool = false;
                                                            {
                                                                {
                                                                    ok = EncodeDCTBlockProgressive_253 ( coeffs , LvalueRef ::bind ( dc_huff ) , LvalueRef ::bind ( ac_huff ) , Ss , Se , Al , num_zero_runs , coding_state , ( * ss ) . last_dc_coeff .as_mut_ptr() . offset ( ( ( ( * si ) . comp_idx as i32 ) ) as isize ) , bw , ) ;
                                                                }
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            (*ss).block_scan_index.prefix_inc();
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
                        (*ss).restarts_to_go.prefix_dec();
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        (*ss).mcu_y.prefix_inc();
    }
    if (((*ss).mcu_y) < (MCU_rows)) {
        if !((*bw).healthy) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    Flush_238(coding_state, bw);
    if !({
        let _pad_bits: *mut *const i32 = (&mut (*state).pad_bits as *mut *const i32);
        let _pad_bits_end: *const i32 = (*state).pad_bits_end;
        JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    BitWriterFinish_236(bw);
    (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_HEAD;
    (*state).scan_index.postfix_inc();
    if !((*bw).healthy) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub unsafe fn DoEncodeScan_257(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let parsing_state = (parsing_state.as_ptr() as *const brunsli_internal_dec_State);
    let scan_info: *const brunsli_JPEGScanInfo = &(*CxxVector::element_const(
        (&(*jpg).scan_info).bind_lvalue_const(),
        ((*state).scan_index as usize),
    ));
    let ss: *mut brunsli_internal_dec_EncodeScanState = &mut (*state).scan_state;
    let restart_interval: i32 = if (*state).seen_dri_marker {
        (*jpg).restart_interval
    } else {
        0
    };
    let get_next_extra_zero_run_index: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).extra_zero_runs_pos)
                < (CxxVector::size((&(*scan_info).extra_zero_runs).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).extra_zero_runs).bind_lvalue_const(),
                    ((*ss).extra_zero_runs_pos),
                ))
                .block_idx;
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    let get_next_reset_point: FnPtr<fn() -> i32> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_EncodeScanState = ss;
            let scan_info: *const brunsli_JPEGScanInfo = scan_info;
        },
        || -> i32 {
            if (((*ss).next_reset_point_pos)
                < (CxxVector::size((&(*scan_info).reset_points).bind_lvalue_const())))
            {
                return (*CxxVector::element_const(
                    (&(*scan_info).reset_points).bind_lvalue_const(),
                    ((*ss).next_reset_point_pos.postfix_inc()),
                ));
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    );
    if (((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32)) {
        if !(EncodeSOS_244(LvalueRef::bind(jpg), LvalueRef::bind(scan_info), state)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        BitWriterInit_228(
            (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter),
            (&mut (*state).output_queue as *mut Vec<brunsli_internal_dec_OutputChunk>),
        );
        DCTCodingStateInit_237(
            (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState),
        );
        (*ss).restarts_to_go = restart_interval;
        (*ss).next_restart_marker = 0;
        (*ss).block_scan_index = 0;
        (*ss).extra_zero_runs_pos = 0_usize;
        (*ss).next_extra_zero_run_index = (get_next_extra_zero_run_index.call()).clone();
        (*ss).next_reset_point_pos = 0_usize;
        (*ss).next_reset_point = (get_next_reset_point.call()).clone();
        (*ss).mcu_y = 0;
        {
            let mut __tmp_30 = { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = (__tmp_30) as *mut u8;
            for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                *byte_0.offset(offset as isize) = (0) as u8;
            }
            (__tmp_30)
        };
        (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_BODY;
    }
    let mut bw: *mut brunsli_internal_dec_BitWriter =
        (&mut (*ss).bw as *mut brunsli_internal_dec_BitWriter);
    let mut coding_state: *mut brunsli_internal_dec_DCTCodingState =
        (&mut (*ss).coding_state as *mut brunsli_internal_dec_DCTCodingState);
    if !(((*ss).stage as i32) == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32)) {
        BrunsliDumpAndAbort_79(
            c"jpeg_data_writer.cc".as_ptr(),
            741,
            c"DoEncodeScan".as_ptr(),
        );
        'loop_: while true {}
    };
    let is_interleaved: bool = (((*scan_info).num_components) > (1_usize));
    let base_component: *const brunsli_JPEGComponent = &(*CxxVector::element_const(
        (&(*jpg).components).bind_lvalue_const(),
        ((&(*scan_info)).components[(0_usize)].comp_idx as usize),
    ));
    let h_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).h_samp_factor
    };
    let v_group: i32 = if is_interleaved {
        1
    } else {
        (*base_component).v_samp_factor
    };
    let MCUs_per_row: i32 = ({
        let _a: i32 = (((*jpg).width) * (h_group));
        let _b: i32 = ((8) * ((*jpg).max_h_samp_factor));
        DivCeil_226(_a, _b)
    });
    let MCU_rows: i32 = ({
        let _a: i32 = (((*jpg).height) * (v_group));
        let _b: i32 = ((8) * ((*jpg).max_v_samp_factor));
        DivCeil_226(_a, _b)
    });
    let is_progressive: bool = (*state).is_progressive;
    let Al: i32 = if is_progressive { (*scan_info).Al } else { 0 };
    let Ss: i32 = if is_progressive { (*scan_info).Ss } else { 0 };
    let Se: i32 = if is_progressive { (*scan_info).Se } else { 63 };
    let want_ac: bool = (((Ss) != (0)) || ((Se) != (0)));
    let complete_ac: bool = (((*parsing_state).stage) == (brunsli_internal_dec_Stage_DONE));
    let has_ac: bool = (complete_ac)
        || (HasSection_194(
            (parsing_state),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37)) as u32),
        ));
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let complete_dc: bool = has_ac;
    let complete: bool = if want_ac { complete_ac } else { complete_dc };
    let last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        (((*((*parsing_state).internal)
            .as_deref()
            .map_or(::std::ptr::null_mut(), |v| {
                v as *const brunsli_internal_dec_InternalState
                    as *mut brunsli_internal_dec_InternalState
            }))
        .ac_dc
        .next_mcu_y)
            * (v_group))
    };
    'loop_: while (((*ss).mcu_y) < (last_mcu_y)) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while ((mcu_x) < (MCUs_per_row)) {
                    'for_body: {
                        if ((restart_interval) > (0)) && (((*ss).restarts_to_go) == (0)) {
                            Flush_238(coding_state, bw);
                            if !({
                                let _pad_bits: *mut *const i32 =
                                    (&mut (*state).pad_bits as *mut *const i32);
                                let _pad_bits_end: *const i32 = (*state).pad_bits_end;
                                JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            EmitMarker_234(bw, ((208) + ((*ss).next_restart_marker)));
                            (*ss).next_restart_marker += 1;
                            (*ss).next_restart_marker &= 7;
                            (*ss).restarts_to_go = restart_interval;
                            {
                                let mut __tmp_31 =
                                    { ((*ss).last_dc_coeff.as_mut_ptr() as *mut ::libc::c_void) };
                                let byte_0 = (__tmp_31) as *mut u8;
                                for offset in 0..(::std::mem::size_of::<[i16; 4]>()) {
                                    *byte_0.offset(offset as isize) = (0) as u8;
                                }
                                (__tmp_31)
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ((i) < ((*scan_info).num_components)) {
                                'for_body: {
                                    let si: *const brunsli_JPEGComponentScanInfo =
                                        &(&(*scan_info)).components[(i)];
                                    let c: *const brunsli_JPEGComponent =
                                        &(*CxxVector::element_const(
                                            (&(*jpg).components).bind_lvalue_const(),
                                            ((*si).comp_idx as usize),
                                        ));
                                    let dc_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).dc_huff_table).bind_lvalue(),
                                            ((*si).dc_tbl_idx as usize),
                                        ));
                                    let ac_huff: *const brunsli_HuffmanCodeTable =
                                        &(*CxxVector::element(
                                            (&mut (*state).ac_huff_table).bind_lvalue(),
                                            ((*si).ac_tbl_idx as usize),
                                        ));
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        (*c).v_samp_factor
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        (*c).h_samp_factor
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while ((iy) < (n_blocks_y)) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while ((ix) < (n_blocks_x)) {
                                                        'for_body: {
                                                            let mut block_y: i32 =
                                                                ((((*ss).mcu_y) * (n_blocks_y))
                                                                    + (iy));
                                                            let mut block_x: i32 =
                                                                (((mcu_x) * (n_blocks_x)) + (ix));
                                                            let mut block_idx: i32 =
                                                                ((((block_y as u32).wrapping_mul(
                                                                    (*c).width_in_blocks,
                                                                ))
                                                                .wrapping_add((block_x as u32)))
                                                                    as i32);
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss).next_reset_point))
                                                            {
                                                                Flush_238(coding_state, bw);
                                                                (*ss).next_reset_point =
                                                                    (get_next_reset_point.call())
                                                                        .clone();
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if (((*ss).block_scan_index)
                                                                == ((*ss)
                                                                    .next_extra_zero_run_index))
                                                            {
                                                                num_zero_runs =
                                                                    (*CxxVector::element_const(
                                                                        (&(*scan_info)
                                                                            .extra_zero_runs)
                                                                            .bind_lvalue_const(),
                                                                        ((*ss).extra_zero_runs_pos),
                                                                    ))
                                                                    .num_extra_zero_runs;
                                                                (*ss)
                                                                    .extra_zero_runs_pos
                                                                    .prefix_inc();
                                                                (*ss).next_extra_zero_run_index =
                                                                    (get_next_extra_zero_run_index
                                                                        .call())
                                                                    .clone();
                                                            }
                                                            let mut coeffs: *const i16 =
                                                                (&(*CxxVector::element_const(
                                                                    (&(*c).coeffs)
                                                                        .bind_lvalue_const(),
                                                                    (((block_idx) << (6)) as usize),
                                                                ))
                                                                    as *const i16);
                                                            let mut ok: bool = false;
                                                            {
                                                                {
                                                                    ok = EncodeRefinementBits_254(
                                                                        coeffs,
                                                                        LvalueRef::bind(ac_huff),
                                                                        Ss,
                                                                        Se,
                                                                        Al,
                                                                        coding_state,
                                                                        bw,
                                                                    );
                                                                }
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            (*ss).block_scan_index.prefix_inc();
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
                        (*ss).restarts_to_go.prefix_dec();
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        (*ss).mcu_y.prefix_inc();
    }
    if (((*ss).mcu_y) < (MCU_rows)) {
        if !((*bw).healthy) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    Flush_238(coding_state, bw);
    if !({
        let _pad_bits: *mut *const i32 = (&mut (*state).pad_bits as *mut *const i32);
        let _pad_bits_end: *const i32 = (*state).pad_bits_end;
        JumpToByteBoundary_235(bw, _pad_bits, _pad_bits_end)
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    BitWriterFinish_236(bw);
    (*ss).stage = brunsli_internal_dec_EncodeScanState_Stage_HEAD;
    (*state).scan_index.postfix_inc();
    if !((*bw).healthy) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub unsafe fn EncodeScan_258(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let parsing_state = (parsing_state.as_ptr() as *const brunsli_internal_dec_State);
    let scan_info: *const brunsli_JPEGScanInfo = &(*CxxVector::element_const(
        (&(*jpg).scan_info).bind_lvalue_const(),
        ((*state).scan_index as usize),
    ));
    let is_progressive: bool = (*state).is_progressive;
    let Al: i32 = if is_progressive { (*scan_info).Al } else { 0 };
    let Ah: i32 = if is_progressive { (*scan_info).Ah } else { 0 };
    let Ss: i32 = if is_progressive { (*scan_info).Ss } else { 0 };
    let Se: i32 = if is_progressive { (*scan_info).Se } else { 63 };
    let need_sequential: bool = (!(is_progressive))
        || (((((Ah) == (0)) && ((Al) == (0))) && ((Ss) == (0))) && ((Se) == (63)));
    if need_sequential {
        return DoEncodeScan_255(LvalueRef::bind(jpg), LvalueRef::bind(parsing_state), state);
    } else if ((Ah) == (0)) {
        return DoEncodeScan_256(LvalueRef::bind(jpg), LvalueRef::bind(parsing_state), state);
    } else {
        return DoEncodeScan_257(LvalueRef::bind(jpg), LvalueRef::bind(parsing_state), state);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn SerializeSection_259(
    mut marker: u8,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: *mut brunsli_internal_dec_SerializationState,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
) -> brunsli_internal_dec_SerializationStatus {
    let parsing_state = (parsing_state.as_ptr() as *const brunsli_internal_dec_State);
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let to_status: FnPtr<fn(bool) -> brunsli_internal_dec_SerializationStatus> =
        FnPtr::<fn(bool) -> brunsli_internal_dec_SerializationStatus>::new(
            |mut result: bool| -> brunsli_internal_dec_SerializationStatus {
                unsafe {
                    return if result {
                        brunsli_internal_dec_SerializationStatus_DONE
                    } else {
                        brunsli_internal_dec_SerializationStatus_ERROR
                    };
                }
            },
        );
    'switch: {
        match { (marker as i32) } {
            __v if __v == 192 || __v == 193 || __v == 194 || __v == 201 || __v == 202 => {
                return to_status.call(EncodeSOF_243(LvalueRef::bind(jpg), marker, state));
            }
            __v if __v == 196 => {
                return to_status.call(EncodeDHT_245(LvalueRef::bind(jpg), state));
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
                return to_status.call(EncodeRestart_248(marker, state));
            }
            __v if __v == 217 => {
                return to_status.call(EncodeEOI_242(LvalueRef::bind(jpg), state));
            }
            __v if __v == 218 => {
                return EncodeScan_258(LvalueRef::bind(jpg), LvalueRef::bind(parsing_state), state);
            }
            __v if __v == 219 => {
                return to_status.call(EncodeDQT_246(LvalueRef::bind(jpg), state));
            }
            __v if __v == 221 => {
                return to_status.call(EncodeDRI_247(LvalueRef::bind(jpg), state));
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
                return to_status.call(EncodeAPP_249(LvalueRef::bind(jpg), marker, state));
            }
            __v if __v == 254 => {
                return to_status.call(EncodeCOM_250(LvalueRef::bind(jpg), state));
            }
            __v if __v == 255 => {
                return to_status.call(EncodeInterMarkerData_251(LvalueRef::bind(jpg), state));
            }
            _ => {
                return brunsli_internal_dec_SerializationStatus_ERROR;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn PushOutput_260(
    mut in_: *mut Vec<brunsli_internal_dec_OutputChunk>,
    mut available_out: *mut usize,
    mut next_out: *mut *mut u8,
) {
    'loop_: while ((*available_out) > (0_usize)) {
        if (*(in_).cast_const()).is_empty() {
            return;
        }
        let chunk: *mut brunsli_internal_dec_OutputChunk = &raw mut (&mut (*in_))[0];
        let mut to_copy: usize = {
            temporary!(__tmp_32: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_33: u64 = ZeroInitialization::zero_init());
            (({
                temporary!(__tmp_32 = ((*available_out) as u64));
                temporary!(__tmp_33 = ((*chunk).len as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_32);
                    let __b: *const _ = (&mut __tmp_33);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }) as usize)
        };
        if ((to_copy) > (0_usize)) {
            {
                let mut __tmp_34 = { ((*next_out) as *mut ::libc::c_void) };
                let mut __tmp_35 = { ((*chunk).next as *const ::libc::c_void) };
                if (to_copy) != 0 {
                    ::std::ptr::copy_nonoverlapping((__tmp_35), (__tmp_34), (to_copy))
                }
                (__tmp_34)
            };
            (*next_out) = (*next_out).wrapping_add(to_copy as usize);
            (*available_out) = (*available_out).wrapping_sub(to_copy);
            (*chunk).next = ((*chunk).next).wrapping_add(to_copy as usize);
            (*chunk).len = ((*chunk).len).wrapping_sub(to_copy);
        }
        if (((*chunk).len) == (0_usize)) {
            (*in_).remove(0);
        }
    }
}
pub unsafe fn WriteJpeg_261(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut out: brunsli_JPEGOutput,
) -> bool {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    object!(state, brunsli_internal_dec_State::constructor_1());
    state.stage = brunsli_internal_dec_Stage_DONE;
    object!(buffer, (CxxVector<u8>), |buffer| Constructor::construct(
        (buffer),
        ((16384_usize),)
    ));
    'loop_: while true {
        let mut next_out: *mut u8 = CxxVector::data((&mut buffer).bind_lvalue());
        let mut available_out: usize = CxxVector::size((&mut buffer).bind_lvalue_const());
        let mut status: brunsli_internal_dec_SerializationStatus = SerializeJpeg_206(
            (&mut state as *mut brunsli_internal_dec_State),
            LvalueRef::bind(jpg),
            (&mut available_out as *mut usize),
            (&mut next_out as *mut *mut u8),
        );
        if ((status) != (brunsli_internal_dec_SerializationStatus_DONE))
            && ((status) != (brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT))
        {
            return false;
        }
        let mut to_write: usize = ((CxxVector::size((&mut buffer).bind_lvalue_const()) as u64)
            .wrapping_sub((available_out as u64)) as usize);
        if !(brunsli_JPEGOutput::Write(
            LvalueRef::bind(&raw const out),
            (CxxVector::data((&mut buffer).bind_lvalue())).cast_const(),
            to_write,
        )) {
            return false;
        }
        if ((status) == (brunsli_internal_dec_SerializationStatus_DONE)) {
            return true;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn SerializeJpeg_206(
    mut state: *mut brunsli_internal_dec_State,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut available_out: *mut usize,
    mut next_out: *mut *mut u8,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = (jpg.as_ptr() as *const brunsli_JPEGData);
    let ss: *mut brunsli_internal_dec_SerializationState = &mut (*((*state).internal)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *const brunsli_internal_dec_InternalState
                as *mut brunsli_internal_dec_InternalState
        }))
    .serialization;
    let maybe_push_output: FnPtr<fn()> = lambda!(
        {
            let ss: *mut brunsli_internal_dec_SerializationState = ss;
            let available_out: *mut *mut usize = &mut available_out;
            let next_out: *mut *mut *mut u8 = &mut next_out;
        },
        || {
            if (((*ss).stage as i32)
                != (brunsli_internal_dec_SerializationState_Stage_ERROR as i32))
            {
                PushOutput_260(
                    (&mut (*ss).output_queue as *mut Vec<brunsli_internal_dec_OutputChunk>),
                    (*available_out),
                    (*next_out),
                );
            }
        }
    );
    maybe_push_output.call();
    'loop_: while true {
        switch!(match ((*ss).stage as i32) {
            __v if __v == (brunsli_internal_dec_SerializationState_Stage_INIT as i32) => {
                {
                    let mut can_start_serialization: bool =
                        (((*state).stage) == (brunsli_internal_dec_Stage_DONE));
                    if (HasSection_194(
                        (state).cast_const(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliDCDataTag_36))
                            as u32),
                    )) || (HasSection_194(
                        (state).cast_const(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kBrunsliACDataTag_37))
                            as u32),
                    )) {
                        can_start_serialization = true;
                    }
                    if !(can_start_serialization) {
                        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
                    }
                    if (((*jpg).version)
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2)))
                    {
                        if ((*jpg).original_jpg).is_null() {
                            (*ss).stage = brunsli_internal_dec_SerializationState_Stage_ERROR;
                            break;
                        }
                        deque_emplace_back::<
                            brunsli_internal_dec_OutputChunk,
                            CxxAllocator<brunsli_internal_dec_OutputChunk>,
                            _,
                            _,
                        >(
                            ((*ss).output_queue).as_mut(),
                            (
                                <LvalueRef<Const<*const u8>>>::bind(&(*jpg).original_jpg),
                                <LvalueRef<Const<u64>>>::bind(
                                    &*(&raw const (*jpg).original_jpg_size).cast::<u64>(),
                                ),
                            ),
                        );
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_DONE;
                        break;
                    }
                    if ((((*jpg).version) & (1))
                        == (*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2)))
                    {
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_ERROR;
                        break;
                    }
                    if CxxVector::empty((&(*jpg).marker_order).bind_lvalue_const()) {
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_ERROR;
                        break;
                    }
                    CxxVector::resize(
                        (&mut (*ss).dc_huff_table).bind_lvalue(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanTables_6))
                            as usize),
                    );
                    CxxVector::resize(
                        (&mut (*ss).ac_huff_table).bind_lvalue(),
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut kMaxHuffmanTables_6))
                            as usize),
                    );
                    if (*jpg).has_zero_padding_bit {
                        (*ss).pad_bits =
                            CxxVector::data_const((&(*jpg).padding_bits).bind_lvalue_const());
                        (*ss).pad_bits_end = (*ss).pad_bits.offset(
                            (CxxVector::size((&(*jpg).padding_bits).bind_lvalue_const())) as isize,
                        );
                    }
                    EncodeSOI_241((ss));
                    maybe_push_output.call();
                    (*ss).stage = brunsli_internal_dec_SerializationState_Stage_SERIALIZE_SECTION;
                    break;
                }
            }
            __v if __v
                == (brunsli_internal_dec_SerializationState_Stage_SERIALIZE_SECTION as i32) =>
            {
                {
                    if (((*ss).section_index)
                        >= (CxxVector::size((&(*jpg).marker_order).bind_lvalue_const())))
                    {
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_DONE;
                        break;
                    }
                    let mut marker: u8 = (*CxxVector::element_const(
                        (&(*jpg).marker_order).bind_lvalue_const(),
                        ((*ss).section_index),
                    ));
                    let mut status: brunsli_internal_dec_SerializationStatus = SerializeSection_259(
                        marker,
                        LvalueRef::bind(&(*state)),
                        (ss),
                        LvalueRef::bind(jpg),
                    );
                    if ((status) == (brunsli_internal_dec_SerializationStatus_ERROR)) {
                        {}
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_ERROR;
                        break;
                    }
                    maybe_push_output.call();
                    if ((status) == (brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT)) {
                        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
                    } else if ((status) != (brunsli_internal_dec_SerializationStatus_DONE)) {
                        {
                            BrunsliDumpAndAbort_79(
                                c"jpeg_data_writer.cc".as_ptr(),
                                1073,
                                c"SerializeJpeg".as_ptr(),
                            );
                            'loop_: while true {}
                        };
                        (*ss).stage = brunsli_internal_dec_SerializationState_Stage_ERROR;
                        break;
                    }
                    (*ss).section_index.prefix_inc();
                    break;
                }
            }
            __v if __v == (brunsli_internal_dec_SerializationState_Stage_DONE as i32) => {
                {
                    if !(((*ss).output_queue).is_empty()) {
                        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT;
                    } else {
                        return brunsli_internal_dec_SerializationStatus_DONE;
                    }
                }
            }
            _ => {
                return brunsli_internal_dec_SerializationStatus_ERROR;
            }
        });
    }
    panic!("ub: non-void function does not return a value")
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker>
    for brunsli_internal_dec_OutputChunk
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut Self);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            brunsli_internal_dec_OutputChunk::constructor_7(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<Const<CxxVector<u8>>>,),
        OrphanRuleMarker,
    > for brunsli_internal_dec_OutputChunk
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Const<CxxVector<u8>>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *const CxxVector<u8>);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            brunsli_internal_dec_OutputChunk::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<u64>,), OrphanRuleMarker>
    for brunsli_internal_dec_OutputChunk
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<u64>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut u64);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            brunsli_internal_dec_OutputChunk::constructor_3(__p, ((*args) as usize));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for brunsli_internal_dec_OutputChunk
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args = (args.as_ptr() as *mut i32);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            brunsli_internal_dec_OutputChunk::constructor_3(__p, ((*args) as usize));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<Const<*const u8>>, LvalueRef<Const<u64>>),
        OrphanRuleMarker,
    > for brunsli_internal_dec_OutputChunk
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<Const<*const u8>>, LvalueRef<Const<u64>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<Self>);
        let args_2 = (args_2.as_ptr() as *const *const u8);
        let args_3 = (args_3.as_ptr() as *const u64);
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            brunsli_internal_dec_OutputChunk::constructor_2(__p, (*args_2), ((*args_3) as usize));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_dec_OutputChunk {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        brunsli_internal_dec_OutputChunk::constructor_7(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for brunsli_HuffmanCodeTable {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanCodeTable {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl brunsli_internal_dec_State {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stage).write(brunsli_internal_dec_Stage_SIGNATURE);
        (&raw mut (*this).tags_met).write(0_u32);
        (&raw mut (*this).skip_tags).write(0_u32);
        (&raw mut (*this).data).write(std::ptr::null());
        (&raw mut (*this).len).write(0_usize);
        (&raw mut (*this).pos).write(0_usize);
        (&raw mut (*this).context_map).write(std::ptr::null());
        (&raw mut (*this).entropy_codes).write(std::ptr::null());
        (&raw mut (*this).use_legacy_context_model).write(false);
        (&raw mut (*this).is_storage_allocated).write(false);
        Constructor::construct((&raw mut (*this).meta), ());
        (&raw mut (*this).internal).write(Some(Box::from_raw(
            ({
                let __p: *mut brunsli_internal_dec_InternalState =
                    Box::leak(Box::new(<brunsli_internal_dec_InternalState>::zero_init()));
                brunsli_internal_dec_InternalState::constructor_1(__p);
                __p
            }),
        )));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<brunsli_internal_dec_State>) {
        let _a0 = (_a0.as_ptr() as *mut brunsli_internal_dec_State);
        (&raw mut (*this).stage).write((*_a0).stage);
        (&raw mut (*this).tags_met).write((*_a0).tags_met);
        (&raw mut (*this).skip_tags).write((*_a0).skip_tags);
        (&raw mut (*this).data).write((*_a0).data);
        (&raw mut (*this).len).write((*_a0).len);
        (&raw mut (*this).pos).write((*_a0).pos);
        (&raw mut (*this).context_map).write((*_a0).context_map);
        (&raw mut (*this).entropy_codes).write((*_a0).entropy_codes);
        (&raw mut (*this).use_legacy_context_model).write((*_a0).use_legacy_context_model);
        (&raw mut (*this).is_storage_allocated).write((*_a0).is_storage_allocated);
        Constructor::construct((&raw mut (*this).meta), ((&mut (*_a0).meta).bind_rvalue(),));
        (&raw mut (*this).internal).write(((*_a0).internal).take());
    }
}
impl brunsli_internal_dec_State {}
impl brunsli_internal_dec_State {}
impl Destructible for brunsli_internal_dec_State {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_dec_State);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).internal));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).meta));
    }
}
impl Destructible for brunsli_internal_dec_MetadataState {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut brunsli_internal_dec_MetadataState);
        if !(((*this).brotli).is_null()) {
            BrotliDecoderDestroyInstance(((*this).brotli));
            (*this).brotli = std::ptr::null_mut();
        }
    }
}
pub unsafe fn HasSection_194(mut state: *const brunsli_internal_dec_State, mut tag: u32) -> bool {
    return ((((*((*state).internal)
        .as_deref()
        .map_or(::std::ptr::null_mut(), |v| {
            v as *const brunsli_internal_dec_InternalState
                as *mut brunsli_internal_dec_InternalState
        }))
    .section
    .tags_met)
        & ((1_u32) << (tag)))
        != 0);
}
pub unsafe fn StringWriter_262(
    mut data: *mut ::libc::c_void,
    mut buf: *const u8,
    mut count: usize,
) -> usize {
    let mut output: *mut Vec<libc::c_char> = (data as *mut Vec<libc::c_char>);
    {
        (*output).splice((*output).len().saturating_sub(1)..(*output).len(), {
            let mut v =
                ::std::slice::from_raw_parts((buf as *const libc::c_char), (count)).to_vec();
            v.push(0);
            v
        });
    };
    return count;
}
pub unsafe fn ReadFileInternal_263(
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
pub unsafe fn ReadFile_264(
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
    let mut ok: bool = ReadFileInternal_263(file, content);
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
pub unsafe fn WriteFileInternal_265(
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
pub unsafe fn WriteFile_266(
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
    let mut ok: bool = WriteFileInternal_265(file, LvalueRef::bind(content));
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
pub unsafe fn ProcessFile_267(
    file_name: LvalueRef<Const<Vec<libc::c_char>>>,
    outfile_name: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let file_name = (file_name.as_ptr() as *const Vec<libc::c_char>);
    let outfile_name = (outfile_name.as_ptr() as *const Vec<libc::c_char>);
    let mut input: Vec<libc::c_char> = vec![0];
    let _dtor_input = DestroyGuard::new(&raw mut input);
    let mut ok: bool = ReadFile_264(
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
        let mut status: brunsli_BrunsliStatus = BrunsliDecodeJpeg_204(
            input_data,
            ((input).len() - 1),
            (&mut jpg as *mut brunsli_JPEGData),
        );
        ok = ((status as i32) == (brunsli_BrunsliStatus_BRUNSLI_OK as i32));
        if ((jpg.version) != (*std::cell::LazyCell::force_mut(&mut *&raw mut kFallbackVersion_2))) {
            {
                (input).clear();
                (input).push(0)
            };
            (input).shrink_to_fit();
        }
        if !(ok) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to parse Brunsli input.\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
        object!(
            writer,
            brunsli_JPEGOutput::constructor_1(
                Some(StringWriter_262 as unsafe fn(*mut ::libc::c_void, *const u8, usize) -> usize),
                ((&mut output as *mut Vec<libc::c_char>) as *mut ::libc::c_void)
            )
        );
        ok = WriteJpeg_261(LvalueRef::bind(&jpg), writer);
        if !(ok) {
            libc::fprintf(
                c_stderr() as *mut ::libc::FILE,
                c"Failed to serialize JPEG data.\n".as_ptr() as *const libc::c_char,
            );
            return false;
        }
    }
    ok = WriteFile_266(LvalueRef::bind(outfile_name), LvalueRef::bind(&output));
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
            c"Usage: dbrunsli FILE [OUTPUT_FILE, default=FILE.jpg]\n".as_ptr()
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
                (c".jpg".as_ptr()),
                (0..).position(|i| *(c".jpg".as_ptr()).add(i) == 0).unwrap(),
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
    let mut ok: bool = ProcessFile_267(LvalueRef::bind(&file_name), LvalueRef::bind(&outfile_name));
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
    std::cell::LazyCell::force(&*&raw const kBitMask_120);
    std::cell::LazyCell::force(&*&raw const kNumDirectCodes_135);
    std::cell::LazyCell::force(&*&raw const kCoeffAlphabetSize_136);
    std::cell::LazyCell::force(&*&raw const kKnownSectionTags_137);
    std::cell::LazyCell::force(&*&raw const kKnownHeaderVarintTags_138);
    std::cell::LazyCell::force(&*&raw const kBufferMaxReadAhead_199);
    std::cell::LazyCell::force(&*&raw const kLengthTree_210);
    std::cell::LazyCell::force(&*&raw const kLogCountTree_211);
    std::cell::LazyCell::force(&*&raw const kCodeLengthCodes_213);
    std::cell::LazyCell::force(&*&raw const kCodeLengthCodeOrder_214);
    std::cell::LazyCell::force(&*&raw const kDefaultCodeLength_215);
    std::cell::LazyCell::force(&*&raw const kCodeLengthRepeatCode_216);
    std::cell::LazyCell::force(&*&raw const kJpegPrecision_224);
    std::cell::LazyCell::force(&*&raw const kBitWriterChunkSize_225);
}

extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static BRUNSLI_ANS_LOG_TAB_SIZE_0: Value<i32> = Rc::new(RefCell::new(10));
);
thread_local!(
    pub static BRUNSLI_ANS_TAB_SIZE_1: Value<i32> = Rc::new(RefCell::new(
        (1 << BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())),
    ));
);
thread_local!(
    pub static kFallbackVersion_2: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static kDCTBlockSize_3: Value<i32> = Rc::new(RefCell::new(64));
);
thread_local!(
    pub static kMaxComponents_4: Value<i32> = Rc::new(RefCell::new(4));
);
thread_local!(
    pub static kMaxQuantTables_5: Value<i32> = Rc::new(RefCell::new(4));
);
thread_local!(
    pub static kMaxHuffmanTables_6: Value<i32> = Rc::new(RefCell::new(4));
);
thread_local!(
    pub static kJpegHuffmanMaxBitLength_7: Value<i32> = Rc::new(RefCell::new(16));
);
thread_local!(
    pub static kJpegHuffmanAlphabetSize_8: Value<i32> = Rc::new(RefCell::new(256));
);
thread_local!(
    pub static kJpegDCAlphabetSize_9: Value<i32> = Rc::new(RefCell::new(12));
);
thread_local!(
    pub static kMaxDHTMarkers_10: Value<i32> = Rc::new(RefCell::new(512));
);
thread_local!(
    pub static kMaxDimPixels_11: Value<i32> = Rc::new(RefCell::new(65535));
);
thread_local!(
    pub static kDefaultQuantMatrix_12: Value<Box<[Box<[u8]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([
                16_u8, 11_u8, 10_u8, 16_u8, 24_u8, 40_u8, 51_u8, 61_u8, 12_u8, 12_u8, 14_u8, 19_u8,
                26_u8, 58_u8, 60_u8, 55_u8, 14_u8, 13_u8, 16_u8, 24_u8, 40_u8, 57_u8, 69_u8, 56_u8,
                14_u8, 17_u8, 22_u8, 29_u8, 51_u8, 87_u8, 80_u8, 62_u8, 18_u8, 22_u8, 37_u8, 56_u8,
                68_u8, 109_u8, 103_u8, 77_u8, 24_u8, 35_u8, 55_u8, 64_u8, 81_u8, 104_u8, 113_u8,
                92_u8, 49_u8, 64_u8, 78_u8, 87_u8, 103_u8, 121_u8, 120_u8, 101_u8, 72_u8, 92_u8,
                95_u8, 98_u8, 112_u8, 100_u8, 103_u8, 99_u8,
            ]),
            Box::<[_]>::from([
                17_u8, 18_u8, 24_u8, 47_u8, 99_u8, 99_u8, 99_u8, 99_u8, 18_u8, 21_u8, 26_u8, 66_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 24_u8, 26_u8, 56_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                47_u8, 66_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8, 99_u8,
                99_u8, 99_u8, 99_u8, 99_u8,
            ]),
        ])));
);
thread_local!(
    pub static kJPEGNaturalOrder_13: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u32, 1_u32, 8_u32, 16_u32, 9_u32, 2_u32, 3_u32, 10_u32, 17_u32, 24_u32, 32_u32, 25_u32,
        18_u32, 11_u32, 4_u32, 5_u32, 12_u32, 19_u32, 26_u32, 33_u32, 40_u32, 48_u32, 41_u32,
        34_u32, 27_u32, 20_u32, 13_u32, 6_u32, 7_u32, 14_u32, 21_u32, 28_u32, 35_u32, 42_u32,
        49_u32, 56_u32, 57_u32, 50_u32, 43_u32, 36_u32, 29_u32, 22_u32, 15_u32, 23_u32, 30_u32,
        37_u32, 44_u32, 51_u32, 58_u32, 59_u32, 52_u32, 45_u32, 38_u32, 31_u32, 39_u32, 46_u32,
        53_u32, 60_u32, 61_u32, 54_u32, 47_u32, 55_u32, 62_u32, 63_u32, 63_u32, 63_u32, 63_u32,
        63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32, 63_u32,
        63_u32, 63_u32,
    ])));
);
thread_local!(
    pub static kJPEGZigZagOrder_14: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u32, 1_u32, 5_u32, 6_u32, 14_u32, 15_u32, 27_u32, 28_u32, 2_u32, 4_u32, 7_u32, 13_u32,
        16_u32, 26_u32, 29_u32, 42_u32, 3_u32, 8_u32, 12_u32, 17_u32, 25_u32, 30_u32, 41_u32,
        43_u32, 9_u32, 11_u32, 18_u32, 24_u32, 31_u32, 40_u32, 44_u32, 53_u32, 10_u32, 19_u32,
        23_u32, 32_u32, 39_u32, 45_u32, 52_u32, 54_u32, 20_u32, 22_u32, 33_u32, 38_u32, 46_u32,
        51_u32, 55_u32, 60_u32, 21_u32, 34_u32, 37_u32, 47_u32, 50_u32, 56_u32, 59_u32, 61_u32,
        35_u32, 36_u32, 48_u32, 49_u32, 57_u32, 58_u32, 62_u32, 63_u32,
    ])));
);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(268)]
pub struct brunsli_JPEGQuantTable {
    #[offset(0)]
    #[byte_size(256)]
    #[array_len(64)]
    pub values: Box<[i32]>,
    #[offset(256)]
    pub precision: i32,
    #[offset(260)]
    pub index: i32,
    #[offset(264)]
    pub is_last: bool,
}
impl brunsli_JPEGQuantTable {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, values).write(Box::<[i32]>::from(std::array::from_fn::<_, 64, _>(|_| {
            0_i32
        })));
        field!(this, precision).write(0);
        field!(this, index).write(0);
        field!(this, is_last).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1104)]
pub struct brunsli_JPEGHuffmanCode {
    #[offset(0)]
    #[byte_size(68)]
    #[array_len(17)]
    pub counts: Box<[i32]>,
    #[offset(68)]
    #[byte_size(1028)]
    #[array_len(257)]
    pub values: Box<[i32]>,
    #[offset(1096)]
    pub slot_id: i32,
    #[offset(1100)]
    pub is_last: bool,
}
impl brunsli_JPEGHuffmanCode {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, counts).write(Box::<[i32]>::from(std::array::from_fn::<_, 17, _>(|_| {
            0_i32
        })));
        field!(this, values).write(Box::<[i32]>::from(std::array::from_fn::<_, 257, _>(|_| {
            0_i32
        })));
        field!(this, slot_id).write(0);
        field!(this, is_last).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct brunsli_JPEGComponentScanInfo {
    #[offset(0)]
    pub comp_idx: u8,
    #[offset(4)]
    pub dc_tbl_idx: i32,
    #[offset(8)]
    pub ac_tbl_idx: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    #[offset(0)]
    pub block_idx: i32,
    #[offset(4)]
    pub num_extra_zero_runs: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(120)]
pub struct brunsli_JPEGScanInfo {
    #[offset(0)]
    pub Ss: i32,
    #[offset(4)]
    pub Se: i32,
    #[offset(8)]
    pub Ah: i32,
    #[offset(12)]
    pub Al: i32,
    #[offset(16)]
    pub num_components: usize,
    #[offset(24)]
    #[byte_size(48)]
    #[array_len(4)]
    pub components: Box<[brunsli_JPEGComponentScanInfo]>,
    #[offset(72)]
    #[byte_size(24)]
    pub reset_points: CxxVector<i32>,
    #[offset(96)]
    #[byte_size(24)]
    pub extra_zero_runs: CxxVector<brunsli_JPEGScanInfo_ExtraZeroRunInfo>,
}
impl brunsli_JPEGScanInfo {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_JPEGScanInfo>) {
        let _a0 = _a0.as_pointer();
        field!(this, Ss).write({ (*_a0.upgrade().deref()).Ss });
        field!(this, Se).write({ (*_a0.upgrade().deref()).Se });
        field!(this, Ah).write({ (*_a0.upgrade().deref()).Ah });
        field!(this, Al).write({ (*_a0.upgrade().deref()).Al });
        field!(this, num_components).write({ (*_a0.upgrade().deref()).num_components });
        {
            (field_ptr!(this, components))
                .write((0..4).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<brunsli_JPEGComponentScanInfo> = (field_ptr!(this, components)).decay();
            for __i in 0..4 {
                Constructor::construct(
                    __p.offset(__i),
                    ((field_ref!(_a0, components).decay())
                        .offset(__i)
                        .bind_rvalue(),),
                );
            }
        };
        Constructor::construct(
            (field_ptr!(this, reset_points)),
            ((field_ptr!(_a0, reset_points)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, extra_zero_runs)),
            ((field_ptr!(_a0, extra_zero_runs)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, Ss).write(0_i32);
        field!(this, Se).write(0_i32);
        field!(this, Ah).write(0_i32);
        field!(this, Al).write(0_i32);
        field!(this, num_components).write(0_usize);
        field!(this, components).write(Box::<[brunsli_JPEGComponentScanInfo]>::from(
            std::array::from_fn::<_, 4, _>(|_| <brunsli_JPEGComponentScanInfo>::default()),
        ));
        Constructor::construct((field_ptr!(this, reset_points)), ());
        Constructor::construct((field_ptr!(this, extra_zero_runs)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct brunsli_JPEGComponent {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    pub h_samp_factor: i32,
    #[offset(8)]
    pub v_samp_factor: i32,
    #[offset(12)]
    pub quant_idx: u8,
    #[offset(16)]
    pub width_in_blocks: u32,
    #[offset(20)]
    pub height_in_blocks: u32,
    #[offset(24)]
    pub num_blocks: u32,
    #[offset(32)]
    #[byte_size(24)]
    pub coeffs: CxxVector<i16>,
}
impl brunsli_JPEGComponent {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(0);
        field!(this, h_samp_factor).write(1);
        field!(this, v_samp_factor).write(1);
        field!(this, quant_idx).write(0_u8);
        field!(this, width_in_blocks).write(0_u32);
        field!(this, height_in_blocks).write(0_u32);
        field!(this, num_blocks).write(0_u32);
        Constructor::construct((field_ptr!(this, coeffs)), ());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_JPEGComponent>) {
        let _a0 = _a0.as_pointer();
        field!(this, id).write({ (*_a0.upgrade().deref()).id });
        field!(this, h_samp_factor).write({ (*_a0.upgrade().deref()).h_samp_factor });
        field!(this, v_samp_factor).write({ (*_a0.upgrade().deref()).v_samp_factor });
        field!(this, quant_idx).write({ (*_a0.upgrade().deref()).quant_idx });
        field!(this, width_in_blocks).write({ (*_a0.upgrade().deref()).width_in_blocks });
        field!(this, height_in_blocks).write({ (*_a0.upgrade().deref()).height_in_blocks });
        field!(this, num_blocks).write({ (*_a0.upgrade().deref()).num_blocks });
        Constructor::construct(
            (field_ptr!(this, coeffs)),
            ((field_ptr!(_a0, coeffs)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(296)]
pub struct brunsli_JPEGData {
    #[offset(0)]
    pub width: i32,
    #[offset(4)]
    pub height: i32,
    #[offset(8)]
    pub version: i32,
    #[offset(12)]
    pub max_h_samp_factor: i32,
    #[offset(16)]
    pub max_v_samp_factor: i32,
    #[offset(20)]
    pub MCU_rows: i32,
    #[offset(24)]
    pub MCU_cols: i32,
    #[offset(28)]
    pub restart_interval: i32,
    #[offset(32)]
    #[byte_size(24)]
    pub app_data: CxxVector<CxxVector<u8>>,
    #[offset(56)]
    #[byte_size(24)]
    pub com_data: CxxVector<CxxVector<u8>>,
    #[offset(80)]
    #[byte_size(24)]
    pub quant: CxxVector<brunsli_JPEGQuantTable>,
    #[offset(104)]
    #[byte_size(24)]
    pub huffman_code: CxxVector<brunsli_JPEGHuffmanCode>,
    #[offset(128)]
    #[byte_size(24)]
    pub components: CxxVector<brunsli_JPEGComponent>,
    #[offset(152)]
    #[byte_size(24)]
    pub scan_info: CxxVector<brunsli_JPEGScanInfo>,
    #[offset(176)]
    #[byte_size(24)]
    pub marker_order: CxxVector<u8>,
    #[offset(200)]
    #[byte_size(24)]
    pub inter_marker_data: CxxVector<CxxVector<u8>>,
    #[offset(224)]
    #[byte_size(24)]
    pub tail_data: CxxVector<u8>,
    #[offset(248)]
    #[byte_size(8)]
    pub original_jpg: Ptr<u8>,
    #[offset(256)]
    pub original_jpg_size: usize,
    #[offset(264)]
    #[byte_size(4)]
    pub error: brunsli_JPEGReadError,
    #[offset(268)]
    pub has_zero_padding_bit: bool,
    #[offset(272)]
    #[byte_size(24)]
    pub padding_bits: CxxVector<i32>,
}
impl brunsli_JPEGData {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, width).write(0);
        field!(this, height).write(0);
        field!(this, version).write(2);
        field!(this, max_h_samp_factor).write(1);
        field!(this, max_v_samp_factor).write(1);
        field!(this, MCU_rows).write(0);
        field!(this, MCU_cols).write(0);
        field!(this, restart_interval).write(0);
        Constructor::construct((field_ptr!(this, app_data)), ());
        Constructor::construct((field_ptr!(this, com_data)), ());
        Constructor::construct((field_ptr!(this, quant)), ());
        Constructor::construct((field_ptr!(this, huffman_code)), ());
        Constructor::construct((field_ptr!(this, components)), ());
        Constructor::construct((field_ptr!(this, scan_info)), ());
        Constructor::construct((field_ptr!(this, marker_order)), ());
        Constructor::construct((field_ptr!(this, inter_marker_data)), ());
        Constructor::construct((field_ptr!(this, tail_data)), ());
        field!(this, original_jpg).write(Ptr::<u8>::null());
        field!(this, original_jpg_size).write(0_usize);
        field!(this, error).write(brunsli_JPEGReadError_OK);
        field!(this, has_zero_padding_bit).write(false);
        Constructor::construct((field_ptr!(this, padding_bits)), ());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_JPEGData>) {
        let _a0 = _a0.as_pointer();
        field!(this, width).write({ (*_a0.upgrade().deref()).width });
        field!(this, height).write({ (*_a0.upgrade().deref()).height });
        field!(this, version).write({ (*_a0.upgrade().deref()).version });
        field!(this, max_h_samp_factor).write({ (*_a0.upgrade().deref()).max_h_samp_factor });
        field!(this, max_v_samp_factor).write({ (*_a0.upgrade().deref()).max_v_samp_factor });
        field!(this, MCU_rows).write({ (*_a0.upgrade().deref()).MCU_rows });
        field!(this, MCU_cols).write({ (*_a0.upgrade().deref()).MCU_cols });
        field!(this, restart_interval).write({ (*_a0.upgrade().deref()).restart_interval });
        Constructor::construct(
            (field_ptr!(this, app_data)),
            ((field_ptr!(_a0, app_data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, com_data)),
            ((field_ptr!(_a0, com_data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, quant)),
            ((field_ptr!(_a0, quant)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, huffman_code)),
            ((field_ptr!(_a0, huffman_code)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, components)),
            ((field_ptr!(_a0, components)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, scan_info)),
            ((field_ptr!(_a0, scan_info)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, marker_order)),
            ((field_ptr!(_a0, marker_order)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, inter_marker_data)),
            ((field_ptr!(_a0, inter_marker_data)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, tail_data)),
            ((field_ptr!(_a0, tail_data)).bind_rvalue(),),
        );
        field!(this, original_jpg).write({ (*_a0.upgrade().deref()).original_jpg.clone() });
        field!(this, original_jpg_size).write({ (*_a0.upgrade().deref()).original_jpg_size });
        field!(this, error).write({ (*_a0.upgrade().deref()).error });
        field!(this, has_zero_padding_bit).write({ (*_a0.upgrade().deref()).has_zero_padding_bit });
        Constructor::construct(
            (field_ptr!(this, padding_bits)),
            ((field_ptr!(_a0, padding_bits)).bind_rvalue(),),
        );
    }
}
pub fn JPEGDataIs420_15(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> bool {
    let jpg = jpg.as_pointer();
    return (((((((((CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        == 3_usize)
        && (jpg.with(|__s| __s.max_h_samp_factor) == 2))
        && (jpg.with(|__s| __s.max_v_samp_factor) == 2))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 2))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 2))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (1_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (1_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (2_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (2_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 1));
}
pub fn JPEGDataIs444_16(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> bool {
    let jpg = jpg.as_pointer();
    return (((((((((CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        == 3_usize)
        && (jpg.with(|__s| __s.max_h_samp_factor) == 1))
        && (jpg.with(|__s| __s.max_v_samp_factor) == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (0_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (1_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (1_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (2_usize),
        )
        .with(|__s| __s.h_samp_factor)
            == 1))
        && (CxxVector::element_const(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
            (2_usize),
        )
        .with(|__s| __s.v_samp_factor)
            == 1));
}
pub fn PaddingBitsLimit_17(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> u64 {
    let jpg = jpg.as_pointer();
    let mut num_blocks: u64 = (((jpg.with(|__s| __s.width) as u64).wrapping_add(15_u64)) >> 3_u32)
        .wrapping_mul((((jpg.with(|__s| __s.height) as u64).wrapping_add(15_u64)) >> 3_u32));
    return (((7_u64).wrapping_mul(num_blocks)).wrapping_mul(
        (CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const()) as u64),
    ))
    .wrapping_add(256_u64);
}
thread_local!(
    pub static kBrunsliMaxNumBlocks_18: Value<usize> =
        Rc::new(RefCell::new(((1_u64 << 21) as usize)));
);
thread_local!(
    pub static kBrunsliMaxDCAbsVal_19: Value<i32> = Rc::new(RefCell::new(2054));
);
thread_local!(
    pub static kMaxContextMapAlphabetSize_20: Value<usize> = Rc::new(RefCell::new(272_usize));
);
thread_local!(
    pub static kHuffmanTableBits_21: Value<u32> = Rc::new(RefCell::new(8_u32));
);
thread_local!(
    pub static kMaxHuffmanBits_22: Value<usize> = Rc::new(RefCell::new(15_usize));
);
thread_local!(
    pub static kBrunsliShortMarkerLimit_23: Value<i32> = Rc::new(RefCell::new((64 + (3 * 256))));
);
thread_local!(
    pub static kBrunsliMultibyteMarkerLimit_24: Value<i32> = Rc::new(RefCell::new(1024));
);
thread_local!(
    pub static kBrunsliWiringTypeVarint_25: Value<u8> = Rc::new(RefCell::new(0_u8));
);
thread_local!(
    pub static kBrunsliWiringTypeLengthDelimited_26: Value<u8> = Rc::new(RefCell::new(2_u8));
);
thread_local!(
    pub static kBrunsliMaxSampling_27: Value<i32> = Rc::new(RefCell::new(15));
);
pub fn ValueMarker_28(mut tag: u8) -> u8 {
    return ((((tag as i32) << 3) | (kBrunsliWiringTypeVarint_25.with(|rc| *rc.borrow()) as i32))
        as u8);
}
pub fn SectionMarker_29(mut tag: u8) -> u8 {
    return ((((tag as i32) << 3)
        | (kBrunsliWiringTypeLengthDelimited_26.with(|rc| *rc.borrow()) as i32))
        as u8);
}
thread_local!(
    pub static kBrunsliSignatureTag_30: Value<u8> = Rc::new(RefCell::new(1_u8));
);
thread_local!(
    pub static kBrunsliHeaderTag_31: Value<u8> = Rc::new(RefCell::new(2_u8));
);
thread_local!(
    pub static kBrunsliMetaDataTag_32: Value<u8> = Rc::new(RefCell::new(3_u8));
);
thread_local!(
    pub static kBrunsliJPEGInternalsTag_33: Value<u8> = Rc::new(RefCell::new(4_u8));
);
thread_local!(
    pub static kBrunsliQuantDataTag_34: Value<u8> = Rc::new(RefCell::new(5_u8));
);
thread_local!(
    pub static kBrunsliHistogramDataTag_35: Value<u8> = Rc::new(RefCell::new(6_u8));
);
thread_local!(
    pub static kBrunsliDCDataTag_36: Value<u8> = Rc::new(RefCell::new(7_u8));
);
thread_local!(
    pub static kBrunsliACDataTag_37: Value<u8> = Rc::new(RefCell::new(8_u8));
);
thread_local!(
    pub static kBrunsliOriginalJpgTag_38: Value<u8> = Rc::new(RefCell::new(9_u8));
);
thread_local!(
    pub static kBrunsliHeaderWidthTag_39: Value<u8> = Rc::new(RefCell::new(1_u8));
);
thread_local!(
    pub static kBrunsliHeaderHeightTag_40: Value<u8> = Rc::new(RefCell::new(2_u8));
);
thread_local!(
    pub static kBrunsliHeaderVersionCompTag_41: Value<u8> = Rc::new(RefCell::new(3_u8));
);
thread_local!(
    pub static kBrunsliHeaderSubsamplingTag_42: Value<u8> = Rc::new(RefCell::new(4_u8));
);
thread_local!(
    pub static kBrunsliSignatureSize_43: Value<usize> = Rc::new(RefCell::new(6_usize));
);
thread_local!(
    pub static kMaxApp0Densities_45: Value<usize> = Rc::new(RefCell::new(8_usize));
);
thread_local!(
    pub static kApp0Densities_46: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u16, 72_u16, 96_u16, 100_u16, 150_u16, 180_u16, 240_u16, 300_u16,
    ])));
);
thread_local!(
    pub static kNumStockQuantTables_47: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static kStockQuantizationTables_48: Value<Box<[Box<[Box<[u8]>]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([
                Box::<[_]>::from([
                    3_u8, 2_u8, 2_u8, 3_u8, 5_u8, 8_u8, 10_u8, 12_u8, 2_u8, 2_u8, 3_u8, 4_u8, 5_u8,
                    12_u8, 12_u8, 11_u8, 3_u8, 3_u8, 3_u8, 5_u8, 8_u8, 11_u8, 14_u8, 11_u8, 3_u8,
                    3_u8, 4_u8, 6_u8, 10_u8, 17_u8, 16_u8, 12_u8, 4_u8, 4_u8, 7_u8, 11_u8, 14_u8,
                    22_u8, 21_u8, 15_u8, 5_u8, 7_u8, 11_u8, 13_u8, 16_u8, 21_u8, 23_u8, 18_u8,
                    10_u8, 13_u8, 16_u8, 17_u8, 21_u8, 24_u8, 24_u8, 20_u8, 14_u8, 18_u8, 19_u8,
                    20_u8, 22_u8, 20_u8, 21_u8, 20_u8,
                ]),
                Box::<[_]>::from([
                    8_u8, 6_u8, 5_u8, 8_u8, 12_u8, 20_u8, 26_u8, 31_u8, 6_u8, 6_u8, 7_u8, 10_u8,
                    13_u8, 29_u8, 30_u8, 28_u8, 7_u8, 7_u8, 8_u8, 12_u8, 20_u8, 29_u8, 35_u8,
                    28_u8, 7_u8, 9_u8, 11_u8, 15_u8, 26_u8, 44_u8, 40_u8, 31_u8, 9_u8, 11_u8,
                    19_u8, 28_u8, 34_u8, 55_u8, 52_u8, 39_u8, 12_u8, 18_u8, 28_u8, 32_u8, 41_u8,
                    52_u8, 57_u8, 46_u8, 25_u8, 32_u8, 39_u8, 44_u8, 52_u8, 61_u8, 60_u8, 51_u8,
                    36_u8, 46_u8, 48_u8, 49_u8, 56_u8, 50_u8, 52_u8, 50_u8,
                ]),
                Box::<[_]>::from([
                    6_u8, 4_u8, 4_u8, 6_u8, 10_u8, 16_u8, 20_u8, 24_u8, 5_u8, 5_u8, 6_u8, 8_u8,
                    10_u8, 23_u8, 24_u8, 22_u8, 6_u8, 5_u8, 6_u8, 10_u8, 16_u8, 23_u8, 28_u8,
                    22_u8, 6_u8, 7_u8, 9_u8, 12_u8, 20_u8, 35_u8, 32_u8, 25_u8, 7_u8, 9_u8, 15_u8,
                    22_u8, 27_u8, 44_u8, 41_u8, 31_u8, 10_u8, 14_u8, 22_u8, 26_u8, 32_u8, 42_u8,
                    45_u8, 37_u8, 20_u8, 26_u8, 31_u8, 35_u8, 41_u8, 48_u8, 48_u8, 40_u8, 29_u8,
                    37_u8, 38_u8, 39_u8, 45_u8, 40_u8, 41_u8, 40_u8,
                ]),
                Box::<[_]>::from([
                    5_u8, 3_u8, 3_u8, 5_u8, 7_u8, 12_u8, 15_u8, 18_u8, 4_u8, 4_u8, 4_u8, 6_u8,
                    8_u8, 17_u8, 18_u8, 17_u8, 4_u8, 4_u8, 5_u8, 7_u8, 12_u8, 17_u8, 21_u8, 17_u8,
                    4_u8, 5_u8, 7_u8, 9_u8, 15_u8, 26_u8, 24_u8, 19_u8, 5_u8, 7_u8, 11_u8, 17_u8,
                    20_u8, 33_u8, 31_u8, 23_u8, 7_u8, 11_u8, 17_u8, 19_u8, 24_u8, 31_u8, 34_u8,
                    28_u8, 15_u8, 19_u8, 23_u8, 26_u8, 31_u8, 36_u8, 36_u8, 30_u8, 22_u8, 28_u8,
                    29_u8, 29_u8, 34_u8, 30_u8, 31_u8, 30_u8,
                ]),
                Box::<[_]>::from([
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                ]),
                Box::<[_]>::from([
                    2_u8, 1_u8, 1_u8, 2_u8, 2_u8, 4_u8, 5_u8, 6_u8, 1_u8, 1_u8, 1_u8, 2_u8, 3_u8,
                    6_u8, 6_u8, 6_u8, 1_u8, 1_u8, 2_u8, 2_u8, 4_u8, 6_u8, 7_u8, 6_u8, 1_u8, 2_u8,
                    2_u8, 3_u8, 5_u8, 9_u8, 8_u8, 6_u8, 2_u8, 2_u8, 4_u8, 6_u8, 7_u8, 11_u8, 10_u8,
                    8_u8, 2_u8, 4_u8, 6_u8, 6_u8, 8_u8, 10_u8, 11_u8, 9_u8, 5_u8, 6_u8, 8_u8, 9_u8,
                    10_u8, 12_u8, 12_u8, 10_u8, 7_u8, 9_u8, 10_u8, 10_u8, 11_u8, 10_u8, 10_u8,
                    10_u8,
                ]),
                Box::<[_]>::from([
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8,
                    3_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 3_u8, 3_u8, 1_u8, 1_u8, 1_u8, 2_u8,
                    2_u8, 3_u8, 3_u8, 3_u8, 1_u8, 1_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                ]),
                Box::<[_]>::from([
                    10_u8, 7_u8, 6_u8, 10_u8, 14_u8, 24_u8, 31_u8, 37_u8, 7_u8, 7_u8, 8_u8, 11_u8,
                    16_u8, 35_u8, 36_u8, 33_u8, 8_u8, 8_u8, 10_u8, 14_u8, 24_u8, 34_u8, 41_u8,
                    34_u8, 8_u8, 10_u8, 13_u8, 17_u8, 31_u8, 52_u8, 48_u8, 37_u8, 11_u8, 13_u8,
                    22_u8, 34_u8, 41_u8, 65_u8, 62_u8, 46_u8, 14_u8, 21_u8, 33_u8, 38_u8, 49_u8,
                    62_u8, 68_u8, 55_u8, 29_u8, 38_u8, 47_u8, 52_u8, 62_u8, 73_u8, 72_u8, 61_u8,
                    43_u8, 55_u8, 57_u8, 59_u8, 67_u8, 60_u8, 62_u8, 59_u8,
                ]),
            ]),
            Box::<[_]>::from([
                Box::<[_]>::from([
                    9_u8, 9_u8, 9_u8, 12_u8, 11_u8, 12_u8, 24_u8, 13_u8, 13_u8, 24_u8, 50_u8,
                    33_u8, 28_u8, 33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                ]),
                Box::<[_]>::from([
                    3_u8, 4_u8, 5_u8, 9_u8, 20_u8, 20_u8, 20_u8, 20_u8, 4_u8, 4_u8, 5_u8, 13_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 5_u8, 5_u8, 11_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 9_u8, 13_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                    20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
                ]),
                Box::<[_]>::from([
                    9_u8, 9_u8, 12_u8, 24_u8, 50_u8, 50_u8, 50_u8, 50_u8, 9_u8, 11_u8, 13_u8,
                    33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 12_u8, 13_u8, 28_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 24_u8, 33_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                    50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8, 50_u8,
                ]),
                Box::<[_]>::from([
                    5_u8, 5_u8, 7_u8, 14_u8, 30_u8, 30_u8, 30_u8, 30_u8, 5_u8, 6_u8, 8_u8, 20_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 7_u8, 8_u8, 17_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 14_u8, 20_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                    30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8,
                ]),
                Box::<[_]>::from([
                    7_u8, 7_u8, 10_u8, 19_u8, 40_u8, 40_u8, 40_u8, 40_u8, 7_u8, 8_u8, 10_u8, 26_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 10_u8, 10_u8, 22_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 19_u8, 26_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                    40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8, 40_u8,
                ]),
                Box::<[_]>::from([
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                    1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                ]),
                Box::<[_]>::from([
                    2_u8, 2_u8, 2_u8, 5_u8, 10_u8, 10_u8, 10_u8, 10_u8, 2_u8, 2_u8, 3_u8, 7_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 2_u8, 3_u8, 6_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 5_u8, 7_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                    10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
                ]),
                Box::<[_]>::from([
                    10_u8, 11_u8, 14_u8, 28_u8, 59_u8, 59_u8, 59_u8, 59_u8, 11_u8, 13_u8, 16_u8,
                    40_u8, 59_u8, 59_u8, 59_u8, 59_u8, 14_u8, 16_u8, 34_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 28_u8, 40_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                    59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8, 59_u8,
                ]),
            ]),
        ])));
);
thread_local!(
    pub static kComponentIds123_49: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static kComponentIdsGray_50: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static kComponentIdsRGB_51: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static kComponentIdsCustom_52: Value<i32> = Rc::new(RefCell::new(3));
);
thread_local!(
    pub static kNumStockDCHuffmanCodes_53: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static kStockDCHuffmanCodeCounts_54: Value<Box<[Box<[i32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0]),
            Box::<[_]>::from([0, 1, 5, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0]),
        ])));
);
thread_local!(
    pub static kStockDCHuffmanCodeValues_55: Value<Box<[Box<[i32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 256]),
            Box::<[_]>::from([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 256]),
        ])));
);
thread_local!(
    pub static kNumStockACHuffmanCodes_56: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static kStockACHuffmanCodeCounts_57: Value<Box<[Box<[i32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 126]),
            Box::<[_]>::from([0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 120]),
        ])));
);
thread_local!(
    pub static kStockACHuffmanCodeTotalCount_58: Value<i32> = Rc::new(RefCell::new(163));
);
thread_local!(
    pub static kStockACHuffmanCodeValues_59: Value<Box<[Box<[i32]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([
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
            ]),
            Box::<[_]>::from([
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
            ]),
        ])));
);
thread_local!(
    pub static kDefaultDCValues_60: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8, 13_u8,
        14_u8, 15_u8,
    ])));
);
thread_local!(
    pub static kDefaultACValues_61: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u8, 0_u8, 2_u8, 3_u8, 17_u8, 4_u8, 5_u8, 33_u8, 18_u8, 49_u8, 65_u8, 6_u8, 81_u8, 19_u8,
        97_u8, 7_u8, 34_u8, 113_u8, 50_u8, 129_u8, 20_u8, 145_u8, 161_u8, 8_u8, 35_u8, 66_u8,
        177_u8, 193_u8, 21_u8, 82_u8, 209_u8, 240_u8, 36_u8, 51_u8, 98_u8, 114_u8, 9_u8, 130_u8,
        10_u8, 22_u8, 52_u8, 225_u8, 23_u8, 37_u8, 241_u8, 24_u8, 25_u8, 26_u8, 38_u8, 39_u8,
        40_u8, 41_u8, 42_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 67_u8, 68_u8, 69_u8, 70_u8,
        71_u8, 72_u8, 73_u8, 74_u8, 83_u8, 84_u8, 85_u8, 86_u8, 87_u8, 88_u8, 89_u8, 90_u8, 99_u8,
        100_u8, 101_u8, 102_u8, 103_u8, 104_u8, 105_u8, 106_u8, 115_u8, 116_u8, 117_u8, 118_u8,
        119_u8, 120_u8, 121_u8, 122_u8, 131_u8, 132_u8, 133_u8, 134_u8, 135_u8, 136_u8, 137_u8,
        138_u8, 146_u8, 147_u8, 148_u8, 149_u8, 150_u8, 151_u8, 152_u8, 153_u8, 154_u8, 162_u8,
        163_u8, 164_u8, 165_u8, 166_u8, 167_u8, 168_u8, 169_u8, 170_u8, 178_u8, 179_u8, 180_u8,
        181_u8, 182_u8, 183_u8, 184_u8, 185_u8, 186_u8, 194_u8, 195_u8, 196_u8, 197_u8, 198_u8,
        199_u8, 200_u8, 201_u8, 202_u8, 210_u8, 211_u8, 212_u8, 213_u8, 214_u8, 215_u8, 216_u8,
        217_u8, 218_u8, 226_u8, 227_u8, 228_u8, 229_u8, 230_u8, 231_u8, 232_u8, 233_u8, 234_u8,
        242_u8, 243_u8, 244_u8, 245_u8, 246_u8, 247_u8, 248_u8, 249_u8, 250_u8, 16_u8, 32_u8,
        48_u8, 64_u8, 80_u8, 96_u8, 112_u8, 128_u8, 144_u8, 160_u8, 176_u8, 192_u8, 208_u8, 11_u8,
        12_u8, 13_u8, 14_u8, 15_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 43_u8, 44_u8, 45_u8, 46_u8,
        47_u8, 59_u8, 60_u8, 61_u8, 62_u8, 63_u8, 75_u8, 76_u8, 77_u8, 78_u8, 79_u8, 91_u8, 92_u8,
        93_u8, 94_u8, 95_u8, 107_u8, 108_u8, 109_u8, 110_u8, 111_u8, 123_u8, 124_u8, 125_u8,
        126_u8, 127_u8, 139_u8, 140_u8, 141_u8, 142_u8, 143_u8, 155_u8, 156_u8, 157_u8, 158_u8,
        159_u8, 171_u8, 172_u8, 173_u8, 174_u8, 175_u8, 187_u8, 188_u8, 189_u8, 190_u8, 191_u8,
        203_u8, 204_u8, 205_u8, 206_u8, 207_u8, 219_u8, 220_u8, 221_u8, 222_u8, 223_u8, 224_u8,
        235_u8, 236_u8, 237_u8, 238_u8, 239_u8, 251_u8, 252_u8, 253_u8, 254_u8, 255_u8,
    ])));
);
thread_local!(
    pub static kBrunsliSignature_44: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ({ SectionMarker_29(kBrunsliSignatureTag_30.with(|rc| *rc.borrow())) }),
        4_u8,
        (('B' as i8) as u8),
        210_u8,
        213_u8,
        (('N' as i8) as u8),
    ])));
);
thread_local!(
    pub static AppData_0xe0_62: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        224_u8,
        0_u8,
        16_u8,
        (('J' as i8) as u8),
        (('F' as i8) as u8),
        (('I' as i8) as u8),
        (('F' as i8) as u8),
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
    ])));
);
thread_local!(
    pub static AppData_0xec_64: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        236_u8,
        0_u8,
        17_u8,
        (('D' as i8) as u8),
        (('u' as i8) as u8),
        (('c' as i8) as u8),
        (('k' as i8) as u8),
        (('y' as i8) as u8),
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
    ])));
);
thread_local!(
    pub static AppData_0xee_65: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        238_u8,
        0_u8,
        14_u8,
        (('A' as i8) as u8),
        (('d' as i8) as u8),
        (('o' as i8) as u8),
        (('b' as i8) as u8),
        (('e' as i8) as u8),
        0_u8,
        100_u8,
        0_u8,
        0_u8,
        0_u8,
        0_u8,
        1_u8,
    ])));
);
thread_local!(
    pub static AppData_0xe2_63: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        226_u8, 12_u8, 88_u8, 73_u8, 67_u8, 67_u8, 95_u8, 80_u8, 82_u8, 79_u8, 70_u8, 73_u8, 76_u8,
        69_u8, 0_u8, 1_u8, 1_u8, 0_u8, 0_u8, 12_u8, 72_u8, 76_u8, 105_u8, 110_u8, 111_u8, 2_u8,
        16_u8, 0_u8, 0_u8, 109_u8, 110_u8, 116_u8, 114_u8, 82_u8, 71_u8, 66_u8, 32_u8, 88_u8,
        89_u8, 90_u8, 32_u8, 7_u8, 206_u8, 0_u8, 2_u8, 0_u8, 9_u8, 0_u8, 6_u8, 0_u8, 49_u8, 0_u8,
        0_u8, 97_u8, 99_u8, 115_u8, 112_u8, 77_u8, 83_u8, 70_u8, 84_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        73_u8, 69_u8, 67_u8, 32_u8, 115_u8, 82_u8, 71_u8, 66_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 0_u8, 0_u8, 246_u8, 214_u8, 0_u8, 1_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 211_u8, 45_u8, 72_u8, 80_u8, 32_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 17_u8, 99_u8,
        112_u8, 114_u8, 116_u8, 0_u8, 0_u8, 1_u8, 80_u8, 0_u8, 0_u8, 0_u8, 51_u8, 100_u8, 101_u8,
        115_u8, 99_u8, 0_u8, 0_u8, 1_u8, 132_u8, 0_u8, 0_u8, 0_u8, 108_u8, 119_u8, 116_u8, 112_u8,
        116_u8, 0_u8, 0_u8, 1_u8, 240_u8, 0_u8, 0_u8, 0_u8, 20_u8, 98_u8, 107_u8, 112_u8, 116_u8,
        0_u8, 0_u8, 2_u8, 4_u8, 0_u8, 0_u8, 0_u8, 20_u8, 114_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8,
        2_u8, 24_u8, 0_u8, 0_u8, 0_u8, 20_u8, 103_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8, 2_u8, 44_u8,
        0_u8, 0_u8, 0_u8, 20_u8, 98_u8, 88_u8, 89_u8, 90_u8, 0_u8, 0_u8, 2_u8, 64_u8, 0_u8, 0_u8,
        0_u8, 20_u8, 100_u8, 109_u8, 110_u8, 100_u8, 0_u8, 0_u8, 2_u8, 84_u8, 0_u8, 0_u8, 0_u8,
        112_u8, 100_u8, 109_u8, 100_u8, 100_u8, 0_u8, 0_u8, 2_u8, 196_u8, 0_u8, 0_u8, 0_u8, 136_u8,
        118_u8, 117_u8, 101_u8, 100_u8, 0_u8, 0_u8, 3_u8, 76_u8, 0_u8, 0_u8, 0_u8, 134_u8, 118_u8,
        105_u8, 101_u8, 119_u8, 0_u8, 0_u8, 3_u8, 212_u8, 0_u8, 0_u8, 0_u8, 36_u8, 108_u8, 117_u8,
        109_u8, 105_u8, 0_u8, 0_u8, 3_u8, 248_u8, 0_u8, 0_u8, 0_u8, 20_u8, 109_u8, 101_u8, 97_u8,
        115_u8, 0_u8, 0_u8, 4_u8, 12_u8, 0_u8, 0_u8, 0_u8, 36_u8, 116_u8, 101_u8, 99_u8, 104_u8,
        0_u8, 0_u8, 4_u8, 48_u8, 0_u8, 0_u8, 0_u8, 12_u8, 114_u8, 84_u8, 82_u8, 67_u8, 0_u8, 0_u8,
        4_u8, 60_u8, 0_u8, 0_u8, 8_u8, 12_u8, 103_u8, 84_u8, 82_u8, 67_u8, 0_u8, 0_u8, 4_u8, 60_u8,
        0_u8, 0_u8, 8_u8, 12_u8, 98_u8, 84_u8, 82_u8, 67_u8, 0_u8, 0_u8, 4_u8, 60_u8, 0_u8, 0_u8,
        8_u8, 12_u8, 116_u8, 101_u8, 120_u8, 116_u8, 0_u8, 0_u8, 0_u8, 0_u8, 67_u8, 111_u8, 112_u8,
        121_u8, 114_u8, 105_u8, 103_u8, 104_u8, 116_u8, 32_u8, 40_u8, 99_u8, 41_u8, 32_u8, 49_u8,
        57_u8, 57_u8, 56_u8, 32_u8, 72_u8, 101_u8, 119_u8, 108_u8, 101_u8, 116_u8, 116_u8, 45_u8,
        80_u8, 97_u8, 99_u8, 107_u8, 97_u8, 114_u8, 100_u8, 32_u8, 67_u8, 111_u8, 109_u8, 112_u8,
        97_u8, 110_u8, 121_u8, 0_u8, 0_u8, 100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 18_u8, 115_u8, 82_u8, 71_u8, 66_u8, 32_u8, 73_u8, 69_u8, 67_u8, 54_u8,
        49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 18_u8, 115_u8, 82_u8, 71_u8, 66_u8, 32_u8, 73_u8, 69_u8,
        67_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 243_u8, 81_u8,
        0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 1_u8, 22_u8, 204_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 88_u8,
        89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 111_u8, 162_u8, 0_u8, 0_u8, 56_u8,
        245_u8, 0_u8, 0_u8, 3_u8, 144_u8, 88_u8, 89_u8, 90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 98_u8, 153_u8, 0_u8, 0_u8, 183_u8, 133_u8, 0_u8, 0_u8, 24_u8, 218_u8, 88_u8, 89_u8,
        90_u8, 32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 36_u8, 160_u8, 0_u8, 0_u8, 15_u8, 132_u8,
        0_u8, 0_u8, 182_u8, 207_u8, 100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 22_u8, 73_u8, 69_u8, 67_u8, 32_u8, 104_u8, 116_u8, 116_u8, 112_u8, 58_u8,
        47_u8, 47_u8, 119_u8, 119_u8, 119_u8, 46_u8, 105_u8, 101_u8, 99_u8, 46_u8, 99_u8, 104_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 22_u8, 73_u8, 69_u8,
        67_u8, 32_u8, 104_u8, 116_u8, 116_u8, 112_u8, 58_u8, 47_u8, 47_u8, 119_u8, 119_u8, 119_u8,
        46_u8, 105_u8, 101_u8, 99_u8, 46_u8, 99_u8, 104_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 100_u8, 101_u8, 115_u8, 99_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 46_u8, 73_u8, 69_u8, 67_u8, 32_u8, 54_u8, 49_u8,
        57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 32_u8, 68_u8, 101_u8, 102_u8, 97_u8,
        117_u8, 108_u8, 116_u8, 32_u8, 82_u8, 71_u8, 66_u8, 32_u8, 99_u8, 111_u8, 108_u8, 111_u8,
        117_u8, 114_u8, 32_u8, 115_u8, 112_u8, 97_u8, 99_u8, 101_u8, 32_u8, 45_u8, 32_u8, 115_u8,
        82_u8, 71_u8, 66_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        46_u8, 73_u8, 69_u8, 67_u8, 32_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8,
        49_u8, 32_u8, 68_u8, 101_u8, 102_u8, 97_u8, 117_u8, 108_u8, 116_u8, 32_u8, 82_u8, 71_u8,
        66_u8, 32_u8, 99_u8, 111_u8, 108_u8, 111_u8, 117_u8, 114_u8, 32_u8, 115_u8, 112_u8, 97_u8,
        99_u8, 101_u8, 32_u8, 45_u8, 32_u8, 115_u8, 82_u8, 71_u8, 66_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 100_u8, 101_u8, 115_u8, 99_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        44_u8, 82_u8, 101_u8, 102_u8, 101_u8, 114_u8, 101_u8, 110_u8, 99_u8, 101_u8, 32_u8, 86_u8,
        105_u8, 101_u8, 119_u8, 105_u8, 110_u8, 103_u8, 32_u8, 67_u8, 111_u8, 110_u8, 100_u8,
        105_u8, 116_u8, 105_u8, 111_u8, 110_u8, 32_u8, 105_u8, 110_u8, 32_u8, 73_u8, 69_u8, 67_u8,
        54_u8, 49_u8, 57_u8, 54_u8, 54_u8, 45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 44_u8, 82_u8, 101_u8, 102_u8, 101_u8, 114_u8,
        101_u8, 110_u8, 99_u8, 101_u8, 32_u8, 86_u8, 105_u8, 101_u8, 119_u8, 105_u8, 110_u8,
        103_u8, 32_u8, 67_u8, 111_u8, 110_u8, 100_u8, 105_u8, 116_u8, 105_u8, 111_u8, 110_u8,
        32_u8, 105_u8, 110_u8, 32_u8, 73_u8, 69_u8, 67_u8, 54_u8, 49_u8, 57_u8, 54_u8, 54_u8,
        45_u8, 50_u8, 46_u8, 49_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 118_u8, 105_u8, 101_u8, 119_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 19_u8, 164_u8, 254_u8,
        0_u8, 20_u8, 95_u8, 46_u8, 0_u8, 16_u8, 207_u8, 20_u8, 0_u8, 3_u8, 237_u8, 204_u8, 0_u8,
        4_u8, 19_u8, 11_u8, 0_u8, 3_u8, 92_u8, 158_u8, 0_u8, 0_u8, 0_u8, 1_u8, 88_u8, 89_u8, 90_u8,
        32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 76_u8, 9_u8, 86_u8, 0_u8, 80_u8, 0_u8, 0_u8, 0_u8,
        87_u8, 31_u8, 231_u8, 109_u8, 101_u8, 97_u8, 115_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 143_u8, 0_u8, 0_u8, 0_u8, 2_u8, 115_u8, 105_u8, 103_u8,
        32_u8, 0_u8, 0_u8, 0_u8, 0_u8, 67_u8, 82_u8, 84_u8, 32_u8, 99_u8, 117_u8, 114_u8, 118_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 4_u8, 0_u8, 0_u8, 0_u8, 0_u8, 5_u8, 0_u8, 10_u8, 0_u8,
        15_u8, 0_u8, 20_u8, 0_u8, 25_u8, 0_u8, 30_u8, 0_u8, 35_u8, 0_u8, 40_u8, 0_u8, 45_u8, 0_u8,
        50_u8, 0_u8, 55_u8, 0_u8, 59_u8, 0_u8, 64_u8, 0_u8, 69_u8, 0_u8, 74_u8, 0_u8, 79_u8, 0_u8,
        84_u8, 0_u8, 89_u8, 0_u8, 94_u8, 0_u8, 99_u8, 0_u8, 104_u8, 0_u8, 109_u8, 0_u8, 114_u8,
        0_u8, 119_u8, 0_u8, 124_u8, 0_u8, 129_u8, 0_u8, 134_u8, 0_u8, 139_u8, 0_u8, 144_u8, 0_u8,
        149_u8, 0_u8, 154_u8, 0_u8, 159_u8, 0_u8, 164_u8, 0_u8, 169_u8, 0_u8, 174_u8, 0_u8, 178_u8,
        0_u8, 183_u8, 0_u8, 188_u8, 0_u8, 193_u8, 0_u8, 198_u8, 0_u8, 203_u8, 0_u8, 208_u8, 0_u8,
        213_u8, 0_u8, 219_u8, 0_u8, 224_u8, 0_u8, 229_u8, 0_u8, 235_u8, 0_u8, 240_u8, 0_u8, 246_u8,
        0_u8, 251_u8, 1_u8, 1_u8, 1_u8, 7_u8, 1_u8, 13_u8, 1_u8, 19_u8, 1_u8, 25_u8, 1_u8, 31_u8,
        1_u8, 37_u8, 1_u8, 43_u8, 1_u8, 50_u8, 1_u8, 56_u8, 1_u8, 62_u8, 1_u8, 69_u8, 1_u8, 76_u8,
        1_u8, 82_u8, 1_u8, 89_u8, 1_u8, 96_u8, 1_u8, 103_u8, 1_u8, 110_u8, 1_u8, 117_u8, 1_u8,
        124_u8, 1_u8, 131_u8, 1_u8, 139_u8, 1_u8, 146_u8, 1_u8, 154_u8, 1_u8, 161_u8, 1_u8, 169_u8,
        1_u8, 177_u8, 1_u8, 185_u8, 1_u8, 193_u8, 1_u8, 201_u8, 1_u8, 209_u8, 1_u8, 217_u8, 1_u8,
        225_u8, 1_u8, 233_u8, 1_u8, 242_u8, 1_u8, 250_u8, 2_u8, 3_u8, 2_u8, 12_u8, 2_u8, 20_u8,
        2_u8, 29_u8, 2_u8, 38_u8, 2_u8, 47_u8, 2_u8, 56_u8, 2_u8, 65_u8, 2_u8, 75_u8, 2_u8, 84_u8,
        2_u8, 93_u8, 2_u8, 103_u8, 2_u8, 113_u8, 2_u8, 122_u8, 2_u8, 132_u8, 2_u8, 142_u8, 2_u8,
        152_u8, 2_u8, 162_u8, 2_u8, 172_u8, 2_u8, 182_u8, 2_u8, 193_u8, 2_u8, 203_u8, 2_u8, 213_u8,
        2_u8, 224_u8, 2_u8, 235_u8, 2_u8, 245_u8, 3_u8, 0_u8, 3_u8, 11_u8, 3_u8, 22_u8, 3_u8,
        33_u8, 3_u8, 45_u8, 3_u8, 56_u8, 3_u8, 67_u8, 3_u8, 79_u8, 3_u8, 90_u8, 3_u8, 102_u8, 3_u8,
        114_u8, 3_u8, 126_u8, 3_u8, 138_u8, 3_u8, 150_u8, 3_u8, 162_u8, 3_u8, 174_u8, 3_u8, 186_u8,
        3_u8, 199_u8, 3_u8, 211_u8, 3_u8, 224_u8, 3_u8, 236_u8, 3_u8, 249_u8, 4_u8, 6_u8, 4_u8,
        19_u8, 4_u8, 32_u8, 4_u8, 45_u8, 4_u8, 59_u8, 4_u8, 72_u8, 4_u8, 85_u8, 4_u8, 99_u8, 4_u8,
        113_u8, 4_u8, 126_u8, 4_u8, 140_u8, 4_u8, 154_u8, 4_u8, 168_u8, 4_u8, 182_u8, 4_u8, 196_u8,
        4_u8, 211_u8, 4_u8, 225_u8, 4_u8, 240_u8, 4_u8, 254_u8, 5_u8, 13_u8, 5_u8, 28_u8, 5_u8,
        43_u8, 5_u8, 58_u8, 5_u8, 73_u8, 5_u8, 88_u8, 5_u8, 103_u8, 5_u8, 119_u8, 5_u8, 134_u8,
        5_u8, 150_u8, 5_u8, 166_u8, 5_u8, 181_u8, 5_u8, 197_u8, 5_u8, 213_u8, 5_u8, 229_u8, 5_u8,
        246_u8, 6_u8, 6_u8, 6_u8, 22_u8, 6_u8, 39_u8, 6_u8, 55_u8, 6_u8, 72_u8, 6_u8, 89_u8, 6_u8,
        106_u8, 6_u8, 123_u8, 6_u8, 140_u8, 6_u8, 157_u8, 6_u8, 175_u8, 6_u8, 192_u8, 6_u8, 209_u8,
        6_u8, 227_u8, 6_u8, 245_u8, 7_u8, 7_u8, 7_u8, 25_u8, 7_u8, 43_u8, 7_u8, 61_u8, 7_u8, 79_u8,
        7_u8, 97_u8, 7_u8, 116_u8, 7_u8, 134_u8, 7_u8, 153_u8, 7_u8, 172_u8, 7_u8, 191_u8, 7_u8,
        210_u8, 7_u8, 229_u8, 7_u8, 248_u8, 8_u8, 11_u8, 8_u8, 31_u8, 8_u8, 50_u8, 8_u8, 70_u8,
        8_u8, 90_u8, 8_u8, 110_u8, 8_u8, 130_u8, 8_u8, 150_u8, 8_u8, 170_u8, 8_u8, 190_u8, 8_u8,
        210_u8, 8_u8, 231_u8, 8_u8, 251_u8, 9_u8, 16_u8, 9_u8, 37_u8, 9_u8, 58_u8, 9_u8, 79_u8,
        9_u8, 100_u8, 9_u8, 121_u8, 9_u8, 143_u8, 9_u8, 164_u8, 9_u8, 186_u8, 9_u8, 207_u8, 9_u8,
        229_u8, 9_u8, 251_u8, 10_u8, 17_u8, 10_u8, 39_u8, 10_u8, 61_u8, 10_u8, 84_u8, 10_u8,
        106_u8, 10_u8, 129_u8, 10_u8, 152_u8, 10_u8, 174_u8, 10_u8, 197_u8, 10_u8, 220_u8, 10_u8,
        243_u8, 11_u8, 11_u8, 11_u8, 34_u8, 11_u8, 57_u8, 11_u8, 81_u8, 11_u8, 105_u8, 11_u8,
        128_u8, 11_u8, 152_u8, 11_u8, 176_u8, 11_u8, 200_u8, 11_u8, 225_u8, 11_u8, 249_u8, 12_u8,
        18_u8, 12_u8, 42_u8, 12_u8, 67_u8, 12_u8, 92_u8, 12_u8, 117_u8, 12_u8, 142_u8, 12_u8,
        167_u8, 12_u8, 192_u8, 12_u8, 217_u8, 12_u8, 243_u8, 13_u8, 13_u8, 13_u8, 38_u8, 13_u8,
        64_u8, 13_u8, 90_u8, 13_u8, 116_u8, 13_u8, 142_u8, 13_u8, 169_u8, 13_u8, 195_u8, 13_u8,
        222_u8, 13_u8, 248_u8, 14_u8, 19_u8, 14_u8, 46_u8, 14_u8, 73_u8, 14_u8, 100_u8, 14_u8,
        127_u8, 14_u8, 155_u8, 14_u8, 182_u8, 14_u8, 210_u8, 14_u8, 238_u8, 15_u8, 9_u8, 15_u8,
        37_u8, 15_u8, 65_u8, 15_u8, 94_u8, 15_u8, 122_u8, 15_u8, 150_u8, 15_u8, 179_u8, 15_u8,
        207_u8, 15_u8, 236_u8, 16_u8, 9_u8, 16_u8, 38_u8, 16_u8, 67_u8, 16_u8, 97_u8, 16_u8,
        126_u8, 16_u8, 155_u8, 16_u8, 185_u8, 16_u8, 215_u8, 16_u8, 245_u8, 17_u8, 19_u8, 17_u8,
        49_u8, 17_u8, 79_u8, 17_u8, 109_u8, 17_u8, 140_u8, 17_u8, 170_u8, 17_u8, 201_u8, 17_u8,
        232_u8, 18_u8, 7_u8, 18_u8, 38_u8, 18_u8, 69_u8, 18_u8, 100_u8, 18_u8, 132_u8, 18_u8,
        163_u8, 18_u8, 195_u8, 18_u8, 227_u8, 19_u8, 3_u8, 19_u8, 35_u8, 19_u8, 67_u8, 19_u8,
        99_u8, 19_u8, 131_u8, 19_u8, 164_u8, 19_u8, 197_u8, 19_u8, 229_u8, 20_u8, 6_u8, 20_u8,
        39_u8, 20_u8, 73_u8, 20_u8, 106_u8, 20_u8, 139_u8, 20_u8, 173_u8, 20_u8, 206_u8, 20_u8,
        240_u8, 21_u8, 18_u8, 21_u8, 52_u8, 21_u8, 86_u8, 21_u8, 120_u8, 21_u8, 155_u8, 21_u8,
        189_u8, 21_u8, 224_u8, 22_u8, 3_u8, 22_u8, 38_u8, 22_u8, 73_u8, 22_u8, 108_u8, 22_u8,
        143_u8, 22_u8, 178_u8, 22_u8, 214_u8, 22_u8, 250_u8, 23_u8, 29_u8, 23_u8, 65_u8, 23_u8,
        101_u8, 23_u8, 137_u8, 23_u8, 174_u8, 23_u8, 210_u8, 23_u8, 247_u8, 24_u8, 27_u8, 24_u8,
        64_u8, 24_u8, 101_u8, 24_u8, 138_u8, 24_u8, 175_u8, 24_u8, 213_u8, 24_u8, 250_u8, 25_u8,
        32_u8, 25_u8, 69_u8, 25_u8, 107_u8, 25_u8, 145_u8, 25_u8, 183_u8, 25_u8, 221_u8, 26_u8,
        4_u8, 26_u8, 42_u8, 26_u8, 81_u8, 26_u8, 119_u8, 26_u8, 158_u8, 26_u8, 197_u8, 26_u8,
        236_u8, 27_u8, 20_u8, 27_u8, 59_u8, 27_u8, 99_u8, 27_u8, 138_u8, 27_u8, 178_u8, 27_u8,
        218_u8, 28_u8, 2_u8, 28_u8, 42_u8, 28_u8, 82_u8, 28_u8, 123_u8, 28_u8, 163_u8, 28_u8,
        204_u8, 28_u8, 245_u8, 29_u8, 30_u8, 29_u8, 71_u8, 29_u8, 112_u8, 29_u8, 153_u8, 29_u8,
        195_u8, 29_u8, 236_u8, 30_u8, 22_u8, 30_u8, 64_u8, 30_u8, 106_u8, 30_u8, 148_u8, 30_u8,
        190_u8, 30_u8, 233_u8, 31_u8, 19_u8, 31_u8, 62_u8, 31_u8, 105_u8, 31_u8, 148_u8, 31_u8,
        191_u8, 31_u8, 234_u8, 32_u8, 21_u8, 32_u8, 65_u8, 32_u8, 108_u8, 32_u8, 152_u8, 32_u8,
        196_u8, 32_u8, 240_u8, 33_u8, 28_u8, 33_u8, 72_u8, 33_u8, 117_u8, 33_u8, 161_u8, 33_u8,
        206_u8, 33_u8, 251_u8, 34_u8, 39_u8, 34_u8, 85_u8, 34_u8, 130_u8, 34_u8, 175_u8, 34_u8,
        221_u8, 35_u8, 10_u8, 35_u8, 56_u8, 35_u8, 102_u8, 35_u8, 148_u8, 35_u8, 194_u8, 35_u8,
        240_u8, 36_u8, 31_u8, 36_u8, 77_u8, 36_u8, 124_u8, 36_u8, 171_u8, 36_u8, 218_u8, 37_u8,
        9_u8, 37_u8, 56_u8, 37_u8, 104_u8, 37_u8, 151_u8, 37_u8, 199_u8, 37_u8, 247_u8, 38_u8,
        39_u8, 38_u8, 87_u8, 38_u8, 135_u8, 38_u8, 183_u8, 38_u8, 232_u8, 39_u8, 24_u8, 39_u8,
        73_u8, 39_u8, 122_u8, 39_u8, 171_u8, 39_u8, 220_u8, 40_u8, 13_u8, 40_u8, 63_u8, 40_u8,
        113_u8, 40_u8, 162_u8, 40_u8, 212_u8, 41_u8, 6_u8, 41_u8, 56_u8, 41_u8, 107_u8, 41_u8,
        157_u8, 41_u8, 208_u8, 42_u8, 2_u8, 42_u8, 53_u8, 42_u8, 104_u8, 42_u8, 155_u8, 42_u8,
        207_u8, 43_u8, 2_u8, 43_u8, 54_u8, 43_u8, 105_u8, 43_u8, 157_u8, 43_u8, 209_u8, 44_u8,
        5_u8, 44_u8, 57_u8, 44_u8, 110_u8, 44_u8, 162_u8, 44_u8, 215_u8, 45_u8, 12_u8, 45_u8,
        65_u8, 45_u8, 118_u8, 45_u8, 171_u8, 45_u8, 225_u8, 46_u8, 22_u8, 46_u8, 76_u8, 46_u8,
        130_u8, 46_u8, 183_u8, 46_u8, 238_u8, 47_u8, 36_u8, 47_u8, 90_u8, 47_u8, 145_u8, 47_u8,
        199_u8, 47_u8, 254_u8, 48_u8, 53_u8, 48_u8, 108_u8, 48_u8, 164_u8, 48_u8, 219_u8, 49_u8,
        18_u8, 49_u8, 74_u8, 49_u8, 130_u8, 49_u8, 186_u8, 49_u8, 242_u8, 50_u8, 42_u8, 50_u8,
        99_u8, 50_u8, 155_u8, 50_u8, 212_u8, 51_u8, 13_u8, 51_u8, 70_u8, 51_u8, 127_u8, 51_u8,
        184_u8, 51_u8, 241_u8, 52_u8, 43_u8, 52_u8, 101_u8, 52_u8, 158_u8, 52_u8, 216_u8, 53_u8,
        19_u8, 53_u8, 77_u8, 53_u8, 135_u8, 53_u8, 194_u8, 53_u8, 253_u8, 54_u8, 55_u8, 54_u8,
        114_u8, 54_u8, 174_u8, 54_u8, 233_u8, 55_u8, 36_u8, 55_u8, 96_u8, 55_u8, 156_u8, 55_u8,
        215_u8, 56_u8, 20_u8, 56_u8, 80_u8, 56_u8, 140_u8, 56_u8, 200_u8, 57_u8, 5_u8, 57_u8,
        66_u8, 57_u8, 127_u8, 57_u8, 188_u8, 57_u8, 249_u8, 58_u8, 54_u8, 58_u8, 116_u8, 58_u8,
        178_u8, 58_u8, 239_u8, 59_u8, 45_u8, 59_u8, 107_u8, 59_u8, 170_u8, 59_u8, 232_u8, 60_u8,
        39_u8, 60_u8, 101_u8, 60_u8, 164_u8, 60_u8, 227_u8, 61_u8, 34_u8, 61_u8, 97_u8, 61_u8,
        161_u8, 61_u8, 224_u8, 62_u8, 32_u8, 62_u8, 96_u8, 62_u8, 160_u8, 62_u8, 224_u8, 63_u8,
        33_u8, 63_u8, 97_u8, 63_u8, 162_u8, 63_u8, 226_u8, 64_u8, 35_u8, 64_u8, 100_u8, 64_u8,
        166_u8, 64_u8, 231_u8, 65_u8, 41_u8, 65_u8, 106_u8, 65_u8, 172_u8, 65_u8, 238_u8, 66_u8,
        48_u8, 66_u8, 114_u8, 66_u8, 181_u8, 66_u8, 247_u8, 67_u8, 58_u8, 67_u8, 125_u8, 67_u8,
        192_u8, 68_u8, 3_u8, 68_u8, 71_u8, 68_u8, 138_u8, 68_u8, 206_u8, 69_u8, 18_u8, 69_u8,
        85_u8, 69_u8, 154_u8, 69_u8, 222_u8, 70_u8, 34_u8, 70_u8, 103_u8, 70_u8, 171_u8, 70_u8,
        240_u8, 71_u8, 53_u8, 71_u8, 123_u8, 71_u8, 192_u8, 72_u8, 5_u8, 72_u8, 75_u8, 72_u8,
        145_u8, 72_u8, 215_u8, 73_u8, 29_u8, 73_u8, 99_u8, 73_u8, 169_u8, 73_u8, 240_u8, 74_u8,
        55_u8, 74_u8, 125_u8, 74_u8, 196_u8, 75_u8, 12_u8, 75_u8, 83_u8, 75_u8, 154_u8, 75_u8,
        226_u8, 76_u8, 42_u8, 76_u8, 114_u8, 76_u8, 186_u8, 77_u8, 2_u8, 77_u8, 74_u8, 77_u8,
        147_u8, 77_u8, 220_u8, 78_u8, 37_u8, 78_u8, 110_u8, 78_u8, 183_u8, 79_u8, 0_u8, 79_u8,
        73_u8, 79_u8, 147_u8, 79_u8, 221_u8, 80_u8, 39_u8, 80_u8, 113_u8, 80_u8, 187_u8, 81_u8,
        6_u8, 81_u8, 80_u8, 81_u8, 155_u8, 81_u8, 230_u8, 82_u8, 49_u8, 82_u8, 124_u8, 82_u8,
        199_u8, 83_u8, 19_u8, 83_u8, 95_u8, 83_u8, 170_u8, 83_u8, 246_u8, 84_u8, 66_u8, 84_u8,
        143_u8, 84_u8, 219_u8, 85_u8, 40_u8, 85_u8, 117_u8, 85_u8, 194_u8, 86_u8, 15_u8, 86_u8,
        92_u8, 86_u8, 169_u8, 86_u8, 247_u8, 87_u8, 68_u8, 87_u8, 146_u8, 87_u8, 224_u8, 88_u8,
        47_u8, 88_u8, 125_u8, 88_u8, 203_u8, 89_u8, 26_u8, 89_u8, 105_u8, 89_u8, 184_u8, 90_u8,
        7_u8, 90_u8, 86_u8, 90_u8, 166_u8, 90_u8, 245_u8, 91_u8, 69_u8, 91_u8, 149_u8, 91_u8,
        229_u8, 92_u8, 53_u8, 92_u8, 134_u8, 92_u8, 214_u8, 93_u8, 39_u8, 93_u8, 120_u8, 93_u8,
        201_u8, 94_u8, 26_u8, 94_u8, 108_u8, 94_u8, 189_u8, 95_u8, 15_u8, 95_u8, 97_u8, 95_u8,
        179_u8, 96_u8, 5_u8, 96_u8, 87_u8, 96_u8, 170_u8, 96_u8, 252_u8, 97_u8, 79_u8, 97_u8,
        162_u8, 97_u8, 245_u8, 98_u8, 73_u8, 98_u8, 156_u8, 98_u8, 240_u8, 99_u8, 67_u8, 99_u8,
        151_u8, 99_u8, 235_u8, 100_u8, 64_u8, 100_u8, 148_u8, 100_u8, 233_u8, 101_u8, 61_u8,
        101_u8, 146_u8, 101_u8, 231_u8, 102_u8, 61_u8, 102_u8, 146_u8, 102_u8, 232_u8, 103_u8,
        61_u8, 103_u8, 147_u8, 103_u8, 233_u8, 104_u8, 63_u8, 104_u8, 150_u8, 104_u8, 236_u8,
        105_u8, 67_u8, 105_u8, 154_u8, 105_u8, 241_u8, 106_u8, 72_u8, 106_u8, 159_u8, 106_u8,
        247_u8, 107_u8, 79_u8, 107_u8, 167_u8, 107_u8, 255_u8, 108_u8, 87_u8, 108_u8, 175_u8,
        109_u8, 8_u8, 109_u8, 96_u8, 109_u8, 185_u8, 110_u8, 18_u8, 110_u8, 107_u8, 110_u8, 196_u8,
        111_u8, 30_u8, 111_u8, 120_u8, 111_u8, 209_u8, 112_u8, 43_u8, 112_u8, 134_u8, 112_u8,
        224_u8, 113_u8, 58_u8, 113_u8, 149_u8, 113_u8, 240_u8, 114_u8, 75_u8, 114_u8, 166_u8,
        115_u8, 1_u8, 115_u8, 93_u8, 115_u8, 184_u8, 116_u8, 20_u8, 116_u8, 112_u8, 116_u8, 204_u8,
        117_u8, 40_u8, 117_u8, 133_u8, 117_u8, 225_u8, 118_u8, 62_u8, 118_u8, 155_u8, 118_u8,
        248_u8, 119_u8, 86_u8, 119_u8, 179_u8, 120_u8, 17_u8, 120_u8, 110_u8, 120_u8, 204_u8,
        121_u8, 42_u8, 121_u8, 137_u8, 121_u8, 231_u8, 122_u8, 70_u8, 122_u8, 165_u8, 123_u8, 4_u8,
        123_u8, 99_u8, 123_u8, 194_u8, 124_u8, 33_u8, 124_u8, 129_u8, 124_u8, 225_u8, 125_u8,
        65_u8, 125_u8, 161_u8, 126_u8, 1_u8, 126_u8, 98_u8, 126_u8, 194_u8, 127_u8, 35_u8, 127_u8,
        132_u8, 127_u8, 229_u8, 128_u8, 71_u8, 128_u8, 168_u8, 129_u8, 10_u8, 129_u8, 107_u8,
        129_u8, 205_u8, 130_u8, 48_u8, 130_u8, 146_u8, 130_u8, 244_u8, 131_u8, 87_u8, 131_u8,
        186_u8, 132_u8, 29_u8, 132_u8, 128_u8, 132_u8, 227_u8, 133_u8, 71_u8, 133_u8, 171_u8,
        134_u8, 14_u8, 134_u8, 114_u8, 134_u8, 215_u8, 135_u8, 59_u8, 135_u8, 159_u8, 136_u8, 4_u8,
        136_u8, 105_u8, 136_u8, 206_u8, 137_u8, 51_u8, 137_u8, 153_u8, 137_u8, 254_u8, 138_u8,
        100_u8, 138_u8, 202_u8, 139_u8, 48_u8, 139_u8, 150_u8, 139_u8, 252_u8, 140_u8, 99_u8,
        140_u8, 202_u8, 141_u8, 49_u8, 141_u8, 152_u8, 141_u8, 255_u8, 142_u8, 102_u8, 142_u8,
        206_u8, 143_u8, 54_u8, 143_u8, 158_u8, 144_u8, 6_u8, 144_u8, 110_u8, 144_u8, 214_u8,
        145_u8, 63_u8, 145_u8, 168_u8, 146_u8, 17_u8, 146_u8, 122_u8, 146_u8, 227_u8, 147_u8,
        77_u8, 147_u8, 182_u8, 148_u8, 32_u8, 148_u8, 138_u8, 148_u8, 244_u8, 149_u8, 95_u8,
        149_u8, 201_u8, 150_u8, 52_u8, 150_u8, 159_u8, 151_u8, 10_u8, 151_u8, 117_u8, 151_u8,
        224_u8, 152_u8, 76_u8, 152_u8, 184_u8, 153_u8, 36_u8, 153_u8, 144_u8, 153_u8, 252_u8,
        154_u8, 104_u8, 154_u8, 213_u8, 155_u8, 66_u8, 155_u8, 175_u8, 156_u8, 28_u8, 156_u8,
        137_u8, 156_u8, 247_u8, 157_u8, 100_u8, 157_u8, 210_u8, 158_u8, 64_u8, 158_u8, 174_u8,
        159_u8, 29_u8, 159_u8, 139_u8, 159_u8, 250_u8, 160_u8, 105_u8, 160_u8, 216_u8, 161_u8,
        71_u8, 161_u8, 182_u8, 162_u8, 38_u8, 162_u8, 150_u8, 163_u8, 6_u8, 163_u8, 118_u8, 163_u8,
        230_u8, 164_u8, 86_u8, 164_u8, 199_u8, 165_u8, 56_u8, 165_u8, 169_u8, 166_u8, 26_u8,
        166_u8, 139_u8, 166_u8, 253_u8, 167_u8, 110_u8, 167_u8, 224_u8, 168_u8, 82_u8, 168_u8,
        196_u8, 169_u8, 55_u8, 169_u8, 169_u8, 170_u8, 28_u8, 170_u8, 143_u8, 171_u8, 2_u8, 171_u8,
        117_u8, 171_u8, 233_u8, 172_u8, 92_u8, 172_u8, 208_u8, 173_u8, 68_u8, 173_u8, 184_u8,
        174_u8, 45_u8, 174_u8, 161_u8, 175_u8, 22_u8, 175_u8, 139_u8, 176_u8, 0_u8, 176_u8, 117_u8,
        176_u8, 234_u8, 177_u8, 96_u8, 177_u8, 214_u8, 178_u8, 75_u8, 178_u8, 194_u8, 179_u8,
        56_u8, 179_u8, 174_u8, 180_u8, 37_u8, 180_u8, 156_u8, 181_u8, 19_u8, 181_u8, 138_u8,
        182_u8, 1_u8, 182_u8, 121_u8, 182_u8, 240_u8, 183_u8, 104_u8, 183_u8, 224_u8, 184_u8,
        89_u8, 184_u8, 209_u8, 185_u8, 74_u8, 185_u8, 194_u8, 186_u8, 59_u8, 186_u8, 181_u8,
        187_u8, 46_u8, 187_u8, 167_u8, 188_u8, 33_u8, 188_u8, 155_u8, 189_u8, 21_u8, 189_u8,
        143_u8, 190_u8, 10_u8, 190_u8, 132_u8, 190_u8, 255_u8, 191_u8, 122_u8, 191_u8, 245_u8,
        192_u8, 112_u8, 192_u8, 236_u8, 193_u8, 103_u8, 193_u8, 227_u8, 194_u8, 95_u8, 194_u8,
        219_u8, 195_u8, 88_u8, 195_u8, 212_u8, 196_u8, 81_u8, 196_u8, 206_u8, 197_u8, 75_u8,
        197_u8, 200_u8, 198_u8, 70_u8, 198_u8, 195_u8, 199_u8, 65_u8, 199_u8, 191_u8, 200_u8,
        61_u8, 200_u8, 188_u8, 201_u8, 58_u8, 201_u8, 185_u8, 202_u8, 56_u8, 202_u8, 183_u8,
        203_u8, 54_u8, 203_u8, 182_u8, 204_u8, 53_u8, 204_u8, 181_u8, 205_u8, 53_u8, 205_u8,
        181_u8, 206_u8, 54_u8, 206_u8, 182_u8, 207_u8, 55_u8, 207_u8, 184_u8, 208_u8, 57_u8,
        208_u8, 186_u8, 209_u8, 60_u8, 209_u8, 190_u8, 210_u8, 63_u8, 210_u8, 193_u8, 211_u8,
        68_u8, 211_u8, 198_u8, 212_u8, 73_u8, 212_u8, 203_u8, 213_u8, 78_u8, 213_u8, 209_u8,
        214_u8, 85_u8, 214_u8, 216_u8, 215_u8, 92_u8, 215_u8, 224_u8, 216_u8, 100_u8, 216_u8,
        232_u8, 217_u8, 108_u8, 217_u8, 241_u8, 218_u8, 118_u8, 218_u8, 251_u8, 219_u8, 128_u8,
        220_u8, 5_u8, 220_u8, 138_u8, 221_u8, 16_u8, 221_u8, 150_u8, 222_u8, 28_u8, 222_u8, 162_u8,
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
    ])));
);
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGComponentScanInfo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGComponentScanInfo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_JPEGComponentScanInfo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGQuantTable {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGHuffmanCode {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGComponent {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_JPEGScanInfo {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGScanInfo_ExtraZeroRunInfo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGQuantTable {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGHuffmanCode {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGComponent {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        brunsli_JPEGComponent::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_JPEGScanInfo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        brunsli_JPEGScanInfo::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn BrunsliUnalignedRead16_66(mut p: AnyPtr) -> u16 {
    let t: Value<u16> = Rc::new(RefCell::new(0_u16));
    {
        let mut __tmp_0 = { (t.as_pointer()).to_any() };
        (__tmp_0).memcpy(&(p), (::std::mem::size_of::<u16>()));
        ((__tmp_0).clone())
    };
    return (*t.borrow());
}
pub fn BrunsliUnalignedWrite16_67(mut p: AnyPtr, v: u16) {
    let v: Value<u16> = Rc::new(RefCell::new(v));
    {
        (p).memcpy(&((v.as_pointer()).to_any()), (::std::mem::size_of::<u16>()));
        ((p).clone())
    };
}
pub fn BrunsliUnalignedRead32_68(mut p: AnyPtr) -> u32 {
    let t: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let mut __tmp_1 = { (t.as_pointer()).to_any() };
        (__tmp_1).memcpy(&(p), (::std::mem::size_of::<u32>()));
        ((__tmp_1).clone())
    };
    return (*t.borrow());
}
pub fn BrunsliUnalignedRead64_69(mut p: AnyPtr) -> u64 {
    let t: Value<u64> = Rc::new(RefCell::new(0_u64));
    {
        let mut __tmp_2 = { (t.as_pointer()).to_any() };
        (__tmp_2).memcpy(&(p), (::std::mem::size_of::<u64>()));
        ((__tmp_2).clone())
    };
    return (*t.borrow());
}
pub fn BrunsliUnalignedWrite64_70(mut p: AnyPtr, v: u64) {
    let v: Value<u64> = Rc::new(RefCell::new(v));
    {
        (p).memcpy(&((v.as_pointer()).to_any()), (::std::mem::size_of::<u64>()));
        ((p).clone())
    };
}
pub fn Append_71(mut dst: Ptr<CxxVector<u8>>, mut begin: Ptr<u8>, mut end: Ptr<u8>) {
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            ((dst).clone()).bind_lvalue(),
            (temporary!(
                __tmp_3,
                Constructor::construct(
                    (__tmp_3.as_pointer()),
                    (
                        ((Rc::new(RefCell::new(CxxVector::end(((dst).clone()).bind_lvalue()))))
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((begin).clone()))).as_pointer()).bind_parameter_object(),
            ((Rc::new(RefCell::new((end).clone()))).as_pointer()).bind_parameter_object(),
        )
    };
}
pub fn Append_72(mut dst: Ptr<CxxVector<u8>>, mut begin: Ptr<u8>, mut length: usize) {
    ({
        Append_71(
            (dst).clone(),
            (begin).clone(),
            begin.offset((length) as isize),
        )
    });
}
pub fn Append_73(mut dst: Ptr<CxxVector<u8>>, src: LvalueRef<Const<CxxVector<u8>>>) {
    let src = src.as_pointer();
    ({
        Append_72(
            (dst).clone(),
            CxxVector::data_const(((src).clone()).bind_lvalue_const()),
            CxxVector::size(((src).clone()).bind_lvalue_const()),
        )
    });
}
pub fn Log2FloorNonZero_74(mut n: u32) -> i32 {
    return (31 ^ (n).leading_zeros() as i32);
}
pub fn BrunsliSuppressUnusedFunctions_75() {}
thread_local!(
    pub static kNormalizeThreshold_76: Value<u8> = Rc::new(RefCell::new(254_u8));
);
thread_local!(
    pub static kDivLut17_77: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u16, 0_u16, 0_u16, 43690_u16, 32768_u16, 26214_u16, 21845_u16, 18724_u16, 16384_u16,
        14563_u16, 13107_u16, 11915_u16, 10922_u16, 10082_u16, 9362_u16, 8738_u16, 8192_u16,
        7710_u16, 7281_u16, 6898_u16, 6553_u16, 6241_u16, 5957_u16, 5698_u16, 5461_u16, 5242_u16,
        5041_u16, 4854_u16, 4681_u16, 4519_u16, 4369_u16, 4228_u16, 4096_u16, 3971_u16, 3855_u16,
        3744_u16, 3640_u16, 3542_u16, 3449_u16, 3360_u16, 3276_u16, 3196_u16, 3120_u16, 3048_u16,
        2978_u16, 2912_u16, 2849_u16, 2788_u16, 2730_u16, 2674_u16, 2621_u16, 2570_u16, 2520_u16,
        2473_u16, 2427_u16, 2383_u16, 2340_u16, 2299_u16, 2259_u16, 2221_u16, 2184_u16, 2148_u16,
        2114_u16, 2080_u16, 2048_u16, 2016_u16, 1985_u16, 1956_u16, 1927_u16, 1899_u16, 1872_u16,
        1846_u16, 1820_u16, 1795_u16, 1771_u16, 1747_u16, 1724_u16, 1702_u16, 1680_u16, 1659_u16,
        1638_u16, 1618_u16, 1598_u16, 1579_u16, 1560_u16, 1542_u16, 1524_u16, 1506_u16, 1489_u16,
        1472_u16, 1456_u16, 1440_u16, 1424_u16, 1409_u16, 1394_u16, 1379_u16, 1365_u16, 1351_u16,
        1337_u16, 1323_u16, 1310_u16, 1297_u16, 1285_u16, 1272_u16, 1260_u16, 1248_u16, 1236_u16,
        1224_u16, 1213_u16, 1202_u16, 1191_u16, 1180_u16, 1170_u16, 1159_u16, 1149_u16, 1139_u16,
        1129_u16, 1120_u16, 1110_u16, 1101_u16, 1092_u16, 1083_u16, 1074_u16, 1065_u16, 1057_u16,
        1048_u16, 1040_u16, 1032_u16, 1024_u16, 1016_u16, 1008_u16, 1000_u16, 992_u16, 985_u16,
        978_u16, 970_u16, 963_u16, 956_u16, 949_u16, 942_u16, 936_u16, 929_u16, 923_u16, 916_u16,
        910_u16, 903_u16, 897_u16, 891_u16, 885_u16, 879_u16, 873_u16, 868_u16, 862_u16, 856_u16,
        851_u16, 845_u16, 840_u16, 834_u16, 829_u16, 824_u16, 819_u16, 814_u16, 809_u16, 804_u16,
        799_u16, 794_u16, 789_u16, 784_u16, 780_u16, 775_u16, 771_u16, 766_u16, 762_u16, 757_u16,
        753_u16, 748_u16, 744_u16, 740_u16, 736_u16, 732_u16, 728_u16, 724_u16, 720_u16, 716_u16,
        712_u16, 708_u16, 704_u16, 700_u16, 697_u16, 693_u16, 689_u16, 686_u16, 682_u16, 679_u16,
        675_u16, 672_u16, 668_u16, 665_u16, 661_u16, 658_u16, 655_u16, 652_u16, 648_u16, 645_u16,
        642_u16, 639_u16, 636_u16, 633_u16, 630_u16, 627_u16, 624_u16, 621_u16, 618_u16, 615_u16,
        612_u16, 609_u16, 606_u16, 604_u16, 601_u16, 598_u16, 595_u16, 593_u16, 590_u16, 587_u16,
        585_u16, 582_u16, 579_u16, 577_u16, 574_u16, 572_u16, 569_u16, 567_u16, 564_u16, 562_u16,
        560_u16, 557_u16, 555_u16, 553_u16, 550_u16, 548_u16, 546_u16, 543_u16, 541_u16, 539_u16,
        537_u16, 534_u16, 532_u16, 530_u16, 528_u16, 526_u16, 524_u16, 522_u16, 520_u16, 518_u16,
        516_u16,
    ])));
);
pub fn FastDivide_78(mut numerator: u32, mut denominator: u8) -> u8 {
    let mut result: u32 = (((numerator).wrapping_mul(
        (({
            let __idx0 = (denominator) as usize;
            kDivLut17_77.with(|rc| rc.borrow()[__idx0])
        }) as u32),
    )) >> 17);
    if !(result < 256_u32) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"context.cc"),
                55,
                Ptr::<i8>::from_string_literal(b"FastDivide"),
            )
        });
        'loop_: while true {}
    };
    return (result as u8);
}
thread_local!(
    pub static kInitProb_80: Value<u8> = Rc::new(RefCell::new(134_u8));
);
thread_local!(
    pub static kInitProbCount_81: Value<u8> = Rc::new(RefCell::new(3_u8));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct brunsli_Prob {
    #[offset(0)]
    prob8: u8,
    #[offset(1)]
    total: u8,
    #[offset(2)]
    count: u16,
}
impl brunsli_Prob {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn Init(this: LvalueRef<Self>, mut probability: u8) {
        let this = this.as_pointer();
        field!(this, prob8).write(probability);
        field!(this, total).write(kInitProbCount_81.with(|rc| *rc.borrow()));
        field!(this, count).write(
            (((kInitProbCount_81.with(|rc| *rc.borrow()) as i32) * (probability as i32)) as u16),
        );
    }
    pub fn Add(this: LvalueRef<Self>, mut val: i32) {
        let this = this.as_pointer();
        field!(this, total).with_mut(|__v| {
            __v.prefix_inc();
        });
        if (val == 0) {
            field!(this, count).write({ ((this.with(|__s| __s.count) as i32) + 256) as u16 });
        } else {
            field!(this, count).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        let __rhs = ({
            FastDivide_78(
                (this.with(|__s| __s.count) as u32),
                this.with(|__s| __s.total),
            )
        });
        field!(this, prob8).write(__rhs);
        if ((this.with(|__s| __s.total) as i32)
            == (kNormalizeThreshold_76.with(|rc| *rc.borrow()) as i32))
        {
            field!(this, count).write({ ((this.with(|__s| __s.count) as i32) >> 1) as u16 });
            field!(this, total)
                .write((((kNormalizeThreshold_76.with(|rc| *rc.borrow()) as i32) >> 1) as u8));
        }
    }
    pub fn get_proba(this: LvalueRef<Const<Self>>) -> u8 {
        let this = this.as_pointer();
        return this.with(|__s| __s.prob8);
    }
}
impl Destructible for brunsli_Prob {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for brunsli_Prob {
    fn default() -> Self {
        {
            brunsli_Prob {
                prob8: kInitProb_80.with(|rc| *rc.borrow()),
                total: kInitProbCount_81.with(|rc| *rc.borrow()),
                count: (((kInitProb_80.with(|rc| *rc.borrow()) as i32)
                    * (kInitProbCount_81.with(|rc| *rc.borrow()) as i32))
                    as u16),
            }
        }
    }
}
thread_local!(
    pub static kMaxAverageContext_82: Value<usize> = Rc::new(RefCell::new(8_usize));
);
thread_local!(
    pub static kNumAvrgContexts_83: Value<usize> = Rc::new(RefCell::new(
        (kMaxAverageContext_82.with(|rc| *rc.borrow())).wrapping_add(1_usize),
    ));
);
thread_local!(
    pub static kNumNonZeroBits_84: Value<usize> = Rc::new(RefCell::new(6_usize));
);
thread_local!(
    pub static kNumNonZeroTreeSize_85: Value<usize> = Rc::new(RefCell::new(
        ((((1_u32 << kNumNonZeroBits_84.with(|rc| *rc.borrow())) as u32)
            .wrapping_sub((1_u32 as u32))) as usize),
    ));
);
thread_local!(
    pub static kNumNonZeroQuant_86: Value<usize> = Rc::new(RefCell::new(2_usize));
);
thread_local!(
    pub static kNumNonZeroContextMax_87: Value<usize> = Rc::new(RefCell::new(
        (kNumNonZeroTreeSize_85.with(|rc| *rc.borrow()))
            .wrapping_div(kNumNonZeroQuant_86.with(|rc| *rc.borrow())),
    ));
);
thread_local!(
    pub static kNumNonZeroContextCount_88: Value<usize> = Rc::new(RefCell::new(
        (kNumNonZeroContextMax_87.with(|rc| *rc.borrow())).wrapping_add(1_usize),
    ));
);
thread_local!(
    pub static kNonzeroBuckets_89: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
        7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8,
        8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8,
    ])));
);
thread_local!(
    pub static kNumNonzeroBuckets_90: Value<u8> = Rc::new(RefCell::new(11_u8));
);
thread_local!(
    pub static kNumSchemes_91: Value<i32> = Rc::new(RefCell::new(7));
);
thread_local!(
    pub static kFreqContext_92: Value<Box<[Box<[u8]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([0_u8; 64]),
            Box::<[_]>::from([
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
                0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
                1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8,
            ]),
            Box::<[_]>::from([
                0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 2_u8,
                2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
                3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 1_u8, 1_u8, 1_u8,
            ]),
            Box::<[_]>::from([
                0_u8, 1_u8, 1_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8,
                4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 6_u8, 6_u8, 6_u8, 6_u8,
                6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8,
                7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
                7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 2_u8, 2_u8, 2_u8,
            ]),
            Box::<[_]>::from([
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 4_u8, 5_u8, 5_u8, 6_u8, 6_u8, 7_u8, 7_u8, 8_u8, 8_u8,
                8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8,
                11_u8, 11_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
                13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8, 15_u8,
                15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8,
                15_u8, 15_u8,
            ]),
            Box::<[_]>::from([
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
                13_u8, 14_u8, 15_u8, 16_u8, 16_u8, 17_u8, 17_u8, 18_u8, 18_u8, 19_u8, 19_u8, 20_u8,
                20_u8, 21_u8, 21_u8, 22_u8, 22_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8, 25_u8,
                25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8,
                28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8,
                31_u8, 31_u8, 31_u8,
            ]),
            Box::<[_]>::from([
                0_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8, 12_u8,
                13_u8, 14_u8, 15_u8, 16_u8, 17_u8, 18_u8, 19_u8, 20_u8, 21_u8, 22_u8, 23_u8, 24_u8,
                25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8, 33_u8, 34_u8, 35_u8, 36_u8,
                37_u8, 38_u8, 39_u8, 40_u8, 41_u8, 42_u8, 43_u8, 44_u8, 45_u8, 46_u8, 47_u8, 48_u8,
                49_u8, 50_u8, 51_u8, 52_u8, 53_u8, 54_u8, 55_u8, 56_u8, 57_u8, 58_u8, 59_u8, 60_u8,
                61_u8, 62_u8, 63_u8,
            ]),
        ])));
);
thread_local!(
    pub static kNumNonzeroContext_93: Value<Box<[Box<[u16]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([
                0_u16, 1_u16, 1_u16, 2_u16, 2_u16, 2_u16, 3_u16, 3_u16, 3_u16, 3_u16, 4_u16, 4_u16,
                4_u16, 4_u16, 4_u16, 4_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16, 5_u16,
                6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16, 6_u16,
                6_u16, 6_u16, 6_u16, 6_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16,
                7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16, 7_u16,
                7_u16, 7_u16, 7_u16, 7_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 2_u16, 2_u16, 4_u16, 4_u16, 4_u16, 6_u16, 6_u16, 6_u16, 6_u16, 8_u16, 8_u16,
                8_u16, 8_u16, 8_u16, 8_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16, 10_u16,
                10_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16,
                12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 12_u16, 14_u16, 14_u16, 14_u16,
                14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16,
                14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16, 14_u16,
                14_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 4_u16, 4_u16, 8_u16, 8_u16, 8_u16, 12_u16, 12_u16, 12_u16, 12_u16, 16_u16,
                16_u16, 16_u16, 16_u16, 16_u16, 16_u16, 20_u16, 20_u16, 20_u16, 20_u16, 20_u16,
                20_u16, 20_u16, 20_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16,
                24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 24_u16, 28_u16,
                28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16,
                28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16, 28_u16,
                28_u16, 28_u16, 28_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 8_u16, 8_u16, 16_u16, 16_u16, 16_u16, 24_u16, 24_u16, 24_u16, 24_u16,
                32_u16, 32_u16, 32_u16, 32_u16, 32_u16, 32_u16, 40_u16, 40_u16, 40_u16, 40_u16,
                40_u16, 40_u16, 40_u16, 40_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16,
                55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16, 55_u16,
                55_u16, 55_u16, 55_u16, 55_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 16_u16, 16_u16, 32_u16, 32_u16, 32_u16, 48_u16, 48_u16, 48_u16, 48_u16,
                64_u16, 64_u16, 64_u16, 64_u16, 64_u16, 64_u16, 80_u16, 80_u16, 80_u16, 80_u16,
                80_u16, 80_u16, 80_u16, 80_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16,
                95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16, 95_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
                109_u16, 109_u16, 109_u16, 109_u16, 109_u16, 109_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 32_u16, 32_u16, 64_u16, 64_u16, 64_u16, 96_u16, 96_u16, 96_u16, 96_u16,
                127_u16, 127_u16, 127_u16, 127_u16, 127_u16, 127_u16, 157_u16, 157_u16, 157_u16,
                157_u16, 157_u16, 157_u16, 157_u16, 157_u16, 185_u16, 185_u16, 185_u16, 185_u16,
                185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16, 185_u16,
                185_u16, 185_u16, 185_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
                211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
                211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16, 211_u16,
            ]),
            Box::<[_]>::from([
                0_u16, 64_u16, 64_u16, 127_u16, 127_u16, 127_u16, 188_u16, 188_u16, 188_u16,
                188_u16, 246_u16, 246_u16, 246_u16, 246_u16, 246_u16, 246_u16, 300_u16, 300_u16,
                300_u16, 300_u16, 300_u16, 300_u16, 300_u16, 300_u16, 348_u16, 348_u16, 348_u16,
                348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16, 348_u16,
                348_u16, 348_u16, 348_u16, 348_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16, 388_u16,
                388_u16,
            ]),
        ])));
);
thread_local!(
    pub static kNumNonzeroContextSkip_94: Value<Box<[u16]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            8_u16, 15_u16, 31_u16, 61_u16, 120_u16, 231_u16, 412_u16,
        ])));
);
thread_local!(
    pub static kContextAlgorithm_95: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 2_u8, 3_u8, 1_u8, 1_u8, 1_u8, 0_u8, 0_u8,
        0_u8, 2_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 2_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8,
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        2_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ])));
);
pub fn ZeroDensityContext_96(mut nonzeros_left: usize, mut k: usize, mut bits: usize) -> u16 {
    return (((({
        let __idx0 = (bits) as usize;
        let __idx1 = (nonzeros_left) as usize;
        kNumNonzeroContext_93.with(|rc| rc.borrow()[__idx0][__idx1])
    }) as i32)
        + (({
            let __idx0 = (bits) as usize;
            let __idx1 = (k) as usize;
            kFreqContext_92.with(|rc| rc.borrow()[__idx0][__idx1])
        }) as i32)) as u16);
}
pub fn WeightedAverageContextDC_97(mut vals: Ptr<i32>, mut x: i32) -> i32 {
    let mut sum: i32 = ((((1 + (elem!(vals, (x - 2)).read())) + (elem!(vals, (x - 1)).read()))
        + (elem!(vals, x).read()))
        + (elem!(vals, (x + 1)).read()));
    if ((sum >> kMaxAverageContext_82.with(|rc| *rc.borrow())) != 0) {
        return (kMaxAverageContext_82.with(|rc| *rc.borrow()) as i32);
    }
    return ({ Log2FloorNonZero_74((sum as u32)) });
}
pub fn WeightedAverageContext_98(mut vals: Ptr<i32>, mut prev_row_delta: i32) -> i32 {
    let mut sum: i32 = ((({
        ({ (4 + (elem!(vals, 0).read())) } + {
            (({ (elem!(vals, -kDCTBlockSize_3.with(|rc| *rc.borrow())).read()) } + {
                (elem!(vals, prev_row_delta).read())
            }) * 2)
        })
    } + {
        (elem!(vals, (-2_i32 * kDCTBlockSize_3.with(|rc| *rc.borrow()))).read())
    }) + (elem!(
        vals,
        (prev_row_delta - kDCTBlockSize_3.with(|rc| *rc.borrow()))
    )
    .read()))
        + (elem!(
            vals,
            (prev_row_delta + kDCTBlockSize_3.with(|rc| *rc.borrow()))
        )
        .read()));
    if ((sum >> ((kMaxAverageContext_82.with(|rc| *rc.borrow())).wrapping_add(2_usize))) != 0) {
        return (kMaxAverageContext_82.with(|rc| *rc.borrow()) as i32);
    }
    return (({ Log2FloorNonZero_74((sum as u32)) }) - 2);
}
thread_local!(
    pub static kACPredictPrecisionBits_99: Value<i32> = Rc::new(RefCell::new(13));
);
thread_local!(
    pub static kACPredictPrecision_100: Value<i32> = Rc::new(RefCell::new(
        (1 << kACPredictPrecisionBits_99.with(|rc| *rc.borrow())),
    ));
);
pub fn ACPredictContext_101(mut p: i64, mut avg_ctx: Ptr<usize>, mut sgn: Ptr<usize>) {
    let mut multiplier: i32 = 0_i32;
    if (p >= 0_i64) {
        multiplier = 1;
    } else {
        multiplier = -1_i32;
        p = -p;
    }
    let mut ctx: usize = 0_usize;
    if (p >= ((1_u32 << kMaxAverageContext_82.with(|rc| *rc.borrow())) as i64)) {
        ctx = kMaxAverageContext_82.with(|rc| *rc.borrow());
    } else {
        ctx = (({ Log2FloorNonZero_74(((2_u32).wrapping_mul((p as u32))).wrapping_add(1_u32)) })
            as usize);
    }
    avg_ctx.write(ctx);
    sgn.write(
        (kMaxAverageContext_82.with(|rc| *rc.borrow()))
            .wrapping_add((multiplier as usize).wrapping_mul(ctx)),
    );
}
pub fn ACPredictContextCol_102(
    mut prev: Ptr<i16>,
    mut cur: Ptr<i16>,
    mut mult: Ptr<i32>,
    mut avg_ctx: Ptr<usize>,
    mut sgn: Ptr<usize>,
) {
    let mut terms: [i16; 8] = [0_i16; 8];
    terms[(0) as usize] = 0_i16;
    terms[(1) as usize] =
        (({ ((elem!(cur, 1).read()) as i32) } + { ((elem!(prev, 1).read()) as i32) }) as i16);
    terms[(2) as usize] =
        (({ ((elem!(cur, 2).read()) as i32) } - { ((elem!(prev, 2).read()) as i32) }) as i16);
    terms[(3) as usize] =
        (({ ((elem!(cur, 3).read()) as i32) } + { ((elem!(prev, 3).read()) as i32) }) as i16);
    terms[(4) as usize] =
        (({ ((elem!(cur, 4).read()) as i32) } - { ((elem!(prev, 4).read()) as i32) }) as i16);
    terms[(5) as usize] =
        (({ ((elem!(cur, 5).read()) as i32) } + { ((elem!(prev, 5).read()) as i32) }) as i16);
    terms[(6) as usize] =
        (({ ((elem!(cur, 6).read()) as i32) } - { ((elem!(prev, 6).read()) as i32) }) as i16);
    terms[(7) as usize] =
        (({ ((elem!(cur, 7).read()) as i32) } + { ((elem!(prev, 7).read()) as i32) }) as i16);
    let mut delta: i64 =
        (((((((({ (terms[(0) as usize] as i64) } * { ((elem!(mult, 0).read()) as i64) })
            + ({ (terms[(1) as usize] as i64) } * { ((elem!(mult, 1).read()) as i64) }))
            + ({ (terms[(2) as usize] as i64) } * { ((elem!(mult, 2).read()) as i64) }))
            + ({ (terms[(3) as usize] as i64) } * { ((elem!(mult, 3).read()) as i64) }))
            + ({ (terms[(4) as usize] as i64) } * { ((elem!(mult, 4).read()) as i64) }))
            + ({ (terms[(5) as usize] as i64) } * { ((elem!(mult, 5).read()) as i64) }))
            + ({ (terms[(6) as usize] as i64) } * { ((elem!(mult, 6).read()) as i64) }))
            + ({ (terms[(7) as usize] as i64) } * { ((elem!(mult, 7).read()) as i64) }));
    ({
        ACPredictContext_101(
            ({ ((elem!(prev, 0).read()) as i64) } - {
                (delta / (kACPredictPrecision_100.with(|rc| *rc.borrow()) as i64))
            }),
            (avg_ctx).clone(),
            (sgn).clone(),
        )
    });
}
pub fn ACPredictContextRow_103(
    mut prev: Ptr<i16>,
    mut cur: Ptr<i16>,
    mut mult: Ptr<i32>,
    mut avg_ctx: Ptr<usize>,
    mut sgn: Ptr<usize>,
) {
    let mut terms: [i16; 8] = [0_i16; 8];
    terms[(0) as usize] = 0_i16;
    terms[(1) as usize] =
        (({ ((elem!(cur, 8).read()) as i32) } + { ((elem!(prev, 8).read()) as i32) }) as i16);
    terms[(2) as usize] =
        (({ ((elem!(cur, 16).read()) as i32) } - { ((elem!(prev, 16).read()) as i32) }) as i16);
    terms[(3) as usize] =
        (({ ((elem!(cur, 24).read()) as i32) } + { ((elem!(prev, 24).read()) as i32) }) as i16);
    terms[(4) as usize] =
        (({ ((elem!(cur, 32).read()) as i32) } - { ((elem!(prev, 32).read()) as i32) }) as i16);
    terms[(5) as usize] =
        (({ ((elem!(cur, 40).read()) as i32) } + { ((elem!(prev, 40).read()) as i32) }) as i16);
    terms[(6) as usize] =
        (({ ((elem!(cur, 48).read()) as i32) } - { ((elem!(prev, 48).read()) as i32) }) as i16);
    terms[(7) as usize] =
        (({ ((elem!(cur, 56).read()) as i32) } + { ((elem!(prev, 56).read()) as i32) }) as i16);
    let mut delta: i64 =
        (((((((({ (terms[(0) as usize] as i64) } * { ((elem!(mult, 0).read()) as i64) })
            + ({ (terms[(1) as usize] as i64) } * { ((elem!(mult, 1).read()) as i64) }))
            + ({ (terms[(2) as usize] as i64) } * { ((elem!(mult, 2).read()) as i64) }))
            + ({ (terms[(3) as usize] as i64) } * { ((elem!(mult, 3).read()) as i64) }))
            + ({ (terms[(4) as usize] as i64) } * { ((elem!(mult, 4).read()) as i64) }))
            + ({ (terms[(5) as usize] as i64) } * { ((elem!(mult, 5).read()) as i64) }))
            + ({ (terms[(6) as usize] as i64) } * { ((elem!(mult, 6).read()) as i64) }))
            + ({ (terms[(7) as usize] as i64) } * { ((elem!(mult, 7).read()) as i64) }));
    ({
        ACPredictContext_101(
            ({ ((elem!(prev, 0).read()) as i64) } - {
                (delta / (kACPredictPrecision_100.with(|rc| *rc.borrow()) as i64))
            }),
            (avg_ctx).clone(),
            (sgn).clone(),
        )
    });
}
pub fn NumNonzerosContext_104(mut prev: Ptr<u8>, mut x: i32, mut y: i32) -> u8 {
    let mut prediction: usize = 0_usize;
    if (y == 0) {
        if (x == 0) {
            prediction = 0_usize;
        } else {
            prediction = ((elem!(prev, (x - 1)).read()) as usize);
        }
    } else if (x == 0) {
        prediction = ((elem!(prev, x).read()) as usize);
    } else {
        prediction = ((((((elem!(prev, (x - 1)).read()) as i32)
            + ((elem!(prev, x).read()) as i32))
            + 1)
            / 2) as usize);
    }
    if !(prediction <= kNumNonZeroTreeSize_85.with(|rc| *rc.borrow())) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"context.cc"),
                305,
                Ptr::<i8>::from_string_literal(b"NumNonzerosContext"),
            )
        });
        'loop_: while true {}
    };
    return (((prediction).wrapping_div(kNumNonZeroQuant_86.with(|rc| *rc.borrow()))) as u8);
}
thread_local!(
    pub static kNumIsEmptyBlockContexts_105: Value<i32> = Rc::new(RefCell::new(3));
);
pub fn IsEmptyBlockContext_106(mut prev: Ptr<i32>, mut x: i32) -> i32 {
    return ((elem!(prev, (x - 1)).read()) + (elem!(prev, x).read()));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(152)]
pub struct brunsli_ComponentStateDC {
    #[offset(0)]
    pub width: i32,
    #[offset(4)]
    #[byte_size(4)]
    pub is_zero_prob: brunsli_Prob,
    #[offset(8)]
    #[byte_size(24)]
    pub is_empty_block_prob: CxxVector<brunsli_Prob>,
    #[offset(32)]
    #[byte_size(24)]
    pub sign_prob: CxxVector<brunsli_Prob>,
    #[offset(56)]
    #[byte_size(24)]
    pub first_extra_bit_prob: CxxVector<brunsli_Prob>,
    #[offset(80)]
    #[byte_size(24)]
    pub prev_is_nonempty: CxxVector<i32>,
    #[offset(104)]
    #[byte_size(24)]
    pub prev_abs_coeff: CxxVector<i32>,
    #[offset(128)]
    #[byte_size(24)]
    pub prev_sign: CxxVector<i32>,
}
impl brunsli_ComponentStateDC {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, width).write(0);
        field!(this, is_zero_prob).write(<brunsli_Prob>::default());
        Constructor::construct(
            (field_ptr!(this, is_empty_block_prob)),
            ((kNumIsEmptyBlockContexts_105.with(|rc| *rc.borrow()) as usize),),
        );
        Constructor::construct((field_ptr!(this, sign_prob)), ((9_usize),));
        Constructor::construct((field_ptr!(this, first_extra_bit_prob)), ((10_usize),));
        Constructor::construct((field_ptr!(this, prev_is_nonempty)), ());
        Constructor::construct((field_ptr!(this, prev_abs_coeff)), ());
        Constructor::construct((field_ptr!(this, prev_sign)), ());
        ({ brunsli_ComponentStateDC::InitAll(LvalueRef::bind(this.clone())) });
    }
    pub fn SetWidth(this: LvalueRef<Self>, mut w: i32) {
        let this = this.as_pointer();
        field!(this, width).write(w);
        CxxVector::resize_value(
            (field_ptr!(this, prev_is_nonempty)).bind_lvalue(),
            ((w + 1) as usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const(),
        );
        CxxVector::resize(
            (field_ptr!(this, prev_abs_coeff)).bind_lvalue(),
            ((w + 3) as usize),
        );
        CxxVector::resize(
            (field_ptr!(this, prev_sign)).bind_lvalue(),
            ((w + 1) as usize),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_ComponentStateDC>) {
        let _a0 = _a0.as_pointer();
        field!(this, width).write({ (*_a0.upgrade().deref()).width });
        field!(this, is_zero_prob).write({ (*_a0.upgrade().deref()).is_zero_prob.clone() });
        Constructor::construct(
            (field_ptr!(this, is_empty_block_prob)),
            ((field_ptr!(_a0, is_empty_block_prob)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, sign_prob)),
            ((field_ptr!(_a0, sign_prob)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, first_extra_bit_prob)),
            ((field_ptr!(_a0, first_extra_bit_prob)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_is_nonempty)),
            ((field_ptr!(_a0, prev_is_nonempty)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_abs_coeff)),
            ((field_ptr!(_a0, prev_abs_coeff)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_sign)),
            ((field_ptr!(_a0, prev_sign)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(9008)]
pub struct brunsli_ComponentState {
    #[offset(0)]
    pub width: i32,
    #[offset(4)]
    pub context_offset: i32,
    #[offset(8)]
    #[byte_size(256)]
    #[array_len(64)]
    pub order: Box<[u32]>,
    #[offset(264)]
    #[byte_size(256)]
    #[array_len(64)]
    pub mult_row: Box<[i32]>,
    #[offset(520)]
    #[byte_size(256)]
    #[array_len(64)]
    pub mult_col: Box<[i32]>,
    #[offset(776)]
    #[byte_size(24)]
    pub is_zero_prob: CxxVector<brunsli_Prob>,
    #[offset(800)]
    #[byte_size(24)]
    pub sign_prob: CxxVector<brunsli_Prob>,
    #[offset(824)]
    #[byte_size(8064)]
    #[array_len(2016)]
    pub num_nonzero_prob: Box<[brunsli_Prob]>,
    #[offset(8888)]
    #[byte_size(24)]
    pub first_extra_bit_prob: CxxVector<brunsli_Prob>,
    #[offset(8912)]
    #[byte_size(24)]
    pub prev_is_nonempty: CxxVector<i32>,
    #[offset(8936)]
    #[byte_size(24)]
    pub prev_num_nonzeros: CxxVector<u8>,
    #[offset(8960)]
    #[byte_size(24)]
    pub prev_abs_coeff: CxxVector<i32>,
    #[offset(8984)]
    #[byte_size(24)]
    pub prev_sign: CxxVector<i32>,
}
impl brunsli_ComponentState {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, width).write(0);
        field!(this, context_offset).write(0_i32);
        field!(this, order).write((0..64).map(|_| 0_u32).collect::<Box<[u32]>>());
        field!(this, mult_row).write((0..64).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, mult_col).write((0..64).map(|_| 0_i32).collect::<Box<[i32]>>());
        Constructor::construct(
            (field_ptr!(this, is_zero_prob)),
            ((((kNumNonzeroBuckets_90.with(|rc| *rc.borrow()) as i32)
                * kDCTBlockSize_3.with(|rc| *rc.borrow())) as usize),),
        );
        Constructor::construct((field_ptr!(this, sign_prob)), ((( ( ( ( ( ( 2_usize ) . wrapping_mul ( kMaxAverageContext_82 .with(|rc| *rc.borrow()) ) as usize ) ) . wrapping_add ( 1_usize ) ) as usize ) ) . wrapping_mul ( ( kDCTBlockSize_3 .with(|rc| *rc.borrow()) as usize ) ) ),)) ;
        field!(this, num_nonzero_prob).write(
            (0..2016)
                .map(|_| <brunsli_Prob>::default())
                .collect::<Box<[brunsli_Prob]>>(),
        );
        Constructor::construct(
            (field_ptr!(this, first_extra_bit_prob)),
            (((10 * kDCTBlockSize_3.with(|rc| *rc.borrow())) as usize),),
        );
        Constructor::construct((field_ptr!(this, prev_is_nonempty)), ());
        Constructor::construct((field_ptr!(this, prev_num_nonzeros)), ());
        Constructor::construct((field_ptr!(this, prev_abs_coeff)), ());
        Constructor::construct((field_ptr!(this, prev_sign)), ());
        ({ brunsli_ComponentState::InitAll(LvalueRef::bind(this.clone())) });
    }
    pub fn SetWidth(this: LvalueRef<Self>, mut w: i32) {
        let this = this.as_pointer();
        field!(this, width).write(w);
        CxxVector::resize_value(
            (field_ptr!(this, prev_is_nonempty)).bind_lvalue(),
            ((w + 1) as usize),
            ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const(),
        );
        CxxVector::resize(
            (field_ptr!(this, prev_num_nonzeros)).bind_lvalue(),
            (w as usize),
        );
        CxxVector::resize(
            (field_ptr!(this, prev_abs_coeff)).bind_lvalue(),
            (((kDCTBlockSize_3.with(|rc| *rc.borrow()) * 2) * (w + 3)) as usize),
        );
        CxxVector::resize(
            (field_ptr!(this, prev_sign)).bind_lvalue(),
            ((kDCTBlockSize_3.with(|rc| *rc.borrow()) * (w + 1)) as usize),
        );
    }
    pub fn SizeInBytes(mut w: i32) -> usize {
        return (((((4 + ((10 + (3 * w)) * kDCTBlockSize_3.with(|rc| *rc.borrow()))) + (2 * w))
            as usize)
            .wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64)
            .wrapping_add(
                ((((((((kNumNonzeroBuckets_90.with(|rc| *rc.borrow()) as usize).wrapping_add(
                    ((2_usize).wrapping_mul(kMaxAverageContext_82.with(|rc| *rc.borrow()))
                        as usize),
                ) as usize)
                    .wrapping_add(11_usize)) as usize)
                    .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize))
                    as usize)
                    .wrapping_add(
                        ((kNumNonZeroContextCount_88.with(|rc| *rc.borrow()))
                            .wrapping_mul(kNumNonZeroTreeSize_85.with(|rc| *rc.borrow()))
                            as usize),
                    )) as u64)
                    .wrapping_mul((4usize as u64)) as u64),
            ) as usize);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_ComponentState>) {
        let _a0 = _a0.as_pointer();
        field!(this, width).write({ (*_a0.upgrade().deref()).width });
        field!(this, context_offset).write({ (*_a0.upgrade().deref()).context_offset });
        field!(this, order).write(Box::<[_]>::from(std::array::from_fn::<_, 64, _>(
            |__i: usize| (*_a0.upgrade().deref()).order[(__i) as usize],
        )));
        field!(this, mult_row).write(Box::<[_]>::from(std::array::from_fn::<_, 64, _>(
            |__i: usize| (*_a0.upgrade().deref()).mult_row[(__i) as usize],
        )));
        field!(this, mult_col).write(Box::<[_]>::from(std::array::from_fn::<_, 64, _>(
            |__i: usize| (*_a0.upgrade().deref()).mult_col[(__i) as usize],
        )));
        Constructor::construct(
            (field_ptr!(this, is_zero_prob)),
            ((field_ptr!(_a0, is_zero_prob)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, sign_prob)),
            ((field_ptr!(_a0, sign_prob)).bind_rvalue(),),
        );
        field!(this, num_nonzero_prob).write(Box::<[_]>::from(std::array::from_fn::<_, 2016, _>(
            |__i: usize| ((*_a0.upgrade().deref()).num_nonzero_prob[(__i) as usize]).clone(),
        )));
        Constructor::construct(
            (field_ptr!(this, first_extra_bit_prob)),
            ((field_ptr!(_a0, first_extra_bit_prob)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_is_nonempty)),
            ((field_ptr!(_a0, prev_is_nonempty)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_num_nonzeros)),
            ((field_ptr!(_a0, prev_num_nonzeros)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_abs_coeff)),
            ((field_ptr!(_a0, prev_abs_coeff)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, prev_sign)),
            ((field_ptr!(_a0, prev_sign)).bind_rvalue(),),
        );
    }
}
thread_local!(
    pub static kSqrt2_107: Value<f64> = Rc::new(RefCell::new(1.414213562_f64));
);
thread_local!(
    pub static kSqrt2FixedPoint_108: Value<i32> = Rc::new(RefCell::new(
        ((kSqrt2_107.with(|rc| *rc.borrow())
            * (kACPredictPrecision_100.with(|rc| *rc.borrow()) as f64)) as i32),
    ));
);
pub fn ComputeACPredictMultipliers_109(
    mut quant: Ptr<i32>,
    mut mult_row: Ptr<i32>,
    mut mult_col: Ptr<i32>,
) {
    {
        let mut y: usize = 0_usize;
        'loop_: while (y < 8_usize) {
            'for_body: {
                {
                    let mut x: usize = 0_usize;
                    'loop_: while (x < 8_usize) {
                        'for_body: {
                            elem!(mult_row, (x).wrapping_add((8_usize).wrapping_mul(y))).write(
                                ({
                                    ({
                                        (elem!(quant, (x).wrapping_add((8_usize).wrapping_mul(y)))
                                            .read())
                                    } * { kSqrt2FixedPoint_108.with(|rc| *rc.borrow()) })
                                } / { (elem!(quant, (y).wrapping_mul(8_usize)).read()) }),
                            );
                            elem!(mult_col, ((x).wrapping_mul(8_usize)).wrapping_add(y)).write(
                                ({
                                    ({
                                        (elem!(quant, (x).wrapping_add((8_usize).wrapping_mul(y)))
                                            .read())
                                    } * { kSqrt2FixedPoint_108.with(|rc| *rc.borrow()) })
                                } / { (elem!(quant, x).read()) }),
                            );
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
    fn InitAll(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ brunsli_Prob::Init(LvalueRef::bind(field_ptr!(this, is_zero_prob)), 135_u8) });
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size((field_ptr!(this, sign_prob)).bind_lvalue_const())) {
                'for_body: {
                    ({
                        brunsli_Prob::Init(
                            LvalueRef::bind(CxxVector::element(
                                (field_ptr!(this, sign_prob)).bind_lvalue(),
                                (i),
                            )),
                            128_u8,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size(
                (field_ptr!(this, is_empty_block_prob)).bind_lvalue_const(),
            )) {
                'for_body: {
                    ({
                        brunsli_Prob::Init(
                            LvalueRef::bind(CxxVector::element(
                                (field_ptr!(this, is_empty_block_prob)).bind_lvalue(),
                                (i),
                            )),
                            74_u8,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size(
                (field_ptr!(this, first_extra_bit_prob)).bind_lvalue_const(),
            )) {
                'for_body: {
                    ({
                        brunsli_Prob::Init(
                            LvalueRef::bind(CxxVector::element(
                                (field_ptr!(this, first_extra_bit_prob)).bind_lvalue(),
                                (i),
                            )),
                            150_u8,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
}
thread_local!(
    pub static kInitProb_110: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        228_u8, 216_u8, 216_u8, 195_u8, 192_u8, 189_u8, 182_u8, 184_u8, 179_u8, 176_u8, 171_u8,
        168_u8, 166_u8, 159_u8, 156_u8, 151_u8, 151_u8, 150_u8, 150_u8, 146_u8, 144_u8, 138_u8,
        138_u8, 137_u8, 135_u8, 131_u8, 127_u8, 126_u8, 124_u8, 123_u8, 124_u8, 123_u8, 122_u8,
        121_u8, 118_u8, 117_u8, 114_u8, 115_u8, 116_u8, 116_u8, 115_u8, 115_u8, 114_u8, 111_u8,
        111_u8, 111_u8, 112_u8, 111_u8, 110_u8, 110_u8, 110_u8, 111_u8, 111_u8, 114_u8, 110_u8,
        111_u8, 112_u8, 113_u8, 116_u8, 120_u8, 126_u8, 131_u8, 147_u8, 160_u8,
    ])));
);
thread_local!(
    pub static kInitProbNonzero_111: Value<Box<[Box<[u8]>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            Box::<[_]>::from([
                251_u8, 252_u8, 117_u8, 249_u8, 161_u8, 136_u8, 83_u8, 238_u8, 184_u8, 126_u8,
                137_u8, 129_u8, 140_u8, 119_u8, 70_u8, 213_u8, 160_u8, 175_u8, 174_u8, 130_u8,
                166_u8, 134_u8, 122_u8, 125_u8, 131_u8, 144_u8, 136_u8, 133_u8, 139_u8, 123_u8,
                79_u8, 216_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                254_u8, 252_u8, 174_u8, 232_u8, 189_u8, 155_u8, 122_u8, 177_u8, 204_u8, 173_u8,
                146_u8, 149_u8, 141_u8, 133_u8, 103_u8, 109_u8, 167_u8, 187_u8, 168_u8, 142_u8,
                154_u8, 147_u8, 125_u8, 139_u8, 144_u8, 138_u8, 138_u8, 153_u8, 141_u8, 133_u8,
                90_u8, 121_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                251_u8, 240_u8, 197_u8, 176_u8, 184_u8, 177_u8, 114_u8, 89_u8, 194_u8, 165_u8,
                153_u8, 161_u8, 158_u8, 136_u8, 92_u8, 95_u8, 123_u8, 171_u8, 160_u8, 140_u8,
                148_u8, 136_u8, 129_u8, 139_u8, 145_u8, 136_u8, 143_u8, 134_u8, 138_u8, 124_u8,
                92_u8, 154_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                247_u8, 220_u8, 201_u8, 110_u8, 194_u8, 176_u8, 147_u8, 59_u8, 175_u8, 171_u8,
                156_u8, 157_u8, 152_u8, 146_u8, 115_u8, 114_u8, 88_u8, 151_u8, 164_u8, 141_u8,
                153_u8, 135_u8, 141_u8, 131_u8, 146_u8, 139_u8, 140_u8, 145_u8, 138_u8, 137_u8,
                112_u8, 184_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                238_u8, 179_u8, 203_u8, 63_u8, 194_u8, 173_u8, 149_u8, 71_u8, 139_u8, 169_u8,
                154_u8, 159_u8, 150_u8, 146_u8, 117_u8, 143_u8, 78_u8, 122_u8, 152_u8, 137_u8,
                149_u8, 138_u8, 138_u8, 133_u8, 134_u8, 142_u8, 142_u8, 142_u8, 148_u8, 128_u8,
                118_u8, 199_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                227_u8, 127_u8, 200_u8, 44_u8, 192_u8, 170_u8, 148_u8, 100_u8, 102_u8, 161_u8,
                156_u8, 153_u8, 148_u8, 149_u8, 124_u8, 160_u8, 88_u8, 101_u8, 134_u8, 132_u8,
                149_u8, 145_u8, 134_u8, 134_u8, 136_u8, 141_u8, 138_u8, 142_u8, 144_u8, 137_u8,
                116_u8, 208_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                214_u8, 86_u8, 195_u8, 44_u8, 187_u8, 163_u8, 148_u8, 126_u8, 81_u8, 147_u8,
                156_u8, 152_u8, 150_u8, 144_u8, 121_u8, 172_u8, 96_u8, 95_u8, 117_u8, 122_u8,
                145_u8, 152_u8, 136_u8, 133_u8, 135_u8, 135_u8, 131_u8, 142_u8, 141_u8, 135_u8,
                114_u8, 217_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                198_u8, 56_u8, 191_u8, 54_u8, 171_u8, 162_u8, 147_u8, 144_u8, 74_u8, 128_u8,
                152_u8, 149_u8, 150_u8, 142_u8, 119_u8, 177_u8, 101_u8, 100_u8, 106_u8, 111_u8,
                135_u8, 154_u8, 136_u8, 137_u8, 136_u8, 132_u8, 133_u8, 142_u8, 144_u8, 130_u8,
                117_u8, 222_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                176_u8, 40_u8, 189_u8, 73_u8, 147_u8, 159_u8, 148_u8, 152_u8, 79_u8, 106_u8,
                147_u8, 149_u8, 151_u8, 139_u8, 123_u8, 188_u8, 108_u8, 110_u8, 106_u8, 97_u8,
                125_u8, 151_u8, 137_u8, 138_u8, 135_u8, 135_u8, 134_u8, 136_u8, 140_u8, 131_u8,
                116_u8, 221_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                148_u8, 33_u8, 185_u8, 88_u8, 117_u8, 158_u8, 145_u8, 163_u8, 95_u8, 91_u8, 137_u8,
                146_u8, 150_u8, 140_u8, 120_u8, 197_u8, 115_u8, 116_u8, 114_u8, 92_u8, 114_u8,
                144_u8, 130_u8, 133_u8, 132_u8, 133_u8, 129_u8, 140_u8, 138_u8, 130_u8, 111_u8,
                224_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                117_u8, 31_u8, 180_u8, 104_u8, 93_u8, 150_u8, 143_u8, 166_u8, 99_u8, 85_u8, 124_u8,
                139_u8, 148_u8, 142_u8, 118_u8, 201_u8, 105_u8, 120_u8, 120_u8, 90_u8, 107_u8,
                135_u8, 127_u8, 130_u8, 131_u8, 131_u8, 132_u8, 140_u8, 142_u8, 133_u8, 114_u8,
                229_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                87_u8, 35_u8, 170_u8, 110_u8, 78_u8, 141_u8, 144_u8, 176_u8, 106_u8, 90_u8, 112_u8,
                132_u8, 143_u8, 138_u8, 119_u8, 204_u8, 111_u8, 121_u8, 125_u8, 90_u8, 105_u8,
                131_u8, 124_u8, 122_u8, 129_u8, 128_u8, 129_u8, 137_u8, 138_u8, 133_u8, 114_u8,
                227_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                63_u8, 42_u8, 159_u8, 123_u8, 73_u8, 127_u8, 142_u8, 191_u8, 105_u8, 91_u8, 105_u8,
                123_u8, 139_u8, 137_u8, 120_u8, 209_u8, 117_u8, 110_u8, 122_u8, 98_u8, 110_u8,
                125_u8, 115_u8, 123_u8, 122_u8, 126_u8, 128_u8, 134_u8, 141_u8, 129_u8, 113_u8,
                229_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                45_u8, 53_u8, 146_u8, 135_u8, 71_u8, 114_u8, 138_u8, 193_u8, 100_u8, 98_u8, 98_u8,
                113_u8, 133_u8, 135_u8, 118_u8, 222_u8, 113_u8, 111_u8, 139_u8, 103_u8, 107_u8,
                126_u8, 111_u8, 119_u8, 121_u8, 122_u8, 127_u8, 135_u8, 141_u8, 128_u8, 114_u8,
                242_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                33_u8, 60_u8, 132_u8, 138_u8, 75_u8, 100_u8, 134_u8, 203_u8, 112_u8, 99_u8, 98_u8,
                105_u8, 126_u8, 131_u8, 115_u8, 229_u8, 107_u8, 93_u8, 121_u8, 106_u8, 108_u8,
                122_u8, 106_u8, 109_u8, 114_u8, 116_u8, 127_u8, 133_u8, 143_u8, 128_u8, 110_u8,
                242_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                24_u8, 70_u8, 118_u8, 134_u8, 76_u8, 87_u8, 130_u8, 201_u8, 110_u8, 96_u8, 99_u8,
                97_u8, 119_u8, 130_u8, 111_u8, 229_u8, 97_u8, 104_u8, 125_u8, 102_u8, 112_u8,
                125_u8, 101_u8, 109_u8, 113_u8, 114_u8, 125_u8, 129_u8, 142_u8, 127_u8, 112_u8,
                241_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                17_u8, 65_u8, 100_u8, 121_u8, 80_u8, 75_u8, 124_u8, 174_u8, 117_u8, 100_u8, 94_u8,
                93_u8, 114_u8, 128_u8, 110_u8, 216_u8, 103_u8, 94_u8, 113_u8, 122_u8, 118_u8,
                126_u8, 113_u8, 108_u8, 105_u8, 108_u8, 122_u8, 128_u8, 141_u8, 125_u8, 113_u8,
                238_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                12_u8, 70_u8, 82_u8, 132_u8, 78_u8, 65_u8, 118_u8, 155_u8, 136_u8, 103_u8, 97_u8,
                89_u8, 106_u8, 124_u8, 111_u8, 215_u8, 115_u8, 123_u8, 129_u8, 99_u8, 104_u8,
                127_u8, 110_u8, 108_u8, 101_u8, 109_u8, 118_u8, 126_u8, 136_u8, 123_u8, 110_u8,
                233_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                8_u8, 66_u8, 61_u8, 117_u8, 91_u8, 59_u8, 108_u8, 195_u8, 101_u8, 112_u8, 99_u8,
                99_u8, 99_u8, 116_u8, 106_u8, 230_u8, 127_u8, 99_u8, 144_u8, 101_u8, 118_u8,
                137_u8, 117_u8, 111_u8, 106_u8, 104_u8, 116_u8, 121_u8, 134_u8, 122_u8, 110_u8,
                223_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                6_u8, 78_u8, 42_u8, 146_u8, 101_u8, 54_u8, 94_u8, 201_u8, 116_u8, 102_u8, 110_u8,
                94_u8, 92_u8, 108_u8, 103_u8, 214_u8, 108_u8, 111_u8, 127_u8, 102_u8, 121_u8,
                132_u8, 120_u8, 121_u8, 95_u8, 98_u8, 110_u8, 121_u8, 129_u8, 117_u8, 107_u8,
                235_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                5_u8, 93_u8, 29_u8, 145_u8, 102_u8, 52_u8, 77_u8, 216_u8, 108_u8, 115_u8, 108_u8,
                102_u8, 89_u8, 97_u8, 94_u8, 229_u8, 89_u8, 103_u8, 139_u8, 120_u8, 103_u8, 151_u8,
                102_u8, 100_u8, 97_u8, 96_u8, 99_u8, 111_u8, 125_u8, 116_u8, 104_u8, 242_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ]),
            Box::<[_]>::from([
                4_u8, 105_u8, 21_u8, 145_u8, 100_u8, 54_u8, 64_u8, 217_u8, 100_u8, 122_u8, 128_u8,
                87_u8, 88_u8, 91_u8, 87_u8, 230_u8, 112_u8, 80_u8, 148_u8, 95_u8, 146_u8, 123_u8,
                96_u8, 140_u8, 90_u8, 91_u8, 98_u8, 106_u8, 122_u8, 111_u8, 100_u8, 249_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                4_u8, 130_u8, 14_u8, 142_u8, 104_u8, 56_u8, 51_u8, 208_u8, 116_u8, 135_u8, 100_u8,
                89_u8, 82_u8, 84_u8, 75_u8, 239_u8, 85_u8, 85_u8, 122_u8, 125_u8, 94_u8, 144_u8,
                151_u8, 136_u8, 92_u8, 97_u8, 104_u8, 109_u8, 113_u8, 110_u8, 91_u8, 246_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ]),
            Box::<[_]>::from([
                3_u8, 126_u8, 9_u8, 172_u8, 105_u8, 57_u8, 39_u8, 219_u8, 95_u8, 120_u8, 118_u8,
                96_u8, 93_u8, 75_u8, 66_u8, 241_u8, 102_u8, 134_u8, 96_u8, 156_u8, 146_u8, 162_u8,
                130_u8, 112_u8, 82_u8, 89_u8, 97_u8, 101_u8, 116_u8, 103_u8, 82_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                3_u8, 149_u8, 7_u8, 182_u8, 122_u8, 54_u8, 29_u8, 224_u8, 103_u8, 100_u8, 113_u8,
                96_u8, 90_u8, 74_u8, 55_u8, 250_u8, 127_u8, 94_u8, 118_u8, 93_u8, 135_u8, 160_u8,
                113_u8, 130_u8, 95_u8, 117_u8, 106_u8, 96_u8, 111_u8, 97_u8, 77_u8, 242_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                3_u8, 150_u8, 4_u8, 170_u8, 138_u8, 59_u8, 20_u8, 229_u8, 91_u8, 150_u8, 107_u8,
                98_u8, 92_u8, 68_u8, 48_u8, 245_u8, 113_u8, 64_u8, 114_u8, 111_u8, 134_u8, 127_u8,
                102_u8, 104_u8, 85_u8, 118_u8, 103_u8, 107_u8, 102_u8, 91_u8, 72_u8, 245_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ]),
            Box::<[_]>::from([
                3_u8, 171_u8, 3_u8, 165_u8, 137_u8, 62_u8, 14_u8, 211_u8, 96_u8, 127_u8, 132_u8,
                121_u8, 95_u8, 62_u8, 37_u8, 248_u8, 102_u8, 57_u8, 144_u8, 85_u8, 127_u8, 191_u8,
                102_u8, 97_u8, 127_u8, 104_u8, 91_u8, 102_u8, 107_u8, 81_u8, 64_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                2_u8, 166_u8, 2_u8, 196_u8, 122_u8, 65_u8, 10_u8, 243_u8, 102_u8, 93_u8, 117_u8,
                92_u8, 96_u8, 63_u8, 29_u8, 251_u8, 169_u8, 159_u8, 149_u8, 96_u8, 91_u8, 139_u8,
                157_u8, 40_u8, 100_u8, 89_u8, 120_u8, 92_u8, 109_u8, 79_u8, 58_u8, 247_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                2_u8, 176_u8, 2_u8, 189_u8, 118_u8, 48_u8, 7_u8, 219_u8, 68_u8, 43_u8, 109_u8,
                96_u8, 129_u8, 75_u8, 19_u8, 254_u8, 2_u8, 3_u8, 185_u8, 6_u8, 102_u8, 127_u8,
                127_u8, 127_u8, 1_u8, 131_u8, 83_u8, 99_u8, 107_u8, 80_u8, 45_u8, 254_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                1_u8, 205_u8, 2_u8, 208_u8, 64_u8, 89_u8, 4_u8, 223_u8, 29_u8, 169_u8, 29_u8,
                123_u8, 118_u8, 76_u8, 11_u8, 240_u8, 202_u8, 243_u8, 65_u8, 6_u8, 12_u8, 243_u8,
                96_u8, 55_u8, 102_u8, 102_u8, 114_u8, 102_u8, 107_u8, 74_u8, 31_u8, 247_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
            Box::<[_]>::from([
                1_u8, 216_u8, 1_u8, 214_u8, 127_u8, 94_u8, 2_u8, 234_u8, 145_u8, 3_u8, 127_u8,
                106_u8, 155_u8, 80_u8, 4_u8, 247_u8, 4_u8, 65_u8, 86_u8, 127_u8, 127_u8, 127_u8,
                127_u8, 102_u8, 127_u8, 143_u8, 143_u8, 108_u8, 113_u8, 80_u8, 16_u8, 216_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8,
            ]),
            Box::<[_]>::from([
                2_u8, 199_u8, 1_u8, 222_u8, 93_u8, 94_u8, 1_u8, 232_u8, 2_u8, 65_u8, 74_u8, 139_u8,
                201_u8, 48_u8, 2_u8, 254_u8, 169_u8, 127_u8, 52_u8, 243_u8, 251_u8, 249_u8, 102_u8,
                86_u8, 202_u8, 153_u8, 65_u8, 65_u8, 146_u8, 69_u8, 8_u8, 238_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
                128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8, 128_u8,
            ]),
        ])));
);
impl brunsli_ComponentState {
    fn InitAll(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < (kNumNonzeroBuckets_90.with(|rc| *rc.borrow()) as i32)) {
                'for_body: {
                    {
                        let mut k: i32 = 0;
                        'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                            'for_body: {
                                let mut v: i32 = ((({
                                    let __idx0 = (k) as usize;
                                    kInitProb_110.with(|rc| rc.borrow()[__idx0])
                                }) as i32)
                                    + (9 * (i - 7)));
                                if !(v <= 255) {
                                    ({
                                        BrunsliDumpAndAbort_79(
                                            Ptr::<i8>::from_string_literal(b"context.cc"),
                                            227,
                                            Ptr::<i8>::from_string_literal(b"InitAll"),
                                        )
                                    });
                                    'loop_: while true {}
                                };
                                ({
                                    brunsli_Prob::Init(
                                        LvalueRef::bind(CxxVector::element(
                                            (field_ptr!(this, is_zero_prob)).bind_lvalue(),
                                            (((i * kDCTBlockSize_3.with(|rc| *rc.borrow())) + k)
                                                as usize),
                                        )),
                                        (v as u8),
                                    )
                                });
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
            'loop_: while (i < CxxVector::size((field_ptr!(this, sign_prob)).bind_lvalue_const())) {
                'for_body: {
                    if (i
                        < (kMaxAverageContext_82.with(|rc| *rc.borrow()))
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)))
                    {
                        ({
                            brunsli_Prob::Init(
                                LvalueRef::bind(CxxVector::element(
                                    (field_ptr!(this, sign_prob)).bind_lvalue(),
                                    (i),
                                )),
                                108_u8,
                            )
                        });
                    } else if (i
                        < (((kMaxAverageContext_82.with(|rc| *rc.borrow())).wrapping_add(1_usize))
                            as usize)
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)))
                    {
                        ({
                            brunsli_Prob::Init(
                                LvalueRef::bind(CxxVector::element(
                                    (field_ptr!(this, sign_prob)).bind_lvalue(),
                                    (i),
                                )),
                                128_u8,
                            )
                        });
                    } else {
                        ({
                            brunsli_Prob::Init(
                                LvalueRef::bind(CxxVector::element(
                                    (field_ptr!(this, sign_prob)).bind_lvalue(),
                                    (i),
                                )),
                                148_u8,
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size(
                (field_ptr!(this, first_extra_bit_prob)).bind_lvalue_const(),
            )) {
                'for_body: {
                    ({
                        brunsli_Prob::Init(
                            LvalueRef::bind(CxxVector::element(
                                (field_ptr!(this, first_extra_bit_prob)).bind_lvalue(),
                                (i),
                            )),
                            158_u8,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < kNumNonZeroContextCount_88.with(|rc| *rc.borrow())) {
                'for_body: {
                    let mut non_zero_probs: Ptr<brunsli_Prob> =
                        array_field_ptr!(this, num_nonzero_prob).offset(
                            ((i).wrapping_mul(kNumNonZeroTreeSize_85.with(|rc| *rc.borrow())))
                                as isize,
                        );
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while (j < kNumNonZeroTreeSize_85.with(|rc| *rc.borrow())) {
                            'for_body: {
                                ({
                                    brunsli_Prob::Init(
                                        LvalueRef::bind(non_zero_probs.offset((j) as isize)),
                                        ({
                                            let __idx0 = (i) as usize;
                                            let __idx1 = (j) as usize;
                                            kInitProbNonzero_111
                                                .with(|rc| rc.borrow()[__idx0][__idx1])
                                        }),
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
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_Prob {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_Prob {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct brunsli_PermutationCoder {
    #[offset(0)]
    #[byte_size(24)]
    values_: CxxVector<u8>,
}
impl brunsli_PermutationCoder {
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, values_)), ());
    }
    pub fn Init(this: LvalueRef<Self>, values: ParameterObject<CxxVector<u8>>) {
        let values = values.as_pointer();
        let this = this.as_pointer();
        MoveAssignable::move_assign(
            (field_ptr!(this, values_)).bind_lvalue(),
            ((values).clone()).bind_rvalue(),
        )
        .as_pointer();
    }
    pub fn Clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_0: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Swappable::swap(
                (temporary!(__tmp_0, Constructor::construct((__tmp_0.as_pointer()), ())))
                    .bind_lvalue(),
                (field_ptr!(this, values_)).bind_lvalue(),
            )
        };
    }
    pub fn num_bits(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        let mut num_values: u32 =
            ((CxxVector::size((field_ptr!(this, values_)).bind_lvalue_const())) as u32);
        if !(num_values > 0_u32) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"lehmer_code.cc"),
                    51,
                    Ptr::<i8>::from_string_literal(b"num_bits"),
                )
            });
            'loop_: while true {}
        };
        if (num_values <= 1_u32) {
            return 0;
        }
        return (({ Log2FloorNonZero_74((num_values).wrapping_sub(1_u32)) }) + 1);
    }
    pub fn Remove(this: LvalueRef<Self>, mut code: usize, mut value: Ptr<u8>) -> bool {
        let this = this.as_pointer();
        if (code >= CxxVector::size((field_ptr!(this, values_)).bind_lvalue_const())) {
            return false;
        }
        let __rhs = (CxxVector::element((field_ptr!(this, values_)).bind_lvalue(), (code)).read());
        value.write(__rhs);
        {
            temporary!(__tmp_3: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase(
                (field_ptr!(this, values_)).bind_lvalue(),
                (temporary!(
                    __tmp_1,
                    Constructor::construct(
                        (__tmp_1.as_pointer()),
                        ((temporary!(__tmp_2, {
                            let __n: Value<isize> = Rc::new(RefCell::new((code as isize)));
                            Addition::addition(
                                (__tmp_2.as_pointer()),
                                (temporary!(
                                    __tmp_3 = Rc::new(RefCell::new(CxxVector::begin(
                                        (field_ptr!(this, values_)).bind_lvalue()
                                    )))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        return true;
    }
    pub fn RemoveValue(
        this: LvalueRef<Self>,
        value: u8,
        mut code: Ptr<i32>,
        mut nbits: Ptr<i32>,
    ) -> bool {
        let this = this.as_pointer();
        let value: Value<u8> = Rc::new(RefCell::new(value));
        object!(it, (RandomAccessIterator<u8>), |it| {
            temporary!(__tmp_4: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __it = (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(CxxVector::begin(
                        (field_ptr!(this, values_)).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_5 = Rc::new(RefCell::new(CxxVector::end(
                        (field_ptr!(this, values_)).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    (value.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
            }
        });
        if Cpp17EqualityComparable::is_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new(CxxVector::end(
                (field_ptr!(this, values_)).bind_lvalue(),
            ))))
            .as_pointer())
            .bind_lvalue_const(),
        ) {
            return false;
        }
        {
            temporary!(__tmp_7: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = ((match (temporary!(
                __tmp_7 = Rc::new(RefCell::new(CxxVector::begin(
                    (field_ptr!(this, values_)).bind_lvalue()
                )))
            ),)
            {
                (__tmp_6,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (it.as_pointer()).bind_lvalue_const(),
                        ((__tmp_6).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }) as i32);
            code.write(__rhs)
        };
        let __rhs = ({ brunsli_PermutationCoder::num_bits(LvalueRef::bind(this.clone())) });
        nbits.write(__rhs);
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase(
                (field_ptr!(this, values_)).bind_lvalue(),
                (temporary!(
                    __tmp_8,
                    Constructor::construct(
                        (__tmp_8.as_pointer()),
                        ((it.as_pointer()).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        return true;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_PermutationCoder>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, values_)),
            ((field_ptr!(_a0, values_)).bind_rvalue(),),
        );
    }
}
pub fn ComputeLehmerCode_112(mut sigma: Ptr<u32>, mut len: usize, mut code: Ptr<u32>) {
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items.clone()),
        ((len),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                CxxVector::element((items.as_pointer()).bind_lvalue(), (i)).write((i as u32));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                object!(it, (RandomAccessIterator<u32>), |it| {
                    temporary!(__tmp_9: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_10: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __it = (temporary!(
                            __tmp_9 = Rc::new(RefCell::new(CxxVector::begin(
                                (items.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_10 = Rc::new(RefCell::new(CxxVector::end(
                                (items.as_pointer()).bind_lvalue()
                            )))
                        ))
                        .bind_parameter_object();
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) && !Cpp17EqualityComparable::is_equal(
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            (sigma.offset((i) as isize)).clone().bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
                    }
                });
                if !(NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((Rc::new(RefCell::new(CxxVector::end(
                        (items.as_pointer()).bind_lvalue(),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                )) {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"lehmer_code.cc"),
                            21,
                            Ptr::<i8>::from_string_literal(b"ComputeLehmerCode"),
                        )
                    });
                    'loop_: while true {}
                };
                {
                    temporary!(__tmp_12: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    let __rhs = ((match (temporary!(
                        __tmp_12 = Rc::new(RefCell::new(CxxVector::begin(
                            (items.as_pointer()).bind_lvalue()
                        )))
                    ),)
                    {
                        (__tmp_11,) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                (it.as_pointer()).bind_lvalue_const(),
                                ((__tmp_11).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as u32);
                    elem!(code, i).write(__rhs)
                };
                {
                    temporary!(__tmp_13: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::erase(
                        (items.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_13,
                            Constructor::construct(
                                (__tmp_13.as_pointer()),
                                ((it.as_pointer()).bind_lvalue_const(),)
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
pub fn DecodeLehmerCode_113(mut code: Ptr<u32>, mut len: usize, mut sigma: Ptr<u32>) -> bool {
    object!(items, (CxxVector<u32>), |items| Constructor::construct(
        (items.clone()),
        ((len),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                CxxVector::element((items.as_pointer()).bind_lvalue(), (i)).write((i as u32));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                let mut index: u32 = (elem!(code, i).read());
                if ((index as usize) >= CxxVector::size((items.as_pointer()).bind_lvalue_const())) {
                    return false;
                }
                let mut value: u32 =
                    (CxxVector::element((items.as_pointer()).bind_lvalue(), (index as usize))
                        .read());
                {
                    temporary!(__tmp_16: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_15: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_14: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::erase(
                        (items.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_14,
                            Constructor::construct(
                                (__tmp_14.as_pointer()),
                                ((temporary!(__tmp_15, {
                                    let __n: Value<isize> = Rc::new(RefCell::new((index as isize)));
                                    Addition::addition(
                                        (__tmp_15.as_pointer()),
                                        (temporary!(
                                            __tmp_16 = Rc::new(RefCell::new(CxxVector::begin(
                                                (items.as_pointer()).bind_lvalue()
                                            )))
                                        ))
                                        .bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                }))
                                .bind_lvalue_const(),)
                            )
                        ))
                        .bind_parameter_object(),
                    )
                };
                elem!(sigma, i).write(value);
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn BrunsliDumpAndAbort_79(mut f: Ptr<i8>, mut l: i32, mut fn_: Ptr<i8>) {
    fprintf!(
        libcc2rs::c_stderr(),
        b"%s:%d (%s)\n",
        (f).clone(),
        l,
        (fn_).clone()
    );
    0;
    std::process::abort();
}
pub fn AdaptiveMedian_114(mut w: i32, mut n: i32, mut nw: i32) -> i32 {
    let mut mx: i32 = if (w > n) { w } else { n };
    let mut mn: i32 = ((w + n) - mx);
    if (nw > mx) {
        return mn;
    } else if (nw < mn) {
        return mx;
    } else {
        return ((n + w) - nw);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn PredictWithAdaptiveMedian_115(
    mut coeffs: Ptr<i16>,
    mut x: i32,
    mut y: i32,
    mut stride: i32,
) -> i32 {
    let mut offset1: i32 = -kDCTBlockSize_3.with(|rc| *rc.borrow());
    let mut offset2: i32 = -stride;
    let mut offset3: i32 = (offset2 + offset1);
    if (y != 0) {
        if (x != 0) {
            return ({
                AdaptiveMedian_114(
                    ((elem!(coeffs, offset1).read()) as i32),
                    ((elem!(coeffs, offset2).read()) as i32),
                    ((elem!(coeffs, offset3).read()) as i32),
                )
            });
        } else {
            return ((elem!(coeffs, offset2).read()) as i32);
        }
    } else {
        return if (x != 0) {
            ((elem!(coeffs, offset1).read()) as i32)
        } else {
            0
        };
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static kQFactorBits_116: Value<usize> = Rc::new(RefCell::new(6_usize));
);
thread_local!(
    pub static kQFactorLimit_117: Value<usize> = Rc::new(RefCell::new(
        ((1_u32 << kQFactorBits_116.with(|rc| *rc.borrow())) as usize),
    ));
);
pub fn FillQuantMatrix_118(mut is_chroma: bool, mut q: u32, mut dst: Ptr<u8>) {
    if !((q >= 0_u32) && ((q as usize) < kQFactorLimit_117.with(|rc| *rc.borrow()))) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"quant_matrix.cc"),
                18,
                Ptr::<i8>::from_string_literal(b"FillQuantMatrix"),
            )
        });
        'loop_: while true {}
    };
    let mut in_: Ptr<u8> = kDefaultQuantMatrix_12
        .with(|v| v.decay())
        .offset(is_chroma)
        .decay();
    {
        let mut i: i32 = 0;
        'loop_: while (i < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                let mut v: u32 =
                    (((((elem!(in_, i).read()) as u32).wrapping_mul(q)).wrapping_add(32_u32)) >> 6);
                elem!(dst, i).write(
                    (if (v < 1_u32) {
                        1_u32
                    } else {
                        if (v > 255_u32) { 255_u32 } else { v }
                    } as u8),
                );
            }
            i.prefix_inc();
        }
    }
}
pub fn FindBestMatrix_119(mut src: Ptr<i32>, mut is_chroma: bool, mut dst: Ptr<u8>) -> u32 {
    let mut best_q: u32 = 0_u32;
    let mut kMaxDiffCost: usize = 33_usize;
    let mut kWorstLen: usize = ((kDCTBlockSize_3.with(|rc| *rc.borrow()) + 1) as usize)
        .wrapping_mul((((kMaxDiffCost).wrapping_add(1_usize)) as usize));
    let mut best_len: usize = kWorstLen;
    {
        let mut q: u32 = 0_u32;
        'loop_: while ((q as usize) < kQFactorLimit_117.with(|rc| *rc.borrow())) {
            'for_body: {
                ({ FillQuantMatrix_118(is_chroma, q, (dst).clone()) });
                let mut last_diff: i32 = 0;
                let mut len: usize = 0_usize;
                {
                    let mut k: i32 = 0;
                    'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                        'for_body: {
                            let mut j: i32 = (({
                                let __idx0 = (k) as usize;
                                kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                            }) as i32);
                            let mut new_diff: i32 =
                                ({ (elem!(src, j).read()) } - { ((elem!(dst, j).read()) as i32) });
                            let mut diff: i32 = (new_diff - last_diff);
                            last_diff = new_diff;
                            if (diff != 0) {
                                len = { (len).wrapping_add(1_usize) };
                                if (diff < 0) {
                                    diff = -diff;
                                }
                                diff -= 1;
                                if (diff == 0) {
                                    len.postfix_inc();
                                } else if (diff > 65535) {
                                    len = kWorstLen;
                                    break 'loop_;
                                } else {
                                    let mut diff_len: u32 =
                                        ((({ Log2FloorNonZero_74((diff as u32)) }) + 1) as u32);
                                    if (diff_len == 16_u32) {
                                        diff_len.postfix_dec();
                                    }
                                    len = {
                                        (len).wrapping_add(
                                            ((((2_u32).wrapping_mul(diff_len)).wrapping_add(1_u32))
                                                as usize),
                                        )
                                    };
                                }
                            }
                        }
                        k.prefix_inc();
                    }
                }
                if (len < best_len) {
                    best_len = len;
                    best_q = q;
                }
            }
            q.prefix_inc();
        }
    }
    ({ FillQuantMatrix_118(is_chroma, best_q, (dst).clone()) });
    return best_q;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, CopyAssignable, MoveAssignable)]
#[byte_size(24)]
pub struct brunsli_Storage {
    #[offset(0)]
    #[byte_size(8)]
    pub data: Ptr<u8>,
    #[offset(8)]
    pub length: usize,
    #[offset(16)]
    pub pos: usize,
}
impl brunsli_Storage {
    pub fn GetBytesUsed(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_pointer();
        return (((this.with(|__s| __s.pos)).wrapping_add(7_usize)) >> 3);
    }
}
pub fn WriteBits_120(mut n_bits: usize, mut bits: u64, mut storage: Ptr<brunsli_Storage>) {
    {}
    if !((bits >> n_bits) == 0_u64) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"ans_encode.cc"),
                58,
                Ptr::<i8>::from_string_literal(b"WriteBits"),
            )
        });
        'loop_: while true {}
    };
    if !(n_bits <= 56_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"ans_encode.cc"),
                59,
                Ptr::<i8>::from_string_literal(b"WriteBits"),
            )
        });
        'loop_: while true {}
    };
    if !({ (((storage.with(|__s| __s.pos)).wrapping_add(n_bits)) >> 3).wrapping_add(7_usize) } < {
        storage.with(|__s| __s.length)
    }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"ans_encode.cc"),
                61,
                Ptr::<i8>::from_string_literal(b"WriteBits"),
            )
        });
        'loop_: while true {}
    };
    let mut p: Ptr<u8> = storage
        .with(|__s| __s.data.clone())
        .offset((storage.with(|__s| __s.pos) >> 3) as isize);
    let mut v: u64 = ((p.read()) as u64);
    v |= ({ bits } << { (storage.with(|__s| __s.pos) & 7_usize) });
    ({ BrunsliUnalignedWrite64_70((p).to_any(), v) });
    field!(storage, pos).write({ (storage.with(|__s| __s.pos)).wrapping_add(n_bits) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct brunsli_ANSEncSymbolInfo {
    #[offset(0)]
    pub freq_: u16,
    #[offset(2)]
    pub start_: u16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct brunsli_ANSTable {
    #[offset(0)]
    #[byte_size(72)]
    #[array_len(18)]
    pub info_: Box<[brunsli_ANSEncSymbolInfo]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct brunsli_ANSCoder {
    #[offset(0)]
    state_: u32,
}
impl brunsli_ANSCoder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn PutSymbol(
        this: LvalueRef<Self>,
        mut t: brunsli_ANSEncSymbolInfo,
        mut nbits: Ptr<u8>,
    ) -> u32 {
        let this = this.as_pointer();
        let mut bits: u32 = 0_u32;
        nbits.write(0_u8);
        if ((this.with(|__s| __s.state_)
            >> (32 - BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())))
            >= (t.freq_ as u32))
        {
            bits = (this.with(|__s| __s.state_) & 65535_u32);
            {
                field!(this, state_).with_mut(|__v| *__v = *__v >> 16)
            };
            nbits.write(16_u8);
        }
        field!(this, state_).write(
            ((((this.with(|__s| __s.state_)).wrapping_div((t.freq_ as u32)))
                << BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()))
            .wrapping_add(((this.with(|__s| __s.state_)).wrapping_rem((t.freq_ as u32)))))
            .wrapping_add((t.start_ as u32)),
        );
        return bits;
    }
    pub fn GetState(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.state_);
    }
}
impl Default for brunsli_ANSCoder {
    fn default() -> Self {
        {
            brunsli_ANSCoder {
                state_: (19_u32 << 16),
            }
        }
    }
}
thread_local!(
    pub static kMaxNumSymbolsForSmallCode_121: Value<i32> = Rc::new(RefCell::new(4));
);
pub fn ANSBuildInfoTable_122(
    mut counts: Ptr<i32>,
    mut alphabet_size: i32,
    mut info: Ptr<brunsli_ANSEncSymbolInfo>,
) {
    let mut total: i32 = 0;
    {
        let mut s: i32 = 0;
        'loop_: while (s < alphabet_size) {
            'for_body: {
                let mut freq: u32 = ((elem!(counts, s).read()) as u32);
                field!(elem!(info, s), freq_).write(((elem!(counts, s).read()) as u16));
                field!(elem!(info, s), start_).write((total as u16));
                total = { ((total as u32).wrapping_add(freq)) as i32 };
            }
            s.prefix_inc();
        }
    }
}
pub fn BuildAndStoreANSEncodingData_123(
    mut histogram: Ptr<i32>,
    mut table: Ptr<brunsli_ANSTable>,
    mut storage: Ptr<brunsli_Storage>,
) {
    let num_symbols: Value<i32> = Rc::new(RefCell::new(0_i32));
    let symbols: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i32; 4])));
    object!(counts, (CxxVector<i32>), |counts| {
        temporary!(__tmp_0: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((counts.clone()), ());
            let __pos: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(CxxVector::end((counts.clone()).bind_lvalue())));
            CxxVector::insert_iterators(
                (counts.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_0 = Rc::new(RefCell::new((histogram).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_1 = Rc::new(RefCell::new(histogram.offset((18) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    let omit_pos: Value<i32> = Rc::new(RefCell::new(0));
    ({
        NormalizeCounts_124(
            (CxxVector::element((counts.as_pointer()).bind_lvalue(), (0_usize))),
            (omit_pos.as_pointer()),
            18,
            BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()),
            (num_symbols.as_pointer()),
            symbols.decay(),
        )
    });
    ({
        ANSBuildInfoTable_122(
            (CxxVector::element((counts.as_pointer()).bind_lvalue(), (0_usize))),
            18,
            array_field_ptr!(table, info_),
        )
    });
    ({
        EncodeCounts_125(
            (CxxVector::element((counts.as_pointer()).bind_lvalue(), (0_usize))),
            { (*omit_pos.borrow()) },
            { (*num_symbols.borrow()) },
            symbols.decay(),
            (storage).clone(),
        )
    });
}
thread_local!(
    pub static kLog2Table_126: Value<Box<[f32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
pub fn FastLog2_127(mut v: i32) -> f64 {
    if (v
        < (((::std::mem::size_of::<[f32; 256]>() as usize)
            .wrapping_div((::std::mem::size_of::<f32>() as usize))) as i32))
    {
        return (({
            let __idx0 = (v) as usize;
            kLog2Table_126.with(|rc| rc.borrow()[__idx0])
        }) as f64);
    }
    return (v as f64).log2();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct brunsli_HistogramPair {
    #[offset(0)]
    pub idx1: usize,
    #[offset(8)]
    pub idx2: usize,
    #[offset(16)]
    pub cost_combo: f64,
    #[offset(24)]
    pub cost_diff: f64,
}
pub fn operator_lt_128(
    p1: LvalueRef<Const<brunsli_HistogramPair>>,
    p2: LvalueRef<Const<brunsli_HistogramPair>>,
) -> bool {
    let p1 = p1.as_pointer();
    let p2 = p2.as_pointer();
    if ({ p1.with(|__s| __s.cost_diff) } != { p2.with(|__s| __s.cost_diff) }) {
        return ({ p1.with(|__s| __s.cost_diff) } > { p2.with(|__s| __s.cost_diff) });
    }
    if !({ p1.with(|__s| __s.idx1) } < { p1.with(|__s| __s.idx2) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                35,
                Ptr::<i8>::from_string_literal(b"operator<"),
            )
        });
        'loop_: while true {}
    };
    if !({ p2.with(|__s| __s.idx1) } < { p2.with(|__s| __s.idx2) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                36,
                Ptr::<i8>::from_string_literal(b"operator<"),
            )
        });
        'loop_: while true {}
    };
    return ({ ((p1.with(|__s| __s.idx2)).wrapping_sub(p1.with(|__s| __s.idx1))) } > {
        ((p2.with(|__s| __s.idx2)).wrapping_sub(p2.with(|__s| __s.idx1)))
    });
}
pub fn ClusterCostDiff_129(mut size_a: i32, mut size_b: i32) -> f64 {
    let mut size_c: i32 = (size_a + size_b);
    return ((((size_a as f64) * ({ FastLog2_127(size_a) }))
        + ((size_b as f64) * ({ FastLog2_127(size_b) })))
        - ((size_c as f64) * ({ FastLog2_127(size_c) })));
}
pub fn PopulationCost_130(h: LvalueRef<Const<brunsli_internal_enc_Histogram>>) -> f64 {
    let h = h.as_pointer();
    return ({
        PopulationCost_131(
            (array_field_ptr!(h, data_).offset((0) as isize)),
            h.with(|__s| __s.total_count_),
        )
    });
}
pub fn CompareAndPushToQueue_132(
    mut out: Ptr<brunsli_internal_enc_Histogram>,
    mut cluster_size: Ptr<i32>,
    idx1: i32,
    idx2: i32,
    mut pairs: Ptr<CxxVector<brunsli_HistogramPair>>,
) {
    let idx1: Value<i32> = Rc::new(RefCell::new(idx1));
    let idx2: Value<i32> = Rc::new(RefCell::new(idx2));
    if ((*idx1.borrow()) == (*idx2.borrow())) {
        return;
    };
    if ((*idx2.borrow()) < (*idx1.borrow())) {
        swap(
            (idx1.as_pointer()).bind_lvalue(),
            (idx2.as_pointer()).bind_lvalue(),
        );
    }
    let mut store_pair: bool = false;
    let p: Value<brunsli_HistogramPair> = Rc::new(RefCell::new(<brunsli_HistogramPair>::default()));
    (*p.borrow_mut()).idx1 = ((*idx1.borrow()) as usize);
    (*p.borrow_mut()).idx2 = ((*idx2.borrow()) as usize);
    let __rhs = (0.5_f64
        * ({
            ClusterCostDiff_129({ (elem!(cluster_size, (*idx1.borrow())).read()) }, {
                (elem!(cluster_size, (*idx2.borrow())).read())
            })
        }));
    (*p.borrow_mut()).cost_diff = __rhs;
    (*p.borrow_mut()).cost_diff -= { elem!(out, (*idx1.borrow())).with(|__s| __s.bit_cost_) };
    (*p.borrow_mut()).cost_diff -= { elem!(out, (*idx2.borrow())).with(|__s| __s.bit_cost_) };
    if (elem!(out, (*idx1.borrow())).with(|__s| __s.total_count_) == 0) {
        (*p.borrow_mut()).cost_combo = { elem!(out, (*idx2.borrow())).with(|__s| __s.bit_cost_) };
        store_pair = true;
    } else if (elem!(out, (*idx2.borrow())).with(|__s| __s.total_count_) == 0) {
        (*p.borrow_mut()).cost_combo = { elem!(out, (*idx1.borrow())).with(|__s| __s.bit_cost_) };
        store_pair = true;
    } else {
        let mut threshold: f64 = {
            temporary!(__tmp_1: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if CxxVector::empty(((pairs).clone()).bind_lvalue_const()) {
                1e+99_f64
            } else {
                (match (
                    temporary!(__tmp_1 = Rc::new(RefCell::new(0_f64))),
                    field_ptr!(
                        CxxVector::element(((pairs).clone()).bind_lvalue(), (0_usize)),
                        cost_diff
                    ),
                ) {
                    (__tmp_0, __tmp_2) => {
                        if LessThanComparable::is_less(
                            ((__tmp_0).clone()).clone().bind_lvalue_const(),
                            ((__tmp_2).clone()).clone().bind_lvalue_const(),
                        ) {
                            ((__tmp_2).clone())
                        } else {
                            ((__tmp_0).clone())
                        }
                    }
                }
                .read())
            }
        };
        let combo: Value<brunsli_internal_enc_Histogram> =
            Rc::new(RefCell::new(elem!(out, (*idx1.borrow())).read()));
        ({
            brunsli_internal_enc_Histogram::AddHistogram(
                LvalueRef::bind(combo.as_pointer()),
                LvalueRef::bind({ out.offset((*idx2.borrow()) as isize) }),
            )
        });
        let mut cost_combo: f64 = ({ PopulationCost_130(LvalueRef::bind(combo.as_pointer())) });
        if (cost_combo < (threshold - { (*p.borrow()).cost_diff })) {
            (*p.borrow_mut()).cost_combo = cost_combo;
            store_pair = true;
        }
    }
    if store_pair {
        (*p.borrow_mut()).cost_diff += { (*p.borrow()).cost_combo };
        if (!(CxxVector::empty(((pairs).clone()).bind_lvalue_const())))
            && ({
                operator_lt_128(
                    LvalueRef::bind(CxxVector::front(((pairs).clone()).bind_lvalue())),
                    LvalueRef::bind(p.as_pointer()),
                )
            })
        {
            CxxVector::push_back(
                ((pairs).clone()).bind_lvalue(),
                (CxxVector::front(((pairs).clone()).bind_lvalue())).bind_lvalue_const(),
            );
            let __rhs = (*p.borrow());
            CxxVector::front(((pairs).clone()).bind_lvalue()).write(__rhs);
        } else {
            CxxVector::push_back(
                ((pairs).clone()).bind_lvalue(),
                (p.as_pointer()).bind_lvalue_const(),
            );
        }
    }
}
pub fn HistogramCombine_133(
    mut out: Ptr<brunsli_internal_enc_Histogram>,
    mut cluster_size: Ptr<i32>,
    mut symbols: Ptr<u32>,
    mut symbols_size: usize,
    mut max_clusters: usize,
) -> usize {
    let mut cost_diff_threshold: f64 = 0_f64;
    let mut min_cluster_size: usize = 1_usize;
    object!(clusters, (CxxVector<u64>), |clusters| {
        temporary!(__tmp_3: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((clusters.clone()), ());
            let __pos: Value<RandomAccessIterator<u64>> = Rc::new(RefCell::new(CxxVector::end(
                (clusters.clone()).bind_lvalue(),
            )));
            CxxVector::insert_iterators(
                (clusters.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_3 = Rc::new(RefCell::new((symbols).clone()))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(symbols.offset((symbols_size) as isize)))
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_5 = Rc::new(RefCell::new(CxxVector::begin(
                    (clusters.as_pointer()).bind_lvalue()
                )))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_6 = Rc::new(RefCell::new(CxxVector::end(
                    (clusters.as_pointer()).bind_lvalue()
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
            let __at = |__i: isize| -> Ptr<u64> {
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
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::resize(
            (clusters.as_pointer()).bind_lvalue(),
            ((match (
                temporary!(__tmp_8, {
                    let __it = (temporary!(
                        __tmp_9 = Rc::new(RefCell::new(CxxVector::begin(
                            (clusters.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_10 = Rc::new(RefCell::new(CxxVector::end(
                            (clusters.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_parameter_object();
                    if Cpp17EqualityComparable::is_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        Constructor::construct(
                            (__tmp_8.as_pointer()),
                            (__last.as_pointer().bind_rvalue(),),
                        );
                    } else {
                        object!(__write, RandomAccessIterator<u64>, |__this| {
                            Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                        });
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                PrefixIncrement::prefix_increment(
                                    __write.as_pointer().bind_lvalue(),
                                );
                                <u64 as AssignableFrom<_>>::assign_from(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                        Constructor::construct(
                            (__tmp_8.as_pointer()),
                            (__write.as_pointer().bind_rvalue(),),
                        );
                    }
                }),
                (Rc::new(RefCell::new(CxxVector::begin(
                    (clusters.as_pointer()).bind_lvalue(),
                ))))
                .as_pointer(),
            ) {
                (__tmp_7, __tmp_11) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_7).clone()).bind_lvalue_const(),
                        ((__tmp_11).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }) as usize),
        )
    };
    object!(pairs, (CxxVector<brunsli_HistogramPair>), |pairs| {
        Constructor::construct((pairs.clone()), ())
    });
    CxxVector::reserve(
        (pairs.as_pointer()).bind_lvalue(),
        (((CxxVector::size((clusters.as_pointer()).bind_lvalue_const())).wrapping_mul(
            ((CxxVector::size((clusters.as_pointer()).bind_lvalue_const())).wrapping_add(1_usize)),
        ))
        .wrapping_div(2_usize)),
    );
    {
        let mut idx1: usize = 0_usize;
        'loop_: while (idx1 < CxxVector::size((clusters.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                {
                    let mut idx2: usize = (idx1).wrapping_add(1_usize);
                    'loop_: while (idx2
                        < CxxVector::size((clusters.as_pointer()).bind_lvalue_const()))
                    {
                        'for_body: {
                            ({
                                CompareAndPushToQueue_132(
                                    (out).clone(),
                                    (cluster_size).clone(),
                                    ((CxxVector::element(
                                        (clusters.as_pointer()).bind_lvalue(),
                                        (idx1),
                                    )
                                    .read()) as i32),
                                    ((CxxVector::element(
                                        (clusters.as_pointer()).bind_lvalue(),
                                        (idx2),
                                    )
                                    .read()) as i32),
                                    (pairs.as_pointer()),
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
    'loop_: while (CxxVector::size((clusters.as_pointer()).bind_lvalue_const()) > min_cluster_size)
    {
        if (CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
            .with(|__s| __s.cost_diff)
            >= cost_diff_threshold)
        {
            cost_diff_threshold = 1e+99_f64;
            min_cluster_size = max_clusters;
            continue 'loop_;
        }
        let mut best_idx1: usize =
            CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.idx1);
        let mut best_idx2: usize =
            CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize)).with(|__s| __s.idx2);
        ({
            brunsli_internal_enc_Histogram::AddHistogram(
                LvalueRef::bind(out.offset((best_idx1) as isize)),
                LvalueRef::bind(out.offset((best_idx2) as isize)),
            )
        });
        let __rhs = CxxVector::element((pairs.as_pointer()).bind_lvalue(), (0_usize))
            .with(|__s| __s.cost_combo);
        field!(elem!(out, best_idx1), bit_cost_).write(__rhs);
        {
            let __rhs = (elem!(cluster_size, best_idx2).read());
            elem!(cluster_size, best_idx1).with_mut(|__v| *__v = *__v + __rhs)
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < symbols_size) {
                'for_body: {
                    if ({ ((elem!(symbols, i).read()) as usize) } == { best_idx2 }) {
                        elem!(symbols, i).write((best_idx1 as u32));
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let cluster: Value<RandomAccessIterator<u64>> = Rc::new(RefCell::new(
                CxxVector::begin((clusters.as_pointer()).bind_lvalue()),
            ));
            'loop_: while NotEqualComparable::is_not_equal(
                (cluster.as_pointer()).bind_lvalue_const(),
                ((Rc::new(RefCell::new(CxxVector::end(
                    (clusters.as_pointer()).bind_lvalue(),
                ))))
                .as_pointer())
                .bind_lvalue_const(),
            ) {
                'for_body: {
                    if ((((Indirection::indirection((cluster.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()) as usize)
                        >= best_idx2)
                    {
                        {
                            temporary!(__tmp_12: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            CxxVector::erase(
                                (clusters.as_pointer()).bind_lvalue(),
                                (temporary!(
                                    __tmp_12,
                                    Constructor::construct(
                                        (__tmp_12.as_pointer()),
                                        ((cluster.as_pointer()).bind_lvalue_const(),)
                                    )
                                ))
                                .bind_parameter_object(),
                            )
                        };
                        break 'loop_;
                    }
                }
                PrefixIncrement::prefix_increment((cluster.as_pointer()).bind_lvalue())
                    .as_pointer();
            }
        }
        let copy_to: Value<RandomAccessIterator<brunsli_HistogramPair>> = Rc::new(RefCell::new(
            CxxVector::begin((pairs.as_pointer()).bind_lvalue()),
        ));
        {
            let __begin3: Value<RandomAccessIterator<brunsli_HistogramPair>> = Rc::new(
                RefCell::new(CxxVector::begin((pairs.as_pointer()).bind_lvalue())),
            );
            let __end3: Value<RandomAccessIterator<brunsli_HistogramPair>> = Rc::new(RefCell::new(
                CxxVector::end((pairs.as_pointer()).bind_lvalue()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin3.as_pointer()).bind_lvalue(),
                (__end3.as_pointer()).bind_lvalue_const(),
            ) {
                let p: Ptr<brunsli_HistogramPair> =
                    (Indirection::indirection((__begin3.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                if ((({ p.with(|__s| __s.idx1) } == { best_idx1 })
                    || ({ p.with(|__s| __s.idx2) } == { best_idx1 }))
                    || ({ p.with(|__s| __s.idx1) } == { best_idx2 }))
                    || ({ p.with(|__s| __s.idx2) } == { best_idx2 })
                {
                    continue 'loop_;
                }
                if ({
                    operator_lt_128(
                        LvalueRef::bind(CxxVector::front((pairs.as_pointer()).bind_lvalue())),
                        LvalueRef::bind((p).clone()),
                    )
                }) {
                    let mut front: brunsli_HistogramPair =
                        (*CxxVector::front((pairs.as_pointer()).bind_lvalue())
                            .upgrade()
                            .deref());
                    CxxVector::front((pairs.as_pointer()).bind_lvalue()).write(p.read());
                    (Indirection::indirection((copy_to.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .write(front);
                } else {
                    (Indirection::indirection((copy_to.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .write(p.read());
                }
                PrefixIncrement::prefix_increment((copy_to.as_pointer()).bind_lvalue())
                    .as_pointer();
            }
        }
        CxxVector::resize(
            (pairs.as_pointer()).bind_lvalue(),
            ((match ((Rc::new(RefCell::new(CxxVector::begin(
                (pairs.as_pointer()).bind_lvalue(),
            ))))
            .as_pointer(),)
            {
                (__tmp_13,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (copy_to.as_pointer()).bind_lvalue_const(),
                        ((__tmp_13).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }) as usize),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size((clusters.as_pointer()).bind_lvalue_const())) {
                'for_body: {
                    ({
                        CompareAndPushToQueue_132(
                            (out).clone(),
                            (cluster_size).clone(),
                            (best_idx1 as i32),
                            ((CxxVector::element((clusters.as_pointer()).bind_lvalue(), (i)).read())
                                as i32),
                            (pairs.as_pointer()),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    return CxxVector::size((clusters.as_pointer()).bind_lvalue_const());
}
pub fn HistogramBitCostDistance_134(
    histogram: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
    candidate: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
) -> f64 {
    let histogram = histogram.as_pointer();
    let candidate = candidate.as_pointer();
    if (histogram.with(|__s| __s.total_count_) == 0) {
        return 0_f64;
    }
    let tmp: Value<brunsli_internal_enc_Histogram> = Rc::new(RefCell::new(histogram.read()));
    ({
        brunsli_internal_enc_Histogram::AddHistogram(
            LvalueRef::bind(tmp.as_pointer()),
            LvalueRef::bind((candidate).clone()),
        )
    });
    return ({ ({ PopulationCost_130(LvalueRef::bind(tmp.as_pointer())) }) } - {
        candidate.with(|__s| __s.bit_cost_)
    });
}
pub fn HistogramRemap_135(
    mut in_: Ptr<brunsli_internal_enc_Histogram>,
    mut in_size: usize,
    mut out: Ptr<brunsli_internal_enc_Histogram>,
    mut symbols: Ptr<u32>,
) {
    object!(all_symbols, (CxxVector<i32>), |all_symbols| {
        temporary!(__tmp_14: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((all_symbols.clone()), ());
            let __pos: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end(
                (all_symbols.clone()).bind_lvalue(),
            )));
            CxxVector::insert_iterators(
                (all_symbols.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_14 = Rc::new(RefCell::new((symbols).clone()))))
                    .bind_parameter_object(),
                (temporary!(__tmp_15 = Rc::new(RefCell::new(symbols.offset((in_size) as isize)))))
                    .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_16 = Rc::new(RefCell::new(CxxVector::begin(
                    (all_symbols.as_pointer()).bind_lvalue()
                )))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_17 = Rc::new(RefCell::new(CxxVector::end(
                    (all_symbols.as_pointer()).bind_lvalue()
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
            let __at = |__i: isize| -> Ptr<i32> {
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
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::resize(
            (all_symbols.as_pointer()).bind_lvalue(),
            ((match (
                temporary!(__tmp_19, {
                    let __it = (temporary!(
                        __tmp_20 = Rc::new(RefCell::new(CxxVector::begin(
                            (all_symbols.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_parameter_object();
                    let __last = (temporary!(
                        __tmp_21 = Rc::new(RefCell::new(CxxVector::end(
                            (all_symbols.as_pointer()).bind_lvalue()
                        )))
                    ))
                    .bind_parameter_object();
                    if Cpp17EqualityComparable::is_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        Constructor::construct(
                            (__tmp_19.as_pointer()),
                            (__last.as_pointer().bind_rvalue(),),
                        );
                    } else {
                        object!(__write, RandomAccessIterator<i32>, |__this| {
                            Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                        });
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        while NotEqualComparable::is_not_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            if !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                            ) {
                                PrefixIncrement::prefix_increment(
                                    __write.as_pointer().bind_lvalue(),
                                );
                                <i32 as AssignableFrom<_>>::assign_from(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                );
                            }
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                        }
                        PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                        Constructor::construct(
                            (__tmp_19.as_pointer()),
                            (__write.as_pointer().bind_rvalue(),),
                        );
                    }
                }),
                (Rc::new(RefCell::new(CxxVector::begin(
                    (all_symbols.as_pointer()).bind_lvalue(),
                ))))
                .as_pointer(),
            ) {
                (__tmp_18, __tmp_22) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_18).clone()).bind_lvalue_const(),
                        ((__tmp_22).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }) as usize),
        )
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < in_size) {
            'for_body: {
                let mut best_out: i32 = (if (i == 0_usize) {
                    (elem!(symbols, 0).read())
                } else {
                    (elem!(symbols, (i).wrapping_sub(1_usize)).read())
                } as i32);
                let mut best_bits: f64 = ({
                    HistogramBitCostDistance_134(
                        LvalueRef::bind(in_.offset((i) as isize)),
                        LvalueRef::bind(out.offset((best_out) as isize)),
                    )
                });
                {
                    let __begin3: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::begin((all_symbols.as_pointer()).bind_lvalue()),
                    ));
                    let __end3: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
                        CxxVector::end((all_symbols.as_pointer()).bind_lvalue()),
                    ));
                    'loop_: for _ in Iterator::new(
                        (__begin3.as_pointer()).bind_lvalue(),
                        (__end3.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut k: i32 = ((Indirection::indirection(
                            (__begin3.as_pointer()).bind_lvalue_const(),
                        ))
                        .as_pointer()
                        .read());
                        let mut cur_bits: f64 = ({
                            HistogramBitCostDistance_134(
                                LvalueRef::bind(in_.offset((i) as isize)),
                                LvalueRef::bind(out.offset((k) as isize)),
                            )
                        });
                        if (cur_bits < best_bits) {
                            best_bits = cur_bits;
                            best_out = k;
                        }
                    }
                }
                elem!(symbols, i).write((best_out as u32));
            }
            i.prefix_inc();
        }
    }
    {
        let __begin2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::begin(
            (all_symbols.as_pointer()).bind_lvalue(),
        )));
        let __end2: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end(
            (all_symbols.as_pointer()).bind_lvalue(),
        )));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut k: i32 =
                ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            ({ brunsli_internal_enc_Histogram::Clear(LvalueRef::bind(out.offset((k) as isize))) });
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < in_size) {
            'for_body: {
                ({
                    brunsli_internal_enc_Histogram::AddHistogram(
                        LvalueRef::bind(out.offset((elem!(symbols, i).read()) as isize)),
                        LvalueRef::bind(in_.offset((i) as isize)),
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
pub fn HistogramReindex_136(
    mut out: Ptr<CxxVector<brunsli_internal_enc_Histogram>>,
    mut symbols: Ptr<CxxVector<u32>>,
) {
    object!(tmp, (CxxVector<brunsli_internal_enc_Histogram>), |tmp| {
        Constructor::construct((tmp.clone()), (((out).clone()).bind_lvalue_const(),))
    });
    let new_index: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_new_index = DestroyGuard::new(&new_index);
    let mut next_index: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((symbols).clone()).bind_lvalue_const()) }) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    ((Rc::new(RefCell::new(Map::find(
                        (new_index.as_pointer()),
                        &((Rc::new(RefCell::new(
                            ((CxxVector::element(((symbols).clone()).bind_lvalue(), (i)).read())
                                as i32),
                        )))
                        .as_pointer()),
                    ))))
                    .as_pointer())
                    .bind_lvalue_const(),
                    ((Rc::new(RefCell::new(Map::end((new_index.as_pointer()))))).as_pointer())
                        .bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (temporary!(
                            __tmp_24 = Rc::new(RefCell::new(
                                ((CxxVector::element(((symbols).clone()).bind_lvalue(), (i)).read())
                                    as i32)
                            ))
                        ),)
                        {
                            (__tmp_23,) => {
                                ({ (*new_index.borrow_mut()).subscript_move((__tmp_23), || 0_i32) })
                            }
                        }
                        .write(next_index)
                    };
                    let __rhs = (*CxxVector::element(
                        (tmp.as_pointer()).bind_lvalue(),
                        ((CxxVector::element(((symbols).clone()).bind_lvalue(), (i)).read())
                            as usize),
                    )
                    .upgrade()
                    .deref())
                    .clone();
                    CxxVector::element(((out).clone()).bind_lvalue(), (next_index as usize))
                        .write(__rhs);
                    next_index.prefix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    CxxVector::resize(((out).clone()).bind_lvalue(), (next_index as usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((symbols).clone()).bind_lvalue_const()) }) {
            'for_body: {
                {
                    temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    let __rhs = ((match (temporary!(
                        __tmp_26 = Rc::new(RefCell::new(
                            ((CxxVector::element(((symbols).clone()).bind_lvalue(), (i)).read())
                                as i32)
                        ))
                    ),)
                    {
                        (__tmp_25,) => {
                            ({ (*new_index.borrow_mut()).subscript_move((__tmp_25), || 0_i32) })
                        }
                    }
                    .read()) as u32);
                    CxxVector::element(((symbols).clone()).bind_lvalue(), (i)).write(__rhs)
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn ClusterHistograms_137(
    in_: LvalueRef<Const<CxxVector<brunsli_internal_enc_Histogram>>>,
    mut num_contexts: usize,
    mut num_blocks: usize,
    block_group_offsets: ParameterObject<CxxVector<u64>>,
    mut max_histograms: usize,
    mut out: Ptr<CxxVector<brunsli_internal_enc_Histogram>>,
    mut histogram_symbols: Ptr<CxxVector<u32>>,
) {
    let block_group_offsets = block_group_offsets.as_pointer();
    let in_ = in_.as_pointer();
    let mut in_size: usize = (num_contexts).wrapping_mul(num_blocks);
    object!(cluster_size, (CxxVector<i32>), |cluster_size| {
        Constructor::construct(
            (cluster_size.clone()),
            (
                (in_size),
                ((Rc::new(RefCell::new(1))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    CxxVector::resize(((out).clone()).bind_lvalue(), (in_size));
    CxxVector::resize(((histogram_symbols).clone()).bind_lvalue(), (in_size));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < in_size) {
            'for_body: {
                let __rhs = (*CxxVector::element_const(((in_).clone()).bind_lvalue_const(), (i))
                    .upgrade()
                    .deref())
                .clone();
                CxxVector::element(((out).clone()).bind_lvalue(), (i)).write(__rhs);
                let __rhs = ({
                    PopulationCost_130(LvalueRef::bind(CxxVector::element_const(
                        ((in_).clone()).bind_lvalue_const(),
                        (i),
                    )))
                });
                field!(
                    CxxVector::element(((out).clone()).bind_lvalue(), (i)),
                    bit_cost_
                )
                .write(__rhs);
                CxxVector::element(((histogram_symbols).clone()).bind_lvalue(), (i))
                    .write((i as u32));
            }
            i.prefix_inc();
        }
    }
    if (num_contexts > 1_usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < num_blocks) {
                'for_body: {
                    ({
                        HistogramCombine_133(
                            (CxxVector::element(((out).clone()).bind_lvalue(), (0_usize))),
                            (CxxVector::element(
                                (cluster_size.as_pointer()).bind_lvalue(),
                                (0_usize),
                            )),
                            (CxxVector::element(
                                ((histogram_symbols).clone()).bind_lvalue(),
                                ((i).wrapping_mul(num_contexts)),
                            )),
                            num_contexts,
                            max_histograms,
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    };
    let mut num_clusters: usize = 0_usize;
    if (CxxVector::size(((block_group_offsets).clone()).bind_lvalue_const()) > 1_usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size(((block_group_offsets).clone()).bind_lvalue_const()))
            {
                'for_body: {
                    let mut offset: usize = ((CxxVector::element_const(
                        ((block_group_offsets).clone()).bind_lvalue_const(),
                        (i),
                    )
                    .read())
                    .wrapping_mul((num_contexts as u64))
                        as usize);
                    let mut next_offset: usize = (if ((i).wrapping_add(1_usize)
                        < CxxVector::size(((block_group_offsets).clone()).bind_lvalue_const()))
                    {
                        (CxxVector::element_const(
                            ((block_group_offsets).clone()).bind_lvalue_const(),
                            ((i).wrapping_add(1_usize)),
                        )
                        .read())
                        .wrapping_mul((num_contexts as u64))
                    } else {
                        (in_size as u64)
                    } as usize);
                    let mut length: usize = (next_offset).wrapping_sub(offset);
                    let mut nclusters: usize = ({
                        HistogramCombine_133(
                            (CxxVector::element(((out).clone()).bind_lvalue(), (0_usize))),
                            (CxxVector::element(
                                (cluster_size.as_pointer()).bind_lvalue(),
                                (0_usize),
                            )),
                            (CxxVector::element(
                                ((histogram_symbols).clone()).bind_lvalue(),
                                (offset),
                            )),
                            length,
                            max_histograms,
                        )
                    });
                    if (nclusters >= 2_usize)
                        && (nclusters < kMinClustersForHistogramRemap_138.with(|rc| *rc.borrow()))
                    {
                        ({
                            HistogramRemap_135(
                                (CxxVector::element_const(
                                    ((in_).clone()).bind_lvalue_const(),
                                    (offset),
                                )),
                                length,
                                (CxxVector::element(((out).clone()).bind_lvalue(), (0_usize))),
                                (CxxVector::element(
                                    ((histogram_symbols).clone()).bind_lvalue(),
                                    (offset),
                                )),
                            )
                        });
                    }
                    num_clusters = { (num_clusters).wrapping_add(nclusters) };
                }
                i.prefix_inc();
            }
        }
    }
    if (CxxVector::size(((block_group_offsets).clone()).bind_lvalue_const()) <= 1_usize)
        || (num_clusters > max_histograms)
    {
        num_clusters = ({
            HistogramCombine_133(
                (CxxVector::element(((out).clone()).bind_lvalue(), (0_usize))),
                (CxxVector::element((cluster_size.as_pointer()).bind_lvalue(), (0_usize))),
                (CxxVector::element(((histogram_symbols).clone()).bind_lvalue(), (0_usize))),
                in_size,
                max_histograms,
            )
        });
        if (num_clusters >= 2_usize)
            && (num_clusters < kMinClustersForHistogramRemap_138.with(|rc| *rc.borrow()))
        {
            ({
                HistogramRemap_135(
                    (CxxVector::element_const(((in_).clone()).bind_lvalue_const(), (0_usize))),
                    in_size,
                    (CxxVector::element(((out).clone()).bind_lvalue(), (0_usize))),
                    (CxxVector::element(((histogram_symbols).clone()).bind_lvalue(), (0_usize))),
                )
            });
        }
    }
    ({ HistogramReindex_136((out).clone(), (histogram_symbols).clone()) });
}
thread_local!(
    static kMinClustersForHistogramRemap_138: Value<usize> = Rc::new(RefCell::new(24_usize));
);
pub type brunsli_JpegReadMode = u32;
pub const brunsli_JpegReadMode_JPEG_READ_HEADER: brunsli_JpegReadMode = 0;
pub const brunsli_JpegReadMode_JPEG_READ_TABLES: brunsli_JpegReadMode = 1;
pub const brunsli_JpegReadMode_JPEG_READ_ALL: brunsli_JpegReadMode = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(584)]
pub struct brunsli_internal_enc_ComponentMeta {
    #[offset(0)]
    pub context_offset: usize,
    #[offset(8)]
    pub approx_total_nonzeros: usize,
    #[offset(16)]
    pub h_samp: i32,
    #[offset(20)]
    pub v_samp: i32,
    #[offset(24)]
    pub context_bits: i32,
    #[offset(28)]
    pub ac_stride: i32,
    #[offset(32)]
    pub dc_stride: i32,
    #[offset(36)]
    pub b_stride: i32,
    #[offset(40)]
    pub width_in_blocks: i32,
    #[offset(44)]
    pub height_in_blocks: i32,
    #[offset(48)]
    #[byte_size(8)]
    pub ac_coeffs: Ptr<i16>,
    #[offset(56)]
    #[byte_size(8)]
    pub dc_prediction_errors: Ptr<i16>,
    #[offset(64)]
    #[byte_size(8)]
    pub block_state: Ptr<u8>,
    #[offset(72)]
    #[byte_size(256)]
    #[array_len(64)]
    pub num_zeros: Box<[i32]>,
    #[offset(328)]
    #[byte_size(256)]
    #[array_len(64)]
    pub quant: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(88)]
pub struct brunsli_internal_enc_Histogram {
    #[offset(0)]
    #[byte_size(72)]
    #[array_len(18)]
    pub data_: Box<[i32]>,
    #[offset(72)]
    pub total_count_: i32,
    #[offset(80)]
    pub bit_cost_: f64,
}
impl brunsli_internal_enc_Histogram {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write((0..18).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, total_count_).write(0_i32);
        field!(this, bit_cost_).write(0_f64);
        ({ brunsli_internal_enc_Histogram::Clear(LvalueRef::bind(this.clone())) });
    }
}
thread_local!(
    static kMaxNumberOfHistograms_139: Value<usize> = Rc::new(RefCell::new(256_usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct brunsli_internal_enc_EntropyCodes {
    #[offset(0)]
    #[byte_size(24)]
    clustered_: CxxVector<brunsli_internal_enc_Histogram>,
    #[offset(24)]
    #[byte_size(24)]
    context_map_: CxxVector<u32>,
    #[offset(48)]
    #[byte_size(24)]
    ans_tables_: CxxVector<brunsli_ANSTable>,
}
impl brunsli_internal_enc_EntropyCodes {
    pub fn constructor_1(
        this: Ptr<Self>,
        histograms: LvalueRef<Const<CxxVector<brunsli_internal_enc_Histogram>>>,
        mut num_bands: usize,
        offsets: LvalueRef<Const<CxxVector<u64>>>,
    ) {
        let histograms = histograms.as_pointer();
        let offsets = offsets.as_pointer();
        Constructor::construct((field_ptr!(this, clustered_)), ());
        Constructor::construct((field_ptr!(this, context_map_)), ());
        Constructor::construct((field_ptr!(this, ans_tables_)), ());
        {
            temporary!(__tmp_27: Value<CxxVector<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_27,
                    Constructor::construct(
                        (__tmp_27.as_pointer()),
                        (((offsets).clone()).bind_lvalue_const(),)
                    )
                );
                ClusterHistograms_137(
                    LvalueRef::bind((histograms).clone()),
                    kNumAvrgContexts_83.with(|rc| *rc.borrow()),
                    num_bands,
                    ParameterObject::bind(__tmp_27.as_pointer()),
                    kMaxNumberOfHistograms_139.with(|rc| *rc.borrow()),
                    (field_ptr!(this, clustered_)),
                    (field_ptr!(this, context_map_)),
                )
            })
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_enc_EntropyCodes>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, clustered_)),
            ((field_ptr!(_a0, clustered_)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, context_map_)),
            ((field_ptr!(_a0, context_map_)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, ans_tables_)),
            ((field_ptr!(_a0, ans_tables_)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct brunsli_internal_enc_EntropySource {
    #[offset(0)]
    num_bands_: usize,
    #[offset(8)]
    #[byte_size(24)]
    histograms_: CxxVector<brunsli_internal_enc_Histogram>,
}
impl brunsli_internal_enc_EntropySource {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, num_bands_).write(0_usize);
        Constructor::construct((field_ptr!(this, histograms_)), ());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_enc_EntropySource>) {
        let _a0 = _a0.as_pointer();
        field!(this, num_bands_).write({ (*_a0.upgrade().deref()).num_bands_ });
        Constructor::construct(
            (field_ptr!(this, histograms_)),
            ((field_ptr!(_a0, histograms_)).bind_rvalue(),),
        );
    }
}
thread_local!(
    static kSlackForOneBlock_140: Value<usize> = Rc::new(RefCell::new(1024_usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
struct brunsli_internal_enc_DataStream_CodeWord {
    #[offset(0)]
    pub context: u32,
    #[offset(4)]
    pub value: u16,
    #[offset(6)]
    pub code: u8,
    #[offset(7)]
    pub nbits: u8,
}
impl brunsli_internal_enc_DataStream_CodeWord {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_enc_DataStream_CodeWord {
    fn default() -> Self {
        {
            brunsli_internal_enc_DataStream_CodeWord {
                context: 0_u32,
                value: 0_u16,
                code: 0_u8,
                nbits: 0_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct brunsli_internal_enc_DataStream {
    #[offset(0)]
    pos_: i32,
    #[offset(4)]
    bw_pos_: i32,
    #[offset(8)]
    ac_pos0_: i32,
    #[offset(12)]
    ac_pos1_: i32,
    #[offset(16)]
    low_: u32,
    #[offset(20)]
    high_: u32,
    #[offset(24)]
    bw_val_: u32,
    #[offset(28)]
    bw_bitpos_: i32,
    #[offset(32)]
    #[byte_size(24)]
    code_words_: CxxVector<brunsli_internal_enc_DataStream_CodeWord>,
}
impl brunsli_internal_enc_DataStream {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pos_).write(3);
        field!(this, bw_pos_).write(0);
        field!(this, ac_pos0_).write(1);
        field!(this, ac_pos1_).write(2);
        field!(this, low_).write(0_u32);
        field!(this, high_).write((!0 as u32));
        field!(this, bw_val_).write(0_u32);
        field!(this, bw_bitpos_).write(0);
        Constructor::construct((field_ptr!(this, code_words_)), ());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_enc_DataStream>) {
        let _a0 = _a0.as_pointer();
        field!(this, pos_).write({ (*_a0.upgrade().deref()).pos_ });
        field!(this, bw_pos_).write({ (*_a0.upgrade().deref()).bw_pos_ });
        field!(this, ac_pos0_).write({ (*_a0.upgrade().deref()).ac_pos0_ });
        field!(this, ac_pos1_).write({ (*_a0.upgrade().deref()).ac_pos1_ });
        field!(this, low_).write({ (*_a0.upgrade().deref()).low_ });
        field!(this, high_).write({ (*_a0.upgrade().deref()).high_ });
        field!(this, bw_val_).write({ (*_a0.upgrade().deref()).bw_val_ });
        field!(this, bw_bitpos_).write({ (*_a0.upgrade().deref()).bw_bitpos_ });
        Constructor::construct(
            (field_ptr!(this, code_words_)),
            ((field_ptr!(_a0, code_words_)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(192)]
pub struct brunsli_internal_enc_State {
    #[offset(0)]
    #[byte_size(32)]
    pub entropy_source: brunsli_internal_enc_EntropySource,
    #[offset(32)]
    #[byte_size(8)]
    pub entropy_codes: Ptr<brunsli_internal_enc_EntropyCodes>,
    #[offset(40)]
    #[byte_size(56)]
    pub data_stream_dc: brunsli_internal_enc_DataStream,
    #[offset(96)]
    #[byte_size(56)]
    pub data_stream_ac: brunsli_internal_enc_DataStream,
    #[offset(152)]
    #[byte_size(24)]
    pub meta: CxxVector<brunsli_internal_enc_ComponentMeta>,
    #[offset(176)]
    pub num_contexts: usize,
    #[offset(184)]
    pub use_legacy_context_model: bool,
}
impl brunsli_internal_enc_State {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_enc_State>) {
        let _a0 = _a0.as_pointer();
        brunsli_internal_enc_EntropySource::constructor_4(
            field_ptr!(this, entropy_source),
            RvalueRef::bind(field_ptr!(_a0, entropy_source)),
        );
        field!(this, entropy_codes).write({ (*_a0.upgrade().deref()).entropy_codes.clone() });
        brunsli_internal_enc_DataStream::constructor_4(
            field_ptr!(this, data_stream_dc),
            RvalueRef::bind(field_ptr!(_a0, data_stream_dc)),
        );
        brunsli_internal_enc_DataStream::constructor_4(
            field_ptr!(this, data_stream_ac),
            RvalueRef::bind(field_ptr!(_a0, data_stream_ac)),
        );
        Constructor::construct(
            (field_ptr!(this, meta)),
            ((field_ptr!(_a0, meta)).bind_rvalue(),),
        );
        field!(this, num_contexts).write({ (*_a0.upgrade().deref()).num_contexts });
        field!(this, use_legacy_context_model)
            .write({ (*_a0.upgrade().deref()).use_legacy_context_model });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        brunsli_internal_enc_EntropySource::constructor_1(field_ptr!(this, entropy_source));
        field!(this, entropy_codes).write(Ptr::<brunsli_internal_enc_EntropyCodes>::null());
        brunsli_internal_enc_DataStream::constructor_1(field_ptr!(this, data_stream_dc));
        brunsli_internal_enc_DataStream::constructor_1(field_ptr!(this, data_stream_ac));
        Constructor::construct((field_ptr!(this, meta)), ());
        field!(this, num_contexts).write(0_usize);
        field!(this, use_legacy_context_model).write(false);
    }
}
thread_local!(
    pub static kNumDirectCodes_141: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static kBrotliQuality_142: Value<i32> = Rc::new(RefCell::new(6));
);
thread_local!(
    pub static kBrotliWindowBits_143: Value<i32> = Rc::new(RefCell::new(18));
);
pub fn EstimateAuxDataSize_144(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> usize {
    let jpg = jpg.as_pointer();
    let mut size: usize = ((((CxxVector::size(
        (field_ptr!(jpg, marker_order)).bind_lvalue_const(),
    ))
    .wrapping_add((272_usize).wrapping_mul(CxxVector::size(
        (field_ptr!(jpg, huffman_code)).bind_lvalue_const(),
    ))))
    .wrapping_add((7_usize).wrapping_mul(CxxVector::size(
        (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
    ))))
    .wrapping_add(16_usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, scan_info)).bind_lvalue_const())
        }) {
            'for_body: {
                size = {
                    ((size as u64).wrapping_add(
                        ((7_usize).wrapping_mul(CxxVector::size(
                            (field_ptr!(
                                CxxVector::element_const(
                                    (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
                                    (i)
                                ),
                                reset_points
                            ))
                            .bind_lvalue_const(),
                        )) as u64),
                    )) as usize
                };
                size = {
                    ((size as u64).wrapping_add(
                        ((7_usize).wrapping_mul(CxxVector::size(
                            (field_ptr!(
                                CxxVector::element_const(
                                    (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
                                    (i)
                                ),
                                extra_zero_runs
                            ))
                            .bind_lvalue_const(),
                        )) as u64),
                    )) as usize
                };
            }
            i.prefix_inc();
        }
    }
    let mut nsize: usize = if jpg.with(|__s| __s.has_zero_padding_bit) {
        CxxVector::size((field_ptr!(jpg, padding_bits)).bind_lvalue_const())
    } else {
        0_usize
    };
    size = { (size).wrapping_add((((nsize).wrapping_add(43_usize)) >> 3)) };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, inter_marker_data)).bind_lvalue_const())
        }) {
            'for_body: {
                size = {
                    ((size as u64).wrapping_add(
                        ((5_usize).wrapping_add(CxxVector::size(
                            (CxxVector::element_const(
                                (field_ptr!(jpg, inter_marker_data)).bind_lvalue_const(),
                                (i),
                            ))
                            .bind_lvalue_const(),
                        )) as u64),
                    )) as usize
                };
            }
            i.prefix_inc();
        }
    }
    return size;
}
pub fn GetMaximumBrunsliEncodedSize_145(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> usize {
    let jpg = jpg.as_pointer();
    let mut hdr_size: usize = ((1 << 20) as usize);
    hdr_size =
        { (hdr_size).wrapping_add(({ EstimateAuxDataSize_144(LvalueRef::bind((jpg).clone())) })) };
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::begin_const((field_ptr!(jpg, app_data)).bind_lvalue_const()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::end_const((field_ptr!(jpg, app_data)).bind_lvalue_const()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let data: Ptr<CxxVector<u8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            hdr_size = {
                ((hdr_size as u64)
                    .wrapping_add((CxxVector::size(((data).clone()).bind_lvalue_const()) as u64)))
                    as usize
            };
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::begin_const((field_ptr!(jpg, com_data)).bind_lvalue_const()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::end_const((field_ptr!(jpg, com_data)).bind_lvalue_const()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let data: Ptr<CxxVector<u8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            hdr_size = {
                ((hdr_size as u64)
                    .wrapping_add((CxxVector::size(((data).clone()).bind_lvalue_const()) as u64)))
                    as usize
            };
        }
    }
    hdr_size = {
        ((hdr_size as u64).wrapping_add(
            (CxxVector::size((field_ptr!(jpg, tail_data)).bind_lvalue_const()) as u64),
        )) as usize
    };
    let mut num_pixels: usize =
        (({ jpg.with(|__s| __s.width) } * { jpg.with(|__s| __s.height) }) as usize).wrapping_mul(
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const()),
        );
    return (((num_pixels as f64) * 1.2_f64) as usize).wrapping_add(hdr_size);
}
pub fn Base128Size_146(mut val: usize) -> usize {
    let mut size: usize = 1_usize;
    'loop_: while (val >= 128_usize) {
        'for_body: {
            size.prefix_inc();
        }
        val >>= 7;
    }
    return size;
}
pub fn EncodeBase128_147(mut val: usize, mut data: Ptr<u8>) -> usize {
    let mut len: usize = 0_usize;
    let mut __do_while = true;
    'loop_: while __do_while || (val > 0_usize) {
        __do_while = false;
        elem!(data, len.postfix_inc()).write(
            (((val & 127_usize) | ((if (val >= 128_usize) { 128 } else { 0 }) as usize)) as u8),
        );
        val >>= 7;
    }
    return len;
}
pub fn EncodeBase128Fix_148(mut val: usize, mut len: usize, mut data: Ptr<u8>) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                (data.postfix_inc()).write(
                    (((val & 127_usize)
                        | ((if ((i).wrapping_add(1_usize) < len) {
                            128
                        } else {
                            0
                        }) as usize)) as u8),
                );
                val >>= 7;
            }
            i.prefix_inc();
        }
    }
}
pub fn TransformApp0Marker_149(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: Ptr<CxxVector<u8>>,
) -> bool {
    let s = s.as_pointer();
    if (CxxVector::size(((s).clone()).bind_lvalue_const()) != 17_usize) {
        return false;
    }
    if (((CxxVector::data_const(((s).clone()).bind_lvalue_const())).to_any())
        .memcmp(&((AppData_0xe0_62.with(|v| v.decay())).to_any()), (9_usize))
        != 0)
    {
        return false;
    }
    if ((((((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (9_usize)).read())
        as i32)
        == 1)
        || (((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (9_usize)).read())
            as i32)
            == 2))
        && (((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (10_usize)).read())
            as i32)
            < 4))
        && (((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (15_usize)).read())
            as i32)
            == 0))
        && (((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (16_usize)).read())
            as i32)
            == 0)
    {
        let mut x_dens_hi: u8 =
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (11_usize)).read());
        let mut x_dens_lo: u8 =
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (12_usize)).read());
        let mut x_dens: i32 = (((x_dens_hi as i32) << 8) + (x_dens_lo as i32));
        let mut y_dens_hi: u8 =
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (13_usize)).read());
        let mut y_dens_lo: u8 =
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (14_usize)).read());
        let mut y_dens: i32 = (((y_dens_hi as i32) << 8) + (y_dens_lo as i32));
        let mut density_ix: i32 = -1_i32;
        {
            let mut k: usize = 0_usize;
            'loop_: while (k < kMaxApp0Densities_45.with(|rc| *rc.borrow())) {
                'for_body: {
                    if (x_dens
                        == (({
                            let __idx0 = (k) as usize;
                            kApp0Densities_46.with(|rc| rc.borrow()[__idx0])
                        }) as i32))
                        && (y_dens == x_dens)
                    {
                        density_ix = (k as i32);
                    }
                }
                k.prefix_inc();
            }
        }
        if (density_ix >= 0) {
            let mut app0_status: u8 = (({
                ((((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (9_usize)).read())
                    as i32)
                    - 1)
                    | (((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (10_usize))
                        .read()) as i32)
                        << 1))
            } | { (density_ix << 3) }) as u8);
            {
                temporary!(__tmp_28: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    ((out).clone()).bind_lvalue(),
                    (temporary!(
                        __tmp_28,
                        Constructor::construct((__tmp_28.as_pointer()), ((1_usize),))
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
            CxxVector::at(((out).clone()).bind_lvalue(), (0_usize)).write(app0_status);
            return true;
        }
    }
    return false;
}
pub fn TransformApp2Marker_150(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: Ptr<CxxVector<u8>>,
) -> bool {
    let s = s.as_pointer();
    if ((CxxVector::size(((s).clone()).bind_lvalue_const()) == 3161_usize)
        && (!(((CxxVector::data_const(((s).clone()).bind_lvalue_const())).to_any()).memcmp(
            &((AppData_0xe2_63.with(|v| v.decay())).to_any()),
            (84_usize),
        ) != 0)))
        && (!(((CxxVector::data_const(((s).clone()).bind_lvalue_const()).offset((85) as isize))
            .to_any())
        .memcmp(
            &((AppData_0xe2_63.with(|v| v.decay()).offset((85) as isize)).to_any()),
            ((3161 - 85) as usize),
        ) != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code.clone()),
            ((2_usize),)
        ));
        CxxVector::element((code.as_pointer()).bind_lvalue(), (0_usize)).write(128_u8);
        CxxVector::element((code.as_pointer()).bind_lvalue(), (1_usize)).write(
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (84_usize)).read()),
        );
        CopyAssignable::copy_assign(
            ((out).clone()).bind_lvalue(),
            (code.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        return true;
    }
    return false;
}
pub fn TransformApp12Marker_151(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: Ptr<CxxVector<u8>>,
) -> bool {
    let s = s.as_pointer();
    if ((CxxVector::size(((s).clone()).bind_lvalue_const()) == 18_usize)
        && (!(((CxxVector::data_const(((s).clone()).bind_lvalue_const())).to_any()).memcmp(
            &((AppData_0xec_64.with(|v| v.decay())).to_any()),
            (15_usize),
        ) != 0)))
        && (!(((CxxVector::data_const(((s).clone()).bind_lvalue_const()).offset((16) as isize))
            .to_any())
        .memcmp(
            &((AppData_0xec_64.with(|v| v.decay()).offset((16) as isize)).to_any()),
            ((18 - 16) as usize),
        ) != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code.clone()),
            ((2_usize),)
        ));
        CxxVector::element((code.as_pointer()).bind_lvalue(), (0_usize)).write(129_u8);
        CxxVector::element((code.as_pointer()).bind_lvalue(), (1_usize)).write(
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (15_usize)).read()),
        );
        CopyAssignable::copy_assign(
            ((out).clone()).bind_lvalue(),
            (code.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        return true;
    }
    return false;
}
pub fn TransformApp14Marker_152(
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut out: Ptr<CxxVector<u8>>,
) -> bool {
    let s = s.as_pointer();
    if ((CxxVector::size(((s).clone()).bind_lvalue_const()) == 15_usize)
        && (!(((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (0_usize))).to_any())
            .memcmp(
                &((AppData_0xee_65.with(|v| v.decay())).to_any()),
                (10_usize),
            )
            != 0)))
        && (!(((CxxVector::element_const(((s).clone()).bind_lvalue_const(), (11_usize))).to_any())
            .memcmp(
                &((AppData_0xee_65.with(|v| v.decay()).offset((11) as isize)).to_any()),
                ((15 - 11) as usize),
            )
            != 0))
    {
        object!(code, (CxxVector<u8>), |code| Constructor::construct(
            (code.clone()),
            ((2_usize),)
        ));
        CxxVector::element((code.as_pointer()).bind_lvalue(), (0_usize)).write(130_u8);
        CxxVector::element((code.as_pointer()).bind_lvalue(), (1_usize)).write(
            (CxxVector::element_const(((s).clone()).bind_lvalue_const(), (10_usize)).read()),
        );
        CopyAssignable::copy_assign(
            ((out).clone()).bind_lvalue(),
            (code.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        return true;
    }
    return false;
}
pub fn TransformAppMarker_153(
    __return: Ptr<CxxVector<u8>>,
    s: LvalueRef<Const<CxxVector<u8>>>,
    mut transformed_marker_count: Ptr<usize>,
) {
    let s = s.as_pointer();
    object!(out, (CxxVector<u8>), |out| Constructor::construct(
        (out.clone()),
        ()
    ));
    if ({ TransformApp0Marker_149(LvalueRef::bind((s).clone()), (out.as_pointer())) }) {
        transformed_marker_count.with_mut(|__v| __v.postfix_inc());
        Constructor::construct((__return.clone()), ((out.as_pointer()).bind_rvalue(),));
        return;
    }
    if ({ TransformApp2Marker_150(LvalueRef::bind((s).clone()), (out.as_pointer())) }) {
        transformed_marker_count.with_mut(|__v| __v.postfix_inc());
        Constructor::construct((__return.clone()), ((out.as_pointer()).bind_rvalue(),));
        return;
    }
    if ({ TransformApp12Marker_151(LvalueRef::bind((s).clone()), (out.as_pointer())) }) {
        transformed_marker_count.with_mut(|__v| __v.postfix_inc());
        Constructor::construct((__return.clone()), ((out.as_pointer()).bind_rvalue(),));
        return;
    }
    if ({ TransformApp14Marker_152(LvalueRef::bind((s).clone()), (out.as_pointer())) }) {
        transformed_marker_count.with_mut(|__v| __v.postfix_inc());
        Constructor::construct((__return.clone()), ((out.as_pointer()).bind_rvalue(),));
        return;
    }
    Constructor::construct((__return.clone()), (((s).clone()).bind_lvalue_const(),));
    return;
}
pub fn GetQuantTableId_154(
    q: LvalueRef<Const<brunsli_JPEGQuantTable>>,
    mut is_chroma: bool,
    mut dst: Ptr<u8>,
) -> i32 {
    let q = q.as_pointer();
    {
        let mut j: i32 = 0;
        'loop_: while (j < kNumStockQuantTables_47.with(|rc| *rc.borrow())) {
            'for_body: {
                let mut match_found: bool = true;
                {
                    let mut k: i32 = 0;
                    'loop_: while (match_found) && (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                        'for_body: {
                            if ({ (elem!(field_ref!(q, values).decay(), (k as usize)).read()) }
                                != {
                                    (({
                                        let __idx0 = (is_chroma) as usize;
                                        let __idx1 = (j) as usize;
                                        let __idx2 = (k) as usize;
                                        kStockQuantizationTables_48
                                            .with(|rc| rc.borrow()[__idx0][__idx1][__idx2])
                                    }) as i32)
                                })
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
    return (((kNumStockQuantTables_47.with(|rc| *rc.borrow()) as u32).wrapping_add(
        ({
            FindBestMatrix_119(
                (field_ref!(q, values).decay().offset(0_usize)),
                is_chroma,
                dst,
            )
        }),
    )) as i32);
}
pub fn EncodeVarint_155(mut n: i32, mut max_bits: i32, mut storage: Ptr<brunsli_Storage>) {
    let mut b: i32 = 0_i32;
    if !(n < (1 << max_bits)) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                215,
                Ptr::<i8>::from_string_literal(b"EncodeVarint"),
            )
        });
        'loop_: while true {}
    };
    b = 0;
    'loop_: while (n != 0) && (b < max_bits) {
        'for_body: {
            if ((b + 1) != max_bits) {
                ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
            }
            ({ WriteBits_120(1_usize, ((n & 1) as u64), (storage).clone()) });
            n >>= 1;
        }
        b.prefix_inc();
    }
    if (b < max_bits) {
        ({ WriteBits_120(1_usize, 0_u64, (storage).clone()) });
    }
}
pub fn EncodeLimitedVarint_156(
    mut bits: usize,
    mut nbits: i32,
    mut max_symbols: i32,
    mut storage: Ptr<brunsli_Storage>,
) {
    let mut mask: usize = (1_usize << nbits).wrapping_sub(1_usize);
    {
        let mut b: i32 = 0;
        'loop_: while (b < max_symbols) {
            'for_body: {
                ({ WriteBits_120(1_usize, ((bits != 0_usize) as u64), (storage).clone()) });
                if (bits == 0_usize) {
                    break 'loop_;
                }
                ({ WriteBits_120((nbits as usize), ((bits & mask) as u64), (storage).clone()) });
                bits >>= nbits;
            }
            b.prefix_inc();
        }
    }
}
pub fn EncodeQuantTables_157(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut storage: Ptr<brunsli_Storage>,
) -> bool {
    let jpg = jpg.as_pointer();
    if (CxxVector::empty((field_ptr!(jpg, quant)).bind_lvalue_const()))
        || (CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) > 4_usize)
    {
        return false;
    }
    ({
        WriteBits_120(
            2_usize,
            ((CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())).wrapping_sub(1_usize)
                as u64),
            (storage).clone(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) }) {
            'for_body: {
                let q: Ptr<brunsli_JPEGQuantTable> =
                    CxxVector::element_const((field_ptr!(jpg, quant)).bind_lvalue_const(), (i));
                {
                    let mut k: i32 = 0;
                    'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                        'for_body: {
                            let mut j: i32 = (({
                                let __idx0 = (k) as usize;
                                kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                            }) as i32);
                            if ((elem!(field_ref!(q, values).decay(), (j as usize)).read()) == 0) {
                                return false;
                            }
                        }
                        k.prefix_inc();
                    }
                }
                let quant_approx: Value<Box<[u8]>> =
                    Rc::new(RefCell::new((0..64).map(|_| 0_u8).collect::<Box<[u8]>>()));
                let mut code: i32 = ({
                    GetQuantTableId_154(
                        LvalueRef::bind((q).clone()),
                        (i > 0_usize),
                        quant_approx.decay(),
                    )
                });
                ({
                    WriteBits_120(
                        1_usize,
                        ((code >= kNumStockQuantTables_47.with(|rc| *rc.borrow())) as u64),
                        (storage).clone(),
                    )
                });
                if (code < kNumStockQuantTables_47.with(|rc| *rc.borrow())) {
                    ({ WriteBits_120(3_usize, (code as u64), (storage).clone()) });
                } else {
                    let mut q_factor: usize =
                        ((code - kNumStockQuantTables_47.with(|rc| *rc.borrow())) as usize);
                    if !(q_factor < kQFactorLimit_117.with(|rc| *rc.borrow())) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                                264,
                                Ptr::<i8>::from_string_literal(b"EncodeQuantTables"),
                            )
                        });
                        'loop_: while true {}
                    };
                    ({
                        WriteBits_120(
                            kQFactorBits_116.with(|rc| *rc.borrow()),
                            (q_factor as u64),
                            (storage).clone(),
                        )
                    });
                    let mut last_diff: i32 = 0;
                    {
                        let mut k: i32 = 0;
                        'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                            'for_body: {
                                let mut j: i32 = (({
                                    let __idx0 = (k) as usize;
                                    kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                                }) as i32);
                                let mut new_diff: i32 =
                                    ({
                                        (elem!(field_ref!(q, values).decay(), (j as usize)).read())
                                    } - { ((*quant_approx.borrow())[(j) as usize] as i32) });
                                let mut diff: i32 = (new_diff - last_diff);
                                last_diff = new_diff;
                                ({
                                    WriteBits_120(1_usize, ((diff != 0) as u64), (storage).clone())
                                });
                                if (diff != 0) {
                                    ({
                                        WriteBits_120(
                                            1_usize,
                                            ((diff < 0) as u64),
                                            (storage).clone(),
                                        )
                                    });
                                    if (diff < 0) {
                                        diff = -diff;
                                    }
                                    diff -= 1;
                                    if (diff > 65535) {
                                        return false;
                                    }
                                    ({ EncodeVarint_155(diff, 16, (storage).clone()) });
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
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                ({
                    WriteBits_120(
                        2_usize,
                        (CxxVector::element_const(
                            (field_ptr!(jpg, components)).bind_lvalue_const(),
                            (i),
                        )
                        .with(|__s| __s.quant_idx) as u64),
                        (storage).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn EncodeHuffmanCode_158(
    huff: LvalueRef<Const<brunsli_JPEGHuffmanCode>>,
    mut is_known_last: bool,
    mut storage: Ptr<brunsli_Storage>,
) -> bool {
    let huff = huff.as_pointer();
    ({
        WriteBits_120(
            2_usize,
            ((huff.with(|__s| __s.slot_id) & 15) as u64),
            (storage).clone(),
        )
    });
    ({
        WriteBits_120(
            1_usize,
            ((huff.with(|__s| __s.slot_id) >> 4) as u64),
            (storage).clone(),
        )
    });
    if !(is_known_last) {
        ({
            WriteBits_120(
                1_usize,
                (huff.with(|__s| __s.is_last) as u64),
                (storage).clone(),
            )
        });
    } else if !(huff.with(|__s| __s.is_last)) {
        return false;
    }
    let mut is_dc_table: i32 = (((huff.with(|__s| __s.slot_id) >> 4) == 0) as i32);
    let mut total_count: i32 = 0;
    let mut space: i32 = (1 << kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()));
    let mut max_len: i32 = kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow());
    let mut max_count: i32 = if (is_dc_table != 0) {
        kJpegDCAlphabetSize_9.with(|rc| *rc.borrow())
    } else {
        kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow())
    };
    let mut found_match: i32 = 0;
    let mut stock_table_idx: i32 = 0;
    if (is_dc_table != 0) {
        {
            let mut i: i32 = 0;
            'loop_: while (i < kNumStockDCHuffmanCodes_53.with(|rc| *rc.borrow()))
                && (!(found_match != 0))
            {
                'for_body: {
                    if (((field_ref!(huff, counts).decay().offset(1_usize)).to_any()).memcmp(
                        &((kStockDCHuffmanCodeCounts_54
                            .with(|v| v.decay())
                            .offset(i)
                            .decay())
                        .to_any()),
                        (::std::mem::size_of::<[i32; 16]>()),
                    ) == 0)
                        && (((field_ref!(huff, values).decay().offset(0_usize)).to_any()).memcmp(
                            &((kStockDCHuffmanCodeValues_55
                                .with(|v| v.decay())
                                .offset(i)
                                .decay())
                            .to_any()),
                            (::std::mem::size_of::<[i32; 13]>()),
                        ) == 0)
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
            'loop_: while (i < kNumStockACHuffmanCodes_56.with(|rc| *rc.borrow()))
                && (!(found_match != 0))
            {
                'for_body: {
                    if (((field_ref!(huff, counts).decay().offset(1_usize)).to_any()).memcmp(
                        &((kStockACHuffmanCodeCounts_57
                            .with(|v| v.decay())
                            .offset(i)
                            .decay())
                        .to_any()),
                        (::std::mem::size_of::<[i32; 16]>()),
                    ) == 0)
                        && (((field_ref!(huff, values).decay().offset(0_usize)).to_any()).memcmp(
                            &((kStockACHuffmanCodeValues_59
                                .with(|v| v.decay())
                                .offset(i)
                                .decay())
                            .to_any()),
                            (::std::mem::size_of::<[i32; 163]>()),
                        ) == 0)
                    {
                        found_match = 1;
                        stock_table_idx = i;
                    }
                }
                i.prefix_inc();
            }
        }
    }
    ({ WriteBits_120(1_usize, (found_match as u64), (storage).clone()) });
    if (found_match != 0) {
        ({ WriteBits_120(1_usize, (stock_table_idx as u64), (storage).clone()) });
        return true;
    }
    'loop_: while (max_len > 0)
        && ((elem!(field_ref!(huff, counts).decay(), (max_len as usize)).read()) == 0)
    {
        max_len.prefix_dec();
    }
    if ((elem!(field_ref!(huff, counts).decay(), 0_usize).read()) != 0) || (max_len == 0) {
        return false;
    }
    ({ WriteBits_120(4_usize, ((max_len - 1) as u64), (storage).clone()) });
    space -= (1 << (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) - max_len));
    {
        let mut i: i32 = 1;
        'loop_: while (i <= max_len) {
            'for_body: {
                let mut count: i32 = ({
                    (elem!(field_ref!(huff, counts).decay(), (i as usize)).read())
                } - { (if (i == max_len) { 1 } else { 0 }) });
                let mut count_limit: i32 = {
                    temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (match (
                        temporary!(__tmp_30 = Rc::new(RefCell::new((max_count - total_count)))),
                        temporary!(
                            __tmp_32 = Rc::new(RefCell::new(
                                (space >> (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) - i))
                            ))
                        ),
                    ) {
                        (__tmp_29, __tmp_31) => {
                            if LessThanComparable::is_less(
                                ((__tmp_31).clone()).clone().bind_lvalue_const(),
                                ((__tmp_29).clone()).clone().bind_lvalue_const(),
                            ) {
                                ((__tmp_31).clone())
                            } else {
                                ((__tmp_29).clone())
                            }
                        }
                    }
                    .read())
                };
                if (count > count_limit) {
                    {}
                    return false;
                }
                if (count_limit > 0) {
                    let mut nbits: i32 = (({ Log2FloorNonZero_74((count_limit as u32)) }) + 1);
                    ({ WriteBits_120((nbits as usize), (count as u64), (storage).clone()) });
                    total_count += count;
                    space -=
                        (count * (1 << (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) - i)));
                }
            }
            i.prefix_inc();
        }
    }
    if ({ (elem!(field_ref!(huff, values).decay(), (total_count as usize)).read()) } != {
        kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow())
    }) {
        return false;
    }
    object!(p, brunsli_PermutationCoder::constructor_1());
    {
        temporary!(__tmp_34: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_33,
                if (is_dc_table != 0) {
                    {
                        Constructor::construct((__tmp_33.as_pointer()), ());
                        let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                            CxxVector::end((__tmp_33.as_pointer()).bind_lvalue()),
                        ));
                        CxxVector::insert_iterators(
                            (__tmp_33.as_pointer()).bind_lvalue(),
                            ParameterObject::bind(__pos.as_pointer()),
                            (temporary!(
                                __tmp_34 =
                                    Rc::new(RefCell::new(kDefaultDCValues_60.with(|v| v.decay())))
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_35 = Rc::new(RefCell::new(
                                    (kDefaultDCValues_60.with(|v| v.decay())).to_end()
                                ))
                            ))
                            .bind_parameter_object(),
                        );
                    };
                } else {
                    {
                        Constructor::construct((__tmp_33.as_pointer()), ());
                        let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                            CxxVector::end((__tmp_33.as_pointer()).bind_lvalue()),
                        ));
                        CxxVector::insert_iterators(
                            (__tmp_33.as_pointer()).bind_lvalue(),
                            ParameterObject::bind(__pos.as_pointer()),
                            (temporary!(
                                __tmp_36 =
                                    Rc::new(RefCell::new(kDefaultACValues_61.with(|v| v.decay())))
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_37 = Rc::new(RefCell::new(
                                    (kDefaultACValues_61.with(|v| v.decay())).to_end()
                                ))
                            ))
                            .bind_parameter_object(),
                        );
                    };
                }
            );
            brunsli_PermutationCoder::Init(
                LvalueRef::bind(p.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
            )
        })
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < total_count) {
            'for_body: {
                let mut val: i32 = (elem!(field_ref!(huff, values).decay(), (i as usize)).read());
                let code: Value<i32> = Rc::new(RefCell::new(0_i32));
                let nbits: Value<i32> = Rc::new(RefCell::new(0_i32));
                if !({
                    brunsli_PermutationCoder::RemoveValue(
                        LvalueRef::bind(p.as_pointer()),
                        (val as u8),
                        (code.as_pointer()),
                        (nbits.as_pointer()),
                    )
                }) {
                    return false;
                }
                ({
                    EncodeLimitedVarint_156(
                        { ((*code.borrow()) as usize) },
                        2,
                        { (((*nbits.borrow()) + 1) >> 1) },
                        (storage).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn EncodeScanInfo_159(
    si: LvalueRef<Const<brunsli_JPEGScanInfo>>,
    mut storage: Ptr<brunsli_Storage>,
) -> bool {
    let si = si.as_pointer();
    ({ WriteBits_120(6_usize, (si.with(|__s| __s.Ss) as u64), (storage).clone()) });
    ({ WriteBits_120(6_usize, (si.with(|__s| __s.Se) as u64), (storage).clone()) });
    ({ WriteBits_120(4_usize, (si.with(|__s| __s.Ah) as u64), (storage).clone()) });
    ({ WriteBits_120(4_usize, (si.with(|__s| __s.Al) as u64), (storage).clone()) });
    ({
        WriteBits_120(
            2_usize,
            ((si.with(|__s| __s.num_components)).wrapping_sub(1_usize) as u64),
            (storage).clone(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { si.with(|__s| __s.num_components) }) {
            'for_body: {
                let csi: Ptr<brunsli_JPEGComponentScanInfo> =
                    field_ref!(si, components).decay().offset(i);
                ({
                    WriteBits_120(
                        2_usize,
                        (csi.with(|__s| __s.comp_idx) as u64),
                        (storage).clone(),
                    )
                });
                ({
                    WriteBits_120(
                        2_usize,
                        (csi.with(|__s| __s.dc_tbl_idx) as u64),
                        (storage).clone(),
                    )
                });
                ({
                    WriteBits_120(
                        2_usize,
                        (csi.with(|__s| __s.ac_tbl_idx) as u64),
                        (storage).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    let mut last_block_idx: i32 = -1_i32;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(
            CxxVector::begin_const((field_ptr!(si, reset_points)).bind_lvalue_const()),
        ));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new(CxxVector::end_const(
            (field_ptr!(si, reset_points)).bind_lvalue_const(),
        )));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let block_idx: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
            if !({ (block_idx.read()) } >= { (last_block_idx + 1) }) {
                ({
                    BrunsliDumpAndAbort_79(
                        Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                        391,
                        Ptr::<i8>::from_string_literal(b"EncodeScanInfo"),
                    )
                });
                'loop_: while true {}
            };
            ({
                EncodeVarint_155(
                    (({ (block_idx.read()) } - { last_block_idx }) - 1),
                    28,
                    (storage).clone(),
                )
            });
            last_block_idx = (block_idx.read());
        }
    }
    ({ WriteBits_120(1_usize, 0_u64, (storage).clone()) });
    last_block_idx = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(si, extra_zero_runs)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut block_idx: i32 = CxxVector::element_const(
                    (field_ptr!(si, extra_zero_runs)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.block_idx);
                let mut num: i32 = CxxVector::element_const(
                    (field_ptr!(si, extra_zero_runs)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.num_extra_zero_runs);
                if !(block_idx >= last_block_idx) {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                            401,
                            Ptr::<i8>::from_string_literal(b"EncodeScanInfo"),
                        )
                    });
                    'loop_: while true {}
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while (j < num) {
                        'for_body: {
                            ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
                            ({
                                EncodeVarint_155(
                                    (block_idx - last_block_idx),
                                    28,
                                    (storage).clone(),
                                )
                            });
                            last_block_idx = block_idx;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    ({ WriteBits_120(1_usize, 0_u64, (storage).clone()) });
    return true;
}
pub fn MatchComponentIds_160(comps: LvalueRef<Const<CxxVector<brunsli_JPEGComponent>>>) -> i32 {
    let comps = comps.as_pointer();
    if (CxxVector::size(((comps).clone()).bind_lvalue_const()) == 1_usize)
        && (CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.id)
            == 1)
    {
        return kComponentIdsGray_50.with(|rc| *rc.borrow());
    }
    if (CxxVector::size(((comps).clone()).bind_lvalue_const()) == 3_usize) {
        if ((CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.id)
            == 1)
            && (CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (1_usize))
                .with(|__s| __s.id)
                == 2))
            && (CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (2_usize))
                .with(|__s| __s.id)
                == 3)
        {
            return kComponentIds123_49.with(|rc| *rc.borrow());
        } else if ((CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.id)
            == (('R' as i8) as i32))
            && (CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (1_usize))
                .with(|__s| __s.id)
                == (('G' as i8) as i32)))
            && (CxxVector::element_const(((comps).clone()).bind_lvalue_const(), (2_usize))
                .with(|__s| __s.id)
                == (('B' as i8) as i32))
        {
            return kComponentIdsRGB_51.with(|rc| *rc.borrow());
        }
    }
    return kComponentIdsCustom_52.with(|rc| *rc.borrow());
}
pub fn JumpToByteBoundary_161(mut storage: Ptr<brunsli_Storage>) {
    let mut nbits: i32 = ((storage.with(|__s| __s.pos) & 7_usize) as i32);
    if (nbits > 0) {
        ({ WriteBits_120(((8 - nbits) as usize), 0_u64, (storage).clone()) });
    }
}
pub fn EncodeAuxData_162(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut storage: Ptr<brunsli_Storage>,
) -> bool {
    let jpg = jpg.as_pointer();
    if (CxxVector::empty((field_ptr!(jpg, marker_order)).bind_lvalue_const()))
        || (((CxxVector::back_const((field_ptr!(jpg, marker_order)).bind_lvalue_const()).read())
            as i32)
            != 217)
    {
        return false;
    }
    let mut have_dri: bool = false;
    let mut num_scans: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, marker_order)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut marker: u8 = (CxxVector::element_const(
                    (field_ptr!(jpg, marker_order)).bind_lvalue_const(),
                    (i),
                )
                .read());
                if ((marker as i32) < 192) {
                    return false;
                }
                ({ WriteBits_120(6_usize, (((marker as i32) - 192) as u64), (storage).clone()) });
                if ((marker as i32) == 221) {
                    have_dri = true;
                }
                if ((marker as i32) == 218) {
                    num_scans.prefix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    if have_dri {
        ({
            WriteBits_120(
                16_usize,
                (jpg.with(|__s| __s.restart_interval) as u64),
                (storage).clone(),
            )
        });
    }
    if !({ CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const()) } < {
        (kMaxDHTMarkers_10.with(|rc| *rc.borrow()) as usize)
    }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                453,
                Ptr::<i8>::from_string_literal(b"EncodeAuxData"),
            )
        });
        'loop_: while true {}
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut is_known_last: bool = ({ ((i).wrapping_add(1_usize)) } == {
                    CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const())
                });
                ({ WriteBits_120(1_usize, (is_known_last as u64), (storage).clone()) });
                if !({
                    EncodeHuffmanCode_158(
                        LvalueRef::bind(CxxVector::element_const(
                            (field_ptr!(jpg, huffman_code)).bind_lvalue_const(),
                            (i),
                        )),
                        is_known_last,
                        (storage).clone(),
                    )
                }) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    if ({ num_scans } != { CxxVector::size((field_ptr!(jpg, scan_info)).bind_lvalue_const()) }) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, scan_info)).bind_lvalue_const())
        }) {
            'for_body: {
                if !({
                    EncodeScanInfo_159(
                        LvalueRef::bind(CxxVector::element_const(
                            (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
                            (i),
                        )),
                        (storage).clone(),
                    )
                }) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    ({
        WriteBits_120(
            2_usize,
            ((CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())).wrapping_sub(1_usize)
                as u64),
            (storage).clone(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) }) {
            'for_body: {
                ({
                    WriteBits_120(
                        2_usize,
                        (CxxVector::element_const((field_ptr!(jpg, quant)).bind_lvalue_const(), (i))
                            .with(|__s| __s.index) as u64),
                        (storage).clone(),
                    )
                });
                if ({ i } != {
                    (CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()))
                        .wrapping_sub(1_usize)
                }) {
                    ({
                        WriteBits_120(
                            1_usize,
                            (CxxVector::element_const(
                                (field_ptr!(jpg, quant)).bind_lvalue_const(),
                                (i),
                            )
                            .with(|__s| __s.is_last) as u64),
                            (storage).clone(),
                        )
                    });
                } else if !(CxxVector::element_const(
                    (field_ptr!(jpg, quant)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.is_last))
                {
                    return false;
                }
                ({
                    WriteBits_120(
                        4_usize,
                        (CxxVector::element_const((field_ptr!(jpg, quant)).bind_lvalue_const(), (i))
                            .with(|__s| __s.precision) as u64),
                        (storage).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    let mut comp_ids: i32 =
        ({ MatchComponentIds_160(LvalueRef::bind(field_ptr!(jpg, components))) });
    ({ WriteBits_120(2_usize, (comp_ids as u64), (storage).clone()) });
    if (comp_ids == kComponentIdsCustom_52.with(|rc| *rc.borrow())) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
            }) {
                'for_body: {
                    ({
                        WriteBits_120(
                            8_usize,
                            (CxxVector::element_const(
                                (field_ptr!(jpg, components)).bind_lvalue_const(),
                                (i),
                            )
                            .with(|__s| __s.id) as u64),
                            (storage).clone(),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    let mut nsize: usize = if jpg.with(|__s| __s.has_zero_padding_bit) {
        CxxVector::size((field_ptr!(jpg, padding_bits)).bind_lvalue_const())
    } else {
        0_usize
    };
    if ({ nsize } > { (({ PaddingBitsLimit_17(LvalueRef::bind((jpg).clone())) }) as usize) }) {
        return false;
    }
    ({ EncodeLimitedVarint_156(nsize, 8, 4, (storage).clone()) });
    if (nsize > 0_usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < nsize) {
                'for_body: {
                    ({
                        WriteBits_120(
                            1_usize,
                            ((CxxVector::element_const(
                                (field_ptr!(jpg, padding_bits)).bind_lvalue_const(),
                                (i),
                            )
                            .read()) as u64),
                            (storage).clone(),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    ({ JumpToByteBoundary_161((storage).clone()) });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, inter_marker_data)).bind_lvalue_const())
        }) {
            'for_body: {
                let s: Ptr<CxxVector<u8>> = CxxVector::element_const(
                    (field_ptr!(jpg, inter_marker_data)).bind_lvalue_const(),
                    (i),
                );
                let buffer: Value<Box<[u8]>> =
                    Rc::new(RefCell::new((0..10).map(|_| 0_u8).collect::<Box<[u8]>>()));
                let mut len: usize = ({
                    EncodeBase128_147(
                        CxxVector::size(((s).clone()).bind_lvalue_const()),
                        buffer.decay(),
                    )
                });
                ({
                    brunsli_Storage::AppendBytes(
                        LvalueRef::bind((storage).clone()),
                        buffer.decay(),
                        len,
                    )
                });
                ({
                    brunsli_Storage::AppendBytes(
                        LvalueRef::bind((storage).clone()),
                        CxxVector::data_const(((s).clone()).bind_lvalue_const()),
                        CxxVector::size(((s).clone()).bind_lvalue_const()),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    return true;
}
impl brunsli_internal_enc_Histogram {}
impl brunsli_internal_enc_Histogram {
    pub fn Clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut __tmp_38 = { (array_field_ptr!(this, data_)).to_any() };
            (__tmp_38).memset((0) as u8, (::std::mem::size_of::<[i32; 18]>()));
            ((__tmp_38).clone())
        };
        field!(this, total_count_).write(0);
    }
}
impl brunsli_internal_enc_Histogram {
    pub fn AddHistogram(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<brunsli_internal_enc_Histogram>>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while (i < 18) {
                'for_body: {
                    {
                        let __rhs = (array_elem!(other, data_, i).read());
                        array_elem!(this, data_, i).with_mut(|__v| *__v = *__v + __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            let __rhs = other.with(|__s| __s.total_count_);
            field!(this, total_count_).with_mut(|__v| *__v = *__v + __rhs)
        };
    }
}
impl brunsli_internal_enc_Histogram {
    pub fn Add(this: LvalueRef<Self>, mut val: usize) {
        let this = this.as_pointer();
        if !(val < 18_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                    522,
                    Ptr::<i8>::from_string_literal(b"Add"),
                )
            });
            'loop_: while true {}
        };
        array_elem!(this, data_, val).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, total_count_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
impl brunsli_internal_enc_Histogram {
    pub fn Merge(this: LvalueRef<Self>, other: LvalueRef<Const<brunsli_internal_enc_Histogram>>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (other.with(|__s| __s.total_count_) == 0) {
            return;
        }
        {
            let __rhs = other.with(|__s| __s.total_count_);
            field!(this, total_count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < 18_usize) {
                'for_body: {
                    {
                        let __rhs = (array_elem!(other, data_, i).read());
                        array_elem!(this, data_, i).with_mut(|__v| *__v = *__v + __rhs)
                    };
                }
                i.prefix_inc();
            }
        }
    }
}
pub fn ComputeCoeffOrder_163(num_zeros: LvalueRef<Const<Box<[i32]>>>, mut order: Ptr<u32>) {
    let num_zeros = num_zeros.as_pointer();
    object!(
        pos_and_val,
        (CxxVector<(Value<i32>, Value<i32>)>),
        |pos_and_val| Constructor::construct(
            (pos_and_val.clone()),
            ((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),)
        )
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                (*(*CxxVector::element((pos_and_val.as_pointer()).bind_lvalue(), (i as usize))
                    .upgrade()
                    .deref())
                .0
                .borrow_mut()) = i;
                (*(*CxxVector::element((pos_and_val.as_pointer()).bind_lvalue(), (i as usize))
                    .upgrade()
                    .deref())
                .1
                .borrow_mut()) = (elem!(
                    num_zeros.decay(),
                    (({
                        let __idx0 = (i) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    }) as usize)
                )
                .read());
            }
            i.prefix_inc();
        }
    }
    stable_sort(
        ((Rc::new(RefCell::new(CxxVector::begin(
            (pos_and_val.as_pointer()).bind_lvalue(),
        ))))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(CxxVector::end(
            (pos_and_val.as_pointer()).bind_lvalue(),
        ))))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(
                LvalueRef<Const<(Value<i32>, Value<i32>)>>,
                LvalueRef<Const<(Value<i32>, Value<i32>)>>,
            ) -> bool,
        >::new(
            |a: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
             b: LvalueRef<Const<(Value<i32>, Value<i32>)>>|
             -> bool {
                {
                    let a = a.as_pointer();
                    let b = b.as_pointer();
                    return ({ (*(*a.upgrade().deref()).1.borrow()) } < {
                        (*(*b.upgrade().deref()).1.borrow())
                    });
                }
            },
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
            'for_body: {
                let __rhs = ({
                    let __idx0 =
                        (*(*CxxVector::element((pos_and_val.as_pointer()).bind_lvalue(), (i))
                            .upgrade()
                            .deref())
                        .0
                        .borrow()) as usize;
                    kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                });
                elem!(order, i).write(__rhs);
            }
            i.prefix_inc();
        }
    }
}
impl brunsli_internal_enc_EntropySource {
    pub fn Resize(this: LvalueRef<Self>, mut num_bands: usize) {
        let this = this.as_pointer();
        field!(this, num_bands_).write(num_bands);
        CxxVector::resize(
            (field_ptr!(this, histograms_)).bind_lvalue(),
            ((num_bands).wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow()))),
        );
    }
}
impl brunsli_internal_enc_EntropySource {
    pub fn AddCode(this: LvalueRef<Self>, mut code: usize, mut histo_ix: usize) {
        let this = this.as_pointer();
        ({
            brunsli_internal_enc_Histogram::Add(
                LvalueRef::bind(CxxVector::element(
                    (field_ptr!(this, histograms_)).bind_lvalue(),
                    (histo_ix),
                )),
                code,
            )
        });
    }
}
impl brunsli_internal_enc_EntropySource {
    pub fn Finish(
        this: LvalueRef<Self>,
        __return: Ptr<Option<Value<brunsli_internal_enc_EntropyCodes>>>,
        offsets: LvalueRef<Const<CxxVector<u64>>>,
    ) {
        let this = this.as_pointer();
        let offsets = offsets.as_pointer();
        object!(
            histograms,
            (CxxVector<brunsli_internal_enc_Histogram>),
            |histograms| Constructor::construct((histograms.clone()), ())
        );
        Swappable::swap(
            (histograms.as_pointer()).bind_lvalue(),
            (field_ptr!(this, histograms_)).bind_lvalue(),
        );
        __return.write(
            ({
                let __p = Ptr::alloc(<brunsli_internal_enc_EntropyCodes>::zero_init());
                brunsli_internal_enc_EntropyCodes::constructor_1(
                    __p.clone(),
                    LvalueRef::bind(histograms.as_pointer()),
                    this.with(|__s| __s.num_bands_),
                    LvalueRef::bind((offsets).clone()),
                );
                __p
            })
            .to_owned_opt(),
        );
        return;
    }
}
impl brunsli_internal_enc_EntropySource {
    pub fn Merge(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<brunsli_internal_enc_EntropySource>>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if !({ CxxVector::size((field_ptr!(this, histograms_)).bind_lvalue_const()) } >= {
            CxxVector::size((field_ptr!(other, histograms_)).bind_lvalue_const())
        }) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                    568,
                    Ptr::<i8>::from_string_literal(b"Merge"),
                )
            });
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                CxxVector::size((field_ptr!(other, histograms_)).bind_lvalue_const())
            }) {
                'for_body: {
                    ({
                        brunsli_internal_enc_Histogram::Merge(
                            LvalueRef::bind(CxxVector::element(
                                (field_ptr!(this, histograms_)).bind_lvalue(),
                                (i),
                            )),
                            LvalueRef::bind(CxxVector::element_const(
                                (field_ptr!(other, histograms_)).bind_lvalue_const(),
                                (i),
                            )),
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
    pub fn EncodeContextMap(this: LvalueRef<Const<Self>>, mut storage: Ptr<brunsli_Storage>) {
        let this = this.as_pointer();
        ({
            EncodeContextMap_164(
                LvalueRef::bind(field_ptr!(this, context_map_)),
                CxxVector::size((field_ptr!(this, clustered_)).bind_lvalue_const()),
                (storage).clone(),
            )
        });
    }
}
impl brunsli_internal_enc_EntropyCodes {
    pub fn BuildAndStoreEntropyCodes(this: LvalueRef<Self>, mut storage: Ptr<brunsli_Storage>) {
        let this = this.as_pointer();
        CxxVector::resize(
            (field_ptr!(this, ans_tables_)).bind_lvalue(),
            (CxxVector::size((field_ptr!(this, clustered_)).bind_lvalue_const())),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < CxxVector::size((field_ptr!(this, clustered_)).bind_lvalue_const()))
            {
                'for_body: {
                    ({
                        BuildAndStoreANSEncodingData_123(
                            (array_field_ptr!(
                                CxxVector::element(
                                    (field_ptr!(this, clustered_)).bind_lvalue(),
                                    (i)
                                ),
                                data_
                            )
                            .offset((0) as isize)),
                            (CxxVector::element(
                                (field_ptr!(this, ans_tables_)).bind_lvalue(),
                                (i),
                            )),
                            (storage).clone(),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
}
impl brunsli_internal_enc_EntropyCodes {
    pub fn GetANSTable(this: LvalueRef<Const<Self>>, mut context: i32) -> Ptr<brunsli_ANSTable> {
        let this = this.as_pointer();
        let mut entropy_ix: i32 = ((CxxVector::element_const(
            (field_ptr!(this, context_map_)).bind_lvalue_const(),
            (context as usize),
        )
        .read()) as i32);
        return (CxxVector::element_const(
            (field_ptr!(this, ans_tables_)).bind_lvalue_const(),
            (entropy_ix as usize),
        ));
    }
}
impl brunsli_internal_enc_DataStream {}
impl brunsli_internal_enc_DataStream {
    pub fn Resize(this: LvalueRef<Self>, mut max_num_code_words: usize) {
        let this = this.as_pointer();
        CxxVector::resize(
            (field_ptr!(this, code_words_)).bind_lvalue(),
            (max_num_code_words),
        );
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn ResizeForBlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((this.with(|__s| __s.pos_) as usize)
            .wrapping_add(kSlackForOneBlock_140.with(|rc| *rc.borrow()))
            > CxxVector::size((field_ptr!(this, code_words_)).bind_lvalue_const()))
        {
            let mut new_size: usize = ((kGrowMult_165.with(|rc| *rc.borrow())
                * ((CxxVector::capacity((field_ptr!(this, code_words_)).bind_lvalue_const()))
                    as f64)) as usize)
                .wrapping_add(kSlackForOneBlock_140.with(|rc| *rc.borrow()));
            CxxVector::resize((field_ptr!(this, code_words_)).bind_lvalue(), (new_size));
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn AddCode(
        this: LvalueRef<Self>,
        mut code: usize,
        mut band: usize,
        mut context: usize,
        mut s: Ptr<brunsli_internal_enc_EntropySource>,
    ) {
        let this = this.as_pointer();
        let mut histo_ix: usize = ((band)
            .wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow())))
        .wrapping_add(context);
        let mut word: brunsli_internal_enc_DataStream_CodeWord =
            <brunsli_internal_enc_DataStream_CodeWord>::default();
        word.context = (histo_ix as u32);
        word.code = ((code as u32) as u8);
        word.nbits = 0_u8;
        word.value = 0_u16;
        if !((this.with(|__s| __s.pos_) as usize)
            < CxxVector::size((field_ptr!(this, code_words_)).bind_lvalue_const()))
        {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                    631,
                    Ptr::<i8>::from_string_literal(b"AddCode"),
                )
            });
            'loop_: while true {}
        };
        CxxVector::element(
            (field_ptr!(this, code_words_)).bind_lvalue(),
            (field!(this, pos_).with_mut(|__v| __v.postfix_inc()) as usize),
        )
        .write(word);
        ({
            brunsli_internal_enc_EntropySource::AddCode(
                LvalueRef::bind((s).clone()),
                code,
                histo_ix,
            )
        });
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn AddBits(this: LvalueRef<Self>, mut nbits: i32, mut bits: i32) {
        let this = this.as_pointer();
        {
            let __rhs = ((bits << this.with(|__s| __s.bw_bitpos_)) as u32);
            field!(this, bw_val_).with_mut(|__v| *__v = *__v | __rhs)
        };
        {
            field!(this, bw_bitpos_).with_mut(|__v| *__v = *__v + nbits)
        };
        if (this.with(|__s| __s.bw_bitpos_) > 16) {
            let mut word: brunsli_internal_enc_DataStream_CodeWord =
                <brunsli_internal_enc_DataStream_CodeWord>::default();
            word.context = 0_u32;
            word.code = 0_u8;
            word.nbits = 16_u8;
            word.value = ((this.with(|__s| __s.bw_val_) & 65535_u32) as u16);
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.bw_pos_) as usize),
            )
            .write(word);
            field!(this, bw_pos_).write(this.with(|__s| __s.pos_));
            field!(this, pos_).with_mut(|__v| {
                __v.prefix_inc();
            });
            {
                field!(this, bw_val_).with_mut(|__v| *__v = *__v >> 16)
            };
            {
                field!(this, bw_bitpos_).with_mut(|__v| *__v = *__v - 16)
            };
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn FlushArithmeticCoder(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.ac_pos0_) as usize)
            ),
            value
        )
        .write(((this.with(|__s| __s.high_) >> 16) as u16));
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.ac_pos1_) as usize)
            ),
            value
        )
        .write(((this.with(|__s| __s.high_) & 65535_u32) as u16));
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.ac_pos0_) as usize)
            ),
            nbits
        )
        .write(16_u8);
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.ac_pos1_) as usize)
            ),
            nbits
        )
        .write(16_u8);
        field!(this, low_).write(0_u32);
        field!(this, high_).write((!0 as u32));
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn FlushBitWriter(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.bw_pos_) as usize)
            ),
            nbits
        )
        .write(16_u8);
        field!(
            CxxVector::element(
                (field_ptr!(this, code_words_)).bind_lvalue(),
                (this.with(|__s| __s.bw_pos_) as usize)
            ),
            value
        )
        .write(((this.with(|__s| __s.bw_val_) & 65535_u32) as u16));
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn AddBit(this: LvalueRef<Self>, mut p: Ptr<brunsli_Prob>, mut bit: i32) {
        let this = this.as_pointer();
        let mut prob: u8 = ({ brunsli_Prob::get_proba(LvalueRef::bind((p).clone())) });
        ({ brunsli_Prob::Add(LvalueRef::bind((p).clone()), bit) });
        let mut diff: u32 = (this.with(|__s| __s.high_)).wrapping_sub(this.with(|__s| __s.low_));
        let mut split: u32 = (((this.with(|__s| __s.low_) as u64)
            .wrapping_add((((diff as u64).wrapping_mul((prob as u64))) >> 8)))
            as u32);
        if (bit != 0) {
            field!(this, low_).write((split).wrapping_add(1_u32));
        } else {
            field!(this, high_).write(split);
        }
        if (((this.with(|__s| __s.low_) ^ this.with(|__s| __s.high_)) >> 16) == 0_u32) {
            field!(
                CxxVector::element(
                    (field_ptr!(this, code_words_)).bind_lvalue(),
                    (this.with(|__s| __s.ac_pos0_) as usize)
                ),
                value
            )
            .write(((this.with(|__s| __s.high_) >> 16) as u16));
            field!(
                CxxVector::element(
                    (field_ptr!(this, code_words_)).bind_lvalue(),
                    (this.with(|__s| __s.ac_pos0_) as usize)
                ),
                nbits
            )
            .write(16_u8);
            field!(this, ac_pos0_).write(this.with(|__s| __s.ac_pos1_));
            field!(this, ac_pos1_).write(this.with(|__s| __s.pos_));
            field!(this, pos_).with_mut(|__v| {
                __v.prefix_inc();
            });
            {
                field!(this, low_).with_mut(|__v| *__v = *__v << 16)
            };
            {
                field!(this, high_).with_mut(|__v| *__v = *__v << 16)
            };
            {
                field!(this, high_).with_mut(|__v| *__v = *__v | 65535_u32)
            };
        }
    }
}
impl brunsli_internal_enc_DataStream {
    pub fn EncodeCodeWords(
        this: LvalueRef<Self>,
        mut s: Ptr<brunsli_internal_enc_EntropyCodes>,
        mut storage: Ptr<brunsli_Storage>,
    ) {
        let this = this.as_pointer();
        ({ brunsli_internal_enc_DataStream::FlushBitWriter(LvalueRef::bind(this.clone())) });
        ({ brunsli_internal_enc_DataStream::FlushArithmeticCoder(LvalueRef::bind(this.clone())) });
        let ans: Value<brunsli_ANSCoder> = Rc::new(RefCell::new(<brunsli_ANSCoder>::default()));
        {
            let mut i: i32 = (this.with(|__s| __s.pos_) - 1);
            'loop_: while (i >= 0) {
                'for_body: {
                    let mut word: Ptr<brunsli_internal_enc_DataStream_CodeWord> =
                        (CxxVector::element(
                            (field_ptr!(this, code_words_)).bind_lvalue(),
                            (i as usize),
                        ));
                    if ((word.with(|__s| __s.nbits) as i32) == 0) {
                        let mut info: brunsli_ANSEncSymbolInfo = array_elem!(
                            ({
                                brunsli_internal_enc_EntropyCodes::GetANSTable(
                                    LvalueRef::bind((s).clone()),
                                    (word.with(|__s| __s.context) as i32),
                                )
                            }),
                            info_,
                            word.with(|__s| __s.code)
                        )
                        .read();
                        let __rhs = (({
                            brunsli_ANSCoder::PutSymbol(
                                LvalueRef::bind(ans.as_pointer()),
                                info,
                                (field_ptr!(word, nbits)),
                            )
                        }) as u16);
                        field!(word, value).write(__rhs);
                    }
                }
                i.prefix_dec();
            }
        }
        let mut state: u32 = ({ brunsli_ANSCoder::GetState(LvalueRef::bind(ans.as_pointer())) });
        let mut out: Ptr<u16> = storage
            .with(|__s| __s.data.clone())
            .reinterpret_cast::<u16>();
        let mut out_start: Ptr<u16> = (out).clone();
        ({ BrunsliUnalignedWrite16_67((out.postfix_inc()).to_any(), ((state >> 16) as u16)) });
        ({ BrunsliUnalignedWrite16_67((out.postfix_inc()).to_any(), (state as u16)) });
        {
            let mut i: i32 = 0;
            'loop_: while (i < this.with(|__s| __s.pos_)) {
                'for_body: {
                    let word: Ptr<brunsli_internal_enc_DataStream_CodeWord> = CxxVector::element(
                        (field_ptr!(this, code_words_)).bind_lvalue(),
                        (i as usize),
                    );
                    if (word.with(|__s| __s.nbits) != 0) {
                        ({
                            BrunsliUnalignedWrite16_67(
                                (out.postfix_inc()).to_any(),
                                word.with(|__s| __s.value),
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
        field!(storage, pos).write({
            (storage.with(|__s| __s.pos))
                .wrapping_add((((((out).clone() - (out_start).clone()) as i64) * 16_i64) as usize))
        });
    }
}
pub fn EncodeNumNonzeros_166(
    mut val: usize,
    mut p: Ptr<brunsli_Prob>,
    mut data_stream: Ptr<brunsli_internal_enc_DataStream>,
) {
    if !(val < ((1_u32 << kNumNonZeroBits_84.with(|rc| *rc.borrow())) as usize)) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                719,
                Ptr::<i8>::from_string_literal(b"EncodeNumNonzeros"),
            )
        });
        'loop_: while true {}
    };
    let mut bst: Ptr<brunsli_Prob> = p.offset(-((1) as isize));
    let mut ctx: usize = 1_usize;
    {
        let mut mask: usize =
            ((1 << ((kNumNonZeroBits_84.with(|rc| *rc.borrow())).wrapping_sub(1_usize))) as usize);
        'loop_: while (mask != 0_usize) {
            'for_body: {
                let mut bit: i32 = (((val & mask) != 0_usize) as i32);
                ({
                    brunsli_internal_enc_DataStream::AddBit(
                        LvalueRef::bind((data_stream).clone()),
                        bst.offset((ctx) as isize),
                        bit,
                    )
                });
                ctx = ((2_usize).wrapping_mul(ctx)).wrapping_add((bit as usize));
            }
            mask >>= 1;
        }
    }
}
pub fn CollectAllCoeffs_167(mut coeffs: Ptr<i16>) -> i16 {
    let mut all_coeffs: i16 = 0_i16;
    {
        let mut k: i32 = 1;
        'loop_: while ((all_coeffs as i32) == 0) && (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                all_coeffs = { ((all_coeffs as i32) | ((elem!(coeffs, k).read()) as i32)) as i16 };
            }
            k.prefix_inc();
        }
    }
    return all_coeffs;
}
pub fn EncodeCoeffOrder_168(
    mut order: Ptr<u32>,
    mut data_stream: Ptr<brunsli_internal_enc_DataStream>,
) {
    let order_zigzag: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_u32).collect::<Box<[u32]>>()));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
            'for_body: {
                (*order_zigzag.borrow_mut())[(i) as usize] = ({
                    let __idx0 = (elem!(order, i).read()) as usize;
                    kJPEGZigZagOrder_14.with(|rc| rc.borrow()[__idx0])
                });
            }
            i.prefix_inc();
        }
    }
    let lehmer: Value<Box<[u32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_u32).collect::<Box<[u32]>>()));
    ({
        ComputeLehmerCode_112(
            order_zigzag.decay(),
            (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),
            lehmer.decay(),
        )
    });
    let mut tail: i32 = (kDCTBlockSize_3.with(|rc| *rc.borrow()) - 1);
    'loop_: while (tail >= 1) && ((*lehmer.borrow())[(tail) as usize] == 0_u32) {
        tail.prefix_dec();
    }
    {
        let mut i: i32 = 1;
        'loop_: while (i <= tail) {
            'for_body: {
                (*lehmer.borrow_mut())[(i) as usize].prefix_inc();
            }
            i.prefix_inc();
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                let mut start: i32 = if (i > 0) { i } else { 1 };
                let mut end: i32 = (i + kSpan_169.with(|rc| *rc.borrow()));
                let mut has_non_zero: i32 = 0;
                {
                    let mut j: i32 = start;
                    'loop_: while (j < end) {
                        'for_body: {
                            has_non_zero = {
                                ((has_non_zero as u32) | (*lehmer.borrow())[(j) as usize]) as i32
                            };
                        }
                        j.prefix_inc();
                    }
                }
                if !(has_non_zero != 0) {
                    ({
                        brunsli_internal_enc_DataStream::AddBits(
                            LvalueRef::bind((data_stream).clone()),
                            1,
                            0,
                        )
                    });
                    break 'for_body;
                } else {
                    ({
                        brunsli_internal_enc_DataStream::AddBits(
                            LvalueRef::bind((data_stream).clone()),
                            1,
                            1,
                        )
                    });
                }
                {
                    let mut j: i32 = start;
                    'loop_: while (j < end) {
                        'for_body: {
                            let mut v: i32 = 0_i32;
                            if !((*lehmer.borrow())[(j) as usize]
                                <= (kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32))
                            {
                                ({
                                    BrunsliDumpAndAbort_79(
                                        Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                                        769,
                                        Ptr::<i8>::from_string_literal(b"EncodeCoeffOrder"),
                                    )
                                });
                                'loop_: while true {}
                            };
                            v = ((*lehmer.borrow())[(j) as usize] as i32);
                            'loop_: while (v >= 7) {
                                'for_body: {
                                    ({
                                        brunsli_internal_enc_DataStream::AddBits(
                                            LvalueRef::bind((data_stream).clone()),
                                            3,
                                            7,
                                        )
                                    });
                                }
                                v -= 7;
                            }
                            ({
                                brunsli_internal_enc_DataStream::AddBits(
                                    LvalueRef::bind((data_stream).clone()),
                                    3,
                                    v,
                                )
                            });
                        }
                        j.prefix_inc();
                    }
                }
            }
            i += kSpan_169.with(|rc| *rc.borrow());
        }
    }
}
pub fn FrameTypeCode_170(jpg: LvalueRef<Const<brunsli_JPEGData>>) -> u32 {
    let jpg = jpg.as_pointer();
    let mut code: u32 = 0_u32;
    let mut shift: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) && (i < 4_usize)
        {
            'for_body: {
                let mut h_samp: u32 = ((CxxVector::element_const(
                    (field_ptr!(jpg, components)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.h_samp_factor)
                    - 1) as u32);
                let mut v_samp: u32 = ((CxxVector::element_const(
                    (field_ptr!(jpg, components)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.v_samp_factor)
                    - 1) as u32);
                code |= ((h_samp << (shift + 4)) | (v_samp << shift));
                shift += 8;
            }
            i.prefix_inc();
        }
    }
    return code;
}
pub fn EncodeSignature_171(mut len: usize, mut data: Ptr<u8>, mut pos: Ptr<usize>) -> bool {
    if (len < kBrunsliSignatureSize_43.with(|rc| *rc.borrow()))
        || ({ (pos.read()) } > {
            (len).wrapping_sub(kBrunsliSignatureSize_43.with(|rc| *rc.borrow()))
        })
    {
        return false;
    }
    {
        let mut __tmp_39 = { (data.offset((pos.read()) as isize)).to_any() };
        (__tmp_39).memcpy(
            &((kBrunsliSignature_44.with(|v| v.decay())).to_any()),
            (kBrunsliSignatureSize_43.with(|rc| *rc.borrow())),
        );
        ((__tmp_39).clone())
    };
    pos.write({ (pos.read()).wrapping_add(kBrunsliSignatureSize_43.with(|rc| *rc.borrow())) });
    return true;
}
pub fn EncodeValue_172(mut tag: u8, mut value: usize, mut data: Ptr<u8>, mut pos: Ptr<usize>) {
    let __rhs = ({ ValueMarker_28(tag) });
    elem!(data, pos.with_mut(|__v| __v.postfix_inc())).write(__rhs);
    {
        let __tmp_40 = ({ EncodeBase128_147(value, data.offset((pos.read()) as isize)) });
        pos.write({ (pos.read()).wrapping_add(__tmp_40) })
    };
}
pub fn EncodeHeader_173(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut version: usize = (jpg.with(|__s| __s.version) as usize);
    let mut is_fallback: bool =
        ((version & 1_usize) == (kFallbackVersion_2.with(|rc| *rc.borrow()) as usize));
    if (is_fallback) && (version != (kFallbackVersion_2.with(|rc| *rc.borrow()) as usize)) {
        return false;
    }
    if (((!(is_fallback))
        && ((jpg.with(|__s| __s.width) == 0) || (jpg.with(|__s| __s.height) == 0)))
        || (CxxVector::empty((field_ptr!(jpg, components)).bind_lvalue_const())))
        || ({ CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const()) } > {
            (kMaxComponents_4.with(|rc| *rc.borrow()) as usize)
        })
    {
        return false;
    }
    if ((version & (!7_u32 as usize)) != 0) {
        return false;
    }
    let mut version_comp: usize = (({
        (((CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const()))
            .wrapping_sub(1_usize)) as u64)
    } | { ((version << 2) as u64) }) as usize);
    let mut subsampling: usize = (({ FrameTypeCode_170(LvalueRef::bind((jpg).clone())) }) as usize);
    let pos: Value<usize> = Rc::new(RefCell::new(0_usize));
    ({
        EncodeValue_172(
            kBrunsliHeaderWidthTag_39.with(|rc| *rc.borrow()),
            (jpg.with(|__s| __s.width) as usize),
            (data).clone(),
            (pos.as_pointer()),
        )
    });
    ({
        EncodeValue_172(
            kBrunsliHeaderHeightTag_40.with(|rc| *rc.borrow()),
            (jpg.with(|__s| __s.height) as usize),
            (data).clone(),
            (pos.as_pointer()),
        )
    });
    ({
        EncodeValue_172(
            kBrunsliHeaderVersionCompTag_41.with(|rc| *rc.borrow()),
            version_comp,
            (data).clone(),
            (pos.as_pointer()),
        )
    });
    ({
        EncodeValue_172(
            kBrunsliHeaderSubsamplingTag_42.with(|rc| *rc.borrow()),
            subsampling,
            (data).clone(),
            (pos.as_pointer()),
        )
    });
    len.write({ (*pos.borrow()) });
    return true;
}
pub fn EncodeMetaData_174(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        metadata,
        (CxxVector<u8>),
        |metadata| Constructor::construct((metadata.clone()), ())
    );
    let transformed_marker_count: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size((field_ptr!(jpg, app_data)).bind_lvalue_const()) })
        {
            'for_body: {
                let s: Ptr<CxxVector<u8>> =
                    CxxVector::element_const((field_ptr!(jpg, app_data)).bind_lvalue_const(), (i));
                {
                    temporary!(__tmp_41: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_41,
                            ({
                                TransformAppMarker_153(
                                    __tmp_41.as_pointer(),
                                    LvalueRef::bind((s).clone()),
                                    (transformed_marker_count.as_pointer()),
                                )
                            })
                        );
                        Append_73(
                            (metadata.as_pointer()),
                            LvalueRef::bind(__tmp_41.as_pointer()),
                        )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    if ((*transformed_marker_count.borrow())
        > (kBrunsliShortMarkerLimit_23.with(|rc| *rc.borrow()) as usize))
    {
        write!(
            libcc2rs::cerr(),
            "Too many short markers: {:}\n",
            (*transformed_marker_count.borrow()),
        );
        return false;
    }
    let mut other_app_count: usize =
        ((CxxVector::size((field_ptr!(jpg, app_data)).bind_lvalue_const()) as u64)
            .wrapping_sub(((*transformed_marker_count.borrow()) as u64)) as usize);
    if (other_app_count > (kBrunsliMultibyteMarkerLimit_24.with(|rc| *rc.borrow()) as usize)) {
        write!(
            libcc2rs::cerr(),
            "Too many app markers: {:}\n",
            other_app_count,
        );
        return false;
    }
    let mut com_count: usize = CxxVector::size((field_ptr!(jpg, com_data)).bind_lvalue_const());
    if (com_count > (kBrunsliMultibyteMarkerLimit_24.with(|rc| *rc.borrow()) as usize)) {
        write!(libcc2rs::cerr(), "Too many com markers: {:}\n", com_count,);
        return false;
    }
    {
        let __begin1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::begin_const((field_ptr!(jpg, com_data)).bind_lvalue_const()),
        ));
        let __end1: Value<RandomAccessIterator<CxxVector<u8>>> = Rc::new(RefCell::new(
            CxxVector::end_const((field_ptr!(jpg, com_data)).bind_lvalue_const()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<CxxVector<u8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            ({ Append_73((metadata.as_pointer()), LvalueRef::bind((s).clone())) });
        }
    }
    if !(CxxVector::empty((field_ptr!(jpg, tail_data)).bind_lvalue_const())) {
        let marker: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([217_u8])));
        ({ Append_72((metadata.as_pointer()), marker.decay(), 1_usize) });
        ({
            Append_73(
                (metadata.as_pointer()),
                LvalueRef::bind(field_ptr!(jpg, tail_data)),
            )
        });
    }
    if CxxVector::empty((metadata.as_pointer()).bind_lvalue_const()) {
        len.write(0_usize);
        return true;
    } else if (CxxVector::size((metadata.as_pointer()).bind_lvalue_const()) == 1_usize) {
        len.write(1_usize);
        let __rhs = (CxxVector::element((metadata.as_pointer()).bind_lvalue(), (0_usize)).read());
        elem!(data, 0).write(__rhs);
        return true;
    }
    let mut pos: usize = ({
        EncodeBase128_147(
            CxxVector::size((metadata.as_pointer()).bind_lvalue_const()),
            (data).clone(),
        )
    });
    let compressed_size: Value<usize> = Rc::new(RefCell::new((len.read()).wrapping_sub(pos)));
    if !(BrotliEncoderCompress(
        (kBrotliQuality_142.with(|rc| *rc.borrow())),
        (kBrotliWindowBits_143.with(|rc| *rc.borrow())),
        (BROTLI_MODE_GENERIC),
        (CxxVector::size((metadata.as_pointer()).bind_lvalue_const())),
        (CxxVector::data((metadata.as_pointer()).bind_lvalue())),
        (compressed_size.as_pointer()),
        (data.offset((pos) as isize)),
    ) != 0)
    {
        write!(
            libcc2rs::cerr(),
            "Brotli compression failed: input size = {:} pos = {:} len = {:}\n",
            CxxVector::size((metadata.as_pointer()).bind_lvalue_const()),
            pos,
            (len.read()),
        );
        return false;
    }
    pos = { (pos).wrapping_add((*compressed_size.borrow())) };
    len.write(pos);
    return true;
}
pub fn EncodeJPEGInternals_175(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        storage,
        brunsli_Storage::constructor_1((data).clone(), (len.read()))
    );
    if !({ EncodeAuxData_162(LvalueRef::bind((jpg).clone()), (storage.as_pointer())) }) {
        return false;
    }
    let __rhs = ({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(storage.as_pointer())) });
    len.write(__rhs);
    return true;
}
pub fn EncodeQuantData_176(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        storage,
        brunsli_Storage::constructor_1((data).clone(), (len.read()))
    );
    if !({ EncodeQuantTables_157(LvalueRef::bind((jpg).clone()), (storage.as_pointer())) }) {
        return false;
    }
    let __rhs = ({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(storage.as_pointer())) });
    len.write(__rhs);
    return true;
}
pub fn EncodeHistogramData_177(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        storage,
        brunsli_Storage::constructor_1((data).clone(), (len.read()))
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                ({
                    WriteBits_120(
                        3_usize,
                        (CxxVector::element((field_ptr!(state, meta)).bind_lvalue(), (i))
                            .with(|__s| __s.context_bits) as u64),
                        (storage.as_pointer()),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    ({
        brunsli_internal_enc_EntropyCodes::EncodeContextMap(
            LvalueRef::bind(state.with(|__s| __s.entropy_codes.clone())),
            (storage.as_pointer()),
        )
    });
    ({
        brunsli_internal_enc_EntropyCodes::BuildAndStoreEntropyCodes(
            LvalueRef::bind(state.with(|__s| __s.entropy_codes.clone())),
            (storage.as_pointer()),
        )
    });
    let __rhs = ({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(storage.as_pointer())) });
    len.write(__rhs);
    return true;
}
pub fn EncodeDCData_178(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        storage,
        brunsli_Storage::constructor_1((data).clone(), (len.read()))
    );
    ({
        brunsli_internal_enc_DataStream::EncodeCodeWords(
            LvalueRef::bind(field_ptr!(state, data_stream_dc)),
            state.with(|__s| __s.entropy_codes.clone()),
            (storage.as_pointer()),
        )
    });
    let __rhs = ({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(storage.as_pointer())) });
    len.write(__rhs);
    return true;
}
pub fn EncodeACData_179(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(
        storage,
        brunsli_Storage::constructor_1((data).clone(), (len.read()))
    );
    ({
        brunsli_internal_enc_DataStream::EncodeCodeWords(
            LvalueRef::bind(field_ptr!(state, data_stream_ac)),
            state.with(|__s| __s.entropy_codes.clone()),
            (storage.as_pointer()),
        )
    });
    let __rhs = ({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(storage.as_pointer())) });
    len.write(__rhs);
    return true;
}
pub fn EncodeSection_180(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut s: Ptr<brunsli_internal_enc_State>,
    mut tag: u8,
    mut write_section: FnPtr<
        fn(
            LvalueRef<Const<brunsli_JPEGData>>,
            Ptr<brunsli_internal_enc_State>,
            Ptr<u8>,
            Ptr<usize>,
        ) -> bool,
    >,
    mut section_size_bytes: usize,
    mut len: usize,
    mut data: Ptr<u8>,
    mut pos: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut pos_start: usize = (pos.read());
    let mut marker: u8 = ({ SectionMarker_29(tag) });
    elem!(data, pos.with_mut(|__v| __v.postfix_inc())).write(marker);
    pos.write({ (pos.read()).wrapping_add(section_size_bytes) });
    let section_size: Value<usize> = Rc::new(RefCell::new((len).wrapping_sub((pos.read()))));
    if !({
        write_section.call(
            LvalueRef::bind((jpg).clone()),
            (s).clone(),
            (data.offset((pos.read()) as isize)),
            (section_size.as_pointer()),
        )
    }) {
        return false;
    }
    pos.write({ (pos.read()).wrapping_add((*section_size.borrow())) });
    if (((*section_size.borrow()) >> ((7_usize).wrapping_mul(section_size_bytes))) > 0_usize) {
        write!(libcc2rs::cerr(), "Section 0x",);
        libcc2rs::cerr().write_all(&([(&[marker as u8] as &[u8]), (b" size " as &[u8])].concat()));
        write!(
            libcc2rs::cerr(),
            "{:} too large for {:} bytes base128 number.\n",
            (*section_size.borrow()),
            section_size_bytes,
        );
        return false;
    }
    ({
        EncodeBase128Fix_148(
            { (*section_size.borrow()) },
            section_size_bytes,
            (data.offset(((pos_start).wrapping_add(1_usize)) as isize)),
        )
    });
    return true;
}
pub fn SampleNumNonZeros_181(mut m: Ptr<brunsli_internal_enc_ComponentMeta>) -> usize {
    let mut num_blocks: usize =
        (({ m.with(|__s| __s.width_in_blocks) } * { m.with(|__s| __s.height_in_blocks) }) as usize);
    if (num_blocks < ((32 * 32) as usize)) {
        return (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize).wrapping_mul(num_blocks);
    }
    let mut coeffs: Ptr<i16> = m.with(|__s| __s.ac_coeffs.clone());
    let mut stride: usize = (m.with(|__s| __s.ac_stride) as usize);
    let mut width_in_blocks: usize = (m.with(|__s| __s.width_in_blocks) as usize);
    let num_zeros: Ptr<Box<[i32]>> = field_ref!(m, num_zeros).as_pointer();
    let mut total_nonzeros: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_blocks) {
            'for_body: {
                let mut x: usize = (i).wrapping_rem(width_in_blocks);
                let mut y: usize = (i).wrapping_div(width_in_blocks);
                let mut block: Ptr<i16> = coeffs
                    .offset(
                        ((x).wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)))
                            as isize,
                    )
                    .offset(((y).wrapping_mul(stride)) as isize);
                {
                    let mut k: usize = 0_usize;
                    'loop_: while (k < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
                        'for_body: {
                            if (((elem!(block, k).read()) as i32) == 0) {
                                elem!(num_zeros.decay(), k).with_mut(|__v| {
                                    __v.prefix_inc();
                                });
                            }
                        }
                        k.prefix_inc();
                    }
                }
                total_nonzeros = {
                    (total_nonzeros)
                        .wrapping_add((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize))
                };
            }
            i = { (i).wrapping_add((kStride_182.with(|rc| *rc.borrow()) as usize)) };
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
            'for_body: {
                total_nonzeros = {
                    (total_nonzeros).wrapping_sub(((elem!(num_zeros.decay(), i).read()) as usize))
                };
            }
            i.prefix_inc();
        }
    }
    elem!(num_zeros.decay(), 0_usize).write(0);
    return (total_nonzeros).wrapping_mul((kStride_182.with(|rc| *rc.borrow()) as usize));
}
pub fn SelectContextBits_183(mut num_symbols: usize) -> i32 {
    let mut log2_size: usize = (({ Log2FloorNonZero_74((num_symbols as u32)) }) as usize);
    let mut scheme: i32 = ({
        let __idx0 = (log2_size) as usize;
        kContextBits_184.with(|rc| rc.borrow()[__idx0])
    });
    if !(scheme < kNumSchemes_91.with(|rc| *rc.borrow())) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_encode.cc"),
                1029,
                Ptr::<i8>::from_string_literal(b"SelectContextBits"),
            )
        });
        'loop_: while true {}
    };
    return scheme;
}
pub fn PredictDCCoeffs_185(mut state: Ptr<brunsli_internal_enc_State>) -> bool {
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> = field_ptr!(state, meta);
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((meta).clone()).bind_lvalue_const()) }) {
            'for_body: {
                let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i));
                let mut width: i32 = m.with(|__s| __s.width_in_blocks);
                let mut height: i32 = m.with(|__s| __s.height_in_blocks);
                let mut ac_stride: i32 = m.with(|__s| __s.ac_stride);
                let mut dc_stride: i32 = m.with(|__s| __s.dc_stride);
                {
                    let mut y: i32 = 0;
                    'loop_: while (y < height) {
                        'for_body: {
                            let mut coeffs: Ptr<i16> = m
                                .with(|__s| __s.ac_coeffs.clone())
                                .offset((ac_stride * y) as isize);
                            let mut pred_errors: Ptr<i16> = m
                                .with(|__s| __s.dc_prediction_errors.clone())
                                .offset((dc_stride * y) as isize);
                            {
                                let mut x: i32 = 0;
                                'loop_: while (x < width) {
                                    'for_body: {
                                        let mut err: i32 = ({ ((elem!(coeffs, 0).read()) as i32) }
                                            - {
                                                ({
                                                    PredictWithAdaptiveMedian_115(
                                                        (coeffs).clone(),
                                                        x,
                                                        y,
                                                        ac_stride,
                                                    )
                                                })
                                            });
                                        if ((err).abs()
                                            > kBrunsliMaxDCAbsVal_19.with(|rc| *rc.borrow()))
                                        {
                                            write!(
                                                libcc2rs::cerr(),
                                                "Invalid DC coefficient: {:} after prediction: {:}\n",
                                                (elem!(coeffs, 0).read()),
                                                err,
                                            );
                                            return false;
                                        }
                                        coeffs += kDCTBlockSize_3.with(|rc| *rc.borrow());
                                        (pred_errors.postfix_inc()).write((err as i16));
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
pub fn CalculateMeta_186(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut num_components: usize =
        CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const());
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> = field_ptr!(state, meta);
    CxxVector::resize(((meta).clone()).bind_lvalue(), (num_components));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let c: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
                    (field_ptr!(jpg, components)).bind_lvalue_const(),
                    (i),
                );
                let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i));
                if ({ (c.with(|__s| __s.quant_idx) as usize) } >= {
                    CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
                }) {
                    return false;
                }
                let q: Ptr<brunsli_JPEGQuantTable> = CxxVector::element_const(
                    (field_ptr!(jpg, quant)).bind_lvalue_const(),
                    (c.with(|__s| __s.quant_idx) as usize),
                );
                field!(m, h_samp).write(c.with(|__s| __s.h_samp_factor));
                field!(m, v_samp).write(c.with(|__s| __s.v_samp_factor));
                field!(m, width_in_blocks)
                    .write(({ jpg.with(|__s| __s.MCU_cols) } * { m.with(|__s| __s.h_samp) }));
                field!(m, height_in_blocks)
                    .write(({ jpg.with(|__s| __s.MCU_rows) } * { m.with(|__s| __s.v_samp) }));
                field!(m, ac_coeffs).write(
                    (CxxVector::element_const(
                        (field_ptr!(c, coeffs)).bind_lvalue_const(),
                        (0_usize),
                    )),
                );
                field!(m, ac_stride).write(
                    ({ m.with(|__s| __s.width_in_blocks) } * {
                        kDCTBlockSize_3.with(|rc| *rc.borrow())
                    }),
                );
                field!(m, dc_stride).write(m.with(|__s| __s.width_in_blocks));
                field!(m, b_stride).write(m.with(|__s| __s.width_in_blocks));
                {
                    let mut __tmp_42 = { (field_ref!(m, quant).decay()).to_any() };
                    (__tmp_42).memcpy(
                        &((field_ref!(q, values).decay().offset(0_usize)).to_any()),
                        ((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)
                            .wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                    );
                    ((__tmp_42).clone())
                };
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn EncodeDC_187(mut state: Ptr<brunsli_internal_enc_State>) {
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    let mut mcu_rows: i32 = ({
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.height_in_blocks)
    } / {
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.v_samp)
    });
    let entropy_source: Ptr<brunsli_internal_enc_EntropySource> = field_ptr!(state, entropy_source);
    let data_stream: Ptr<brunsli_internal_enc_DataStream> = field_ptr!(state, data_stream_dc);
    object!(comps, (CxxVector<brunsli_ComponentStateDC>), |comps| {
        Constructor::construct((comps.clone()), ((num_components),))
    });
    let mut total_num_blocks: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                    CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                ({
                    brunsli_ComponentStateDC::SetWidth(
                        LvalueRef::bind(CxxVector::element(
                            (comps.as_pointer()).bind_lvalue(),
                            (i),
                        )),
                        m.with(|__s| __s.width_in_blocks),
                    )
                });
                total_num_blocks = {
                    (total_num_blocks).wrapping_add(
                        (({ m.with(|__s| __s.width_in_blocks) } * {
                            m.with(|__s| __s.height_in_blocks)
                        }) as usize),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    ({
        brunsli_internal_enc_EntropySource::Resize(
            LvalueRef::bind((entropy_source).clone()),
            num_components,
        )
    });
    ({
        brunsli_internal_enc_DataStream::Resize(
            LvalueRef::bind((data_stream).clone()),
            ((3_usize).wrapping_mul(total_num_blocks)).wrapping_add(128_usize),
        )
    });
    {
        let mut mcu_y: i32 = 0;
        'loop_: while (mcu_y < mcu_rows) {
            'for_body: {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < num_components) {
                        'for_body: {
                            let mut c: Ptr<brunsli_ComponentStateDC> =
                                (CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)));
                            let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                                CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                            let mut width: i32 = c.with(|__s| __s.width);
                            let mut ac_stride: i32 = m.with(|__s| __s.ac_stride);
                            let mut dc_stride: i32 = m.with(|__s| __s.dc_stride);
                            let mut b_stride: i32 = m.with(|__s| __s.b_stride);
                            let mut y: i32 = ({ mcu_y } * { m.with(|__s| __s.v_samp) });
                            let mut prev_sgn: Ptr<i32> = (CxxVector::element(
                                (field_ptr!(c, prev_sign)).bind_lvalue(),
                                (1_usize),
                            ));
                            let mut prev_abs: Ptr<i32> = (CxxVector::element(
                                (field_ptr!(c, prev_abs_coeff)).bind_lvalue(),
                                (2_usize),
                            ));
                            {
                                let mut iy: i32 = 0;
                                'loop_: while ({ iy } < { m.with(|__s| __s.v_samp) }) {
                                    'for_body: {
                                        let mut dc_coeffs_in: Ptr<i16> = m
                                            .with(|__s| __s.dc_prediction_errors.clone())
                                            .offset((y * dc_stride) as isize);
                                        let mut ac_coeffs_in: Ptr<i16> = m
                                            .with(|__s| __s.ac_coeffs.clone())
                                            .offset((y * ac_stride) as isize);
                                        let mut block_state: Ptr<u8> = m
                                            .with(|__s| __s.block_state.clone())
                                            .offset((y * b_stride) as isize);
                                        {
                                            let mut x: i32 = 0;
                                            'loop_: while (x < width) {
                                                'for_body: {
                                                    ({
                                                        brunsli_internal_enc_DataStream :: ResizeForBlock ( LvalueRef::bind((data_stream ).clone()) , )
                                                    });
                                                    let mut coeff: i16 =
                                                        (elem!(dc_coeffs_in, 0).read());
                                                    let mut sign: i32 = if ((coeff as i32) > 0) {
                                                        1
                                                    } else {
                                                        if ((coeff as i32) < 0) { 2 } else { 0 }
                                                    };
                                                    let mut absval: i32 = if (sign == 2) {
                                                        -(coeff as i32)
                                                    } else {
                                                        (coeff as i32)
                                                    };
                                                    let mut all_coeffs: i16 = (({ (coeff as i32) }
                                                        | {
                                                            (({
                                                                CollectAllCoeffs_167(
                                                                    (ac_coeffs_in).clone(),
                                                                )
                                                            })
                                                                as i32)
                                                        })
                                                        as i16);
                                                    let mut is_empty_block: bool =
                                                        ((all_coeffs as i32) == 0);
                                                    let mut is_empty_ctx: i32 = ({
                                                        IsEmptyBlockContext_106(
                                                            (CxxVector::element(
                                                                (field_ptr!(c, prev_is_nonempty))
                                                                    .bind_lvalue(),
                                                                (1_usize),
                                                            )),
                                                            x,
                                                        )
                                                    });
                                                    ({
                                                        brunsli_internal_enc_DataStream::AddBit(
                                                            LvalueRef::bind((data_stream).clone()),
                                                            (CxxVector::element(
                                                                (field_ptr!(
                                                                    c,
                                                                    is_empty_block_prob
                                                                ))
                                                                .bind_lvalue(),
                                                                (is_empty_ctx as usize),
                                                            )),
                                                            (!(is_empty_block) as i32),
                                                        )
                                                    });
                                                    CxxVector::element(
                                                        (field_ptr!(c, prev_is_nonempty))
                                                            .bind_lvalue(),
                                                        ((x + 1) as usize),
                                                    )
                                                    .write((!(is_empty_block) as i32));
                                                    block_state.write((is_empty_block as u8));
                                                    if !(is_empty_block) {
                                                        let mut is_zero: i32 =
                                                            (((coeff as i32) == 0) as i32);
                                                        ({
                                                            brunsli_internal_enc_DataStream::AddBit(
                                                                LvalueRef::bind(
                                                                    (data_stream).clone(),
                                                                ),
                                                                (field_ptr!(c, is_zero_prob)),
                                                                is_zero,
                                                            )
                                                        });
                                                        if !(is_zero != 0) {
                                                            let mut avrg_ctx: i32 = ({
                                                                WeightedAverageContextDC_97(
                                                                    (prev_abs).clone(),
                                                                    x,
                                                                )
                                                            });
                                                            let mut sign_ctx: i32 =
                                                                (((elem!(prev_sgn, x).read()) * 3)
                                                                    + (elem!(prev_sgn, (x - 1))
                                                                        .read()));
                                                            ({
                                                                brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind((data_stream ).clone()) , ( CxxVector::element((field_ptr!(c , sign_prob) ).bind_lvalue(), (( sign_ctx as usize ) )) ) , ( sign - 1 ) , )
                                                            });
                                                            let mut zdens_ctx: usize = i;
                                                            if (absval
                                                                <= kNumDirectCodes_141
                                                                    .with(|rc| *rc.borrow()))
                                                            {
                                                                ({
                                                                    brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind((data_stream ).clone()) , ( ( ( absval - 1 ) ) as usize ) , zdens_ctx , ( ( avrg_ctx as u32 ) as usize ) , (( entropy_source ) ).clone() , )
                                                                });
                                                            } else {
                                                                let mut nbits: i32 = (({
                                                                    Log2FloorNonZero_74(
                                                                        (((absval
                                                                            - kNumDirectCodes_141
                                                                                .with(|rc| {
                                                                                    *rc.borrow()
                                                                                }))
                                                                            + 1)
                                                                            as u32),
                                                                    )
                                                                }) - 1);
                                                                ({
                                                                    brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind((data_stream ).clone()) , ( ( ( kNumDirectCodes_141 .with(|rc| *rc.borrow()) + nbits ) ) as usize ) , zdens_ctx , ( avrg_ctx as usize ) , (( entropy_source ) ).clone() , )
                                                                });
                                                                let mut extra_bits: i32 = (absval
                                                                    - ((kNumDirectCodes_141
                                                                        .with(|rc| *rc.borrow())
                                                                        - 1)
                                                                        + (2 << nbits)));
                                                                let mut first_extra_bit: i32 =
                                                                    ((extra_bits >> nbits) & 1);
                                                                ({
                                                                    brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind((data_stream ).clone()) , ( CxxVector::element((field_ptr!(c , first_extra_bit_prob) ).bind_lvalue(), (( nbits as usize ) )) ) , first_extra_bit , )
                                                                });
                                                                if (nbits > 0) {
                                                                    extra_bits &=
                                                                        ((1 << nbits) - 1);
                                                                    ({
                                                                        brunsli_internal_enc_DataStream :: AddBits ( LvalueRef::bind((data_stream ).clone()) , nbits , extra_bits , )
                                                                    });
                                                                }
                                                            }
                                                        }
                                                    }
                                                    elem!(prev_sgn, x).write(sign);
                                                    elem!(prev_abs, x).write(absval);
                                                    block_state.prefix_inc();
                                                    dc_coeffs_in.prefix_inc();
                                                    ac_coeffs_in +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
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
pub fn EncodeAC_188(mut state: Ptr<brunsli_internal_enc_State>) {
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    let mut mcu_rows: i32 = ({
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.height_in_blocks)
    } / {
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.v_samp)
    });
    let entropy_source: Ptr<brunsli_internal_enc_EntropySource> = field_ptr!(state, entropy_source);
    let data_stream: Ptr<brunsli_internal_enc_DataStream> = field_ptr!(state, data_stream_ac);
    let mut context_modes: Ptr<u8> = kContextAlgorithm_95.with(|v| v.decay()).offset(
        (if state.with(|__s| __s.use_legacy_context_model) {
            64
        } else {
            0
        }) as isize,
    );
    let mut num_code_words: usize = 0_usize;
    object!(comps, (CxxVector<brunsli_ComponentState>), |comps| {
        Constructor::construct((comps.clone()), ((num_components),))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                    CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                let mut num_blocks: usize = (({ m.with(|__s| __s.width_in_blocks) } * {
                    m.with(|__s| __s.height_in_blocks)
                }) as usize);
                num_code_words = {
                    (num_code_words).wrapping_add(
                        (((2_usize).wrapping_mul(m.with(|__s| __s.approx_total_nonzeros)))
                            .wrapping_add(1024_usize))
                        .wrapping_add((3_usize).wrapping_mul(num_blocks)),
                    )
                };
                ({
                    ComputeCoeffOrder_163(
                        LvalueRef::bind(field_ref!(m, num_zeros).as_pointer()),
                        (array_field_ptr!(
                            CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)),
                            order
                        )
                        .offset((0) as isize)),
                    )
                });
                ({
                    ComputeACPredictMultipliers_109(
                        (field_ref!(m, quant).decay()),
                        (array_field_ptr!(
                            CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)),
                            mult_row
                        )
                        .offset((0) as isize)),
                        (array_field_ptr!(
                            CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)),
                            mult_col
                        )
                        .offset((0) as isize)),
                    )
                });
                ({
                    brunsli_ComponentState::SetWidth(
                        LvalueRef::bind(CxxVector::element(
                            (comps.as_pointer()).bind_lvalue(),
                            (i),
                        )),
                        m.with(|__s| __s.width_in_blocks),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    ({
        brunsli_internal_enc_EntropySource::Resize(
            LvalueRef::bind((entropy_source).clone()),
            state.with(|__s| __s.num_contexts),
        )
    });
    ({
        brunsli_internal_enc_DataStream::Resize(
            LvalueRef::bind((data_stream).clone()),
            num_code_words,
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                ({
                    EncodeCoeffOrder_168(
                        (array_field_ptr!(
                            CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)),
                            order
                        )
                        .offset((0) as isize)),
                        (data_stream).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    {
        let mut mcu_y: i32 = 0;
        'loop_: while (mcu_y < mcu_rows) {
            'for_body: {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < num_components) {
                        'for_body: {
                            let mut c: Ptr<brunsli_ComponentState> =
                                (CxxVector::element((comps.as_pointer()).bind_lvalue(), (i)));
                            let m: Ptr<brunsli_internal_enc_ComponentMeta> =
                                CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                            let mut cur_ctx_bits: i32 = m.with(|__s| __s.context_bits);
                            let mut cur_order: Ptr<u32> = array_field_ptr!(c, order);
                            let mut width: i32 = c.with(|__s| __s.width);
                            let mut y: i32 = ({ mcu_y } * { m.with(|__s| __s.v_samp) });
                            let mut ac_stride: i32 = m.with(|__s| __s.ac_stride);
                            let mut b_stride: i32 = m.with(|__s| __s.b_stride);
                            let mut prev_row_delta: i32 = (((1 - (2 * (y & 1))) * (width + 3))
                                * kDCTBlockSize_3.with(|rc| *rc.borrow()));
                            {
                                let mut iy: i32 = 0;
                                'loop_: while ({ iy } < { m.with(|__s| __s.v_samp) }) {
                                    'for_body: {
                                        let mut coeffs_in: Ptr<i16> = m
                                            .with(|__s| __s.ac_coeffs.clone())
                                            .offset((y * ac_stride) as isize);
                                        let mut block_state: Ptr<u8> = m
                                            .with(|__s| __s.block_state.clone())
                                            .offset((y * b_stride) as isize);
                                        let mut prev_row_coeffs: Ptr<i16> =
                                            coeffs_in.offset(-((ac_stride) as isize));
                                        let mut prev_col_coeffs: Ptr<i16> = coeffs_in.offset(
                                            -((kDCTBlockSize_3.with(|rc| *rc.borrow())) as isize),
                                        );
                                        let mut prev_sgn: Ptr<i32> = (CxxVector::element(
                                            (field_ptr!(c, prev_sign)).bind_lvalue(),
                                            (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),
                                        ));
                                        let mut prev_abs: Ptr<i32> = (CxxVector::element(
                                            (field_ptr!(c, prev_abs_coeff)).bind_lvalue(),
                                            (((((y & 1) * (width + 3)) + 2)
                                                * kDCTBlockSize_3.with(|rc| *rc.borrow()))
                                                as usize),
                                        ));
                                        {
                                            let mut x: i32 = 0;
                                            'loop_: while (x < width) {
                                                'for_body: {
                                                    ({
                                                        brunsli_internal_enc_DataStream :: ResizeForBlock ( LvalueRef::bind((data_stream ).clone()) , )
                                                    });
                                                    let mut coeffs: [i16; 64] = [0_i16; 64];
                                                    let mut last_nz: i32 = 0;
                                                    let mut is_empty_block: bool =
                                                        ((block_state.read()) != 0);
                                                    if !(is_empty_block) {
                                                        {
                                                            let mut k: i32 = 1;
                                                            'loop_: while (k < kDCTBlockSize_3
                                                                .with(|rc| *rc.borrow()))
                                                            {
                                                                'for_body: {
                                                                    let mut k_nat: i32 =
                                                                        ((elem!(cur_order, k)
                                                                            .read())
                                                                            as i32);
                                                                    coeffs[(k) as usize] =
                                                                        (elem!(coeffs_in, k_nat)
                                                                            .read());
                                                                    if (coeffs[(k) as usize] != 0) {
                                                                        last_nz = k;
                                                                    }
                                                                }
                                                                k.prefix_inc();
                                                            }
                                                        }
                                                        let mut nzero_context: u8 = ({
                                                            NumNonzerosContext_104(
                                                                CxxVector::data(
                                                                    (field_ptr!(
                                                                        c,
                                                                        prev_num_nonzeros
                                                                    ))
                                                                    .bind_lvalue(),
                                                                ),
                                                                x,
                                                                y,
                                                            )
                                                        });
                                                        ({
                                                            EncodeNumNonzeros_166(
                                                                (last_nz as usize),
                                                                array_field_ptr!(
                                                                    c,
                                                                    num_nonzero_prob
                                                                )
                                                                .offset(
                                                                    ((kNumNonZeroTreeSize_85
                                                                        .with(|rc| *rc.borrow()))
                                                                    .wrapping_mul(
                                                                        (nzero_context as usize),
                                                                    ))
                                                                        as isize,
                                                                ),
                                                                (data_stream).clone(),
                                                            )
                                                        });
                                                    }
                                                    {
                                                        let mut k: i32 = (kDCTBlockSize_3
                                                            .with(|rc| *rc.borrow())
                                                            - 1);
                                                        'loop_: while (k > last_nz) {
                                                            'for_body: {
                                                                elem!(prev_sgn, k).write(0);
                                                                elem!(prev_abs, k).write(0);
                                                            }
                                                            k.prefix_dec();
                                                        }
                                                    }
                                                    let mut num_nzeros: usize = 0_usize;
                                                    let encoded_coeffs: Value<Box<[i16]>> = Rc::new(
                                                        RefCell::new(Box::<[_]>::from([0_i16; 64])),
                                                    );
                                                    {
                                                        let mut k: i32 = last_nz;
                                                        'loop_: while (k >= 1) {
                                                            'for_body: {
                                                                let mut coeff: i16 =
                                                                    coeffs[(k) as usize];
                                                                let mut is_zero: i32 =
                                                                    (((coeff as i32) == 0) as i32);
                                                                if (k < last_nz) {
                                                                    let mut bucket: i32 = (({
                                                                        let __idx0 = ((num_nzeros)
                                                                            .wrapping_sub(1_usize))
                                                                            as usize;
                                                                        kNonzeroBuckets_89.with(
                                                                            |rc| {
                                                                                rc.borrow()[__idx0]
                                                                            },
                                                                        )
                                                                    })
                                                                        as i32);
                                                                    let mut is_zero_ctx: i32 =
                                                                        ((bucket
                                                                            * kDCTBlockSize_3
                                                                                .with(|rc| {
                                                                                    *rc.borrow()
                                                                                }))
                                                                            + k);
                                                                    let mut p: Ptr<brunsli_Prob> =
                                                                        (CxxVector::element(
                                                                            (field_ptr!(
                                                                                c,
                                                                                is_zero_prob
                                                                            ))
                                                                            .bind_lvalue(),
                                                                            (is_zero_ctx as usize),
                                                                        ));
                                                                    ({
                                                                        brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind((data_stream ).clone()) , (p ).clone() , is_zero , )
                                                                    });
                                                                }
                                                                if !(is_zero != 0) {
                                                                    let mut sign: i32 =
                                                                        (if ((coeff as i32) > 0) {
                                                                            0
                                                                        } else {
                                                                            1
                                                                        });
                                                                    let mut absval: i32 =
                                                                        if (sign != 0) {
                                                                            -(coeff as i32)
                                                                        } else {
                                                                            (coeff as i32)
                                                                        };
                                                                    let mut k_nat: i32 =
                                                                        ((elem!(cur_order, k)
                                                                            .read())
                                                                            as i32);
                                                                    let mut context_type: usize =
                                                                        ((elem!(
                                                                            context_modes,
                                                                            k_nat
                                                                        )
                                                                        .read())
                                                                            as usize);
                                                                    let avg_ctx: Value<usize> =
                                                                        Rc::new(RefCell::new(
                                                                            0_usize,
                                                                        ));
                                                                    let sign_ctx: Value<usize> =
                                                                        Rc::new(RefCell::new(
                                                                            kMaxAverageContext_82
                                                                                .with(|rc| {
                                                                                    *rc.borrow()
                                                                                }),
                                                                        ));
                                                                    if ((context_type & 1_usize)
                                                                        != 0)
                                                                        && (y > 0)
                                                                    {
                                                                        if (y > 0) {
                                                                            let mut offset: usize =
                                                                                ((k_nat & 7)
                                                                                    as usize);
                                                                            ({
                                                                                ACPredictContextRow_103 ( prev_row_coeffs . offset ( ( offset ) as isize ) , encoded_coeffs .decay() . offset ( ( offset ) as isize ) , ( array_field_ptr!(c , mult_col) . offset ( ( ( offset ) . wrapping_mul ( 8_usize ) ) as isize ) ) , ( avg_ctx .as_pointer() ) , ( sign_ctx .as_pointer() ) , )
                                                                            });
                                                                        }
                                                                    } else if ((context_type
                                                                        & 2_usize)
                                                                        != 0)
                                                                        && (x > 0)
                                                                    {
                                                                        if (x > 0) {
                                                                            let mut offset: usize =
                                                                                ((k_nat & !7)
                                                                                    as usize);
                                                                            ({
                                                                                ACPredictContextCol_102 ( prev_col_coeffs . offset ( ( offset ) as isize ) , encoded_coeffs .decay() . offset ( ( offset ) as isize ) , ( array_field_ptr!(c , mult_row) . offset ( ( offset ) as isize ) ) , ( avg_ctx .as_pointer() ) , ( sign_ctx .as_pointer() ) , )
                                                                            });
                                                                        }
                                                                    } else if !(context_type != 0) {
                                                                        let __rhs = (({
                                                                            WeightedAverageContext_98 ( prev_abs . offset ( ( k ) as isize ) , prev_row_delta , )
                                                                        })
                                                                            as usize);
                                                                        (*avg_ctx.borrow_mut()) =
                                                                            __rhs;
                                                                        (*sign_ctx.borrow_mut()) =
                                                                            (({
                                                                                ((elem!(
                                                                                    prev_sgn, k
                                                                                )
                                                                                .read())
                                                                                    * 3)
                                                                            } + {
                                                                                ( elem!(prev_sgn , ( k - kDCTBlockSize_3 .with(|rc| *rc.borrow()) ) ) .read() )
                                                                            })
                                                                                as usize);
                                                                    }
                                                                    (*sign_ctx.borrow_mut()) = {
                                                                        ((*sign_ctx.borrow())
                                                                            .wrapping_mul(
                                                                                (kDCTBlockSize_3
                                                                                    .with(|rc| {
                                                                                        *rc.borrow()
                                                                                    })
                                                                                    as usize),
                                                                            ))
                                                                        .wrapping_add((k as usize))
                                                                    };
                                                                    let mut sign_p: Ptr<
                                                                        brunsli_Prob,
                                                                    > = (CxxVector::element(
                                                                        (field_ptr!(c, sign_prob))
                                                                            .bind_lvalue(),
                                                                        ({ (*sign_ctx.borrow()) }),
                                                                    ));
                                                                    ({
                                                                        brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind((data_stream ).clone()) , (sign_p ).clone() , sign , )
                                                                    });
                                                                    elem!(prev_sgn, k)
                                                                        .write((sign + 1));
                                                                    let mut zdens_ctx: usize = (m
                                                                        .with(|__s| {
                                                                            __s.context_offset
                                                                        }))
                                                                    .wrapping_add(
                                                                        (({
                                                                            ZeroDensityContext_96(
                                                                                num_nzeros,
                                                                                (k as usize),
                                                                                (cur_ctx_bits
                                                                                    as usize),
                                                                            )
                                                                        })
                                                                            as usize),
                                                                    );
                                                                    if (absval
                                                                        <= kNumDirectCodes_141
                                                                            .with(|rc| {
                                                                                *rc.borrow()
                                                                            }))
                                                                    {
                                                                        ({
                                                                            brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind((data_stream ).clone()) , ( ( ( absval - 1 ) ) as usize ) , zdens_ctx , { (*avg_ctx.borrow())  } , (( entropy_source ) ).clone() , )
                                                                        });
                                                                    } else {
                                                                        let mut base_code : i32 = ( ( absval - kNumDirectCodes_141 .with(|rc| *rc.borrow()) ) + 1 ) ;
                                                                        let mut nbits: i32 = (({
                                                                            Log2FloorNonZero_74(
                                                                                (base_code as u32),
                                                                            )
                                                                        })
                                                                            - 1);
                                                                        ({
                                                                            brunsli_internal_enc_DataStream :: AddCode ( LvalueRef::bind((data_stream ).clone()) , ( ( ( kNumDirectCodes_141 .with(|rc| *rc.borrow()) + nbits ) ) as usize ) , zdens_ctx , { ( ( (*avg_ctx.borrow()) as u32 ) as usize )  } , (( entropy_source ) ).clone() , )
                                                                        });
                                                                        let mut extra_bits: i32 =
                                                                            (base_code
                                                                                - (2 << nbits));
                                                                        let mut first_extra_bit : i32 = ( ( ( extra_bits >> nbits ) ) & 1 ) ;
                                                                        let mut p : Ptr< brunsli_Prob > = ( CxxVector::element((field_ptr!(c , first_extra_bit_prob) ).bind_lvalue(), (( ( ( ( k * 10 ) + nbits ) ) as usize ) )) ) ;
                                                                        ({
                                                                            brunsli_internal_enc_DataStream :: AddBit ( LvalueRef::bind((data_stream ).clone()) , (p ).clone() , first_extra_bit , )
                                                                        });
                                                                        if (nbits > 0) {
                                                                            let mut left_over_bits : i32 = ( extra_bits & ( ( ( ( 1 << nbits ) ) - 1 ) ) ) ;
                                                                            ({
                                                                                brunsli_internal_enc_DataStream :: AddBits ( LvalueRef::bind((data_stream ).clone()) , nbits , left_over_bits , )
                                                                            });
                                                                        }
                                                                    }
                                                                    num_nzeros.prefix_inc();
                                                                    (*encoded_coeffs
                                                                        .borrow_mut())
                                                                        [(k_nat) as usize] = coeff;
                                                                    elem!(prev_abs, k)
                                                                        .write(absval);
                                                                } else {
                                                                    elem!(prev_sgn, k).write(0);
                                                                    elem!(prev_abs, k).write(0);
                                                                }
                                                            }
                                                            k.prefix_dec();
                                                        }
                                                    }
                                                    if !(num_nzeros
                                                        <= kNumNonZeroTreeSize_85
                                                            .with(|rc| *rc.borrow()))
                                                    {
                                                        ({
                                                            BrunsliDumpAndAbort_79(
                                                                Ptr::<i8>::from_string_literal(
                                                                    b"brunsli_encode.cc",
                                                                ),
                                                                1329,
                                                                Ptr::<i8>::from_string_literal(
                                                                    b"EncodeAC",
                                                                ),
                                                            )
                                                        });
                                                        'loop_: while true {}
                                                    };
                                                    CxxVector::element(
                                                        (field_ptr!(c, prev_num_nonzeros))
                                                            .bind_lvalue(),
                                                        (x as usize),
                                                    )
                                                    .write((num_nzeros as u8));
                                                    block_state.prefix_inc();
                                                    coeffs_in +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                    prev_sgn +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                    prev_abs +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                    prev_row_coeffs +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                    prev_col_coeffs +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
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
pub fn PrepareEntropyCodes_189(
    __return: Ptr<Option<Value<brunsli_internal_enc_EntropyCodes>>>,
    mut state: Ptr<brunsli_internal_enc_State>,
) {
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    object!(
        group_context_offsets,
        (CxxVector<u64>),
        |group_context_offsets| Constructor::construct(
            (group_context_offsets.clone()),
            (((1_usize).wrapping_add(num_components)),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let __rhs = (CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                    .with(|__s| __s.context_offset) as u64);
                CxxVector::element(
                    (group_context_offsets.as_pointer()).bind_lvalue(),
                    ((i).wrapping_add(1_usize)),
                )
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    ({
        brunsli_internal_enc_EntropySource::Finish(
            LvalueRef::bind(field_ptr!(state, entropy_source)),
            __return.clone(),
            LvalueRef::bind(group_context_offsets.as_pointer()),
        )
    });
    return;
}
pub fn BrunsliSerialize_190(
    state: Ptr<brunsli_internal_enc_State>,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut skip_sections: u32,
    data: Ptr<u8>,
    len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    let state: Value<Ptr<brunsli_internal_enc_State>> = Rc::new(RefCell::new(state));
    let data: Value<Ptr<u8>> = Rc::new(RefCell::new(data));
    let len: Value<Ptr<usize>> = Rc::new(RefCell::new(len));
    let pos: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut ok: bool = true;
    let encode_section: Value<
        FnPtr<
            fn(
                u8,
                FnPtr<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >,
                usize,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(lambda!(
        {
            let jpg: Ptr<brunsli_JPEGData> = (jpg).clone();
            let state: Ptr<Ptr<brunsli_internal_enc_State>> = state.as_pointer();
            let len: Ptr<Ptr<usize>> = len.as_pointer();
            let data: Ptr<Ptr<u8>> = data.as_pointer();
            let pos: Ptr<usize> = pos.as_pointer();
        },
        |mut tag: u8,
         mut fn_: FnPtr<
            fn(
                LvalueRef<Const<brunsli_JPEGData>>,
                Ptr<brunsli_internal_enc_State>,
                Ptr<u8>,
                Ptr<usize>,
            ) -> bool,
        >,
         mut size: usize|
         -> bool {
            return ({
                EncodeSection_180(
                    LvalueRef::bind((jpg).clone()),
                    (state.read()),
                    tag,
                    fn_,
                    size,
                    ((len.read()).read()),
                    (data.read()),
                    (pos).clone(),
                )
            });
        }
    )));
    if !((skip_sections & (1_u32 << (kBrunsliSignatureTag_30.with(|rc| *rc.borrow()) as i32))) != 0)
    {
        ok = ({
            EncodeSignature_171(
                { ((*len.borrow()).read()) },
                { (*data.borrow()).clone() },
                (pos.as_pointer()),
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliHeaderTag_31.with(|rc| *rc.borrow()) as i32))) != 0) {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliHeaderTag_31.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeHeader_173),
                1_usize,
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()) as i32)))
        != 0)
    {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeJPEGInternals_175),
                ({
                    Base128Size_146(({ EstimateAuxDataSize_144(LvalueRef::bind((jpg).clone())) }))
                }),
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliMetaDataTag_32.with(|rc| *rc.borrow()) as i32))) != 0)
    {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliMetaDataTag_32.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeMetaData_174),
                ({ Base128Size_146({ ((*len.borrow()).read()).wrapping_sub((*pos.borrow())) }) }),
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliQuantDataTag_34.with(|rc| *rc.borrow()) as i32))) != 0)
    {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliQuantDataTag_34.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeQuantData_176),
                2_usize,
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()) as i32)))
        != 0)
    {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeHistogramData_177),
                ({ Base128Size_146({ ((*len.borrow()).read()).wrapping_sub((*pos.borrow())) }) }),
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliDCDataTag_36.with(|rc| *rc.borrow()) as i32))) != 0) {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliDCDataTag_36.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeDCData_178),
                ({ Base128Size_146({ ((*len.borrow()).read()).wrapping_sub((*pos.borrow())) }) }),
            )
        });
        if !(ok) {
            return false;
        }
    }
    if !((skip_sections & (1_u32 << (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as i32))) != 0) {
        ok = ({
            (*encode_section.borrow()).call(
                kBrunsliACDataTag_37.with(|rc| *rc.borrow()),
                FnPtr::<
                    fn(
                        LvalueRef<Const<brunsli_JPEGData>>,
                        Ptr<brunsli_internal_enc_State>,
                        Ptr<u8>,
                        Ptr<usize>,
                    ) -> bool,
                >::new(EncodeACData_179),
                ({ Base128Size_146({ ((*len.borrow()).read()).wrapping_sub((*pos.borrow())) }) }),
            )
        });
        if !(ok) {
            return false;
        }
    }
    (*len.borrow()).write({ (*pos.borrow()) });
    return true;
}
pub fn BrunsliEncodeJpeg_191(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    object!(state, brunsli_internal_enc_State::constructor_1());
    let meta: Ptr<CxxVector<brunsli_internal_enc_ComponentMeta>> =
        field_ptr!(state.as_pointer(), meta);
    let mut num_components: usize =
        CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const());
    (*state.borrow_mut()).use_legacy_context_model = !((jpg.with(|__s| __s.version) & 2) != 0);
    if !({ CalculateMeta_186(LvalueRef::bind((jpg).clone()), (state.as_pointer())) }) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let __rhs = ({
                    SampleNumNonZeros_181(
                        (CxxVector::element(
                            (field_ptr!(state.as_pointer(), meta)).bind_lvalue(),
                            (i),
                        )),
                    )
                });
                field!(
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i)),
                    approx_total_nonzeros
                )
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let __rhs = ({
                    SelectContextBits_183(
                        (CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.approx_total_nonzeros))
                        .wrapping_add(1_usize),
                    )
                });
                field!(
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i)),
                    context_bits
                )
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    let mut num_contexts: usize = num_components;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                field!(
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i)),
                    context_offset
                )
                .write(num_contexts);
                num_contexts = {
                    (num_contexts).wrapping_add(
                        (({
                            let __idx0 = (CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                                .with(|__s| __s.context_bits))
                                as usize;
                            kNumNonzeroContextSkip_94.with(|rc| rc.borrow()[__idx0])
                        }) as usize),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    (*state.borrow_mut()).num_contexts = num_contexts;
    object!(
        dc_prediction_errors,
        (CxxVector<CxxVector<i16>>),
        |dc_prediction_errors| Constructor::construct(
            (dc_prediction_errors.clone()),
            ((num_components),)
        )
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                CxxVector::resize(
                    (CxxVector::element((dc_prediction_errors.as_pointer()).bind_lvalue(), (i)))
                        .bind_lvalue(),
                    (({
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.width_in_blocks)
                    } * {
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.height_in_blocks)
                    }) as usize),
                );
                let __rhs = CxxVector::data(
                    (CxxVector::element((dc_prediction_errors.as_pointer()).bind_lvalue(), (i)))
                        .bind_lvalue(),
                );
                field!(
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i)),
                    dc_prediction_errors
                )
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    if !({ PredictDCCoeffs_185((state.as_pointer())) }) {
        return false;
    }
    object!(block_state, (CxxVector<CxxVector<u8>>), |block_state| {
        Constructor::construct((block_state.clone()), ((num_components),))
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                CxxVector::resize(
                    (CxxVector::element((block_state.as_pointer()).bind_lvalue(), (i)))
                        .bind_lvalue(),
                    (({
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.width_in_blocks)
                    } * {
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.height_in_blocks)
                    }) as usize),
                );
                let __rhs = CxxVector::data(
                    (CxxVector::element((block_state.as_pointer()).bind_lvalue(), (i)))
                        .bind_lvalue(),
                );
                field!(
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i)),
                    block_state
                )
                .write(__rhs);
            }
            i.prefix_inc();
        }
    }
    ({ EncodeDC_187((state.as_pointer())) });
    ({ EncodeAC_188((state.as_pointer())) });
    object!(
        entropy_codes,
        (Option<Value<brunsli_internal_enc_EntropyCodes>>),
        |entropy_codes| ({ PrepareEntropyCodes_189(entropy_codes.clone(), (state.as_pointer()),) })
    );
    (*state.borrow_mut()).entropy_codes = ({ (*entropy_codes.borrow()).as_pointer() });
    return ({
        BrunsliSerialize_190(
            (state.as_pointer()),
            LvalueRef::bind((jpg).clone()),
            0_u32,
            data,
            len,
        )
    });
}
thread_local!(
    pub static kMaxBypassHeaderSize_192: Value<usize> = Rc::new(RefCell::new(((5 * 6) as usize)));
);
pub fn GetBrunsliBypassSize_193(mut jpg_size: usize) -> usize {
    return ((jpg_size).wrapping_add(kBrunsliSignatureSize_43.with(|rc| *rc.borrow())))
        .wrapping_add(kMaxBypassHeaderSize_192.with(|rc| *rc.borrow()));
}
pub fn EncodeOriginalJpg_194(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_enc_State>,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let jpg = jpg.as_pointer();
    if ((jpg.with(|__s| __s.original_jpg.clone())).is_null())
        || ({ jpg.with(|__s| __s.original_jpg_size) } > { (len.read()) })
    {
        return false;
    }
    {
        let mut __tmp_43 = { (data).to_any() };
        (__tmp_43).memcpy(
            &((jpg.with(|__s| __s.original_jpg.clone())).to_any()),
            (jpg.with(|__s| __s.original_jpg_size)),
        );
        ((__tmp_43).clone())
    };
    len.write(jpg.with(|__s| __s.original_jpg_size));
    return true;
}
pub fn BrunsliEncodeJpegBypass_195(
    mut jpg_data: Ptr<u8>,
    mut jpg_data_len: usize,
    mut data: Ptr<u8>,
    mut len: Ptr<usize>,
) -> bool {
    let pos: Value<usize> = Rc::new(RefCell::new(0_usize));
    if !({ EncodeSignature_171((len.read()), (data).clone(), (pos.as_pointer())) }) {
        return false;
    }
    object!(jpg, brunsli_JPEGData::constructor_1());
    if !({
        ReadJpeg_196(
            (jpg_data).clone(),
            jpg_data_len,
            brunsli_JpegReadMode_JPEG_READ_HEADER,
            (jpg.as_pointer()),
        )
    }) {
        (*jpg.borrow_mut()).width = 0;
        (*jpg.borrow_mut()).height = 0;
        CxxVector::resize(
            (field_ptr!(jpg.as_pointer(), components)).bind_lvalue(),
            (1_usize),
        );
        field!(
            CxxVector::element(
                (field_ptr!(jpg.as_pointer(), components)).bind_lvalue(),
                (0_usize)
            ),
            h_samp_factor
        )
        .write(1);
        field!(
            CxxVector::element(
                (field_ptr!(jpg.as_pointer(), components)).bind_lvalue(),
                (0_usize)
            ),
            v_samp_factor
        )
        .write(1);
    }
    (*jpg.borrow_mut()).version = kFallbackVersion_2.with(|rc| *rc.borrow());
    (*jpg.borrow_mut()).original_jpg = (jpg_data).clone();
    (*jpg.borrow_mut()).original_jpg_size = jpg_data_len;
    object!(state, brunsli_internal_enc_State::constructor_1());
    if !({
        EncodeSection_180(
            LvalueRef::bind(jpg.as_pointer()),
            (state.as_pointer()),
            kBrunsliHeaderTag_31.with(|rc| *rc.borrow()),
            FnPtr::<
                fn(
                    LvalueRef<Const<brunsli_JPEGData>>,
                    Ptr<brunsli_internal_enc_State>,
                    Ptr<u8>,
                    Ptr<usize>,
                ) -> bool,
            >::new(EncodeHeader_173),
            1_usize,
            (len.read()),
            (data).clone(),
            (pos.as_pointer()),
        )
    }) {
        return false;
    }
    if !({
        EncodeSection_180(
            LvalueRef::bind(jpg.as_pointer()),
            (state.as_pointer()),
            kBrunsliOriginalJpgTag_38.with(|rc| *rc.borrow()),
            FnPtr::<
                fn(
                    LvalueRef<Const<brunsli_JPEGData>>,
                    Ptr<brunsli_internal_enc_State>,
                    Ptr<u8>,
                    Ptr<usize>,
                ) -> bool,
            >::new(EncodeOriginalJpg_194),
            ({ Base128Size_146(jpg_data_len) }),
            (len.read()),
            (data).clone(),
            (pos.as_pointer()),
        )
    }) {
        return false;
    }
    len.write({ (*pos.borrow()) });
    return true;
}
thread_local!(
    static kGrowMult_165: Value<f64> = Rc::new(RefCell::new(1.2_f64));
);
thread_local!(
    static kSpan_169: Value<i32> = Rc::new(RefCell::new(16));
);
thread_local!(
    static kStride_182: Value<i32> = Rc::new(RefCell::new(5));
);
thread_local!(
    static kContextBits_184: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 6, 6, 6,
        6, 6, 6,
    ])));
);
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HistogramPair {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HistogramPair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_HistogramPair {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_Histogram {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_internal_enc_Histogram {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_internal_enc_Histogram::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_Histogram {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ANSTable {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_DataStream_CodeWord {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_internal_enc_ComponentMeta {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_ANSTable {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ANSTable {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_internal_enc_DataStream_CodeWord {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_DataStream_CodeWord {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_internal_enc_ComponentMeta {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_enc_ComponentMeta {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_ComponentStateDC {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_ComponentStateDC::constructor_1(__return.clone());
    }
}
impl Constructor<()> for brunsli_ComponentState {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_ComponentState::constructor_1(__return.clone());
    }
}
impl Constructor<()> for brunsli_JPEGComponent {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_JPEGComponent::constructor_1(__return.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct brunsli_HuffmanTree {
    #[offset(0)]
    pub total_count: u32,
    #[offset(4)]
    pub index_left: i16,
    #[offset(6)]
    pub index_right_or_value: i16,
}
impl brunsli_HuffmanTree {
    pub fn constructor_1(this: Ptr<Self>, mut count: u32, mut left: i16, mut right: i16) {
        field!(this, total_count).write(count);
        field!(this, index_left).write(left);
        field!(this, index_right_or_value).write(right);
    }
}
pub fn StoreVarLenUint8_197(mut n: usize, mut storage: Ptr<brunsli_Storage>) {
    if (n == 0_usize) {
        ({ WriteBits_120(1_usize, 0_u64, (storage).clone()) });
    } else {
        ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
        let mut nbits: usize = (({ Log2FloorNonZero_74((n as u32)) }) as usize);
        ({ WriteBits_120(3_usize, (nbits as u64), (storage).clone()) });
        ({
            WriteBits_120(
                nbits,
                ((n).wrapping_sub((1_usize << nbits)) as u64),
                (storage).clone(),
            )
        });
    }
}
pub fn IndexOf_198(v: LvalueRef<Const<CxxVector<u32>>>, mut value: u32) -> usize {
    let v = v.as_pointer();
    let mut i: usize = 0_usize;
    'loop_: while ({ i } < { CxxVector::size(((v).clone()).bind_lvalue_const()) }) {
        'for_body: {
            if ({ (CxxVector::element_const(((v).clone()).bind_lvalue_const(), (i)).read()) } == {
                value
            }) {
                return i;
            }
        }
        i.prefix_inc();
    }
    return i;
}
pub fn MoveToFront_199(mut v: Ptr<CxxVector<u32>>, mut index: usize) {
    let mut value: u32 = (CxxVector::element(((v).clone()).bind_lvalue(), (index)).read());
    {
        let mut i: usize = index;
        'loop_: while (i != 0_usize) {
            'for_body: {
                let __rhs =
                    (CxxVector::element(((v).clone()).bind_lvalue(), ((i).wrapping_sub(1_usize)))
                        .read());
                CxxVector::element(((v).clone()).bind_lvalue(), (i)).write(__rhs);
            }
            i.prefix_dec();
        }
    }
    CxxVector::element(((v).clone()).bind_lvalue(), (0_usize)).write(value);
}
pub fn MoveToFrontTransform_200(
    __return: Ptr<CxxVector<u32>>,
    v: LvalueRef<Const<CxxVector<u32>>>,
) {
    let v = v.as_pointer();
    if CxxVector::empty(((v).clone()).bind_lvalue_const()) {
        Constructor::construct((__return.clone()), (((v).clone()).bind_lvalue_const(),));
        return;
    }
    let mut max_value: u32 = {
        temporary!(__tmp_1: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((Indirection::indirection(
            (temporary!(__tmp_0, {
                let __it = (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(CxxVector::begin_const(
                        ((v).clone()).bind_lvalue_const()
                    )))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxVector::end_const(
                        ((v).clone()).bind_lvalue_const()
                    )))
                ))
                .bind_parameter_object();
                object!(__best, RandomAccessIterator<u32>, |__this| {
                    Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                });
                if NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    while NotEqualComparable::is_not_equal(
                        __it.as_pointer().bind_lvalue_const(),
                        __last.as_pointer().bind_lvalue_const(),
                    ) {
                        if LessThanComparable::is_less(
                            Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        ) {
                            CopyAssignable::copy_assign(
                                __best.as_pointer().bind_lvalue(),
                                __it.as_pointer().bind_lvalue_const(),
                            );
                        }
                        PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                    }
                }
                Constructor::construct(
                    (__tmp_0.as_pointer()),
                    (__best.as_pointer().bind_rvalue(),),
                );
            }))
            .bind_lvalue_const(),
        ))
        .as_pointer()
        .read())
    };
    object!(mtf, (CxxVector<u32>), |mtf| Constructor::construct(
        (mtf.clone()),
        ((((max_value).wrapping_add(1_u32)) as usize),)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i <= max_value) {
            'for_body: {
                CxxVector::element((mtf.as_pointer()).bind_lvalue(), (i as usize)).write(i);
            }
            i.prefix_inc();
        }
    }
    object!(result, (CxxVector<u32>), |result| Constructor::construct(
        (result.clone()),
        ((CxxVector::size(((v).clone()).bind_lvalue_const())),)
    ));
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((v).clone()).bind_lvalue_const()) }) {
            'for_body: {
                let mut index: usize = ({
                    IndexOf_198(
                        LvalueRef::bind(mtf.as_pointer()),
                        (CxxVector::element_const(((v).clone()).bind_lvalue_const(), (i)).read()),
                    )
                });
                if !(index < CxxVector::size((mtf.as_pointer()).bind_lvalue_const())) {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"context_map_encode.cc"),
                            60,
                            Ptr::<i8>::from_string_literal(b"MoveToFrontTransform"),
                        )
                    });
                    'loop_: while true {}
                };
                CxxVector::element((result.as_pointer()).bind_lvalue(), (i)).write((index as u32));
                ({ MoveToFront_199((mtf.as_pointer()), index) });
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn RunLengthCodeZeros_201(
    v_in: LvalueRef<Const<CxxVector<u32>>>,
    mut max_run_length_prefix: Ptr<u32>,
    mut v_out: Ptr<CxxVector<u32>>,
    mut extra_bits: Ptr<CxxVector<u32>>,
) {
    let v_in = v_in.as_pointer();
    let mut max_reps: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((v_in).clone()).bind_lvalue_const()) }) {
            'loop_: while ({ i } < { CxxVector::size(((v_in).clone()).bind_lvalue_const()) })
                && ((CxxVector::element_const(((v_in).clone()).bind_lvalue_const(), (i)).read())
                    != 0_u32)
            {
                i.prefix_inc();
            }
            let mut i0: usize = i;
            'loop_: while ({ i } < { CxxVector::size(((v_in).clone()).bind_lvalue_const()) })
                && ((CxxVector::element_const(((v_in).clone()).bind_lvalue_const(), (i)).read())
                    == 0_u32)
            {
                i.prefix_inc();
            }
            {
                temporary!(__tmp_4: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_5: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                max_reps = (({
                    temporary!(__tmp_5 = Rc::new(RefCell::new((max_reps as u64))));
                    (match (temporary!(
                        __tmp_4 = Rc::new(RefCell::new(((i).wrapping_sub(i0) as u64)))
                    ),)
                    {
                        (__tmp_3,) => {
                            if LessThanComparable::is_less(
                                ((__tmp_3).clone()).clone().bind_lvalue_const(),
                                (__tmp_5.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                (__tmp_5.as_pointer())
                            } else {
                                ((__tmp_3).clone())
                            }
                        }
                    }
                    .read())
                }) as usize)
            };
        }
    }
    let max_prefix: Value<u32> = Rc::new(RefCell::new(
        (if (max_reps > 0_usize) {
            ({ Log2FloorNonZero_74((max_reps as u32)) })
        } else {
            0
        } as u32),
    ));
    (*max_prefix.borrow_mut()) = (if LessThanComparable::is_less(
        ((max_run_length_prefix).clone())
            .clone()
            .bind_lvalue_const(),
        (max_prefix.as_pointer()).clone().bind_lvalue_const(),
    ) {
        ((max_run_length_prefix).clone())
    } else {
        (max_prefix.as_pointer())
    }
    .read());
    max_run_length_prefix.write({ (*max_prefix.borrow()) });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { CxxVector::size(((v_in).clone()).bind_lvalue_const()) }) {
            if ((CxxVector::element_const(((v_in).clone()).bind_lvalue_const(), (i)).read())
                != 0_u32)
            {
                CxxVector::push_back_rvalue(
                    ((v_out).clone()).bind_lvalue(),
                    ((Rc::new(RefCell::new(
                        (CxxVector::element_const(((v_in).clone()).bind_lvalue_const(), (i))
                            .read())
                        .wrapping_add((max_run_length_prefix.read())),
                    )))
                    .as_pointer())
                    .bind_rvalue(),
                );
                CxxVector::push_back_rvalue(
                    ((extra_bits).clone()).bind_lvalue(),
                    ((Rc::new(RefCell::new(0_u32))).as_pointer()).bind_rvalue(),
                );
                i.prefix_inc();
            } else {
                let mut reps: u32 = 1_u32;
                {
                    let mut k: usize = (i).wrapping_add(1_usize);
                    'loop_: while ({ k } < {
                        CxxVector::size(((v_in).clone()).bind_lvalue_const())
                    }) && ((CxxVector::element_const(
                        ((v_in).clone()).bind_lvalue_const(),
                        (k),
                    )
                    .read())
                        == 0_u32)
                    {
                        'for_body: {
                            reps.prefix_inc();
                        }
                        k.prefix_inc();
                    }
                }
                i = { (i).wrapping_add((reps as usize)) };
                'loop_: while (reps != 0_u32) {
                    if (reps < (2_u32 << (*max_prefix.borrow()))) {
                        let run_length_prefix: Value<u32> =
                            Rc::new(RefCell::new((({ Log2FloorNonZero_74(reps) }) as u32)));
                        CxxVector::push_back(
                            ((v_out).clone()).bind_lvalue(),
                            (run_length_prefix.as_pointer()).bind_lvalue_const(),
                        );
                        CxxVector::push_back_rvalue(
                            ((extra_bits).clone()).bind_lvalue(),
                            ((Rc::new(RefCell::new(
                                (reps).wrapping_sub((1_u32 << (*run_length_prefix.borrow()))),
                            )))
                            .as_pointer())
                            .bind_rvalue(),
                        );
                        break;
                    } else {
                        CxxVector::push_back(
                            ((v_out).clone()).bind_lvalue(),
                            (max_prefix.as_pointer()).bind_lvalue_const(),
                        );
                        CxxVector::push_back_rvalue(
                            ((extra_bits).clone()).bind_lvalue(),
                            ((Rc::new(RefCell::new(
                                (1_u32 << (*max_prefix.borrow())).wrapping_sub((1_u32 as u32)),
                            )))
                            .as_pointer())
                            .bind_rvalue(),
                        );
                        reps = {
                            (reps).wrapping_sub(
                                (2_u32 << (*max_prefix.borrow())).wrapping_sub((1_u32 as u32)),
                            )
                        };
                    }
                }
            };
        }
    }
}
pub fn EncodeContextMap_164(
    context_map: LvalueRef<Const<CxxVector<u32>>>,
    mut num_clusters: usize,
    mut storage: Ptr<brunsli_Storage>,
) {
    let context_map = context_map.as_pointer();
    ({ StoreVarLenUint8_197((num_clusters).wrapping_sub(1_usize), (storage).clone()) });
    if (num_clusters == 1_usize) {
        return;
    }
    object!(
        transformed_symbols,
        (CxxVector<u32>),
        |transformed_symbols| ({
            MoveToFrontTransform_200(
                transformed_symbols.clone(),
                LvalueRef::bind((context_map).clone()),
            )
        })
    );
    object!(rle_symbols, (CxxVector<u32>), |rle_symbols| {
        Constructor::construct((rle_symbols.clone()), ())
    });
    object!(extra_bits, (CxxVector<u32>), |extra_bits| {
        Constructor::construct((extra_bits.clone()), ())
    });
    let max_run_length_prefix: Value<u32> = Rc::new(RefCell::new(6_u32));
    ({
        RunLengthCodeZeros_201(
            LvalueRef::bind(transformed_symbols.as_pointer()),
            (max_run_length_prefix.as_pointer()),
            (rle_symbols.as_pointer()),
            (extra_bits.as_pointer()),
        )
    });
    let symbol_histogram: Value<Box<[u32]>> = Rc::new(RefCell::new(
        (0..272).map(|_| 0_u32).collect::<Box<[u32]>>(),
    ));
    {
        let mut __tmp_6 = { (symbol_histogram.decay()).to_any() };
        (__tmp_6).memset((0) as u8, (::std::mem::size_of::<[u32; 272]>()));
        ((__tmp_6).clone())
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size((rle_symbols.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                (*symbol_histogram.borrow_mut())[(CxxVector::element(
                    (rle_symbols.as_pointer()).bind_lvalue(),
                    (i),
                )
                .read()) as usize]
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    let mut use_rle: bool = ((*max_run_length_prefix.borrow()) > 0_u32);
    ({ WriteBits_120(1_usize, (use_rle as u64), (storage).clone()) });
    if use_rle {
        ({
            WriteBits_120(
                4_usize,
                { (((*max_run_length_prefix.borrow()).wrapping_sub(1_u32)) as u64) },
                (storage).clone(),
            )
        });
    }
    let bit_depths: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..272).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let bit_codes: Value<Box<[u16]>> = Rc::new(RefCell::new(
        (0..272).map(|_| 0_u16).collect::<Box<[u16]>>(),
    ));
    {
        let mut __tmp_7 = { (bit_depths.decay()).to_any() };
        (__tmp_7).memset((0) as u8, (::std::mem::size_of::<[u8; 272]>()));
        ((__tmp_7).clone())
    };
    {
        let mut __tmp_8 = { (bit_codes.decay()).to_any() };
        (__tmp_8).memset((0) as u8, (::std::mem::size_of::<[u16; 272]>()));
        ((__tmp_8).clone())
    };
    ({
        BuildAndStoreHuffmanTree_202(
            symbol_histogram.decay(),
            { (num_clusters).wrapping_add(((*max_run_length_prefix.borrow()) as usize)) },
            bit_depths.decay(),
            bit_codes.decay(),
            (storage).clone(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size((rle_symbols.as_pointer()).bind_lvalue_const())) {
            'for_body: {
                ({
                    WriteBits_120(
                        {
                            ((*bit_depths.borrow())[(CxxVector::element(
                                (rle_symbols.as_pointer()).bind_lvalue(),
                                (i),
                            )
                            .read()) as usize] as usize)
                        },
                        {
                            ((*bit_codes.borrow())[(CxxVector::element(
                                (rle_symbols.as_pointer()).bind_lvalue(),
                                (i),
                            )
                            .read()) as usize] as u64)
                        },
                        (storage).clone(),
                    )
                });
                if ((CxxVector::element((rle_symbols.as_pointer()).bind_lvalue(), (i)).read())
                    > 0_u32)
                    && ((CxxVector::element((rle_symbols.as_pointer()).bind_lvalue(), (i)).read())
                        <= (*max_run_length_prefix.borrow()))
                {
                    ({
                        WriteBits_120(
                            ((CxxVector::element((rle_symbols.as_pointer()).bind_lvalue(), (i))
                                .read()) as usize),
                            ((CxxVector::element((extra_bits.as_pointer()).bind_lvalue(), (i))
                                .read()) as u64),
                            (storage).clone(),
                        )
                    });
                }
            }
            i.prefix_inc();
        }
    }
    ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
}
pub fn GetPopulationCountPrecision_203(mut logcount: u32) -> u32 {
    return (((logcount).wrapping_add(1_u32)) >> 1);
}
thread_local!(
    pub static kHistogramLengthBitLengths_204: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            8_u8, 8_u8, 6_u8, 6_u8, 6_u8, 5_u8, 4_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 4_u8,
            5_u8, 7_u8,
        ])));
);
thread_local!(
    pub static kHistogramLengthSymbols_205: Value<Box<[u16]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            127_u16, 255_u16, 15_u16, 47_u16, 31_u16, 7_u16, 3_u16, 0_u16, 4_u16, 2_u16, 6_u16,
            1_u16, 5_u16, 11_u16, 23_u16, 63_u16,
        ])));
);
thread_local!(
    pub static kLogCountBitLengths_206: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            5_u8, 4_u8, 4_u8, 4_u8, 3_u8, 3_u8, 2_u8, 3_u8, 3_u8, 6_u8, 6_u8,
        ])));
);
thread_local!(
    pub static kLogCountSymbols_207: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        15_u16, 3_u16, 11_u16, 7_u16, 2_u16, 6_u16, 0_u16, 1_u16, 5_u16, 31_u16, 63_u16,
    ])));
);
pub fn SmallestIncrement_208(mut count: i32) -> i32 {
    if !(count > 0) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                39,
                Ptr::<i8>::from_string_literal(b"SmallestIncrement"),
            )
        });
        'loop_: while true {}
    };
    let mut bits: i32 = ({ Log2FloorNonZero_74((count as u32)) });
    let mut drop_bits: i32 =
        (((bits as u32).wrapping_sub(({ GetPopulationCountPrecision_203((bits as u32)) }))) as i32);
    return (1 << drop_bits);
}
pub fn RebalanceHistogram_209(
    mut targets: Ptr<f32>,
    mut max_symbol: i32,
    mut table_size: i32,
    mut omit_pos: Ptr<i32>,
    mut counts: Ptr<i32>,
) -> bool {
    if !(table_size >= 2) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                48,
                Ptr::<i8>::from_string_literal(b"RebalanceHistogram"),
            )
        });
        'loop_: while true {}
    };
    let mut sum: i32 = 0;
    let mut sum_nonrounded: f32 = (0_f64 as f32);
    let mut remainder_pos: i32 = -1_i32;
    let mut remainder_log: i32 = -1_i32;
    {
        let mut n: i32 = 0;
        'loop_: while (n < max_symbol) {
            'for_body: {
                if ((elem!(targets, n).read()) > 0_f32) {
                    sum_nonrounded += (elem!(targets, n).read());
                    elem!(counts, n)
                        .write((((((elem!(targets, n).read()) as f64) + 0.5_f64) as u32) as i32));
                    if ((elem!(counts, n).read()) == 0) {
                        elem!(counts, n).write(1);
                    }
                    if ({ (elem!(counts, n).read()) } == { table_size }) {
                        elem!(counts, n).write((table_size - 1));
                    }
                    let mut inc: i32 = ({ SmallestIncrement_208((elem!(counts, n).read())) });
                    {
                        let __rhs = ({ (elem!(counts, n).read()) } & { (inc - 1) });
                        elem!(counts, n).with_mut(|__v| *__v = *__v - __rhs)
                    };
                    let mut target: f32 = if false {
                        (sum_nonrounded - (sum as f32))
                    } else {
                        (elem!(targets, n).read())
                    };
                    if ((elem!(counts, n).read()) == 0)
                        || (({ target } > {
                            (({ (elem!(counts, n).read()) } + { (inc / 2) }) as f32)
                        }) && ({ ({ (elem!(counts, n).read()) } + { inc }) } < { table_size }))
                    {
                        {
                            elem!(counts, n).with_mut(|__v| *__v = *__v + inc)
                        };
                    }
                    sum += (elem!(counts, n).read());
                    let mut count_log: i32 =
                        ({ Log2FloorNonZero_74(((elem!(counts, n).read()) as u32)) });
                    if (count_log > remainder_log) {
                        remainder_pos = n;
                        remainder_log = count_log;
                    }
                }
            }
            n.prefix_inc();
        }
    }
    if !(remainder_pos != -1_i32) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                81,
                Ptr::<i8>::from_string_literal(b"RebalanceHistogram"),
            )
        });
        'loop_: while true {}
    };
    {
        elem!(counts, remainder_pos).with_mut(|__v| *__v = *__v - (sum - table_size))
    };
    omit_pos.write(remainder_pos);
    return ((elem!(counts, remainder_pos).read()) > 0);
}
pub fn RebalanceHistogram_210(
    mut targets: Ptr<f32>,
    mut max_symbol: i32,
    mut table_size: i32,
    mut omit_pos: Ptr<i32>,
    mut counts: Ptr<i32>,
) -> bool {
    if !(table_size >= 2) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                48,
                Ptr::<i8>::from_string_literal(b"RebalanceHistogram"),
            )
        });
        'loop_: while true {}
    };
    let mut sum: i32 = 0;
    let mut sum_nonrounded: f32 = (0_f64 as f32);
    let mut remainder_pos: i32 = -1_i32;
    let mut remainder_log: i32 = -1_i32;
    {
        let mut n: i32 = 0;
        'loop_: while (n < max_symbol) {
            'for_body: {
                if ((elem!(targets, n).read()) > 0_f32) {
                    sum_nonrounded += (elem!(targets, n).read());
                    elem!(counts, n)
                        .write((((((elem!(targets, n).read()) as f64) + 0.5_f64) as u32) as i32));
                    if ((elem!(counts, n).read()) == 0) {
                        elem!(counts, n).write(1);
                    }
                    if ({ (elem!(counts, n).read()) } == { table_size }) {
                        elem!(counts, n).write((table_size - 1));
                    }
                    let mut inc: i32 = ({ SmallestIncrement_208((elem!(counts, n).read())) });
                    {
                        let __rhs = ({ (elem!(counts, n).read()) } & { (inc - 1) });
                        elem!(counts, n).with_mut(|__v| *__v = *__v - __rhs)
                    };
                    let mut target: f32 = if true {
                        (sum_nonrounded - (sum as f32))
                    } else {
                        (elem!(targets, n).read())
                    };
                    if ((elem!(counts, n).read()) == 0)
                        || (({ target } > {
                            (({ (elem!(counts, n).read()) } + { (inc / 2) }) as f32)
                        }) && ({ ({ (elem!(counts, n).read()) } + { inc }) } < { table_size }))
                    {
                        {
                            elem!(counts, n).with_mut(|__v| *__v = *__v + inc)
                        };
                    }
                    sum += (elem!(counts, n).read());
                    let mut count_log: i32 =
                        ({ Log2FloorNonZero_74(((elem!(counts, n).read()) as u32)) });
                    if (count_log > remainder_log) {
                        remainder_pos = n;
                        remainder_log = count_log;
                    }
                }
            }
            n.prefix_inc();
        }
    }
    if !(remainder_pos != -1_i32) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                81,
                Ptr::<i8>::from_string_literal(b"RebalanceHistogram"),
            )
        });
        'loop_: while true {}
    };
    {
        elem!(counts, remainder_pos).with_mut(|__v| *__v = *__v - (sum - table_size))
    };
    omit_pos.write(remainder_pos);
    return ((elem!(counts, remainder_pos).read()) > 0);
}
pub fn NormalizeCounts_124(
    mut counts: Ptr<i32>,
    mut omit_pos: Ptr<i32>,
    mut length: i32,
    mut precision_bits: i32,
    mut num_symbols: Ptr<i32>,
    mut symbols: Ptr<i32>,
) {
    if !(precision_bits > 0) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                89,
                Ptr::<i8>::from_string_literal(b"NormalizeCounts"),
            )
        });
        'loop_: while true {}
    };
    let mut table_size: i32 = (1 << precision_bits);
    let mut total: u64 = 0_u64;
    let mut max_symbol: i32 = 0;
    let mut symbol_count: i32 = 0;
    {
        let mut n: i32 = 0;
        'loop_: while (n < length) {
            'for_body: {
                total = { (total).wrapping_add(((elem!(counts, n).read()) as u64)) };
                if ((elem!(counts, n).read()) > 0) {
                    if (symbol_count < kMaxNumSymbolsForSmallCode_121.with(|rc| *rc.borrow())) {
                        elem!(symbols, symbol_count).write(n);
                    }
                    symbol_count.prefix_inc();
                    max_symbol = (n + 1);
                }
            }
            n.prefix_inc();
        }
    }
    num_symbols.write(symbol_count);
    if (symbol_count == 0) {
        return;
    }
    if (symbol_count == 1) {
        elem!(counts, (elem!(symbols, 0).read())).write(table_size);
        return;
    }
    if !(symbol_count <= table_size) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                112,
                Ptr::<i8>::from_string_literal(b"NormalizeCounts"),
            )
        });
        'loop_: while true {}
    };
    let mut norm: f32 = ((1_f32 * (table_size as f32)) / (total as f32));
    let targets: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..18).map(|_| 0_f32).collect::<Box<[f32]>>()));
    {
        let mut n: i32 = 0;
        'loop_: while (n < max_symbol) {
            'for_body: {
                (*targets.borrow_mut())[(n) as usize] =
                    ({ norm } * { ((elem!(counts, n).read()) as f32) });
            }
            n.prefix_inc();
        }
    }
    if !({
        RebalanceHistogram_209(
            targets.decay(),
            max_symbol,
            table_size,
            (omit_pos).clone(),
            (counts).clone(),
        )
    }) {
        if !({
            RebalanceHistogram_210(
                targets.decay(),
                max_symbol,
                table_size,
                (omit_pos).clone(),
                (counts).clone(),
            )
        }) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                    126,
                    Ptr::<i8>::from_string_literal(b"NormalizeCounts"),
                )
            });
            'loop_: while true {}
        };
    }
}
pub fn EncodeCounts_125(
    mut counts: Ptr<i32>,
    mut omit_pos: i32,
    mut num_symbols: i32,
    mut symbols: Ptr<i32>,
    mut storage: Ptr<brunsli_Storage>,
) {
    let mut max_bits: i32 = 5;
    if (num_symbols <= 2) {
        ({ WriteBits_120(1_usize, 1_u64, (storage).clone()) });
        if (num_symbols == 0) {
            ({ WriteBits_120(((max_bits + 1) as usize), 0_u64, (storage).clone()) });
        } else {
            ({ WriteBits_120(1_usize, ((num_symbols - 1) as u64), (storage).clone()) });
            {
                let mut i: i32 = 0;
                'loop_: while (i < num_symbols) {
                    'for_body: {
                        ({
                            WriteBits_120(
                                (max_bits as usize),
                                ((elem!(symbols, i).read()) as u64),
                                (storage).clone(),
                            )
                        });
                    }
                    i.prefix_inc();
                }
            }
        }
        if (num_symbols == 2) {
            ({
                WriteBits_120(
                    (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as usize),
                    ((elem!(counts, (elem!(symbols, 0).read())).read()) as u64),
                    (storage).clone(),
                )
            });
        }
    } else {
        ({ WriteBits_120(1_usize, 0_u64, (storage).clone()) });
        let mut length: i32 = 0;
        let logcounts: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i32; 18])));
        let omit_log: Value<i32> = Rc::new(RefCell::new(0));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 18) {
                'for_body: {
                    if !({ (elem!(counts, i).read()) } <= {
                        BRUNSLI_ANS_TAB_SIZE_1.with(|rc| *rc.borrow())
                    }) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                                155,
                                Ptr::<i8>::from_string_literal(b"EncodeCounts"),
                            )
                        });
                        'loop_: while true {}
                    };
                    if !((elem!(counts, i).read()) >= 0) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                                156,
                                Ptr::<i8>::from_string_literal(b"EncodeCounts"),
                            )
                        });
                        'loop_: while true {}
                    };
                    if (i == omit_pos) {
                        length = (i + 1);
                    } else if ((elem!(counts, i).read()) > 0) {
                        let __rhs =
                            (({ Log2FloorNonZero_74(((elem!(counts, i).read()) as u32)) }) + 1);
                        (*logcounts.borrow_mut())[(i) as usize] = __rhs;
                        length = (i + 1);
                        if (i < omit_pos) {
                            {
                                temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                (*omit_log.borrow_mut()) = (match (temporary!(
                                    __tmp_1 = Rc::new(RefCell::new(
                                        ((*logcounts.borrow())[(i) as usize] + 1)
                                    ))
                                ),)
                                {
                                    (__tmp_0,) => {
                                        if LessThanComparable::is_less(
                                            (omit_log.as_pointer()).clone().bind_lvalue_const(),
                                            ((__tmp_0).clone()).clone().bind_lvalue_const(),
                                        ) {
                                            ((__tmp_0).clone())
                                        } else {
                                            (omit_log.as_pointer())
                                        }
                                    }
                                }
                                .read())
                            };
                        } else {
                            (*omit_log.borrow_mut()) = (if LessThanComparable::is_less(
                                (omit_log.as_pointer()).clone().bind_lvalue_const(),
                                (logcounts.decay().offset(i)).clone().bind_lvalue_const(),
                            ) {
                                (logcounts.decay().offset(i))
                            } else {
                                (omit_log.as_pointer())
                            }
                            .read());
                        }
                    }
                }
                i.prefix_inc();
            }
        }
        (*logcounts.borrow_mut())[(omit_pos) as usize] = (*omit_log.borrow());
        ({
            WriteBits_120(
                (({
                    let __idx0 = (length - 3) as usize;
                    kHistogramLengthBitLengths_204.with(|rc| rc.borrow()[__idx0])
                }) as usize),
                (({
                    let __idx0 = (length - 3) as usize;
                    kHistogramLengthSymbols_205.with(|rc| rc.borrow()[__idx0])
                }) as u64),
                (storage).clone(),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while (i < length) {
                'for_body: {
                    ({
                        WriteBits_120(
                            (({
                                let __idx0 = ((*logcounts.borrow())[(i) as usize]) as usize;
                                kLogCountBitLengths_206.with(|rc| rc.borrow()[__idx0])
                            }) as usize),
                            (({
                                let __idx0 = ((*logcounts.borrow())[(i) as usize]) as usize;
                                kLogCountSymbols_207.with(|rc| rc.borrow()[__idx0])
                            }) as u64),
                            (storage).clone(),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i < length) {
                'for_body: {
                    if ((*logcounts.borrow())[(i) as usize] > 1) && (i != omit_pos) {
                        let mut bitcount: i32 = (({
                            GetPopulationCountPrecision_203({
                                (((*logcounts.borrow())[(i) as usize] - 1) as u32)
                            })
                        }) as i32);
                        let mut drop_bits: i32 =
                            (((*logcounts.borrow())[(i) as usize] - 1) - bitcount);
                        if !(({ (elem!(counts, i).read()) } & { ((1 << drop_bits) - 1) }) == 0) {
                            ({
                                BrunsliDumpAndAbort_79(
                                    Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                                    184,
                                    Ptr::<i8>::from_string_literal(b"EncodeCounts"),
                                )
                            });
                            'loop_: while true {}
                        };
                        ({
                            WriteBits_120(
                                (bitcount as usize),
                                (({ ({ (elem!(counts, i).read()) } >> { drop_bits }) } - {
                                    (1 << bitcount)
                                }) as u64),
                                (storage).clone(),
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
    }
}
pub fn PopulationCost_131(mut data: Ptr<i32>, mut total_count: i32) -> f64 {
    if (total_count == 0) {
        return 7_f64;
    }
    let mut entropy_bits: f64 =
        ((total_count * BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())) as f64);
    let mut histogram_bits: i32 = 0;
    let mut count: i32 = 0;
    let mut length: i32 = 0;
    if (total_count > BRUNSLI_ANS_TAB_SIZE_1.with(|rc| *rc.borrow())) {
        let mut total: u64 = (total_count as u64);
        {
            let mut i: i32 = 0;
            'loop_: while (i < 18) {
                'for_body: {
                    if ((elem!(data, i).read()) > 0) {
                        count.prefix_inc();
                        length = i;
                    }
                }
                i.prefix_inc();
            }
        }
        if (count == 1) {
            return 7_f64;
        }
        length.prefix_inc();
        let mut max0: u64 = (((total).wrapping_mul((length as u64)))
            >> (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as u64));
        let mut max1: u64 = (((max0).wrapping_mul((length as u64)))
            >> (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as u64));
        let mut min_base: u64 = ((((total).wrapping_add(max0)).wrapping_add(max1))
            >> (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as u64));
        total = { (total).wrapping_add((min_base).wrapping_mul((count as u64))) };
        let mut kFixBits: i64 = 32_i64;
        let mut kFixOne: i64 = (1_i64 << kFixBits);
        let mut kDescaleBits: i64 =
            (kFixBits - (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as i64));
        let mut kDescaleOne: i64 = (1_i64 << kDescaleBits);
        let mut kDescaleMask: i64 = (kDescaleOne - 1_i64);
        let mut mult: u32 = (((kFixOne as u64).wrapping_div(total)) as u32);
        let mut error: u32 = (((kFixOne as u64).wrapping_rem(total)) as u32);
        let mut cumul: u32 = error;
        if ((error as i64) < kDescaleOne) {
            cumul = { ((cumul as i64) + ((kDescaleOne - (error as i64)) >> 1)) as u32 };
        }
        if ((elem!(data, 0).read()) > 0) {
            let mut c: u64 = ((((elem!(data, 0).read()) as u64).wrapping_add(min_base))
                .wrapping_mul((mult as u64)))
            .wrapping_add((cumul as u64));
            let mut c_descaled: u64 = (c >> kDescaleBits);
            if !(c_descaled < (1_u64 << 31)) {
                ({
                    BrunsliDumpAndAbort_79(
                        Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                        236,
                        Ptr::<i8>::from_string_literal(b"PopulationCost"),
                    )
                });
                'loop_: while true {}
            };
            let mut log2count: f64 = ({ FastLog2_127((c_descaled as i32)) });
            entropy_bits -= ({ ((elem!(data, 0).read()) as f64) } * { log2count });
            cumul = ((c & (kDescaleMask as u64)) as u32);
        }
        {
            let mut i: i32 = 1;
            'loop_: while (i < length) {
                'for_body: {
                    if ((elem!(data, i).read()) > 0) {
                        let mut c: u64 = ((((elem!(data, i).read()) as u64)
                            .wrapping_add(min_base))
                        .wrapping_mul((mult as u64)))
                        .wrapping_add((cumul as u64));
                        let mut c_descaled: u64 = (c >> kDescaleBits);
                        if !(c_descaled < (1_u64 << 31)) {
                            ({
                                BrunsliDumpAndAbort_79(
                                    Ptr::<i8>::from_string_literal(b"histogram_encode.cc"),
                                    245,
                                    Ptr::<i8>::from_string_literal(b"PopulationCost"),
                                )
                            });
                            'loop_: while true {}
                        };
                        let mut log2count: f64 = ({ FastLog2_127((c_descaled as i32)) });
                        let mut log2floor: i32 = (log2count as i32);
                        entropy_bits -= ({ ((elem!(data, i).read()) as f64) } * { log2count });
                        histogram_bits += log2floor;
                        histogram_bits += (({
                            let __idx0 = (log2floor + 1) as usize;
                            kLogCountBitLengths_206.with(|rc| rc.borrow()[__idx0])
                        }) as i32);
                        cumul = ((c & (kDescaleMask as u64)) as u32);
                    } else {
                        histogram_bits += (({
                            let __idx0 = (0) as usize;
                            kLogCountBitLengths_206.with(|rc| rc.borrow()[__idx0])
                        }) as i32);
                    }
                }
                i.prefix_inc();
            }
        }
    } else {
        let mut log2norm: f64 = ((BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as f64)
            - ({ FastLog2_127(total_count) }));
        if ((elem!(data, 0).read()) > 0) {
            let mut log2count: f64 =
                ({ ({ FastLog2_127((elem!(data, 0).read())) }) } + { log2norm });
            entropy_bits -= ({ ((elem!(data, 0).read()) as f64) } * { log2count });
            length = 0;
            count.prefix_inc();
        }
        {
            let mut i: i32 = 1;
            'loop_: while (i < 18) {
                'for_body: {
                    if ((elem!(data, i).read()) > 0) {
                        let mut log2count: f64 =
                            ({ ({ FastLog2_127((elem!(data, i).read())) }) } + { log2norm });
                        let mut log2floor: i32 = (log2count as i32);
                        entropy_bits -= ({ ((elem!(data, i).read()) as f64) } * { log2count });
                        if (log2floor >= BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())) {
                            log2floor = (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) - 1);
                        }
                        histogram_bits = {
                            ((histogram_bits as u32).wrapping_add(
                                ({ GetPopulationCountPrecision_203((log2floor as u32)) }),
                            )) as i32
                        };
                        histogram_bits += (({
                            let __idx0 = (log2floor + 1) as usize;
                            kLogCountBitLengths_206.with(|rc| rc.borrow()[__idx0])
                        }) as i32);
                        length = i;
                        count.prefix_inc();
                    } else {
                        histogram_bits += (({
                            let __idx0 = (0) as usize;
                            kLogCountBitLengths_206.with(|rc| rc.borrow()[__idx0])
                        }) as i32);
                    }
                }
                i.prefix_inc();
            }
        }
        length.prefix_inc();
    }
    if (count == 1) {
        return 7_f64;
    }
    if (count == 2) {
        return (((((entropy_bits as i32) + 1) + 12)
            + BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())) as f64);
    }
    histogram_bits += (({
        let __idx0 = (length - 3) as usize;
        kHistogramLengthBitLengths_204.with(|rc| rc.borrow()[__idx0])
    }) as i32);
    return (((histogram_bits + (entropy_bits as i32)) + 1) as f64);
}
thread_local!(
    pub static kCodeLengthCodes_211: Value<i32> = Rc::new(RefCell::new(18));
);
pub fn StoreHuffmanTreeOfHuffmanTreeToBitMask_212(
    mut num_codes: i32,
    mut code_length_bitdepth: Ptr<u8>,
    mut storage: Ptr<brunsli_Storage>,
) {
    let mut codes_to_store: usize = (kCodeLengthCodes_211.with(|rc| *rc.borrow()) as usize);
    if (num_codes > 1) {
        'loop_: while (codes_to_store > 0_usize) {
            'for_body: {
                if (((elem!(
                    code_length_bitdepth,
                    ({
                        let __idx0 = ((codes_to_store).wrapping_sub(1_usize)) as usize;
                        kStorageOrder_213.with(|rc| rc.borrow()[__idx0])
                    })
                )
                .read()) as i32)
                    != 0)
                {
                    break 'loop_;
                }
            }
            codes_to_store.prefix_dec();
        }
    }
    let mut skip_some: usize = 0_usize;
    if (((elem!(
        code_length_bitdepth,
        ({
            let __idx0 = (0) as usize;
            kStorageOrder_213.with(|rc| rc.borrow()[__idx0])
        })
    )
    .read()) as i32)
        == 0)
        && (((elem!(
            code_length_bitdepth,
            ({
                let __idx0 = (1) as usize;
                kStorageOrder_213.with(|rc| rc.borrow()[__idx0])
            })
        )
        .read()) as i32)
            == 0)
    {
        skip_some = 2_usize;
        if (((elem!(
            code_length_bitdepth,
            ({
                let __idx0 = (2) as usize;
                kStorageOrder_213.with(|rc| rc.borrow()[__idx0])
            })
        )
        .read()) as i32)
            == 0)
        {
            skip_some = 3_usize;
        }
    }
    ({ WriteBits_120(2_usize, (skip_some as u64), (storage).clone()) });
    {
        let mut i: usize = skip_some;
        'loop_: while (i < codes_to_store) {
            'for_body: {
                let mut l: usize = ((elem!(
                    code_length_bitdepth,
                    ({
                        let __idx0 = (i) as usize;
                        kStorageOrder_213.with(|rc| rc.borrow()[__idx0])
                    })
                )
                .read()) as usize);
                ({
                    WriteBits_120(
                        (({
                            let __idx0 = (l) as usize;
                            kHuffmanBitLengthHuffmanCodeBitLengths_215
                                .with(|rc| rc.borrow()[__idx0])
                        }) as usize),
                        (({
                            let __idx0 = (l) as usize;
                            kHuffmanBitLengthHuffmanCodeSymbols_214.with(|rc| rc.borrow()[__idx0])
                        }) as u64),
                        (storage).clone(),
                    )
                });
            }
            i.prefix_inc();
        }
    }
}
pub fn StoreHuffmanTreeToBitMask_216(
    mut huffman_tree_size: usize,
    mut huffman_tree: Ptr<u8>,
    mut huffman_tree_extra_bits: Ptr<u8>,
    mut code_length_bitdepth: Ptr<u8>,
    mut code_length_bitdepth_symbols: Ptr<u16>,
    mut storage: Ptr<brunsli_Storage>,
) {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < huffman_tree_size) {
            'for_body: {
                let mut ix: usize = ((elem!(huffman_tree, i).read()) as usize);
                ({
                    WriteBits_120(
                        ((elem!(code_length_bitdepth, ix).read()) as usize),
                        ((elem!(code_length_bitdepth_symbols, ix).read()) as u64),
                        (storage).clone(),
                    )
                });
                'switch: {
                    match { ix } {
                        __v if __v == 16_usize => {
                            ({
                                WriteBits_120(
                                    2_usize,
                                    ((elem!(huffman_tree_extra_bits, i).read()) as u64),
                                    (storage).clone(),
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == 17_usize => {
                            ({
                                WriteBits_120(
                                    3_usize,
                                    ((elem!(huffman_tree_extra_bits, i).read()) as u64),
                                    (storage).clone(),
                                )
                            });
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
pub fn StoreSimpleHuffmanTree_217(
    mut depths: Ptr<u8>,
    mut symbols: Ptr<usize>,
    mut num_symbols: usize,
    mut max_bits: usize,
    mut storage: Ptr<brunsli_Storage>,
) {
    ({ WriteBits_120(2_usize, 1_u64, (storage).clone()) });
    ({
        WriteBits_120(
            2_usize,
            ((num_symbols).wrapping_sub(1_usize) as u64),
            (storage).clone(),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_symbols) {
            'for_body: {
                {
                    let mut j: usize = (i).wrapping_add(1_usize);
                    'loop_: while (j < num_symbols) {
                        'for_body: {
                            if ({ ((elem!(depths, (elem!(symbols, j).read())).read()) as i32) } < {
                                ((elem!(depths, (elem!(symbols, i).read())).read()) as i32)
                            }) {
                                swap(
                                    ((symbols.offset((j) as isize)).reinterpret_cast::<u64>())
                                        .bind_lvalue(),
                                    ((symbols.offset((i) as isize)).reinterpret_cast::<u64>())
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
    if (num_symbols == 2_usize) {
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 0).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 1).read()) as u64),
                (storage).clone(),
            )
        });
    } else if (num_symbols == 3_usize) {
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 0).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 1).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 2).read()) as u64),
                (storage).clone(),
            )
        });
    } else {
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 0).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 1).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 2).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                max_bits,
                ((elem!(symbols, 3).read()) as u64),
                (storage).clone(),
            )
        });
        ({
            WriteBits_120(
                1_usize,
                (if (((elem!(depths, (elem!(symbols, 0).read())).read()) as i32) == 1) {
                    1
                } else {
                    0
                } as u64),
                (storage).clone(),
            )
        });
    }
}
pub fn StoreHuffmanTree_218(
    mut depths: Ptr<u8>,
    mut num: usize,
    mut storage: Ptr<brunsli_Storage>,
) {
    let arena: Value<Option<Value<Box<[u8]>>>> = Rc::new(RefCell::new(
        (Ptr::alloc_array(
            (0..(2_usize).wrapping_mul(num))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        ))
        .to_owned_opt(),
    ));
    let _dtor_arena = DestroyGuard::new(&arena);
    let mut huffman_tree: Ptr<u8> = ({ (*arena.borrow()).decay() });
    let mut huffman_tree_extra_bits: Ptr<u8> =
        ({ (*arena.borrow()).decay() }).offset((num) as isize);
    let huffman_tree_size: Value<usize> = Rc::new(RefCell::new(0_usize));
    ({
        WriteHuffmanTree_219(
            (depths).clone(),
            num,
            (huffman_tree_size.as_pointer()),
            (huffman_tree).clone(),
            (huffman_tree_extra_bits).clone(),
        )
    });
    let huffman_tree_histogram: Value<Box<[u32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u32; 18])));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (*huffman_tree_size.borrow())) {
            'for_body: {
                (*huffman_tree_histogram.borrow_mut())[(elem!(huffman_tree, i).read()) as usize]
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    let mut num_codes: i32 = 0;
    let mut code: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < kCodeLengthCodes_211.with(|rc| *rc.borrow())) {
            'for_body: {
                if ((*huffman_tree_histogram.borrow())[(i) as usize] != 0) {
                    if (num_codes == 0) {
                        code = i;
                        num_codes = 1;
                    } else if (num_codes == 1) {
                        num_codes = 2;
                        break 'loop_;
                    }
                }
            }
            i.prefix_inc();
        }
    }
    let code_length_bitdepth: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 18])));
    let code_length_bitdepth_symbols: Value<Box<[u16]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0_u16; 18])));
    ({
        CreateHuffmanTree_220(
            (huffman_tree_histogram.decay().offset(0)),
            (kCodeLengthCodes_211.with(|rc| *rc.borrow()) as usize),
            5,
            (code_length_bitdepth.decay().offset(0)),
        )
    });
    ({
        ConvertBitDepthsToSymbols_221(
            code_length_bitdepth.decay(),
            (kCodeLengthCodes_211.with(|rc| *rc.borrow()) as usize),
            (code_length_bitdepth_symbols.decay().offset(0)),
        )
    });
    ({
        StoreHuffmanTreeOfHuffmanTreeToBitMask_212(
            num_codes,
            code_length_bitdepth.decay(),
            (storage).clone(),
        )
    });
    if (num_codes == 1) {
        (*code_length_bitdepth.borrow_mut())[(code) as usize] = 0_u8;
    }
    ({
        StoreHuffmanTreeToBitMask_216(
            { (*huffman_tree_size.borrow()) },
            (huffman_tree).clone(),
            (huffman_tree_extra_bits).clone(),
            (code_length_bitdepth.decay().offset(0)),
            code_length_bitdepth_symbols.decay(),
            (storage).clone(),
        )
    });
}
pub fn BuildAndStoreHuffmanTree_202(
    mut histogram: Ptr<u32>,
    mut length: usize,
    mut depth: Ptr<u8>,
    mut bits: Ptr<u16>,
    mut storage: Ptr<brunsli_Storage>,
) {
    let mut count: usize = 0_usize;
    let s4: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_usize; 4])));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < length) {
            'for_body: {
                if ((elem!(histogram, i).read()) != 0) {
                    if (count < 4_usize) {
                        (*s4.borrow_mut())[(count) as usize] = i;
                    } else if (count > 4_usize) {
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
    if (count <= 1_usize) {
        ({ WriteBits_120(4_usize, 1_u64, (storage).clone()) });
        ({
            WriteBits_120(
                max_bits,
                { ((*s4.borrow())[(0) as usize] as u64) },
                (storage).clone(),
            )
        });
        return;
    }
    ({ CreateHuffmanTree_220((histogram).clone(), length, 15, (depth).clone()) });
    ({ ConvertBitDepthsToSymbols_221((depth).clone(), length, (bits).clone()) });
    if (count <= 4_usize) {
        ({
            StoreSimpleHuffmanTree_217(
                (depth).clone(),
                s4.decay(),
                count,
                max_bits,
                (storage).clone(),
            )
        });
    } else {
        ({ StoreHuffmanTree_218((depth).clone(), length, (storage).clone()) });
    }
}
thread_local!(
    static kStorageOrder_213: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u8, 2_u8, 3_u8, 4_u8, 0_u8, 5_u8, 17_u8, 6_u8, 16_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8,
        12_u8, 13_u8, 14_u8, 15_u8,
    ])));
);
thread_local!(
    static kHuffmanBitLengthHuffmanCodeSymbols_214: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            0_u8, 7_u8, 3_u8, 2_u8, 1_u8, 15_u8,
        ])));
);
thread_local!(
    static kHuffmanBitLengthHuffmanCodeBitLengths_215: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            2_u8, 4_u8, 3_u8, 2_u8, 2_u8, 4_u8,
        ])));
);
pub fn SetDepth_222(
    p: LvalueRef<Const<brunsli_HuffmanTree>>,
    mut pool: Ptr<brunsli_HuffmanTree>,
    mut depth: Ptr<u8>,
    mut level: u8,
) {
    let p = p.as_pointer();
    if ((p.with(|__s| __s.index_left) as i32) >= 0) {
        level.prefix_inc();
        ({
            SetDepth_222(
                LvalueRef::bind(pool.offset((p.with(|__s| __s.index_left)) as isize)),
                (pool).clone(),
                (depth).clone(),
                level,
            )
        });
        ({
            SetDepth_222(
                LvalueRef::bind(pool.offset((p.with(|__s| __s.index_right_or_value)) as isize)),
                (pool).clone(),
                (depth).clone(),
                level,
            )
        });
    } else {
        elem!(depth, p.with(|__s| __s.index_right_or_value)).write(level);
    }
}
pub fn Compare_223(
    v0: LvalueRef<Const<brunsli_HuffmanTree>>,
    v1: LvalueRef<Const<brunsli_HuffmanTree>>,
) -> bool {
    let v0 = v0.as_pointer();
    let v1 = v1.as_pointer();
    return ({ v0.with(|__s| __s.total_count) } < { v1.with(|__s| __s.total_count) });
}
pub fn CreateHuffmanTree_220(
    mut data: Ptr<u32>,
    mut length: usize,
    mut tree_limit: i32,
    mut depth: Ptr<u8>,
) {
    {
        let mut count_limit: u32 = 1_u32;
        'loop_: while true {
            'for_body: {
                object!(tree, (CxxVector<brunsli_HuffmanTree>), |tree| {
                    Constructor::construct((tree.clone()), ())
                });
                CxxVector::reserve(
                    (tree.as_pointer()).bind_lvalue(),
                    (((2_usize).wrapping_mul(length)).wrapping_add(1_usize)),
                );
                {
                    let mut i: usize = length;
                    'loop_: while (i != 0_usize) {
                        i.prefix_dec();
                        if ((elem!(data, i).read()) != 0) {
                            let mut count: u32 = {
                                temporary!(__tmp_1: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                (match (temporary!(
                                    __tmp_1 =
                                        Rc::new(RefCell::new((count_limit).wrapping_sub(1_u32)))
                                ),)
                                {
                                    (__tmp_0,) => {
                                        if LessThanComparable::is_less(
                                            (data.offset((i) as isize)).clone().bind_lvalue_const(),
                                            ((__tmp_0).clone()).clone().bind_lvalue_const(),
                                        ) {
                                            ((__tmp_0).clone())
                                        } else {
                                            (data.offset((i) as isize))
                                        }
                                    }
                                }
                                .read())
                            };
                            {
                                temporary!(__tmp_2: Value<brunsli_HuffmanTree > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                CxxVector::push_back_rvalue(
                                    (tree.as_pointer()).bind_lvalue(),
                                    (temporary!(
                                        __tmp_2,
                                        brunsli_HuffmanTree::constructor_1(
                                            __tmp_2.as_pointer(),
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
                let mut n: usize = CxxVector::size((tree.as_pointer()).bind_lvalue_const());
                if (n == 1_usize) {
                    elem!(
                        depth,
                        CxxVector::element((tree.as_pointer()).bind_lvalue(), (0_usize))
                            .with(|__s| __s.index_right_or_value)
                    )
                    .write(1_u8);
                    break 'loop_;
                }
                stable_sort(
                    ((Rc::new(RefCell::new(CxxVector::begin(
                        (tree.as_pointer()).bind_lvalue(),
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),
                    ((Rc::new(RefCell::new(CxxVector::end(
                        (tree.as_pointer()).bind_lvalue(),
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),
                    ((Rc::new(RefCell::new(FnPtr::<
                        fn(
                            LvalueRef<Const<brunsli_HuffmanTree>>,
                            LvalueRef<Const<brunsli_HuffmanTree>>,
                        ) -> bool,
                    >::new(Compare_223))))
                    .as_pointer())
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
                CxxVector::push_back(
                    (tree.as_pointer()).bind_lvalue(),
                    (sentinel.as_pointer()).bind_lvalue_const(),
                );
                CxxVector::push_back(
                    (tree.as_pointer()).bind_lvalue(),
                    (sentinel.as_pointer()).bind_lvalue_const(),
                );
                let mut i: usize = 0_usize;
                let mut j: usize = (n).wrapping_add(1_usize);
                {
                    let mut k: usize = (n).wrapping_sub(1_usize);
                    'loop_: while (k != 0_usize) {
                        'for_body: {
                            let mut left: usize = 0_usize;
                            let mut right: usize = 0_usize;
                            if (CxxVector::element((tree.as_pointer()).bind_lvalue(), (i))
                                .with(|__s| __s.total_count)
                                <= CxxVector::element((tree.as_pointer()).bind_lvalue(), (j))
                                    .with(|__s| __s.total_count))
                            {
                                left = i;
                                i.prefix_inc();
                            } else {
                                left = j;
                                j.prefix_inc();
                            }
                            if (CxxVector::element((tree.as_pointer()).bind_lvalue(), (i))
                                .with(|__s| __s.total_count)
                                <= CxxVector::element((tree.as_pointer()).bind_lvalue(), (j))
                                    .with(|__s| __s.total_count))
                            {
                                right = i;
                                i.prefix_inc();
                            } else {
                                right = j;
                                j.prefix_inc();
                            }
                            let mut j_end: usize =
                                (CxxVector::size((tree.as_pointer()).bind_lvalue_const()))
                                    .wrapping_sub(1_usize);
                            let __rhs =
                                (CxxVector::element((tree.as_pointer()).bind_lvalue(), (left))
                                    .with(|__s| __s.total_count))
                                .wrapping_add(
                                    CxxVector::element((tree.as_pointer()).bind_lvalue(), (right))
                                        .with(|__s| __s.total_count),
                                );
                            field!(
                                CxxVector::element((tree.as_pointer()).bind_lvalue(), (j_end)),
                                total_count
                            )
                            .write(__rhs);
                            field!(
                                CxxVector::element((tree.as_pointer()).bind_lvalue(), (j_end)),
                                index_left
                            )
                            .write((left as i16));
                            field!(
                                CxxVector::element((tree.as_pointer()).bind_lvalue(), (j_end)),
                                index_right_or_value
                            )
                            .write((right as i16));
                            CxxVector::push_back(
                                (tree.as_pointer()).bind_lvalue(),
                                (sentinel.as_pointer()).bind_lvalue_const(),
                            );
                        }
                        k.prefix_dec();
                    }
                }
                if !(CxxVector::size((tree.as_pointer()).bind_lvalue_const())
                    == ((2_usize).wrapping_mul(n)).wrapping_add(1_usize))
                {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"huffman_tree.cc"),
                            121,
                            Ptr::<i8>::from_string_literal(b"CreateHuffmanTree"),
                        )
                    });
                    'loop_: while true {}
                };
                ({
                    SetDepth_222(
                        LvalueRef::bind(CxxVector::element(
                            (tree.as_pointer()).bind_lvalue(),
                            (((2_usize).wrapping_mul(n)).wrapping_sub(1_usize)),
                        )),
                        (CxxVector::element((tree.as_pointer()).bind_lvalue(), (0_usize))),
                        (depth).clone(),
                        0_u8,
                    )
                });
                if {
                    temporary!(__tmp_3: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_4: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        (({
                            let __v: Value<Ptr<u8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let __it = (temporary!(
                                    __tmp_3 = Rc::new(RefCell::new((depth.offset((0) as isize))))
                                ))
                                .bind_parameter_object();
                                let __last = (temporary!(
                                    __tmp_4 =
                                        Rc::new(RefCell::new((depth.offset((length) as isize))))
                                ))
                                .bind_parameter_object();
                                object!(__best, Ptr<u8>, |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                ));
                                if NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                    while NotEqualComparable::is_not_equal(
                                        __it.as_pointer().bind_lvalue_const(),
                                        __last.as_pointer().bind_lvalue_const(),
                                    ) {
                                        if LessThanComparable::is_less(
                                            Indirection::indirection(
                                                __best.as_pointer().bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            ),
                                        ) {
                                            CopyAssignable::copy_assign(
                                                __best.as_pointer().bind_lvalue(),
                                                __it.as_pointer().bind_lvalue_const(),
                                            );
                                        }
                                        PrefixIncrement::prefix_increment(
                                            __it.as_pointer().bind_lvalue(),
                                        );
                                    }
                                }
                                Constructor::construct(
                                    (__v.as_pointer()),
                                    (__best.as_pointer().bind_rvalue(),),
                                );
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                        .read()) as i32)
                    } <= { tree_limit })
                } {
                    break 'loop_;
                }
            }
            count_limit = { (count_limit).wrapping_mul(2_u32) };
        }
    }
}
pub fn Reverse_224(mut v: Ptr<u8>, mut start: usize, mut end: usize) {
    end.prefix_dec();
    'loop_: while (start < end) {
        let mut tmp: u8 = (elem!(v, start).read());
        elem!(v, start).write((elem!(v, end).read()));
        elem!(v, end).write(tmp);
        start.prefix_inc();
        end.prefix_dec();
    }
}
pub fn WriteHuffmanTreeRepetitions_225(
    mut previous_value: u8,
    mut value: u8,
    mut repetitions: usize,
    mut tree_size: Ptr<usize>,
    mut tree: Ptr<u8>,
    mut extra_bits_data: Ptr<u8>,
) {
    if !(repetitions > 0_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"huffman_tree.cc"),
                151,
                Ptr::<i8>::from_string_literal(b"WriteHuffmanTreeRepetitions"),
            )
        });
        'loop_: while true {}
    };
    if ((previous_value as i32) != (value as i32)) {
        elem!(tree, (tree_size.read())).write(value);
        elem!(extra_bits_data, (tree_size.read())).write(0_u8);
        tree_size.with_mut(|__v| {
            __v.prefix_inc();
        });
        repetitions.prefix_dec();
    }
    if (repetitions == 7_usize) {
        elem!(tree, (tree_size.read())).write(value);
        elem!(extra_bits_data, (tree_size.read())).write(0_u8);
        tree_size.with_mut(|__v| {
            __v.prefix_inc();
        });
        repetitions.prefix_dec();
    }
    if (repetitions < 3_usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < repetitions) {
                'for_body: {
                    elem!(tree, (tree_size.read())).write(value);
                    elem!(extra_bits_data, (tree_size.read())).write(0_u8);
                    tree_size.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
                i.prefix_inc();
            }
        }
    } else {
        repetitions = { (repetitions).wrapping_sub(3_usize) };
        let mut start: usize = (tree_size.read());
        'loop_: while true {
            elem!(tree, (tree_size.read())).write(16_u8);
            elem!(extra_bits_data, (tree_size.read())).write(((repetitions & 3_usize) as u8));
            tree_size.with_mut(|__v| {
                __v.prefix_inc();
            });
            repetitions >>= 2;
            if (repetitions == 0_usize) {
                break;
            }
            repetitions.prefix_dec();
        }
        ({ Reverse_224((tree).clone(), start, (tree_size.read())) });
        ({ Reverse_224((extra_bits_data).clone(), start, (tree_size.read())) });
    }
}
pub fn WriteHuffmanTreeRepetitionsZeros_226(
    mut repetitions: usize,
    mut tree_size: Ptr<usize>,
    mut tree: Ptr<u8>,
    mut extra_bits_data: Ptr<u8>,
) {
    if (repetitions == 11_usize) {
        elem!(tree, (tree_size.read())).write(0_u8);
        elem!(extra_bits_data, (tree_size.read())).write(0_u8);
        tree_size.with_mut(|__v| {
            __v.prefix_inc();
        });
        repetitions.prefix_dec();
    }
    if (repetitions < 3_usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < repetitions) {
                'for_body: {
                    elem!(tree, (tree_size.read())).write(0_u8);
                    elem!(extra_bits_data, (tree_size.read())).write(0_u8);
                    tree_size.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
                i.prefix_inc();
            }
        }
    } else {
        repetitions = { (repetitions).wrapping_sub(3_usize) };
        let mut start: usize = (tree_size.read());
        'loop_: while true {
            elem!(tree, (tree_size.read())).write(17_u8);
            elem!(extra_bits_data, (tree_size.read())).write(((repetitions & 7_usize) as u8));
            tree_size.with_mut(|__v| {
                __v.prefix_inc();
            });
            repetitions >>= 3;
            if (repetitions == 0_usize) {
                break;
            }
            repetitions.prefix_dec();
        }
        ({ Reverse_224((tree).clone(), start, (tree_size.read())) });
        ({ Reverse_224((extra_bits_data).clone(), start, (tree_size.read())) });
    }
}
pub fn DecideOverRleUse_227(
    mut depth: Ptr<u8>,
    mut length: usize,
    mut use_rle_for_non_zero: Ptr<bool>,
    mut use_rle_for_zero: Ptr<bool>,
) {
    let mut total_reps_zero: usize = 0_usize;
    let mut total_reps_non_zero: usize = 0_usize;
    let mut count_reps_zero: usize = 1_usize;
    let mut count_reps_non_zero: usize = 1_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < length) {
            let mut value: u8 = (elem!(depth, i).read());
            let mut reps: usize = 1_usize;
            {
                let mut k: usize = (i).wrapping_add(1_usize);
                'loop_: while (k < length)
                    && ({ ((elem!(depth, k).read()) as i32) } == { (value as i32) })
                {
                    'for_body: {
                        reps.prefix_inc();
                    }
                    k.prefix_inc();
                }
            }
            if (reps >= 3_usize) && ((value as i32) == 0) {
                total_reps_zero = { (total_reps_zero).wrapping_add(reps) };
                count_reps_zero.prefix_inc();
            }
            if (reps >= 4_usize) && ((value as i32) != 0) {
                total_reps_non_zero = { (total_reps_non_zero).wrapping_add(reps) };
                count_reps_non_zero.prefix_inc();
            }
            i = { (i).wrapping_add(reps) };
        }
    }
    use_rle_for_non_zero.write((total_reps_non_zero > (count_reps_non_zero).wrapping_mul(2_usize)));
    use_rle_for_zero.write((total_reps_zero > (count_reps_zero).wrapping_mul(2_usize)));
}
pub fn WriteHuffmanTree_219(
    mut depth: Ptr<u8>,
    mut length: usize,
    mut tree_size: Ptr<usize>,
    mut tree: Ptr<u8>,
    mut extra_bits_data: Ptr<u8>,
) {
    let mut previous_value: u8 = 8_u8;
    let mut new_length: usize = length;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < length) {
            'for_body: {
                if (((elem!(depth, ((length).wrapping_sub(i)).wrapping_sub(1_usize)).read())
                    as i32)
                    == 0)
                {
                    new_length.prefix_dec();
                } else {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    let use_rle_for_non_zero: Value<bool> = Rc::new(RefCell::new(false));
    let use_rle_for_zero: Value<bool> = Rc::new(RefCell::new(false));
    if (length > 50_usize) {
        ({
            DecideOverRleUse_227(
                (depth).clone(),
                new_length,
                (use_rle_for_non_zero.as_pointer()),
                (use_rle_for_zero.as_pointer()),
            )
        });
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < new_length) {
            let mut value: u8 = (elem!(depth, i).read());
            let mut reps: usize = 1_usize;
            if (((value as i32) != 0) && (*use_rle_for_non_zero.borrow()))
                || (((value as i32) == 0) && (*use_rle_for_zero.borrow()))
            {
                {
                    let mut k: usize = (i).wrapping_add(1_usize);
                    'loop_: while (k < new_length)
                        && ({ ((elem!(depth, k).read()) as i32) } == { (value as i32) })
                    {
                        'for_body: {
                            reps.prefix_inc();
                        }
                        k.prefix_inc();
                    }
                }
            }
            if ((value as i32) == 0) {
                ({
                    WriteHuffmanTreeRepetitionsZeros_226(
                        reps,
                        (tree_size).clone(),
                        (tree).clone(),
                        (extra_bits_data).clone(),
                    )
                });
            } else {
                ({
                    WriteHuffmanTreeRepetitions_225(
                        previous_value,
                        value,
                        reps,
                        (tree_size).clone(),
                        (tree).clone(),
                        (extra_bits_data).clone(),
                    )
                });
                previous_value = value;
            }
            i = { (i).wrapping_add(reps) };
        }
    }
}
pub fn ReverseBits_228(mut num_bits: i32, mut bits: u16) -> u16 {
    let mut retval: usize = ({
        let __idx0 = ((bits as i32) & 15) as usize;
        kLut_229.with(|rc| rc.borrow()[__idx0])
    });
    {
        let mut i: i32 = 4;
        'loop_: while (i < num_bits) {
            'for_body: {
                retval <<= 4;
                bits = (((bits as i32) >> 4) as u16);
                retval |= ({
                    let __idx0 = ((bits as i32) & 15) as usize;
                    kLut_229.with(|rc| rc.borrow()[__idx0])
                });
            }
            i += 4;
        }
    }
    retval >>= (-num_bits & 3);
    return (retval as u16);
}
pub fn ConvertBitDepthsToSymbols_221(mut depth: Ptr<u8>, mut len: usize, mut bits: Ptr<u16>) {
    let kMaxBits: Value<i32> = Rc::new(RefCell::new(16));
    let mut bl_count: [u16; 16] = [0_u16; 16];
    {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < len) {
                'for_body: {
                    bl_count[(elem!(depth, i).read()) as usize].prefix_inc();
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
            'loop_: while (i < ((*kMaxBits.borrow()) as usize)) {
                'for_body: {
                    code = ((code + (bl_count[((i).wrapping_sub(1_usize)) as usize] as i32)) << 1);
                    next_code[(i) as usize] = (code as u16);
                }
                i.prefix_inc();
            }
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < len) {
            'for_body: {
                if ((elem!(depth, i).read()) != 0) {
                    let __rhs = ({
                        ReverseBits_228(
                            ((elem!(depth, i).read()) as i32),
                            next_code[(elem!(depth, i).read()) as usize].postfix_inc(),
                        )
                    });
                    elem!(bits, i).write(__rhs);
                }
            }
            i.prefix_inc();
        }
    }
}
thread_local!(
    static kLut_229: Value<Box<[usize]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0_usize, 8_usize, 4_usize, 12_usize, 2_usize, 10_usize, 6_usize, 14_usize, 1_usize,
        9_usize, 5_usize, 13_usize, 3_usize, 11_usize, 7_usize, 15_usize,
    ])));
);
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanTree {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HuffmanTree {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
thread_local!(
    pub static kJpegHuffmanRootTableBits_230: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static kJpegHuffmanLutSize_231: Value<i32> = Rc::new(RefCell::new(1024));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct brunsli_HuffmanTableEntry {
    #[offset(0)]
    pub bits: u8,
    #[offset(2)]
    pub value: u16,
}
impl brunsli_HuffmanTableEntry {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_HuffmanTableEntry {
    fn default() -> Self {
        {
            brunsli_HuffmanTableEntry {
                bits: 0_u8,
                value: 65535_u16,
            }
        }
    }
}
pub fn DivCeil_232(mut a: i32, mut b: i32) -> i32 {
    return (((a + b) - 1) / b);
}
pub fn ReadUint8_233(mut data: Ptr<u8>, mut pos: Ptr<usize>) -> i32 {
    return ((elem!(data, pos.with_mut(|__v| __v.postfix_inc())).read()) as i32);
}
pub fn ReadUint16_234(mut data: Ptr<u8>, mut pos: Ptr<usize>) -> i32 {
    let mut v: i32 = ((((elem!(data, (pos.read())).read()) as i32) << 8)
        + ((elem!(data, (pos.read()).wrapping_add(1_usize)).read()) as i32));
    pos.write({ (pos.read()).wrapping_add(2_usize) });
    return v;
}
pub fn ProcessSOF_235(
    mut data: Ptr<u8>,
    mut len: usize,
    mut mode: brunsli_JpegReadMode,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    if (jpg.with(|__s| __s.width) != 0) {
        write!(libcc2rs::cerr(), "Duplicate SOF marker.\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_DUPLICATE_SOF);
        return false;
    }
    let mut start_pos: usize = (pos.read());
    if ({ (pos.read()).wrapping_add(((8) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (8),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    let mut precision: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    let mut height: i32 = ({ ReadUint16_234((data).clone(), (pos).clone()) });
    let mut width: i32 = ({ ReadUint16_234((data).clone(), (pos).clone()) });
    let mut num_components: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    if (precision < 8) || (precision > 8) {
        write!(libcc2rs::cerr(), "Invalid precision: {:}\n", precision,);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_PRECISION);
        return false;
    };
    if (height < 1) || (height > kMaxDimPixels_11.with(|rc| *rc.borrow())) {
        write!(libcc2rs::cerr(), "Invalid height: {:}\n", height,);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HEIGHT);
        return false;
    };
    if (width < 1) || (width > kMaxDimPixels_11.with(|rc| *rc.borrow())) {
        write!(libcc2rs::cerr(), "Invalid width: {:}\n", width,);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_WIDTH);
        return false;
    };
    if (num_components < 1) || (num_components > kMaxComponents_4.with(|rc| *rc.borrow())) {
        write!(
            libcc2rs::cerr(),
            "Invalid num_components: {:}\n",
            num_components,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_NUMCOMP);
        return false;
    };
    if ({ (pos.read()).wrapping_add(((3 * num_components) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (3 * num_components),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    field!(jpg, height).write(height);
    field!(jpg, width).write(width);
    CxxVector::resize(
        (field_ptr!(jpg, components)).bind_lvalue(),
        (num_components as usize),
    );
    object!(ids_seen, (CxxVector<bool>), |ids_seen| {
        Constructor::construct(
            (ids_seen.clone()),
            (
                (256_usize),
                ((Rc::new(RefCell::new(false))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut id: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
                if (CxxVector::element((ids_seen.as_pointer()).bind_lvalue(), (id as usize))).read()
                {
                    write!(libcc2rs::cerr(), "Duplicate ID {:} in SOF.\n", id,);
                    field!(jpg, error).write(brunsli_JPEGReadError_DUPLICATE_COMPONENT_ID);
                    return false;
                }
                {
                    temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    match (temporary!(
                        __tmp_1 = Rc::new(RefCell::new(CxxVector::element(
                            (ids_seen.as_pointer()).bind_lvalue(),
                            (id as usize)
                        )))
                    ),)
                    {
                        (__tmp_0,) => {
                            ({
                                {
                                    (*__tmp_0.upgrade().deref()).write((true));
                                    ({ (*__tmp_0.upgrade().deref()).clone() })
                                }
                            })
                        }
                    }
                };
                field!(
                    CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)),
                    id
                )
                .write(id);
                let mut factor: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
                let h_samp_factor: Value<i32> = Rc::new(RefCell::new((factor >> 4)));
                let v_samp_factor: Value<i32> = Rc::new(RefCell::new((factor & 15)));
                if ((*h_samp_factor.borrow()) < 1)
                    || ((*h_samp_factor.borrow()) > kBrunsliMaxSampling_27.with(|rc| *rc.borrow()))
                {
                    write!(
                        libcc2rs::cerr(),
                        "Invalid h_samp_factor: {:}\n",
                        (*h_samp_factor.borrow()),
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SAMP_FACTOR);
                    return false;
                };
                if ((*v_samp_factor.borrow()) < 1)
                    || ((*v_samp_factor.borrow()) > kBrunsliMaxSampling_27.with(|rc| *rc.borrow()))
                {
                    write!(
                        libcc2rs::cerr(),
                        "Invalid v_samp_factor: {:}\n",
                        (*v_samp_factor.borrow()),
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SAMP_FACTOR);
                    return false;
                };
                let __rhs = (*h_samp_factor.borrow());
                field!(
                    CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)),
                    h_samp_factor
                )
                .write(__rhs);
                let __rhs = (*v_samp_factor.borrow());
                field!(
                    CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)),
                    v_samp_factor
                )
                .write(__rhs);
                let __rhs = (({ ReadUint8_233((data).clone(), (pos).clone()) }) as u8);
                field!(
                    CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)),
                    quant_idx
                )
                .write(__rhs);
                let __rhs = (if LessThanComparable::is_less(
                    (field_ptr!(jpg, max_h_samp_factor))
                        .clone()
                        .bind_lvalue_const(),
                    (h_samp_factor.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (h_samp_factor.as_pointer())
                } else {
                    (field_ptr!(jpg, max_h_samp_factor))
                }
                .read());
                field!(jpg, max_h_samp_factor).write(__rhs);
                let __rhs = (if LessThanComparable::is_less(
                    (field_ptr!(jpg, max_v_samp_factor))
                        .clone()
                        .bind_lvalue_const(),
                    (v_samp_factor.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (v_samp_factor.as_pointer())
                } else {
                    (field_ptr!(jpg, max_v_samp_factor))
                }
                .read());
                field!(jpg, max_v_samp_factor).write(__rhs);
            }
            i.prefix_inc();
        }
    }
    let __rhs = ({
        DivCeil_232(
            jpg.with(|__s| __s.height),
            (jpg.with(|__s| __s.max_v_samp_factor) * 8),
        )
    });
    field!(jpg, MCU_rows).write(__rhs);
    let __rhs = ({
        DivCeil_232(
            jpg.with(|__s| __s.width),
            (jpg.with(|__s| __s.max_h_samp_factor) * 8),
        )
    });
    field!(jpg, MCU_cols).write(__rhs);
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut c: Ptr<brunsli_JPEGComponent> =
                    (CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)));
                if (({ jpg.with(|__s| __s.max_h_samp_factor) } % {
                    c.with(|__s| __s.h_samp_factor)
                }) != 0)
                    || (({ jpg.with(|__s| __s.max_v_samp_factor) } % {
                        c.with(|__s| __s.v_samp_factor)
                    }) != 0)
                {
                    write!(libcc2rs::cerr(), "Non-integral subsampling ratios.\n",);
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SAMPLING_FACTORS);
                    return false;
                }
                field!(c, width_in_blocks).write(
                    (({ jpg.with(|__s| __s.MCU_cols) } * { c.with(|__s| __s.h_samp_factor) })
                        as u32),
                );
                field!(c, height_in_blocks).write(
                    (({ jpg.with(|__s| __s.MCU_rows) } * { c.with(|__s| __s.v_samp_factor) })
                        as u32),
                );
                let mut num_blocks: u64 = (c.with(|__s| __s.width_in_blocks) as u64)
                    .wrapping_mul((c.with(|__s| __s.height_in_blocks) as u64));
                if ((num_blocks as usize) > kBrunsliMaxNumBlocks_18.with(|rc| *rc.borrow())) {
                    write!(libcc2rs::cerr(), "Image too large.\n",);
                    field!(jpg, error).write(brunsli_JPEGReadError_IMAGE_TOO_LARGE);
                    return false;
                }
                field!(c, num_blocks).write(((num_blocks as i32) as u32));
                if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
                    CxxVector::resize(
                        (field_ptr!(c, coeffs)).bind_lvalue(),
                        (((c.with(|__s| __s.num_blocks))
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32)))
                            as usize),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    if ({ (start_pos).wrapping_add(marker_len) } != { (pos.read()) }) {
        write!(
            libcc2rs::cerr(),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((pos.read()).wrapping_sub(start_pos)),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_MARKER_SIZE);
        return false;
    };
    return true;
}
pub fn ProcessSOS_236(
    mut data: Ptr<u8>,
    mut len: usize,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let mut start_pos: usize = (pos.read());
    if ({ (pos.read()).wrapping_add(((3) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (3),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    let mut comps_in_scan: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    if ((comps_in_scan as usize) < 1_usize)
        || ({ (comps_in_scan as usize) } > {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        })
    {
        write!(
            libcc2rs::cerr(),
            "Invalid static_cast<size_t>(comps_in_scan): {:}\n",
            (comps_in_scan as usize),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_COMPS_IN_SCAN);
        return false;
    };
    object!(scan_info, brunsli_JPEGScanInfo::constructor_1());
    (*scan_info.borrow_mut()).num_components = (comps_in_scan as usize);
    if ({ (pos.read()).wrapping_add(((2 * comps_in_scan) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (2 * comps_in_scan),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    object!(ids_seen, (CxxVector<bool>), |ids_seen| {
        Constructor::construct(
            (ids_seen.clone()),
            (
                (256_usize),
                ((Rc::new(RefCell::new(false))).as_pointer()).bind_lvalue_const(),
            ),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < comps_in_scan) {
            'for_body: {
                let mut id: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
                if (CxxVector::element((ids_seen.as_pointer()).bind_lvalue(), (id as usize))).read()
                {
                    write!(libcc2rs::cerr(), "Duplicate ID {:} in SOS.\n", id,);
                    field!(jpg, error).write(brunsli_JPEGReadError_DUPLICATE_COMPONENT_ID);
                    return false;
                }
                {
                    temporary!(__tmp_3: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    match (temporary!(
                        __tmp_3 = Rc::new(RefCell::new(CxxVector::element(
                            (ids_seen.as_pointer()).bind_lvalue(),
                            (id as usize)
                        )))
                    ),)
                    {
                        (__tmp_2,) => {
                            ({
                                {
                                    (*__tmp_2.upgrade().deref()).write((true));
                                    ({ (*__tmp_2.upgrade().deref()).clone() })
                                }
                            })
                        }
                    }
                };
                let mut found_index: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j } < {
                        CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
                    }) {
                        'for_body: {
                            if ({
                                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (j))
                                    .with(|__s| __s.id)
                            } == { id })
                            {
                                field!(
                                    elem!(
                                        field_ref!(scan_info.as_pointer(), components).decay(),
                                        (i as usize)
                                    ),
                                    comp_idx
                                )
                                .write((j as u8));
                                found_index = true;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if !(found_index) {
                    write!(
                        libcc2rs::cerr(),
                        "SOS marker: Could not find component with id {:}\n",
                        id,
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_COMPONENT_NOT_FOUND);
                    return false;
                }
                let mut c: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
                let mut dc_tbl_idx: i32 = (c >> 4);
                let mut ac_tbl_idx: i32 = (c & 15);
                if (dc_tbl_idx < 0) || (dc_tbl_idx > 3) {
                    write!(libcc2rs::cerr(), "Invalid dc_tbl_idx: {:}\n", dc_tbl_idx,);
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX);
                    return false;
                };
                if (ac_tbl_idx < 0) || (ac_tbl_idx > 3) {
                    write!(libcc2rs::cerr(), "Invalid ac_tbl_idx: {:}\n", ac_tbl_idx,);
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX);
                    return false;
                };
                field!(
                    elem!(
                        field_ref!(scan_info.as_pointer(), components).decay(),
                        (i as usize)
                    ),
                    dc_tbl_idx
                )
                .write(dc_tbl_idx);
                field!(
                    elem!(
                        field_ref!(scan_info.as_pointer(), components).decay(),
                        (i as usize)
                    ),
                    ac_tbl_idx
                )
                .write(ac_tbl_idx);
            }
            i.prefix_inc();
        }
    }
    if ({ (pos.read()).wrapping_add(((3) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (3),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let __rhs = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    (*scan_info.borrow_mut()).Ss = __rhs;
    let __rhs = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    (*scan_info.borrow_mut()).Se = __rhs;
    if ({ (*scan_info.borrow()).Ss } < 0) || ({ (*scan_info.borrow()).Ss } > 63) {
        write!(libcc2rs::cerr(), "Invalid scan_info.Ss: {:}\n", {
            (*scan_info.borrow()).Ss
        },);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_START_OF_SCAN);
        return false;
    };
    if ({ (*scan_info.borrow()).Se } < { (*scan_info.borrow()).Ss })
        || ({ (*scan_info.borrow()).Se } > 63)
    {
        write!(libcc2rs::cerr(), "Invalid scan_info.Se: {:}\n", {
            (*scan_info.borrow()).Se
        },);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_END_OF_SCAN);
        return false;
    };
    let mut c: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
    (*scan_info.borrow_mut()).Ah = (c >> 4);
    (*scan_info.borrow_mut()).Al = (c & 15);
    if ({ (*scan_info.borrow()).Ah } != 0)
        && ({ (*scan_info.borrow()).Al } != ({ (*scan_info.borrow()).Ah } - 1))
    {
        write!(
            libcc2rs::cerr(),
            "Invalid progressive parameters:  Al = {:} Ah = {:}\n",
            { (*scan_info.borrow()).Al },
            { (*scan_info.borrow()).Ah },
        );
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < comps_in_scan) {
            'for_body: {
                let mut found_dc_table: bool = false;
                let mut found_ac_table: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j } < {
                        CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const())
                    }) {
                        'for_body: {
                            let mut slot_id: i32 = CxxVector::element(
                                (field_ptr!(jpg, huffman_code)).bind_lvalue(),
                                (j),
                            )
                            .with(|__s| __s.slot_id);
                            if (slot_id
                                == elem!(
                                    field_ref!(scan_info.as_pointer(), components).decay(),
                                    (i as usize)
                                )
                                .with(|__s| __s.dc_tbl_idx))
                            {
                                found_dc_table = true;
                            } else if (slot_id
                                == (elem!(
                                    field_ref!(scan_info.as_pointer(), components).decay(),
                                    (i as usize)
                                )
                                .with(|__s| __s.ac_tbl_idx)
                                    + 16))
                            {
                                found_ac_table = true;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if ({ (*scan_info.borrow()).Ss } == 0) && (!(found_dc_table)) {
                    write!(
                        libcc2rs::cerr(),
                        "SOS marker: Could not find DC Huffman table with index {:}\n",
                        elem!(
                            field_ref!(scan_info.as_pointer(), components).decay(),
                            (i as usize)
                        )
                        .with(|__s| __s.dc_tbl_idx),
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_HUFFMAN_TABLE_NOT_FOUND);
                    return false;
                }
                if ({ (*scan_info.borrow()).Se } > 0) && (!(found_ac_table)) {
                    write!(
                        libcc2rs::cerr(),
                        "SOS marker: Could not find AC Huffman table with index {:}\n",
                        elem!(
                            field_ref!(scan_info.as_pointer(), components).decay(),
                            (i as usize)
                        )
                        .with(|__s| __s.ac_tbl_idx),
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_HUFFMAN_TABLE_NOT_FOUND);
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    CxxVector::push_back(
        (field_ptr!(jpg, scan_info)).bind_lvalue(),
        (scan_info.as_pointer()).bind_lvalue_const(),
    );
    if ({ (start_pos).wrapping_add(marker_len) } != { (pos.read()) }) {
        write!(
            libcc2rs::cerr(),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((pos.read()).wrapping_sub(start_pos)),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_MARKER_SIZE);
        return false;
    };
    return true;
}
pub fn ProcessDHT_237(
    mut data: Ptr<u8>,
    mut len: usize,
    mut mode: brunsli_JpegReadMode,
    mut dc_huff_lut: Ptr<CxxVector<brunsli_HuffmanTableEntry>>,
    mut ac_huff_lut: Ptr<CxxVector<brunsli_HuffmanTableEntry>>,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let mut start_pos: usize = (pos.read());
    if ({ (pos.read()).wrapping_add(((2) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (2),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    if (marker_len == 2_usize) {
        write!(libcc2rs::cerr(), "DHT marker: no Huffman table found\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_EMPTY_DHT);
        return false;
    }
    'loop_: while ({ (pos.read()) } < { (start_pos).wrapping_add(marker_len) }) {
        if ({
            (pos.read())
                .wrapping_add(((1 + kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) as usize))
        } > { len })
        {
            write!(
                libcc2rs::cerr(),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (pos.read()),
                (1 + kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())),
                len,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
            return false;
        };
        object!(huff, brunsli_JPEGHuffmanCode::constructor_1());
        let __rhs = ({ ReadUint8_233((data).clone(), (pos).clone()) });
        (*huff.borrow_mut()).slot_id = __rhs;
        let mut huffman_index: i32 = { (*huff.borrow()).slot_id };
        let mut is_ac_table: i32 = ((({ (*huff.borrow()).slot_id } & 16) != 0) as i32);
        let mut huff_lut: Ptr<brunsli_HuffmanTableEntry> = Ptr::<brunsli_HuffmanTableEntry>::null();
        if (is_ac_table != 0) {
            huffman_index -= 16;
            if (huffman_index < 0) || (huffman_index > 3) {
                write!(
                    libcc2rs::cerr(),
                    "Invalid huffman_index: {:}\n",
                    huffman_index,
                );
                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX);
                return false;
            };
            huff_lut = (CxxVector::element(
                ((ac_huff_lut).clone()).bind_lvalue(),
                ((huffman_index * kJpegHuffmanLutSize_231.with(|rc| *rc.borrow())) as usize),
            ));
        } else {
            if (huffman_index < 0) || (huffman_index > 3) {
                write!(
                    libcc2rs::cerr(),
                    "Invalid huffman_index: {:}\n",
                    huffman_index,
                );
                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_INDEX);
                return false;
            };
            huff_lut = (CxxVector::element(
                ((dc_huff_lut).clone()).bind_lvalue(),
                ((huffman_index * kJpegHuffmanLutSize_231.with(|rc| *rc.borrow())) as usize),
            ));
        }
        elem!(field_ref!(huff.as_pointer(), counts).decay(), 0_usize).write(0);
        let mut total_count: i32 = 0;
        let mut space: i32 = (1 << kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()));
        let mut max_depth: i32 = 1;
        {
            let mut i: i32 = 1;
            'loop_: while (i <= kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) {
                'for_body: {
                    let mut count: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
                    if (count != 0) {
                        max_depth = i;
                    }
                    elem!(field_ref!(huff.as_pointer(), counts).decay(), (i as usize)).write(count);
                    total_count += count;
                    space -=
                        (count * (1 << (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) - i)));
                }
                i.prefix_inc();
            }
        }
        if (is_ac_table != 0) {
            if (total_count < 0)
                || (total_count > kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow()))
            {
                write!(libcc2rs::cerr(), "Invalid total_count: {:}\n", total_count,);
                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_CODE);
                return false;
            };
        } else {
            if (total_count < 0) || (total_count > kJpegDCAlphabetSize_9.with(|rc| *rc.borrow())) {
                write!(libcc2rs::cerr(), "Invalid total_count: {:}\n", total_count,);
                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_CODE);
                return false;
            };
        }
        if ({ (pos.read()).wrapping_add(((total_count) as usize)) } > { len }) {
            write!(
                libcc2rs::cerr(),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (pos.read()),
                (total_count),
                len,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
            return false;
        };
        object!(values_seen, (CxxVector<bool>), |values_seen| {
            Constructor::construct(
                (values_seen.clone()),
                (
                    (256_usize),
                    ((Rc::new(RefCell::new(false))).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        {
            let mut i: i32 = 0;
            'loop_: while (i < total_count) {
                'for_body: {
                    let mut value: u8 = (({ ReadUint8_233((data).clone(), (pos).clone()) }) as u8);
                    if !(is_ac_table != 0) {
                        if ((value as i32) < 0)
                            || ((value as i32)
                                > (kJpegDCAlphabetSize_9.with(|rc| *rc.borrow()) - 1))
                        {
                            write!(libcc2rs::cerr(), "Invalid value: ",);
                            libcc2rs::cerr().write_all(
                                &([(&[value as u8] as &[u8]), (b"\n" as &[u8])].concat()),
                            );
                            field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_CODE);
                            return false;
                        };
                    }
                    if (CxxVector::element(
                        (values_seen.as_pointer()).bind_lvalue(),
                        (value as usize),
                    ))
                    .read()
                    {
                        write!(libcc2rs::cerr(), "Duplicate Huffman code value ",);
                        libcc2rs::cerr()
                            .write_all(&([(&[value as u8] as &[u8]), (b"\n" as &[u8])].concat()));
                        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_CODE);
                        return false;
                    }
                    {
                        temporary!(__tmp_5: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        match (temporary!(
                            __tmp_5 = Rc::new(RefCell::new(CxxVector::element(
                                (values_seen.as_pointer()).bind_lvalue(),
                                (value as usize)
                            )))
                        ),)
                        {
                            (__tmp_4,) => {
                                ({
                                    {
                                        (*__tmp_4.upgrade().deref()).write((true));
                                        ({ (*__tmp_4.upgrade().deref()).clone() })
                                    }
                                })
                            }
                        }
                    };
                    elem!(field_ref!(huff.as_pointer(), values).decay(), (i as usize))
                        .write((value as i32));
                }
                i.prefix_inc();
            }
        }
        elem!(
            field_ref!(huff.as_pointer(), counts).decay(),
            (max_depth as usize)
        )
        .with_mut(|__v| {
            __v.prefix_inc();
        });
        elem!(
            field_ref!(huff.as_pointer(), values).decay(),
            (total_count as usize)
        )
        .write(kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow()));
        space -= (1 << (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) - max_depth));
        if (space < 0) {
            write!(libcc2rs::cerr(), "Invalid Huffman code lengths.\n",);
            field!(jpg, error).write(brunsli_JPEGReadError_INVALID_HUFFMAN_CODE);
            return false;
        } else if (space > 0) && ((elem!(huff_lut, 0).with(|__s| __s.value) as i32) != 65535) {
            {
                let mut i: i32 = 0;
                'loop_: while (i < kJpegHuffmanLutSize_231.with(|rc| *rc.borrow())) {
                    'for_body: {
                        field!(elem!(huff_lut, i), bits).write(0_u8);
                        field!(elem!(huff_lut, i), value).write(65535_u16);
                    }
                    i.prefix_inc();
                }
            }
        }
        (*huff.borrow_mut()).is_last =
            ({ (pos.read()) } == { (start_pos).wrapping_add(marker_len) });
        if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
            ({
                BuildJpegHuffmanTable_238(
                    (field_ref!(huff.as_pointer(), counts)
                        .decay()
                        .offset(0_usize)),
                    (field_ref!(huff.as_pointer(), values)
                        .decay()
                        .offset(0_usize)),
                    (huff_lut).clone(),
                )
            });
        }
        CxxVector::push_back(
            (field_ptr!(jpg, huffman_code)).bind_lvalue(),
            (huff.as_pointer()).bind_lvalue_const(),
        );
    }
    if ({ (start_pos).wrapping_add(marker_len) } != { (pos.read()) }) {
        write!(
            libcc2rs::cerr(),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((pos.read()).wrapping_sub(start_pos)),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_MARKER_SIZE);
        return false;
    };
    return true;
}
pub fn ProcessDQT_239(
    mut data: Ptr<u8>,
    mut len: usize,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let mut start_pos: usize = (pos.read());
    if ({ (pos.read()).wrapping_add(((2) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (2),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    if (marker_len == 2_usize) {
        write!(
            libcc2rs::cerr(),
            "DQT marker: no quantization table found\n",
        );
        field!(jpg, error).write(brunsli_JPEGReadError_EMPTY_DQT);
        return false;
    }
    'loop_: while ({ (pos.read()) } < { (start_pos).wrapping_add(marker_len) })
        && ({ CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) } < {
            (kMaxQuantTables_5.with(|rc| *rc.borrow()) as usize)
        })
    {
        if ({ (pos.read()).wrapping_add(((1) as usize)) } > { len }) {
            write!(
                libcc2rs::cerr(),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (pos.read()),
                (1),
                len,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
            return false;
        };
        let mut quant_table_index: i32 = ({ ReadUint8_233((data).clone(), (pos).clone()) });
        let mut quant_table_precision: i32 = (quant_table_index >> 4);
        if (quant_table_precision < 0) || (quant_table_precision > 1) {
            write!(
                libcc2rs::cerr(),
                "Invalid quant_table_precision: {:}\n",
                quant_table_precision,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_INVALID_QUANT_TBL_PRECISION);
            return false;
        };
        quant_table_index &= 15;
        if (quant_table_index < 0) || (quant_table_index > 3) {
            write!(
                libcc2rs::cerr(),
                "Invalid quant_table_index: {:}\n",
                quant_table_index,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_INVALID_QUANT_TBL_INDEX);
            return false;
        };
        if ({
            (pos.read()).wrapping_add(
                (((quant_table_precision + 1) * kDCTBlockSize_3.with(|rc| *rc.borrow())) as usize),
            )
        } > { len })
        {
            write!(
                libcc2rs::cerr(),
                "Unexpected end of input: pos={:} need={:} len={:}\n",
                (pos.read()),
                ((quant_table_precision + 1) * kDCTBlockSize_3.with(|rc| *rc.borrow())),
                len,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
            return false;
        };
        object!(table, brunsli_JPEGQuantTable::constructor_1());
        (*table.borrow_mut()).index = quant_table_index;
        (*table.borrow_mut()).precision = quant_table_precision;
        {
            let mut i: i32 = 0;
            'loop_: while (i < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
                'for_body: {
                    let mut quant_val: i32 = if (quant_table_precision != 0) {
                        ({ ReadUint16_234((data).clone(), (pos).clone()) })
                    } else {
                        ({ ReadUint8_233((data).clone(), (pos).clone()) })
                    };
                    if (quant_val < 1) || (quant_val > 65535) {
                        write!(libcc2rs::cerr(), "Invalid quant_val: {:}\n", quant_val,);
                        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_QUANT_VAL);
                        return false;
                    };
                    elem!(
                        field_ref!(table.as_pointer(), values).decay(),
                        (({
                            let __idx0 = (i) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        }) as usize)
                    )
                    .write(quant_val);
                }
                i.prefix_inc();
            }
        }
        (*table.borrow_mut()).is_last =
            ({ (pos.read()) } == { (start_pos).wrapping_add(marker_len) });
        CxxVector::push_back(
            (field_ptr!(jpg, quant)).bind_lvalue(),
            (table.as_pointer()).bind_lvalue_const(),
        );
    }
    if ({ (start_pos).wrapping_add(marker_len) } != { (pos.read()) }) {
        write!(
            libcc2rs::cerr(),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((pos.read()).wrapping_sub(start_pos)),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_MARKER_SIZE);
        return false;
    };
    return true;
}
pub fn ProcessDRI_240(
    mut data: Ptr<u8>,
    mut len: usize,
    mut pos: Ptr<usize>,
    mut found_dri: Ptr<bool>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    if (found_dri.read()) {
        write!(libcc2rs::cerr(), "Duplicate DRI marker.\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_DUPLICATE_DRI);
        return false;
    }
    found_dri.write(true);
    let mut start_pos: usize = (pos.read());
    if ({ (pos.read()).wrapping_add(((4) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (4),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    let mut restart_interval: i32 = ({ ReadUint16_234((data).clone(), (pos).clone()) });
    field!(jpg, restart_interval).write(restart_interval);
    if ({ (start_pos).wrapping_add(marker_len) } != { (pos.read()) }) {
        write!(
            libcc2rs::cerr(),
            "Invalid marker length: declared={:} actual={:}\n",
            marker_len,
            ((pos.read()).wrapping_sub(start_pos)),
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_MARKER_SIZE);
        return false;
    };
    return true;
}
pub fn ProcessAPP_241(
    mut data: Ptr<u8>,
    mut len: usize,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    if ({ (pos.read()).wrapping_add(((2) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (2),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    if (marker_len < 2_usize) || (marker_len > 65535_usize) {
        write!(libcc2rs::cerr(), "Invalid marker_len: {:}\n", marker_len,);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_MARKER_LEN);
        return false;
    };
    if ({ (pos.read()).wrapping_add(((marker_len).wrapping_sub(2_usize))) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            ((marker_len).wrapping_sub(2_usize)),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut app_str_start: Ptr<u8> = data.offset((pos.read()) as isize).offset(-((3) as isize));
    object!(app_str, (CxxVector<u8>), |app_str| {
        temporary!(__tmp_6: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((app_str.clone()), ());
            let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
                (app_str.clone()).bind_lvalue(),
            )));
            CxxVector::insert_iterators(
                (app_str.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_6 = Rc::new(RefCell::new((app_str_start).clone()))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_7 = Rc::new(RefCell::new(
                        app_str_start
                            .offset((marker_len) as isize)
                            .offset((1) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    pos.write({ (pos.read()).wrapping_add((marker_len).wrapping_sub(2_usize)) });
    CxxVector::push_back(
        (field_ptr!(jpg, app_data)).bind_lvalue(),
        (app_str.as_pointer()).bind_lvalue_const(),
    );
    return true;
}
pub fn ProcessCOM_242(
    mut data: Ptr<u8>,
    mut len: usize,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    if ({ (pos.read()).wrapping_add(((2) as usize)) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            (2),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut marker_len: usize = (({ ReadUint16_234((data).clone(), (pos).clone()) }) as usize);
    if (marker_len < 2_usize) || (marker_len > 65535_usize) {
        write!(libcc2rs::cerr(), "Invalid marker_len: {:}\n", marker_len,);
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_MARKER_LEN);
        return false;
    };
    if ({ (pos.read()).wrapping_add(((marker_len).wrapping_sub(2_usize))) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of input: pos={:} need={:} len={:}\n",
            (pos.read()),
            ((marker_len).wrapping_sub(2_usize)),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    };
    let mut com_str_start: Ptr<u8> = data.offset((pos.read()) as isize).offset(-((3) as isize));
    object!(com_str, (CxxVector<u8>), |com_str| {
        temporary!(__tmp_8: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((com_str.clone()), ());
            let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
                (com_str.clone()).bind_lvalue(),
            )));
            CxxVector::insert_iterators(
                (com_str.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_8 = Rc::new(RefCell::new((com_str_start).clone()))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_9 = Rc::new(RefCell::new(
                        com_str_start
                            .offset((marker_len) as isize)
                            .offset((1) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    pos.write({ (pos.read()).wrapping_add((marker_len).wrapping_sub(2_usize)) });
    CxxVector::push_back(
        (field_ptr!(jpg, com_data)).bind_lvalue(),
        (com_str.as_pointer()).bind_lvalue_const(),
    );
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct BitReaderState_243 {
    #[offset(0)]
    #[byte_size(8)]
    pub data_: Ptr<u8>,
    #[offset(8)]
    pub len_: usize,
    #[offset(16)]
    pub pos_: usize,
    #[offset(24)]
    pub val_: u64,
    #[offset(32)]
    pub bits_left_: i32,
    #[offset(40)]
    pub next_marker_pos_: usize,
}
impl BitReaderState_243 {
    pub fn constructor_1(this: Ptr<Self>, mut data: Ptr<u8>, mut len: usize, mut pos: usize) {
        field!(this, data_).write((data).clone());
        field!(this, len_).write(len);
        field!(this, pos_).write(0_usize);
        field!(this, val_).write(0_u64);
        field!(this, bits_left_).write(0_i32);
        field!(this, next_marker_pos_).write(0_usize);
        ({ BitReaderState_243::Reset(LvalueRef::bind(this.clone()), pos) });
    }
    pub fn Reset(this: LvalueRef<Self>, mut pos: usize) {
        let this = this.as_pointer();
        field!(this, pos_).write(pos);
        field!(this, val_).write(0_u64);
        field!(this, bits_left_).write(0);
        field!(this, next_marker_pos_).write((this.with(|__s| __s.len_)).wrapping_sub(2_usize));
        ({ BitReaderState_243::FillBitWindow(LvalueRef::bind(this.clone())) });
    }
    pub fn GetNextByte(this: LvalueRef<Self>) -> u8 {
        let this = this.as_pointer();
        if (this.with(|__s| __s.pos_) >= this.with(|__s| __s.next_marker_pos_)) {
            field!(this, pos_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return 0_u8;
        }
        let mut c: u8 = (elem!(
            this.with(|__s| __s.data_.clone()),
            field!(this, pos_).with_mut(|__v| __v.postfix_inc())
        )
        .read());
        if ((c as i32) == 255) {
            let mut escape: u8 = (elem!(
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.pos_)
            )
            .read());
            if ((escape as i32) == 0) {
                field!(this, pos_).with_mut(|__v| {
                    __v.prefix_inc();
                });
            } else {
                field!(this, next_marker_pos_)
                    .write((this.with(|__s| __s.pos_)).wrapping_sub(1_usize));
            }
        }
        return c;
    }
    pub fn FillBitWindow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.bits_left_) <= 16) {
            'loop_: while (this.with(|__s| __s.bits_left_) <= 56) {
                {
                    field!(this, val_).with_mut(|__v| *__v = *__v << 8)
                };
                let __rhs =
                    (({ BitReaderState_243::GetNextByte(LvalueRef::bind(this.clone())) }) as u64);
                {
                    field!(this, val_).with_mut(|__v| *__v = *__v | __rhs)
                };
                {
                    field!(this, bits_left_).with_mut(|__v| *__v = *__v + 8)
                };
            }
        }
    }
    pub fn ReadBits(this: LvalueRef<Self>, mut nbits: i32) -> i32 {
        let this = this.as_pointer();
        ({ BitReaderState_243::FillBitWindow(LvalueRef::bind(this.clone())) });
        let mut val: u64 = ((this.with(|__s| __s.val_)
            >> (this.with(|__s| __s.bits_left_) - nbits))
            & ((1_u64 << nbits).wrapping_sub(1_u64)));
        {
            field!(this, bits_left_).with_mut(|__v| *__v = *__v - nbits)
        };
        if !(val < ((1_u32 << 31) as u64)) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"jpeg_data_reader.cc"),
                    471,
                    Ptr::<i8>::from_string_literal(b"ReadBits"),
                )
            });
            'loop_: while true {}
        };
        return (val as i32);
    }
    pub fn IsUnhealthy(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.pos_)
            > ((this.with(|__s| __s.next_marker_pos_)).wrapping_add(32_usize)));
    }
    pub fn FinishStream(
        this: LvalueRef<Self>,
        mut jpg: Ptr<brunsli_JPEGData>,
        mut pos: Ptr<usize>,
    ) -> bool {
        let this = this.as_pointer();
        let mut npadbits: i32 = (this.with(|__s| __s.bits_left_) & 7);
        if (npadbits > 0) {
            let mut padmask: u64 = (1_u64 << npadbits).wrapping_sub(1_u64);
            let mut padbits: u64 = ((this.with(|__s| __s.val_)
                >> (this.with(|__s| __s.bits_left_) - npadbits))
                & padmask);
            if (padbits != padmask) {
                field!(jpg, has_zero_padding_bit).write(true);
            }
            {
                let mut i: i32 = (npadbits - 1);
                'loop_: while (i >= 0) {
                    'for_body: {
                        CxxVector::push_back_rvalue(
                            (field_ptr!(jpg, padding_bits)).bind_lvalue(),
                            ((Rc::new(RefCell::new((((padbits >> i) & 1_u64) as i32))))
                                .as_pointer())
                            .bind_rvalue(),
                        );
                    }
                    i.prefix_dec();
                }
            }
        }
        let mut unused_bytes_left: i32 = (this.with(|__s| __s.bits_left_) >> 3);
        'loop_: while (unused_bytes_left.postfix_dec() > 0) {
            field!(this, pos_).with_mut(|__v| {
                __v.prefix_dec();
            });
            if ((this.with(|__s| __s.pos_) < this.with(|__s| __s.next_marker_pos_))
                && (((elem!(
                    this.with(|__s| __s.data_.clone()),
                    this.with(|__s| __s.pos_)
                )
                .read()) as i32)
                    == 0))
                && (((elem!(
                    this.with(|__s| __s.data_.clone()),
                    (this.with(|__s| __s.pos_)).wrapping_sub(1_usize)
                )
                .read()) as i32)
                    == 255)
            {
                field!(this, pos_).with_mut(|__v| {
                    __v.prefix_dec();
                });
            }
        }
        if (this.with(|__s| __s.pos_) > this.with(|__s| __s.next_marker_pos_)) {
            write!(libcc2rs::cerr(), "Unexpected end of scan.\n",);
            return false;
        }
        pos.write(this.with(|__s| __s.pos_));
        return true;
    }
}
pub fn ReadSymbol_244(
    mut table: Ptr<brunsli_HuffmanTableEntry>,
    mut br: Ptr<BitReaderState_243>,
) -> i32 {
    let mut nbits: i32 = 0_i32;
    ({ BitReaderState_243::FillBitWindow(LvalueRef::bind((br).clone())) });
    let mut val: i32 = ((({ br.with(|__s| __s.val_) } >> { (br.with(|__s| __s.bits_left_) - 8) })
        & 255_u64) as i32);
    table += val;
    nbits = ((table.with(|__s| __s.bits) as i32) - 8);
    if (nbits > 0) {
        {
            field!(br, bits_left_).with_mut(|__v| *__v = *__v - 8)
        };
        table += (table.with(|__s| __s.value) as i32);
        val = (({
            ({ br.with(|__s| __s.val_) } >> { ({ br.with(|__s| __s.bits_left_) } - { nbits }) })
        } & { (((1 << nbits) - 1) as u64) }) as i32);
        table += val;
    }
    {
        let __rhs = (table.with(|__s| __s.bits) as i32);
        field!(br, bits_left_).with_mut(|__v| *__v = *__v - __rhs)
    };
    return (table.with(|__s| __s.value) as i32);
}
pub fn HuffExtend_245(mut x: i32, mut s: i32) -> i32 {
    if !(s >= 1) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"jpeg_data_reader.cc"),
                575,
                Ptr::<i8>::from_string_literal(b"HuffExtend"),
            )
        });
        'loop_: while true {}
    };
    let mut half: i32 = (1 << (s - 1));
    if (x >= half) {
        if !(x < (1 << s)) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"jpeg_data_reader.cc"),
                    578,
                    Ptr::<i8>::from_string_literal(b"HuffExtend"),
                )
            });
            'loop_: while true {}
        };
        return x;
    } else {
        return ((x - (1 << s)) + 1);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn DecodeDCTBlock_246(
    mut dc_huff: Ptr<brunsli_HuffmanTableEntry>,
    mut ac_huff: Ptr<brunsli_HuffmanTableEntry>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut eobrun: Ptr<i32>,
    mut reset_state: Ptr<bool>,
    mut num_zero_runs: Ptr<i32>,
    mut br: Ptr<BitReaderState_243>,
    mut jpg: Ptr<brunsli_JPEGData>,
    mut last_dc_coeff: Ptr<i16>,
    mut coeffs: Ptr<i16>,
) -> bool {
    let mut Am: i32 = (1 << Al);
    let mut eobrun_allowed: bool = (Ss > 0);
    if (Ss == 0) {
        let mut s: i32 = ({ ReadSymbol_244((dc_huff).clone(), (br).clone()) });
        if (s >= kJpegDCAlphabetSize_9.with(|rc| *rc.borrow())) {
            write!(
                libcc2rs::cerr(),
                "Invalid Huffman symbol {:} for DC coefficient.\n",
                s,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SYMBOL);
            return false;
        }
        let mut diff: i32 = 0;
        if (s > 0) {
            let mut bits: i32 =
                ({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), s) });
            diff = ({ HuffExtend_245(bits, s) });
        }
        let mut coeff: i32 = ({ diff } + { ((last_dc_coeff.read()) as i32) });
        let mut dc_coeff: i32 = (coeff * Am);
        elem!(coeffs, 0).write((dc_coeff as i16));
        if ({ dc_coeff } != { ((elem!(coeffs, 0).read()) as i32) }) {
            write!(libcc2rs::cerr(), "Invalid DC coefficient {:}\n", dc_coeff,);
            field!(jpg, error).write(brunsli_JPEGReadError_NON_REPRESENTABLE_DC_COEFF);
            return false;
        }
        last_dc_coeff.write((coeff as i16));
        Ss.prefix_inc();
    }
    if (Ss > Se) {
        return true;
    }
    if ((eobrun.read()) > 0) {
        eobrun.with_mut(|__v| {
            __v.prefix_dec();
        });
        return true;
    }
    num_zero_runs.write(0);
    {
        let mut k: i32 = Ss;
        'loop_: while (k <= Se) {
            'for_body: {
                let mut sr: i32 = ({ ReadSymbol_244((ac_huff).clone(), (br).clone()) });
                if (sr >= kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow())) {
                    write!(
                        libcc2rs::cerr(),
                        "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                        sr,
                        k,
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SYMBOL);
                    return false;
                }
                let mut r: i32 = (sr >> 4);
                let mut s: i32 = (sr & 15);
                if (s > 0) {
                    k += r;
                    if (k > Se) {
                        write!(
                            libcc2rs::cerr(),
                            "Out-of-band coefficient {:} band was {:}-{:}\n",
                            k,
                            Ss,
                            Se,
                        );
                        field!(jpg, error).write(brunsli_JPEGReadError_OUT_OF_BAND_COEFF);
                        return false;
                    }
                    if ((s + Al) >= kJpegDCAlphabetSize_9.with(|rc| *rc.borrow())) {
                        write!(
                            libcc2rs::cerr(),
                            "Out of range AC coefficient value: s = {:} Al = {:} k = {:}\n",
                            s,
                            Al,
                            k,
                        );
                        field!(jpg, error).write(brunsli_JPEGReadError_NON_REPRESENTABLE_AC_COEFF);
                        return false;
                    }
                    let mut bits: i32 =
                        ({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), s) });
                    let mut coeff: i32 = ({ HuffExtend_245(bits, s) });
                    elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .write(((coeff * Am) as i16));
                    num_zero_runs.write(0);
                } else if (r == 15) {
                    k += 15;
                    num_zero_runs.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                } else {
                    if ((eobrun_allowed) && (k == Ss)) && ((eobrun.read()) == 0) {
                        reset_state.write(true);
                    }
                    eobrun.write((1 << r));
                    if (r > 0) {
                        if !(eobrun_allowed) {
                            write!(libcc2rs::cerr(), "End-of-block run crossing DC coeff.\n",);
                            field!(jpg, error).write(brunsli_JPEGReadError_EOB_RUN_TOO_LONG);
                            return false;
                        }
                        let __rhs =
                            ({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), r) });
                        {
                            eobrun.with_mut(|__v| *__v = *__v + __rhs)
                        };
                    }
                    break 'loop_;
                }
            }
            k.postfix_inc();
        }
    }
    eobrun.with_mut(|__v| {
        __v.prefix_dec();
    });
    return true;
}
pub fn RefineDCTBlock_247(
    mut ac_huff: Ptr<brunsli_HuffmanTableEntry>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut eobrun: Ptr<i32>,
    mut reset_state: Ptr<bool>,
    mut br: Ptr<BitReaderState_243>,
    mut jpg: Ptr<brunsli_JPEGData>,
    mut coeffs: Ptr<i16>,
) -> bool {
    let mut Am: i32 = (1 << Al);
    let mut eobrun_allowed: bool = (Ss > 0);
    if (Ss == 0) {
        let mut s: i32 = ({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), 1) });
        let mut dc_coeff: i16 = (elem!(coeffs, 0).read());
        dc_coeff = { ((dc_coeff as i32) | (s * Am)) as i16 };
        elem!(coeffs, 0).write(dc_coeff);
        Ss.prefix_inc();
    }
    if (Ss > Se) {
        return true;
    }
    let mut p1: i32 = Am;
    let mut m1: i32 = -Am;
    let mut k: i32 = Ss;
    let mut r: i32 = 0_i32;
    let mut s: i32 = 0_i32;
    let mut in_zero_run: bool = false;
    if ((eobrun.read()) <= 0) {
        'loop_: while (k <= Se) {
            'for_body: {
                s = ({ ReadSymbol_244((ac_huff).clone(), (br).clone()) });
                if (s >= kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow())) {
                    write!(
                        libcc2rs::cerr(),
                        "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                        s,
                        k,
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SYMBOL);
                    return false;
                }
                r = (s >> 4);
                s &= 15;
                if (s != 0) {
                    if (s != 1) {
                        write!(
                            libcc2rs::cerr(),
                            "Invalid Huffman symbol {:} for AC coefficient {:}\n",
                            s,
                            k,
                        );
                        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SYMBOL);
                        return false;
                    }
                    s = if (({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), 1) })
                        != 0)
                    {
                        p1
                    } else {
                        m1
                    };
                    in_zero_run = false;
                } else {
                    if (r != 15) {
                        if ((eobrun_allowed) && (k == Ss)) && ((eobrun.read()) == 0) {
                            reset_state.write(true);
                        }
                        eobrun.write((1 << r));
                        if (r > 0) {
                            if !(eobrun_allowed) {
                                write!(libcc2rs::cerr(), "End-of-block run crossing DC coeff.\n",);
                                field!(jpg, error).write(brunsli_JPEGReadError_EOB_RUN_TOO_LONG);
                                return false;
                            }
                            let __rhs = ({
                                BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), r)
                            });
                            {
                                eobrun.with_mut(|__v| *__v = *__v + __rhs)
                            };
                        }
                        break 'loop_;
                    }
                    in_zero_run = true;
                }
                let mut __do_while = true;
                'loop_: while __do_while || (k <= Se) {
                    __do_while = false;
                    let mut thiscoef: i16 = (elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .read());
                    if ((thiscoef as i32) != 0) {
                        if (({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), 1) })
                            != 0)
                        {
                            if (((thiscoef as i32) & p1) == 0) {
                                if ((thiscoef as i32) >= 0) {
                                    thiscoef = { ((thiscoef as i32) + p1) as i16 };
                                } else {
                                    thiscoef = { ((thiscoef as i32) + m1) as i16 };
                                }
                            }
                        }
                        elem!(
                            coeffs,
                            ({
                                let __idx0 = (k) as usize;
                                kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                            })
                        )
                        .write(thiscoef);
                    } else {
                        if ((*r.prefix_dec()) < 0) {
                            break;
                        }
                    }
                    k.postfix_inc();
                }
                if (s != 0) {
                    if (k > Se) {
                        write!(
                            libcc2rs::cerr(),
                            "Out-of-band coefficient {:} band was {:}-{:}\n",
                            k,
                            Ss,
                            Se,
                        );
                        field!(jpg, error).write(brunsli_JPEGReadError_OUT_OF_BAND_COEFF);
                        return false;
                    }
                    elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .write((s as i16));
                }
            }
            k.postfix_inc();
        }
    }
    if in_zero_run {
        write!(libcc2rs::cerr(), "Extra zero run before end-of-block.\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_EXTRA_ZERO_RUN);
        return false;
    }
    if ((eobrun.read()) > 0) {
        'loop_: while (k <= Se) {
            'for_body: {
                let mut thiscoef: i16 = (elem!(
                    coeffs,
                    ({
                        let __idx0 = (k) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    })
                )
                .read());
                if ((thiscoef as i32) != 0) {
                    if (({ BitReaderState_243::ReadBits(LvalueRef::bind((br).clone()), 1) }) != 0) {
                        if (((thiscoef as i32) & p1) == 0) {
                            if ((thiscoef as i32) >= 0) {
                                thiscoef = { ((thiscoef as i32) + p1) as i16 };
                            } else {
                                thiscoef = { ((thiscoef as i32) + m1) as i16 };
                            }
                        }
                    }
                    elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .write(thiscoef);
                }
            }
            k.postfix_inc();
        }
    }
    eobrun.with_mut(|__v| {
        __v.prefix_dec();
    });
    return true;
}
pub fn ProcessRestart_248(
    mut data: Ptr<u8>,
    mut len: usize,
    mut next_restart_marker: Ptr<i32>,
    mut br: Ptr<BitReaderState_243>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let pos: Value<usize> = Rc::new(RefCell::new(0_usize));
    if !({
        BitReaderState_243::FinishStream(
            LvalueRef::bind((br).clone()),
            (jpg).clone(),
            (pos.as_pointer()),
        )
    }) {
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SCAN);
        return false;
    }
    let mut expected_marker: i32 = (208 + (next_restart_marker.read()));
    if ((*pos.borrow()).wrapping_add(2_usize) > len)
        || (((elem!(data, (*pos.borrow())).read()) as i32) != 255)
    {
        write!(
            libcc2rs::cerr(),
            "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
            (if ((*pos.borrow()) < len) {
                ((elem!(data, (*pos.borrow())).read()) as i32)
            } else {
                0
            }),
            (*pos.borrow()),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND);
        return false;
    };
    let mut marker: i32 = ((elem!(data, (*pos.borrow()).wrapping_add(1_usize)).read()) as i32);
    if (marker != expected_marker) {
        write!(
            libcc2rs::cerr(),
            "Did not find expected restart marker {:} actual={:}\n",
            expected_marker,
            marker,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_WRONG_RESTART_MARKER);
        return false;
    }
    ({
        BitReaderState_243::Reset(LvalueRef::bind((br).clone()), {
            (*pos.borrow()).wrapping_add(2_usize)
        })
    });
    {
        next_restart_marker.with_mut(|__v| *__v = *__v + 1)
    };
    {
        next_restart_marker.with_mut(|__v| *__v = *__v & 7)
    };
    return true;
}
pub fn ProcessScan_249(
    mut data: Ptr<u8>,
    mut len: usize,
    dc_huff_lut: LvalueRef<Const<CxxVector<brunsli_HuffmanTableEntry>>>,
    ac_huff_lut: LvalueRef<Const<CxxVector<brunsli_HuffmanTableEntry>>>,
    mut scan_progression: Ptr<Box<[u16]>>,
    mut is_progressive: bool,
    mut pos: Ptr<usize>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let dc_huff_lut = dc_huff_lut.as_pointer();
    let ac_huff_lut = ac_huff_lut.as_pointer();
    if !({ ProcessSOS_236((data).clone(), len, (pos).clone(), (jpg).clone()) }) {
        return false;
    }
    let mut scan_info: Ptr<brunsli_JPEGScanInfo> =
        (CxxVector::back((field_ptr!(jpg, scan_info)).bind_lvalue()));
    let mut is_interleaved: bool = (scan_info.with(|__s| __s.num_components) > 1_usize);
    let mut MCUs_per_row: i32 = 0_i32;
    let mut MCU_rows: i32 = 0_i32;
    if is_interleaved {
        MCUs_per_row = jpg.with(|__s| __s.MCU_cols);
        MCU_rows = jpg.with(|__s| __s.MCU_rows);
    } else {
        let c: Ptr<brunsli_JPEGComponent> = CxxVector::element(
            (field_ptr!(jpg, components)).bind_lvalue(),
            (elem!(field_ref!(scan_info, components).decay(), 0_usize).with(|__s| __s.comp_idx)
                as usize),
        );
        MCUs_per_row = ({
            DivCeil_232(
                ({ jpg.with(|__s| __s.width) } * { c.with(|__s| __s.h_samp_factor) }),
                (8 * jpg.with(|__s| __s.max_h_samp_factor)),
            )
        });
        MCU_rows = ({
            DivCeil_232(
                ({ jpg.with(|__s| __s.height) } * { c.with(|__s| __s.v_samp_factor) }),
                (8 * jpg.with(|__s| __s.max_v_samp_factor)),
            )
        });
    }
    let last_dc_coeff: Value<Box<[i16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i16; 4])));
    object!(
        br,
        BitReaderState_243::constructor_1((data).clone(), len, (pos.read()))
    );
    let mut restarts_to_go: i32 = jpg.with(|__s| __s.restart_interval);
    let next_restart_marker: Value<i32> = Rc::new(RefCell::new(0));
    let eobrun: Value<i32> = Rc::new(RefCell::new(-1_i32));
    let block_scan_index: Value<i32> = Rc::new(RefCell::new(0));
    let mut Al: i32 = if is_progressive {
        scan_info.with(|__s| __s.Al)
    } else {
        0
    };
    let mut Ah: i32 = if is_progressive {
        scan_info.with(|__s| __s.Ah)
    } else {
        0
    };
    let mut Ss: i32 = if is_progressive {
        scan_info.with(|__s| __s.Ss)
    } else {
        0
    };
    let mut Se: i32 = if is_progressive {
        scan_info.with(|__s| __s.Se)
    } else {
        63
    };
    let mut scan_bitmask: u16 = (if (Ah == 0) {
        ((65535 << Al) as u32)
    } else {
        (1_u32 << Al)
    } as u16);
    let mut refinement_bitmask: u16 = (((1 << Al) - 1) as u16);
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < { scan_info.with(|__s| __s.num_components) }) {
            'for_body: {
                let mut comp_idx: i32 = (elem!(field_ref!(scan_info, components).decay(), i)
                    .with(|__s| __s.comp_idx) as i32);
                {
                    let mut k: i32 = Ss;
                    'loop_: while (k <= Se) {
                        'for_body: {
                            if (({
                                ((elem!(scan_progression.offset((comp_idx) as isize).decay(), k)
                                    .read()) as i32)
                            } & { (scan_bitmask as i32) })
                                != 0)
                            {
                                write!(
                                    libcc2rs::cerr(),
                                    "Overlapping scans: component = {:} k = {:} prev_mask: {:} cur_mask: {:}\n",
                                    comp_idx,
                                    k,
                                    (elem!(scan_progression.offset((i) as isize).decay(), k)
                                        .read()),
                                    scan_bitmask,
                                );
                                field!(jpg, error).write(brunsli_JPEGReadError_OVERLAPPING_SCANS);
                                return false;
                            }
                            if (({
                                ((elem!(scan_progression.offset((comp_idx) as isize).decay(), k)
                                    .read()) as i32)
                            } & { (refinement_bitmask as i32) })
                                != 0)
                            {
                                write!(
                                    libcc2rs::cerr(),
                                    "Invalid scan order, a more refined scan was already done: component = {:} k = {:} prev_mask: {:} cur_mask: {:}\n",
                                    comp_idx,
                                    k,
                                    (elem!(scan_progression.offset((i) as isize).decay(), k)
                                        .read()),
                                    scan_bitmask,
                                );
                                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SCAN_ORDER);
                                return false;
                            }
                            elem!(scan_progression.offset((comp_idx) as isize).decay(), k).write({
                                (((elem!(scan_progression.offset((comp_idx) as isize).decay(), k)
                                    .read()) as i32)
                                    | (scan_bitmask as i32)) as u16
                            });
                        }
                        k.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    if (Al > 10) {
        write!(
            libcc2rs::cerr(),
            "Scan parameter Al = {:} is not supported in brunsli.\n",
            Al,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_NON_REPRESENTABLE_AC_COEFF);
        return false;
    }
    {
        let mut mcu_y: i32 = 0;
        'loop_: while (mcu_y < MCU_rows) {
            'for_body: {
                {
                    let mut mcu_x: i32 = 0;
                    'loop_: while (mcu_x < MCUs_per_row) {
                        'for_body: {
                            if (jpg.with(|__s| __s.restart_interval) > 0) {
                                if (restarts_to_go == 0) {
                                    if ({
                                        ProcessRestart_248(
                                            (data).clone(),
                                            len,
                                            (next_restart_marker.as_pointer()),
                                            (br.as_pointer()),
                                            (jpg).clone(),
                                        )
                                    }) {
                                        restarts_to_go = jpg.with(|__s| __s.restart_interval);
                                        {
                                            let mut __tmp_10 = { (last_dc_coeff.decay()).to_any() };
                                            (__tmp_10).memset(
                                                (0) as u8,
                                                (::std::mem::size_of::<[i16; 4]>()),
                                            );
                                            ((__tmp_10).clone())
                                        };
                                        if ((*eobrun.borrow()) > 0) {
                                            write!(
                                                libcc2rs::cerr(),
                                                "End-of-block run too long.\n",
                                            );
                                            field!(jpg, error)
                                                .write(brunsli_JPEGReadError_EOB_RUN_TOO_LONG);
                                            return false;
                                        }
                                        (*eobrun.borrow_mut()) = -1_i32;
                                    } else {
                                        return false;
                                    }
                                }
                                restarts_to_go.prefix_dec();
                            }
                            if ({
                                BitReaderState_243::IsUnhealthy(LvalueRef::bind(br.as_pointer()))
                            }) {
                                write!(libcc2rs::cerr(), "Unexpected end of scan.\n",);
                                field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SCAN);
                                return false;
                            }
                            {
                                let mut i: usize = 0_usize;
                                'loop_: while ({ i } < { scan_info.with(|__s| __s.num_components) })
                                {
                                    'for_body: {
                                        let mut si: Ptr<brunsli_JPEGComponentScanInfo> =
                                            (field_ref!(scan_info, components).decay().offset(i));
                                        let mut c: Ptr<brunsli_JPEGComponent> =
                                            (CxxVector::element(
                                                (field_ptr!(jpg, components)).bind_lvalue(),
                                                (si.with(|__s| __s.comp_idx) as usize),
                                            ));
                                        let mut dc_lut: Ptr<brunsli_HuffmanTableEntry> =
                                            (CxxVector::element_const(
                                                ((dc_huff_lut).clone()).bind_lvalue_const(),
                                                (({ si.with(|__s| __s.dc_tbl_idx) } * {
                                                    kJpegHuffmanLutSize_231.with(|rc| *rc.borrow())
                                                })
                                                    as usize),
                                            ));
                                        let mut ac_lut: Ptr<brunsli_HuffmanTableEntry> =
                                            (CxxVector::element_const(
                                                ((ac_huff_lut).clone()).bind_lvalue_const(),
                                                (({ si.with(|__s| __s.ac_tbl_idx) } * {
                                                    kJpegHuffmanLutSize_231.with(|rc| *rc.borrow())
                                                })
                                                    as usize),
                                            ));
                                        let mut nblocks_y: i32 = if is_interleaved {
                                            c.with(|__s| __s.v_samp_factor)
                                        } else {
                                            1
                                        };
                                        let mut nblocks_x: i32 = if is_interleaved {
                                            c.with(|__s| __s.h_samp_factor)
                                        } else {
                                            1
                                        };
                                        {
                                            let mut iy: i32 = 0;
                                            'loop_: while (iy < nblocks_y) {
                                                'for_body: {
                                                    {
                                                        let mut ix: i32 = 0;
                                                        'loop_: while (ix < nblocks_x) {
                                                            'for_body: {
                                                                let mut block_y: i32 =
                                                                    ((mcu_y * nblocks_y) + iy);
                                                                let mut block_x: i32 =
                                                                    ((mcu_x * nblocks_x) + ix);
                                                                let mut block_idx: i32 =
                                                                    ((((block_y as u32)
                                                                        .wrapping_mul(c.with(
                                                                            |__s| {
                                                                                __s.width_in_blocks
                                                                            },
                                                                        )))
                                                                    .wrapping_add((block_x as u32)))
                                                                        as i32);
                                                                let reset_state: Value<bool> =
                                                                    Rc::new(RefCell::new(false));
                                                                let num_zero_runs: Value<i32> =
                                                                    Rc::new(RefCell::new(0));
                                                                let mut coeffs: Ptr<i16> =
                                                                    (CxxVector::element(
                                                                        (field_ptr!(c, coeffs))
                                                                            .bind_lvalue(),
                                                                        ((block_idx
                                                                            * kDCTBlockSize_3.with(
                                                                                |rc| *rc.borrow(),
                                                                            ))
                                                                            as usize),
                                                                    ));
                                                                if (Ah == 0) {
                                                                    if !({
                                                                        DecodeDCTBlock_246(
                                                                            (dc_lut).clone(),
                                                                            (ac_lut).clone(),
                                                                            Ss,
                                                                            Se,
                                                                            Al,
                                                                            (eobrun.as_pointer()),
                                                                            (reset_state
                                                                                .as_pointer()),
                                                                            (num_zero_runs
                                                                                .as_pointer()),
                                                                            (br.as_pointer()),
                                                                            (jpg).clone(),
                                                                            (last_dc_coeff
                                                                                .decay()
                                                                                .offset(si.with(
                                                                                    |__s| {
                                                                                        __s.comp_idx
                                                                                    },
                                                                                ))),
                                                                            (coeffs).clone(),
                                                                        )
                                                                    }) {
                                                                        return false;
                                                                    }
                                                                } else {
                                                                    if !({
                                                                        RefineDCTBlock_247(
                                                                            (ac_lut).clone(),
                                                                            Ss,
                                                                            Se,
                                                                            Al,
                                                                            (eobrun.as_pointer()),
                                                                            (reset_state
                                                                                .as_pointer()),
                                                                            (br.as_pointer()),
                                                                            (jpg).clone(),
                                                                            (coeffs).clone(),
                                                                        )
                                                                    }) {
                                                                        return false;
                                                                    }
                                                                }
                                                                if (*reset_state.borrow()) {
                                                                    CxxVector::emplace_back(
                                                                        (field_ptr!(
                                                                            scan_info,
                                                                            reset_points
                                                                        ))
                                                                        .bind_lvalue(),
                                                                        {
                                                                            (*block_scan_index
                                                                                .borrow())
                                                                        },
                                                                    );
                                                                }
                                                                if ((*num_zero_runs.borrow()) > 0) {
                                                                    let info : Value<brunsli_JPEGScanInfo_ExtraZeroRunInfo > = Rc::new(RefCell::new(<brunsli_JPEGScanInfo_ExtraZeroRunInfo >::default() )) ;
                                                                    (*info.borrow_mut())
                                                                        .block_idx =
                                                                        (*block_scan_index
                                                                            .borrow());
                                                                    (*info.borrow_mut())
                                                                        .num_extra_zero_runs =
                                                                        (*num_zero_runs.borrow());
                                                                    CxxVector::push_back(
                                                                        (field_ptr!(
                                                                            scan_info,
                                                                            extra_zero_runs
                                                                        ))
                                                                        .bind_lvalue(),
                                                                        (info.as_pointer())
                                                                            .bind_lvalue_const(),
                                                                    );
                                                                }
                                                                (*block_scan_index.borrow_mut())
                                                                    .prefix_inc();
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
    if ((*eobrun.borrow()) > 0) {
        write!(libcc2rs::cerr(), "End-of-block run too long.\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_EOB_RUN_TOO_LONG);
        return false;
    }
    if !({
        BitReaderState_243::FinishStream(
            LvalueRef::bind(br.as_pointer()),
            (jpg).clone(),
            (pos).clone(),
        )
    }) {
        field!(jpg, error).write(brunsli_JPEGReadError_INVALID_SCAN);
        return false;
    }
    if ({ (pos.read()) } > { len }) {
        write!(
            libcc2rs::cerr(),
            "Unexpected end of file during scan. pos={:} len={:}\n",
            (pos.read()),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_UNEXPECTED_EOF);
        return false;
    }
    return true;
}
pub fn FixupIndexes_250(mut jpg: Ptr<brunsli_JPEGData>) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut c: Ptr<brunsli_JPEGComponent> =
                    (CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)));
                let mut found_index: bool = false;
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j } < {
                        CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
                    }) {
                        'for_body: {
                            if ({
                                CxxVector::element((field_ptr!(jpg, quant)).bind_lvalue(), (j))
                                    .with(|__s| __s.index)
                            } == { (c.with(|__s| __s.quant_idx) as i32) })
                            {
                                field!(c, quant_idx).write((j as u8));
                                found_index = true;
                                break 'loop_;
                            }
                        }
                        j.prefix_inc();
                    }
                }
                if !(found_index) {
                    write!(libcc2rs::cerr(), "Quantization table with index ",);
                    libcc2rs::cerr().write_all(
                        &([
                            (&[c.with(|__s| __s.quant_idx) as u8] as &[u8]),
                            (b" not found." as &[u8]),
                            (b"\n" as &[u8]),
                        ]
                        .concat()),
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_QUANT_TABLE_NOT_FOUND);
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn FindNextMarker_251(mut data: Ptr<u8>, mut len: usize, mut pos: usize) -> usize {
    let mut num_skipped: usize = 0_usize;
    'loop_: while ((pos).wrapping_add(1_usize) < len)
        && (((((elem!(data, pos).read()) as i32) != 255)
            || (((elem!(data, (pos).wrapping_add(1_usize)).read()) as i32) < 192))
            || (!(({
                let __idx0 =
                    (((elem!(data, (pos).wrapping_add(1_usize)).read()) as i32) - 192) as usize;
                kIsValidMarker_252.with(|rc| rc.borrow()[__idx0])
            }) != 0)))
    {
        pos.prefix_inc();
        num_skipped.prefix_inc();
    }
    return num_skipped;
}
pub fn ReadJpeg_196(
    mut data: Ptr<u8>,
    mut len: usize,
    mut mode: brunsli_JpegReadMode,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let pos: Value<usize> = Rc::new(RefCell::new(0_usize));
    if ((*pos.borrow()).wrapping_add(2_usize) > len)
        || (((elem!(data, (*pos.borrow())).read()) as i32) != 255)
    {
        write!(
            libcc2rs::cerr(),
            "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
            (if ((*pos.borrow()) < len) {
                ((elem!(data, (*pos.borrow())).read()) as i32)
            } else {
                0
            }),
            (*pos.borrow()),
            len,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND);
        return false;
    };
    let mut marker: i32 = ((elem!(data, (*pos.borrow()).wrapping_add(1_usize)).read()) as i32);
    (*pos.borrow_mut()) = { (*pos.borrow()).wrapping_add(2_usize) };
    if (marker != 216) {
        write!(
            libcc2rs::cerr(),
            "Did not find expected SOI marker, actual={:}\n",
            marker,
        );
        field!(jpg, error).write(brunsli_JPEGReadError_SOI_NOT_FOUND);
        return false;
    }
    let mut lut_size: i32 = (kMaxHuffmanTables_6.with(|rc| *rc.borrow())
        * kJpegHuffmanLutSize_231.with(|rc| *rc.borrow()));
    object!(
        dc_huff_lut,
        (CxxVector<brunsli_HuffmanTableEntry>),
        |dc_huff_lut| Constructor::construct((dc_huff_lut.clone()), ((lut_size as usize),))
    );
    object!(
        ac_huff_lut,
        (CxxVector<brunsli_HuffmanTableEntry>),
        |ac_huff_lut| Constructor::construct((ac_huff_lut.clone()), ((lut_size as usize),))
    );
    let mut found_sof: bool = false;
    let found_dri: Value<bool> = Rc::new(RefCell::new(false));
    let scan_progression: Value<Box<[Box<[u16]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([0_u16; 64]),
        Box::<[_]>::from([0; 64]),
        Box::<[_]>::from([0; 64]),
        Box::<[_]>::from([0; 64]),
    ])));
    CxxVector::resize((field_ptr!(jpg, padding_bits)).bind_lvalue(), (0_usize));
    let mut is_progressive: bool = false;
    let mut __do_while = true;
    'loop_: while __do_while || (marker != 217) {
        __do_while = false;
        let mut num_skipped: usize =
            ({ FindNextMarker_251((data).clone(), len, { (*pos.borrow()) }) });
        if (num_skipped > 0_usize) {
            CxxVector::push_back_rvalue(
                (field_ptr!(jpg, marker_order)).bind_lvalue(),
                ((Rc::new(RefCell::new(255_u8))).as_pointer()).bind_rvalue(),
            );
            {
                temporary!(__tmp_12: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_13: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_11: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back_rvalue(
                    (field_ptr!(jpg, inter_marker_data)).bind_lvalue(),
                    (temporary!(__tmp_11, {
                        Constructor::construct((__tmp_11.as_pointer()), ());
                        let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                            CxxVector::end((__tmp_11.as_pointer()).bind_lvalue()),
                        ));
                        CxxVector::insert_iterators(
                            (__tmp_11.as_pointer()).bind_lvalue(),
                            ParameterObject::bind(__pos.as_pointer()),
                            (temporary!(
                                __tmp_12 =
                                    Rc::new(RefCell::new(data.offset((*pos.borrow()) as isize)))
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_13 = Rc::new(RefCell::new(
                                    data.offset((*pos.borrow()) as isize)
                                        .offset((num_skipped) as isize)
                                ))
                            ))
                            .bind_parameter_object(),
                        );
                    }))
                    .bind_rvalue(),
                )
            };
            (*pos.borrow_mut()) = { (*pos.borrow()).wrapping_add(num_skipped) };
        }
        if ((*pos.borrow()).wrapping_add(2_usize) > len)
            || (((elem!(data, (*pos.borrow())).read()) as i32) != 255)
        {
            write!(
                libcc2rs::cerr(),
                "Marker byte (0xff) expected, found: {:} pos={:} len={:}\n",
                (if ((*pos.borrow()) < len) {
                    ((elem!(data, (*pos.borrow())).read()) as i32)
                } else {
                    0
                }),
                (*pos.borrow()),
                len,
            );
            field!(jpg, error).write(brunsli_JPEGReadError_MARKER_BYTE_NOT_FOUND);
            return false;
        };
        marker = ((elem!(data, (*pos.borrow()).wrapping_add(1_usize)).read()) as i32);
        (*pos.borrow_mut()) = { (*pos.borrow()).wrapping_add(2_usize) };
        let mut ok: bool = true;
        'switch: {
            match { marker } {
                __v if __v == 192 || __v == 193 || __v == 194 => {
                    is_progressive = (marker == 194);
                    ok = ({
                        ProcessSOF_235((data).clone(), len, mode, (pos.as_pointer()), (jpg).clone())
                    });
                    found_sof = true;
                    break 'switch;
                }
                __v if __v == 196 => {
                    ok = ({
                        ProcessDHT_237(
                            (data).clone(),
                            len,
                            mode,
                            (dc_huff_lut.as_pointer()),
                            (ac_huff_lut.as_pointer()),
                            (pos.as_pointer()),
                            (jpg).clone(),
                        )
                    });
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
                        ok = ({
                            ProcessScan_249(
                                (data).clone(),
                                len,
                                LvalueRef::bind(dc_huff_lut.as_pointer()),
                                LvalueRef::bind(ac_huff_lut.as_pointer()),
                                scan_progression.decay(),
                                is_progressive,
                                (pos.as_pointer()),
                                (jpg).clone(),
                            )
                        });
                    }
                    break 'switch;
                }
                __v if __v == 219 => {
                    ok = ({
                        ProcessDQT_239((data).clone(), len, (pos.as_pointer()), (jpg).clone())
                    });
                    break 'switch;
                }
                __v if __v == 221 => {
                    ok = ({
                        ProcessDRI_240(
                            (data).clone(),
                            len,
                            (pos.as_pointer()),
                            (found_dri.as_pointer()),
                            (jpg).clone(),
                        )
                    });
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
                        ok = ({
                            ProcessAPP_241((data).clone(), len, (pos.as_pointer()), (jpg).clone())
                        });
                    }
                    break 'switch;
                }
                __v if __v == 254 => {
                    if ((mode as i32) != (brunsli_JpegReadMode_JPEG_READ_TABLES as i32)) {
                        ok = ({
                            ProcessCOM_242((data).clone(), len, (pos.as_pointer()), (jpg).clone())
                        });
                    }
                    break 'switch;
                }
                _ => {
                    write!(
                        libcc2rs::cerr(),
                        "Unsupported marker: {:} pos={:} len={:}\n",
                        marker,
                        (*pos.borrow()),
                        len,
                    );
                    field!(jpg, error).write(brunsli_JPEGReadError_UNSUPPORTED_MARKER);
                    ok = false;
                    break 'switch;
                }
            }
        };
        if !(ok) {
            return false;
        }
        CxxVector::push_back_rvalue(
            (field_ptr!(jpg, marker_order)).bind_lvalue(),
            ((Rc::new(RefCell::new((marker as u8)))).as_pointer()).bind_rvalue(),
        );
        if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_HEADER as i32)) && (found_sof) {
            break;
        }
    }
    if !(found_sof) {
        write!(libcc2rs::cerr(), "Missing SOF marker.\n",);
        field!(jpg, error).write(brunsli_JPEGReadError_SOF_NOT_FOUND);
        return false;
    }
    if ((mode as i32) == (brunsli_JpegReadMode_JPEG_READ_ALL as i32)) {
        if ((*pos.borrow()) < len) {
            {
                temporary!(__tmp_15: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_16: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_14: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (field_ptr!(jpg, tail_data)).bind_lvalue(),
                    (temporary!(__tmp_14, {
                        Constructor::construct((__tmp_14.as_pointer()), ());
                        let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                            CxxVector::end((__tmp_14.as_pointer()).bind_lvalue()),
                        ));
                        CxxVector::insert_iterators(
                            (__tmp_14.as_pointer()).bind_lvalue(),
                            ParameterObject::bind(__pos.as_pointer()),
                            (temporary!(
                                __tmp_15 =
                                    Rc::new(RefCell::new(data.offset((*pos.borrow()) as isize)))
                            ))
                            .bind_parameter_object(),
                            (temporary!(
                                __tmp_16 = Rc::new(RefCell::new(data.offset((len) as isize)))
                            ))
                            .bind_parameter_object(),
                        );
                    }))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        if !({ FixupIndexes_250((jpg).clone()) }) {
            return false;
        }
        if CxxVector::empty((field_ptr!(jpg, huffman_code)).bind_lvalue_const()) {
            write!(libcc2rs::cerr(), "Need at least one Huffman code table.\n",);
            field!(jpg, error).write(brunsli_JPEGReadError_HUFFMAN_TABLE_ERROR);
            return false;
        }
        if ({ CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const()) } >= {
            (kMaxDHTMarkers_10.with(|rc| *rc.borrow()) as usize)
        }) {
            write!(libcc2rs::cerr(), "Too many Huffman tables.\n",);
            field!(jpg, error).write(brunsli_JPEGReadError_HUFFMAN_TABLE_ERROR);
            return false;
        }
    }
    return true;
}
thread_local!(
    static kIsValidMarker_252: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u8, 1_u8, 1_u8, 0_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 0_u8, 1_u8, 1_u8, 1_u8, 0_u8, 1_u8,
        0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8,
        1_u8, 1_u8, 1_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
        0_u8, 0_u8, 1_u8, 0_u8,
    ])));
);
impl Constructor<()> for brunsli_HuffmanTableEntry {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn NextTableBitSize_253(mut count: Ptr<i32>, mut len: i32) -> i32 {
    let mut left: i32 = (1 << (len - kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow())));
    'loop_: while (len < kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) {
        left -= (elem!(count, len).read());
        if (left <= 0) {
            break;
        }
        len.prefix_inc();
        left <<= 1;
    }
    return (len - kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow()));
}
pub fn BuildJpegHuffmanTable_238(
    mut count: Ptr<i32>,
    mut symbols: Ptr<i32>,
    mut lut: Ptr<brunsli_HuffmanTableEntry>,
) {
    let mut code: brunsli_HuffmanTableEntry = <brunsli_HuffmanTableEntry>::default();
    let mut table: Ptr<brunsli_HuffmanTableEntry> = Ptr::<brunsli_HuffmanTableEntry>::null();
    let mut len: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut key: i32 = 0_i32;
    let mut reps: i32 = 0_i32;
    let mut low: i32 = 0_i32;
    let mut table_bits: i32 = 0_i32;
    let mut table_size: i32 = 0_i32;
    let tmp_count: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i32; 17])));
    let mut total_count: i32 = 0;
    len = 1;
    'loop_: while (len <= kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) {
        'for_body: {
            (*tmp_count.borrow_mut())[(len) as usize] = (elem!(count, len).read());
            total_count += (*tmp_count.borrow())[(len) as usize];
        }
        len.prefix_inc();
    }
    table = (lut).clone();
    table_bits = kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow());
    table_size = (1 << table_bits);
    if (total_count == 1) {
        code.bits = 0_u8;
        code.value = ((elem!(symbols, 0).read()) as u16);
        key = 0;
        'loop_: while (key < table_size) {
            'for_body: {
                elem!(table, key).write(code);
            }
            key.prefix_inc();
        }
        return;
    }
    key = 0;
    idx = 0;
    len = 1;
    'loop_: while (len <= kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow())) {
        'for_body: {
            'loop_: while ((*tmp_count.borrow())[(len) as usize] > 0) {
                'for_body: {
                    code.bits = (len as u8);
                    code.value = ((elem!(symbols, idx.postfix_inc()).read()) as u16);
                    reps = (1 << (kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow()) - len));
                    'loop_: while (reps.postfix_dec() != 0) {
                        elem!(table, key.postfix_inc()).write(code);
                    }
                }
                (*tmp_count.borrow_mut())[(len) as usize].prefix_dec();
            }
        }
        len.prefix_inc();
    }
    table += table_size;
    table_size = 0;
    low = 0;
    len = (kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow()) + 1);
    'loop_: while (len <= kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) {
        'for_body: {
            'loop_: while ((*tmp_count.borrow())[(len) as usize] > 0) {
                'for_body: {
                    if (low >= table_size) {
                        table += table_size;
                        table_bits = ({ NextTableBitSize_253(tmp_count.decay(), len) });
                        table_size = (1 << table_bits);
                        low = 0;
                        field!(elem!(lut, key), bits).write(
                            ((table_bits + kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow()))
                                as u8),
                        );
                        field!(elem!(lut, key), value).write(
                            (({ (((table).clone() - (lut).clone()) as i64) } - { (key as i64) })
                                as u16),
                        );
                        key.prefix_inc();
                    }
                    code.bits =
                        ((len - kJpegHuffmanRootTableBits_230.with(|rc| *rc.borrow())) as u8);
                    code.value = ((elem!(symbols, idx.postfix_inc()).read()) as u16);
                    reps = (1 << (table_bits - (code.bits as i32)));
                    'loop_: while (reps.postfix_dec() != 0) {
                        elem!(table, low.postfix_inc()).write(code);
                    }
                }
                (*tmp_count.borrow_mut())[(len) as usize].prefix_dec();
            }
        }
        len.prefix_inc();
    }
}
impl brunsli_Storage {
    pub fn constructor_1(this: Ptr<Self>, mut data: Ptr<u8>, mut length: usize) {
        field!(this, data).write((data).clone());
        field!(this, length).write(length);
        field!(this, pos).write(0_usize);
        if !(length > 0_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"write_bits.cc"),
                    14,
                    Ptr::<i8>::from_string_literal(b"Storage"),
                )
            });
            'loop_: while true {}
        };
        elem!(data, 0).write(0_u8);
    }
}
impl brunsli_Storage {}
impl brunsli_Storage {
    pub fn AppendBytes(this: LvalueRef<Self>, mut src: Ptr<u8>, mut len: usize) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.pos) & 7_usize) == 0_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"write_bits.cc"),
                    19,
                    Ptr::<i8>::from_string_literal(b"AppendBytes"),
                )
            });
            'loop_: while true {}
        };
        if !(({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(this.clone())) }).wrapping_add(len)
            <= this.with(|__s| __s.length))
        {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"write_bits.cc"),
                    20,
                    Ptr::<i8>::from_string_literal(b"AppendBytes"),
                )
            });
            'loop_: while true {}
        };
        {
            let mut __tmp_0 = {
                (this
                    .with(|__s| __s.data.clone())
                    .offset((this.with(|__s| __s.pos) >> 3) as isize))
                .to_any()
            };
            (__tmp_0).memcpy(&((src).to_any()), (len));
            ((__tmp_0).clone())
        };
        field!(this, pos)
            .write({ (this.with(|__s| __s.pos)).wrapping_add((8_usize).wrapping_mul(len)) });
    }
}
impl Destructible for brunsli_Storage {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(({ brunsli_Storage::GetBytesUsed(LvalueRef::bind(this.clone())) })
            <= this.with(|__s| __s.length))
        {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"write_bits.cc"),
                    26,
                    Ptr::<i8>::from_string_literal(b"~Storage"),
                )
            });
            'loop_: while true {}
        };
    }
}
pub fn ReadFileInternal_254(mut file: Ptr<CFile>, mut content: Ptr<Vec<i8>>) -> bool {
    if (match file.with_mut(|__v: &mut CFile| __v.seek((0_i64), (::libc::SEEK_END))) {
        -1 => -1,
        _ => 0,
    } != 0)
    {
        fprintf!(libcc2rs::c_stderr(), b"Failed to seek end of input file.\n");
        return false;
    }
    let mut input_size: i32 = (((file).with(|__f| __f.tell())) as i32);
    if (input_size == 0) {
        fprintf!(libcc2rs::c_stderr(), b"Input file is empty.\n");
        return false;
    }
    if (match file.with_mut(|__v: &mut CFile| __v.seek((0_i64), (::libc::SEEK_SET))) {
        -1 => -1,
        _ => 0,
    } != 0)
    {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Failed to rewind input file to the beginning.\n"
        );
        return false;
    }
    content.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).resize((input_size as usize) as usize, 0);
        (*__b0).push(0)
    });
    let mut read_pos: usize = 0_usize;
    'loop_: while ({ read_pos } < { ((*content.upgrade().deref()).len() - 1) }) {
        let mut bytes_read: usize = libcc2rs::c_fread(
            ({
                ({
                    if (read_pos) >= (*content.upgrade().deref()).len() - 1 {
                        panic!("out of bounds access")
                    }
                    content.decay().offset((read_pos) as isize)
                })
                .to_any()
            }),
            (1_usize),
            ({
                ((((*content.upgrade().deref()).len() - 1) as u64).wrapping_sub((read_pos as u64))
                    as usize)
            }),
            ((file).clone()),
        );
        if (bytes_read == 0_usize) {
            fprintf!(libcc2rs::c_stderr(), b"Failed to read input file\n");
            return false;
        }
        read_pos = { (read_pos).wrapping_add(bytes_read) };
    }
    return true;
}
pub fn ReadFile_255(file_name: LvalueRef<Const<Vec<i8>>>, mut content: Ptr<Vec<i8>>) -> bool {
    let file_name = file_name.as_pointer();
    let mut file: Ptr<CFile> = match CFile::open(
        &(file_name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    if (file).is_null() {
        fprintf!(libcc2rs::c_stderr(), b"Failed to open input file.\n");
        return false;
    }
    let mut ok: bool = ({ ReadFileInternal_254((file).clone(), (content).clone()) });
    if ({
        let __r = (file).with(|__f| __f.close());
        (file).delete();
        __r
    } != 0)
    {
        if ok {
            fprintf!(libcc2rs::c_stderr(), b"Failed to close input file.\n");
        }
        return false;
    }
    return ok;
}
pub fn WriteFileInternal_256(mut file: Ptr<CFile>, content: LvalueRef<Const<Vec<i8>>>) -> bool {
    let content = content.as_pointer();
    let mut write_pos: usize = 0_usize;
    'loop_: while ({ write_pos } < { ((*content.upgrade().deref()).len() - 1) }) {
        let mut bytes_written: usize = libcc2rs::c_fwrite(
            ((content.decay().offset(write_pos)).to_any()),
            (1_usize),
            ({
                ((((*content.upgrade().deref()).len() - 1) as u64).wrapping_sub((write_pos as u64))
                    as usize)
            }),
            ((file).clone()),
        );
        if (bytes_written == 0_usize) {
            fprintf!(libcc2rs::c_stderr(), b"Failed to write output.\n");
            return false;
        }
        write_pos = { (write_pos).wrapping_add(bytes_written) };
    }
    return true;
}
pub fn WriteFile_257(
    file_name: LvalueRef<Const<Vec<i8>>>,
    content: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let file_name = file_name.as_pointer();
    let content = content.as_pointer();
    let mut file: Ptr<CFile> = match CFile::open(
        &(file_name.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"wb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    if (file).is_null() {
        fprintf!(libcc2rs::c_stderr(), b"Failed to open file for writing.\n");
        return false;
    }
    let mut ok: bool =
        ({ WriteFileInternal_256((file).clone(), LvalueRef::bind((content).clone())) });
    if ({
        let __r = (file).with(|__f| __f.close());
        (file).delete();
        __r
    } != 0)
    {
        if ok {
            fprintf!(libcc2rs::c_stderr(), b"Failed to close output file.\n");
        }
        return false;
    }
    return ok;
}
pub fn ProcessFile_258(
    file_name: LvalueRef<Const<Vec<i8>>>,
    outfile_name: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let file_name = file_name.as_pointer();
    let outfile_name = outfile_name.as_pointer();
    let input: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_input = DestroyGuard::new(&input);
    let mut ok: bool =
        ({ ReadFile_255(LvalueRef::bind((file_name).clone()), (input.as_pointer())) });
    if !(ok) {
        return false;
    }
    let output: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_output = DestroyGuard::new(&output);
    {
        object!(jpg, brunsli_JPEGData::constructor_1());
        let mut input_data: Ptr<u8> = (input.decay()).reinterpret_cast::<u8>();
        ok = ({
            ReadJpeg_196(
                (input_data).clone(),
                { ((*input.borrow()).len() - 1) },
                brunsli_JpegReadMode_JPEG_READ_ALL,
                (jpg.as_pointer()),
            )
        });
        input.with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
        (*input.borrow_mut()).shrink_to_fit();
        if !(ok) {
            fprintf!(libcc2rs::c_stderr(), b"Failed to parse JPEG input.\n");
            return false;
        }
        let output_size: Value<usize> = Rc::new(RefCell::new(
            ({ GetMaximumBrunsliEncodedSize_145(LvalueRef::bind(jpg.as_pointer())) }),
        ));
        output.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize(({ (*output_size.borrow()) }) as usize, 0);
            (*__b0).push(0)
        });
        let mut output_data: Ptr<u8> = (output.decay().offset(0_usize)).reinterpret_cast::<u8>();
        ok = ({
            BrunsliEncodeJpeg_191(
                LvalueRef::bind(jpg.as_pointer()),
                (output_data).clone(),
                (output_size.as_pointer()),
            )
        });
        if !(ok) {
            fprintf!(
                libcc2rs::c_stderr(),
                b"Failed to transform JPEG to Brunsli\n"
            );
            return false;
        }
        output.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize(({ (*output_size.borrow()) }) as usize, 0);
            (*__b0).push(0)
        });
    }
    ok = ({
        WriteFile_257(
            LvalueRef::bind((outfile_name).clone()),
            LvalueRef::bind(output.as_pointer()),
        )
    });
    return ok;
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
    if (argc != 2) && (argc != 3) {
        fprintf!(
            libcc2rs::c_stderr(),
            b"Usage: cbrunsli FILE [OUTPUT_FILE, default=FILE.brn]\n"
        );
        return 1;
    }
    let file_name: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (elem!(argv, 1).read()).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_file_name = DestroyGuard::new(&file_name);
    if (*file_name.borrow()).len() <= 1 {
        fprintf!(libcc2rs::c_stderr(), b"Empty input file name.\n");
        return 1;
    }
    let outfile_name: Value<Vec<i8>> = Rc::new(RefCell::new(if (argc == 2) {
        {
            let mut r = ({ (*file_name.borrow()).clone() });
            r.pop();
            (Ptr::<i8>::from_string_literal(b".brn")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        }
    } else {
        {
            let mut __bytes = (elem!(argv, 2).read()).to_c_bytes();
            __bytes.push(0);
            __bytes
        }
    }));
    let _dtor_outfile_name = DestroyGuard::new(&outfile_name);
    let mut ok: bool = ({
        ProcessFile_258(
            LvalueRef::bind(file_name.as_pointer()),
            LvalueRef::bind(outfile_name.as_pointer()),
        )
    });
    return if ok { 0 } else { 1 };
}
pub fn __cpp2rust_init_globals() {
    let _ = BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|_| ());
    let _ = BRUNSLI_ANS_TAB_SIZE_1.with(|_| ());
    let _ = kFallbackVersion_2.with(|_| ());
    let _ = kDCTBlockSize_3.with(|_| ());
    let _ = kMaxComponents_4.with(|_| ());
    let _ = kMaxQuantTables_5.with(|_| ());
    let _ = kMaxHuffmanTables_6.with(|_| ());
    let _ = kJpegHuffmanMaxBitLength_7.with(|_| ());
    let _ = kJpegHuffmanAlphabetSize_8.with(|_| ());
    let _ = kJpegDCAlphabetSize_9.with(|_| ());
    let _ = kMaxDHTMarkers_10.with(|_| ());
    let _ = kMaxDimPixels_11.with(|_| ());
    let _ = kDefaultQuantMatrix_12.with(|_| ());
    let _ = kJPEGNaturalOrder_13.with(|_| ());
    let _ = kJPEGZigZagOrder_14.with(|_| ());
    let _ = kBrunsliMaxNumBlocks_18.with(|_| ());
    let _ = kBrunsliMaxDCAbsVal_19.with(|_| ());
    let _ = kMaxContextMapAlphabetSize_20.with(|_| ());
    let _ = kHuffmanTableBits_21.with(|_| ());
    let _ = kMaxHuffmanBits_22.with(|_| ());
    let _ = kBrunsliShortMarkerLimit_23.with(|_| ());
    let _ = kBrunsliMultibyteMarkerLimit_24.with(|_| ());
    let _ = kBrunsliWiringTypeVarint_25.with(|_| ());
    let _ = kBrunsliWiringTypeLengthDelimited_26.with(|_| ());
    let _ = kBrunsliMaxSampling_27.with(|_| ());
    let _ = kBrunsliSignatureTag_30.with(|_| ());
    let _ = kBrunsliHeaderTag_31.with(|_| ());
    let _ = kBrunsliMetaDataTag_32.with(|_| ());
    let _ = kBrunsliJPEGInternalsTag_33.with(|_| ());
    let _ = kBrunsliQuantDataTag_34.with(|_| ());
    let _ = kBrunsliHistogramDataTag_35.with(|_| ());
    let _ = kBrunsliDCDataTag_36.with(|_| ());
    let _ = kBrunsliACDataTag_37.with(|_| ());
    let _ = kBrunsliOriginalJpgTag_38.with(|_| ());
    let _ = kBrunsliHeaderWidthTag_39.with(|_| ());
    let _ = kBrunsliHeaderHeightTag_40.with(|_| ());
    let _ = kBrunsliHeaderVersionCompTag_41.with(|_| ());
    let _ = kBrunsliHeaderSubsamplingTag_42.with(|_| ());
    let _ = kBrunsliSignatureSize_43.with(|_| ());
    let _ = kMaxApp0Densities_45.with(|_| ());
    let _ = kApp0Densities_46.with(|_| ());
    let _ = kNumStockQuantTables_47.with(|_| ());
    let _ = kStockQuantizationTables_48.with(|_| ());
    let _ = kComponentIds123_49.with(|_| ());
    let _ = kComponentIdsGray_50.with(|_| ());
    let _ = kComponentIdsRGB_51.with(|_| ());
    let _ = kComponentIdsCustom_52.with(|_| ());
    let _ = kNumStockDCHuffmanCodes_53.with(|_| ());
    let _ = kStockDCHuffmanCodeCounts_54.with(|_| ());
    let _ = kStockDCHuffmanCodeValues_55.with(|_| ());
    let _ = kNumStockACHuffmanCodes_56.with(|_| ());
    let _ = kStockACHuffmanCodeCounts_57.with(|_| ());
    let _ = kStockACHuffmanCodeTotalCount_58.with(|_| ());
    let _ = kStockACHuffmanCodeValues_59.with(|_| ());
    let _ = kDefaultDCValues_60.with(|_| ());
    let _ = kDefaultACValues_61.with(|_| ());
    let _ = kBrunsliSignature_44.with(|_| ());
    let _ = AppData_0xe0_62.with(|_| ());
    let _ = AppData_0xec_64.with(|_| ());
    let _ = AppData_0xee_65.with(|_| ());
    let _ = AppData_0xe2_63.with(|_| ());
    let _ = kNormalizeThreshold_76.with(|_| ());
    let _ = kDivLut17_77.with(|_| ());
    let _ = kInitProb_80.with(|_| ());
    let _ = kInitProbCount_81.with(|_| ());
    let _ = kMaxAverageContext_82.with(|_| ());
    let _ = kNumAvrgContexts_83.with(|_| ());
    let _ = kNumNonZeroBits_84.with(|_| ());
    let _ = kNumNonZeroTreeSize_85.with(|_| ());
    let _ = kNumNonZeroQuant_86.with(|_| ());
    let _ = kNumNonZeroContextMax_87.with(|_| ());
    let _ = kNumNonZeroContextCount_88.with(|_| ());
    let _ = kNonzeroBuckets_89.with(|_| ());
    let _ = kNumNonzeroBuckets_90.with(|_| ());
    let _ = kNumSchemes_91.with(|_| ());
    let _ = kFreqContext_92.with(|_| ());
    let _ = kNumNonzeroContext_93.with(|_| ());
    let _ = kNumNonzeroContextSkip_94.with(|_| ());
    let _ = kContextAlgorithm_95.with(|_| ());
    let _ = kACPredictPrecisionBits_99.with(|_| ());
    let _ = kACPredictPrecision_100.with(|_| ());
    let _ = kNumIsEmptyBlockContexts_105.with(|_| ());
    let _ = kSqrt2_107.with(|_| ());
    let _ = kSqrt2FixedPoint_108.with(|_| ());
    let _ = kInitProb_110.with(|_| ());
    let _ = kInitProbNonzero_111.with(|_| ());
    let _ = kQFactorBits_116.with(|_| ());
    let _ = kQFactorLimit_117.with(|_| ());
    let _ = kMaxNumSymbolsForSmallCode_121.with(|_| ());
    let _ = kLog2Table_126.with(|_| ());
    let _ = kMaxNumberOfHistograms_139.with(|_| ());
    let _ = kSlackForOneBlock_140.with(|_| ());
    let _ = kNumDirectCodes_141.with(|_| ());
    let _ = kBrotliQuality_142.with(|_| ());
    let _ = kBrotliWindowBits_143.with(|_| ());
    let _ = kMaxBypassHeaderSize_192.with(|_| ());
    let _ = kHistogramLengthBitLengths_204.with(|_| ());
    let _ = kHistogramLengthSymbols_205.with(|_| ());
    let _ = kLogCountBitLengths_206.with(|_| ());
    let _ = kLogCountSymbols_207.with(|_| ());
    let _ = kCodeLengthCodes_211.with(|_| ());
    let _ = kJpegHuffmanRootTableBits_230.with(|_| ());
    let _ = kJpegHuffmanLutSize_231.with(|_| ());
}

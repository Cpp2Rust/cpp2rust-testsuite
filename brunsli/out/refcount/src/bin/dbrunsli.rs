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
thread_local!(
    pub static kBitMask_120: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        0, 1, 3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191, 16383, 32767, 65535,
    ])));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct brunsli_WordSource {
    #[offset(0)]
    #[byte_size(8)]
    pub data_: Ptr<u8>,
    #[offset(8)]
    pub len_: usize,
    #[offset(16)]
    pub pos_: usize,
    #[offset(24)]
    pub error_: bool,
    #[offset(25)]
    pub optimistic_: bool,
}
impl brunsli_WordSource {
    pub fn constructor_1(this: Ptr<Self>, mut data: Ptr<u8>, mut len: usize, mut optimistic: bool) {
        field!(this, data_).write((data).clone());
        field!(this, len_).write((len & (!1 as usize)));
        field!(this, pos_).write(0_usize);
        field!(this, error_).write(false);
        field!(this, optimistic_).write(optimistic);
    }
    pub fn GetNextWord(this: LvalueRef<Self>) -> u16 {
        let this = this.as_pointer();
        let mut val: u16 = 0_u16;
        if (this.with(|__s| __s.pos_) < this.with(|__s| __s.len_)) {
            val = ({
                BrunsliUnalignedRead16_66(
                    (this
                        .with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.pos_)) as isize))
                    .to_any(),
                )
            });
        } else {
            field!(this, error_).write(true);
        }
        field!(this, pos_).write({ (this.with(|__s| __s.pos_)).wrapping_add(2_usize) });
        return val;
    }
    pub fn CanRead(this: LvalueRef<Self>, mut n: usize) -> bool {
        let this = this.as_pointer();
        if this.with(|__s| __s.optimistic_) {
            return true;
        }
        let mut delta: usize = (2_usize).wrapping_mul(n);
        let mut projected_end: usize = (this.with(|__s| __s.pos_)).wrapping_add(delta);
        if (projected_end < this.with(|__s| __s.pos_)) {
            return false;
        }
        return (projected_end <= this.with(|__s| __s.len_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct brunsli_BitSource {
    #[offset(0)]
    pub val_: u32,
    #[offset(4)]
    pub bit_pos_: i32,
}
impl brunsli_BitSource {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn Init(this: LvalueRef<Self>, mut in_: Ptr<brunsli_WordSource>) {
        let this = this.as_pointer();
        let __rhs = (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32);
        field!(this, val_).write(__rhs);
        field!(this, bit_pos_).write(0);
    }
    pub fn ReadBits(
        this: LvalueRef<Self>,
        mut nbits: i32,
        mut in_: Ptr<brunsli_WordSource>,
    ) -> u32 {
        let this = this.as_pointer();
        if ((this.with(|__s| __s.bit_pos_) + nbits) > 16) {
            let mut new_bits: u32 =
                (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32);
            {
                field!(this, val_).with_mut(|__v| *__v = *__v | (new_bits << 16))
            };
        }
        let mut result: u32 = ((this.with(|__s| __s.val_) >> this.with(|__s| __s.bit_pos_))
            & (({
                let __idx0 = (nbits) as usize;
                kBitMask_120.with(|rc| rc.borrow()[__idx0])
            }) as u32));
        {
            field!(this, bit_pos_).with_mut(|__v| *__v = *__v + nbits)
        };
        if (this.with(|__s| __s.bit_pos_) > 16) {
            {
                field!(this, bit_pos_).with_mut(|__v| *__v = *__v - 16)
            };
            {
                field!(this, val_).with_mut(|__v| *__v = *__v >> 16)
            };
        }
        return result;
    }
    pub fn Finish(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        let mut n_bits: usize = ((16 - this.with(|__s| __s.bit_pos_)) as usize);
        if (n_bits > 0_usize) {
            let mut padding_bits: i32 = (((this.with(|__s| __s.val_)
                >> this.with(|__s| __s.bit_pos_))
                & (({
                    let __idx0 = (n_bits) as usize;
                    kBitMask_120.with(|rc| rc.borrow()[__idx0])
                }) as u32)) as i32);
            if (padding_bits != 0) {
                return false;
            }
        }
        return true;
    }
}
impl Default for brunsli_BitSource {
    fn default() -> Self {
        {
            brunsli_BitSource {
                val_: 0_u32,
                bit_pos_: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct brunsli_ANSSymbolInfo {
    #[offset(0)]
    pub offset_: u16,
    #[offset(2)]
    pub freq_: u16,
    #[offset(4)]
    pub symbol_: u8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(6144)]
pub struct brunsli_ANSDecodingData {
    #[offset(0)]
    #[byte_size(6144)]
    #[array_len(1024)]
    pub map_: Box<[brunsli_ANSSymbolInfo]>,
}
impl brunsli_ANSDecodingData {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_ANSDecodingData {
    fn default() -> Self {
        {
            brunsli_ANSDecodingData {
                map_: (0..1024)
                    .map(|_| <brunsli_ANSSymbolInfo>::default())
                    .collect::<Box<[brunsli_ANSSymbolInfo]>>(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct brunsli_ANSDecoder {
    #[offset(0)]
    state_: u32,
}
impl brunsli_ANSDecoder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn Init(this: LvalueRef<Self>, mut in_: Ptr<brunsli_WordSource>) {
        let this = this.as_pointer();
        let __rhs = (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32);
        field!(this, state_).write(__rhs);
        let __rhs = ({ (this.with(|__s| __s.state_) << 16_u32) } | {
            (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32)
        });
        field!(this, state_).write(__rhs);
    }
    pub fn ReadSymbol(
        this: LvalueRef<Self>,
        code: LvalueRef<Const<brunsli_ANSDecodingData>>,
        mut in_: Ptr<brunsli_WordSource>,
    ) -> i32 {
        let this = this.as_pointer();
        let code = code.as_pointer();
        let mut res: u32 = (this.with(|__s| __s.state_)
            & ((BRUNSLI_ANS_TAB_SIZE_1.with(|rc| *rc.borrow()) - 1) as u32));
        let s: Ptr<brunsli_ANSSymbolInfo> = array_field_ptr!(code, map_).offset((res) as isize);
        field!(this, state_).write(
            ((s.with(|__s| __s.freq_) as u32).wrapping_mul(
                (this.with(|__s| __s.state_) >> BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow())),
            ))
            .wrapping_add((s.with(|__s| __s.offset_) as u32)),
        );
        if (this.with(|__s| __s.state_) < (1_u32 << 16_u32)) {
            let __rhs = ({ (this.with(|__s| __s.state_) << 16_u32) } | {
                (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32)
            });
            field!(this, state_).write(__rhs);
        }
        return (s.with(|__s| __s.symbol_) as i32);
    }
    pub fn CheckCRC(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.state_) == (19_u32 << 16_u32));
    }
}
impl Default for brunsli_ANSDecoder {
    fn default() -> Self {
        { brunsli_ANSDecoder { state_: 0_u32 } }
    }
}
impl brunsli_ANSDecodingData {
    pub fn Init(this: LvalueRef<Self>, counts: LvalueRef<Const<CxxVector<u32>>>) -> bool {
        let this = this.as_pointer();
        let counts = counts.as_pointer();
        let mut pos: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < { CxxVector::size(((counts).clone()).bind_lvalue_const()) }) {
                'for_body: {
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while ({ j } < {
                            ((CxxVector::element_const(((counts).clone()).bind_lvalue_const(), (i))
                                .read()) as usize)
                        }) {
                            'for_body: {
                                field!(array_elem!(this, map_, pos), symbol_).write((i as u8));
                                field!(array_elem!(this, map_, pos), freq_).write(
                                    ((CxxVector::element_const(
                                        ((counts).clone()).bind_lvalue_const(),
                                        (i),
                                    )
                                    .read()) as u16),
                                );
                                field!(array_elem!(this, map_, pos), offset_).write((j as u16));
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
        return (pos == (BRUNSLI_ANS_TAB_SIZE_1.with(|rc| *rc.borrow()) as usize));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct brunsli_BrunsliBitReader {
    #[offset(0)]
    #[byte_size(8)]
    pub next_: Ptr<u8>,
    #[offset(8)]
    #[byte_size(8)]
    pub end_: Ptr<u8>,
    #[offset(16)]
    pub num_bits_: u32,
    #[offset(20)]
    pub bits_: u32,
    #[offset(24)]
    pub num_debt_bytes_: u32,
    #[offset(28)]
    pub is_healthy_: bool,
    #[offset(29)]
    pub is_optimistic_: bool,
}
pub fn BrunsliBitReaderBitMask_121(mut n: u32) -> u32 {
    return !((4294967295_u32) << n);
}
pub fn BrunsliBitReaderOweByte_122(mut br: Ptr<brunsli_BrunsliBitReader>) {
    field!(br, num_bits_).write({ (br.with(|__s| __s.num_bits_)).wrapping_add(8_u32) });
    field!(br, num_debt_bytes_).with_mut(|__v| __v.postfix_inc());
}
pub fn BrunsliBitReaderMaybeFetchByte_123(mut br: Ptr<brunsli_BrunsliBitReader>, mut n_bits: u32) {
    if ({ br.with(|__s| __s.num_bits_) } < { n_bits }) {
        if ((({ br.with(|__s| __s.next_.clone()) } >= { br.with(|__s| __s.end_.clone()) }) as i64)
            != 0)
        {
            ({ BrunsliBitReaderOweByte_122((br).clone()) });
        } else {
            {
                let __rhs = ({ ((br.with(|__s| __s.next_.clone()).read()) as u32) } << {
                    br.with(|__s| __s.num_bits_)
                });
                field!(br, bits_).with_mut(|__v| *__v = *__v | __rhs)
            };
            field!(br, num_bits_).write({ (br.with(|__s| __s.num_bits_)).wrapping_add(8_u32) });
            field!(br, next_).with_mut(|__v| __v.postfix_inc());
        }
    }
}
pub fn BrunsliBitReaderGet_124(mut br: Ptr<brunsli_BrunsliBitReader>, mut n_bits: u32) -> u32 {
    if !(n_bits <= 24_u32) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"bit_reader.cc"),
                110,
                Ptr::<i8>::from_string_literal(b"BrunsliBitReaderGet"),
            )
        });
        'loop_: while true {}
    };
    ({ BrunsliBitReaderMaybeFetchByte_123((br).clone(), n_bits) });
    if (n_bits > 8_u32) {
        ({ BrunsliBitReaderMaybeFetchByte_123((br).clone(), n_bits) });
        if (n_bits > 16_u32) {
            ({ BrunsliBitReaderMaybeFetchByte_123((br).clone(), n_bits) });
        }
    }
    return ({ br.with(|__s| __s.bits_) } & { ({ BrunsliBitReaderBitMask_121(n_bits) }) });
}
pub fn BrunsliBitReaderDrop_125(mut br: Ptr<brunsli_BrunsliBitReader>, mut n_bits: u32) {
    if !({ n_bits } <= { br.with(|__s| __s.num_bits_) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"bit_reader.cc"),
                121,
                Ptr::<i8>::from_string_literal(b"BrunsliBitReaderDrop"),
            )
        });
        'loop_: while true {}
    };
    {
        field!(br, bits_).with_mut(|__v| *__v = *__v >> n_bits)
    };
    field!(br, num_bits_).write({ (br.with(|__s| __s.num_bits_)).wrapping_sub(n_bits) });
}
pub fn BrunsliBitReaderRead_126(mut br: Ptr<brunsli_BrunsliBitReader>, mut n_bits: u32) -> u32 {
    let mut result: u32 = ({ BrunsliBitReaderGet_124((br).clone(), n_bits) });
    ({ BrunsliBitReaderDrop_125((br).clone(), n_bits) });
    return result;
}
pub fn BrunsliBitReaderInit_127(mut br: Ptr<brunsli_BrunsliBitReader>) {
    field!(br, num_bits_).write(0_u32);
    field!(br, bits_).write(0_u32);
    field!(br, num_debt_bytes_).write(0_u32);
    field!(br, is_healthy_).write(true);
    field!(br, is_optimistic_).write(false);
}
pub fn BrunsliBitReaderResume_128(
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut buffer: Ptr<u8>,
    mut length: usize,
) {
    field!(br, next_).write((buffer).clone());
    field!(br, end_).write(buffer.offset((length) as isize));
    field!(br, is_optimistic_).write(false);
}
pub fn BrunsliBitReaderUnload_129(mut br: Ptr<brunsli_BrunsliBitReader>) {
    'loop_: while (br.with(|__s| __s.num_debt_bytes_) > 0_u32)
        && (br.with(|__s| __s.num_bits_) >= 8_u32)
    {
        field!(br, num_debt_bytes_).with_mut(|__v| __v.postfix_dec());
        field!(br, num_bits_).write({ (br.with(|__s| __s.num_bits_)).wrapping_sub(8_u32) });
    }
    'loop_: while (br.with(|__s| __s.num_bits_) >= 8_u32) {
        field!(br, next_).with_mut(|__v| __v.postfix_dec());
        field!(br, num_bits_).write({ (br.with(|__s| __s.num_bits_)).wrapping_sub(8_u32) });
    }
    let __rhs = ({ BrunsliBitReaderBitMask_121(br.with(|__s| __s.num_bits_)) });
    {
        field!(br, bits_).with_mut(|__v| *__v = *__v & __rhs)
    };
}
pub fn BrunsliBitReaderSuspend_130(mut br: Ptr<brunsli_BrunsliBitReader>) -> usize {
    ({ BrunsliBitReaderUnload_129((br).clone()) });
    let mut unused_bytes: usize =
        (((br.with(|__s| __s.end_.clone()) - br.with(|__s| __s.next_.clone())) as i64) as usize);
    field!(br, next_).write(Ptr::<u8>::null());
    field!(br, end_).write(Ptr::<u8>::null());
    return unused_bytes;
}
pub fn BrunsliBitReaderFinish_131(mut br: Ptr<brunsli_BrunsliBitReader>) {
    let mut n_bits: u32 = br.with(|__s| __s.num_bits_);
    if (n_bits >= 8_u32) {
        field!(br, is_healthy_).write(false);
        return;
    }
    if (n_bits > 0_u32) {
        let mut padding_bits: u32 = ({ BrunsliBitReaderRead_126((br).clone(), n_bits) });
        if (padding_bits != 0_u32) {
            field!(br, is_healthy_).write(false);
        }
    }
}
pub fn BrunsliBitReaderIsHealthy_132(mut br: Ptr<brunsli_BrunsliBitReader>) -> bool {
    ({ BrunsliBitReaderUnload_129((br).clone()) });
    return (br.with(|__s| __s.num_debt_bytes_) == 0_u32) && (br.with(|__s| __s.is_healthy_));
}
pub fn BrunsliBitReaderSetOptimistic_133(mut br: Ptr<brunsli_BrunsliBitReader>) {
    field!(br, is_optimistic_).write(true);
}
pub fn BrunsliBitReaderCanRead_134(
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut n_bits: usize,
) -> bool {
    if br.with(|__s| __s.is_optimistic_) {
        return true;
    }
    if (br.with(|__s| __s.num_debt_bytes_) != 0_u32) {
        return false;
    }
    if ({ (br.with(|__s| __s.num_bits_) as usize) } >= { n_bits }) {
        return true;
    }
    let mut num_extra_bytes: usize =
        ((((n_bits).wrapping_sub((br.with(|__s| __s.num_bits_) as usize))).wrapping_add(7_usize))
            >> 3);
    return ({
        br.with(|__s| __s.next_.clone())
            .offset((num_extra_bytes) as isize)
    } <= { br.with(|__s| __s.end_.clone()) });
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
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct brunsli_BrunsliDecoder {
    #[offset(0)]
    #[byte_size(8)]
    jpg_: Option<Value<brunsli_JPEGData>>,
    #[offset(8)]
    #[byte_size(8)]
    state_: Option<Value<brunsli_internal_dec_State>>,
}
impl brunsli_BrunsliDecoder {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, jpg_).write(None);
        field!(this, state_).write(None);
        (field_ptr!(this, jpg_)).write(
            ({
                let __p = Ptr::alloc(<brunsli_JPEGData>::zero_init());
                brunsli_JPEGData::constructor_1(__p.clone());
                __p
            })
            .to_owned_opt(),
        );
        (field_ptr!(this, state_)).write(
            ({
                let __p = Ptr::alloc(<brunsli_internal_dec_State>::zero_init());
                brunsli_internal_dec_State::constructor_1(__p.clone());
                __p
            })
            .to_owned_opt(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct brunsli_BinaryArithmeticDecoder {
    #[offset(0)]
    low_: u32,
    #[offset(4)]
    high_: u32,
    #[offset(8)]
    value_: u32,
}
impl brunsli_BinaryArithmeticDecoder {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn Init(this: LvalueRef<Self>, mut in_: Ptr<brunsli_WordSource>) {
        let this = this.as_pointer();
        field!(this, low_).write(0_u32);
        field!(this, high_).write(!0_u32);
        let __rhs = (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32);
        field!(this, value_).write(__rhs);
        let __rhs = ({ (this.with(|__s| __s.value_) << 16_u32) } | {
            (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32)
        });
        field!(this, value_).write(__rhs);
    }
    pub fn ReadBit(this: LvalueRef<Self>, mut prob: i32, mut in_: Ptr<brunsli_WordSource>) -> i32 {
        let this = this.as_pointer();
        let mut diff: u32 = (this.with(|__s| __s.high_)).wrapping_sub(this.with(|__s| __s.low_));
        let mut split: u32 = (((this.with(|__s| __s.low_) as u64)
            .wrapping_add((((diff as u64).wrapping_mul((prob as u64))) >> 8_u32)))
            as u32);
        let mut bit: i32 = 0_i32;
        if (this.with(|__s| __s.value_) > split) {
            field!(this, low_).write((split).wrapping_add(1_u32));
            bit = 1;
        } else {
            field!(this, high_).write(split);
            bit = 0;
        }
        if (((this.with(|__s| __s.low_) ^ this.with(|__s| __s.high_)) >> 16_u32) == 0_u32) {
            let __rhs = ({ (this.with(|__s| __s.value_) << 16_u32) } | {
                (({ brunsli_WordSource::GetNextWord(LvalueRef::bind((in_).clone())) }) as u32)
            });
            field!(this, value_).write(__rhs);
            {
                field!(this, low_).with_mut(|__v| *__v = *__v << 16_u32)
            };
            {
                field!(this, high_).with_mut(|__v| *__v = *__v << 16_u32)
            };
            {
                field!(this, high_).with_mut(|__v| *__v = *__v | 65535_u32)
            };
        }
        return bit;
    }
}
impl Default for brunsli_BinaryArithmeticDecoder {
    fn default() -> Self {
        {
            brunsli_BinaryArithmeticDecoder {
                low_: 0_u32,
                high_: 0_u32,
                value_: 0_u32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct brunsli_HuffmanCode {
    #[offset(0)]
    pub bits: u8,
    #[offset(2)]
    pub value: u16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct brunsli_JPEGOutput {
    #[offset(0)]
    #[byte_size(8)]
    cb: FnPtr<fn(AnyPtr, Ptr<u8>, usize) -> usize>,
    #[offset(8)]
    #[byte_size(8)]
    data: AnyPtr,
}
impl brunsli_JPEGOutput {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut cb: FnPtr<fn(AnyPtr, Ptr<u8>, usize) -> usize>,
        mut data: AnyPtr,
    ) {
        field!(this, cb).write((cb).clone());
        field!(this, data).write((data).clone());
    }
    pub fn Write(this: LvalueRef<Const<Self>>, mut buf: Ptr<u8>, mut len: usize) -> bool {
        let this = this.as_pointer();
        if (len == 0_usize) {
            return true;
        }
        let mut bytes_written: usize = ({
            this.with(|__s| __s.cb.clone()).call(
                this.with(|__s| __s.data.clone()),
                (buf).clone(),
                len,
            )
        });
        return (bytes_written == len);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(312)]
pub struct brunsli_internal_dec_ComponentMeta {
    #[offset(0)]
    pub context_offset: usize,
    #[offset(8)]
    pub h_samp: i32,
    #[offset(12)]
    pub v_samp: i32,
    #[offset(16)]
    pub context_bits: usize,
    #[offset(24)]
    pub ac_stride: i32,
    #[offset(28)]
    pub b_stride: i32,
    #[offset(32)]
    pub width_in_blocks: i32,
    #[offset(36)]
    pub height_in_blocks: i32,
    #[offset(40)]
    #[byte_size(8)]
    pub ac_coeffs: Ptr<i16>,
    #[offset(48)]
    #[byte_size(8)]
    pub block_state: Ptr<u8>,
    #[offset(56)]
    #[byte_size(256)]
    #[array_len(64)]
    pub quant: Box<[i32]>,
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
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
pub struct brunsli_internal_dec_State {
    #[offset(0)]
    #[byte_size(4)]
    pub stage: brunsli_internal_dec_Stage,
    #[offset(4)]
    pub tags_met: u32,
    #[offset(8)]
    pub skip_tags: u32,
    #[offset(16)]
    #[byte_size(8)]
    pub data: Ptr<u8>,
    #[offset(24)]
    pub len: usize,
    #[offset(32)]
    pub pos: usize,
    #[offset(40)]
    #[byte_size(8)]
    pub context_map: Ptr<u8>,
    #[offset(48)]
    #[byte_size(8)]
    pub entropy_codes: Ptr<brunsli_ANSDecodingData>,
    #[offset(56)]
    pub use_legacy_context_model: bool,
    #[offset(57)]
    pub is_storage_allocated: bool,
    #[offset(64)]
    #[byte_size(24)]
    pub meta: CxxVector<brunsli_internal_dec_ComponentMeta>,
    #[offset(88)]
    #[byte_size(8)]
    pub internal: Option<Value<brunsli_internal_dec_InternalState>>,
}
impl brunsli_internal_dec_State {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct brunsli_Arena_brunsli_HuffmanCode_ {
    #[offset(0)]
    pub capacity: usize,
    #[offset(8)]
    #[byte_size(8)]
    pub storage: Option<Value<Box<[brunsli_HuffmanCode]>>>,
}
impl brunsli_Arena_brunsli_HuffmanCode_ {
    pub fn reserve(this: LvalueRef<Self>, mut limit: usize) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.capacity) < limit) {
            field!(this, capacity).write(limit);
            (field_ptr!(this, storage)).write(
                (Ptr::alloc_array(
                    (0..this.with(|__s| __s.capacity))
                        .map(|_| <brunsli_HuffmanCode>::default())
                        .collect::<Box<[brunsli_HuffmanCode]>>(),
                ))
                .to_owned_opt(),
            );
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, capacity).write(0_usize);
        (field_ptr!(this, storage)).write(None);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_Arena_brunsli_HuffmanCode_>) {
        let _a0 = _a0.as_pointer();
        field!(this, capacity).write({ (*_a0.upgrade().deref()).capacity });
        field!(this, storage).write(
            field!(_a0, storage)
                .with_mut(|__v: &mut Option<Value<Box<[brunsli_HuffmanCode]>>>| __v.take()),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, capacity).write(0_usize);
        field!(this, storage).write(None);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct brunsli_HuffmanDecodingData {
    #[offset(0)]
    #[byte_size(24)]
    pub table_: CxxVector<brunsli_HuffmanCode>,
}
impl brunsli_HuffmanDecodingData {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_HuffmanDecodingData>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(
            (field_ptr!(this, table_)),
            ((field_ptr!(_a0, table_)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Constructor::construct((field_ptr!(this, table_)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct brunsli_internal_dec_OutputChunk {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<u8>,
    #[offset(8)]
    pub len: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub buffer: Option<Value<CxxVector<u8>>>,
}
impl brunsli_internal_dec_OutputChunk {
    pub fn constructor_2(this: Ptr<Self>, mut data: Ptr<u8>, mut size: usize) {
        field!(this, next).write((data).clone());
        field!(this, len).write(size);
        field!(this, buffer).write(None);
    }
    pub fn constructor_3(this: Ptr<Self>, mut size: usize) {
        field!(this, next).write(Ptr::<u8>::null());
        field!(this, len).write(0_usize);
        field!(this, buffer).write(None);
        (field_ptr!(this, buffer)).write(
            ({
                let __p = Ptr::alloc(<CxxVector<u8>>::zero_init());
                Constructor::construct((__p.clone()), ((size),));
                __p
            })
            .to_owned_opt(),
        );
        let __rhs =
            CxxVector::data(((this.with(|__s| __s.buffer.clone())).as_pointer()).bind_lvalue());
        field!(this, next).write(__rhs);
        field!(this, len).write(size);
    }
    pub fn constructor_4(this: Ptr<Self>, bytes: ParameterObject<CxxInitializerList<u8>>) {
        let bytes = bytes.as_pointer();
        field!(this, next).write(Ptr::<u8>::null());
        field!(this, len).write(0_usize);
        field!(this, buffer).write(None);
        (field_ptr!(this, buffer)).write(
            ({
                let __p = Ptr::alloc(<CxxVector<u8>>::zero_init());
                Constructor::construct(
                    (__p.clone()),
                    (
                        ((Rc::new(RefCell::new((*bytes.upgrade().deref()).clone()))).as_pointer())
                            .bind_parameter_object(),
                    ),
                );
                __p
            })
            .to_owned_opt(),
        );
        let __rhs =
            CxxVector::data(((this.with(|__s| __s.buffer.clone())).as_pointer()).bind_lvalue());
        field!(this, next).write(__rhs);
        field!(this, len).write(CxxInitializerList::size(
            ((bytes).clone()).bind_lvalue_const(),
        ));
    }
    pub fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_OutputChunk>) {
        let _a0 = _a0.as_pointer();
        field!(this, next).write({ (*_a0.upgrade().deref()).next.clone() });
        field!(this, len).write({ (*_a0.upgrade().deref()).len });
        field!(this, buffer).write(
            field!(_a0, buffer).with_mut(|__v: &mut Option<Value<CxxVector<u8>>>| __v.take()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2048)]
pub struct brunsli_HuffmanCodeTable {
    #[offset(0)]
    #[byte_size(1024)]
    #[array_len(256)]
    pub depth: Box<[i32]>,
    #[offset(1024)]
    #[byte_size(1024)]
    #[array_len(256)]
    pub code: Box<[i32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(72)]
pub struct brunsli_internal_dec_BitWriter {
    #[offset(0)]
    pub healthy: bool,
    #[offset(8)]
    #[byte_size(8)]
    pub output: Ptr<Vec<brunsli_internal_dec_OutputChunk>>,
    #[offset(16)]
    #[byte_size(24)]
    pub chunk: brunsli_internal_dec_OutputChunk,
    #[offset(40)]
    #[byte_size(8)]
    pub data: Ptr<u8>,
    #[offset(48)]
    pub pos: usize,
    #[offset(56)]
    pub put_buffer: u64,
    #[offset(64)]
    pub put_bits: i32,
}
impl brunsli_internal_dec_BitWriter {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_BitWriter>) {
        let _a0 = _a0.as_pointer();
        field!(this, healthy).write({ (*_a0.upgrade().deref()).healthy });
        field!(this, output).write({ (*_a0.upgrade().deref()).output.clone() });
        brunsli_internal_dec_OutputChunk::constructor_7(
            field_ptr!(this, chunk),
            RvalueRef::bind(field_ptr!(_a0, chunk)),
        );
        field!(this, data).write({ (*_a0.upgrade().deref()).data.clone() });
        field!(this, pos).write({ (*_a0.upgrade().deref()).pos });
        field!(this, put_buffer).write({ (*_a0.upgrade().deref()).put_buffer });
        field!(this, put_bits).write({ (*_a0.upgrade().deref()).put_bits });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, healthy).write(false);
        field!(this, output).write(Ptr::<Vec<brunsli_internal_dec_OutputChunk>>::null());
        brunsli_internal_dec_OutputChunk::constructor_3(field_ptr!(this, chunk), 0_usize);
        field!(this, data).write(Ptr::<u8>::null());
        field!(this, pos).write(0_usize);
        field!(this, put_buffer).write(0_u64);
        field!(this, put_bits).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct brunsli_internal_dec_DCTCodingState {
    #[offset(0)]
    pub eob_run_: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub cur_ac_huff_: Ptr<brunsli_HuffmanCodeTable>,
    #[offset(16)]
    #[byte_size(24)]
    pub refinement_bits_: CxxVector<u16>,
    #[offset(40)]
    pub refinement_bits_count_: usize,
}
impl brunsli_internal_dec_DCTCodingState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_DCTCodingState>) {
        let _a0 = _a0.as_pointer();
        field!(this, eob_run_).write({ (*_a0.upgrade().deref()).eob_run_ });
        field!(this, cur_ac_huff_).write({ (*_a0.upgrade().deref()).cur_ac_huff_.clone() });
        Constructor::construct(
            (field_ptr!(this, refinement_bits_)),
            ((field_ptr!(_a0, refinement_bits_)).bind_rvalue(),),
        );
        field!(this, refinement_bits_count_)
            .write({ (*_a0.upgrade().deref()).refinement_bits_count_ });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, eob_run_).write(0_i32);
        field!(this, cur_ac_huff_).write(Ptr::<brunsli_HuffmanCodeTable>::null());
        Constructor::construct((field_ptr!(this, refinement_bits_)), ());
        field!(this, refinement_bits_count_).write(0_usize);
    }
}
pub type brunsli_internal_dec_EncodeScanState_Stage = u32;
pub const brunsli_internal_dec_EncodeScanState_Stage_HEAD:
    brunsli_internal_dec_EncodeScanState_Stage = 0;
pub const brunsli_internal_dec_EncodeScanState_Stage_BODY:
    brunsli_internal_dec_EncodeScanState_Stage = 1;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(184)]
pub struct brunsli_internal_dec_EncodeScanState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_EncodeScanState_Stage,
    #[offset(4)]
    pub mcu_y: i32,
    #[offset(8)]
    #[byte_size(72)]
    pub bw: brunsli_internal_dec_BitWriter,
    #[offset(80)]
    #[byte_size(8)]
    #[array_len(4)]
    pub last_dc_coeff: Box<[i16]>,
    #[offset(88)]
    pub restarts_to_go: i32,
    #[offset(92)]
    pub next_restart_marker: i32,
    #[offset(96)]
    pub block_scan_index: i32,
    #[offset(104)]
    #[byte_size(48)]
    pub coding_state: brunsli_internal_dec_DCTCodingState,
    #[offset(152)]
    pub extra_zero_runs_pos: usize,
    #[offset(160)]
    pub next_extra_zero_run_index: i32,
    #[offset(168)]
    pub next_reset_point_pos: usize,
    #[offset(176)]
    pub next_reset_point: i32,
}
impl brunsli_internal_dec_EncodeScanState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_EncodeScanState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        field!(this, mcu_y).write({ (*_a0.upgrade().deref()).mcu_y });
        brunsli_internal_dec_BitWriter::constructor_3(
            field_ptr!(this, bw),
            RvalueRef::bind(field_ptr!(_a0, bw)),
        );
        field!(this, last_dc_coeff).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).last_dc_coeff[(__i) as usize],
        )));
        field!(this, restarts_to_go).write({ (*_a0.upgrade().deref()).restarts_to_go });
        field!(this, next_restart_marker).write({ (*_a0.upgrade().deref()).next_restart_marker });
        field!(this, block_scan_index).write({ (*_a0.upgrade().deref()).block_scan_index });
        brunsli_internal_dec_DCTCodingState::constructor_3(
            field_ptr!(this, coding_state),
            RvalueRef::bind(field_ptr!(_a0, coding_state)),
        );
        field!(this, extra_zero_runs_pos).write({ (*_a0.upgrade().deref()).extra_zero_runs_pos });
        field!(this, next_extra_zero_run_index)
            .write({ (*_a0.upgrade().deref()).next_extra_zero_run_index });
        field!(this, next_reset_point_pos).write({ (*_a0.upgrade().deref()).next_reset_point_pos });
        field!(this, next_reset_point).write({ (*_a0.upgrade().deref()).next_reset_point });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_EncodeScanState_Stage_HEAD);
        field!(this, mcu_y).write(0_i32);
        brunsli_internal_dec_BitWriter::constructor_1(field_ptr!(this, bw));
        field!(this, last_dc_coeff).write(Box::<[_]>::from([0_i16; 4]));
        field!(this, restarts_to_go).write(0_i32);
        field!(this, next_restart_marker).write(0_i32);
        field!(this, block_scan_index).write(0_i32);
        brunsli_internal_dec_DCTCodingState::constructor_1(field_ptr!(this, coding_state));
        field!(this, extra_zero_runs_pos).write(0_usize);
        field!(this, next_extra_zero_run_index).write(0_i32);
        field!(this, next_reset_point_pos).write(0_usize);
        field!(this, next_reset_point).write(0_i32);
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(376)]
pub struct brunsli_internal_dec_SerializationState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_SerializationState_Stage,
    #[offset(8)]
    #[byte_size(80)]
    pub output_queue: Vec<brunsli_internal_dec_OutputChunk>,
    #[offset(88)]
    pub section_index: usize,
    #[offset(96)]
    pub dht_index: i32,
    #[offset(100)]
    pub dqt_index: i32,
    #[offset(104)]
    pub app_index: i32,
    #[offset(108)]
    pub com_index: i32,
    #[offset(112)]
    pub data_index: i32,
    #[offset(116)]
    pub scan_index: i32,
    #[offset(120)]
    #[byte_size(24)]
    pub dc_huff_table: CxxVector<brunsli_HuffmanCodeTable>,
    #[offset(144)]
    #[byte_size(24)]
    pub ac_huff_table: CxxVector<brunsli_HuffmanCodeTable>,
    #[offset(168)]
    #[byte_size(8)]
    pub pad_bits: Ptr<i32>,
    #[offset(176)]
    #[byte_size(8)]
    pub pad_bits_end: Ptr<i32>,
    #[offset(184)]
    pub seen_dri_marker: bool,
    #[offset(185)]
    pub is_progressive: bool,
    #[offset(192)]
    #[byte_size(184)]
    pub scan_state: brunsli_internal_dec_EncodeScanState,
}
impl brunsli_internal_dec_SerializationState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_SerializationState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        Constructor::construct(
            (field_ptr!(this, output_queue)),
            ((field_ref!(_a0, output_queue).as_pointer()).bind_rvalue(),),
        );
        field!(this, section_index).write({ (*_a0.upgrade().deref()).section_index });
        field!(this, dht_index).write({ (*_a0.upgrade().deref()).dht_index });
        field!(this, dqt_index).write({ (*_a0.upgrade().deref()).dqt_index });
        field!(this, app_index).write({ (*_a0.upgrade().deref()).app_index });
        field!(this, com_index).write({ (*_a0.upgrade().deref()).com_index });
        field!(this, data_index).write({ (*_a0.upgrade().deref()).data_index });
        field!(this, scan_index).write({ (*_a0.upgrade().deref()).scan_index });
        Constructor::construct(
            (field_ptr!(this, dc_huff_table)),
            ((field_ptr!(_a0, dc_huff_table)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, ac_huff_table)),
            ((field_ptr!(_a0, ac_huff_table)).bind_rvalue(),),
        );
        field!(this, pad_bits).write({ (*_a0.upgrade().deref()).pad_bits.clone() });
        field!(this, pad_bits_end).write({ (*_a0.upgrade().deref()).pad_bits_end.clone() });
        field!(this, seen_dri_marker).write({ (*_a0.upgrade().deref()).seen_dri_marker });
        field!(this, is_progressive).write({ (*_a0.upgrade().deref()).is_progressive });
        brunsli_internal_dec_EncodeScanState::constructor_3(
            field_ptr!(this, scan_state),
            RvalueRef::bind(field_ptr!(_a0, scan_state)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_SerializationState_Stage_INIT);
        field!(this, output_queue).write(Vec::new());
        field!(this, section_index).write(0_usize);
        field!(this, dht_index).write(0);
        field!(this, dqt_index).write(0);
        field!(this, app_index).write(0);
        field!(this, com_index).write(0);
        field!(this, data_index).write(0);
        field!(this, scan_index).write(0);
        Constructor::construct((field_ptr!(this, dc_huff_table)), ());
        Constructor::construct((field_ptr!(this, ac_huff_table)), ());
        field!(this, pad_bits).write(Ptr::<i32>::null());
        field!(this, pad_bits_end).write(Ptr::<i32>::null());
        field!(this, seen_dri_marker).write(false);
        field!(this, is_progressive).write(false);
        brunsli_internal_dec_EncodeScanState::constructor_1(field_ptr!(this, scan_state));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct brunsli_internal_dec_AcDcState {
    #[offset(0)]
    pub next_mcu_y: i32,
    #[offset(8)]
    pub next_component: usize,
    #[offset(16)]
    pub next_iy: i32,
    #[offset(20)]
    pub next_x: i32,
    #[offset(24)]
    pub ac_coeffs_order_decoded: bool,
    #[offset(32)]
    #[byte_size(24)]
    pub ac: CxxVector<brunsli_ComponentState>,
    #[offset(56)]
    #[byte_size(24)]
    pub dc: CxxVector<brunsli_ComponentStateDC>,
}
impl brunsli_internal_dec_AcDcState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_AcDcState>) {
        let _a0 = _a0.as_pointer();
        field!(this, next_mcu_y).write({ (*_a0.upgrade().deref()).next_mcu_y });
        field!(this, next_component).write({ (*_a0.upgrade().deref()).next_component });
        field!(this, next_iy).write({ (*_a0.upgrade().deref()).next_iy });
        field!(this, next_x).write({ (*_a0.upgrade().deref()).next_x });
        field!(this, ac_coeffs_order_decoded)
            .write({ (*_a0.upgrade().deref()).ac_coeffs_order_decoded });
        Constructor::construct(
            (field_ptr!(this, ac)),
            ((field_ptr!(_a0, ac)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, dc)),
            ((field_ptr!(_a0, dc)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, next_mcu_y).write(0);
        field!(this, next_component).write(0_usize);
        field!(this, next_iy).write(0);
        field!(this, next_x).write(0);
        field!(this, ac_coeffs_order_decoded).write(false);
        Constructor::construct((field_ptr!(this, ac)), ());
        Constructor::construct((field_ptr!(this, dc)), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct brunsli_internal_dec_SectionState {
    #[offset(0)]
    pub tag: usize,
    #[offset(8)]
    pub is_active: bool,
    #[offset(9)]
    pub is_section: bool,
    #[offset(12)]
    pub tags_met: u32,
    #[offset(16)]
    pub remaining: usize,
    #[offset(24)]
    pub milestone: usize,
    #[offset(32)]
    pub projected_end: usize,
}
impl brunsli_internal_dec_SectionState {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_SectionState {
    fn default() -> Self {
        {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(184)]
pub struct brunsli_internal_dec_HeaderState {
    #[offset(0)]
    pub stage: usize,
    #[offset(8)]
    #[byte_size(40)]
    pub section: brunsli_internal_dec_SectionState,
    #[offset(48)]
    pub remaining_skip_length: usize,
    #[offset(56)]
    #[byte_size(128)]
    #[array_len(16)]
    pub varint_values: Box<[u64]>,
}
impl brunsli_internal_dec_HeaderState {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write((brunsli_internal_dec_HeaderState_Stage_READ_TAG as usize));
        field!(this, section).write(<brunsli_internal_dec_SectionState>::default());
        field!(this, remaining_skip_length).write(0_usize);
        field!(this, varint_values).write(Box::<[u64]>::from(std::array::from_fn::<_, 16, _>(
            |_| 0_u64,
        )));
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct brunsli_internal_dec_FallbackState {
    #[offset(0)]
    pub stage: usize,
    #[offset(8)]
    #[byte_size(24)]
    pub storage: CxxVector<u8>,
}
impl brunsli_internal_dec_FallbackState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_FallbackState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        Constructor::construct(
            (field_ptr!(this, storage)),
            ((field_ptr!(_a0, storage)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write((brunsli_internal_dec_FallbackState_Stage_READ_TAG as usize));
        Constructor::construct((field_ptr!(this, storage)), ());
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct brunsli_internal_dec_SectionHeaderState {
    #[offset(0)]
    pub stage: usize,
}
impl brunsli_internal_dec_SectionHeaderState {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_SectionHeaderState {
    fn default() -> Self {
        {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(72)]
pub struct brunsli_internal_dec_MetadataState {
    #[offset(0)]
    pub short_marker_count: usize,
    #[offset(8)]
    pub marker: u8,
    #[offset(9)]
    pub length_hi: u8,
    #[offset(16)]
    pub remaining_multibyte_length: usize,
    #[offset(24)]
    #[byte_size(8)]
    pub multibyte_sink: Ptr<CxxVector<u8>>,
    #[offset(32)]
    pub stage: usize,
    #[offset(40)]
    #[byte_size(8)]
    pub brotli: Ptr<BrotliDecoderState>,
    #[offset(48)]
    pub metadata_size: usize,
    #[offset(56)]
    pub decompressed_size: usize,
    #[offset(64)]
    pub result: brunsli_BrunsliStatus,
    #[offset(68)]
    #[byte_size(4)]
    pub decompression_stage: brunsli_internal_dec_MetadataDecompressionStage,
}
impl brunsli_internal_dec_MetadataState {
    pub fn CanFinish(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.stage)
            == (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize))
            || (this.with(|__s| __s.stage)
                == (brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_MetadataState {
    fn default() -> Self {
        {
            brunsli_internal_dec_MetadataState {
                short_marker_count: 0_usize,
                marker: 0_u8,
                length_hi: 0_u8,
                remaining_multibyte_length: 0_usize,
                multibyte_sink: Ptr::<CxxVector<u8>>::null(),
                stage: (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize),
                brotli: Ptr::null(),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct brunsli_internal_dec_VarintState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_VarintState_Stage,
    #[offset(8)]
    pub value: usize,
    #[offset(16)]
    pub i: usize,
}
impl brunsli_internal_dec_VarintState {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for brunsli_internal_dec_VarintState {
    fn default() -> Self {
        {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(200)]
pub struct brunsli_internal_dec_JpegInternalsState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_JpegInternalsState_Stage,
    #[offset(4)]
    pub have_dri: bool,
    #[offset(8)]
    pub num_scans: usize,
    #[offset(16)]
    pub dht_count: usize,
    #[offset(24)]
    #[byte_size(32)]
    pub br: brunsli_BrunsliBitReader,
    #[offset(56)]
    pub is_known_last_huffman_code: usize,
    #[offset(64)]
    pub terminal_huffman_code_count: usize,
    #[offset(72)]
    pub is_dc_table: bool,
    #[offset(80)]
    pub total_count: usize,
    #[offset(88)]
    pub space: usize,
    #[offset(96)]
    pub max_len: usize,
    #[offset(104)]
    pub max_count: usize,
    #[offset(112)]
    pub i: usize,
    #[offset(120)]
    #[byte_size(24)]
    pub p: brunsli_PermutationCoder,
    #[offset(144)]
    #[byte_size(24)]
    pub varint: brunsli_internal_dec_VarintState,
    #[offset(168)]
    pub j: usize,
    #[offset(176)]
    pub last_block_idx: i32,
    #[offset(180)]
    pub last_num: i32,
    #[offset(184)]
    pub num_padding_bits: usize,
    #[offset(192)]
    pub intermarker_length: usize,
}
impl brunsli_internal_dec_JpegInternalsState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_JpegInternalsState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        field!(this, have_dri).write({ (*_a0.upgrade().deref()).have_dri });
        field!(this, num_scans).write({ (*_a0.upgrade().deref()).num_scans });
        field!(this, dht_count).write({ (*_a0.upgrade().deref()).dht_count });
        field!(this, br).write({ (*_a0.upgrade().deref()).br.clone() });
        field!(this, is_known_last_huffman_code)
            .write({ (*_a0.upgrade().deref()).is_known_last_huffman_code });
        field!(this, terminal_huffman_code_count)
            .write({ (*_a0.upgrade().deref()).terminal_huffman_code_count });
        field!(this, is_dc_table).write({ (*_a0.upgrade().deref()).is_dc_table });
        field!(this, total_count).write({ (*_a0.upgrade().deref()).total_count });
        field!(this, space).write({ (*_a0.upgrade().deref()).space });
        field!(this, max_len).write({ (*_a0.upgrade().deref()).max_len });
        field!(this, max_count).write({ (*_a0.upgrade().deref()).max_count });
        field!(this, i).write({ (*_a0.upgrade().deref()).i });
        brunsli_PermutationCoder::constructor_4(
            field_ptr!(this, p),
            RvalueRef::bind(field_ptr!(_a0, p)),
        );
        field!(this, varint).write({ (*_a0.upgrade().deref()).varint });
        field!(this, j).write({ (*_a0.upgrade().deref()).j });
        field!(this, last_block_idx).write({ (*_a0.upgrade().deref()).last_block_idx });
        field!(this, last_num).write({ (*_a0.upgrade().deref()).last_num });
        field!(this, num_padding_bits).write({ (*_a0.upgrade().deref()).num_padding_bits });
        field!(this, intermarker_length).write({ (*_a0.upgrade().deref()).intermarker_length });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_INIT);
        field!(this, have_dri).write(false);
        field!(this, num_scans).write(0_usize);
        field!(this, dht_count).write(0_usize);
        field!(this, br).write(<brunsli_BrunsliBitReader>::default());
        field!(this, is_known_last_huffman_code).write(0_usize);
        field!(this, terminal_huffman_code_count).write(0_usize);
        field!(this, is_dc_table).write(false);
        field!(this, total_count).write(0_usize);
        field!(this, space).write(0_usize);
        field!(this, max_len).write(0_usize);
        field!(this, max_count).write(0_usize);
        field!(this, i).write(0_usize);
        brunsli_PermutationCoder::constructor_1(field_ptr!(this, p));
        field!(this, varint).write(<brunsli_internal_dec_VarintState>::default());
        field!(this, j).write(0_usize);
        field!(this, last_block_idx).write(0_i32);
        field!(this, last_num).write(0_i32);
        field!(this, num_padding_bits).write(0_usize);
        field!(this, intermarker_length).write(0_usize);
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(120)]
pub struct brunsli_internal_dec_QuantDataState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_QuantDataState_Stage,
    #[offset(8)]
    #[byte_size(32)]
    pub br: brunsli_BrunsliBitReader,
    #[offset(40)]
    pub i: usize,
    #[offset(48)]
    pub j: usize,
    #[offset(56)]
    pub data_precision: u8,
    #[offset(64)]
    #[byte_size(24)]
    pub vs: brunsli_internal_dec_VarintState,
    #[offset(88)]
    pub delta: i32,
    #[offset(92)]
    pub sign: i32,
    #[offset(96)]
    #[byte_size(24)]
    pub predictor: CxxVector<u8>,
}
impl brunsli_internal_dec_QuantDataState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_QuantDataState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        field!(this, br).write({ (*_a0.upgrade().deref()).br.clone() });
        field!(this, i).write({ (*_a0.upgrade().deref()).i });
        field!(this, j).write({ (*_a0.upgrade().deref()).j });
        field!(this, data_precision).write({ (*_a0.upgrade().deref()).data_precision });
        field!(this, vs).write({ (*_a0.upgrade().deref()).vs });
        field!(this, delta).write({ (*_a0.upgrade().deref()).delta });
        field!(this, sign).write({ (*_a0.upgrade().deref()).sign });
        Constructor::construct(
            (field_ptr!(this, predictor)),
            ((field_ptr!(_a0, predictor)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_QuantDataState_Stage_INIT);
        field!(this, br).write(<brunsli_BrunsliBitReader>::default());
        field!(this, i).write(0_usize);
        field!(this, j).write(0_usize);
        field!(this, data_precision).write(0_u8);
        field!(this, vs).write(<brunsli_internal_dec_VarintState>::default());
        field!(this, delta).write(0_i32);
        field!(this, sign).write(0_i32);
        Constructor::construct((field_ptr!(this, predictor)), ());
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(104)]
pub struct brunsli_internal_dec_HistogramDataState {
    #[offset(0)]
    pub stage: brunsli_internal_dec_HistogramDataState_Stage,
    #[offset(8)]
    #[byte_size(32)]
    pub br: brunsli_BrunsliBitReader,
    #[offset(40)]
    pub max_run_length_prefix: usize,
    #[offset(48)]
    #[byte_size(8)]
    pub entropy: Option<Value<brunsli_HuffmanDecodingData>>,
    #[offset(56)]
    pub i: usize,
    #[offset(64)]
    #[byte_size(24)]
    pub counts: CxxVector<u32>,
    #[offset(88)]
    #[byte_size(16)]
    pub arena: brunsli_Arena_brunsli_HuffmanCode_,
}
impl brunsli_internal_dec_HistogramDataState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_HistogramDataState>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        field!(this, br).write({ (*_a0.upgrade().deref()).br.clone() });
        field!(this, max_run_length_prefix)
            .write({ (*_a0.upgrade().deref()).max_run_length_prefix });
        field!(this, entropy).write(
            field!(_a0, entropy)
                .with_mut(|__v: &mut Option<Value<brunsli_HuffmanDecodingData>>| __v.take()),
        );
        field!(this, i).write({ (*_a0.upgrade().deref()).i });
        Constructor::construct(
            (field_ptr!(this, counts)),
            ((field_ptr!(_a0, counts)).bind_rvalue(),),
        );
        brunsli_Arena_brunsli_HuffmanCode_::constructor_3(
            field_ptr!(this, arena),
            RvalueRef::bind(field_ptr!(_a0, arena)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_HistogramDataState_Stage_INIT);
        field!(this, br).write(<brunsli_BrunsliBitReader>::default());
        field!(this, max_run_length_prefix).write(0_usize);
        field!(this, entropy).write(None);
        field!(this, i).write(0_usize);
        Constructor::construct((field_ptr!(this, counts)), ());
        brunsli_Arena_brunsli_HuffmanCode_::constructor_1(field_ptr!(this, arena));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct brunsli_internal_dec_Buffer {
    #[offset(0)]
    pub data_len: usize,
    #[offset(8)]
    pub borrowed_len: usize,
    #[offset(16)]
    #[byte_size(24)]
    pub data: CxxVector<u8>,
    #[offset(40)]
    #[byte_size(8)]
    pub external_data: Ptr<u8>,
    #[offset(48)]
    pub external_pos: usize,
    #[offset(56)]
    pub external_len: usize,
}
impl brunsli_internal_dec_Buffer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_Buffer>) {
        let _a0 = _a0.as_pointer();
        field!(this, data_len).write({ (*_a0.upgrade().deref()).data_len });
        field!(this, borrowed_len).write({ (*_a0.upgrade().deref()).borrowed_len });
        Constructor::construct(
            (field_ptr!(this, data)),
            ((field_ptr!(_a0, data)).bind_rvalue(),),
        );
        field!(this, external_data).write({ (*_a0.upgrade().deref()).external_data.clone() });
        field!(this, external_pos).write({ (*_a0.upgrade().deref()).external_pos });
        field!(this, external_len).write({ (*_a0.upgrade().deref()).external_len });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_len).write(0_usize);
        field!(this, borrowed_len).write(0_usize);
        Constructor::construct((field_ptr!(this, data)), ());
        field!(this, external_data).write(Ptr::<u8>::null());
        field!(this, external_pos).write(0_usize);
        field!(this, external_len).write(0_usize);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(1416)]
pub struct brunsli_internal_dec_InternalState {
    #[offset(0)]
    #[byte_size(80)]
    pub ac_dc: brunsli_internal_dec_AcDcState,
    #[offset(80)]
    #[byte_size(40)]
    pub section: brunsli_internal_dec_SectionState,
    #[offset(120)]
    #[byte_size(184)]
    pub header: brunsli_internal_dec_HeaderState,
    #[offset(304)]
    #[byte_size(32)]
    pub fallback: brunsli_internal_dec_FallbackState,
    #[offset(336)]
    #[byte_size(8)]
    pub section_header: brunsli_internal_dec_SectionHeaderState,
    #[offset(344)]
    #[byte_size(72)]
    pub metadata: brunsli_internal_dec_MetadataState,
    #[offset(416)]
    #[byte_size(200)]
    pub internals: brunsli_internal_dec_JpegInternalsState,
    #[offset(616)]
    #[byte_size(120)]
    pub quant: brunsli_internal_dec_QuantDataState,
    #[offset(736)]
    #[byte_size(104)]
    pub histogram: brunsli_internal_dec_HistogramDataState,
    #[offset(840)]
    #[byte_size(24)]
    pub context_map_: CxxVector<u8>,
    #[offset(864)]
    #[byte_size(24)]
    pub entropy_codes_: CxxVector<brunsli_ANSDecodingData>,
    #[offset(888)]
    #[byte_size(24)]
    pub block_state_: CxxVector<CxxVector<u8>>,
    #[offset(912)]
    pub is_meta_warm: bool,
    #[offset(913)]
    pub shallow_histograms: bool,
    #[offset(920)]
    pub num_contexts: usize,
    #[offset(928)]
    pub num_histograms: usize,
    #[offset(936)]
    pub subdecoders_initialized: bool,
    #[offset(940)]
    #[byte_size(4)]
    pub ans_decoder: brunsli_ANSDecoder,
    #[offset(944)]
    #[byte_size(8)]
    pub bit_reader: brunsli_BitSource,
    #[offset(952)]
    #[byte_size(12)]
    pub arith_decoder: brunsli_BinaryArithmeticDecoder,
    #[offset(964)]
    pub result: brunsli_BrunsliStatus,
    #[offset(968)]
    #[byte_size(4)]
    pub last_stage: brunsli_internal_dec_Stage,
    #[offset(976)]
    #[byte_size(64)]
    pub buffer: brunsli_internal_dec_Buffer,
    #[offset(1040)]
    #[byte_size(376)]
    pub serialization: brunsli_internal_dec_SerializationState,
}
impl brunsli_internal_dec_InternalState {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_InternalState>) {
        let _a0 = _a0.as_pointer();
        brunsli_internal_dec_AcDcState::constructor_3(
            field_ptr!(this, ac_dc),
            RvalueRef::bind(field_ptr!(_a0, ac_dc)),
        );
        field!(this, section).write({ (*_a0.upgrade().deref()).section });
        field!(this, header).write({ (*_a0.upgrade().deref()).header.clone() });
        brunsli_internal_dec_FallbackState::constructor_3(
            field_ptr!(this, fallback),
            RvalueRef::bind(field_ptr!(_a0, fallback)),
        );
        field!(this, section_header).write({ (*_a0.upgrade().deref()).section_header });
        field!(this, metadata).write({ (*_a0.upgrade().deref()).metadata.clone() });
        brunsli_internal_dec_JpegInternalsState::constructor_3(
            field_ptr!(this, internals),
            RvalueRef::bind(field_ptr!(_a0, internals)),
        );
        brunsli_internal_dec_QuantDataState::constructor_3(
            field_ptr!(this, quant),
            RvalueRef::bind(field_ptr!(_a0, quant)),
        );
        brunsli_internal_dec_HistogramDataState::constructor_3(
            field_ptr!(this, histogram),
            RvalueRef::bind(field_ptr!(_a0, histogram)),
        );
        Constructor::construct(
            (field_ptr!(this, context_map_)),
            ((field_ptr!(_a0, context_map_)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, entropy_codes_)),
            ((field_ptr!(_a0, entropy_codes_)).bind_rvalue(),),
        );
        Constructor::construct(
            (field_ptr!(this, block_state_)),
            ((field_ptr!(_a0, block_state_)).bind_rvalue(),),
        );
        field!(this, is_meta_warm).write({ (*_a0.upgrade().deref()).is_meta_warm });
        field!(this, shallow_histograms).write({ (*_a0.upgrade().deref()).shallow_histograms });
        field!(this, num_contexts).write({ (*_a0.upgrade().deref()).num_contexts });
        field!(this, num_histograms).write({ (*_a0.upgrade().deref()).num_histograms });
        field!(this, subdecoders_initialized)
            .write({ (*_a0.upgrade().deref()).subdecoders_initialized });
        field!(this, ans_decoder).write({ (*_a0.upgrade().deref()).ans_decoder });
        field!(this, bit_reader).write({ (*_a0.upgrade().deref()).bit_reader });
        field!(this, arith_decoder).write({ (*_a0.upgrade().deref()).arith_decoder });
        field!(this, result).write({ (*_a0.upgrade().deref()).result });
        field!(this, last_stage).write({ (*_a0.upgrade().deref()).last_stage });
        brunsli_internal_dec_Buffer::constructor_3(
            field_ptr!(this, buffer),
            RvalueRef::bind(field_ptr!(_a0, buffer)),
        );
        brunsli_internal_dec_SerializationState::constructor_3(
            field_ptr!(this, serialization),
            RvalueRef::bind(field_ptr!(_a0, serialization)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        brunsli_internal_dec_AcDcState::constructor_1(field_ptr!(this, ac_dc));
        field!(this, section).write(<brunsli_internal_dec_SectionState>::default());
        brunsli_internal_dec_HeaderState::constructor_1(field_ptr!(this, header));
        brunsli_internal_dec_FallbackState::constructor_1(field_ptr!(this, fallback));
        field!(this, section_header).write(<brunsli_internal_dec_SectionHeaderState>::default());
        field!(this, metadata).write(<brunsli_internal_dec_MetadataState>::default());
        brunsli_internal_dec_JpegInternalsState::constructor_1(field_ptr!(this, internals));
        brunsli_internal_dec_QuantDataState::constructor_1(field_ptr!(this, quant));
        brunsli_internal_dec_HistogramDataState::constructor_1(field_ptr!(this, histogram));
        Constructor::construct((field_ptr!(this, context_map_)), ());
        Constructor::construct((field_ptr!(this, entropy_codes_)), ());
        Constructor::construct((field_ptr!(this, block_state_)), ());
        field!(this, is_meta_warm).write(false);
        field!(this, shallow_histograms).write(false);
        field!(this, num_contexts).write(0_usize);
        field!(this, num_histograms).write(0_usize);
        field!(this, subdecoders_initialized).write(false);
        field!(this, ans_decoder).write(<brunsli_ANSDecoder>::default());
        field!(this, bit_reader).write(<brunsli_BitSource>::default());
        field!(this, arith_decoder).write(<brunsli_BinaryArithmeticDecoder>::default());
        field!(this, result).write(brunsli_BrunsliStatus_BRUNSLI_OK);
        field!(this, last_stage).write(brunsli_internal_dec_Stage_ERROR);
        brunsli_internal_dec_Buffer::constructor_1(field_ptr!(this, buffer));
        brunsli_internal_dec_SerializationState::constructor_1(field_ptr!(this, serialization));
    }
}
thread_local!(
    pub static kNumDirectCodes_135: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static kCoeffAlphabetSize_136: Value<i32> = Rc::new(RefCell::new(
        (kNumDirectCodes_135.with(|rc| *rc.borrow()) + 10),
    ));
);
thread_local!(
    pub static kKnownSectionTags_137: Value<u32> = Rc::new(RefCell::new(
        (((((((((1_u32 << (kBrunsliSignatureTag_30.with(|rc| *rc.borrow()) as i32))
            | (1_u32 << (kBrunsliHeaderTag_31.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliMetaDataTag_32.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliQuantDataTag_34.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliDCDataTag_36.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliOriginalJpgTag_38.with(|rc| *rc.borrow()) as i32))),
    ));
);
thread_local!(
    pub static kKnownHeaderVarintTags_138: Value<u32> = Rc::new(RefCell::new(
        ((((1_u32 << (kBrunsliHeaderWidthTag_39.with(|rc| *rc.borrow()) as i32))
            | (1_u32 << (kBrunsliHeaderHeightTag_40.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliHeaderVersionCompTag_41.with(|rc| *rc.borrow()) as i32)))
            | (1_u32 << (kBrunsliHeaderSubsamplingTag_42.with(|rc| *rc.borrow()) as i32))),
    ));
);
pub fn IsBrunsli_139(mut data: Ptr<u8>, mut len: usize) -> bool {
    if (len < kSignatureLen_141.with(|rc| *rc.borrow())) {
        return false;
    }
    return (((kSignature_140.with(|v| v.decay())).to_any()).memcmp(
        &((data).to_any()),
        (kSignatureLen_141.with(|rc| *rc.borrow())),
    ) == 0);
}
pub fn DivCeil_142(mut a: i32, mut b: i32) -> i32 {
    return (((a + b) - 1) / b);
}
pub fn DecodeVarLenUint8_143(mut br: Ptr<brunsli_BrunsliBitReader>) -> u32 {
    if (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0) {
        let mut nbits: u32 = ({ BrunsliBitReaderRead_126((br).clone(), 3_u32) });
        if (nbits == 0_u32) {
            return 1_u32;
        } else {
            return ({ BrunsliBitReaderRead_126(br, nbits) }).wrapping_add((1_u32 << nbits));
        }
    }
    return 0_u32;
}
pub fn DecodeVarint_144(
    mut s: Ptr<brunsli_internal_dec_VarintState>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut max_bits: usize,
) -> bool {
    if ((s.with(|__s| __s.stage) as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        field!(s, value).write(0_usize);
        field!(s, i).write(0_usize);
        field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
    }
    'loop_: while true {
        'switch: {
            match { (s.with(|__s| __s.stage) as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if ({ s.with(|__s| __s.i) } >= { max_bits }) {
                        field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_INIT);
                        return true;
                    }
                    if ({ (s.with(|__s| __s.i)).wrapping_add(1_usize) } != { max_bits }) {
                        if !({ BrunsliBitReaderCanRead_134((br).clone(), 1_usize) }) {
                            return false;
                        }
                        if !(({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0) {
                            field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_INIT);
                            return true;
                        }
                    }
                    field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_READ_DATA);
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !({ BrunsliBitReaderCanRead_134((br).clone(), 1_usize) }) {
                        return false;
                    }
                    let mut next_bit: usize =
                        (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as usize);
                    {
                        let __rhs = ({ next_bit } << { s.with(|__s| __s.i) });
                        field!(s, value).with_mut(|__v| *__v = *__v | __rhs)
                    };
                    field!(s, i).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(s, stage)
                        .write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
                    continue 'loop_;
                }
                _ => {
                    {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                132,
                                Ptr::<i8>::from_string_literal(b"DecodeVarint"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn DecodeLimitedVarint_145(
    mut s: Ptr<brunsli_internal_dec_VarintState>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut max_symbols: usize,
) -> bool {
    if ((s.with(|__s| __s.stage) as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        field!(s, value).write(0_usize);
        field!(s, i).write(0_usize);
        field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
    }
    'loop_: while true {
        'switch: {
            match { (s.with(|__s| __s.stage) as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if ({ s.with(|__s| __s.i) } < { max_symbols }) {
                        if !({ BrunsliBitReaderCanRead_134((br).clone(), 1_usize) }) {
                            return false;
                        }
                        if (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0) {
                            field!(s, stage)
                                .write(brunsli_internal_dec_VarintState_Stage_READ_DATA);
                            continue 'loop_;
                        }
                    }
                    field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_INIT);
                    return true;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !({ BrunsliBitReaderCanRead_134((br).clone(), (2_u64 as usize)) }) {
                        return false;
                    }
                    let mut next_bits: usize =
                        (({ BrunsliBitReaderRead_126((br).clone(), (2_u64 as u32)) }) as usize);
                    {
                        let __rhs = ({ next_bits } << {
                            ((s.with(|__s| __s.i) as u64).wrapping_mul((2_u64 as u64)))
                        });
                        field!(s, value).with_mut(|__v| *__v = *__v | __rhs)
                    };
                    field!(s, i).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(s, stage)
                        .write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
                    continue 'loop_;
                }
                _ => {
                    {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                169,
                                Ptr::<i8>::from_string_literal(b"DecodeLimitedVarint"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn DecodeLimitedVarint_146(
    mut s: Ptr<brunsli_internal_dec_VarintState>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut max_symbols: usize,
) -> bool {
    if ((s.with(|__s| __s.stage) as i32) == (brunsli_internal_dec_VarintState_Stage_INIT as i32)) {
        field!(s, value).write(0_usize);
        field!(s, i).write(0_usize);
        field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
    }
    'loop_: while true {
        'switch: {
            match { (s.with(|__s| __s.stage) as i32) } {
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION as i32) => {
                    if ({ s.with(|__s| __s.i) } < { max_symbols }) {
                        if !({ BrunsliBitReaderCanRead_134((br).clone(), 1_usize) }) {
                            return false;
                        }
                        if (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0) {
                            field!(s, stage)
                                .write(brunsli_internal_dec_VarintState_Stage_READ_DATA);
                            continue 'loop_;
                        }
                    }
                    field!(s, stage).write(brunsli_internal_dec_VarintState_Stage_INIT);
                    return true;
                }
                __v if __v == (brunsli_internal_dec_VarintState_Stage_READ_DATA as i32) => {
                    if !({ BrunsliBitReaderCanRead_134((br).clone(), (8_u64 as usize)) }) {
                        return false;
                    }
                    let mut next_bits: usize =
                        (({ BrunsliBitReaderRead_126((br).clone(), (8_u64 as u32)) }) as usize);
                    {
                        let __rhs = ({ next_bits } << {
                            ((s.with(|__s| __s.i) as u64).wrapping_mul((8_u64 as u64)))
                        });
                        field!(s, value).with_mut(|__v| *__v = *__v | __rhs)
                    };
                    field!(s, i).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(s, stage)
                        .write(brunsli_internal_dec_VarintState_Stage_READ_CONTINUATION);
                    continue 'loop_;
                }
                _ => {
                    {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                169,
                                Ptr::<i8>::from_string_literal(b"DecodeLimitedVarint"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return false;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn GenerateApp0Marker_147(__return: Ptr<CxxVector<u8>>, mut app0_status: u8) {
    object!(app0_marker, (CxxVector<u8>), |app0_marker| {
        temporary!(__tmp_0: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Constructor::construct((app0_marker.clone()), ());
            let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(CxxVector::end(
                (app0_marker.clone()).bind_lvalue(),
            )));
            CxxVector::insert_iterators(
                (app0_marker.clone()).bind_lvalue(),
                ParameterObject::bind(__pos.as_pointer()),
                (temporary!(__tmp_0 = Rc::new(RefCell::new(AppData_0xe0_62.with(|v| v.decay())))))
                    .bind_parameter_object(),
                (temporary!(
                    __tmp_1 = Rc::new(RefCell::new(
                        AppData_0xe0_62.with(|v| v.decay()).offset((17) as isize)
                    ))
                ))
                .bind_parameter_object(),
            );
        }
    });
    CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (9_usize)).write(
        (if (((app0_status as u32) & 1_u32) != 0) {
            2
        } else {
            1
        } as u8),
    );
    app0_status = { ((app0_status as i32) >> 1_u32) as u8 };
    CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (10_usize))
        .write((((app0_status as u32) & 3_u32) as u8));
    app0_status = { ((app0_status as i32) >> 2_u32) as u8 };
    let mut x_dens: u16 = ({
        let __idx0 = (app0_status) as usize;
        kApp0Densities_46.with(|rc| rc.borrow()[__idx0])
    });
    let __rhs = {
        match ({ (((x_dens as i32) >> 8_u32) as u8) }, {
            CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (13_usize))
        }) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3) = __tmp_2;
                (*__tmp_3)
            }),
        }
    };
    CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (11_usize)).write(__rhs);
    let __rhs = {
        match ({ (((x_dens as u32) & 255_u32) as u8) }, {
            CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (14_usize))
        }) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5) = __tmp_4;
                (*__tmp_5)
            }),
        }
    };
    CxxVector::element((app0_marker.as_pointer()).bind_lvalue(), (12_usize)).write(__rhs);
    Constructor::construct(
        (__return.clone()),
        ((app0_marker.as_pointer()).bind_rvalue(),),
    );
    return;
}
pub fn GenerateAppMarker_148(__return: Ptr<CxxVector<u8>>, mut marker: u8, mut code: u8) {
    object!(s, (CxxVector<u8>), |s| Constructor::construct(
        (s.clone()),
        ()
    ));
    if ((marker as i32) == 128) {
        {
            temporary!(__tmp_7: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                (s.as_pointer()).bind_lvalue(),
                (temporary!(__tmp_6, {
                    Constructor::construct((__tmp_6.as_pointer()), ());
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__tmp_6.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__tmp_6.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_7 = Rc::new(RefCell::new(AppData_0xe2_63.with(|v| v.decay())))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_8 = Rc::new(RefCell::new(
                                AppData_0xe2_63.with(|v| v.decay()).offset((3161) as isize)
                            ))
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_pointer()
        };
        CxxVector::element((s.as_pointer()).bind_lvalue(), (84_usize)).write(code);
    } else if ((marker as i32) == 129) {
        {
            temporary!(__tmp_10: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                (s.as_pointer()).bind_lvalue(),
                (temporary!(__tmp_9, {
                    Constructor::construct((__tmp_9.as_pointer()), ());
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__tmp_9.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__tmp_9.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_10 = Rc::new(RefCell::new(AppData_0xec_64.with(|v| v.decay())))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_11 = Rc::new(RefCell::new(
                                AppData_0xec_64.with(|v| v.decay()).offset((18) as isize)
                            ))
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_pointer()
        };
        CxxVector::element((s.as_pointer()).bind_lvalue(), (15_usize)).write(code);
    } else {
        if !((marker as i32) == 130) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    197,
                    Ptr::<i8>::from_string_literal(b"GenerateAppMarker"),
                )
            });
            'loop_: while true {}
        };
        {
            temporary!(__tmp_13: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                (s.as_pointer()).bind_lvalue(),
                (temporary!(__tmp_12, {
                    Constructor::construct((__tmp_12.as_pointer()), ());
                    let __pos: Value<RandomAccessIterator<u8>> = Rc::new(RefCell::new(
                        CxxVector::end((__tmp_12.as_pointer()).bind_lvalue()),
                    ));
                    CxxVector::insert_iterators(
                        (__tmp_12.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_13 = Rc::new(RefCell::new(AppData_0xee_65.with(|v| v.decay())))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_14 = Rc::new(RefCell::new(
                                AppData_0xee_65.with(|v| v.decay()).offset((15) as isize)
                            ))
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_pointer()
        };
        CxxVector::element((s.as_pointer()).bind_lvalue(), (10_usize)).write(code);
    }
    Constructor::construct((__return.clone()), ((s.as_pointer()).bind_rvalue(),));
    return;
}
pub fn ProcessMetaData_149(
    mut data: Ptr<u8>,
    mut len: usize,
    mut state: Ptr<brunsli_internal_dec_MetadataState>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> bool {
    let mut pos: usize = 0_usize;
    'loop_: while (pos < len) {
        'switch: {
            match { state.with(|__s| __s.stage) } {
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize) => {
                    field!(state, marker).write((elem!(data, pos.postfix_inc()).read()));
                    if ((state.with(|__s| __s.marker) as i32) == 217) {
                        {
                            temporary!(__tmp_15: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            MoveAssignable::move_assign(
                                (field_ptr!(jpg, tail_data)).bind_lvalue(),
                                (temporary!(
                                    __tmp_15,
                                    Constructor::construct((__tmp_15.as_pointer()), ())
                                ))
                                .bind_rvalue(),
                            )
                            .as_pointer()
                        };
                        field!(state, stage)
                            .write((brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize));
                        continue 'loop_;
                    } else if ((state.with(|__s| __s.marker) as i32) < 64) {
                        field!(state, short_marker_count).with_mut(|__v| __v.postfix_inc());
                        if ({ state.with(|__s| __s.short_marker_count) } > {
                            (kBrunsliShortMarkerLimit_23.with(|rc| *rc.borrow()) as usize)
                        }) {
                            return false;
                        }
                        {
                            temporary!(__tmp_16: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            CxxVector::push_back_rvalue(
                                (field_ptr!(jpg, app_data)).bind_lvalue(),
                                (temporary!(
                                    __tmp_16,
                                    ({
                                        GenerateApp0Marker_147(
                                            __tmp_16.as_pointer(),
                                            state.with(|__s| __s.marker),
                                        )
                                    })
                                ))
                                .bind_rvalue(),
                            )
                        };
                        continue 'loop_;
                    } else if ((state.with(|__s| __s.marker) as i32) >= 128)
                        && ((state.with(|__s| __s.marker) as i32) <= 130)
                    {
                        field!(state, short_marker_count).with_mut(|__v| __v.postfix_inc());
                        if ({ state.with(|__s| __s.short_marker_count) } > {
                            (kBrunsliShortMarkerLimit_23.with(|rc| *rc.borrow()) as usize)
                        }) {
                            return false;
                        }
                        field!(state, stage)
                            .write((brunsli_internal_dec_MetadataState_Stage_READ_CODE as usize));
                        continue 'loop_;
                    }
                    if ((state.with(|__s| __s.marker) as i32) != 254)
                        && (((state.with(|__s| __s.marker) as i32) >> 4_u32) != 14)
                    {
                        return false;
                    }
                    field!(state, stage)
                        .write((brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_HI as usize));
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_TAIL as usize) => {
                    ({
                        Append_71(
                            (field_ptr!(jpg, tail_data)),
                            data.offset((pos) as isize),
                            data.offset((len) as isize),
                        )
                    });
                    pos = len;
                    continue 'loop_;
                }
                __v if __v == (brunsli_internal_dec_MetadataState_Stage_READ_CODE as usize) => {
                    let mut code: u8 = (elem!(data, pos.postfix_inc()).read());
                    {
                        temporary!(__tmp_17: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::push_back_rvalue(
                            (field_ptr!(jpg, app_data)).bind_lvalue(),
                            (temporary!(
                                __tmp_17,
                                ({
                                    GenerateAppMarker_148(
                                        __tmp_17.as_pointer(),
                                        state.with(|__s| __s.marker),
                                        code,
                                    )
                                })
                            ))
                            .bind_rvalue(),
                        )
                    };
                    field!(state, stage)
                        .write((brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize));
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_HI as usize) =>
                {
                    field!(state, length_hi).write((elem!(data, pos.postfix_inc()).read()));
                    field!(state, stage)
                        .write((brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_LO as usize));
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_LENGTH_LO as usize) =>
                {
                    let mut lo: u8 = (elem!(data, pos.postfix_inc()).read());
                    let mut marker_len: usize = (({
                        ((state.with(|__s| __s.length_hi) as i32) << 8_u32)
                    } + { (lo as i32) }) as usize);
                    if (marker_len < 2_usize) {
                        return false;
                    }
                    field!(state, remaining_multibyte_length)
                        .write((marker_len).wrapping_sub(2_usize));
                    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
                        state.with(|__s| __s.marker),
                        state.with(|__s| __s.length_hi),
                        lo,
                    ])));
                    let mut dest: Ptr<CxxVector<CxxVector<u8>>> =
                        if ((state.with(|__s| __s.marker) as i32) == 254) {
                            (field_ptr!(jpg, com_data))
                        } else {
                            (field_ptr!(jpg, app_data))
                        };
                    let mut delta: usize = if ((state.with(|__s| __s.marker) as i32) == 254) {
                        0_usize
                    } else {
                        state.with(|__s| __s.short_marker_count)
                    };
                    if ({
                        (CxxVector::size(((dest).clone()).bind_lvalue_const()) as u64)
                            .wrapping_sub((delta as u64))
                    } >= { (kBrunsliMultibyteMarkerLimit_24.with(|rc| *rc.borrow()) as u64) })
                    {
                        return false;
                    }
                    {
                        temporary!(__tmp_18: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        CxxVector::emplace_back(
                            ((dest).clone()).bind_lvalue(),
                            (
                                head.decay(),
                                <RvalueRef<Ptr<u8>>>::bind(temporary!(
                                    __tmp_18 =
                                        Rc::new(RefCell::new(head.decay().offset((3) as isize)))
                                )),
                            ),
                        );
                    };
                    let __rhs = (CxxVector::back(((dest).clone()).bind_lvalue()));
                    field!(state, multibyte_sink).write(__rhs);
                    field!(state, stage).write(
                        (if (state.with(|__s| __s.remaining_multibyte_length) > 0_usize) {
                            brunsli_internal_dec_MetadataState_Stage_READ_MULTIBYTE
                        } else {
                            brunsli_internal_dec_MetadataState_Stage_READ_MARKER
                        } as usize),
                    );
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_MetadataState_Stage_READ_MULTIBYTE as usize) =>
                {
                    let mut chunk_size: usize = (({
                        temporary!(__tmp_20: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_21: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_21 = Rc::new(RefCell::new(
                                    (state.with(|__s| __s.remaining_multibyte_length) as u64)
                                ))
                            );
                            (match (temporary!(
                                __tmp_20 = Rc::new(RefCell::new(((len).wrapping_sub(pos) as u64)))
                            ),)
                            {
                                (__tmp_19,) => {
                                    if LessThanComparable::is_less(
                                        ((__tmp_19).clone()).clone().bind_lvalue_const(),
                                        (__tmp_21.as_pointer()).clone().bind_lvalue_const(),
                                    ) {
                                        ((__tmp_19).clone())
                                    } else {
                                        (__tmp_21.as_pointer())
                                    }
                                }
                            }
                            .read())
                        }
                    }) as usize);
                    ({
                        Append_72(
                            state.with(|__s| __s.multibyte_sink.clone()),
                            data.offset((pos) as isize),
                            chunk_size,
                        )
                    });
                    field!(state, remaining_multibyte_length).write({
                        (state.with(|__s| __s.remaining_multibyte_length)).wrapping_sub(chunk_size)
                    });
                    pos = { (pos).wrapping_add(chunk_size) };
                    if (state.with(|__s| __s.remaining_multibyte_length) == 0_usize) {
                        field!(state, stage)
                            .write((brunsli_internal_dec_MetadataState_Stage_READ_MARKER as usize));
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
pub fn DecodeHuffmanCode_150(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let js: Ptr<brunsli_internal_dec_JpegInternalsState> = field_ptr!(s, internals);
    let mut br: Ptr<brunsli_BrunsliBitReader> = (field_ptr!(js, br));
    'loop_: while true {
        'switch: {
            match { (js.with(|__s| __s.stage) as i32) } {
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST as i32) =>
                {
                    if !({ BrunsliBitReaderCanRead_134((br).clone(), 1_usize) }) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    let __rhs = (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as usize);
                    field!(js, is_known_last_huffman_code).write(__rhs);
                    CxxVector::emplace_back((field_ptr!(jpg, huffman_code)).bind_lvalue(), {
                        let __v: Value<brunsli_JPEGHuffmanCode> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        brunsli_JPEGHuffmanCode::constructor_1(__v.as_pointer());
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    });
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_SIMPLE);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_SIMPLE
                        as i32) =>
                {
                    if !({
                        BrunsliBitReaderCanRead_134(
                            (br).clone(),
                            ((5 + (!(js.with(|__s| __s.is_known_last_huffman_code) != 0) as i32))
                                as usize),
                        )
                    }) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    let mut huff: Ptr<brunsli_JPEGHuffmanCode> =
                        (CxxVector::back((field_ptr!(jpg, huffman_code)).bind_lvalue()));
                    let __rhs = (({ BrunsliBitReaderRead_126((br).clone(), 2_u32) }) as i32);
                    field!(huff, slot_id).write(__rhs);
                    let __rhs = (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) == 0_u32);
                    field!(js, is_dc_table).write(__rhs);
                    {
                        let __rhs = if js.with(|__s| __s.is_dc_table) {
                            0
                        } else {
                            16
                        };
                        field!(huff, slot_id).with_mut(|__v| *__v = *__v + __rhs)
                    };
                    let __rhs = (js.with(|__s| __s.is_known_last_huffman_code) != 0)
                        || (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0);
                    field!(huff, is_last).write(__rhs);
                    elem!(field_ref!(huff, counts).decay(), 0_usize).write(0);
                    let mut found_match: i32 =
                        (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as i32);
                    if (found_match != 0) {
                        if js.with(|__s| __s.is_dc_table) {
                            let mut huff_table_idx: i32 =
                                (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as i32);
                            {
                                let mut __tmp_22 =
                                    { (field_ref!(huff, counts).decay().offset(1_usize)).to_any() };
                                (__tmp_22).memcpy(
                                    &((kStockDCHuffmanCodeCounts_54
                                        .with(|v| v.decay())
                                        .offset(huff_table_idx)
                                        .decay())
                                    .to_any()),
                                    (::std::mem::size_of::<[i32; 16]>()),
                                );
                                ((__tmp_22).clone())
                            };
                            {
                                let mut __tmp_23 =
                                    { (field_ref!(huff, values).decay().offset(0_usize)).to_any() };
                                (__tmp_23).memcpy(
                                    &((kStockDCHuffmanCodeValues_55
                                        .with(|v| v.decay())
                                        .offset(huff_table_idx)
                                        .decay())
                                    .to_any()),
                                    (::std::mem::size_of::<[i32; 13]>()),
                                );
                                ((__tmp_23).clone())
                            };
                        } else {
                            let mut huff_table_idx: i32 =
                                (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as i32);
                            {
                                let mut __tmp_24 =
                                    { (field_ref!(huff, counts).decay().offset(1_usize)).to_any() };
                                (__tmp_24).memcpy(
                                    &((kStockACHuffmanCodeCounts_57
                                        .with(|v| v.decay())
                                        .offset(huff_table_idx)
                                        .decay())
                                    .to_any()),
                                    (::std::mem::size_of::<[i32; 16]>()),
                                );
                                ((__tmp_24).clone())
                            };
                            {
                                let mut __tmp_25 =
                                    { (field_ref!(huff, values).decay().offset(0_usize)).to_any() };
                                (__tmp_25).memcpy(
                                    &((kStockACHuffmanCodeValues_59
                                        .with(|v| v.decay())
                                        .offset(huff_table_idx)
                                        .decay())
                                    .to_any()),
                                    (::std::mem::size_of::<[i32; 163]>()),
                                );
                                ((__tmp_25).clone())
                            };
                        }
                        field!(js, stage)
                            .write(brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE);
                    } else {
                        {
                            temporary!(__tmp_27: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_28: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_29: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_30: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_26: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            ({
                                temporary!(
                                    __tmp_26,
                                    if js.with(|__s| __s.is_dc_table) {
                                        {
                                            Constructor::construct((__tmp_26.as_pointer()), ());
                                            let __pos: Value<RandomAccessIterator<u8>> =
                                                Rc::new(RefCell::new(CxxVector::end(
                                                    (__tmp_26.as_pointer()).bind_lvalue(),
                                                )));
                                            CxxVector::insert_iterators(
                                                (__tmp_26.as_pointer()).bind_lvalue(),
                                                ParameterObject::bind(__pos.as_pointer()),
                                                (temporary!(
                                                    __tmp_27 = Rc::new(RefCell::new(
                                                        kDefaultDCValues_60.with(|v| v.decay())
                                                    ))
                                                ))
                                                .bind_parameter_object(),
                                                (temporary!(
                                                    __tmp_28 = Rc::new(RefCell::new(
                                                        (kDefaultDCValues_60.with(|v| v.decay()))
                                                            .to_end()
                                                    ))
                                                ))
                                                .bind_parameter_object(),
                                            );
                                        };
                                    } else {
                                        {
                                            Constructor::construct((__tmp_26.as_pointer()), ());
                                            let __pos: Value<RandomAccessIterator<u8>> =
                                                Rc::new(RefCell::new(CxxVector::end(
                                                    (__tmp_26.as_pointer()).bind_lvalue(),
                                                )));
                                            CxxVector::insert_iterators(
                                                (__tmp_26.as_pointer()).bind_lvalue(),
                                                ParameterObject::bind(__pos.as_pointer()),
                                                (temporary!(
                                                    __tmp_29 = Rc::new(RefCell::new(
                                                        kDefaultACValues_61.with(|v| v.decay())
                                                    ))
                                                ))
                                                .bind_parameter_object(),
                                                (temporary!(
                                                    __tmp_30 = Rc::new(RefCell::new(
                                                        (kDefaultACValues_61.with(|v| v.decay()))
                                                            .to_end()
                                                    ))
                                                ))
                                                .bind_parameter_object(),
                                            );
                                        };
                                    }
                                );
                                brunsli_PermutationCoder::Init(
                                    LvalueRef::bind(field_ptr!(js, p)),
                                    ParameterObject::bind(__tmp_26.as_pointer()),
                                )
                            })
                        };
                        field!(js, stage).write(
                            brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_MAX_LEN,
                        );
                    }
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_MAX_LEN
                        as i32) =>
                {
                    if !({ BrunsliBitReaderCanRead_134((br).clone(), 4_usize) }) {
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    let __rhs = ((({ BrunsliBitReaderRead_126((br).clone(), 4_u32) })
                        .wrapping_add(1_u32)) as usize);
                    field!(js, max_len).write(__rhs);
                    field!(js, total_count).write(0_usize);
                    field!(js, max_count).write(
                        (if js.with(|__s| __s.is_dc_table) {
                            kJpegDCAlphabetSize_9.with(|rc| *rc.borrow())
                        } else {
                            kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow())
                        } as usize),
                    );
                    field!(js, space).write(
                        ((((1_u32 << kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())) as u32)
                            .wrapping_sub(
                                (1_u32
                                    << ((kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())
                                        as usize)
                                        .wrapping_sub(js.with(|__s| __s.max_len)))),
                            )) as usize),
                    );
                    field!(js, i).write(1_usize);
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_COUNT);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_COUNT
                        as i32) =>
                {
                    let mut huff: Ptr<brunsli_JPEGHuffmanCode> =
                        (CxxVector::back((field_ptr!(jpg, huffman_code)).bind_lvalue()));
                    if ({ js.with(|__s| __s.i) } <= { js.with(|__s| __s.max_len) }) {
                        let mut shift: usize = (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow())
                            as usize)
                            .wrapping_sub(js.with(|__s| __s.i));
                        let mut count_limit: usize = (({
                            temporary!(__tmp_32: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_34: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (match (
                                temporary!(
                                    __tmp_32 = Rc::new(RefCell::new(
                                        ((js.with(|__s| __s.max_count))
                                            .wrapping_sub(js.with(|__s| __s.total_count))
                                            as u64)
                                    ))
                                ),
                                temporary!(
                                    __tmp_34 = Rc::new(RefCell::new(
                                        (({ js.with(|__s| __s.space) } >> { shift }) as u64)
                                    ))
                                ),
                            ) {
                                (__tmp_31, __tmp_33) => {
                                    if LessThanComparable::is_less(
                                        ((__tmp_33).clone()).clone().bind_lvalue_const(),
                                        ((__tmp_31).clone()).clone().bind_lvalue_const(),
                                    ) {
                                        ((__tmp_33).clone())
                                    } else {
                                        ((__tmp_31).clone())
                                    }
                                }
                            }
                            .read())
                        }) as usize);
                        if (count_limit > 0_usize) {
                            let mut nbits: i32 =
                                (({ Log2FloorNonZero_74((count_limit as u32)) }) + 1);
                            if !({ BrunsliBitReaderCanRead_134((br).clone(), (nbits as usize)) }) {
                                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                            }
                            let mut count: usize =
                                (({ BrunsliBitReaderRead_126((br).clone(), (nbits as u32)) })
                                    as usize);
                            if (count > count_limit) {
                                return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                            }
                            elem!(field_ref!(huff, counts).decay(), js.with(|__s| __s.i))
                                .write((count as i32));
                            field!(js, total_count)
                                .write({ (js.with(|__s| __s.total_count)).wrapping_add(count) });
                            field!(js, space).write({
                                (js.with(|__s| __s.space))
                                    .wrapping_sub((count).wrapping_mul((1_usize << shift)))
                            });
                        }
                        field!(js, i).with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        continue 'loop_;
                    }
                    elem!(field_ref!(huff, counts).decay(), js.with(|__s| __s.max_len)).with_mut(
                        |__v| {
                            __v.prefix_inc();
                        },
                    );
                    field!(js, i).write(0_usize);
                    field!(js, stage).write(
                        brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_PERMUTATION,
                    );
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_PERMUTATION
                        as i32) =>
                {
                    let mut huff: Ptr<brunsli_JPEGHuffmanCode> =
                        (CxxVector::back((field_ptr!(jpg, huffman_code)).bind_lvalue()));
                    if ({ js.with(|__s| __s.i) } < { js.with(|__s| __s.total_count) }) {
                        let mut nbits: i32 = ({
                            brunsli_PermutationCoder::num_bits(LvalueRef::bind(field_ptr!(js, p)))
                        });
                        if !({
                            DecodeLimitedVarint_145(
                                (field_ptr!(js, varint)),
                                (br).clone(),
                                (((nbits + 1) >> 1_u32) as usize),
                            )
                        }) {
                            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                        }
                        let value: Value<u8> = Rc::new(RefCell::new(0_u8));
                        if !({
                            brunsli_PermutationCoder::Remove(
                                LvalueRef::bind(field_ptr!(js, p)),
                                js.with(|__s| __s.varint.value),
                                (value.as_pointer()),
                            )
                        }) {
                            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                        }
                        elem!(field_ref!(huff, values).decay(), js.with(|__s| __s.i))
                            .write({ ((*value.borrow()) as i32) });
                        field!(js, i).with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        continue 'loop_;
                    }
                    elem!(
                        field_ref!(huff, values).decay(),
                        js.with(|__s| __s.total_count)
                    )
                    .write(kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow()));
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE);
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_JpegInternalsState_Stage_HUFFMAN_UPDATE as i32) =>
                {
                    if CxxVector::back((field_ptr!(jpg, huffman_code)).bind_lvalue())
                        .with(|__s| __s.is_last)
                    {
                        field!(js, terminal_huffman_code_count).with_mut(|__v| __v.postfix_inc());
                    }
                    if (js.with(|__s| __s.is_known_last_huffman_code) != 0) {
                        ({ brunsli_PermutationCoder::Clear(LvalueRef::bind(field_ptr!(js, p))) });
                        return brunsli_BrunsliStatus_BRUNSLI_OK;
                    }
                    if ({ CxxVector::size((field_ptr!(jpg, huffman_code)).bind_lvalue_const()) }
                        >= { (kMaxDHTMarkers_10.with(|rc| *rc.borrow()) as usize) })
                    {
                        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                    }
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST);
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
pub fn DecodeScanInfo_151(
    mut state: Ptr<brunsli_internal_dec_State>,
    jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let jpg: Value<Ptr<brunsli_JPEGData>> = Rc::new(RefCell::new(jpg));
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let js: Ptr<brunsli_internal_dec_JpegInternalsState> = field_ptr!(s, internals);
    let mut br: Ptr<brunsli_BrunsliBitReader> = (field_ptr!(js, br));
    let maybe_add_zero_run: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            let js: Ptr<brunsli_internal_dec_JpegInternalsState> = (js).clone();
            let jpg: Value<Ptr<brunsli_JPEGData>> = Rc::new(RefCell::new((*jpg.borrow()).clone()));
        },
        || {
            if (js.with(|__s| __s.last_num) > 0) {
                let info: Value<brunsli_JPEGScanInfo_ExtraZeroRunInfo> = Rc::new(RefCell::new(
                    <brunsli_JPEGScanInfo_ExtraZeroRunInfo>::default(),
                ));
                (*info.borrow_mut()).block_idx = js.with(|__s| __s.last_block_idx);
                (*info.borrow_mut()).num_extra_zero_runs = js.with(|__s| __s.last_num);
                CxxVector::push_back(
                    (field_ptr!(
                        CxxVector::element(
                            ({ field_ptr!((*jpg.borrow()), scan_info) }).bind_lvalue(),
                            (js.with(|__s| __s.i))
                        ),
                        extra_zero_runs
                    ))
                    .bind_lvalue(),
                    (info.as_pointer()).bind_lvalue_const(),
                );
                field!(js, last_num).write(0);
            }
        }
    )));
    'loop_: while true {
        'switch: {
            match { ( js.with(|__s| __s . stage ) as i32 )  } { __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON as i32 )  => { { let mut si : Ptr< brunsli_JPEGScanInfo > = ( CxxVector::element(({ field_ptr!((*jpg.borrow()) , scan_info)  }).bind_lvalue(), (js.with(|__s| __s . i ) )) ) ;
;
;
if ! ( ( { BrunsliBitReaderCanRead_134 ( (br ).clone() , 22_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 6_u32 , ) } ) as i32 ) ;
field!(si , Ss) .write( __rhs ) ;
let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 6_u32 , ) } ) as i32 ) ;
field!(si , Se) .write( __rhs ) ;
let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 4_u32 , ) } ) as i32 ) ;
field!(si , Ah) .write( __rhs ) ;
let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 4_u32 , ) } ) as i32 ) ;
field!(si , Al) .write( __rhs ) ;
let __rhs = ( ( ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 2_u32 , ) } ) ) . wrapping_add ( 1_u32 ) ) as usize ) ;
field!(si , num_components) .write( __rhs ) ;
field!(js, j) .write( 0_usize ) ;
field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMPONENT ) ;
continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMPONENT as i32 )  => { { let mut si : Ptr< brunsli_JPEGScanInfo > = ( CxxVector::element(({ field_ptr!((*jpg.borrow()) , scan_info)  }).bind_lvalue(), (js.with(|__s| __s . i ) )) ) ;
;
;
if ({ js.with(|__s| __s . j )  } < { si .with(|__s| __s . num_components )  }) { if ! ( ( { BrunsliBitReaderCanRead_134 ( (br ).clone() , 6_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 2_u32 , ) } ) as u8 ) ;
field!(elem!(field_ref!(si , components).decay() , js.with(|__s| __s . j ) ), comp_idx) .write( __rhs ) ;
let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 2_u32 , ) } ) as i32 ) ;
field!(elem!(field_ref!(si , components).decay() , js.with(|__s| __s . j ) ), dc_tbl_idx) .write( __rhs ) ;
let __rhs = ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 2_u32 , ) } ) as i32 ) ;
field!(elem!(field_ref!(si , components).decay() , js.with(|__s| __s . j ) ), ac_tbl_idx) .write( __rhs ) ;
field!(js, j) .with_mut(|__v| __v. postfix_inc ()) ;
} else { field!(js, last_block_idx) .write( - 1_i32 ) ;
field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION ) ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION as i32 )  => { { if ! ( ( { BrunsliBitReaderCanRead_134 ( (br ).clone() , 1_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} if ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 1_u32 , ) } ) != 0 ) { field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_DATA ) ;
} else { field!(js, last_block_idx) .write( 0 ) ;
field!(js, last_num) .write( 0 ) ;
field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION ) ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_DATA as i32 )  => { { let mut si : Ptr< brunsli_JPEGScanInfo > = ( CxxVector::element(({ field_ptr!((*jpg.borrow()) , scan_info)  }).bind_lvalue(), (js.with(|__s| __s . i ) )) ) ;
;
;
if ! ( ( { DecodeVarint_144 ( ( field_ptr!(js , varint) ) , (br ).clone() , 28_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let block_idx : Value<i32 > = Rc::new(RefCell::new(( ({ js.with(|__s| __s . last_block_idx )  } + { ( js.with(|__s| __s . varint . value ) as i32 )  }) + 1 ) )) ;
;
;
CxxVector::emplace_back((field_ptr!(si , reset_points) ).bind_lvalue(), { (*block_idx.borrow())  }); ;
field!(js, last_block_idx) .write( { (*block_idx.borrow())  } ) ;
if ( js.with(|__s| __s . last_block_idx ) > ( ( 1 << 30 ) ) ) { return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN ;
} field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_RESET_POINT_CONTINUATION ) ;
continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION as i32 )  => { { if ! ( ( { BrunsliBitReaderCanRead_134 ( (br ).clone() , 1_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} if ( ( { BrunsliBitReaderRead_126 ( (br ).clone() , 1_u32 , ) } ) != 0 ) { field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_DATA ) ;
} else { ( { (*maybe_add_zero_run.borrow()) .call ( ) } ) ;
field!(js, i) .with_mut(|__v| { __v. prefix_inc (); }) ;
if ({ js.with(|__s| __s . i )  } < { js.with(|__s| __s . num_scans )  }) { field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON ) ;
continue 'loop_ ;
} return brunsli_BrunsliStatus_BRUNSLI_OK ;
} continue 'loop_ ;
} }, __v if __v == ( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_DATA as i32 )  => { { if ! ( ( { DecodeVarint_144 ( ( field_ptr!(js , varint) ) , (br ).clone() , 28_usize , ) } ) ) { return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
} let mut block_idx : i32 = ({ js.with(|__s| __s . last_block_idx )  } + { ( js.with(|__s| __s . varint . value ) as i32 )  }) ;
;
;
if ({ block_idx  } > { js.with(|__s| __s . last_block_idx )  }) { ( { (*maybe_add_zero_run.borrow()) .call ( ) } ) ;
} field!(js, last_num) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(js, last_block_idx) .write( block_idx ) ;
if ( js.with(|__s| __s . last_block_idx ) > ( ( 1 << 30 ) ) ) { return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN ;
} field!(js, stage) .write( brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_ZERO_RUN_CONTINUATION ) ;
continue 'loop_ ;
} }, _ => { return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR ;
}, }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn DecodeCoeffOrder_152(
    mut order: Ptr<u32>,
    mut br: Ptr<brunsli_BitSource>,
    mut in_: Ptr<brunsli_WordSource>,
) -> bool {
    let lehmer: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u32; 64])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                if !(({
                    brunsli_BitSource::ReadBits(LvalueRef::bind((br).clone()), 1, (in_).clone())
                }) != 0)
                {
                    break 'for_body;
                }
                let mut start: i32 = if (i > 0) { i } else { 1 };
                let mut end: i32 = (i + kSpan_153.with(|rc| *rc.borrow()));
                {
                    let mut j: i32 = start;
                    'loop_: while (j < end) {
                        'for_body: {
                            let mut v: u32 = 0_u32;
                            'loop_: while (v <= (kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32)) {
                                let mut bits: u32 = ({
                                    brunsli_BitSource::ReadBits(
                                        LvalueRef::bind((br).clone()),
                                        3,
                                        (in_).clone(),
                                    )
                                });
                                v = { (v).wrapping_add(bits) };
                                if (bits < 7_u32) {
                                    break;
                                }
                            }
                            if (v > (kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32)) {
                                return false;
                            }
                            (*lehmer.borrow_mut())[(j) as usize] = v;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i += kSpan_153.with(|rc| *rc.borrow());
        }
    }
    let mut end: i32 = (kDCTBlockSize_3.with(|rc| *rc.borrow()) - 1);
    'loop_: while (end >= 1) && ((*lehmer.borrow())[(end) as usize] == 0_u32) {
        end.prefix_dec();
    }
    if ((*lehmer.borrow())[(end) as usize] == 1_u32) {
        return false;
    }
    {
        let mut i: i32 = 1;
        'loop_: while (i <= end) {
            'for_body: {
                if ((*lehmer.borrow())[(i) as usize] == 0_u32) {
                    return false;
                }
                (*lehmer.borrow_mut())[(i) as usize].prefix_dec();
            }
            i.prefix_inc();
        }
    }
    if !({
        DecodeLehmerCode_113(
            lehmer.decay(),
            (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),
            (order).clone(),
        )
    }) {
        return false;
    }
    {
        let mut k: i32 = 0;
        'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                elem!(order, k).write(
                    ({
                        let __idx0 = (elem!(order, k).read()) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    }),
                );
            }
            k.prefix_inc();
        }
    }
    return true;
}
pub fn DecodeNumNonzeros_154(
    mut p: Ptr<brunsli_Prob>,
    mut ac: Ptr<brunsli_BinaryArithmeticDecoder>,
    mut in_: Ptr<brunsli_WordSource>,
) -> usize {
    let mut bst: Ptr<brunsli_Prob> = p.offset(-((1) as isize));
    let mut ctx: usize = 1_usize;
    {
        let mut b: usize = 0_usize;
        'loop_: while (b < kNumNonZeroBits_84.with(|rc| *rc.borrow())) {
            'for_body: {
                let mut bit: i32 = ({
                    brunsli_BinaryArithmeticDecoder::ReadBit(
                        LvalueRef::bind((ac).clone()),
                        (({ brunsli_Prob::get_proba(LvalueRef::bind(bst.offset((ctx) as isize))) })
                            as i32),
                        (in_).clone(),
                    )
                });
                ({ brunsli_Prob::Add(LvalueRef::bind(bst.offset((ctx) as isize)), bit) });
                ctx = ((2_usize).wrapping_mul(ctx)).wrapping_add((bit as usize));
            }
            b.prefix_inc();
        }
    }
    let mut val: usize =
        (ctx).wrapping_sub(((1_u32 << kNumNonZeroBits_84.with(|rc| *rc.borrow())) as usize));
    if !(val <= kNumNonZeroTreeSize_85.with(|rc| *rc.borrow())) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                593,
                Ptr::<i8>::from_string_literal(b"DecodeNumNonzeros"),
            )
        });
        'loop_: while true {}
    };
    return val;
}
pub fn EnsureSubdecodersInitialized_155(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut in_: Ptr<brunsli_WordSource>,
) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    if !(s.with(|__s| __s.subdecoders_initialized)) {
        ({ brunsli_ANSDecoder::Init(LvalueRef::bind(field_ptr!(s, ans_decoder)), (in_).clone()) });
        ({ brunsli_BitSource::Init(LvalueRef::bind(field_ptr!(s, bit_reader)), (in_).clone()) });
        ({
            brunsli_BinaryArithmeticDecoder::Init(
                LvalueRef::bind(field_ptr!(s, arith_decoder)),
                (in_).clone(),
            )
        });
        field!(s, subdecoders_initialized).write(true);
    }
}
pub fn FinalizeSubdecoders_156(mut state: Ptr<brunsli_internal_dec_State>) -> bool {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    if !({ brunsli_ANSDecoder::CheckCRC(LvalueRef::bind(field_ptr!(s, ans_decoder))) }) {
        return false;
    }
    if !({ brunsli_BitSource::Finish(LvalueRef::bind(field_ptr!(s, bit_reader))) }) {
        return false;
    }
    field!(s, subdecoders_initialized).write(false);
    return true;
}
pub fn DecodeDC_157(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut in_: Ptr<brunsli_WordSource>,
) -> brunsli_BrunsliStatus {
    let meta: Ptr<CxxVector<brunsli_internal_dec_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    let mut mcu_rows: i32 = ({
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.height_in_blocks)
    } / {
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.v_samp)
    });
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let ac_dc_state: Ptr<brunsli_internal_dec_AcDcState> = field_ptr!(s, ac_dc);
    let comps: Ptr<CxxVector<brunsli_ComponentStateDC>> = field_ptr!(ac_dc_state, dc);
    if CxxVector::empty(((comps).clone()).bind_lvalue_const()) {
        CxxVector::resize(((comps).clone()).bind_lvalue(), (num_components));
        {
            let mut c: usize = 0_usize;
            'loop_: while (c < num_components) {
                'for_body: {
                    ({
                        brunsli_ComponentStateDC::SetWidth(
                            LvalueRef::bind(CxxVector::element(
                                ((comps).clone()).bind_lvalue(),
                                (c),
                            )),
                            CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (c))
                                .with(|__s| __s.width_in_blocks),
                        )
                    });
                }
                c.prefix_inc();
            }
        }
    }
    if !({ brunsli_WordSource::CanRead(LvalueRef::bind((in_).clone()), 5_usize) }) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    ({ EnsureSubdecodersInitialized_155((state).clone(), (in_).clone()) });
    let ans: Value<brunsli_ANSDecoder> = Rc::new(RefCell::new(s.with(|__s| __s.ans_decoder)));
    let br: Value<brunsli_BitSource> = Rc::new(RefCell::new(s.with(|__s| __s.bit_reader)));
    let ac: Value<brunsli_BinaryArithmeticDecoder> =
        Rc::new(RefCell::new(s.with(|__s| __s.arith_decoder)));
    {
        let mut mcu_y: i32 = ac_dc_state.with(|__s| __s.next_mcu_y);
        'loop_: while (mcu_y < mcu_rows) {
            'for_body: {
                {
                    let mut i: usize = ac_dc_state.with(|__s| __s.next_component);
                    'loop_: while (i < num_components) {
                        'for_body: {
                            let mut c: Ptr<brunsli_ComponentStateDC> =
                                (CxxVector::element(((comps).clone()).bind_lvalue(), (i)));
                            let m: Ptr<brunsli_internal_dec_ComponentMeta> =
                                CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                            let mut context_map: Ptr<u8> =
                                state.with(|__s| __s.context_map.clone()).offset(
                                    ((i).wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow())))
                                        as isize,
                                );
                            let mut ac_stride: i32 = (m.with(|__s| __s.ac_stride) as i32);
                            let mut b_stride: usize = (m.with(|__s| __s.b_stride) as usize);
                            let mut width: i32 = m.with(|__s| __s.width_in_blocks);
                            let mut y: i32 = ({ ({ mcu_y } * { m.with(|__s| __s.v_samp) }) } + {
                                ac_dc_state.with(|__s| __s.next_iy)
                            });
                            let mut prev_sgn: Ptr<i32> = (CxxVector::element(
                                (field_ptr!(c, prev_sign)).bind_lvalue(),
                                (1_usize),
                            ));
                            let mut prev_abs: Ptr<i32> = (CxxVector::element(
                                (field_ptr!(c, prev_abs_coeff)).bind_lvalue(),
                                (2_usize),
                            ));
                            {
                                let mut iy: i32 = ac_dc_state.with(|__s| __s.next_iy);
                                'loop_: while ({ iy } < { m.with(|__s| __s.v_samp) }) {
                                    'for_body: {
                                        let mut coeffs: Ptr<i16> = m
                                            .with(|__s| __s.ac_coeffs.clone())
                                            .offset((y * ac_stride) as isize)
                                            .offset(
                                                ({ ac_dc_state.with(|__s| __s.next_x) } * {
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow())
                                                })
                                                    as isize,
                                            );
                                        let mut block_state: Ptr<u8> = m
                                            .with(|__s| __s.block_state.clone())
                                            .offset(((y as usize).wrapping_mul(b_stride)) as isize)
                                            .offset((ac_dc_state.with(|__s| __s.next_x)) as isize);
                                        {
                                            let mut x: i32 = ac_dc_state.with(|__s| __s.next_x);
                                            'loop_: while (x < width) {
                                                'for_body: {
                                                    if ((!({
                                                        brunsli_WordSource::CanRead(
                                                            LvalueRef::bind((in_).clone()),
                                                            6_usize,
                                                        )
                                                    })
                                                        as i64)
                                                        != 0)
                                                    {
                                                        field!(ac_dc_state, next_mcu_y)
                                                            .write(mcu_y);
                                                        field!(ac_dc_state, next_component)
                                                            .write(i);
                                                        field!(ac_dc_state, next_iy).write(iy);
                                                        field!(ac_dc_state, next_x).write(x);
                                                        field!(s, ans_decoder)
                                                            .write({ (*ans.borrow()) });
                                                        field!(s, bit_reader)
                                                            .write({ (*br.borrow()) });
                                                        field!(s, arith_decoder)
                                                            .write({ (*ac.borrow()) });
                                                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
                                                    }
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
                                                    let mut is_empty_p: Ptr<brunsli_Prob> =
                                                        (CxxVector::element(
                                                            (field_ptr!(c, is_empty_block_prob))
                                                                .bind_lvalue(),
                                                            (is_empty_ctx as usize),
                                                        ));
                                                    let mut is_empty_block: bool = !(({
                                                        brunsli_BinaryArithmeticDecoder::ReadBit(
                                                            LvalueRef::bind(ac.as_pointer()),
                                                            (({
                                                                brunsli_Prob::get_proba(
                                                                    LvalueRef::bind(
                                                                        (is_empty_p).clone(),
                                                                    ),
                                                                )
                                                            })
                                                                as i32),
                                                            (in_).clone(),
                                                        )
                                                    }) != 0);
                                                    ({
                                                        brunsli_Prob::Add(
                                                            LvalueRef::bind((is_empty_p).clone()),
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
                                                    let mut abs_val: i32 = 0;
                                                    let mut sign: i32 = 0;
                                                    if !(is_empty_block) {
                                                        let mut p_is_zero: Ptr<brunsli_Prob> =
                                                            (field_ptr!(c, is_zero_prob));
                                                        let mut is_zero: i32 = ({
                                                            brunsli_BinaryArithmeticDecoder::ReadBit(
                                                                LvalueRef::bind(ac.as_pointer()),
                                                                (({
                                                                    brunsli_Prob::get_proba(
                                                                        LvalueRef::bind(
                                                                            (p_is_zero).clone(),
                                                                        ),
                                                                    )
                                                                })
                                                                    as i32),
                                                                (in_).clone(),
                                                            )
                                                        });
                                                        ({
                                                            brunsli_Prob::Add(
                                                                LvalueRef::bind(
                                                                    (p_is_zero).clone(),
                                                                ),
                                                                is_zero,
                                                            )
                                                        });
                                                        if !(is_zero != 0) {
                                                            let mut avg_ctx: i32 = ({
                                                                WeightedAverageContextDC_97(
                                                                    (prev_abs).clone(),
                                                                    x,
                                                                )
                                                            });
                                                            let mut sign_ctx: i32 =
                                                                (((elem!(prev_sgn, x).read()) * 3)
                                                                    + (elem!(prev_sgn, (x - 1))
                                                                        .read()));
                                                            let mut sign_p: Ptr<brunsli_Prob> =
                                                                (CxxVector::element(
                                                                    (field_ptr!(c, sign_prob))
                                                                        .bind_lvalue(),
                                                                    (sign_ctx as usize),
                                                                ));
                                                            sign = ({
                                                                brunsli_BinaryArithmeticDecoder :: ReadBit ( LvalueRef::bind(ac .as_pointer() ) , ( ( { brunsli_Prob :: get_proba ( LvalueRef::bind((sign_p ).clone()) , ) } ) as i32 ) , (in_ ).clone() , )
                                                            });
                                                            ({
                                                                brunsli_Prob::Add(
                                                                    LvalueRef::bind(
                                                                        (sign_p).clone(),
                                                                    ),
                                                                    sign,
                                                                )
                                                            });
                                                            let mut entropy_ix: i32 =
                                                                ((elem!(context_map, avg_ctx)
                                                                    .read())
                                                                    as i32);
                                                            let mut code: i32 = ({
                                                                brunsli_ANSDecoder::ReadSymbol(
                                                                    LvalueRef::bind(
                                                                        ans.as_pointer(),
                                                                    ),
                                                                    LvalueRef::bind(
                                                                        state
                                                                            .with(|__s| {
                                                                                __s.entropy_codes
                                                                                    .clone()
                                                                            })
                                                                            .offset(
                                                                                (entropy_ix)
                                                                                    as isize,
                                                                            ),
                                                                    ),
                                                                    (in_).clone(),
                                                                )
                                                            });
                                                            if (code
                                                                < kNumDirectCodes_135
                                                                    .with(|rc| *rc.borrow()))
                                                            {
                                                                abs_val = (code + 1);
                                                            } else {
                                                                let mut nbits: i32 = (code
                                                                    - kNumDirectCodes_135
                                                                        .with(|rc| *rc.borrow()));
                                                                let mut p_first_extra_bit: Ptr<
                                                                    brunsli_Prob,
                                                                > = (CxxVector::element(
                                                                    (field_ptr!(
                                                                        c,
                                                                        first_extra_bit_prob
                                                                    ))
                                                                    .bind_lvalue(),
                                                                    (nbits as usize),
                                                                ));
                                                                let mut first_extra_bit: i32 = ({
                                                                    brunsli_BinaryArithmeticDecoder :: ReadBit ( LvalueRef::bind(ac .as_pointer() ) , ( ( { brunsli_Prob :: get_proba ( LvalueRef::bind((p_first_extra_bit ).clone()) , ) } ) as i32 ) , (in_ ).clone() , )
                                                                });
                                                                ({
                                                                    brunsli_Prob::Add(
                                                                        LvalueRef::bind(
                                                                            (p_first_extra_bit)
                                                                                .clone(),
                                                                        ),
                                                                        first_extra_bit,
                                                                    )
                                                                });
                                                                let mut extra_bits_val: i32 =
                                                                    (first_extra_bit << nbits);
                                                                if (nbits > 0) {
                                                                    extra_bits_val |= (({
                                                                        brunsli_BitSource::ReadBits(
                                                                            LvalueRef::bind(
                                                                                br.as_pointer(),
                                                                            ),
                                                                            nbits,
                                                                            (in_).clone(),
                                                                        )
                                                                    })
                                                                        as i32);
                                                                }
                                                                abs_val = (((kNumDirectCodes_135
                                                                    .with(|rc| *rc.borrow())
                                                                    - 1)
                                                                    + (2 << nbits))
                                                                    + extra_bits_val);
                                                            }
                                                        }
                                                    }
                                                    elem!(prev_abs, x).write(abs_val);
                                                    elem!(prev_sgn, x).write(if (abs_val != 0) {
                                                        (sign + 1)
                                                    } else {
                                                        0
                                                    });
                                                    let __rhs = (({ ((1 - (2 * sign)) * abs_val) }
                                                        + {
                                                            ({
                                                                PredictWithAdaptiveMedian_115(
                                                                    (coeffs).clone(),
                                                                    x,
                                                                    y,
                                                                    ac_stride,
                                                                )
                                                            })
                                                        })
                                                        as i16);
                                                    elem!(coeffs, 0).write(__rhs);
                                                    block_state.postfix_inc();
                                                    coeffs +=
                                                        kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                }
                                                x.prefix_inc();
                                            }
                                        }
                                        field!(ac_dc_state, next_x).write(0);
                                    }
                                    {
                                        iy.prefix_inc();
                                        y.prefix_inc()
                                    };
                                }
                            }
                            field!(ac_dc_state, next_iy).write(0);
                        }
                        i.prefix_inc();
                    }
                }
                field!(ac_dc_state, next_component).write(0_usize);
            }
            mcu_y.prefix_inc();
        }
    }
    field!(ac_dc_state, next_mcu_y).write(0);
    field!(ac_dc_state, next_component).write(0_usize);
    field!(ac_dc_state, next_iy).write(0);
    field!(ac_dc_state, next_x).write(0);
    CxxVector::clear(((comps).clone()).bind_lvalue());
    CxxVector::shrink_to_fit(((comps).clone()).bind_lvalue());
    field!(s, ans_decoder).write({ (*ans.borrow()) });
    field!(s, bit_reader).write({ (*br.borrow()) });
    field!(s, arith_decoder).write({ (*ac.borrow()) });
    if !({ FinalizeSubdecoders_156((state).clone()) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn DecodeEmptyAcBlock_158(mut prev_sgn: Ptr<i32>, mut prev_abs: Ptr<i32>) {
    {
        let mut k: i32 = 1;
        'loop_: while (k < kDCTBlockSize_3.with(|rc| *rc.borrow())) {
            'for_body: {
                elem!(prev_sgn, k).write(0);
                elem!(prev_abs, k).write(0);
            }
            k.prefix_inc();
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(184)]
pub struct brunsli_AcBlockCookie {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub prev_num_nonzeros: Ptr<u8>,
    #[offset(16)]
    #[byte_size(8)]
    pub prev_sgn: Ptr<i32>,
    #[offset(24)]
    #[byte_size(8)]
    pub prev_abs: Ptr<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pub num_nonzero_prob: Ptr<brunsli_Prob>,
    #[offset(40)]
    #[byte_size(8)]
    pub ac: Ptr<brunsli_BinaryArithmeticDecoder>,
    #[offset(48)]
    #[byte_size(8)]
    pub in_: Ptr<brunsli_WordSource>,
    #[offset(56)]
    #[byte_size(8)]
    pub ans: Ptr<brunsli_ANSDecoder>,
    #[offset(64)]
    #[byte_size(8)]
    pub br: Ptr<brunsli_BitSource>,
    #[offset(72)]
    #[byte_size(8)]
    pub coeffs: Ptr<i16>,
    #[offset(80)]
    #[byte_size(8)]
    pub prev_row_coeffs: Ptr<i16>,
    #[offset(88)]
    #[byte_size(8)]
    pub prev_col_coeffs: Ptr<i16>,
    #[offset(96)]
    #[byte_size(8)]
    pub is_zero_prob: Ptr<brunsli_Prob>,
    #[offset(104)]
    #[byte_size(8)]
    pub order: Ptr<u32>,
    #[offset(112)]
    #[byte_size(8)]
    pub context_modes: Ptr<u8>,
    #[offset(120)]
    #[byte_size(8)]
    pub mult_col: Ptr<i32>,
    #[offset(128)]
    #[byte_size(8)]
    pub mult_row: Ptr<i32>,
    #[offset(136)]
    pub prev_row_delta: i32,
    #[offset(144)]
    #[byte_size(8)]
    pub sign_prob: Ptr<brunsli_Prob>,
    #[offset(152)]
    pub context_bits: usize,
    #[offset(160)]
    #[byte_size(8)]
    pub context_map: Ptr<u8>,
    #[offset(168)]
    #[byte_size(8)]
    pub entropy_codes: Ptr<brunsli_ANSDecodingData>,
    #[offset(176)]
    #[byte_size(8)]
    pub first_extra_bit_prob: Ptr<brunsli_Prob>,
}
pub fn DecodeAcBlock_159(cookie: LvalueRef<Const<brunsli_AcBlockCookie>>) -> usize {
    let cookie = cookie.as_pointer();
    let mut c: brunsli_AcBlockCookie = cookie.read();
    let ac: Value<brunsli_BinaryArithmeticDecoder> =
        Rc::new(RefCell::new((*c.ac.upgrade().deref())));
    let mut in_: Ptr<brunsli_WordSource> = (c.in_).clone();
    let ans: Value<brunsli_ANSDecoder> = Rc::new(RefCell::new((*c.ans.upgrade().deref())));
    let br: Value<brunsli_BitSource> = Rc::new(RefCell::new((*c.br.upgrade().deref())));
    let mut num_nonzeros: usize = 0_usize;
    let mut nonzero_ctx: u8 = ({ NumNonzerosContext_104((c.prev_num_nonzeros).clone(), c.x, c.y) });
    let mut last_nz: usize = ({
        DecodeNumNonzeros_154(
            c.num_nonzero_prob.offset(
                ((kNumNonZeroTreeSize_85.with(|rc| *rc.borrow()))
                    .wrapping_mul((nonzero_ctx as usize))) as isize,
            ),
            (ac.as_pointer()),
            (in_).clone(),
        )
    });
    {
        let mut k: usize = (last_nz).wrapping_add(1_usize);
        'loop_: while (k < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
            'for_body: {
                elem!(c.prev_sgn, k).write(0);
                elem!(c.prev_abs, k).write(0);
            }
            k.prefix_inc();
        }
    }
    {
        let mut k: usize = last_nz;
        'loop_: while (k > 0_usize) {
            'for_body: {
                let mut is_zero: i32 = 0;
                if (k < last_nz) {
                    let mut bucket: usize = (({
                        let __idx0 = ((num_nonzeros).wrapping_sub(1_usize)) as usize;
                        kNonzeroBuckets_89.with(|rc| rc.borrow()[__idx0])
                    }) as usize);
                    let mut is_zero_ctx: usize = ((bucket)
                        .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)))
                    .wrapping_add(k);
                    let p: Ptr<brunsli_Prob> = c.is_zero_prob.offset((is_zero_ctx) as isize);
                    is_zero = ({
                        brunsli_BinaryArithmeticDecoder::ReadBit(
                            LvalueRef::bind(ac.as_pointer()),
                            (({ brunsli_Prob::get_proba(LvalueRef::bind((p).clone())) }) as i32),
                            (in_).clone(),
                        )
                    });
                    ({ brunsli_Prob::Add(LvalueRef::bind((p).clone()), is_zero) });
                }
                let mut abs_val: i32 = 0;
                let mut sign: i32 = 1;
                let mut k_nat: i32 = ((elem!(c.order, k).read()) as i32);
                if !(is_zero != 0) {
                    let mut context_type: usize = ((elem!(c.context_modes, k_nat).read()) as usize);
                    let avg_ctx: Value<usize> = Rc::new(RefCell::new(0_usize));
                    let sign_ctx: Value<usize> =
                        Rc::new(RefCell::new(kMaxAverageContext_82.with(|rc| *rc.borrow())));
                    if ((context_type & 1_usize) != 0) && (c.y > 0) {
                        let mut offset: usize = ((k_nat & 7) as usize);
                        ({
                            ACPredictContextRow_103(
                                c.prev_row_coeffs.offset((offset) as isize),
                                c.coeffs.offset((offset) as isize),
                                c.mult_col.offset(((offset).wrapping_mul(8_usize)) as isize),
                                (avg_ctx.as_pointer()),
                                (sign_ctx.as_pointer()),
                            )
                        });
                    } else if ((context_type & 2_usize) != 0) && (c.x > 0) {
                        let mut offset: usize = ((k_nat & !7) as usize);
                        ({
                            ACPredictContextCol_102(
                                c.prev_col_coeffs.offset((offset) as isize),
                                c.coeffs.offset((offset) as isize),
                                c.mult_row.offset((offset) as isize),
                                (avg_ctx.as_pointer()),
                                (sign_ctx.as_pointer()),
                            )
                        });
                    } else if !(context_type != 0) {
                        let __rhs = (({
                            WeightedAverageContext_98(
                                c.prev_abs.offset((k) as isize),
                                c.prev_row_delta,
                            )
                        }) as usize);
                        (*avg_ctx.borrow_mut()) = __rhs;
                        (*sign_ctx.borrow_mut()) = (({ ((elem!(c.prev_sgn, k).read()) * 3) } + {
                            (elem!(
                                c.prev_sgn,
                                ((k as i32) - kDCTBlockSize_3.with(|rc| *rc.borrow()))
                            )
                            .read())
                        }) as usize);
                    }
                    (*sign_ctx.borrow_mut()) = {
                        ((*sign_ctx.borrow())
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)))
                        .wrapping_add(k)
                    };
                    let sign_p: Ptr<brunsli_Prob> =
                        c.sign_prob.offset((*sign_ctx.borrow()) as isize);
                    sign = ({
                        brunsli_BinaryArithmeticDecoder::ReadBit(
                            LvalueRef::bind(ac.as_pointer()),
                            (({ brunsli_Prob::get_proba(LvalueRef::bind((sign_p).clone())) })
                                as i32),
                            (in_).clone(),
                        )
                    });
                    ({ brunsli_Prob::Add(LvalueRef::bind((sign_p).clone()), sign) });
                    elem!(c.prev_sgn, k).write((sign + 1));
                    sign = (1 - (2 * sign));
                    let mut z_dens_ctx: usize =
                        (({ ZeroDensityContext_96(num_nonzeros, k, c.context_bits) }) as usize);
                    let mut histo_ix: usize = ((z_dens_ctx)
                        .wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow())))
                    .wrapping_add((*avg_ctx.borrow()));
                    let mut entropy_ix: usize = ((elem!(c.context_map, histo_ix).read()) as usize);
                    let mut code: i32 = ({
                        brunsli_ANSDecoder::ReadSymbol(
                            LvalueRef::bind(ans.as_pointer()),
                            LvalueRef::bind(c.entropy_codes.offset((entropy_ix) as isize)),
                            (in_).clone(),
                        )
                    });
                    if (code < kNumDirectCodes_135.with(|rc| *rc.borrow())) {
                        abs_val = (code + 1);
                    } else {
                        let mut nbits: i32 = (code - kNumDirectCodes_135.with(|rc| *rc.borrow()));
                        let p: Ptr<brunsli_Prob> = c.first_extra_bit_prob.offset(
                            (((k).wrapping_mul(10_usize)).wrapping_add((nbits as usize))) as isize,
                        );
                        let mut first_extra_bit: i32 = ({
                            brunsli_BinaryArithmeticDecoder::ReadBit(
                                LvalueRef::bind(ac.as_pointer()),
                                (({ brunsli_Prob::get_proba(LvalueRef::bind((p).clone())) })
                                    as i32),
                                (in_).clone(),
                            )
                        });
                        ({ brunsli_Prob::Add(LvalueRef::bind((p).clone()), first_extra_bit) });
                        let mut extra_bits_val: i32 = (first_extra_bit << nbits);
                        if (nbits > 0) {
                            extra_bits_val = {
                                ((extra_bits_val as u32)
                                    | ({
                                        brunsli_BitSource::ReadBits(
                                            LvalueRef::bind(br.as_pointer()),
                                            nbits,
                                            (in_).clone(),
                                        )
                                    })) as i32
                            };
                        }
                        abs_val = (((((kNumDirectCodes_135.with(|rc| *rc.borrow()) - 1) as u32)
                            .wrapping_add((2_u32 << nbits)))
                        .wrapping_add((extra_bits_val as u32)))
                            as i32);
                    }
                    num_nonzeros.prefix_inc();
                } else {
                    elem!(c.prev_sgn, k).write(0);
                }
                let mut coeff: i32 = (sign * abs_val);
                elem!(c.coeffs, k_nat).write((coeff as i16));
                elem!(c.prev_abs, k).write(abs_val);
            }
            k.prefix_dec();
        }
    }
    c.ans.write({ (*ans.borrow()) });
    c.br.write({ (*br.borrow()) });
    c.ac.write({ (*ac.borrow()) });
    return num_nonzeros;
}
pub fn DecodeAC_160(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut in_: Ptr<brunsli_WordSource>,
) -> brunsli_BrunsliStatus {
    let meta: Ptr<CxxVector<brunsli_internal_dec_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    let mut mcu_rows: i32 = ({
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.height_in_blocks)
    } / {
        CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (0_usize))
            .with(|__s| __s.v_samp)
    });
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let ac_dc_state: Ptr<brunsli_internal_dec_AcDcState> = field_ptr!(s, ac_dc);
    let comps: Ptr<CxxVector<brunsli_ComponentState>> = field_ptr!(ac_dc_state, ac);
    if CxxVector::empty(((comps).clone()).bind_lvalue_const()) {
        CxxVector::resize(((comps).clone()).bind_lvalue(), (num_components));
        {
            let mut c: usize = 0_usize;
            'loop_: while (c < num_components) {
                'for_body: {
                    ({
                        brunsli_ComponentState::SetWidth(
                            LvalueRef::bind(CxxVector::element(
                                ((comps).clone()).bind_lvalue(),
                                (c),
                            )),
                            CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (c))
                                .with(|__s| __s.width_in_blocks),
                        )
                    });
                    ({
                        ComputeACPredictMultipliers_109(
                            (field_ref!(
                                CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (c)),
                                quant
                            )
                            .decay()
                            .offset(0_usize)),
                            array_field_ptr!(
                                CxxVector::element(((comps).clone()).bind_lvalue(), (c)),
                                mult_row
                            ),
                            array_field_ptr!(
                                CxxVector::element(((comps).clone()).bind_lvalue(), (c)),
                                mult_col
                            ),
                        )
                    });
                }
                c.prefix_inc();
            }
        }
    }
    if !({ brunsli_WordSource::CanRead(LvalueRef::bind((in_).clone()), 5_usize) }) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    ({ EnsureSubdecodersInitialized_155((state).clone(), (in_).clone()) });
    if !(ac_dc_state.with(|__s| __s.ac_coeffs_order_decoded)) {
        'loop_: while ({ ac_dc_state.with(|__s| __s.next_component) } < { num_components }) {
            if !({ brunsli_WordSource::CanRead(LvalueRef::bind((in_).clone()), 121_usize) }) {
                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
            }
            if !({
                DecodeCoeffOrder_152(
                    array_field_ptr!(
                        CxxVector::element(
                            ((comps).clone()).bind_lvalue(),
                            (ac_dc_state.with(|__s| __s.next_component))
                        ),
                        order
                    ),
                    (field_ptr!(s, bit_reader)),
                    (in_).clone(),
                )
            }) {
                return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
            }
            field!(ac_dc_state, next_component).with_mut(|__v| __v.postfix_inc());
        }
        field!(ac_dc_state, next_component).write(0_usize);
        field!(ac_dc_state, ac_coeffs_order_decoded).write(true);
    }
    let c: Value<brunsli_AcBlockCookie> = Rc::new(RefCell::new(<brunsli_AcBlockCookie>::default()));
    (*c.borrow_mut()).ac = (field_ptr!(s, arith_decoder));
    (*c.borrow_mut()).in_ = (in_).clone();
    (*c.borrow_mut()).ans = (field_ptr!(s, ans_decoder));
    (*c.borrow_mut()).br = (field_ptr!(s, bit_reader));
    (*c.borrow_mut()).entropy_codes = state.with(|__s| __s.entropy_codes.clone());
    (*c.borrow_mut()).context_modes = kContextAlgorithm_95.with(|v| v.decay()).offset(
        (if state.with(|__s| __s.use_legacy_context_model) {
            64
        } else {
            0
        }) as isize,
    );
    {
        let mut mcu_y: i32 = ac_dc_state.with(|__s| __s.next_mcu_y);
        'loop_: while (mcu_y < mcu_rows) {
            'for_body: {
                {
                    let mut i: usize = ac_dc_state.with(|__s| __s.next_component);
                    'loop_: while (i < num_components) {
                        'for_body: {
                            let cst: Ptr<brunsli_ComponentState> =
                                CxxVector::element(((comps).clone()).bind_lvalue(), (i));
                            let __rhs =
                                CxxVector::data((field_ptr!(cst, prev_num_nonzeros)).bind_lvalue());
                            (*c.borrow_mut()).prev_num_nonzeros = __rhs;
                            (*c.borrow_mut()).num_nonzero_prob =
                                array_field_ptr!(cst, num_nonzero_prob);
                            let __rhs =
                                CxxVector::data((field_ptr!(cst, is_zero_prob)).bind_lvalue());
                            (*c.borrow_mut()).is_zero_prob = __rhs;
                            (*c.borrow_mut()).order = array_field_ptr!(cst, order);
                            (*c.borrow_mut()).mult_col = array_field_ptr!(cst, mult_col);
                            (*c.borrow_mut()).mult_row = array_field_ptr!(cst, mult_row);
                            let __rhs = CxxVector::data((field_ptr!(cst, sign_prob)).bind_lvalue());
                            (*c.borrow_mut()).sign_prob = __rhs;
                            let __rhs = CxxVector::data(
                                (field_ptr!(cst, first_extra_bit_prob)).bind_lvalue(),
                            );
                            (*c.borrow_mut()).first_extra_bit_prob = __rhs;
                            let m: Ptr<brunsli_internal_dec_ComponentMeta> =
                                CxxVector::element_const(((meta).clone()).bind_lvalue_const(), (i));
                            (*c.borrow_mut()).context_map =
                                state.with(|__s| __s.context_map.clone()).offset(
                                    ((m.with(|__s| __s.context_offset))
                                        .wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow())))
                                        as isize,
                                );
                            (*c.borrow_mut()).context_bits = m.with(|__s| __s.context_bits);
                            let mut width: i32 = m.with(|__s| __s.width_in_blocks);
                            let mut ac_stride: usize = (m.with(|__s| __s.ac_stride) as usize);
                            let mut b_stride: usize = (m.with(|__s| __s.b_stride) as usize);
                            let mut next_iy: i32 = ac_dc_state.with(|__s| __s.next_iy);
                            (*c.borrow_mut()).y =
                                ({ ({ mcu_y } * { m.with(|__s| __s.v_samp) }) } + { next_iy });
                            (*c.borrow_mut()).prev_row_delta = (((((1_u32).wrapping_sub(
                                (2_u32).wrapping_mul((({ (*c.borrow()).y } as u32) & 1_u32)),
                            ))
                            .wrapping_mul(((width + 3) as u32)))
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32)))
                                as i32);
                            {
                                let mut iy: i32 = next_iy;
                                'loop_: while ({ iy } < { m.with(|__s| __s.v_samp) }) {
                                    'for_body: {
                                        let mut next_x: i32 = ac_dc_state.with(|__s| __s.next_x);
                                        let mut block_offset: usize = ((next_x
                                            * kDCTBlockSize_3.with(|rc| *rc.borrow()))
                                            as usize);
                                        (*c.borrow_mut()).coeffs = m
                                            .with(|__s| __s.ac_coeffs.clone())
                                            .offset(
                                                (({ (*c.borrow()).y } as usize)
                                                    .wrapping_mul(ac_stride))
                                                    as isize,
                                            )
                                            .offset((block_offset) as isize);
                                        (*c.borrow_mut()).prev_row_coeffs =
                                            { (*c.borrow()).coeffs.clone() }
                                                .offset(-((ac_stride) as isize));
                                        (*c.borrow_mut()).prev_col_coeffs =
                                            { (*c.borrow()).coeffs.clone() }.offset(
                                                -((kDCTBlockSize_3.with(|rc| *rc.borrow()))
                                                    as isize),
                                            );
                                        let mut block_state: Ptr<u8> = m
                                            .with(|__s| __s.block_state.clone())
                                            .offset(
                                                (({ (*c.borrow()).y } as usize)
                                                    .wrapping_mul(b_stride))
                                                    as isize,
                                            )
                                            .offset((next_x) as isize);
                                        let __rhs = (CxxVector::element(
                                            (field_ptr!(cst, prev_sign)).bind_lvalue(),
                                            (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),
                                        ))
                                        .offset((block_offset) as isize);
                                        (*c.borrow_mut()).prev_sgn = __rhs;
                                        let __rhs = (CxxVector::element(
                                            (field_ptr!(cst, prev_abs_coeff)).bind_lvalue(),
                                            (((((({ (*c.borrow()).y } as u32) & 1_u32)
                                                .wrapping_mul(((width + 3) as u32)))
                                            .wrapping_add(2_u32))
                                            .wrapping_mul(
                                                (kDCTBlockSize_3.with(|rc| *rc.borrow()) as u32),
                                            ))
                                                as usize),
                                        ))
                                        .offset((block_offset) as isize);
                                        (*c.borrow_mut()).prev_abs = __rhs;
                                        (*c.borrow_mut()).x = next_x;
                                        'loop_: while ({ (*c.borrow()).x } < width) {
                                            'for_body: {
                                                let mut is_empty: bool =
                                                    (((block_state.postfix_inc()).read()) != 0);
                                                if !(is_empty) {
                                                    if ((!({
                                                        brunsli_WordSource::CanRead(
                                                            LvalueRef::bind((in_).clone()),
                                                            297_usize,
                                                        )
                                                    })
                                                        as i64)
                                                        != 0)
                                                    {
                                                        field!(ac_dc_state, next_mcu_y)
                                                            .write(mcu_y);
                                                        field!(ac_dc_state, next_component)
                                                            .write(i);
                                                        field!(ac_dc_state, next_iy).write(iy);
                                                        field!(ac_dc_state, next_x)
                                                            .write({ (*c.borrow()).x });
                                                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA ;
                                                    }
                                                    let mut num_nonzeros: usize = ({
                                                        DecodeAcBlock_159(LvalueRef::bind(
                                                            c.as_pointer(),
                                                        ))
                                                    });
                                                    if !(num_nonzeros
                                                        <= kNumNonZeroTreeSize_85
                                                            .with(|rc| *rc.borrow()))
                                                    {
                                                        ({
                                                            BrunsliDumpAndAbort_79(
                                                                Ptr::<i8>::from_string_literal(
                                                                    b"brunsli_decode.cc",
                                                                ),
                                                                949,
                                                                Ptr::<i8>::from_string_literal(
                                                                    b"DecodeAC",
                                                                ),
                                                            )
                                                        });
                                                        'loop_: while true {}
                                                    };
                                                    elem!(
                                                        { (*c.borrow()).prev_num_nonzeros.clone() },
                                                        { (*c.borrow()).x }
                                                    )
                                                    .write((num_nonzeros as u8));
                                                } else {
                                                    ({
                                                        DecodeEmptyAcBlock_158(
                                                            { (*c.borrow()).prev_sgn.clone() },
                                                            { (*c.borrow()).prev_abs.clone() },
                                                        )
                                                    });
                                                    elem!(
                                                        { (*c.borrow()).prev_num_nonzeros.clone() },
                                                        { (*c.borrow()).x }
                                                    )
                                                    .write(0_u8);
                                                }
                                                (*c.borrow_mut()).coeffs +=
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                (*c.borrow_mut()).prev_sgn +=
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                (*c.borrow_mut()).prev_abs +=
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                (*c.borrow_mut()).prev_row_coeffs +=
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow());
                                                (*c.borrow_mut()).prev_col_coeffs +=
                                                    kDCTBlockSize_3.with(|rc| *rc.borrow());
                                            }
                                            (*c.borrow_mut()).x.prefix_inc();
                                        }
                                        (*c.borrow_mut()).prev_row_delta *= -1_i32;
                                        field!(ac_dc_state, next_x).write(0);
                                    }
                                    {
                                        iy.prefix_inc();
                                        (*c.borrow_mut()).y.prefix_inc()
                                    };
                                }
                            }
                            field!(ac_dc_state, next_iy).write(0);
                        }
                        i.prefix_inc();
                    }
                }
                field!(ac_dc_state, next_component).write(0_usize);
            }
            mcu_y.prefix_inc();
        }
    }
    field!(ac_dc_state, next_mcu_y).write(0);
    CxxVector::clear(((comps).clone()).bind_lvalue());
    CxxVector::shrink_to_fit(((comps).clone()).bind_lvalue());
    if !({ FinalizeSubdecoders_156((state).clone()) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn CheckCanRead_161(mut state: Ptr<brunsli_internal_dec_State>, mut required: usize) -> bool {
    let mut available: usize = (state.with(|__s| __s.len)).wrapping_sub(state.with(|__s| __s.pos));
    return (required <= available);
}
pub fn CheckCanReadByte_162(mut state: Ptr<brunsli_internal_dec_State>) -> bool {
    return ({ state.with(|__s| __s.pos) } != { state.with(|__s| __s.len) });
}
pub fn ReadByte_163(mut state: Ptr<brunsli_internal_dec_State>) -> u8 {
    return (elem!(
        state.with(|__s| __s.data.clone()),
        field!(state, pos).with_mut(|__v| __v.postfix_inc())
    )
    .read());
}
pub fn PeekByte_164(mut state: Ptr<brunsli_internal_dec_State>, mut offset: usize) -> u8 {
    return (elem!(
        state.with(|__s| __s.data.clone()),
        (state.with(|__s| __s.pos)).wrapping_add(offset)
    )
    .read());
}
pub fn SkipBytes_165(mut state: Ptr<brunsli_internal_dec_State>, mut len: usize) {
    field!(state, pos).write({ (state.with(|__s| __s.pos)).wrapping_add(len) });
}
pub fn GetBytesAvailable_166(mut state: Ptr<brunsli_internal_dec_State>) -> usize {
    return (state.with(|__s| __s.len)).wrapping_sub(state.with(|__s| __s.pos));
}
pub fn SkipAvailableBytes_167(mut state: Ptr<brunsli_internal_dec_State>, mut len: usize) -> usize {
    let mut available: usize = ({ GetBytesAvailable_166((state).clone()) });
    let mut skip_bytes: usize = {
        temporary!(__tmp_35: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_35 = Rc::new(RefCell::new((len as u64))));
            temporary!(__tmp_36 = Rc::new(RefCell::new((available as u64))));
            (if LessThanComparable::is_less(
                (__tmp_35.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_36.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_35.as_pointer())
            } else {
                (__tmp_36.as_pointer())
            }
            .read())
        }) as usize)
    };
    field!(state, pos).write({ (state.with(|__s| __s.pos)).wrapping_add(skip_bytes) });
    return skip_bytes;
}
pub fn DecodeBase128_168(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut val: Ptr<usize>,
) -> brunsli_BrunsliStatus {
    val.write(0_usize);
    let mut b: u64 = 128_u64;
    let mut i: usize = 0_usize;
    'loop_: while (i < 9_usize) && ((b & 128_u64) != 0) {
        if !({ CheckCanRead_161((state).clone(), (i).wrapping_add(1_usize)) }) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        b = (({ PeekByte_164((state).clone(), i) }) as u64);
        val.write({
            (((val.read()) as u64) | ((b & 127_u64) << ((i).wrapping_mul(7_usize)))) as usize
        });
        i.prefix_inc();
    }
    ({ SkipBytes_165((state).clone(), i) });
    return if ((b & 128_u64) == 0_u64) {
        brunsli_BrunsliStatus_BRUNSLI_OK
    } else {
        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
    };
}
pub fn Fail_169(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    field!(s, result).write(result);
    field!(s, last_stage).write(state.with(|__s| __s.stage));
    return brunsli_internal_dec_Stage_ERROR;
}
pub fn ReadTag_170(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut section: Ptr<brunsli_internal_dec_SectionState>,
) -> brunsli_BrunsliStatus {
    if !({ CheckCanReadByte_162((state).clone()) }) {
        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    }
    let mut marker: u8 = ({ ReadByte_163((state).clone()) });
    let mut tag: usize = (((marker as i32) >> 3_u32) as usize);
    if (tag == 0_usize) || (tag > 15_usize) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    field!(section, tag).write(tag);
    let mut wiring_type: usize = (((marker as u32) & 7_u32) as usize);
    if (wiring_type != (kBrunsliWiringTypeVarint_25.with(|rc| *rc.borrow()) as usize))
        && (wiring_type != (kBrunsliWiringTypeLengthDelimited_26.with(|rc| *rc.borrow()) as usize))
    {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    field!(section, is_section).write(
        (wiring_type == (kBrunsliWiringTypeLengthDelimited_26.with(|rc| *rc.borrow()) as usize)),
    );
    let mut tag_bit: u32 = (1_u32 << tag);
    if (({ section.with(|__s| __s.tags_met) } & { tag_bit }) != 0) {
        write!(libcc2rs::cerr(), "Duplicate marker {:x}\n", (marker as i32),);
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    {
        field!(section, tags_met).with_mut(|__v| *__v = *__v | tag_bit)
    };
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn EnterSection_171(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut section: Ptr<brunsli_internal_dec_SectionState>,
) -> brunsli_BrunsliStatus {
    let section_size: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut status: brunsli_BrunsliStatus =
        ({ DecodeBase128_168((state).clone(), (section_size.as_pointer())) });
    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
        return status;
    }
    field!(section, is_active).write(true);
    field!(section, remaining).write({ (*section_size.borrow()) });
    field!(section, milestone).write(state.with(|__s| __s.pos));
    field!(section, projected_end)
        .write((state.with(|__s| __s.pos)).wrapping_add(section.with(|__s| __s.remaining)));
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn LeaveSection_172(mut section: Ptr<brunsli_internal_dec_SectionState>) {
    field!(section, is_active).write(false);
}
pub fn IsOutOfSectionBounds_173(mut state: Ptr<brunsli_internal_dec_State>) -> bool {
    return ({ state.with(|__s| __s.pos) } > {
        (state.with(|__s| __s.internal.clone()))
            .as_pointer()
            .with(|__s| __s.section.projected_end)
    });
}
pub fn RemainingSectionLength_174(mut state: Ptr<brunsli_internal_dec_State>) -> usize {
    if ({ IsOutOfSectionBounds_173((state).clone()) }) {
        return 0_usize;
    }
    return ((state.with(|__s| __s.internal.clone()))
        .as_pointer()
        .with(|__s| __s.section.projected_end))
    .wrapping_sub(state.with(|__s| __s.pos));
}
pub fn IsAtSectionBoundary_175(mut state: Ptr<brunsli_internal_dec_State>) -> bool {
    return ({ state.with(|__s| __s.pos) } == {
        (state.with(|__s| __s.internal.clone()))
            .as_pointer()
            .with(|__s| __s.section.projected_end)
    });
}
pub fn VerifySignature_176(
    mut state: Ptr<brunsli_internal_dec_State>,
) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    if !({
        CheckCanRead_161(
            (state).clone(),
            kBrunsliSignatureSize_43.with(|rc| *rc.borrow()),
        )
    }) {
        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA) });
    }
    let mut is_signature_ok: bool = (((state
        .with(|__s| __s.data.clone())
        .offset((state.with(|__s| __s.pos)) as isize))
    .to_any())
    .memcmp(
        &((kBrunsliSignature_44.with(|v| v.decay())).to_any()),
        (kBrunsliSignatureSize_43.with(|rc| *rc.borrow())),
    ) != 0);
    field!(state, pos).write({
        (state.with(|__s| __s.pos)).wrapping_add(kBrunsliSignatureSize_43.with(|rc| *rc.borrow()))
    });
    {
        let __rhs = (1_u32 << (kBrunsliSignatureTag_30.with(|rc| *rc.borrow()) as i32));
        field!(field!(s, section), tags_met).with_mut(|__v| *__v = *__v | __rhs)
    };
    if is_signature_ok {
        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
    }
    return brunsli_internal_dec_Stage_HEADER;
}
pub fn DecodeHeader_177(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let hs: Ptr<brunsli_internal_dec_HeaderState> = field_ptr!(s, header);
    'loop_: while (hs.with(|__s| __s.stage)
        != (brunsli_internal_dec_HeaderState_Stage_DONE as usize))
    {
        'switch: {
            match { hs.with(|__s| __s.stage) } {
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus =
                        ({ ReadTag_170((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    if ({ s.with(|__s| __s.section.tag) } != {
                        (kBrunsliHeaderTag_31.with(|rc| *rc.borrow()) as usize)
                    }) || (!(s.with(|__s| __s.section.is_section)))
                    {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    field!(hs, stage)
                        .write((brunsli_internal_dec_HeaderState_Stage_ENTER_SECTION as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ENTER_SECTION as usize) => {
                    let mut status: brunsli_BrunsliStatus =
                        ({ EnterSection_171((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    field!(hs, stage)
                        .write((brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize) => {
                    if ({ IsAtSectionBoundary_175((state).clone()) }) {
                        field!(hs, stage)
                            .write((brunsli_internal_dec_HeaderState_Stage_FINALE as usize));
                        break 'switch;
                    }
                    let mut status: brunsli_BrunsliStatus =
                        ({ ReadTag_170((state).clone(), (field_ptr!(hs, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    let mut tag_bit: u32 = (1_u32 << hs.with(|__s| __s.section.tag));
                    if hs.with(|__s| __s.section.is_section) {
                        if ((kKnownHeaderVarintTags_138.with(|rc| *rc.borrow()) & tag_bit) != 0) {
                            ({
                                Fail_169((state).clone(), brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                            });
                        }
                        field!(hs, stage).write(
                            (brunsli_internal_dec_HeaderState_Stage_ITEM_ENTER_SECTION as usize),
                        );
                        break 'switch;
                    }
                    field!(hs, stage)
                        .write((brunsli_internal_dec_HeaderState_Stage_ITEM_READ_VALUE as usize));
                    break 'switch;
                }
                __v if __v
                    == (brunsli_internal_dec_HeaderState_Stage_ITEM_ENTER_SECTION as usize) =>
                {
                    let mut status: brunsli_BrunsliStatus = ({
                        DecodeBase128_168((state).clone(), (field_ptr!(hs, remaining_skip_length)))
                    });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    field!(hs, stage).write(
                        (brunsli_internal_dec_HeaderState_Stage_ITEM_SKIP_CONTENTS as usize),
                    );
                    break 'switch;
                }
                __v if __v
                    == (brunsli_internal_dec_HeaderState_Stage_ITEM_SKIP_CONTENTS as usize) =>
                {
                    let mut bytes_skipped: usize = ({
                        SkipAvailableBytes_167(
                            (state).clone(),
                            hs.with(|__s| __s.remaining_skip_length),
                        )
                    });
                    field!(hs, remaining_skip_length).write({
                        (hs.with(|__s| __s.remaining_skip_length)).wrapping_sub(bytes_skipped)
                    });
                    if (hs.with(|__s| __s.remaining_skip_length) > 0_usize) {
                        return ({
                            Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    field!(hs, stage)
                        .write((brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_ITEM_READ_VALUE as usize) => {
                    let value: Value<usize> = Rc::new(RefCell::new(0_usize));
                    let mut status: brunsli_BrunsliStatus =
                        ({ DecodeBase128_168((state).clone(), (value.as_pointer())) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    elem!(
                        field_ref!(hs, varint_values).decay(),
                        hs.with(|__s| __s.section.tag)
                    )
                    .write({ ((*value.borrow()) as u64) });
                    field!(hs, stage)
                        .write((brunsli_internal_dec_HeaderState_Stage_ITEM_READ_TAG as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_HeaderState_Stage_FINALE as usize) => {
                    let mut has_version: bool = (({ hs.with(|__s| __s.section.tags_met) } & {
                        (1_u32 << (kBrunsliHeaderVersionCompTag_41.with(|rc| *rc.borrow()) as i32))
                    }) != 0);
                    if !(has_version) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    let mut version_and_comp_count: usize = ((elem!(
                        field_ref!(hs, varint_values).decay(),
                        (kBrunsliHeaderVersionCompTag_41.with(|rc| *rc.borrow()) as usize)
                    )
                    .read()) as usize);
                    let mut version: usize = (version_and_comp_count >> 2_u32);
                    field!(jpg, version).write((version as i32));
                    if (version == 1_usize) {
                        field!(jpg, width).write(0);
                        field!(jpg, height).write(0);
                        field!(hs, stage)
                            .write((brunsli_internal_dec_HeaderState_Stage_DONE as usize));
                        break 'switch;
                    }
                    if ((version & 1_usize) != 0_usize) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    if ((version & (!7_u32 as usize)) != 0_usize) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    field!(state, use_legacy_context_model).write(!((version & 2_usize) != 0));
                    {
                        let __rhs =
                            (1_u32 << (kBrunsliOriginalJpgTag_38.with(|rc| *rc.borrow()) as i32));
                        field!(field!(s, section), tags_met).with_mut(|__v| *__v = *__v | __rhs)
                    };
                    let mut has_width: bool = (({ hs.with(|__s| __s.section.tags_met) } & {
                        (1_u32 << (kBrunsliHeaderWidthTag_39.with(|rc| *rc.borrow()) as i32))
                    }) != 0);
                    if !(has_width) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    let mut width: usize = ((elem!(
                        field_ref!(hs, varint_values).decay(),
                        (kBrunsliHeaderWidthTag_39.with(|rc| *rc.borrow()) as usize)
                    )
                    .read()) as usize);
                    let mut has_height: bool = (({ hs.with(|__s| __s.section.tags_met) } & {
                        (1_u32 << (kBrunsliHeaderHeightTag_40.with(|rc| *rc.borrow()) as i32))
                    }) != 0);
                    if !(has_height) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    let mut height: usize = ((elem!(
                        field_ref!(hs, varint_values).decay(),
                        (kBrunsliHeaderHeightTag_40.with(|rc| *rc.borrow()) as usize)
                    )
                    .read()) as usize);
                    if (width == 0_usize) || (height == 0_usize) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    if (width > (kMaxDimPixels_11.with(|rc| *rc.borrow()) as usize))
                        || (height > (kMaxDimPixels_11.with(|rc| *rc.borrow()) as usize))
                    {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    field!(jpg, width).write((width as i32));
                    field!(jpg, height).write((height as i32));
                    let mut num_components: usize =
                        (version_and_comp_count & 3_usize).wrapping_add(1_usize);
                    CxxVector::resize(
                        (field_ptr!(jpg, components)).bind_lvalue(),
                        (num_components),
                    );
                    let mut has_subsampling: bool = (({ hs.with(|__s| __s.section.tags_met) } & {
                        (1_u32 << (kBrunsliHeaderSubsamplingTag_42.with(|rc| *rc.borrow()) as i32))
                    }) != 0);
                    if !(has_subsampling) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    let mut subsampling_code: usize = ((elem!(
                        field_ref!(hs, varint_values).decay(),
                        (kBrunsliHeaderSubsamplingTag_42.with(|rc| *rc.borrow()) as usize)
                    )
                    .read()) as usize);
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while ({ i } < {
                            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
                        }) {
                            'for_body: {
                                let mut c: Ptr<brunsli_JPEGComponent> = (CxxVector::element(
                                    (field_ptr!(jpg, components)).bind_lvalue(),
                                    (i),
                                ));
                                field!(c, v_samp_factor).write(
                                    (((subsampling_code & 15_usize).wrapping_add(1_usize)) as i32),
                                );
                                subsampling_code >>= 4_u32;
                                field!(c, h_samp_factor).write(
                                    (((subsampling_code & 15_usize).wrapping_add(1_usize)) as i32),
                                );
                                subsampling_code >>= 4_u32;
                                if ({ c.with(|__s| __s.v_samp_factor) } > {
                                    kBrunsliMaxSampling_27.with(|rc| *rc.borrow())
                                }) {
                                    return ({
                                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                                    });
                                }
                                if ({ c.with(|__s| __s.h_samp_factor) } > {
                                    kBrunsliMaxSampling_27.with(|rc| *rc.borrow())
                                }) {
                                    return ({
                                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                                    });
                                }
                            }
                            i.prefix_inc();
                        }
                    }
                    if !({ UpdateSubsamplingDerivatives_178((jpg).clone()) }) {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    ({ PrepareMeta_179((jpg).clone(), (state).clone()) });
                    field!(hs, stage).write((brunsli_internal_dec_HeaderState_Stage_DONE as usize));
                    break 'switch;
                }
                _ => {
                    return ({
                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR)
                    });
                }
            }
        };
    }
    ({ LeaveSection_172((field_ptr!(s, section))) });
    return if ({ jpg.with(|__s| __s.version) } == { kFallbackVersion_2.with(|rc| *rc.borrow()) }) {
        brunsli_internal_dec_Stage_FALLBACK
    } else {
        brunsli_internal_dec_Stage_SECTION
    };
}
pub fn DecodeMetaDataSection_180(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let ms: Ptr<brunsli_internal_dec_MetadataState> = field_ptr!(s, metadata);
    if (ms.with(|__s| __s.decompression_stage)
        == brunsli_internal_dec_MetadataDecompressionStage_DONE)
    {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if (ms.with(|__s| __s.decompression_stage)
        == brunsli_internal_dec_MetadataDecompressionStage_INITIAL)
    {
        if ({ IsAtSectionBoundary_175((state).clone()) }) {
            field!(ms, decompression_stage)
                .write(brunsli_internal_dec_MetadataDecompressionStage_DONE);
            return brunsli_BrunsliStatus_BRUNSLI_OK;
        }
        if (({ RemainingSectionLength_174((state).clone()) }) == 1_usize) {
            if !({ CheckCanReadByte_162((state).clone()) }) {
                return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
            }
            let data: Value<Box<[u8]>> =
                Rc::new(RefCell::new((0..1).map(|_| 0_u8).collect::<Box<[u8]>>()));
            let __rhs = ({ ReadByte_163((state).clone()) });
            (*data.borrow_mut())[(0) as usize] = __rhs;
            let mut ok: bool =
                ({ ProcessMetaData_149(data.decay(), 1_usize, (ms).clone(), (jpg).clone()) })
                    && ({
                        brunsli_internal_dec_MetadataState::CanFinish(LvalueRef::bind((ms).clone()))
                    });
            field!(ms, decompression_stage)
                .write(brunsli_internal_dec_MetadataDecompressionStage_DONE);
            return if ok {
                brunsli_BrunsliStatus_BRUNSLI_OK
            } else {
                brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
            };
        }
        field!(ms, decompression_stage)
            .write(brunsli_internal_dec_MetadataDecompressionStage_READ_LENGTH);
    }
    if (ms.with(|__s| __s.decompression_stage)
        == brunsli_internal_dec_MetadataDecompressionStage_READ_LENGTH)
    {
        let mut status: brunsli_BrunsliStatus =
            ({ DecodeBase128_168((state).clone(), (field_ptr!(ms, metadata_size))) });
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return status;
        }
        if ({ IsOutOfSectionBounds_173((state).clone()) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        if (({ RemainingSectionLength_174((state).clone()) }) == 0_usize) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        let __rhs = Ptr::alloc(BrotliDecoderState::default());
        field!(ms, brotli).write(__rhs);
        if (ms.with(|__s| __s.brotli.clone())).is_null() {
            return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR;
        }
        field!(ms, decompression_stage)
            .write(brunsli_internal_dec_MetadataDecompressionStage_DECOMPRESSING);
    }
    if (ms.with(|__s| __s.decompression_stage)
        == brunsli_internal_dec_MetadataDecompressionStage_DECOMPRESSING)
    {
        let finish_decompression: Value<FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus>> =
            Rc::new(RefCell::new(lambda!(
                {
                    let ms: Ptr<brunsli_internal_dec_MetadataState> = (ms).clone();
                },
                |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
                    if !(!((ms.with(|__s| __s.brotli.clone())).is_null())) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                1312,
                                Ptr::<i8>::from_string_literal(b"operator()"),
                            )
                        });
                        'loop_: while true {}
                    };
                    BrotliDecoderDestroyInstance((ms.with(|__s| __s.brotli.clone())));
                    field!(ms, brotli).write(Ptr::null());
                    field!(ms, decompression_stage)
                        .write(brunsli_internal_dec_MetadataDecompressionStage_DONE);
                    return result;
                }
            )));
        'loop_: while true {
            let mut available_bytes: usize = (({
                temporary!(__tmp_38: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_40: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (match (
                    temporary!(
                        __tmp_38 = Rc::new(RefCell::new(
                            (({ GetBytesAvailable_166((state).clone(),) }) as u64)
                        ))
                    ),
                    temporary!(
                        __tmp_40 = Rc::new(RefCell::new(
                            (({ RemainingSectionLength_174((state).clone(),) }) as u64)
                        ))
                    ),
                ) {
                    (__tmp_37, __tmp_39) => {
                        if LessThanComparable::is_less(
                            ((__tmp_39).clone()).clone().bind_lvalue_const(),
                            ((__tmp_37).clone()).clone().bind_lvalue_const(),
                        ) {
                            ((__tmp_39).clone())
                        } else {
                            ((__tmp_37).clone())
                        }
                    }
                }
                .read())
            }) as usize);
            let available_in: Value<usize> = Rc::new(RefCell::new(available_bytes));
            let next_in: Value<Ptr<u8>> = Rc::new(RefCell::new(
                state
                    .with(|__s| __s.data.clone())
                    .offset((state.with(|__s| __s.pos)) as isize),
            ));
            let available_out: Value<usize> = Rc::new(RefCell::new(0_usize));
            let mut result: BrotliDecoderResult = BrotliDecoderDecompressStream(
                (ms.with(|__s| __s.brotli.clone())),
                (available_in.as_pointer()),
                (next_in.as_pointer()),
                (available_out.as_pointer()),
                (Ptr::<Ptr<u8>>::null()),
                (Ptr::<usize>::null()),
            );
            if ((result as i32) == ((BROTLI_DECODER_RESULT_ERROR) as i32)) {
                return ({
                    (*finish_decompression.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            let chunk_size: Value<usize> = Rc::new(RefCell::new(0_usize));
            let mut chunk_data: Ptr<u8> = BrotliDecoderTakeOutput(
                (ms.with(|__s| __s.brotli.clone())),
                (chunk_size.as_pointer()),
            );
            field!(ms, decompressed_size).write({
                (ms.with(|__s| __s.decompressed_size)).wrapping_add((*chunk_size.borrow()))
            });
            if ({ ms.with(|__s| __s.decompressed_size) } > { ms.with(|__s| __s.metadata_size) }) {
                return ({
                    (*finish_decompression.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            let mut consumed_bytes: usize =
                (available_bytes).wrapping_sub((*available_in.borrow()));
            ({ SkipBytes_165((state).clone(), consumed_bytes) });
            let mut chunk_ok: bool = ({
                ProcessMetaData_149(
                    (chunk_data).clone(),
                    { (*chunk_size.borrow()) },
                    (ms).clone(),
                    (jpg).clone(),
                )
            });
            if !(chunk_ok) {
                return ({
                    (*finish_decompression.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            if ((result as i32) == ((BROTLI_DECODER_RESULT_SUCCESS) as i32)) {
                if (({ RemainingSectionLength_174((state).clone()) }) != 0_usize) {
                    return ({
                        (*finish_decompression.borrow())
                            .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                    });
                }
                if ({ ms.with(|__s| __s.decompressed_size) } != {
                    ms.with(|__s| __s.metadata_size)
                }) {
                    return ({
                        (*finish_decompression.borrow())
                            .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                    });
                }
                if !({
                    brunsli_internal_dec_MetadataState::CanFinish(LvalueRef::bind((ms).clone()))
                }) {
                    return ({
                        (*finish_decompression.borrow())
                            .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                    });
                }
                return ({
                    (*finish_decompression.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK)
                });
            }
            if ((result as i32) == ((BROTLI_DECODER_RESULT_NEEDS_MORE_OUTPUT) as i32)) {
                continue 'loop_;
            }
            if !((result as i32) == ((BROTLI_DECODER_RESULT_NEEDS_MORE_INPUT) as i32)) {
                ({
                    BrunsliDumpAndAbort_79(
                        Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                        1352,
                        Ptr::<i8>::from_string_literal(b"DecodeMetaDataSection"),
                    )
                });
                'loop_: while true {}
            };
            if (({ RemainingSectionLength_174((state).clone()) }) == 0_usize) {
                return ({
                    (*finish_decompression.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
    }
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1361,
                Ptr::<i8>::from_string_literal(b"DecodeMetaDataSection"),
            )
        });
        'loop_: while true {}
    };
    return brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR;
}
pub fn CheckBoundary_181(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_BrunsliStatus {
    if ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        let mut last: bool = ({ ({ RemainingSectionLength_174((state).clone()) }) } <= {
            ({ GetBytesAvailable_166((state).clone()) })
        });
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
pub fn PrepareBitReader_182(
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut state: Ptr<brunsli_internal_dec_State>,
) {
    let mut chunk_len: usize = (({
        temporary!(__tmp_42: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (
            temporary!(
                __tmp_42 = Rc::new(RefCell::new(
                    (({ GetBytesAvailable_166((state).clone(),) }) as u64)
                ))
            ),
            temporary!(
                __tmp_44 = Rc::new(RefCell::new(
                    (({ RemainingSectionLength_174((state).clone(),) }) as u64)
                ))
            ),
        ) {
            (__tmp_41, __tmp_43) => {
                if LessThanComparable::is_less(
                    ((__tmp_43).clone()).clone().bind_lvalue_const(),
                    ((__tmp_41).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_43).clone())
                } else {
                    ((__tmp_41).clone())
                }
            }
        }
        .read())
    }) as usize);
    ({
        BrunsliBitReaderResume_128(
            (br).clone(),
            state
                .with(|__s| __s.data.clone())
                .offset((state.with(|__s| __s.pos)) as isize),
            chunk_len,
        )
    });
    if !({ BrunsliBitReaderIsHealthy_132((br).clone()) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1384,
                Ptr::<i8>::from_string_literal(b"PrepareBitReader"),
            )
        });
        'loop_: while true {}
    };
}
pub fn SuspendBitReader_183(
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut state: Ptr<brunsli_internal_dec_State>,
    mut result: brunsli_BrunsliStatus,
) -> brunsli_BrunsliStatus {
    let mut chunk_len: usize = (({
        temporary!(__tmp_46: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (
            temporary!(
                __tmp_46 = Rc::new(RefCell::new(
                    (({ GetBytesAvailable_166((state).clone(),) }) as u64)
                ))
            ),
            temporary!(
                __tmp_48 = Rc::new(RefCell::new(
                    (({ RemainingSectionLength_174((state).clone(),) }) as u64)
                ))
            ),
        ) {
            (__tmp_45, __tmp_47) => {
                if LessThanComparable::is_less(
                    ((__tmp_47).clone()).clone().bind_lvalue_const(),
                    ((__tmp_45).clone()).clone().bind_lvalue_const(),
                ) {
                    ((__tmp_47).clone())
                } else {
                    ((__tmp_45).clone())
                }
            }
        }
        .read())
    }) as usize);
    let mut unused_bytes: usize = ({ BrunsliBitReaderSuspend_130((br).clone()) });
    let mut consumed_bytes: usize = (chunk_len).wrapping_sub(unused_bytes);
    ({ SkipBytes_165((state).clone(), consumed_bytes) });
    result = ({ CheckBoundary_181((state).clone(), result) });
    if !(({ BrunsliBitReaderIsHealthy_132((br).clone()) })
        || (((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32))
            && ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1401,
                Ptr::<i8>::from_string_literal(b"SuspendBitReader"),
            )
        });
        'loop_: while true {}
    };
    return result;
}
pub fn DecodeJPEGInternalsSection_184(
    state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let state: Value<Ptr<brunsli_internal_dec_State>> = Rc::new(RefCell::new(state));
    let s: Ptr<brunsli_internal_dec_InternalState> =
        ({ (*state.borrow()).with(|__s| __s.internal.clone()) }).as_pointer();
    let js: Ptr<brunsli_internal_dec_JpegInternalsState> = field_ptr!(s, internals);
    let br: Value<Ptr<brunsli_BrunsliBitReader>> = Rc::new(RefCell::new((field_ptr!(js, br))));
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_INIT as i32))
    {
        ({ BrunsliBitReaderInit_127({ (*br.borrow()).clone() }) });
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_MARKERS);
    }
    ({ PrepareBitReader_182({ (*br.borrow()).clone() }, { (*state.borrow()).clone() }) });
    let suspend_bit_reader: Value<FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus>> =
        Rc::new(RefCell::new(lambda!(
            {
                let br: Ptr<Ptr<brunsli_BrunsliBitReader>> = br.as_pointer();
                let state: Ptr<Ptr<brunsli_internal_dec_State>> = state.as_pointer();
            },
            |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
                return ({ SuspendBitReader_183((br.read()), (state.read()), result) });
            }
        )));
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_MARKERS as i32))
    {
        'loop_: while true {
            if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 6_usize) }) {
                return ({
                    (*suspend_bit_reader.borrow())
                        .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                });
            }
            let marker: Value<u8> = Rc::new(RefCell::new(
                (((192_u32).wrapping_add(
                    ({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 6_u32) }),
                )) as u8),
            ));
            CxxVector::push_back(
                (field_ptr!(jpg, marker_order)).bind_lvalue(),
                (marker.as_pointer()).bind_lvalue_const(),
            );
            if (((*marker.borrow()) as i32) == 196) {
                field!(js, dht_count).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            if (((*marker.borrow()) as i32) == 221) {
                field!(js, have_dri).write(true);
            }
            if (((*marker.borrow()) as i32) == 218) {
                field!(js, num_scans).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
            if (((*marker.borrow()) as i32) == 217) {
                break;
            }
        }
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_DRI);
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_DRI as i32))
    {
        if js.with(|__s| __s.have_dri) {
            if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 16_usize) }) {
                return ({
                    (*suspend_bit_reader.borrow())
                        .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                });
            }
            let __rhs = (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 16_u32) }) as i32);
            field!(jpg, restart_interval).write(__rhs);
        }
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_HUFFMAN_LAST);
    }
    if (((js.with(|__s| __s.stage) as i32)
        & (brunsli_internal_dec_JpegInternalsState_Stage_DECODE_HUFFMAN_MASK as i32))
        != 0)
    {
        let mut status: brunsli_BrunsliStatus =
            ({ DecodeHuffmanCode_150({ (*state.borrow()).clone() }, (jpg).clone()) });
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return ({ (*suspend_bit_reader.borrow()).call(status) });
        }
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_PREPARE_READ_SCANS);
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_PREPARE_READ_SCANS as i32))
    {
        if ({ js.with(|__s| __s.dht_count) } != { js.with(|__s| __s.terminal_huffman_code_count) })
        {
            write!(libcc2rs::cerr(), "Invalid number of DHT markers\n",);
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        if (js.with(|__s| __s.num_scans) > 0_usize) {
            CxxVector::resize(
                (field_ptr!(jpg, scan_info)).bind_lvalue(),
                (js.with(|__s| __s.num_scans)),
            );
            field!(js, i).write(0_usize);
            field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_SCAN_COMMON);
        } else {
            field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT);
        }
    }
    if (((js.with(|__s| __s.stage) as i32)
        & (brunsli_internal_dec_JpegInternalsState_Stage_DECODE_SCAN_MASK as i32))
        != 0)
    {
        let mut status: brunsli_BrunsliStatus =
            ({ DecodeScanInfo_151({ (*state.borrow()).clone() }, (jpg).clone()) });
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return ({ (*suspend_bit_reader.borrow()).call(status) });
        }
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT);
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_QUANT as i32))
    {
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 2_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let mut num_quant_tables: i32 = ((({
            BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 2_u32)
        })
        .wrapping_add(1_u32)) as i32);
        CxxVector::resize(
            (field_ptr!(jpg, quant)).bind_lvalue(),
            (num_quant_tables as usize),
        );
        field!(js, i).write(0_usize);
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_QUANT);
    }
    'loop_: while ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_QUANT as i32))
    {
        if ({ js.with(|__s| __s.i) } >= {
            CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
        }) {
            field!(js, stage)
                .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID_SCHEME);
            break;
        }
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 7_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let mut q: Ptr<brunsli_JPEGQuantTable> = (CxxVector::element(
            (field_ptr!(jpg, quant)).bind_lvalue(),
            (js.with(|__s| __s.i)),
        ));
        let __rhs = (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 2_u32) }) as i32);
        field!(q, index).write(__rhs);
        let __rhs = ({ js.with(|__s| __s.i) } == {
            (CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())).wrapping_sub(1_usize)
        }) || (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) != 0);
        field!(q, is_last).write(__rhs);
        let __rhs = (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 4_u32) }) as i32);
        field!(q, precision).write(__rhs);
        if (q.with(|__s| __s.precision) > 1) {
            write!(
                libcc2rs::cerr(),
                "Invalid quantization table precision: {:}\n",
                q.with(|__s| __s.precision),
            );
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(js, i).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID_SCHEME as i32))
    {
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 2_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let mut comp_ids: i32 =
            (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 2_u32) }) as i32);
        if ({ CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const()) } < {
            ({
                let __idx0 = (comp_ids) as usize;
                kMinRequiredComponents_185.with(|rc| rc.borrow()[__idx0])
            })
        }) {
            write!(
                libcc2rs::cerr(),
                "Insufficient number of components for ColorId #{:}\n",
                comp_ids,
            );
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(js, stage)
            .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS);
        if (comp_ids == kComponentIds123_49.with(|rc| *rc.borrow())) {
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (0_usize)),
                id
            )
            .write(1);
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (1_usize)),
                id
            )
            .write(2);
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (2_usize)),
                id
            )
            .write(3);
        } else if (comp_ids == kComponentIdsGray_50.with(|rc| *rc.borrow())) {
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (0_usize)),
                id
            )
            .write(1);
        } else if (comp_ids == kComponentIdsRGB_51.with(|rc| *rc.borrow())) {
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (0_usize)),
                id
            )
            .write((('R' as i8) as i32));
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (1_usize)),
                id
            )
            .write((('G' as i8) as i32));
            field!(
                CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (2_usize)),
                id
            )
            .write((('B' as i8) as i32));
        } else {
            if !(comp_ids == kComponentIdsCustom_52.with(|rc| *rc.borrow())) {
                ({
                    BrunsliDumpAndAbort_79(
                        Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                        1529,
                        Ptr::<i8>::from_string_literal(b"DecodeJPEGInternalsSection"),
                    )
                });
                'loop_: while true {}
            };
            field!(js, i).write(0_usize);
            field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID);
        }
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_COMP_ID as i32))
    {
        'loop_: while ({ js.with(|__s| __s.i) } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 8_usize) }) {
                return ({
                    (*suspend_bit_reader.borrow())
                        .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                });
            }
            let __rhs = (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 8_u32) }) as i32);
            field!(
                CxxVector::element(
                    (field_ptr!(jpg, components)).bind_lvalue(),
                    (js.with(|__s| __s.i))
                ),
                id
            )
            .write(__rhs);
            field!(js, i).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        field!(js, stage)
            .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS);
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_NUM_PADDING_BITS as i32))
    {
        if !({
            DecodeLimitedVarint_146(
                (field_ptr!(js, varint)),
                { (*br.borrow()).clone() },
                4_usize,
            )
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        field!(js, num_padding_bits).write(js.with(|__s| __s.varint.value));
        field!(jpg, has_zero_padding_bit).write((js.with(|__s| __s.num_padding_bits) > 0_usize));
        if ({ js.with(|__s| __s.num_padding_bits) } > {
            (({ PaddingBitsLimit_17(LvalueRef::bind((jpg).clone())) }) as usize)
        }) {
            write!(
                libcc2rs::cerr(),
                "Suspicious number of padding bits {:}\n",
                js.with(|__s| __s.num_padding_bits),
            );
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(js, i).write(0_usize);
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_READ_PADDING_BITS);
    }
    if ((js.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_JpegInternalsState_Stage_READ_PADDING_BITS as i32))
    {
        'loop_: while ({ js.with(|__s| __s.i) } < { js.with(|__s| __s.num_padding_bits) }) {
            if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 1_usize) }) {
                return ({
                    (*suspend_bit_reader.borrow())
                        .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                });
            }
            CxxVector::emplace_back(
                (field_ptr!(jpg, padding_bits)).bind_lvalue(),
                (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) as i32),
            );
            field!(js, i).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        ({ (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK) });
        ({ BrunsliBitReaderFinish_131({ (*br.borrow()).clone() }) });
        if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        field!(js, i).write(0_usize);
        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS);
    } else {
        ({ (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK) });
    }
    'loop_: while true {
        switch!(match (js.with(|__s| __s.stage) as i32) {
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS as i32) =>
            {
                {
                    if ({ js.with(|__s| __s.i) } >= {
                        CxxVector::size((field_ptr!(jpg, marker_order)).bind_lvalue_const())
                    }) {
                        field!(js, stage).write(brunsli_internal_dec_JpegInternalsState_Stage_DONE);
                    } else if (((CxxVector::element(
                        (field_ptr!(jpg, marker_order)).bind_lvalue(),
                        (js.with(|__s| __s.i)),
                    )
                    .read()) as i32)
                        == 255)
                    {
                        field!(js, stage).write(
                            brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_LENGTH,
                        );
                    } else {
                        field!(js, i).with_mut(|__v| {
                            __v.prefix_inc();
                        });
                    }
                    continue 'loop_;
                }
            }
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_LENGTH
                    as i32) =>
            {
                {
                    let mut status: brunsli_BrunsliStatus = ({
                        DecodeBase128_168(
                            { (*state.borrow()).clone() },
                            (field_ptr!(js, intermarker_length)),
                        )
                    });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ CheckBoundary_181({ (*state.borrow()).clone() }, status) });
                    }
                    if ({ js.with(|__s| __s.intermarker_length) } > {
                        ({ RemainingSectionLength_174({ (*state.borrow()).clone() }) })
                    }) {
                        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                    }
                    CxxVector::emplace_back((field_ptr!(jpg, inter_marker_data)).bind_lvalue(), ());
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_DATA);
                    continue 'loop_;
                }
            }
            __v if __v
                == (brunsli_internal_dec_JpegInternalsState_Stage_READ_INTERMARKER_DATA as i32) =>
            {
                {
                    let dest: Ptr<CxxVector<u8>> =
                        CxxVector::back((field_ptr!(jpg, inter_marker_data)).bind_lvalue());
                    let mut piece_limit: usize = ((js.with(|__s| __s.intermarker_length) as u64)
                        .wrapping_sub(
                            (CxxVector::size(((dest).clone()).bind_lvalue_const()) as u64),
                        ) as usize);
                    let mut piece_size: usize = (({
                        temporary!(__tmp_50: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_51: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_51 = Rc::new(RefCell::new((piece_limit as u64))));
                            (match (temporary!(
                                __tmp_50 = Rc::new(RefCell::new(
                                    (({ GetBytesAvailable_166({ (*state.borrow()).clone() },) })
                                        as u64)
                                ))
                            ),)
                            {
                                (__tmp_49,) => {
                                    if LessThanComparable::is_less(
                                        ((__tmp_49).clone()).clone().bind_lvalue_const(),
                                        (__tmp_51.as_pointer()).clone().bind_lvalue_const(),
                                    ) {
                                        ((__tmp_49).clone())
                                    } else {
                                        (__tmp_51.as_pointer())
                                    }
                                }
                            }
                            .read())
                        }
                    }) as usize);
                    ({
                        Append_72(
                            (dest).clone(),
                            {
                                (*state.borrow())
                                    .with(|__s| __s.data.clone())
                                    .offset(((*state.borrow()).with(|__s| __s.pos)) as isize)
                            },
                            piece_size,
                        )
                    });
                    ({ SkipBytes_165({ (*state.borrow()).clone() }, piece_size) });
                    if ({ CxxVector::size(((dest).clone()).bind_lvalue_const()) } < {
                        js.with(|__s| __s.intermarker_length)
                    }) {
                        if !(({ GetBytesAvailable_166({ (*state.borrow()).clone() }) }) == 0_usize)
                        {
                            ({
                                BrunsliDumpAndAbort_79(
                                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                    1613,
                                    Ptr::<i8>::from_string_literal(b"DecodeJPEGInternalsSection"),
                                )
                            });
                            'loop_: while true {}
                        };
                        if !(({ RemainingSectionLength_174({ (*state.borrow()).clone() }) })
                            > 0_usize)
                        {
                            ({
                                BrunsliDumpAndAbort_79(
                                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                    1614,
                                    Ptr::<i8>::from_string_literal(b"DecodeJPEGInternalsSection"),
                                )
                            });
                            'loop_: while true {}
                        };
                        return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
                    }
                    field!(js, i).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(js, stage)
                        .write(brunsli_internal_dec_JpegInternalsState_Stage_ITERATE_MARKERS);
                    continue 'loop_;
                }
            }
            _ => {
                {}
            }
        });
        break;
    }
    if !({ IsAtSectionBoundary_175({ (*state.borrow()).clone() }) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn DecodeQuantDataSection_186(
    state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let state: Value<Ptr<brunsli_internal_dec_State>> = Rc::new(RefCell::new(state));
    let s: Ptr<brunsli_internal_dec_InternalState> =
        ({ (*state.borrow()).with(|__s| __s.internal.clone()) }).as_pointer();
    let qs: Ptr<brunsli_internal_dec_QuantDataState> = field_ptr!(s, quant);
    let br: Value<Ptr<brunsli_BrunsliBitReader>> = Rc::new(RefCell::new((field_ptr!(qs, br))));
    if ((qs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_QuantDataState_Stage_INIT as i32))
    {
        ({ BrunsliBitReaderInit_127({ (*br.borrow()).clone() }) });
        field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_READ_NUM_QUANT);
    }
    ({ PrepareBitReader_182({ (*br.borrow()).clone() }, { (*state.borrow()).clone() }) });
    let suspend_bit_reader: Value<FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus>> =
        Rc::new(RefCell::new(lambda!(
            {
                let br: Ptr<Ptr<brunsli_BrunsliBitReader>> = br.as_pointer();
                let state: Ptr<Ptr<brunsli_internal_dec_State>> = state.as_pointer();
            },
            |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
                return ({ SuspendBitReader_183((br.read()), (state.read()), result) });
            }
        )));
    if ((qs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_QuantDataState_Stage_READ_NUM_QUANT as i32))
    {
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 2_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let mut num_quant_tables: usize = ((({
            BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 2_u32)
        })
        .wrapping_add(1_u32)) as usize);
        if ({ CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) } != {
            num_quant_tables
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        CxxVector::resize(
            (field_ptr!(qs, predictor)).bind_lvalue(),
            (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize),
        );
        field!(qs, i).write(0_usize);
        field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_READ_STOCK);
    }
    'loop_: while true {
        switch!(match (qs.with(|__s| __s.stage) as i32) {
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_STOCK as i32) => {
                {
                    if ({ qs.with(|__s| __s.i) } >= {
                        CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
                    }) {
                        {
                            temporary!(__tmp_52: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            Swappable::swap(
                                (temporary!(
                                    __tmp_52,
                                    Constructor::construct((__tmp_52.as_pointer()), ())
                                ))
                                .bind_lvalue(),
                                (field_ptr!(qs, predictor)).bind_lvalue(),
                            )
                        };
                        field!(qs, i).write(0_usize);
                        field!(qs, stage)
                            .write(brunsli_internal_dec_QuantDataState_Stage_READ_QUANT_IDX);
                        continue 'loop_;
                    }
                    if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 4_usize) }) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    field!(qs, data_precision).write(0_u8);
                    let mut is_short: bool =
                        !(({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) != 0);
                    if is_short {
                        let mut short_code: usize =
                            (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 3_u32) })
                                as usize);
                        let mut table: Ptr<i32> = (field_ref!(
                            CxxVector::element(
                                (field_ptr!(jpg, quant)).bind_lvalue(),
                                (qs.with(|__s| __s.i))
                            ),
                            values
                        )
                        .decay());
                        let mut selector: usize = (if (qs.with(|__s| __s.i) > 0_usize) {
                            1
                        } else {
                            0
                        } as usize);
                        {
                            let mut k: usize = 0_usize;
                            'loop_: while (k < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
                                'for_body: {
                                    elem!(table, k).write(
                                        (({
                                            let __idx0 = (selector) as usize;
                                            let __idx1 = (short_code) as usize;
                                            let __idx2 = (k) as usize;
                                            kStockQuantizationTables_48
                                                .with(|rc| rc.borrow()[__idx0][__idx1][__idx2])
                                        }) as i32),
                                    );
                                }
                                k.prefix_inc();
                            }
                        }
                        field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_UPDATE);
                    } else {
                        field!(qs, stage)
                            .write(brunsli_internal_dec_QuantDataState_Stage_READ_Q_FACTOR);
                    }
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_Q_FACTOR as i32) => {
                {
                    if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 6_usize) }) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    let mut q_factor: u32 =
                        ({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 6_u32) });
                    ({
                        FillQuantMatrix_118(
                            (qs.with(|__s| __s.i) > 0_usize),
                            q_factor,
                            CxxVector::data((field_ptr!(qs, predictor)).bind_lvalue()),
                        )
                    });
                    field!(qs, j).write(0_usize);
                    field!(qs, delta).write(0);
                    field!(qs, stage)
                        .write(brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO);
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO as i32) => {
                {
                    if ({ qs.with(|__s| __s.j) } >= {
                        (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)
                    }) {
                        field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_UPDATE);
                        continue 'loop_;
                    }
                    if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 1_usize) }) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    if (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) != 0) {
                        field!(qs, stage)
                            .write(brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_SIGN);
                    } else {
                        field!(qs, stage)
                            .write(brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF);
                    }
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_SIGN as i32) => {
                {
                    if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 1_usize) }) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    let __rhs =
                        if (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) != 0)
                        {
                            -1_i32
                        } else {
                            1
                        };
                    field!(qs, sign).write(__rhs);
                    field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_READ_DIFF);
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_READ_DIFF as i32) => {
                {
                    if !({
                        DecodeVarint_144((field_ptr!(qs, vs)), { (*br.borrow()).clone() }, 16_usize)
                    }) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    let mut diff: i32 = ((qs.with(|__s| __s.vs.value) as i32) + 1);
                    {
                        let __rhs = ({ qs.with(|__s| __s.sign) } * { diff });
                        field!(qs, delta).with_mut(|__v| *__v = *__v + __rhs)
                    };
                    field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF);
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_APPLY_DIFF as i32) => {
                {
                    let mut k: i32 = (({
                        let __idx0 = (qs.with(|__s| __s.j)) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    }) as i32);
                    let mut quant_value: i32 = ({
                        ((CxxVector::element(
                            (field_ptr!(qs, predictor)).bind_lvalue(),
                            (k as usize),
                        )
                        .read()) as i32)
                    } + { qs.with(|__s| __s.delta) });
                    elem!(
                        field_ref!(
                            CxxVector::element(
                                (field_ptr!(jpg, quant)).bind_lvalue(),
                                (qs.with(|__s| __s.i))
                            ),
                            values
                        )
                        .decay(),
                        (k as usize)
                    )
                    .write(quant_value);
                    if (quant_value <= 0) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                        });
                    }
                    if (quant_value >= 256) {
                        field!(qs, data_precision).write(1_u8);
                    }
                    if (quant_value >= 65536) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                        });
                    }
                    field!(qs, j).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(qs, stage)
                        .write(brunsli_internal_dec_QuantDataState_Stage_READ_DIFF_IS_ZERO);
                    continue 'loop_;
                }
            }
            __v if __v == (brunsli_internal_dec_QuantDataState_Stage_UPDATE as i32) => {
                {
                    if ({
                        CxxVector::element(
                            (field_ptr!(jpg, quant)).bind_lvalue(),
                            (qs.with(|__s| __s.i)),
                        )
                        .with(|__s| __s.precision)
                    } < { (qs.with(|__s| __s.data_precision) as i32) })
                    {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                        });
                    }
                    field!(qs, i).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_READ_STOCK);
                    continue 'loop_;
                }
            }
            _ => {
                {}
            }
        });
        break;
    }
    'loop_: while ((qs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_QuantDataState_Stage_READ_QUANT_IDX as i32))
    {
        if ({ qs.with(|__s| __s.i) } >= {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            field!(qs, stage).write(brunsli_internal_dec_QuantDataState_Stage_FINISH);
            continue 'loop_;
        }
        let mut c: Ptr<brunsli_JPEGComponent> = (CxxVector::element(
            (field_ptr!(jpg, components)).bind_lvalue(),
            (qs.with(|__s| __s.i)),
        ));
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 2_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let __rhs = (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 2_u32) }) as u8);
        field!(c, quant_idx).write(__rhs);
        if ({ (c.with(|__s| __s.quant_idx) as usize) } >= {
            CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(qs, i).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    if !((qs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_QuantDataState_Stage_FINISH as i32))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1787,
                Ptr::<i8>::from_string_literal(b"DecodeQuantDataSection"),
            )
        });
        'loop_: while true {}
    };
    ({ (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK) });
    ({ BrunsliBitReaderFinish_131({ (*br.borrow()).clone() }) });
    if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !({ IsAtSectionBoundary_175({ (*state.borrow()).clone() }) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn DecodeHistogramDataSection_187(
    state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let state: Value<Ptr<brunsli_internal_dec_State>> = Rc::new(RefCell::new(state));
    let s: Ptr<brunsli_internal_dec_InternalState> =
        ({ (*state.borrow()).with(|__s| __s.internal.clone()) }).as_pointer();
    let hs: Ptr<brunsli_internal_dec_HistogramDataState> = field_ptr!(s, histogram);
    let br: Value<Ptr<brunsli_BrunsliBitReader>> = Rc::new(RefCell::new((field_ptr!(hs, br))));
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_INIT as i32))
    {
        ({ BrunsliBitReaderInit_127({ (*br.borrow()).clone() }) });
        if !(!(CxxVector::empty((field_ptr!(jpg, components)).bind_lvalue_const()))) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    1802,
                    Ptr::<i8>::from_string_literal(b"DecodeHistogramDataSection"),
                )
            });
            'loop_: while true {}
        };
        field!(s, num_contexts).write(CxxVector::size(
            (field_ptr!(jpg, components)).bind_lvalue_const(),
        ));
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_READ_SCHEME);
        ({
            brunsli_Arena_brunsli_HuffmanCode_::reserve(
                LvalueRef::bind(field_ptr!(hs, arena)),
                648_usize,
            )
        });
    }
    ({ PrepareBitReader_182({ (*br.borrow()).clone() }, { (*state.borrow()).clone() }) });
    if ({ ({ RemainingSectionLength_174({ (*state.borrow()).clone() }) }) } <= {
        ({ GetBytesAvailable_166({ (*state.borrow()).clone() }) })
    }) {
        ({ BrunsliBitReaderSetOptimistic_133({ (*br.borrow()).clone() }) });
    }
    let suspend_bit_reader: Value<FnPtr<fn(brunsli_BrunsliStatus) -> brunsli_BrunsliStatus>> =
        Rc::new(RefCell::new(lambda!(
            {
                let br: Ptr<Ptr<brunsli_BrunsliBitReader>> = br.as_pointer();
                let state: Ptr<Ptr<brunsli_internal_dec_State>> = state.as_pointer();
            },
            |mut result: brunsli_BrunsliStatus| -> brunsli_BrunsliStatus {
                return ({ SuspendBitReader_183((br.read()), (state.read()), result) });
            }
        )));
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_SCHEME as i32))
    {
        let mut num_components: usize =
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const());
        if !(num_components <= 4_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    1822,
                    Ptr::<i8>::from_string_literal(b"DecodeHistogramDataSection"),
                )
            });
            'loop_: while true {}
        };
        if !({
            BrunsliBitReaderCanRead_134(
                { (*br.borrow()).clone() },
                (3_usize).wrapping_mul(num_components),
            )
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < num_components) {
                'for_body: {
                    let mut scheme: usize =
                        (({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 3_u32) })
                            as usize);
                    if (scheme >= (kNumSchemes_91.with(|rc| *rc.borrow()) as usize)) {
                        return ({
                            (*suspend_bit_reader.borrow())
                                .call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                        });
                    }
                    let m: Ptr<brunsli_internal_dec_ComponentMeta> = CxxVector::element(
                        ({ field_ptr!((*state.borrow()), meta) }).bind_lvalue(),
                        (i),
                    );
                    field!(m, context_bits).write(scheme);
                    field!(m, context_offset).write(s.with(|__s| __s.num_contexts));
                    field!(s, num_contexts).write({
                        (s.with(|__s| __s.num_contexts)).wrapping_add(
                            (({
                                let __idx0 = (scheme) as usize;
                                kNumNonzeroContextSkip_94.with(|rc| rc.borrow()[__idx0])
                            }) as usize),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_READ_NUM_HISTOGRAMS);
    }
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_NUM_HISTOGRAMS as i32))
    {
        if !({ BrunsliBitReaderCanRead_134({ (*br.borrow()).clone() }, 11_usize) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        let __rhs = ((({ DecodeVarLenUint8_143({ (*br.borrow()).clone() }) }).wrapping_add(1_u32))
            as usize);
        field!(s, num_histograms).write(__rhs);
        if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        if s.with(|__s| __s.shallow_histograms) {
            field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_SKIP_CONTENT);
        } else {
            CxxVector::resize(
                (field_ptr!(s, context_map_)).bind_lvalue(),
                ((s.with(|__s| __s.num_contexts))
                    .wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow()))),
            );
            let __rhs = CxxVector::data((field_ptr!(s, context_map_)).bind_lvalue());
            field!((*state.borrow()), context_map).write(__rhs);
            CxxVector::resize(
                (field_ptr!(s, entropy_codes_)).bind_lvalue(),
                (s.with(|__s| __s.num_histograms)),
            );
            let __rhs = CxxVector::data((field_ptr!(s, entropy_codes_)).bind_lvalue());
            field!((*state.borrow()), entropy_codes).write(__rhs);
            if (s.with(|__s| __s.num_histograms) > 1_usize) {
                field!(hs, stage)
                    .write(brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP_CODE);
            } else {
                field!(hs, i).write(0_usize);
                CxxVector::resize(
                    (field_ptr!(hs, counts)).bind_lvalue(),
                    (kCoeffAlphabetSize_136.with(|rc| *rc.borrow()) as usize),
                );
                field!(hs, stage)
                    .write(brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS);
            }
        }
    }
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_SKIP_CONTENT as i32))
    {
        ({ (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK) });
        if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        ({
            SkipAvailableBytes_167(
                { (*state.borrow()).clone() },
                ({ RemainingSectionLength_174({ (*state.borrow()).clone() }) }),
            )
        });
        if !({ IsAtSectionBoundary_175({ (*state.borrow()).clone() }) }) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_DONE);
    }
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP_CODE as i32))
    {
        if !({
            BrunsliBitReaderCanRead_134(
                { (*br.borrow()).clone() },
                (207_usize).wrapping_add((s.with(|__s| __s.num_histograms)).wrapping_mul(8_usize)),
            )
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
            });
        }
        field!(hs, max_run_length_prefix).write(0_usize);
        let mut use_rle_for_zeros: bool =
            !(!(({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 1_u32) }) != 0));
        if use_rle_for_zeros {
            let __rhs = ((({ BrunsliBitReaderRead_126({ (*br.borrow()).clone() }, 4_u32) })
                .wrapping_add(1_u32)) as usize);
            field!(hs, max_run_length_prefix).write(__rhs);
        }
        let mut alphabet_size: usize = (s.with(|__s| __s.num_histograms))
            .wrapping_add(hs.with(|__s| __s.max_run_length_prefix));
        (field_ptr!(hs, entropy)).write(
            ({
                let __p = Ptr::alloc(<brunsli_HuffmanDecodingData>::zero_init());
                brunsli_HuffmanDecodingData::constructor_1(__p.clone());
                __p
            })
            .to_owned_opt(),
        );
        if !({
            brunsli_HuffmanDecodingData::ReadFromBitStream(
                LvalueRef::bind((hs.with(|__s| __s.entropy.clone())).as_pointer()),
                alphabet_size,
                { (*br.borrow()).clone() },
                (field_ptr!(hs, arena)),
            )
        }) {
            return ({
                (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
            });
        }
        field!(hs, i).write(0_usize);
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP);
    }
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_CONTEXT_MAP as i32))
    {
        let mut status: brunsli_BrunsliStatus = ({
            DecodeContextMap_188(
                LvalueRef::bind((hs.with(|__s| __s.entropy.clone())).as_pointer()),
                hs.with(|__s| __s.max_run_length_prefix),
                (field_ptr!(hs, i)),
                (field_ptr!(s, context_map_)),
                { (*br.borrow()).clone() },
            )
        });
        if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
            return ({ (*suspend_bit_reader.borrow()).call(status) });
        }
        field!(hs, i).write(0_usize);
        CxxVector::resize(
            (field_ptr!(hs, counts)).bind_lvalue(),
            (kCoeffAlphabetSize_136.with(|rc| *rc.borrow()) as usize),
        );
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS);
    }
    if ((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_READ_HISTOGRAMS as i32))
    {
        'loop_: while ({ hs.with(|__s| __s.i) } < { s.with(|__s| __s.num_histograms) }) {
            if !({
                BrunsliBitReaderCanRead_134(
                    { (*br.borrow()).clone() },
                    ((9 + (kCoeffAlphabetSize_136.with(|rc| *rc.borrow()) * 11)) as usize),
                )
            }) {
                return ({
                    (*suspend_bit_reader.borrow())
                        .call(brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                });
            }
            if !({
                ReadHistogram_189(
                    (BRUNSLI_ANS_LOG_TAB_SIZE_0.with(|rc| *rc.borrow()) as u32),
                    (field_ptr!(hs, counts)),
                    { (*br.borrow()).clone() },
                )
            }) {
                return ({
                    (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            if !({
                brunsli_ANSDecodingData::Init(
                    LvalueRef::bind(CxxVector::element(
                        (field_ptr!(s, entropy_codes_)).bind_lvalue(),
                        (hs.with(|__s| __s.i)),
                    )),
                    LvalueRef::bind(field_ptr!(hs, counts)),
                )
            }) {
                return ({
                    (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                });
            }
            field!(hs, i).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        (field_ptr!(hs, entropy)).write(None);
        {
            temporary!(__tmp_53: Value<CxxVector<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Swappable::swap(
                (temporary!(
                    __tmp_53,
                    Constructor::construct((__tmp_53.as_pointer()), ())
                ))
                .bind_lvalue(),
                (field_ptr!(hs, counts)).bind_lvalue(),
            )
        };
        ({ (*suspend_bit_reader.borrow()).call(brunsli_BrunsliStatus_BRUNSLI_OK) });
        ({ BrunsliBitReaderFinish_131({ (*br.borrow()).clone() }) });
        if !({ BrunsliBitReaderIsHealthy_132({ (*br.borrow()).clone() }) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        if !({ IsAtSectionBoundary_175({ (*state.borrow()).clone() }) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
        field!(hs, stage).write(brunsli_internal_dec_HistogramDataState_Stage_DONE);
    }
    ({ brunsli_Arena_brunsli_HuffmanCode_::reset(LvalueRef::bind(field_ptr!(hs, arena))) });
    if !((hs.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_HistogramDataState_Stage_DONE as i32))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1925,
                Ptr::<i8>::from_string_literal(b"DecodeHistogramDataSection"),
            )
        });
        'loop_: while true {}
    };
    return brunsli_BrunsliStatus_BRUNSLI_OK;
}
pub fn DecodeDCDataSection_190(
    mut state: Ptr<brunsli_internal_dec_State>,
) -> brunsli_BrunsliStatus {
    let mut available: usize = (({ GetBytesAvailable_166((state).clone()) }) & (!1 as usize));
    let mut limit: usize = ({ RemainingSectionLength_174((state).clone()) });
    if !((limit & 1_usize) == 0_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1932,
                Ptr::<i8>::from_string_literal(b"DecodeDCDataSection"),
            )
        });
        'loop_: while true {}
    };
    let mut chunk_len: usize = {
        temporary!(__tmp_54: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_54 = Rc::new(RefCell::new((limit as u64))));
            temporary!(__tmp_55 = Rc::new(RefCell::new((available as u64))));
            (if LessThanComparable::is_less(
                (__tmp_54.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_55.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_54.as_pointer())
            } else {
                (__tmp_55.as_pointer())
            }
            .read())
        }) as usize)
    };
    let mut is_last_chunk: bool = (chunk_len == limit);
    object!(
        in_,
        brunsli_WordSource::constructor_1(
            state
                .with(|__s| __s.data.clone())
                .offset((state.with(|__s| __s.pos)) as isize),
            chunk_len,
            is_last_chunk
        )
    );
    let mut status: brunsli_BrunsliStatus = ({ DecodeDC_157((state).clone(), (in_.as_pointer())) });
    if !(({ (*in_.borrow()).pos_ } & 1_usize) == 0_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1941,
                Ptr::<i8>::from_string_literal(b"DecodeDCDataSection"),
            )
        });
        'loop_: while true {}
    };
    if { (*in_.borrow()).error_ } {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !({ (*in_.borrow()).pos_ } <= chunk_len) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1943,
                Ptr::<i8>::from_string_literal(b"DecodeDCDataSection"),
            )
        });
        'loop_: while true {}
    };
    ({ SkipBytes_165((state).clone(), { (*in_.borrow()).pos_ }) });
    if is_last_chunk {
        if !((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    1946,
                    Ptr::<i8>::from_string_literal(b"DecodeDCDataSection"),
                )
            });
            'loop_: while true {}
        };
        if !({ IsAtSectionBoundary_175((state).clone()) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
    }
    return status;
}
pub fn DecodeACDataSection_191(
    mut state: Ptr<brunsli_internal_dec_State>,
) -> brunsli_BrunsliStatus {
    let mut available: usize = (({ GetBytesAvailable_166((state).clone()) }) & (!1 as usize));
    let mut limit: usize = ({ RemainingSectionLength_174((state).clone()) });
    if !((limit & 1_usize) == 0_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1955,
                Ptr::<i8>::from_string_literal(b"DecodeACDataSection"),
            )
        });
        'loop_: while true {}
    };
    let mut chunk_len: usize = {
        temporary!(__tmp_56: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (({
            temporary!(__tmp_56 = Rc::new(RefCell::new((limit as u64))));
            temporary!(__tmp_57 = Rc::new(RefCell::new((available as u64))));
            (if LessThanComparable::is_less(
                (__tmp_56.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_57.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_56.as_pointer())
            } else {
                (__tmp_57.as_pointer())
            }
            .read())
        }) as usize)
    };
    let mut is_last_chunk: bool = (chunk_len == limit);
    object!(
        in_,
        brunsli_WordSource::constructor_1(
            state
                .with(|__s| __s.data.clone())
                .offset((state.with(|__s| __s.pos)) as isize),
            chunk_len,
            is_last_chunk
        )
    );
    let mut status: brunsli_BrunsliStatus = ({ DecodeAC_160((state).clone(), (in_.as_pointer())) });
    if !(({ (*in_.borrow()).pos_ } & 1_usize) == 0_usize) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1964,
                Ptr::<i8>::from_string_literal(b"DecodeACDataSection"),
            )
        });
        'loop_: while true {}
    };
    if { (*in_.borrow()).error_ } {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
    }
    if !({ (*in_.borrow()).pos_ } <= chunk_len) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                1966,
                Ptr::<i8>::from_string_literal(b"DecodeACDataSection"),
            )
        });
        'loop_: while true {}
    };
    ({ SkipBytes_165((state).clone(), { (*in_.borrow()).pos_ }) });
    if is_last_chunk {
        if !((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    1969,
                    Ptr::<i8>::from_string_literal(b"DecodeACDataSection"),
                )
            });
            'loop_: while true {}
        };
        if !({ IsAtSectionBoundary_175((state).clone()) }) {
            return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
        }
    }
    return status;
}
pub fn DecodeOriginalJpg_192(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let fs: Ptr<brunsli_internal_dec_FallbackState> = field_ptr!(s, fallback);
    'loop_: while (fs.with(|__s| __s.stage)
        != (brunsli_internal_dec_FallbackState_Stage_DONE as usize))
    {
        'switch: {
            match { fs.with(|__s| __s.stage) } {
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus =
                        ({ ReadTag_170((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    if ({ s.with(|__s| __s.section.tag) } != {
                        (kBrunsliOriginalJpgTag_38.with(|rc| *rc.borrow()) as usize)
                    }) || (!(s.with(|__s| __s.section.is_section)))
                    {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    field!(fs, stage)
                        .write((brunsli_internal_dec_FallbackState_Stage_ENTER_SECTION as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_ENTER_SECTION as usize) => {
                    let mut status: brunsli_BrunsliStatus =
                        ({ EnterSection_171((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    field!(jpg, original_jpg_size).write(s.with(|__s| __s.section.remaining));
                    if (jpg.with(|__s| __s.original_jpg_size) == 0_usize) {
                        field!(jpg, original_jpg).write(Ptr::<u8>::null());
                        field!(fs, stage)
                            .write((brunsli_internal_dec_FallbackState_Stage_DONE as usize));
                        break 'switch;
                    }
                    field!(fs, stage)
                        .write((brunsli_internal_dec_FallbackState_Stage_READ_CONTENTS as usize));
                    break 'switch;
                }
                __v if __v == (brunsli_internal_dec_FallbackState_Stage_READ_CONTENTS as usize) => {
                    let mut chunk_size: usize = ({ GetBytesAvailable_166((state).clone()) });
                    if (chunk_size == 0_usize) {
                        return ({
                            Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA)
                        });
                    }
                    let mut src: Ptr<u8> = state
                        .with(|__s| __s.data.clone())
                        .offset((state.with(|__s| __s.pos)) as isize);
                    if CxxVector::empty((field_ptr!(fs, storage)).bind_lvalue_const()) {
                        if ({ chunk_size } >= { jpg.with(|__s| __s.original_jpg_size) }) {
                            field!(jpg, original_jpg).write((src).clone());
                            ({
                                SkipBytes_165(
                                    (state).clone(),
                                    jpg.with(|__s| __s.original_jpg_size),
                                )
                            });
                            field!(fs, stage)
                                .write((brunsli_internal_dec_FallbackState_Stage_DONE as usize));
                            break 'switch;
                        }
                    }
                    let mut remaining: usize = ((jpg.with(|__s| __s.original_jpg_size) as u64)
                        .wrapping_sub(
                            (CxxVector::size((field_ptr!(fs, storage)).bind_lvalue_const()) as u64),
                        ) as usize);
                    let mut to_copy: usize = {
                        temporary!(__tmp_58: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_59: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        (({
                            temporary!(__tmp_58 = Rc::new(RefCell::new((remaining as u64))));
                            temporary!(__tmp_59 = Rc::new(RefCell::new((chunk_size as u64))));
                            (if LessThanComparable::is_less(
                                (__tmp_58.as_pointer()).clone().bind_lvalue_const(),
                                (__tmp_59.as_pointer()).clone().bind_lvalue_const(),
                            ) {
                                (__tmp_58.as_pointer())
                            } else {
                                (__tmp_59.as_pointer())
                            }
                            .read())
                        }) as usize)
                    };
                    CxxVector::insert_iterators(
                        (field_ptr!(fs, storage)).bind_lvalue(),
                        ((Rc::new(RefCell::new(CxxVector::end_const(
                            (field_ptr!(fs, storage)).bind_lvalue_const(),
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),
                        ((Rc::new(RefCell::new((src).clone()))).as_pointer())
                            .bind_parameter_object(),
                        ((Rc::new(RefCell::new(src.offset((to_copy) as isize)))).as_pointer())
                            .bind_parameter_object(),
                    );
                    ({ SkipBytes_165((state).clone(), to_copy) });
                    if ({ CxxVector::size((field_ptr!(fs, storage)).bind_lvalue_const()) } == {
                        jpg.with(|__s| __s.original_jpg_size)
                    }) {
                        let __rhs = CxxVector::data((field_ptr!(fs, storage)).bind_lvalue());
                        field!(jpg, original_jpg).write(__rhs);
                        field!(fs, stage)
                            .write((brunsli_internal_dec_FallbackState_Stage_DONE as usize));
                        break 'switch;
                    }
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA) });
                }
                _ => {
                    return ({
                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR)
                    });
                }
            }
        };
    }
    ({ LeaveSection_172((field_ptr!(s, section))) });
    return brunsli_internal_dec_Stage_DONE;
}
pub fn ParseSection_193(mut state: Ptr<brunsli_internal_dec_State>) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let sh: Ptr<brunsli_internal_dec_SectionHeaderState> = field_ptr!(s, section_header);
    let mut result: brunsli_internal_dec_Stage = brunsli_internal_dec_Stage_ERROR;
    'loop_: while (sh.with(|__s| __s.stage)
        != (brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize))
    {
        'switch: {
            match { sh.with(|__s| __s.stage) } {
                __v if __v == (brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG as usize) => {
                    let mut status: brunsli_BrunsliStatus =
                        ({ ReadTag_170((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
                        if ({
                            HasSection_194(
                                (state).clone(),
                                (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as u32),
                            )
                        }) {
                            return brunsli_internal_dec_Stage_DONE;
                        }
                    }
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    if s.with(|__s| __s.section.is_section) {
                        field!(sh, stage).write(
                            (brunsli_internal_dec_SectionHeaderState_Stage_ENTER_SECTION as usize),
                        );
                        continue 'loop_;
                    }
                    let mut tag_bit: u32 = (1_u32 << s.with(|__s| __s.section.tag));
                    let mut is_known_section_tag: bool =
                        ((kKnownSectionTags_137.with(|rc| *rc.borrow()) & tag_bit) != 0);
                    if is_known_section_tag {
                        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                    }
                    field!(sh, stage)
                        .write((brunsli_internal_dec_SectionHeaderState_Stage_READ_VALUE as usize));
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_SectionHeaderState_Stage_READ_VALUE as usize) =>
                {
                    let sink: Value<usize> = Rc::new(RefCell::new(0_usize));
                    let mut status: brunsli_BrunsliStatus =
                        ({ DecodeBase128_168((state).clone(), (sink.as_pointer())) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    result = brunsli_internal_dec_Stage_SECTION;
                    field!(sh, stage)
                        .write((brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize));
                    continue 'loop_;
                }
                __v if __v
                    == (brunsli_internal_dec_SectionHeaderState_Stage_ENTER_SECTION as usize) =>
                {
                    let mut status: brunsli_BrunsliStatus =
                        ({ EnterSection_171((state).clone(), (field_ptr!(s, section))) });
                    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        return ({ Fail_169(state, status) });
                    }
                    result = brunsli_internal_dec_Stage_SECTION_BODY;
                    field!(sh, stage)
                        .write((brunsli_internal_dec_SectionHeaderState_Stage_DONE as usize));
                    continue 'loop_;
                }
                _ => {
                    return ({
                        Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR)
                    });
                }
            }
        };
    }
    field!(sh, stage).write((brunsli_internal_dec_SectionHeaderState_Stage_READ_TAG as usize));
    if !(result != brunsli_internal_dec_Stage_ERROR) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                2091,
                Ptr::<i8>::from_string_literal(b"ParseSection"),
            )
        });
        'loop_: while true {}
    };
    return result;
}
pub fn ProcessSection_195(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_internal_dec_Stage {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let mut tag_bit: i32 = ((1_u32 << s.with(|__s| __s.section.tag)) as i32);
    let mut is_known_section_tag: bool =
        ((kKnownSectionTags_137.with(|rc| *rc.borrow()) & (tag_bit as u32)) != 0);
    let mut skip_section: bool = (!(is_known_section_tag))
        || (({ state.with(|__s| __s.skip_tags) } & { (tag_bit as u32) }) != 0);
    if skip_section {
        let mut to_skip: usize = (({
            temporary!(__tmp_61: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_63: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (match (
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new(
                        (({ GetBytesAvailable_166((state).clone(),) }) as u64)
                    ))
                ),
                temporary!(
                    __tmp_63 = Rc::new(RefCell::new(
                        (({ RemainingSectionLength_174((state).clone(),) }) as u64)
                    ))
                ),
            ) {
                (__tmp_60, __tmp_62) => {
                    if LessThanComparable::is_less(
                        ((__tmp_62).clone()).clone().bind_lvalue_const(),
                        ((__tmp_60).clone()).clone().bind_lvalue_const(),
                    ) {
                        ((__tmp_62).clone())
                    } else {
                        ((__tmp_60).clone())
                    }
                }
            }
            .read())
        }) as usize);
        field!(state, pos).write({ (state.with(|__s| __s.pos)).wrapping_add(to_skip) });
        if (({ RemainingSectionLength_174((state).clone()) }) != 0_usize) {
            if !(({ GetBytesAvailable_166((state).clone()) }) == 0_usize) {
                ({
                    BrunsliDumpAndAbort_79(
                        Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                        2110,
                        Ptr::<i8>::from_string_literal(b"ProcessSection"),
                    )
                });
                'loop_: while true {}
            };
            return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA) });
        }
        return brunsli_internal_dec_Stage_SECTION;
    }
    'switch: {
        match { s.with(|__s| __s.section.tag) } {
            __v if __v == (kBrunsliMetaDataTag_32.with(|rc| *rc.borrow()) as usize) => {
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeMetaDataSection_180((state).clone(), (jpg).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            __v if __v == (kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()) as usize) => {
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeJPEGInternalsSection_184((state).clone(), (jpg).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            __v if __v == (kBrunsliQuantDataTag_34.with(|rc| *rc.borrow()) as usize) => {
                if !({
                    HasSection_194(
                        (state).clone(),
                        (kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()) as u32),
                    )
                }) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeQuantDataSection_186((state).clone(), (jpg).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            __v if __v == (kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()) as usize) => {
                if !({
                    HasSection_194(
                        (state).clone(),
                        (kBrunsliJPEGInternalsTag_33.with(|rc| *rc.borrow()) as u32),
                    )
                }) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeHistogramDataSection_187((state).clone(), (jpg).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            __v if __v == (kBrunsliDCDataTag_36.with(|rc| *rc.borrow()) as usize) => {
                if !({
                    HasSection_194(
                        (state).clone(),
                        (kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()) as u32),
                    )
                }) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                if !({
                    HasSection_194(
                        (state).clone(),
                        (kBrunsliQuantDataTag_34.with(|rc| *rc.borrow()) as u32),
                    )
                }) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                if ((({ RemainingSectionLength_174((state).clone()) }) & 1_usize) != 0_usize) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                ({ WarmupMeta_196((jpg).clone(), (state).clone()) });
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeDCDataSection_190((state).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            __v if __v == (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as usize) => {
                if !({
                    HasSection_194(
                        (state).clone(),
                        (kBrunsliDCDataTag_36.with(|rc| *rc.borrow()) as u32),
                    )
                }) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                if ((({ RemainingSectionLength_174((state).clone()) }) & 1_usize) != 0_usize) {
                    return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
                }
                ({ WarmupMeta_196((jpg).clone(), (state).clone()) });
                let mut status: brunsli_BrunsliStatus =
                    ({ DecodeACDataSection_191((state).clone()) });
                if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                    return ({ Fail_169(state, status) });
                }
                break 'switch;
            }
            _ => {
                return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
            }
        }
    };
    if !({ IsAtSectionBoundary_175((state).clone()) }) {
        return ({ Fail_169(state, brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN) });
    }
    if ({ s.with(|__s| __s.section.tag) } == {
        (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as usize)
    }) {
        return brunsli_internal_dec_Stage_DONE;
    }
    return brunsli_internal_dec_Stage_SECTION;
}
pub fn UpdateSubsamplingDerivatives_178(mut jpg: Ptr<brunsli_JPEGData>) -> bool {
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
        }) {
            'for_body: {
                let mut c: Ptr<brunsli_JPEGComponent> =
                    (CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)));
                let __rhs = (if LessThanComparable::is_less(
                    (field_ptr!(jpg, max_h_samp_factor))
                        .clone()
                        .bind_lvalue_const(),
                    (field_ptr!(c, h_samp_factor)).clone().bind_lvalue_const(),
                ) {
                    (field_ptr!(c, h_samp_factor))
                } else {
                    (field_ptr!(jpg, max_h_samp_factor))
                }
                .read());
                field!(jpg, max_h_samp_factor).write(__rhs);
                let __rhs = (if LessThanComparable::is_less(
                    (field_ptr!(jpg, max_v_samp_factor))
                        .clone()
                        .bind_lvalue_const(),
                    (field_ptr!(c, v_samp_factor)).clone().bind_lvalue_const(),
                ) {
                    (field_ptr!(c, v_samp_factor))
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
        DivCeil_142(
            jpg.with(|__s| __s.height),
            (jpg.with(|__s| __s.max_v_samp_factor) * 8),
        )
    });
    field!(jpg, MCU_rows).write(__rhs);
    let __rhs = ({
        DivCeil_142(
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
                field!(c, width_in_blocks).write(
                    (({ jpg.with(|__s| __s.MCU_cols) } * { c.with(|__s| __s.h_samp_factor) })
                        as u32),
                );
                field!(c, height_in_blocks).write(
                    (({ jpg.with(|__s| __s.MCU_rows) } * { c.with(|__s| __s.v_samp_factor) })
                        as u32),
                );
                if !(c.with(|__s| __s.width_in_blocks) <= 8205_u32) {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                            2211,
                            Ptr::<i8>::from_string_literal(b"UpdateSubsamplingDerivatives"),
                        )
                    });
                    'loop_: while true {}
                };
                if !(c.with(|__s| __s.height_in_blocks) <= 8205_u32) {
                    ({
                        BrunsliDumpAndAbort_79(
                            Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                            2212,
                            Ptr::<i8>::from_string_literal(b"UpdateSubsamplingDerivatives"),
                        )
                    });
                    'loop_: while true {}
                };
                let mut num_blocks: u32 = (c.with(|__s| __s.width_in_blocks))
                    .wrapping_mul(c.with(|__s| __s.height_in_blocks));
                if ((num_blocks as usize) > kBrunsliMaxNumBlocks_18.with(|rc| *rc.borrow())) {
                    return false;
                }
                field!(c, num_blocks).write(num_blocks);
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn PrepareMeta_179(mut jpg: Ptr<brunsli_JPEGData>, mut state: Ptr<brunsli_internal_dec_State>) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let mut num_components: usize =
        CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const());
    CxxVector::resize(
        (field_ptr!(s, block_state_)).bind_lvalue(),
        (num_components),
    );
    let meta: Ptr<CxxVector<brunsli_internal_dec_ComponentMeta>> = field_ptr!(state, meta);
    CxxVector::resize(((meta).clone()).bind_lvalue(), (num_components));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_components) {
            'for_body: {
                let c: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
                    (field_ptr!(jpg, components)).bind_lvalue_const(),
                    (i),
                );
                let m: Ptr<brunsli_internal_dec_ComponentMeta> =
                    CxxVector::element(((meta).clone()).bind_lvalue(), (i));
                field!(m, h_samp).write(c.with(|__s| __s.h_samp_factor));
                field!(m, v_samp).write(c.with(|__s| __s.v_samp_factor));
                field!(m, width_in_blocks)
                    .write(({ jpg.with(|__s| __s.MCU_cols) } * { m.with(|__s| __s.h_samp) }));
                field!(m, height_in_blocks)
                    .write(({ jpg.with(|__s| __s.MCU_rows) } * { m.with(|__s| __s.v_samp) }));
            }
            i.prefix_inc();
        }
    }
}
pub fn WarmupMeta_196(mut jpg: Ptr<brunsli_JPEGData>, mut state: Ptr<brunsli_internal_dec_State>) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let meta: Ptr<CxxVector<brunsli_internal_dec_ComponentMeta>> = field_ptr!(state, meta);
    let mut num_components: usize = CxxVector::size(((meta).clone()).bind_lvalue_const());
    if !(state.with(|__s| __s.is_storage_allocated)) {
        field!(state, is_storage_allocated).write(true);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < num_components) {
                'for_body: {
                    let mut num_blocks: usize = (({
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.width_in_blocks)
                    } * {
                        CxxVector::element(((meta).clone()).bind_lvalue(), (i))
                            .with(|__s| __s.height_in_blocks)
                    }) as usize);
                    CxxVector::resize(
                        (field_ptr!(
                            CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (i)),
                            coeffs
                        ))
                        .bind_lvalue(),
                        ((num_blocks)
                            .wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize))),
                    );
                    CxxVector::resize(
                        (CxxVector::element((field_ptr!(s, block_state_)).bind_lvalue(), (i)))
                            .bind_lvalue(),
                        (num_blocks),
                    );
                    let __rhs = CxxVector::data(
                        (CxxVector::element((field_ptr!(s, block_state_)).bind_lvalue(), (i)))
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
    }
    if !(s.with(|__s| __s.is_meta_warm)) {
        field!(s, is_meta_warm).write(true);
        {
            let mut c: usize = 0_usize;
            'loop_: while (c < num_components) {
                'for_body: {
                    let m: Ptr<brunsli_internal_dec_ComponentMeta> =
                        CxxVector::element(((meta).clone()).bind_lvalue(), (c));
                    let q: Ptr<brunsli_JPEGQuantTable> = CxxVector::element(
                        (field_ptr!(jpg, quant)).bind_lvalue(),
                        (CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (c))
                            .with(|__s| __s.quant_idx) as usize),
                    );
                    let __rhs = CxxVector::data(
                        (field_ptr!(
                            CxxVector::element((field_ptr!(jpg, components)).bind_lvalue(), (c)),
                            coeffs
                        ))
                        .bind_lvalue(),
                    );
                    field!(m, ac_coeffs).write(__rhs);
                    field!(m, ac_stride).write(
                        ({ m.with(|__s| __s.width_in_blocks) } * {
                            kDCTBlockSize_3.with(|rc| *rc.borrow())
                        }),
                    );
                    field!(m, b_stride).write(m.with(|__s| __s.width_in_blocks));
                    {
                        let mut __tmp_64 = { (field_ref!(m, quant).decay()).to_any() };
                        (__tmp_64).memcpy(
                            &((field_ref!(q, values).decay()).to_any()),
                            ((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)
                                .wrapping_mul((::std::mem::size_of::<i32>() as usize))),
                        );
                        ((__tmp_64).clone())
                    };
                }
                c.prefix_inc();
            }
        }
    }
}
pub fn DoProcessJpeg_197(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    'loop_: while true {
        'switch: {
            match { state.with(|__s| __s.stage) } {
                __v if __v == brunsli_internal_dec_Stage_SIGNATURE => {
                    let __rhs = ({ VerifySignature_176((state).clone()) });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_HEADER => {
                    let __rhs = ({ DecodeHeader_177((state).clone(), (jpg).clone()) });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_FALLBACK => {
                    let __rhs = ({ DecodeOriginalJpg_192((state).clone(), (jpg).clone()) });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_SECTION => {
                    let __rhs = ({ ParseSection_193((state).clone()) });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_SECTION_BODY => {
                    let __rhs = ({ ProcessSection_195((state).clone(), (jpg).clone()) });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
                __v if __v == brunsli_internal_dec_Stage_DONE => {
                    if ({ state.with(|__s| __s.pos) } != { state.with(|__s| __s.len) }) {
                        let __rhs = ({
                            Fail_169((state).clone(), brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN)
                        });
                        field!(state, stage).write(__rhs);
                        break 'switch;
                    }
                    return brunsli_BrunsliStatus_BRUNSLI_OK;
                }
                __v if __v == brunsli_internal_dec_Stage_ERROR => {
                    return (state.with(|__s| __s.internal.clone()))
                        .as_pointer()
                        .with(|__s| __s.result);
                }
                _ => {
                    let __rhs = ({
                        Fail_169(
                            (state).clone(),
                            brunsli_BrunsliStatus_BRUNSLI_DECOMPRESSION_ERROR,
                        )
                    });
                    field!(state, stage).write(__rhs);
                    break 'switch;
                }
            }
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn ChargeBuffer_198(mut state: Ptr<brunsli_internal_dec_State>) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let b: Ptr<brunsli_internal_dec_Buffer> = field_ptr!(s, buffer);
    field!(b, borrowed_len).write(0_usize);
    field!(b, external_data).write(state.with(|__s| __s.data.clone()));
    field!(b, external_pos).write(state.with(|__s| __s.pos));
    field!(b, external_len).write(state.with(|__s| __s.len));
}
thread_local!(
    pub static kBufferMaxReadAhead_199: Value<usize> = Rc::new(RefCell::new(600_usize));
);
pub fn LoadInput_200(mut state: Ptr<brunsli_internal_dec_State>) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let b: Ptr<brunsli_internal_dec_Buffer> = field_ptr!(s, buffer);
    if (b.with(|__s| __s.data_len) == 0_usize) {
        field!(state, data).write(b.with(|__s| __s.external_data.clone()));
        field!(state, pos).write(b.with(|__s| __s.external_pos));
        field!(state, len).write(b.with(|__s| __s.external_len));
        return;
    }
    if !({ b.with(|__s| __s.data_len) } <= { kBufferMaxReadAhead_199.with(|rc| *rc.borrow()) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                2337,
                Ptr::<i8>::from_string_literal(b"LoadInput"),
            )
        });
        'loop_: while true {}
    };
    let mut available: usize =
        (b.with(|__s| __s.external_len)).wrapping_sub(b.with(|__s| __s.external_pos));
    {
        temporary!(__tmp_65: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __rhs = (({
            temporary!(__tmp_65 = Rc::new(RefCell::new((available as u64))));
            temporary!(
                __tmp_66 = Rc::new(RefCell::new(
                    (kBufferMaxReadAhead_199.with(|rc| *rc.borrow()) as u64)
                ))
            );
            (if LessThanComparable::is_less(
                (__tmp_65.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_66.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_65.as_pointer())
            } else {
                (__tmp_66.as_pointer())
            }
            .read())
        }) as usize);
        field!(b, borrowed_len).write(__rhs)
    };
    {
        let mut __tmp_67 = {
            (CxxVector::data((field_ptr!(b, data)).bind_lvalue())
                .offset((b.with(|__s| __s.data_len)) as isize))
            .to_any()
        };
        (__tmp_67).memcpy(
            &((b.with(|__s| __s.external_data.clone())
                .offset((b.with(|__s| __s.external_pos)) as isize))
            .to_any()),
            (b.with(|__s| __s.borrowed_len)),
        );
        ((__tmp_67).clone())
    };
    let __rhs = CxxVector::data((field_ptr!(b, data)).bind_lvalue());
    field!(state, data).write(__rhs);
    field!(state, pos).write(0_usize);
    field!(state, len)
        .write((b.with(|__s| __s.data_len)).wrapping_add(b.with(|__s| __s.borrowed_len)));
}
pub fn UnloadInput_201(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut result: brunsli_BrunsliStatus,
) -> bool {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let b: Ptr<brunsli_internal_dec_Buffer> = field_ptr!(s, buffer);
    if ({ state.with(|__s| __s.data.clone()) } == { b.with(|__s| __s.external_data.clone()) }) {
        field!(b, external_pos).write(state.with(|__s| __s.pos));
        if !({ b.with(|__s| __s.external_pos) } <= { b.with(|__s| __s.external_len) }) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2364,
                    Ptr::<i8>::from_string_literal(b"UnloadInput"),
                )
            });
            'loop_: while true {}
        };
        if ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
            return true;
        }
        if !(b.with(|__s| __s.data_len) == 0_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2366,
                    Ptr::<i8>::from_string_literal(b"UnloadInput"),
                )
            });
            'loop_: while true {}
        };
        let mut available: usize =
            (b.with(|__s| __s.external_len)).wrapping_sub(b.with(|__s| __s.external_pos));
        if !(available < kBufferMaxReadAhead_199.with(|rc| *rc.borrow())) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2368,
                    Ptr::<i8>::from_string_literal(b"UnloadInput"),
                )
            });
            'loop_: while true {}
        };
        if CxxVector::empty((field_ptr!(b, data)).bind_lvalue_const()) {
            CxxVector::resize(
                (field_ptr!(b, data)).bind_lvalue(),
                ((2_usize).wrapping_mul(kBufferMaxReadAhead_199.with(|rc| *rc.borrow()))),
            );
        }
        field!(b, data_len).write(available);
        {
            let mut __tmp_68 = { (CxxVector::data((field_ptr!(b, data)).bind_lvalue())).to_any() };
            (__tmp_68).memcpy(
                &((b.with(|__s| __s.external_data.clone())
                    .offset((b.with(|__s| __s.external_pos)) as isize))
                .to_any()),
                (b.with(|__s| __s.data_len)),
            );
            ((__tmp_68).clone())
        };
        field!(b, external_pos).write({ (b.with(|__s| __s.external_pos)).wrapping_add(available) });
        return false;
    }
    if ({ state.with(|__s| __s.pos) } >= { b.with(|__s| __s.data_len) }) {
        let mut used_borrowed_bytes: usize =
            (state.with(|__s| __s.pos)).wrapping_sub(b.with(|__s| __s.data_len));
        field!(b, data_len).write(0_usize);
        field!(b, external_pos)
            .write({ (b.with(|__s| __s.external_pos)).wrapping_add(used_borrowed_bytes) });
        return true;
    }
    field!(b, data_len)
        .write({ (b.with(|__s| __s.data_len)).wrapping_sub(state.with(|__s| __s.pos)) });
    if ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        if !({ (b.with(|__s| __s.external_pos)).wrapping_add(b.with(|__s| __s.borrowed_len)) } == {
            b.with(|__s| __s.external_len)
        }) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2389,
                    Ptr::<i8>::from_string_literal(b"UnloadInput"),
                )
            });
            'loop_: while true {}
        };
        if !({ (b.with(|__s| __s.data_len)).wrapping_add(b.with(|__s| __s.borrowed_len)) } < {
            kBufferMaxReadAhead_199.with(|rc| *rc.borrow())
        }) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2391,
                    Ptr::<i8>::from_string_literal(b"UnloadInput"),
                )
            });
            'loop_: while true {}
        };
        field!(b, data_len)
            .write({ (b.with(|__s| __s.data_len)).wrapping_add(b.with(|__s| __s.borrowed_len)) });
        field!(b, external_pos).write({
            (b.with(|__s| __s.external_pos)).wrapping_add(b.with(|__s| __s.borrowed_len))
        });
    }
    if !(!(CxxVector::empty((field_ptr!(b, data)).bind_lvalue_const()))) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                2395,
                Ptr::<i8>::from_string_literal(b"UnloadInput"),
            )
        });
        'loop_: while true {}
    };
    if (state.with(|__s| __s.pos) > 0_usize) && (b.with(|__s| __s.data_len) > 0_usize) {
        {
            let mut __tmp_69 = { (CxxVector::data((field_ptr!(b, data)).bind_lvalue())).to_any() };
            (__tmp_69).memcpy(
                &((CxxVector::data((field_ptr!(b, data)).bind_lvalue())
                    .offset((state.with(|__s| __s.pos)) as isize))
                .to_any()),
                (b.with(|__s| __s.data_len)),
            );
            ((__tmp_69).clone())
        };
    }
    if !({ b.with(|__s| __s.data_len) } <= { kBufferMaxReadAhead_199.with(|rc| *rc.borrow()) }) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                2399,
                Ptr::<i8>::from_string_literal(b"UnloadInput"),
            )
        });
        'loop_: while true {}
    };
    return ((result as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32));
}
pub fn UnchargeBuffer_202(mut state: Ptr<brunsli_internal_dec_State>) {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    let b: Ptr<brunsli_internal_dec_Buffer> = field_ptr!(s, buffer);
    field!(state, data).write(b.with(|__s| __s.external_data.clone()));
    field!(state, pos).write(b.with(|__s| __s.external_pos));
    field!(state, len).write(b.with(|__s| __s.external_len));
}
pub fn ProcessJpeg_203(
    mut state: Ptr<brunsli_internal_dec_State>,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    let s: Ptr<brunsli_internal_dec_InternalState> =
        (state.with(|__s| __s.internal.clone())).as_pointer();
    if ({ state.with(|__s| __s.pos) } > { state.with(|__s| __s.len) }) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM;
    }
    ({ ChargeBuffer_198((state).clone()) });
    let mut result: brunsli_BrunsliStatus = brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
    'loop_: while ((result as i32) == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32)) {
        if (state.with(|__s| __s.stage) == brunsli_internal_dec_Stage_ERROR) {
            if ((s.with(|__s| __s.result) as i32)
                != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))
            {
                return s.with(|__s| __s.result);
            }
            field!(s, result).write(brunsli_BrunsliStatus_BRUNSLI_OK);
            field!(state, stage).write(s.with(|__s| __s.last_stage));
            field!(s, last_stage).write(brunsli_internal_dec_Stage_ERROR);
        }
        ({ LoadInput_200((state).clone()) });
        if s.with(|__s| __s.section.is_active) {
            field!(field!(s, section), milestone).write(state.with(|__s| __s.pos));
            field!(field!(s, section), projected_end).write(
                (s.with(|__s| __s.section.milestone))
                    .wrapping_add(s.with(|__s| __s.section.remaining)),
            );
        }
        {
            let __rhs = state.with(|__s| __s.tags_met);
            field!(field!(s, section), tags_met).with_mut(|__v| *__v = *__v | __rhs)
        };
        result = ({ DoProcessJpeg_197((state).clone(), (jpg).clone()) });
        if s.with(|__s| __s.section.is_active) {
            let mut processed_len: usize =
                (state.with(|__s| __s.pos)).wrapping_sub(s.with(|__s| __s.section.milestone));
            field!(field!(s, section), remaining)
                .write({ (s.with(|__s| __s.section.remaining)).wrapping_sub(processed_len) });
        }
        if !({ UnloadInput_201((state).clone(), result) }) {
            break;
        }
    }
    ({ UnchargeBuffer_202((state).clone()) });
    return result;
}
pub fn BrunsliDecodeJpeg_204(
    mut data: Ptr<u8>,
    mut len: usize,
    mut jpg: Ptr<brunsli_JPEGData>,
) -> brunsli_BrunsliStatus {
    if !(!(data).is_null()) {
        return brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM;
    }
    object!(state, brunsli_internal_dec_State::constructor_1());
    (*state.borrow_mut()).data = (data).clone();
    (*state.borrow_mut()).len = len;
    return ({ ProcessJpeg_203((state.as_pointer()), jpg) });
}
pub fn BrunsliEstimateDecoderPeakMemoryUsage_205(mut data: Ptr<u8>, mut len: usize) -> usize {
    if !(!(data).is_null()) {
        return (brunsli_BrunsliStatus_BRUNSLI_INVALID_PARAM as usize);
    }
    object!(state, brunsli_internal_dec_State::constructor_1());
    (*state.borrow_mut()).data = (data).clone();
    (*state.borrow_mut()).len = len;
    (*state.borrow_mut()).skip_tags =
        !(1_u32 << (kBrunsliHistogramDataTag_35.with(|rc| *rc.borrow()) as i32));
    let s: Ptr<brunsli_internal_dec_InternalState> =
        ({ (*state.borrow()).internal.clone() }).as_pointer();
    field!(s, shallow_histograms).write(true);
    object!(jpg, brunsli_JPEGData::constructor_1());
    let mut status: brunsli_BrunsliStatus =
        ({ ProcessJpeg_203((state.as_pointer()), (jpg.as_pointer())) });
    if ((status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
        return 0_usize;
    }
    let mut out_size: usize = (2_usize).wrapping_mul(len);
    let mut total_num_blocks: usize = 0_usize;
    let mut component_state_size: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < CxxVector::size(
            (field_ptr!(jpg.as_pointer(), components)).bind_lvalue_const(),
        )) {
            'for_body: {
                let c: Ptr<brunsli_JPEGComponent> = CxxVector::element(
                    (field_ptr!(jpg.as_pointer(), components)).bind_lvalue(),
                    (i),
                );
                total_num_blocks =
                    { (total_num_blocks).wrapping_add((c.with(|__s| __s.num_blocks) as usize)) };
                component_state_size = {
                    (component_state_size).wrapping_add(
                        ({
                            brunsli_ComponentState::SizeInBytes(
                                (c.with(|__s| __s.width_in_blocks) as i32),
                            )
                        }),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    let mut jpeg_data_size: usize =
        (((total_num_blocks).wrapping_mul((kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize))
            as u64)
            .wrapping_mul((::std::mem::size_of::<i16>() as u64)) as usize);
    let mut context_map_size: usize = (((s.with(|__s| __s.num_contexts))
        .wrapping_mul(kNumAvrgContexts_83.with(|rc| *rc.borrow()))
        as u64)
        .wrapping_mul((::std::mem::size_of::<i32>() as u64))
        as usize);
    let mut histogram_size: usize =
        ((s.with(|__s| __s.num_histograms) as u64).wrapping_mul((6144usize as u64)) as usize);
    let mut decode_peak: usize =
        ((context_map_size).wrapping_add(histogram_size)).wrapping_add(component_state_size);
    let mut jpeg_writer_size: usize = ((1_u32 << 17_u32) as usize).wrapping_add(
        (((1_u32 << 16_u32) as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize))
            as usize),
    );
    {
        temporary!(__tmp_70: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ((((out_size).wrapping_add(jpeg_data_size) as u64).wrapping_add({
            temporary!(__tmp_70 = Rc::new(RefCell::new((decode_peak as u64))));
            temporary!(__tmp_71 = Rc::new(RefCell::new((jpeg_writer_size as u64))));
            (if LessThanComparable::is_less(
                (__tmp_70.as_pointer()).clone().bind_lvalue_const(),
                (__tmp_71.as_pointer()).clone().bind_lvalue_const(),
            ) {
                (__tmp_71.as_pointer())
            } else {
                (__tmp_70.as_pointer())
            }
            .read())
        })) as usize);
    };
}
impl brunsli_BrunsliDecoder {}
impl Destructible for brunsli_BrunsliDecoder {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, jpg_)));
    }
}
impl brunsli_BrunsliDecoder {
    pub fn Decode(
        this: LvalueRef<Self>,
        mut available_in: Ptr<usize>,
        mut next_in: Ptr<Ptr<u8>>,
        mut available_out: Ptr<usize>,
        mut next_out: Ptr<Ptr<u8>>,
    ) -> brunsli_BrunsliDecoder_Status {
        let this = this.as_pointer();
        let mut jpg: Ptr<brunsli_JPEGData> = (this.with(|__s| __s.jpg_.clone())).as_pointer();
        if !(!(jpg).is_null()) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2511,
                    Ptr::<i8>::from_string_literal(b"Decode"),
                )
            });
            'loop_: while true {}
        };
        let mut state: Ptr<brunsli_internal_dec_State> =
            (this.with(|__s| __s.state_.clone())).as_pointer();
        if !(!(state).is_null()) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2513,
                    Ptr::<i8>::from_string_literal(b"Decode"),
                )
            });
            'loop_: while true {}
        };
        field!(state, data).write((next_in.read()));
        field!(state, pos).write(0_usize);
        field!(state, len).write((available_in.read()));
        let mut parse_status: brunsli_BrunsliStatus =
            ({ ProcessJpeg_203((state).clone(), (jpg).clone()) });
        let mut consumed_bytes: usize = state.with(|__s| __s.pos);
        available_in.write({ (available_in.read()).wrapping_sub(consumed_bytes) });
        {
            let _ptr = next_in.clone();
            _ptr.write(_ptr.read() + consumed_bytes)
        };
        if ((parse_status as i32) != (brunsli_BrunsliStatus_BRUNSLI_OK as i32))
            && ((parse_status as i32) != (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))
        {
            return brunsli_BrunsliDecoder_Status_ERROR;
        }
        if !((available_in.read()) == 0_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                    2529,
                    Ptr::<i8>::from_string_literal(b"Decode"),
                )
            });
            'loop_: while true {}
        };
        let mut serialization_status: brunsli_internal_dec_SerializationStatus = ({
            SerializeJpeg_206(
                (state).clone(),
                LvalueRef::bind((jpg).clone()),
                (available_out).clone(),
                (next_out).clone(),
            )
        });
        if (serialization_status == brunsli_internal_dec_SerializationStatus_ERROR) {
            return brunsli_BrunsliDecoder_Status_ERROR;
        }
        'switch: {
            match { serialization_status } {
                __v if __v == brunsli_internal_dec_SerializationStatus_DONE => {
                    if !((parse_status as i32) == (brunsli_BrunsliStatus_BRUNSLI_OK as i32)) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                2540,
                                Ptr::<i8>::from_string_literal(b"Decode"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_DONE;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT => {
                    if !((parse_status as i32)
                        == (brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA as i32))
                    {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                2545,
                                Ptr::<i8>::from_string_literal(b"Decode"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_NEEDS_MORE_INPUT;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT => {
                    if !((available_out.read()) == 0_usize) {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                2551,
                                Ptr::<i8>::from_string_literal(b"Decode"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_NEEDS_MORE_OUTPUT;
                }
                __v if __v == brunsli_internal_dec_SerializationStatus_ERROR => {
                    return brunsli_BrunsliDecoder_Status_ERROR;
                }
                _ => {
                    {
                        ({
                            BrunsliDumpAndAbort_79(
                                Ptr::<i8>::from_string_literal(b"brunsli_decode.cc"),
                                2559,
                                Ptr::<i8>::from_string_literal(b"Decode"),
                            )
                        });
                        'loop_: while true {}
                    };
                    return brunsli_BrunsliDecoder_Status_ERROR;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    static kSignature_140: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        10_u8, 4_u8, 66_u8, 210_u8, 213_u8, 78_u8,
    ])));
);
thread_local!(
    static kSignatureLen_141: Value<usize> =
        Rc::new(RefCell::new(::std::mem::size_of::<[u8; 6]>()));
);
thread_local!(
    static kSpan_153: Value<i32> = Rc::new(RefCell::new(16));
);
thread_local!(
    static kMinRequiredComponents_185: Value<Box<[usize]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            3_usize, 1_usize, 3_usize, 0_usize,
        ])));
);
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (Ptr<u8>, RvalueRef<Ptr<u8>>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: Ptr<CxxVector<u8>>,
        __args: (Ptr<u8>, RvalueRef<Ptr<u8>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            {
                temporary!(__tmp_72: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_73: Value<Ptr< u8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    Constructor::construct((__p.clone()), ());
                    let __pos: Value<RandomAccessIterator<u8>> =
                        Rc::new(RefCell::new(CxxVector::end((__p.clone()).bind_lvalue())));
                    CxxVector::insert_iterators(
                        (__p.clone()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(__tmp_72 = Rc::new(RefCell::new((args_2).clone()))))
                            .bind_parameter_object(),
                        (temporary!(__tmp_73 = Rc::new(RefCell::new((args_3.read())))))
                            .bind_parameter_object(),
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
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: Ptr<CxxVector<u8>>,
        __args: (),
    ) {
        let () = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            Constructor::construct((__p.clone()), ());
            __p
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_HuffmanCode {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ComponentState {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for brunsli_ComponentStateDC {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<()> for brunsli_ComponentStateDC {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_ComponentStateDC::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ComponentStateDC {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        brunsli_ComponentStateDC::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for brunsli_ComponentState {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_ComponentState::constructor_1(__return.clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ComponentState {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        brunsli_ComponentState::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<()> for brunsli_JPEGComponent {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_JPEGComponent::constructor_1(__return.clone());
    }
}
impl Constructor<()> for brunsli_JPEGScanInfo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_JPEGScanInfo::constructor_1(__return.clone());
    }
}
impl Constructor<()> for brunsli_JPEGQuantTable {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        brunsli_JPEGQuantTable::constructor_1(__return.clone());
    }
}
impl Constructor<()> for brunsli_ANSDecodingData {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_ANSDecodingData {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_internal_dec_ComponentMeta {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_dec_ComponentMeta {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanCode {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn MoveToFront_207(mut v: Ptr<u8>, mut index: u8) {
    let mut value: u8 = (elem!(v, index).read());
    let mut i: u8 = index;
    'loop_: while (i != 0) {
        'for_body: {
            elem!(v, i).write((elem!(v, ((i as i32) - 1)).read()));
        }
        i.prefix_dec();
    }
    elem!(v, 0).write(value);
}
pub fn InverseMoveToFrontTransform_208(mut v: Ptr<u8>, mut v_len: usize) {
    let mtf: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..256).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < 256_usize) {
            'for_body: {
                (*mtf.borrow_mut())[(i) as usize] = (i as u8);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < v_len) {
            'for_body: {
                let mut index: u8 = (elem!(v, i).read());
                elem!(v, i).write({ (*mtf.borrow())[(index) as usize] });
                if (index != 0) {
                    ({ MoveToFront_207(mtf.decay(), index) });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn DecodeContextMap_188(
    entropy: LvalueRef<Const<brunsli_HuffmanDecodingData>>,
    mut max_run_length_prefix: usize,
    mut index: Ptr<usize>,
    mut context_map: Ptr<CxxVector<u8>>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
) -> brunsli_BrunsliStatus {
    let entropy = entropy.as_pointer();
    let i: Ptr<usize> = (index).clone();
    let mut map: Ptr<u8> = CxxVector::data(((context_map).clone()).bind_lvalue());
    let mut length: usize = CxxVector::size(((context_map).clone()).bind_lvalue_const());
    'loop_: while ({ (i.read()) } < { length }) {
        if !({
            BrunsliBitReaderCanRead_134(
                (br).clone(),
                ((15_usize).wrapping_add(max_run_length_prefix)).wrapping_add(1_usize),
            )
        }) {
            return brunsli_BrunsliStatus_BRUNSLI_NOT_ENOUGH_DATA;
        }
        let mut code: u32 = (({
            brunsli_HuffmanDecodingData::ReadSymbol(
                LvalueRef::bind((entropy).clone()),
                (br).clone(),
            )
        }) as u32);
        if (code == 0_u32) {
            elem!(map, (i.read())).write(0_u8);
            i.with_mut(|__v| {
                __v.prefix_inc();
            });
        } else if ((code as usize) <= max_run_length_prefix) {
            let mut reps: usize = ((((1_u32 as u32).wrapping_add((1_u32 << code)))
                .wrapping_add(((({ BrunsliBitReaderRead_126((br).clone(), code) }) as i32) as u32)))
                as usize);
            'loop_: while ((*reps.prefix_dec()) != 0) {
                if ({ (i.read()) } >= { length }) {
                    return brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN;
                }
                elem!(map, (i.read())).write(0_u8);
                i.with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        } else {
            elem!(map, (i.read()))
                .write((((code as usize).wrapping_sub(max_run_length_prefix)) as u8));
            i.with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    if (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) != 0) {
        ({ InverseMoveToFrontTransform_208((map).clone(), length) });
    }
    return if ({ BrunsliBitReaderIsHealthy_132(br) }) {
        brunsli_BrunsliStatus_BRUNSLI_OK
    } else {
        brunsli_BrunsliStatus_BRUNSLI_INVALID_BRN
    };
}
pub fn GetPopulationCountPrecision_209(mut logcount: u32) -> u32 {
    return (((logcount).wrapping_add(1_u32)) >> 1);
}
thread_local!(
    pub static kLengthTree_210: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
thread_local!(
    pub static kLogCountTree_211: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
pub fn ReadShortHuffmanCode_212(mut br: Ptr<brunsli_BrunsliBitReader>, mut tree: Ptr<i8>) -> usize {
    let mut pos: usize = 0_usize;
    let mut delta: i8 = 1_i8;
    'loop_: while ((delta as i32) > 0) {
        pos = {
            (pos).wrapping_add(
                (((delta as u32).wrapping_add(({ BrunsliBitReaderRead_126((br).clone(), 1_u32) })))
                    as usize),
            )
        };
        delta = (elem!(tree, pos).read());
    }
    return (-(delta as i32) as usize);
}
pub fn ReadHistogram_189(
    mut precision_bits: u32,
    mut counts: Ptr<CxxVector<u32>>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
) -> bool {
    if !(!(CxxVector::empty(((counts).clone()).bind_lvalue_const()))) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"histogram_decode.cc"),
                41,
                Ptr::<i8>::from_string_literal(b"ReadHistogram"),
            )
        });
        'loop_: while true {}
    };
    let mut space: u32 = (1_u32 << precision_bits);
    let mut length: usize = CxxVector::size(((counts).clone()).bind_lvalue_const());
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_1 = Rc::new(RefCell::new(0))),) {
            (__tmp_0,) => {
                let __it = (temporary!(
                    __tmp_2 = Rc::new(RefCell::new(CxxVector::begin(
                        ((counts).clone()).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_3 = Rc::new(RefCell::new(CxxVector::end(
                        ((counts).clone()).bind_lvalue()
                    )))
                ))
                .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <u32 as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        ((__tmp_0).clone()).clone().bind_lvalue_const(),
                    );
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
            }
        }
    };
    let mut histogram: Ptr<u32> = CxxVector::data(((counts).clone()).bind_lvalue());
    let mut simple_code: i32 = (({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as i32);
    if (simple_code == 1) {
        let mut max_bits_counter: usize = (length).wrapping_sub(1_usize);
        let mut max_bits: u32 = 0_u32;
        let mut symbols: [i32; 2] = [0_i32; 2];
        let mut num_symbols: usize = ((({ BrunsliBitReaderRead_126((br).clone(), 1_u32) })
            .wrapping_add((1_u32 as u32))) as usize);
        'loop_: while (max_bits_counter != 0) {
            max_bits_counter >>= 1;
            max_bits.prefix_inc();
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < num_symbols) {
                'for_body: {
                    symbols[(i) as usize] =
                        (((({ BrunsliBitReaderRead_126((br).clone(), max_bits) }) as usize)
                            .wrapping_rem(length)) as i32);
                }
                i.prefix_inc();
            }
        }
        if (num_symbols == 1_usize) {
            elem!(histogram, symbols[(0) as usize]).write(space);
        } else {
            if (symbols[(0) as usize] == symbols[(1) as usize]) {
                return false;
            }
            let mut value: u32 = ({ BrunsliBitReaderRead_126((br).clone(), precision_bits) });
            elem!(histogram, symbols[(0) as usize]).write(value);
            elem!(histogram, symbols[(1) as usize]).write((space).wrapping_sub(value));
        }
    } else {
        let mut real_length: usize =
            ({ ReadShortHuffmanCode_212((br).clone(), kLengthTree_210.with(|v| v.decay())) });
        let mut total_count: u32 = 0_u32;
        let mut log_counts: [u32; 18] = [0_u32; 18];
        let mut omit_pos: usize = 0_usize;
        if !(real_length > 2_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"histogram_decode.cc"),
                    74,
                    Ptr::<i8>::from_string_literal(b"ReadHistogram"),
                )
            });
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < real_length) {
                'for_body: {
                    log_counts[(i) as usize] = (({
                        ReadShortHuffmanCode_212(
                            (br).clone(),
                            kLogCountTree_211.with(|v| v.decay()),
                        )
                    }) as u32);
                    if (log_counts[(i) as usize] > log_counts[(omit_pos) as usize]) {
                        omit_pos = i;
                    }
                }
                i.prefix_inc();
            }
        }
        if !(omit_pos >= 0_usize) {
            ({
                BrunsliDumpAndAbort_79(
                    Ptr::<i8>::from_string_literal(b"histogram_decode.cc"),
                    80,
                    Ptr::<i8>::from_string_literal(b"ReadHistogram"),
                )
            });
            'loop_: while true {}
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < real_length) {
                'for_body: {
                    let mut code: u32 = log_counts[(i) as usize];
                    if (i == omit_pos) {
                        break 'for_body;
                    } else if (code == 0_u32) {
                        break 'for_body;
                    } else if (code == 1_u32) {
                        elem!(histogram, i).write(1_u32);
                    } else {
                        let mut bit_count: u32 =
                            ({ GetPopulationCountPrecision_209((code).wrapping_sub(1_u32)) });
                        let __rhs = (1_u32 << ((code).wrapping_sub(1_u32))).wrapping_add(
                            ({ ({ BrunsliBitReaderRead_126((br).clone(), bit_count) }) } << {
                                (((code).wrapping_sub(1_u32)).wrapping_sub(bit_count))
                            }),
                        );
                        elem!(histogram, i).write(__rhs);
                    }
                    total_count = { (total_count).wrapping_add((elem!(histogram, i).read())) };
                }
                i.prefix_inc();
            }
        }
        if (total_count >= space) {
            return false;
        }
        elem!(histogram, omit_pos).write((space).wrapping_sub(total_count));
    }
    return ({ BrunsliBitReaderIsHealthy_132(br) });
}
impl brunsli_Arena_brunsli_HuffmanCode_ {
    pub fn data(this: LvalueRef<Self>) -> Ptr<brunsli_HuffmanCode> {
        let this = this.as_pointer();
        return (this.with(|__s| __s.storage.clone())).decay();
    }
}
thread_local!(
    pub static kCodeLengthCodes_213: Value<i32> = Rc::new(RefCell::new(18));
);
thread_local!(
    pub static kCodeLengthCodeOrder_214: Value<Box<[u8]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            1_u8, 2_u8, 3_u8, 4_u8, 0_u8, 5_u8, 17_u8, 6_u8, 16_u8, 7_u8, 8_u8, 9_u8, 10_u8, 11_u8,
            12_u8, 13_u8, 14_u8, 15_u8,
        ])));
);
thread_local!(
    pub static kDefaultCodeLength_215: Value<u8> = Rc::new(RefCell::new(8_u8));
);
thread_local!(
    pub static kCodeLengthRepeatCode_216: Value<u8> = Rc::new(RefCell::new(16_u8));
);
pub fn ReadHuffmanCodeLengths_217(
    mut code_length_code_lengths: Ptr<u8>,
    mut num_symbols: usize,
    mut code_lengths: Ptr<u8>,
    mut br: Ptr<brunsli_BrunsliBitReader>,
) -> bool {
    let mut symbol: usize = 0_usize;
    let mut prev_code_len: u8 = kDefaultCodeLength_215.with(|rc| *rc.borrow());
    let mut repeat: usize = 0_usize;
    let mut repeat_code_len: u8 = 0_u8;
    let mut kFullSpace: i32 = (1 << 15);
    let mut space: i32 = kFullSpace;
    let table: Value<Box<[brunsli_HuffmanCode]>> = Rc::new(RefCell::new(
        (0..32)
            .map(|_| <brunsli_HuffmanCode>::default())
            .collect::<Box<[brunsli_HuffmanCode]>>(),
    ));
    let counts: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u16; 16])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < kCodeLengthCodes_213.with(|rc| *rc.borrow())) {
            'for_body: {
                (*counts.borrow_mut())[(elem!(code_length_code_lengths, i).read()) as usize]
                    .prefix_inc();
            }
            i.prefix_inc();
        }
    }
    if !(({
        BuildHuffmanTable_218(
            table.decay(),
            5_usize,
            (code_length_code_lengths).clone(),
            (kCodeLengthCodes_213.with(|rc| *rc.borrow()) as usize),
            (counts.decay().offset(0)),
        )
    }) != 0)
    {
        return false;
    }
    'loop_: while (symbol < num_symbols) && (space > 0) {
        let mut p: Ptr<brunsli_HuffmanCode> = table.decay();
        let mut code_len: u8 = 0_u8;
        p += ({ BrunsliBitReaderGet_124((br).clone(), 5_u32) });
        ({ BrunsliBitReaderDrop_125((br).clone(), (p.with(|__s| __s.bits) as u32)) });
        code_len = (p.with(|__s| __s.value) as u8);
        if ((code_len as i32) < (kCodeLengthRepeatCode_216.with(|rc| *rc.borrow()) as i32)) {
            repeat = 0_usize;
            elem!(code_lengths, symbol.postfix_inc()).write(code_len);
            if ((code_len as i32) != 0) {
                prev_code_len = code_len;
                space -= (kFullSpace >> (code_len as i32));
            }
        } else {
            let mut extra_bits: u32 = (((code_len as i32) - 14) as u32);
            let mut old_repeat: usize = 0_usize;
            let mut repeat_delta: usize = 0_usize;
            let mut new_len: u8 = 0_u8;
            if ((code_len as i32) == (kCodeLengthRepeatCode_216.with(|rc| *rc.borrow()) as i32)) {
                new_len = prev_code_len;
            }
            if ((repeat_code_len as i32) != (new_len as i32)) {
                repeat = 0_usize;
                repeat_code_len = new_len;
            }
            old_repeat = repeat;
            if (repeat > 0_usize) {
                repeat = { (repeat).wrapping_sub(2_usize) };
                repeat <<= extra_bits;
            }
            repeat = {
                (repeat).wrapping_add(
                    ((({ BrunsliBitReaderRead_126((br).clone(), extra_bits) })
                        .wrapping_add((3_u32 as u32))) as usize),
                )
            };
            repeat_delta = (repeat).wrapping_sub(old_repeat);
            if ((symbol).wrapping_add(repeat_delta) > num_symbols) {
                return false;
            }
            {
                let mut __tmp_0 = { (code_lengths.offset((symbol) as isize)).to_any() };
                (__tmp_0).memset((repeat_code_len as i32) as u8, (repeat_delta));
                ((__tmp_0).clone())
            };
            symbol = { (symbol).wrapping_add(repeat_delta) };
            if ((repeat_code_len as i32) != 0) {
                space -= ((((repeat_delta).wrapping_mul((kFullSpace as usize))) as i32)
                    >> (repeat_code_len as i32));
            }
        }
    }
    if (space != 0) {
        return false;
    }
    {
        let mut __tmp_1 = { (code_lengths.offset((symbol) as isize)).to_any() };
        (__tmp_1).memset((0) as u8, ((num_symbols).wrapping_sub(symbol)));
        ((__tmp_1).clone())
    };
    return ({ BrunsliBitReaderIsHealthy_132(br) });
}
pub fn ReadSimpleCode_219(
    mut alphabet_size: u16,
    mut br: Ptr<brunsli_BrunsliBitReader>,
    mut table: Ptr<brunsli_HuffmanCode>,
) -> bool {
    let mut max_bits: u32 = (if ((alphabet_size as u32) > 1_u32) {
        (({ Log2FloorNonZero_74((alphabet_size as u32).wrapping_sub((1_u32 as u32))) }) + 1)
    } else {
        0
    } as u32);
    let mut num_symbols: usize =
        ((({ BrunsliBitReaderRead_126((br).clone(), 2_u32) }).wrapping_add(1_u32)) as usize);
    let symbols: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u16; 4])));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_symbols) {
            'for_body: {
                let mut symbol: u16 =
                    (({ BrunsliBitReaderRead_126((br).clone(), max_bits) }) as u16);
                if ((symbol as i32) >= (alphabet_size as i32)) {
                    return false;
                }
                (*symbols.borrow_mut())[(i) as usize] = symbol;
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (num_symbols).wrapping_sub(1_usize)) {
            'for_body: {
                {
                    let mut j: usize = (i).wrapping_add(1_usize);
                    'loop_: while (j < num_symbols) {
                        'for_body: {
                            if (((*symbols.borrow())[(i) as usize] as i32)
                                == ((*symbols.borrow())[(j) as usize] as i32))
                            {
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
    if (num_symbols == 4_usize) {
        num_symbols = {
            (num_symbols)
                .wrapping_add((({ BrunsliBitReaderRead_126((br).clone(), 1_u32) }) as usize))
        };
    }
    let swap_symbols: Value<FnPtr<fn(usize, usize)>> = Rc::new(RefCell::new(lambda!(
        {
            let symbols: Ptr<u16> = symbols.decay();
        },
        |mut i: usize, mut j: usize| {
            let mut t: u16 = (elem!(symbols, j).read());
            elem!(symbols, j).write((elem!(symbols, i).read()));
            elem!(symbols, i).write(t);
        }
    )));
    let mut table_size: usize = 1_usize;
    'switch: {
        match { num_symbols } {
            __v if __v == 1_usize => {
                elem!(table, 0).write({
                    brunsli_HuffmanCode {
                        bits: 0_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                break 'switch;
            }
            __v if __v == 2_usize => {
                if (((*symbols.borrow())[(0) as usize] as i32)
                    > ((*symbols.borrow())[(1) as usize] as i32))
                {
                    ({ (*swap_symbols.borrow()).call(0_usize, 1_usize) });
                }
                elem!(table, 0).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 1).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(1) as usize],
                    }
                });
                table_size = 2_usize;
                break 'switch;
            }
            __v if __v == 3_usize => {
                if (((*symbols.borrow())[(1) as usize] as i32)
                    > ((*symbols.borrow())[(2) as usize] as i32))
                {
                    ({ (*swap_symbols.borrow()).call(1_usize, 2_usize) });
                }
                elem!(table, 0).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 2).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 1).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(1) as usize],
                    }
                });
                elem!(table, 3).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(2) as usize],
                    }
                });
                table_size = 4_usize;
                break 'switch;
            }
            __v if __v == 4_usize => {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < 3_usize) {
                        'for_body: {
                            {
                                let mut j: usize = (i).wrapping_add(1_usize);
                                'loop_: while (j < 4_usize) {
                                    'for_body: {
                                        if (((*symbols.borrow())[(i) as usize] as i32)
                                            > ((*symbols.borrow())[(j) as usize] as i32))
                                        {
                                            ({ (*swap_symbols.borrow()).call(i, j) });
                                        }
                                    }
                                    j.prefix_inc();
                                }
                            }
                        }
                        i.prefix_inc();
                    }
                }
                elem!(table, 0).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 2).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(1) as usize],
                    }
                });
                elem!(table, 1).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(2) as usize],
                    }
                });
                elem!(table, 3).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(3) as usize],
                    }
                });
                table_size = 4_usize;
                break 'switch;
            }
            __v if __v == 5_usize => {
                if (((*symbols.borrow())[(2) as usize] as i32)
                    > ((*symbols.borrow())[(3) as usize] as i32))
                {
                    ({ (*swap_symbols.borrow()).call(2_usize, 3_usize) });
                }
                elem!(table, 0).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 1).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(1) as usize],
                    }
                });
                elem!(table, 2).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 3).write({
                    brunsli_HuffmanCode {
                        bits: 3_u8,
                        value: (*symbols.borrow())[(2) as usize],
                    }
                });
                elem!(table, 4).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 5).write({
                    brunsli_HuffmanCode {
                        bits: 2_u8,
                        value: (*symbols.borrow())[(1) as usize],
                    }
                });
                elem!(table, 6).write({
                    brunsli_HuffmanCode {
                        bits: 1_u8,
                        value: (*symbols.borrow())[(0) as usize],
                    }
                });
                elem!(table, 7).write({
                    brunsli_HuffmanCode {
                        bits: 3_u8,
                        value: (*symbols.borrow())[(3) as usize],
                    }
                });
                table_size = 8_usize;
                break 'switch;
            }
            _ => {
                return false;
            }
        }
    };
    let mut goal_size: u32 = (1_u32 << kHuffmanTableBits_21.with(|rc| *rc.borrow()));
    'loop_: while (table_size != (goal_size as usize)) {
        {
            let mut __tmp_2 = { (table.offset((table_size) as isize)).to_any() };
            (__tmp_2).memcpy(
                &((table.offset((0) as isize)).to_any()),
                ((table_size as u64).wrapping_mul((4usize as u64)) as usize),
            );
            ((__tmp_2).clone())
        };
        table_size <<= 1;
    }
    return ({ BrunsliBitReaderIsHealthy_132(br) });
}
impl brunsli_HuffmanDecodingData {
    pub fn ReadFromBitStream(
        this: LvalueRef<Self>,
        mut alphabet_size: usize,
        mut br: Ptr<brunsli_BrunsliBitReader>,
        mut arena: Ptr<brunsli_Arena_brunsli_HuffmanCode_>,
    ) -> bool {
        let this = this.as_pointer();
        object!(
            local_arena,
            brunsli_Arena_brunsli_HuffmanCode_::constructor_1()
        );
        if (arena).is_null() {
            arena = (local_arena.as_pointer());
        }
        if (alphabet_size > ((1 << kMaxHuffmanBits_22.with(|rc| *rc.borrow())) as usize)) {
            return false;
        }
        object!(code_lengths, (CxxVector<u8>), |code_lengths| {
            Constructor::construct(
                (code_lengths.clone()),
                (
                    (alphabet_size),
                    ((Rc::new(RefCell::new(0_u8))).as_pointer()).bind_lvalue_const(),
                ),
            )
        });
        let mut simple_code_or_skip: u32 = ({ BrunsliBitReaderRead_126((br).clone(), 2_u32) });
        if (simple_code_or_skip == 1_u32) {
            CxxVector::resize(
                (field_ptr!(this, table_)).bind_lvalue(),
                ((1_u32 << kHuffmanTableBits_21.with(|rc| *rc.borrow())) as usize),
            );
            return ({
                ReadSimpleCode_219(
                    (alphabet_size as u16),
                    br,
                    CxxVector::data((field_ptr!(this, table_)).bind_lvalue()),
                )
            });
        }
        let code_length_code_lengths: Value<Box<[u8]>> =
            Rc::new(RefCell::new(Box::<[_]>::from([0_u8; 18])));
        let mut space: i32 = 32;
        let mut num_codes: i32 = 0;
        {
            let mut i: usize = (simple_code_or_skip as usize);
            'loop_: while (i < (kCodeLengthCodes_213.with(|rc| *rc.borrow()) as usize))
                && (space > 0)
            {
                'for_body: {
                    let mut code_len_idx: i32 = (({
                        let __idx0 = (i) as usize;
                        kCodeLengthCodeOrder_214.with(|rc| rc.borrow()[__idx0])
                    }) as i32);
                    let mut p: Ptr<brunsli_HuffmanCode> = huff_220.with(|v| v.decay());
                    let mut v: u8 = 0_u8;
                    p += ({ BrunsliBitReaderGet_124((br).clone(), 4_u32) });
                    ({ BrunsliBitReaderDrop_125((br).clone(), (p.with(|__s| __s.bits) as u32)) });
                    v = (p.with(|__s| __s.value) as u8);
                    (*code_length_code_lengths.borrow_mut())[(code_len_idx) as usize] = v;
                    if ((v as i32) != 0) {
                        space = { ((space as u32).wrapping_sub((32_u32 >> (v as i32)))) as i32 };
                        num_codes.prefix_inc();
                    }
                }
                i.prefix_inc();
            }
        }
        let mut ok: bool = ((num_codes == 1) || (space == 0))
            && ({
                ReadHuffmanCodeLengths_217(
                    code_length_code_lengths.decay(),
                    alphabet_size,
                    (CxxVector::element((code_lengths.as_pointer()).bind_lvalue(), (0_usize))),
                    (br).clone(),
                )
            });
        if (!(ok)) || (!({ BrunsliBitReaderIsHealthy_132((br).clone()) })) {
            return false;
        }
        let counts: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_u16; 16])));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < alphabet_size) {
                'for_body: {
                    (*counts.borrow_mut())[(CxxVector::element(
                        (code_lengths.as_pointer()).bind_lvalue(),
                        (i),
                    )
                    .read()) as usize]
                        .prefix_inc();
                }
                i.prefix_inc();
            }
        }
        ({
            brunsli_Arena_brunsli_HuffmanCode_::reserve(
                LvalueRef::bind((arena).clone()),
                (alphabet_size).wrapping_add(376_usize),
            )
        });
        let mut table_size: u32 = ({
            BuildHuffmanTable_218(
                ({ brunsli_Arena_brunsli_HuffmanCode_::data(LvalueRef::bind((arena).clone())) }),
                (kHuffmanTableBits_21.with(|rc| *rc.borrow()) as usize),
                (CxxVector::element((code_lengths.as_pointer()).bind_lvalue(), (0_usize))),
                alphabet_size,
                (counts.decay().offset(0)),
            )
        });
        {
            temporary!(__tmp_4: Value<Ptr< brunsli_HuffmanCode > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<Ptr< brunsli_HuffmanCode > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<CxxVector<brunsli_HuffmanCode> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                (field_ptr!(this, table_)).bind_lvalue(),
                (temporary!(__tmp_3, {
                    Constructor::construct((__tmp_3.as_pointer()), ());
                    let __pos: Value<RandomAccessIterator<brunsli_HuffmanCode>> = Rc::new(
                        RefCell::new(CxxVector::end((__tmp_3.as_pointer()).bind_lvalue())),
                    );
                    CxxVector::insert_iterators(
                        (__tmp_3.as_pointer()).bind_lvalue(),
                        ParameterObject::bind(__pos.as_pointer()),
                        (temporary!(
                            __tmp_4 = Rc::new(RefCell::new(
                                ({
                                    brunsli_Arena_brunsli_HuffmanCode_::data(LvalueRef::bind(
                                        (arena).clone(),
                                    ))
                                })
                            ))
                        ))
                        .bind_parameter_object(),
                        (temporary!(
                            __tmp_5 = Rc::new(RefCell::new(
                                ({
                                    brunsli_Arena_brunsli_HuffmanCode_::data(LvalueRef::bind(
                                        (arena).clone(),
                                    ))
                                })
                                .offset((table_size) as isize)
                            ))
                        ))
                        .bind_parameter_object(),
                    );
                }))
                .bind_rvalue(),
            )
            .as_pointer()
        };
        return (table_size > 0_u32);
    }
}
impl brunsli_HuffmanDecodingData {
    pub fn ReadSymbol(this: LvalueRef<Const<Self>>, mut br: Ptr<brunsli_BrunsliBitReader>) -> u16 {
        let this = this.as_pointer();
        let mut n_bits: u32 = 0_u32;
        let mut table: Ptr<brunsli_HuffmanCode> =
            CxxVector::data_const((field_ptr!(this, table_)).bind_lvalue_const());
        table += ({
            BrunsliBitReaderGet_124((br).clone(), kHuffmanTableBits_21.with(|rc| *rc.borrow()))
        });
        n_bits = (table.with(|__s| __s.bits) as u32);
        if (n_bits > kHuffmanTableBits_21.with(|rc| *rc.borrow())) {
            ({
                BrunsliBitReaderDrop_125((br).clone(), kHuffmanTableBits_21.with(|rc| *rc.borrow()))
            });
            n_bits = { (n_bits).wrapping_sub(kHuffmanTableBits_21.with(|rc| *rc.borrow())) };
            table += (table.with(|__s| __s.value) as i32);
            table += ({ BrunsliBitReaderGet_124((br).clone(), n_bits) });
        }
        ({ BrunsliBitReaderDrop_125((br).clone(), (table.with(|__s| __s.bits) as u32)) });
        return table.with(|__s| __s.value);
    }
}
thread_local!(
    static huff_220: Value<Box<[brunsli_HuffmanCode]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
impl Constructor<(LvalueRef<Self>,)> for brunsli_HuffmanCode {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for brunsli_HuffmanCode {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn GetNextKey_221(mut key: i32, mut len: usize) -> i32 {
    let mut step: i32 = ((1_u32 << ((len).wrapping_sub(1_usize))) as i32);
    'loop_: while ((key & step) != 0) {
        step >>= 1;
    }
    return ((key & (step - 1)) + step);
}
pub fn ReplicateValue_222(
    mut table: Ptr<brunsli_HuffmanCode>,
    mut step: i32,
    mut end: i32,
    mut code: brunsli_HuffmanCode,
) {
    let mut __do_while = true;
    'loop_: while __do_while || (end > 0) {
        __do_while = false;
        end -= step;
        elem!(table, end).write(code);
    }
}
pub fn NextTableBitSize_223(mut count: Ptr<u16>, mut len: usize, mut root_bits: usize) -> usize {
    let mut left: usize = (1_usize << ((len).wrapping_sub(root_bits)));
    'loop_: while (len < kMaxHuffmanBits_22.with(|rc| *rc.borrow())) {
        if ({ left } <= { ((elem!(count, len).read()) as usize) }) {
            break;
        }
        left = { (left).wrapping_sub(((elem!(count, len).read()) as usize)) };
        len.prefix_inc();
        left <<= 1;
    }
    return (len).wrapping_sub(root_bits);
}
pub fn BuildHuffmanTable_218(
    mut root_table: Ptr<brunsli_HuffmanCode>,
    mut root_bits: usize,
    mut code_lengths: Ptr<u8>,
    mut code_lengths_size: usize,
    mut count: Ptr<u16>,
) -> u32 {
    let mut code: brunsli_HuffmanCode = <brunsli_HuffmanCode>::default();
    let mut table: Ptr<brunsli_HuffmanCode> = Ptr::<brunsli_HuffmanCode>::null();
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
    if (code_lengths_size > ((1_u32 << kMaxHuffmanBits_22.with(|rc| *rc.borrow())) as usize)) {
        return 0_u32;
    }
    object!(sorted_storage, (CxxVector<u16>), |sorted_storage| {
        Constructor::construct((sorted_storage.clone()), ((code_lengths_size),))
    });
    let mut sorted: Ptr<u16> = CxxVector::data((sorted_storage.as_pointer()).bind_lvalue());
    {
        let mut sum: u16 = 0_u16;
        len = 1_usize;
        'loop_: while (len <= kMaxHuffmanBits_22.with(|rc| *rc.borrow())) {
            'for_body: {
                offset[(len) as usize] = sum;
                if ((elem!(count, len).read()) != 0) {
                    sum = (({ (sum as i32) } + { ((elem!(count, len).read()) as i32) }) as u16);
                    max_length = len;
                }
            }
            len.postfix_inc();
        }
    }
    symbol = 0_usize;
    'loop_: while (symbol < code_lengths_size) {
        'for_body: {
            if (((elem!(code_lengths, symbol).read()) as i32) != 0) {
                elem!(
                    sorted,
                    offset[(elem!(code_lengths, symbol).read()) as usize].postfix_inc()
                )
                .write((symbol as u16));
            }
        }
        symbol.postfix_inc();
    }
    table = (root_table).clone();
    table_bits = root_bits;
    table_size = ((1_u32 << table_bits) as i32);
    total_size = table_size;
    if ((offset[(kMaxHuffmanBits_22.with(|rc| *rc.borrow())) as usize] as i32) == 1) {
        code.bits = 0_u8;
        code.value = (elem!(sorted, 0).read());
        key = 0;
        'loop_: while (key < total_size) {
            'for_body: {
                elem!(table, key).write(code);
            }
            key.prefix_inc();
        }
        return (total_size as u32);
    }
    if (table_bits > max_length) {
        table_bits = max_length;
        table_size = ((1_u32 << table_bits) as i32);
    }
    key = 0;
    symbol = 0_usize;
    code.bits = 1_u8;
    step = 2;
    let mut __do_while = true;
    'loop_: while __do_while || (((*code.bits.prefix_inc()) as usize) <= table_bits) {
        __do_while = false;
        'loop_: while (((elem!(count, code.bits).read()) as i32) != 0) {
            'for_body: {
                code.value = (elem!(sorted, symbol.postfix_inc()).read());
                ({ ReplicateValue_222((table.offset((key) as isize)), step, table_size, code) });
                key = ({ GetNextKey_221(key, (code.bits as usize)) });
            }
            elem!(count, code.bits).with_mut(|__v| {
                __v.prefix_dec();
            });
        }
        step <<= 1;
    }
    'loop_: while (total_size != table_size) {
        {
            let mut __tmp_0 = { (table.offset((table_size) as isize)).to_any() };
            (__tmp_0).memcpy(
                &((table.offset((0) as isize)).to_any()),
                ((table_size as usize).wrapping_mul((4usize as usize))),
            );
            ((__tmp_0).clone())
        };
        table_size <<= 1;
    }
    mask = (total_size - 1);
    low = -1_i32;
    {
        len = (root_bits).wrapping_add(1_usize);
        step = 2
    };
    'loop_: while (len <= max_length) {
        'for_body: {
            'loop_: while (((elem!(count, len).read()) as i32) != 0) {
                'for_body: {
                    if ((key & mask) != low) {
                        table += table_size;
                        table_bits = ({ NextTableBitSize_223((count).clone(), len, root_bits) });
                        table_size = ((1_u32 << table_bits) as i32);
                        total_size += table_size;
                        low = (key & mask);
                        field!(elem!(root_table, low), bits)
                            .write((((table_bits).wrapping_add(root_bits)) as u8));
                        field!(elem!(root_table, low), value).write(
                            (({ (((table).clone() - (root_table).clone()) as i64) } - {
                                (low as i64)
                            }) as u16),
                        );
                    }
                    code.bits = (((len).wrapping_sub(root_bits)) as u8);
                    code.value = (elem!(sorted, symbol.postfix_inc()).read());
                    ({
                        ReplicateValue_222(
                            (table.offset((key >> root_bits) as isize)),
                            step,
                            table_size,
                            code,
                        )
                    });
                    key = ({ GetNextKey_221(key, len) });
                }
                elem!(count, len).with_mut(|__v| {
                    __v.prefix_dec();
                });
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
    pub fn constructor_1_1(this: Ptr<Self>, bytes: LvalueRef<Const<CxxVector<u8>>>) {
        let bytes = bytes.as_pointer();
        field!(this, next).write(Ptr::<u8>::null());
        field!(this, len).write(CxxVector::size(((bytes).clone()).bind_lvalue_const()));
        field!(this, buffer).write(None);
        let mut src: AnyPtr =
            (CxxVector::data_const(((bytes).clone()).bind_lvalue_const())).to_any();
        field!(this, next).write(src.reinterpret_cast::<u8>());
    }
}
thread_local!(
    pub static kJpegPrecision_224: Value<i32> = Rc::new(RefCell::new(8));
);
thread_local!(
    pub static kBitWriterChunkSize_225: Value<usize> = Rc::new(RefCell::new(16384_usize));
);
pub fn DivCeil_226(mut a: i32, mut b: i32) -> i32 {
    return (((a + b) - 1) / b);
}
pub fn HasZeroByte_227(mut x: u64) -> u64 {
    return ((((x).wrapping_sub((72340172838076673_u64 as u64))) & !x) & 9259542123273814144_u64);
}
pub fn BitWriterInit_228(
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
    mut output_queue: Ptr<Vec<brunsli_internal_dec_OutputChunk>>,
) {
    field!(bw, output).write((output_queue).clone());
    {
        temporary!(__tmp_0: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                brunsli_internal_dec_OutputChunk::constructor_3(
                    __tmp_0.as_pointer(),
                    kBitWriterChunkSize_225.with(|rc| *rc.borrow())
                )
            );
            assign!(*field_ptr!(bw, chunk) = RvalueRef(__tmp_0))
        })
    };
    field!(bw, pos).write(0_usize);
    field!(bw, put_buffer).write(0_u64);
    field!(bw, put_bits).write(64);
    field!(bw, healthy).write(true);
    let __rhs =
        CxxVector::data(((bw.with(|__s| __s.chunk.buffer.clone())).as_pointer()).bind_lvalue());
    field!(bw, data).write(__rhs);
}
pub fn SwapBuffer_229(mut bw: Ptr<brunsli_internal_dec_BitWriter>) {
    field!(field!(bw, chunk), len).write(bw.with(|__s| __s.pos));
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        (<RvalueRef<brunsli_internal_dec_OutputChunk>>::bind(
            field_ptr!(bw, chunk),
        ),),
    );
    {
        temporary!(__tmp_1: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_1,
                brunsli_internal_dec_OutputChunk::constructor_3(
                    __tmp_1.as_pointer(),
                    kBitWriterChunkSize_225.with(|rc| *rc.borrow())
                )
            );
            assign!(*field_ptr!(bw, chunk) = RvalueRef(__tmp_1))
        })
    };
    let __rhs =
        CxxVector::data(((bw.with(|__s| __s.chunk.buffer.clone())).as_pointer()).bind_lvalue());
    field!(bw, data).write(__rhs);
    field!(bw, pos).write(0_usize);
}
pub fn Reserve_230(mut bw: Ptr<brunsli_internal_dec_BitWriter>, mut n_bytes: usize) {
    if ((({ ((bw.with(|__s| __s.pos)).wrapping_add(n_bytes)) } > {
        kBitWriterChunkSize_225.with(|rc| *rc.borrow())
    }) as i64)
        != 0)
    {
        ({ SwapBuffer_229((bw).clone()) });
    }
}
pub fn EmitByte_231(mut bw: Ptr<brunsli_internal_dec_BitWriter>, mut byte: i32) {
    elem!(
        bw.with(|__s| __s.data.clone()),
        field!(bw, pos).with_mut(|__v| __v.postfix_inc())
    )
    .write((byte as u8));
    if (byte == 255) {
        elem!(
            bw.with(|__s| __s.data.clone()),
            field!(bw, pos).with_mut(|__v| __v.postfix_inc())
        )
        .write(0_u8);
    }
}
pub fn DischargeBitBuffer_232(mut bw: Ptr<brunsli_internal_dec_BitWriter>) {
    ({ Reserve_230((bw).clone(), 12_usize) });
    if (({ HasZeroByte_227((!bw.with(|__s| __s.put_buffer) | 65535_u64)) }) != 0) {
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 56) & 255_u64) as i32),
            )
        });
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 48) & 255_u64) as i32),
            )
        });
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 40) & 255_u64) as i32),
            )
        });
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 32) & 255_u64) as i32),
            )
        });
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 24) & 255_u64) as i32),
            )
        });
        ({
            EmitByte_231(
                (bw).clone(),
                (((bw.with(|__s| __s.put_buffer) >> 16) & 255_u64) as i32),
            )
        });
    } else {
        elem!(bw.with(|__s| __s.data.clone()), bw.with(|__s| __s.pos))
            .write((((bw.with(|__s| __s.put_buffer) >> 56) & 255_u64) as u8));
        elem!(
            bw.with(|__s| __s.data.clone()),
            (bw.with(|__s| __s.pos)).wrapping_add(1_usize)
        )
        .write((((bw.with(|__s| __s.put_buffer) >> 48) & 255_u64) as u8));
        elem!(
            bw.with(|__s| __s.data.clone()),
            (bw.with(|__s| __s.pos)).wrapping_add(2_usize)
        )
        .write((((bw.with(|__s| __s.put_buffer) >> 40) & 255_u64) as u8));
        elem!(
            bw.with(|__s| __s.data.clone()),
            (bw.with(|__s| __s.pos)).wrapping_add(3_usize)
        )
        .write((((bw.with(|__s| __s.put_buffer) >> 32) & 255_u64) as u8));
        elem!(
            bw.with(|__s| __s.data.clone()),
            (bw.with(|__s| __s.pos)).wrapping_add(4_usize)
        )
        .write((((bw.with(|__s| __s.put_buffer) >> 24) & 255_u64) as u8));
        elem!(
            bw.with(|__s| __s.data.clone()),
            (bw.with(|__s| __s.pos)).wrapping_add(5_usize)
        )
        .write((((bw.with(|__s| __s.put_buffer) >> 16) & 255_u64) as u8));
        field!(bw, pos).write({ (bw.with(|__s| __s.pos)).wrapping_add(6_usize) });
    }
    {
        field!(bw, put_buffer).with_mut(|__v| *__v = *__v << 48)
    };
    {
        field!(bw, put_bits).with_mut(|__v| *__v = *__v + 48)
    };
}
pub fn WriteBits_233(mut bw: Ptr<brunsli_internal_dec_BitWriter>, mut nbits: i32, mut bits: u64) {
    if (nbits == 0) {
        field!(bw, healthy).write(false);
        return;
    }
    {
        field!(bw, put_bits).with_mut(|__v| *__v = *__v - nbits)
    };
    {
        let __rhs = ({ bits } << { bw.with(|__s| __s.put_bits) });
        field!(bw, put_buffer).with_mut(|__v| *__v = *__v | __rhs)
    };
    if (bw.with(|__s| __s.put_bits) <= 16) {
        ({ DischargeBitBuffer_232((bw).clone()) });
    }
}
pub fn EmitMarker_234(mut bw: Ptr<brunsli_internal_dec_BitWriter>, mut marker: i32) {
    ({ Reserve_230((bw).clone(), 2_usize) });
    if !(marker != 255) {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"jpeg_data_writer.cc"),
                133,
                Ptr::<i8>::from_string_literal(b"EmitMarker"),
            )
        });
        'loop_: while true {}
    };
    elem!(
        bw.with(|__s| __s.data.clone()),
        field!(bw, pos).with_mut(|__v| __v.postfix_inc())
    )
    .write(255_u8);
    elem!(
        bw.with(|__s| __s.data.clone()),
        field!(bw, pos).with_mut(|__v| __v.postfix_inc())
    )
    .write((marker as u8));
}
pub fn JumpToByteBoundary_235(
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
    mut pad_bits: Ptr<Ptr<i32>>,
    mut pad_bits_end: Ptr<i32>,
) -> bool {
    let mut n_bits: usize = (((bw.with(|__s| __s.put_bits) as u32) & 7_u32) as usize);
    let mut pad_pattern: u8 = 0_u8;
    if (pad_bits.read()).is_null() {
        pad_pattern = (((1_u32 << n_bits).wrapping_sub(1_u32)) as u8);
    } else {
        pad_pattern = 0_u8;
        let mut src: Ptr<i32> = (pad_bits.read());
        'loop_: while (n_bits.postfix_dec() != 0) {
            pad_pattern = { ((pad_pattern as i32) << 1) as u8 };
            if ({ (src).clone() } >= { (pad_bits_end).clone() }) {
                return false;
            }
            pad_pattern =
                { ((pad_pattern as i32) | (!(!(((src.postfix_inc()).read()) != 0)) as i32)) as u8 };
        }
        pad_bits.write((src).clone());
    }
    ({ Reserve_230((bw).clone(), 16_usize) });
    'loop_: while (bw.with(|__s| __s.put_bits) <= 56) {
        let mut c: i32 = (((bw.with(|__s| __s.put_buffer) >> 56) & 255_u64) as i32);
        ({ EmitByte_231((bw).clone(), c) });
        {
            field!(bw, put_buffer).with_mut(|__v| *__v = *__v << 8)
        };
        {
            field!(bw, put_bits).with_mut(|__v| *__v = *__v + 8)
        };
    }
    if (bw.with(|__s| __s.put_bits) < 64) {
        let mut pad_mask: i32 = ((255_u32 >> (64 - bw.with(|__s| __s.put_bits))) as i32);
        let mut c: i32 = (({ ({ (bw.with(|__s| __s.put_buffer) >> 56) } & { (!pad_mask as u64) }) }
            | { (pad_pattern as u64) }) as i32);
        ({ EmitByte_231((bw).clone(), c) });
    }
    field!(bw, put_buffer).write(0_u64);
    field!(bw, put_bits).write(64);
    return true;
}
pub fn BitWriterFinish_236(mut bw: Ptr<brunsli_internal_dec_BitWriter>) {
    if (bw.with(|__s| __s.pos) == 0_usize) {
        return;
    }
    field!(field!(bw, chunk), len).write(bw.with(|__s| __s.pos));
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        (<RvalueRef<brunsli_internal_dec_OutputChunk>>::bind(
            field_ptr!(bw, chunk),
        ),),
    );
    {
        temporary!(__tmp_2: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2,
                brunsli_internal_dec_OutputChunk::constructor_2(
                    __tmp_2.as_pointer(),
                    Ptr::<u8>::null(),
                    0_usize
                )
            );
            assign!(*field_ptr!(bw, chunk) = RvalueRef(__tmp_2))
        })
    };
    field!(bw, data).write(Ptr::<u8>::null());
    field!(bw, pos).write(0_usize);
}
pub fn DCTCodingStateInit_237(mut s: Ptr<brunsli_internal_dec_DCTCodingState>) {
    field!(s, eob_run_).write(0);
    field!(s, cur_ac_huff_).write(Ptr::<brunsli_HuffmanCodeTable>::null());
    CxxVector::clear((field_ptr!(s, refinement_bits_)).bind_lvalue());
    CxxVector::reserve((field_ptr!(s, refinement_bits_)).bind_lvalue(), (64_usize));
    field!(s, refinement_bits_count_).write(0_usize);
}
pub fn Flush_238(
    mut s: Ptr<brunsli_internal_dec_DCTCodingState>,
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
) {
    if (s.with(|__s| __s.eob_run_) > 0) {
        let mut nbits: i32 = ({ Log2FloorNonZero_74((s.with(|__s| __s.eob_run_) as u32)) });
        let mut symbol: i32 = (nbits << 4_u32);
        ({
            WriteBits_233(
                (bw).clone(),
                (array_elem!(s.with(|__s| __s.cur_ac_huff_.clone()), depth, symbol).read()),
                ((array_elem!(s.with(|__s| __s.cur_ac_huff_.clone()), code, symbol).read()) as u64),
            )
        });
        if (nbits > 0) {
            ({
                WriteBits_233(
                    (bw).clone(),
                    nbits,
                    (({ s.with(|__s| __s.eob_run_) } & { ((1 << nbits) - 1) }) as u64),
                )
            });
        }
        field!(s, eob_run_).write(0);
    }
    let mut num_words: usize = (s.with(|__s| __s.refinement_bits_count_) >> 4);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < num_words) {
            'for_body: {
                ({
                    WriteBits_233(
                        (bw).clone(),
                        16,
                        ((CxxVector::element((field_ptr!(s, refinement_bits_)).bind_lvalue(), (i))
                            .read()) as u64),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    let mut tail: usize = (s.with(|__s| __s.refinement_bits_count_) & 15_usize);
    if (tail != 0) {
        ({
            WriteBits_233(
                (bw).clone(),
                (tail as i32),
                ((CxxVector::back((field_ptr!(s, refinement_bits_)).bind_lvalue()).read()) as u64),
            )
        });
    }
    CxxVector::clear((field_ptr!(s, refinement_bits_)).bind_lvalue());
    field!(s, refinement_bits_count_).write(0_usize);
}
pub fn BufferEndOfBand_239(
    mut s: Ptr<brunsli_internal_dec_DCTCodingState>,
    mut ac_huff: Ptr<brunsli_HuffmanCodeTable>,
    mut new_bits_array: Ptr<i32>,
    mut new_bits_count: usize,
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
) -> bool {
    if (s.with(|__s| __s.eob_run_) == 0) {
        field!(s, cur_ac_huff_).write((ac_huff).clone());
    }
    field!(s, eob_run_).with_mut(|__v| {
        __v.prefix_inc();
    });
    if (new_bits_count != 0) {
        let mut new_bits: u64 = 0_u64;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < new_bits_count) {
                'for_body: {
                    new_bits =
                        ({ (new_bits << 1) } | { ((elem!(new_bits_array, i).read()) as u64) });
                }
                i.prefix_inc();
            }
        }
        let mut tail: usize = (s.with(|__s| __s.refinement_bits_count_) & 15_usize);
        if (tail != 0) {
            let mut stuff_bits_count: usize = (({
                temporary!(__tmp_4: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_5: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_5 = Rc::new(RefCell::new((new_bits_count as u64))));
                    (match (temporary!(
                        __tmp_4 = Rc::new(RefCell::new(((16_usize).wrapping_sub(tail) as u64)))
                    ),)
                    {
                        (__tmp_3,) => {
                            if LessThanComparable::is_less(
                                (__tmp_5.as_pointer()).clone().bind_lvalue_const(),
                                ((__tmp_3).clone()).clone().bind_lvalue_const(),
                            ) {
                                (__tmp_5.as_pointer())
                            } else {
                                ((__tmp_3).clone())
                            }
                        }
                    }
                    .read())
                }
            }) as usize);
            let mut stuff_bits: u16 =
                ((new_bits >> ((new_bits_count).wrapping_sub(stuff_bits_count))) as u16);
            stuff_bits = {
                ((stuff_bits as u32) & ((1_u32 << stuff_bits_count).wrapping_sub(1_u32))) as u16
            };
            let __rhs = (({
                ({
                    ((CxxVector::back((field_ptr!(s, refinement_bits_)).bind_lvalue()).read())
                        as i32)
                } << { stuff_bits_count })
            } | { (stuff_bits as i32) }) as u16);
            CxxVector::back((field_ptr!(s, refinement_bits_)).bind_lvalue()).write(__rhs);
            new_bits_count = { (new_bits_count).wrapping_sub(stuff_bits_count) };
            field!(s, refinement_bits_count_).write({
                (s.with(|__s| __s.refinement_bits_count_)).wrapping_add(stuff_bits_count)
            });
        }
        'loop_: while (new_bits_count >= 16_usize) {
            CxxVector::push_back_rvalue(
                (field_ptr!(s, refinement_bits_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    ((new_bits >> ((new_bits_count).wrapping_sub(16_usize))) as u16),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            new_bits_count = { (new_bits_count).wrapping_sub(16_usize) };
            field!(s, refinement_bits_count_)
                .write({ (s.with(|__s| __s.refinement_bits_count_)).wrapping_add(16_usize) });
        }
        if (new_bits_count != 0) {
            CxxVector::push_back_rvalue(
                (field_ptr!(s, refinement_bits_)).bind_lvalue(),
                ((Rc::new(RefCell::new(
                    ((new_bits & (((1_u32 << new_bits_count).wrapping_sub(1_u32)) as u64)) as u16),
                )))
                .as_pointer())
                .bind_rvalue(),
            );
            field!(s, refinement_bits_count_)
                .write({ (s.with(|__s| __s.refinement_bits_count_)).wrapping_add(new_bits_count) });
        }
    }
    if ({ s.with(|__s| __s.refinement_bits_count_) } > {
        ((32767 * (kDCTBlockSize_3.with(|rc| *rc.borrow()) - 1)) as usize)
    }) {
        return false;
    }
    if (s.with(|__s| __s.eob_run_) == 32767) {
        ({ Flush_238((s).clone(), (bw).clone()) });
    }
    return true;
}
pub fn BuildHuffmanCodeTable_240(
    huff: LvalueRef<Const<brunsli_JPEGHuffmanCode>>,
    mut table: Ptr<brunsli_HuffmanCodeTable>,
) -> bool {
    let huff = huff.as_pointer();
    let mut huff_code: [i32; 256] = [0_i32; 256];
    let mut huff_size: [u32; 257] = [0_u32; 257];
    let mut p: i32 = 0;
    {
        let mut l: usize = 1_usize;
        'loop_: while (l <= (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) as usize)) {
            'for_body: {
                let mut i: i32 = (elem!(field_ref!(huff, counts).decay(), l).read());
                if ((p + i) > (kJpegHuffmanAlphabetSize_8.with(|rc| *rc.borrow()) + 1)) {
                    return false;
                }
                'loop_: while (i.postfix_dec() != 0) {
                    huff_size[(p.postfix_inc()) as usize] = (l as u32);
                }
            }
            l.prefix_inc();
        }
    }
    if (p == 0) {
        return true;
    }
    let mut last_p: i32 = (p - 1);
    huff_size[(last_p) as usize] = 0_u32;
    let mut code: i32 = 0;
    let mut si: u32 = huff_size[(0) as usize];
    p = 0;
    'loop_: while (huff_size[(p) as usize] != 0) {
        'loop_: while ((huff_size[(p) as usize]) == si) {
            huff_code[(p.postfix_inc()) as usize] = code;
            code.postfix_inc();
        }
        code <<= 1;
        si.postfix_inc();
    }
    p = 0;
    'loop_: while (p < last_p) {
        'for_body: {
            let mut i: i32 = (elem!(field_ref!(huff, values).decay(), (p as usize)).read());
            array_elem!(table, depth, i).write((huff_size[(p) as usize] as i32));
            array_elem!(table, code, i).write(huff_code[(p) as usize]);
        }
        p.postfix_inc();
    }
    return true;
}
pub fn EncodeSOI_241(mut state: Ptr<brunsli_internal_dec_SerializationState>) -> bool {
    {
        temporary!(__tmp_8: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_7: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
            __v.push(
                ({
                    let __v: Value<brunsli_internal_dec_OutputChunk> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    brunsli_internal_dec_OutputChunk::constructor_7(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_6,
                            brunsli_internal_dec_OutputChunk::constructor_4(
                                __tmp_6.as_pointer(),
                                ParameterObject::bind(temporary!(
                                    __tmp_7 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_8 = Rc::new(RefCell::new(Box::<[_]>::from([
                                                255_u8, 216_u8,
                                            ])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                ))
                            )
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )
        })
    };
    return true;
}
pub fn EncodeEOI_242(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    {
        temporary!(__tmp_11: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_10: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
            __v.push(
                ({
                    let __v: Value<brunsli_internal_dec_OutputChunk> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    brunsli_internal_dec_OutputChunk::constructor_7(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_9,
                            brunsli_internal_dec_OutputChunk::constructor_4(
                                __tmp_9.as_pointer(),
                                ParameterObject::bind(temporary!(
                                    __tmp_10 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_11 = Rc::new(RefCell::new(Box::<[_]>::from([
                                                255_u8, 217_u8,
                                            ])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                ))
                            )
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )
        })
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(field_ptr!(
            jpg, tail_data
        )),),
    );
    return true;
}
pub fn EncodeSOF_243(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut marker: u8,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    if ((marker as i32) <= 194) {
        field!(state, is_progressive).write(((marker as i32) == 194));
    }
    let mut n_comps: usize = CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const());
    let mut marker_len: usize = (8_usize).wrapping_add((3_usize).wrapping_mul(n_comps));
    {
        temporary!(__tmp_12: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_12 = Rc::new(RefCell::new(((marker_len).wrapping_add(2_usize) as u64)))
            )),),
        );
    };
    let mut data: Ptr<u8> = CxxVector::data(
        (({
            {
                let __n = ((*state.upgrade().deref()).output_queue).len() - 1;
                field_ref!(state, output_queue)
                    .decay()
                    .offset((__n) as isize)
            }
            .with(|__s| __s.buffer.clone())
        })
        .as_pointer())
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    elem!(data, pos.postfix_inc()).write(255_u8);
    elem!(data, pos.postfix_inc()).write(marker);
    elem!(data, pos.postfix_inc()).write(((marker_len >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((marker_len as u8));
    elem!(data, pos.postfix_inc()).write((kJpegPrecision_224.with(|rc| *rc.borrow()) as u8));
    elem!(data, pos.postfix_inc()).write(((jpg.with(|__s| __s.height) >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((((jpg.with(|__s| __s.height) as u32) & 255_u32) as u8));
    elem!(data, pos.postfix_inc()).write(((jpg.with(|__s| __s.width) >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((((jpg.with(|__s| __s.width) as u32) & 255_u32) as u8));
    elem!(data, pos.postfix_inc()).write((n_comps as u8));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n_comps) {
            'for_body: {
                elem!(data, pos.postfix_inc()).write(
                    (CxxVector::element_const(
                        (field_ptr!(jpg, components)).bind_lvalue_const(),
                        (i),
                    )
                    .with(|__s| __s.id) as u8),
                );
                elem!(data, pos.postfix_inc()).write(
                    (({
                        (CxxVector::element_const(
                            (field_ptr!(jpg, components)).bind_lvalue_const(),
                            (i),
                        )
                        .with(|__s| __s.h_samp_factor)
                            << 4_u32)
                    } | {
                        (CxxVector::element_const(
                            (field_ptr!(jpg, components)).bind_lvalue_const(),
                            (i),
                        )
                        .with(|__s| __s.v_samp_factor))
                    }) as u8),
                );
                let mut quant_idx: usize = (CxxVector::element_const(
                    (field_ptr!(jpg, components)).bind_lvalue_const(),
                    (i),
                )
                .with(|__s| __s.quant_idx) as usize);
                if ({ quant_idx } >= {
                    CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const())
                }) {
                    return false;
                }
                elem!(data, pos.postfix_inc()).write(
                    (CxxVector::element_const(
                        (field_ptr!(jpg, quant)).bind_lvalue_const(),
                        (quant_idx),
                    )
                    .with(|__s| __s.index) as u8),
                );
            }
            i.prefix_inc();
        }
    }
    return true;
}
pub fn EncodeSOS_244(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    scan_info: LvalueRef<Const<brunsli_JPEGScanInfo>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let scan_info = scan_info.as_pointer();
    let mut n_scans: usize = scan_info.with(|__s| __s.num_components);
    let mut marker_len: usize = (6_usize).wrapping_add((2_usize).wrapping_mul(n_scans));
    {
        temporary!(__tmp_13: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_13 = Rc::new(RefCell::new(((marker_len).wrapping_add(2_usize) as u64)))
            )),),
        );
    };
    let mut data: Ptr<u8> = CxxVector::data(
        (({
            {
                let __n = ((*state.upgrade().deref()).output_queue).len() - 1;
                field_ref!(state, output_queue)
                    .decay()
                    .offset((__n) as isize)
            }
            .with(|__s| __s.buffer.clone())
        })
        .as_pointer())
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    elem!(data, pos.postfix_inc()).write(255_u8);
    elem!(data, pos.postfix_inc()).write(218_u8);
    elem!(data, pos.postfix_inc()).write(((marker_len >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((marker_len as u8));
    elem!(data, pos.postfix_inc()).write((n_scans as u8));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n_scans) {
            'for_body: {
                let si: Ptr<brunsli_JPEGComponentScanInfo> =
                    field_ref!(scan_info, components).decay().offset(i);
                if ({ (si.with(|__s| __s.comp_idx) as usize) } >= {
                    CxxVector::size((field_ptr!(jpg, components)).bind_lvalue_const())
                }) {
                    return false;
                }
                elem!(data, pos.postfix_inc()).write(
                    (CxxVector::element_const(
                        (field_ptr!(jpg, components)).bind_lvalue_const(),
                        (si.with(|__s| __s.comp_idx) as usize),
                    )
                    .with(|__s| __s.id) as u8),
                );
                elem!(data, pos.postfix_inc()).write(
                    (({ (si.with(|__s| __s.dc_tbl_idx) << 4_u32) } + {
                        si.with(|__s| __s.ac_tbl_idx)
                    }) as u8),
                );
            }
            i.prefix_inc();
        }
    }
    elem!(data, pos.postfix_inc()).write((scan_info.with(|__s| __s.Ss) as u8));
    elem!(data, pos.postfix_inc()).write((scan_info.with(|__s| __s.Se) as u8));
    elem!(data, pos.postfix_inc()).write(
        (({ (scan_info.with(|__s| __s.Ah) << 4_u32) } | { (scan_info.with(|__s| __s.Al)) }) as u8),
    );
    return true;
}
pub fn EncodeDHT_245(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let huffman_code: Ptr<CxxVector<brunsli_JPEGHuffmanCode>> = field_ptr!(jpg, huffman_code);
    let mut marker_len: usize = 2_usize;
    {
        let mut i: usize = (state.with(|__s| __s.dht_index) as usize);
        'loop_: while ({ i } < { CxxVector::size(((huffman_code).clone()).bind_lvalue_const()) }) {
            'for_body: {
                let huff: Ptr<brunsli_JPEGHuffmanCode> =
                    CxxVector::element_const(((huffman_code).clone()).bind_lvalue_const(), (i));
                marker_len = {
                    (marker_len)
                        .wrapping_add((kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) as usize))
                };
                {
                    let mut j: usize = 0_usize;
                    'loop_: while ({ j } < { 17 }) {
                        'for_body: {
                            marker_len = {
                                (marker_len).wrapping_add(
                                    ((elem!(field_ref!(huff, counts).decay(), j).read()) as usize),
                                )
                            };
                        }
                        j.prefix_inc();
                    }
                }
                if huff.with(|__s| __s.is_last) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_14: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
            (<RvalueRef<u64>>::bind(temporary!(
                __tmp_14 = Rc::new(RefCell::new(((marker_len).wrapping_add(2_usize) as u64)))
            )),),
        );
    };
    let mut data: Ptr<u8> = CxxVector::data(
        (({
            {
                let __n = ((*state.upgrade().deref()).output_queue).len() - 1;
                field_ref!(state, output_queue)
                    .decay()
                    .offset((__n) as isize)
            }
            .with(|__s| __s.buffer.clone())
        })
        .as_pointer())
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    elem!(data, pos.postfix_inc()).write(255_u8);
    elem!(data, pos.postfix_inc()).write(196_u8);
    elem!(data, pos.postfix_inc()).write(((marker_len >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((marker_len as u8));
    'loop_: while true {
        let mut huffman_code_index: usize =
            (field!(state, dht_index).with_mut(|__v| __v.postfix_inc()) as usize);
        if ({ huffman_code_index } >= {
            CxxVector::size(((huffman_code).clone()).bind_lvalue_const())
        }) {
            return false;
        }
        let huff: Ptr<brunsli_JPEGHuffmanCode> = CxxVector::element_const(
            ((huffman_code).clone()).bind_lvalue_const(),
            (huffman_code_index),
        );
        let mut index: usize = (huff.with(|__s| __s.slot_id) as usize);
        let mut huff_table: Ptr<brunsli_HuffmanCodeTable> = Ptr::<brunsli_HuffmanCodeTable>::null();
        if ((index & 16_usize) != 0) {
            index = { (index).wrapping_sub(16_usize) };
            huff_table =
                (CxxVector::element((field_ptr!(state, ac_huff_table)).bind_lvalue(), (index)));
        } else {
            huff_table =
                (CxxVector::element((field_ptr!(state, dc_huff_table)).bind_lvalue(), (index)));
        }
        if !({ BuildHuffmanCodeTable_240(LvalueRef::bind((huff).clone()), (huff_table).clone()) }) {
            return false;
        }
        let mut total_count: usize = 0_usize;
        let mut max_length: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < { 17 }) {
                'for_body: {
                    if ((elem!(field_ref!(huff, counts).decay(), i).read()) != 0) {
                        max_length = i;
                    }
                    total_count = {
                        (total_count).wrapping_add(
                            ((elem!(field_ref!(huff, counts).decay(), i).read()) as usize),
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        total_count.prefix_dec();
        elem!(data, pos.postfix_inc()).write((huff.with(|__s| __s.slot_id) as u8));
        {
            let mut i: usize = 1_usize;
            'loop_: while (i <= (kJpegHuffmanMaxBitLength_7.with(|rc| *rc.borrow()) as usize)) {
                'for_body: {
                    elem!(data, pos.postfix_inc()).write(
                        ((if (i == max_length) {
                            ((elem!(field_ref!(huff, counts).decay(), i).read()) - 1)
                        } else {
                            (elem!(field_ref!(huff, counts).decay(), i).read())
                        }) as u8),
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < total_count) {
                'for_body: {
                    elem!(data, pos.postfix_inc())
                        .write(((elem!(field_ref!(huff, values).decay(), i).read()) as u8));
                }
                i.prefix_inc();
            }
        }
        if huff.with(|__s| __s.is_last) {
            break;
        }
    }
    return true;
}
pub fn EncodeDQT_246(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut marker_len: i32 = 2;
    {
        let mut i: usize = (state.with(|__s| __s.dqt_index) as usize);
        'loop_: while ({ i } < { CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) }) {
            'for_body: {
                let table: Ptr<brunsli_JPEGQuantTable> =
                    CxxVector::element_const((field_ptr!(jpg, quant)).bind_lvalue_const(), (i));
                marker_len += (1
                    + ({
                        (if (table.with(|__s| __s.precision) != 0) {
                            2
                        } else {
                            1
                        })
                    } * { kDCTBlockSize_3.with(|rc| *rc.borrow()) }));
                if table.with(|__s| __s.is_last) {
                    break 'loop_;
                }
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        deque_emplace_back::<
            brunsli_internal_dec_OutputChunk,
            CxxAllocator<brunsli_internal_dec_OutputChunk>,
            _,
            _,
        >(
            (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
            (<RvalueRef<i32>>::bind(temporary!(
                __tmp_15 = Rc::new(RefCell::new((marker_len + 2)))
            )),),
        );
    };
    let mut data: Ptr<u8> = CxxVector::data(
        (({
            {
                let __n = ((*state.upgrade().deref()).output_queue).len() - 1;
                field_ref!(state, output_queue)
                    .decay()
                    .offset((__n) as isize)
            }
            .with(|__s| __s.buffer.clone())
        })
        .as_pointer())
        .bind_lvalue(),
    );
    let mut pos: usize = 0_usize;
    elem!(data, pos.postfix_inc()).write(255_u8);
    elem!(data, pos.postfix_inc()).write(219_u8);
    elem!(data, pos.postfix_inc()).write(((marker_len >> 8_u32) as u8));
    elem!(data, pos.postfix_inc()).write((((marker_len as u32) & 255_u32) as u8));
    'loop_: while true {
        let mut idx: usize = (field!(state, dqt_index).with_mut(|__v| __v.postfix_inc()) as usize);
        if ({ idx } >= { CxxVector::size((field_ptr!(jpg, quant)).bind_lvalue_const()) }) {
            return false;
        }
        let table: Ptr<brunsli_JPEGQuantTable> =
            CxxVector::element_const((field_ptr!(jpg, quant)).bind_lvalue_const(), (idx));
        elem!(data, pos.postfix_inc()).write(
            (({ (table.with(|__s| __s.precision) << 4_u32) } + { table.with(|__s| __s.index) })
                as u8),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < (kDCTBlockSize_3.with(|rc| *rc.borrow()) as usize)) {
                'for_body: {
                    let mut val_idx: i32 = (({
                        let __idx0 = (i) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    }) as i32);
                    let mut val: i32 =
                        (elem!(field_ref!(table, values).decay(), (val_idx as usize)).read());
                    if (table.with(|__s| __s.precision) != 0) {
                        elem!(data, pos.postfix_inc()).write(((val >> 8_u32) as u8));
                    }
                    elem!(data, pos.postfix_inc()).write((((val as u32) & 255_u32) as u8));
                }
                i.prefix_inc();
            }
        }
        if table.with(|__s| __s.is_last) {
            break;
        }
    }
    return true;
}
pub fn EncodeDRI_247(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    field!(state, seen_dri_marker).write(true);
    object!(
        dri_marker,
        (brunsli_internal_dec_OutputChunk),
        |dri_marker| {
            temporary!(__tmp_17: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_16: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            brunsli_internal_dec_OutputChunk::constructor_4(
                dri_marker.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_16 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_17 = Rc::new(RefCell::new(Box::<[_]>::from([
                                255_u8,
                                221_u8,
                                0_u8,
                                4_u8,
                                ((jpg.with(|__s| __s.restart_interval) >> 8) as u8),
                                ((jpg.with(|__s| __s.restart_interval) & 255) as u8),
                            ])))
                        )
                        .decay()),
                        6
                    )))
                )),
            )
        }
    );
    field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
        __v.push(
            ({
                let __v: Value<brunsli_internal_dec_OutputChunk> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                brunsli_internal_dec_OutputChunk::constructor_7(
                    __v.as_pointer(),
                    RvalueRef::bind(dri_marker.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
        )
    });
    return true;
}
pub fn EncodeRestart_248(
    mut marker: u8,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    {
        temporary!(__tmp_20: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_19: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
            __v.push(
                ({
                    let __v: Value<brunsli_internal_dec_OutputChunk> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    brunsli_internal_dec_OutputChunk::constructor_7(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_18,
                            brunsli_internal_dec_OutputChunk::constructor_4(
                                __tmp_18.as_pointer(),
                                ParameterObject::bind(temporary!(
                                    __tmp_19 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_20 = Rc::new(RefCell::new(Box::<[_]>::from([
                                                255_u8, marker,
                                            ])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                ))
                            )
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )
        })
    };
    return true;
}
pub fn EncodeAPP_249(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut marker: u8,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut app_index: usize =
        (field!(state, app_index).with_mut(|__v| __v.postfix_inc()) as usize);
    if ({ app_index } >= { CxxVector::size((field_ptr!(jpg, app_data)).bind_lvalue_const()) }) {
        return false;
    }
    {
        temporary!(__tmp_23: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_22: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
            __v.push(
                ({
                    let __v: Value<brunsli_internal_dec_OutputChunk> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    brunsli_internal_dec_OutputChunk::constructor_7(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_21,
                            brunsli_internal_dec_OutputChunk::constructor_4(
                                __tmp_21.as_pointer(),
                                ParameterObject::bind(temporary!(
                                    __tmp_22 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_23 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([255_u8,])))
                                        )
                                        .decay()),
                                        1
                                    )))
                                ))
                            )
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )
        })
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            CxxVector::element_const((field_ptr!(jpg, app_data)).bind_lvalue_const(), (app_index)),
        ),),
    );
    return true;
}
pub fn EncodeCOM_250(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut com_index: usize =
        (field!(state, com_index).with_mut(|__v| __v.postfix_inc()) as usize);
    if ({ com_index } >= { CxxVector::size((field_ptr!(jpg, com_data)).bind_lvalue_const()) }) {
        return false;
    }
    {
        temporary!(__tmp_26: Value<Box<[ u8 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_25: Value<CxxInitializerList<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<brunsli_internal_dec_OutputChunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        field!(state, output_queue).with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| {
            __v.push(
                ({
                    let __v: Value<brunsli_internal_dec_OutputChunk> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    brunsli_internal_dec_OutputChunk::constructor_7(
                        __v.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_24,
                            brunsli_internal_dec_OutputChunk::constructor_4(
                                __tmp_24.as_pointer(),
                                ParameterObject::bind(temporary!(
                                    __tmp_25 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_26 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([255_u8,])))
                                        )
                                        .decay()),
                                        1
                                    )))
                                ))
                            )
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
            )
        })
    };
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            CxxVector::element_const((field_ptr!(jpg, com_data)).bind_lvalue_const(), (com_index)),
        ),),
    );
    return true;
}
pub fn EncodeInterMarkerData_251(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> bool {
    let jpg = jpg.as_pointer();
    let mut index: usize = (field!(state, data_index).with_mut(|__v| __v.postfix_inc()) as usize);
    if ({ index } >= { CxxVector::size((field_ptr!(jpg, inter_marker_data)).bind_lvalue_const()) })
    {
        return false;
    }
    deque_emplace_back::<
        brunsli_internal_dec_OutputChunk,
        CxxAllocator<brunsli_internal_dec_OutputChunk>,
        _,
        _,
    >(
        (field_ref!(state, output_queue).as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<CxxVector<u8>>>>::bind(
            CxxVector::element_const(
                (field_ptr!(jpg, inter_marker_data)).bind_lvalue_const(),
                (index),
            ),
        ),),
    );
    return true;
}
pub fn EncodeDCTBlockSequential_252(
    mut coeffs: Ptr<i16>,
    dc_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut num_zero_runs: i32,
    mut last_dc_coeff: Ptr<i16>,
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
) -> bool {
    let dc_huff = dc_huff.as_pointer();
    let ac_huff = ac_huff.as_pointer();
    let mut temp2: i16 = 0_i16;
    let mut temp: i16 = 0_i16;
    temp2 = (elem!(coeffs, 0).read());
    temp = (({ (temp2 as i32) } - { ((last_dc_coeff.read()) as i32) }) as i16);
    last_dc_coeff.write(temp2);
    temp2 = temp;
    if ((temp as i32) < 0) {
        temp = (-(temp as i32) as i16);
        temp2.postfix_dec();
    }
    let mut dc_nbits: i32 = if ((temp as i32) == 0) {
        0
    } else {
        (({ Log2FloorNonZero_74((temp as u32)) }) + 1)
    };
    ({
        WriteBits_233(
            (bw).clone(),
            (array_elem!(dc_huff, depth, dc_nbits).read()),
            ((array_elem!(dc_huff, code, dc_nbits).read()) as u64),
        )
    });
    if (dc_nbits > 0) {
        ({
            WriteBits_233(
                (bw).clone(),
                dc_nbits,
                (((temp2 as u32) & ((1_u32 << dc_nbits).wrapping_sub(1_u32))) as u64),
            )
        });
    }
    let mut r: i32 = 0;
    {
        let mut k: i32 = 1;
        'loop_: while (k < 64) {
            'for_body: {
                if ((({
                    temp = (elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .read());
                    temp
                }) as i32)
                    == 0)
                {
                    r.postfix_inc();
                    break 'for_body;
                }
                if ((temp as i32) < 0) {
                    temp = (-(temp as i32) as i16);
                    temp2 = (!(temp as i32) as i16);
                } else {
                    temp2 = temp;
                }
                'loop_: while (r > 15) {
                    ({
                        WriteBits_233(
                            (bw).clone(),
                            (array_elem!(ac_huff, depth, 240).read()),
                            ((array_elem!(ac_huff, code, 240).read()) as u64),
                        )
                    });
                    r -= 16;
                }
                let mut ac_nbits: i32 = (({ Log2FloorNonZero_74((temp as u32)) }) + 1);
                let mut symbol: i32 = ((r << 4_u32) + ac_nbits);
                ({
                    WriteBits_233(
                        (bw).clone(),
                        (array_elem!(ac_huff, depth, symbol).read()),
                        ((array_elem!(ac_huff, code, symbol).read()) as u64),
                    )
                });
                ({
                    WriteBits_233(
                        (bw).clone(),
                        ac_nbits,
                        (((temp2 as i32) & ((1 << ac_nbits) - 1)) as u64),
                    )
                });
                r = 0;
            }
            k.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < num_zero_runs) {
            'for_body: {
                ({
                    WriteBits_233(
                        (bw).clone(),
                        (array_elem!(ac_huff, depth, 240).read()),
                        ((array_elem!(ac_huff, code, 240).read()) as u64),
                    )
                });
                r -= 16;
            }
            i.prefix_inc();
        }
    }
    if (r > 0) {
        ({
            WriteBits_233(
                (bw).clone(),
                (array_elem!(ac_huff, depth, 0).read()),
                ((array_elem!(ac_huff, code, 0).read()) as u64),
            )
        });
    }
    return true;
}
pub fn EncodeDCTBlockProgressive_253(
    mut coeffs: Ptr<i16>,
    dc_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut num_zero_runs: i32,
    mut coding_state: Ptr<brunsli_internal_dec_DCTCodingState>,
    mut last_dc_coeff: Ptr<i16>,
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
) -> bool {
    let dc_huff = dc_huff.as_pointer();
    let ac_huff = ac_huff.as_pointer();
    let mut eob_run_allowed: bool = (Ss > 0);
    let mut temp2: i16 = 0_i16;
    let mut temp: i16 = 0_i16;
    if (Ss == 0) {
        temp2 = (({ ((elem!(coeffs, 0).read()) as i32) } >> { Al }) as i16);
        temp = (({ (temp2 as i32) } - { ((last_dc_coeff.read()) as i32) }) as i16);
        last_dc_coeff.write(temp2);
        temp2 = temp;
        if ((temp as i32) < 0) {
            temp = (-(temp as i32) as i16);
            temp2.postfix_dec();
        }
        let mut nbits: i32 = if ((temp as i32) == 0) {
            0
        } else {
            (({ Log2FloorNonZero_74((temp as u32)) }) + 1)
        };
        ({
            WriteBits_233(
                (bw).clone(),
                (array_elem!(dc_huff, depth, nbits).read()),
                ((array_elem!(dc_huff, code, nbits).read()) as u64),
            )
        });
        if (nbits > 0) {
            ({
                WriteBits_233(
                    (bw).clone(),
                    nbits,
                    (((temp2 as i32) & ((1 << nbits) - 1)) as u64),
                )
            });
        }
        Ss.prefix_inc();
    }
    if (Ss > Se) {
        return true;
    }
    let mut r: i32 = 0;
    {
        let mut k: i32 = Ss;
        'loop_: while (k <= Se) {
            'for_body: {
                if ((({
                    temp = (elem!(
                        coeffs,
                        ({
                            let __idx0 = (k) as usize;
                            kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                        })
                    )
                    .read());
                    temp
                }) as i32)
                    == 0)
                {
                    r.postfix_inc();
                    break 'for_body;
                }
                if ((temp as i32) < 0) {
                    temp = (-(temp as i32) as i16);
                    temp = { ((temp as i32) >> Al) as i16 };
                    temp2 = (!(temp as i32) as i16);
                } else {
                    temp = { ((temp as i32) >> Al) as i16 };
                    temp2 = temp;
                }
                if ((temp as i32) == 0) {
                    r.postfix_inc();
                    break 'for_body;
                }
                ({ Flush_238((coding_state).clone(), (bw).clone()) });
                'loop_: while (r > 15) {
                    ({
                        WriteBits_233(
                            (bw).clone(),
                            (array_elem!(ac_huff, depth, 240).read()),
                            ((array_elem!(ac_huff, code, 240).read()) as u64),
                        )
                    });
                    r -= 16;
                }
                let mut nbits: i32 = (({ Log2FloorNonZero_74((temp as u32)) }) + 1);
                let mut symbol: i32 = ((r << 4_u32) + nbits);
                ({
                    WriteBits_233(
                        (bw).clone(),
                        (array_elem!(ac_huff, depth, symbol).read()),
                        ((array_elem!(ac_huff, code, symbol).read()) as u64),
                    )
                });
                ({
                    WriteBits_233(
                        (bw).clone(),
                        nbits,
                        (((temp2 as i32) & ((1 << nbits) - 1)) as u64),
                    )
                });
                r = 0;
            }
            k.prefix_inc();
        }
    }
    if (num_zero_runs > 0) {
        ({ Flush_238((coding_state).clone(), (bw).clone()) });
        {
            let mut i: i32 = 0;
            'loop_: while (i < num_zero_runs) {
                'for_body: {
                    ({
                        WriteBits_233(
                            (bw).clone(),
                            (array_elem!(ac_huff, depth, 240).read()),
                            ((array_elem!(ac_huff, code, 240).read()) as u64),
                        )
                    });
                    r -= 16;
                }
                i.prefix_inc();
            }
        }
    }
    if (r > 0) {
        ({
            BufferEndOfBand_239(
                (coding_state).clone(),
                (ac_huff).clone(),
                Ptr::<i32>::null(),
                0_usize,
                (bw).clone(),
            )
        });
        if !(eob_run_allowed) {
            ({ Flush_238((coding_state).clone(), (bw).clone()) });
        }
    }
    return true;
}
pub fn EncodeRefinementBits_254(
    mut coeffs: Ptr<i16>,
    ac_huff: LvalueRef<Const<brunsli_HuffmanCodeTable>>,
    mut Ss: i32,
    mut Se: i32,
    mut Al: i32,
    mut coding_state: Ptr<brunsli_internal_dec_DCTCodingState>,
    mut bw: Ptr<brunsli_internal_dec_BitWriter>,
) -> bool {
    let ac_huff = ac_huff.as_pointer();
    let mut eob_run_allowed: bool = (Ss > 0);
    if (Ss == 0) {
        ({
            WriteBits_233(
                (bw).clone(),
                1,
                ((({ ((elem!(coeffs, 0).read()) as i32) } >> { Al }) & 1) as u64),
            )
        });
        Ss.prefix_inc();
    }
    if (Ss > Se) {
        return true;
    }
    let mut abs_values: [i32; 64] = [0_i32; 64];
    let mut eob: i32 = 0;
    {
        let mut k: i32 = Ss;
        'loop_: while (k <= Se) {
            'for_body: {
                let mut abs_val: i16 = ((((elem!(
                    coeffs,
                    ({
                        let __idx0 = (k) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    })
                )
                .read()) as i32)
                    .abs()) as i16);
                abs_values[(k) as usize] = ((abs_val as i32) >> Al);
                if (abs_values[(k) as usize] == 1) {
                    eob = k;
                }
            }
            k.postfix_inc();
        }
    }
    let mut r: i32 = 0;
    let refinement_bits: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let mut refinement_bits_count: usize = 0_usize;
    {
        let mut k: i32 = Ss;
        'loop_: while (k <= Se) {
            'for_body: {
                if (abs_values[(k) as usize] == 0) {
                    r.postfix_inc();
                    break 'for_body;
                }
                'loop_: while (r > 15) && (k <= eob) {
                    ({ Flush_238((coding_state).clone(), (bw).clone()) });
                    ({
                        WriteBits_233(
                            (bw).clone(),
                            (array_elem!(ac_huff, depth, 240).read()),
                            ((array_elem!(ac_huff, code, 240).read()) as u64),
                        )
                    });
                    r -= 16;
                    {
                        let mut i: usize = 0_usize;
                        'loop_: while (i < refinement_bits_count) {
                            'for_body: {
                                ({
                                    WriteBits_233((bw).clone(), 1, {
                                        ((*refinement_bits.borrow())[(i) as usize] as u64)
                                    })
                                });
                            }
                            i.prefix_inc();
                        }
                    }
                    refinement_bits_count = 0_usize;
                }
                if (abs_values[(k) as usize] > 1) {
                    (*refinement_bits.borrow_mut())
                        [(refinement_bits_count.postfix_inc()) as usize] =
                        (((abs_values[(k) as usize] as u32) & 1_u32) as i32);
                    break 'for_body;
                }
                ({ Flush_238((coding_state).clone(), (bw).clone()) });
                let mut symbol: i32 = ((r << 4_u32) + 1);
                let mut new_non_zero_bit: i32 = if (((elem!(
                    coeffs,
                    ({
                        let __idx0 = (k) as usize;
                        kJPEGNaturalOrder_13.with(|rc| rc.borrow()[__idx0])
                    })
                )
                .read()) as i32)
                    < 0)
                {
                    0
                } else {
                    1
                };
                ({
                    WriteBits_233(
                        (bw).clone(),
                        (array_elem!(ac_huff, depth, symbol).read()),
                        ((array_elem!(ac_huff, code, symbol).read()) as u64),
                    )
                });
                ({ WriteBits_233((bw).clone(), 1, (new_non_zero_bit as u64)) });
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < refinement_bits_count) {
                        'for_body: {
                            ({
                                WriteBits_233((bw).clone(), 1, {
                                    ((*refinement_bits.borrow())[(i) as usize] as u64)
                                })
                            });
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
    if (r > 0) || (refinement_bits_count != 0) {
        if !({
            BufferEndOfBand_239(
                (coding_state).clone(),
                (ac_huff).clone(),
                refinement_bits.decay(),
                refinement_bits_count,
                (bw).clone(),
            )
        }) {
            return false;
        }
        if !(eob_run_allowed) {
            ({ Flush_238((coding_state).clone(), (bw).clone()) });
        }
    }
    return true;
}
pub fn DoEncodeScan_255(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = jpg.as_pointer();
    let parsing_state = parsing_state.as_pointer();
    let scan_info: Ptr<brunsli_JPEGScanInfo> = CxxVector::element_const(
        (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
        (state.with(|__s| __s.scan_index) as usize),
    );
    let ss: Ptr<brunsli_internal_dec_EncodeScanState> = field_ptr!(state, scan_state);
    let mut restart_interval: i32 = if state.with(|__s| __s.seen_dri_marker) {
        jpg.with(|__s| __s.restart_interval)
    } else {
        0
    };
    let get_next_extra_zero_run_index: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.extra_zero_runs_pos) } < {
                CxxVector::size((field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const())
            }) {
                return CxxVector::element_const(
                    (field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const(),
                    (ss.with(|__s| __s.extra_zero_runs_pos)),
                )
                .with(|__s| __s.block_idx);
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    let get_next_reset_point: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.next_reset_point_pos) } < {
                CxxVector::size((field_ptr!(scan_info, reset_points)).bind_lvalue_const())
            }) {
                return (CxxVector::element_const(
                    (field_ptr!(scan_info, reset_points)).bind_lvalue_const(),
                    (field!(ss, next_reset_point_pos).with_mut(|__v| __v.postfix_inc())),
                )
                .read());
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    if ((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32))
    {
        if !({
            EncodeSOS_244(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((scan_info).clone()),
                (state).clone(),
            )
        }) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        ({
            BitWriterInit_228(
                (field_ptr!(ss, bw)),
                (field_ref!(state, output_queue).as_pointer()),
            )
        });
        ({ DCTCodingStateInit_237((field_ptr!(ss, coding_state))) });
        field!(ss, restarts_to_go).write(restart_interval);
        field!(ss, next_restart_marker).write(0);
        field!(ss, block_scan_index).write(0);
        field!(ss, extra_zero_runs_pos).write(0_usize);
        let __rhs = ({ (*get_next_extra_zero_run_index.borrow()).call() }).clone();
        field!(ss, next_extra_zero_run_index).write(__rhs);
        field!(ss, next_reset_point_pos).write(0_usize);
        let __rhs = ({ (*get_next_reset_point.borrow()).call() }).clone();
        field!(ss, next_reset_point).write(__rhs);
        field!(ss, mcu_y).write(0);
        {
            let mut __tmp_27 = { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
            (__tmp_27).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
            ((__tmp_27).clone())
        };
        field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_BODY);
    }
    let mut bw: Ptr<brunsli_internal_dec_BitWriter> = (field_ptr!(ss, bw));
    let mut coding_state: Ptr<brunsli_internal_dec_DCTCodingState> = (field_ptr!(ss, coding_state));
    if !((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"jpeg_data_writer.cc"),
                741,
                Ptr::<i8>::from_string_literal(b"DoEncodeScan"),
            )
        });
        'loop_: while true {}
    };
    let mut is_interleaved: bool = (scan_info.with(|__s| __s.num_components) > 1_usize);
    let base_component: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
        (field_ptr!(jpg, components)).bind_lvalue_const(),
        (elem!(field_ref!(scan_info, components).decay(), 0_usize).with(|__s| __s.comp_idx)
            as usize),
    );
    let mut h_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.h_samp_factor)
    };
    let mut v_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.v_samp_factor)
    };
    let mut MCUs_per_row: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.width) } * { h_group }),
            (8 * jpg.with(|__s| __s.max_h_samp_factor)),
        )
    });
    let mut MCU_rows: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.height) } * { v_group }),
            (8 * jpg.with(|__s| __s.max_v_samp_factor)),
        )
    });
    let mut is_progressive: bool = state.with(|__s| __s.is_progressive);
    let mut Al: i32 = if is_progressive {
        scan_info.with(|__s| __s.Al)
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
    let mut want_ac: bool = ((Ss != 0) || (Se != 0));
    let mut complete_ac: bool =
        (parsing_state.with(|__s| __s.stage) == brunsli_internal_dec_Stage_DONE);
    let mut has_ac: bool = (complete_ac)
        || ({
            HasSection_194(
                (parsing_state).clone(),
                (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as u32),
            )
        });
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let mut complete_dc: bool = has_ac;
    let mut complete: bool = if want_ac { complete_ac } else { complete_dc };
    let mut last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        ({
            (parsing_state.with(|__s| __s.internal.clone()))
                .as_pointer()
                .with(|__s| __s.ac_dc.next_mcu_y)
        } * { v_group })
    };
    'loop_: while ({ ss.with(|__s| __s.mcu_y) } < { last_mcu_y }) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while (mcu_x < MCUs_per_row) {
                    'for_body: {
                        if (restart_interval > 0) && (ss.with(|__s| __s.restarts_to_go) == 0) {
                            ({ Flush_238((coding_state).clone(), (bw).clone()) });
                            if !({
                                JumpToByteBoundary_235(
                                    (bw).clone(),
                                    (field_ptr!(state, pad_bits)),
                                    state.with(|__s| __s.pad_bits_end.clone()),
                                )
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            ({
                                EmitMarker_234(
                                    (bw).clone(),
                                    (208 + ss.with(|__s| __s.next_restart_marker)),
                                )
                            });
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v + 1)
                            };
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v & 7)
                            };
                            field!(ss, restarts_to_go).write(restart_interval);
                            {
                                let mut __tmp_28 =
                                    { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
                                (__tmp_28).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
                                ((__tmp_28).clone())
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ({ i } < { scan_info.with(|__s| __s.num_components) }) {
                                'for_body: {
                                    let si: Ptr<brunsli_JPEGComponentScanInfo> =
                                        field_ref!(scan_info, components).decay().offset(i);
                                    let c: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
                                        (field_ptr!(jpg, components)).bind_lvalue_const(),
                                        (si.with(|__s| __s.comp_idx) as usize),
                                    );
                                    let dc_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, dc_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.dc_tbl_idx) as usize),
                                    );
                                    let ac_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, ac_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.ac_tbl_idx) as usize),
                                    );
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        c.with(|__s| __s.v_samp_factor)
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        c.with(|__s| __s.h_samp_factor)
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while (iy < n_blocks_y) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while (ix < n_blocks_x) {
                                                        'for_body: {
                                                            let mut block_y: i32 = ({
                                                                ({ ss.with(|__s| __s.mcu_y) } * {
                                                                    n_blocks_y
                                                                })
                                                            } + { iy });
                                                            let mut block_x: i32 =
                                                                ((mcu_x * n_blocks_x) + ix);
                                                            let mut block_idx: i32 = ((((block_y
                                                                as u32)
                                                                .wrapping_mul(c.with(|__s| {
                                                                    __s.width_in_blocks
                                                                })))
                                                            .wrapping_add((block_x as u32)))
                                                                as i32);
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| __s.next_reset_point)
                                                            }) {
                                                                ({
                                                                    Flush_238(
                                                                        (coding_state).clone(),
                                                                        (bw).clone(),
                                                                    )
                                                                });
                                                                let __rhs = ({
                                                                    (*get_next_reset_point.borrow())
                                                                        .call()
                                                                })
                                                                .clone();
                                                                field!(ss, next_reset_point)
                                                                    .write(__rhs);
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| {
                                                                    __s.next_extra_zero_run_index
                                                                })
                                                            }) {
                                                                num_zero_runs =
                                                                    CxxVector::element_const(
                                                                        (field_ptr!(
                                                                            scan_info,
                                                                            extra_zero_runs
                                                                        ))
                                                                        .bind_lvalue_const(),
                                                                        (ss.with(|__s| {
                                                                            __s.extra_zero_runs_pos
                                                                        })),
                                                                    )
                                                                    .with(|__s| {
                                                                        __s.num_extra_zero_runs
                                                                    });
                                                                field!(ss, extra_zero_runs_pos)
                                                                    .with_mut(|__v| {
                                                                        __v.prefix_inc();
                                                                    });
                                                                let __rhs = ({
                                                                    (*get_next_extra_zero_run_index
                                                                        .borrow())
                                                                    .call()
                                                                })
                                                                .clone();
                                                                field!(
                                                                    ss,
                                                                    next_extra_zero_run_index
                                                                )
                                                                .write(__rhs);
                                                            }
                                                            let mut coeffs: Ptr<i16> =
                                                                (CxxVector::element_const(
                                                                    (field_ptr!(c, coeffs))
                                                                        .bind_lvalue_const(),
                                                                    ((block_idx << 6) as usize),
                                                                ));
                                                            let mut ok: bool = false;
                                                            {
                                                                ok = ({
                                                                    EncodeDCTBlockSequential_252(
                                                                        (coeffs).clone(),
                                                                        LvalueRef::bind(
                                                                            (dc_huff).clone(),
                                                                        ),
                                                                        LvalueRef::bind(
                                                                            (ac_huff).clone(),
                                                                        ),
                                                                        num_zero_runs,
                                                                        array_field_ptr!(
                                                                            ss,
                                                                            last_dc_coeff
                                                                        )
                                                                        .offset(
                                                                            (si.with(|__s| {
                                                                                __s.comp_idx
                                                                            })
                                                                                as i32)
                                                                                as isize,
                                                                        ),
                                                                        (bw).clone(),
                                                                    )
                                                                });
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            field!(ss, block_scan_index).with_mut(
                                                                |__v| {
                                                                    __v.prefix_inc();
                                                                },
                                                            );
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
                        field!(ss, restarts_to_go).with_mut(|__v| {
                            __v.prefix_dec();
                        });
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        field!(ss, mcu_y).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    if ({ ss.with(|__s| __s.mcu_y) } < { MCU_rows }) {
        if !(bw.with(|__s| __s.healthy)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    ({ Flush_238((coding_state).clone(), (bw).clone()) });
    if !({
        JumpToByteBoundary_235(
            (bw).clone(),
            (field_ptr!(state, pad_bits)),
            state.with(|__s| __s.pad_bits_end.clone()),
        )
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    ({ BitWriterFinish_236((bw).clone()) });
    field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_HEAD);
    field!(state, scan_index).with_mut(|__v| __v.postfix_inc());
    if !(bw.with(|__s| __s.healthy)) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub fn DoEncodeScan_256(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = jpg.as_pointer();
    let parsing_state = parsing_state.as_pointer();
    let scan_info: Ptr<brunsli_JPEGScanInfo> = CxxVector::element_const(
        (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
        (state.with(|__s| __s.scan_index) as usize),
    );
    let ss: Ptr<brunsli_internal_dec_EncodeScanState> = field_ptr!(state, scan_state);
    let mut restart_interval: i32 = if state.with(|__s| __s.seen_dri_marker) {
        jpg.with(|__s| __s.restart_interval)
    } else {
        0
    };
    let get_next_extra_zero_run_index: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.extra_zero_runs_pos) } < {
                CxxVector::size((field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const())
            }) {
                return CxxVector::element_const(
                    (field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const(),
                    (ss.with(|__s| __s.extra_zero_runs_pos)),
                )
                .with(|__s| __s.block_idx);
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    let get_next_reset_point: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.next_reset_point_pos) } < {
                CxxVector::size((field_ptr!(scan_info, reset_points)).bind_lvalue_const())
            }) {
                return (CxxVector::element_const(
                    (field_ptr!(scan_info, reset_points)).bind_lvalue_const(),
                    (field!(ss, next_reset_point_pos).with_mut(|__v| __v.postfix_inc())),
                )
                .read());
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    if ((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32))
    {
        if !({
            EncodeSOS_244(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((scan_info).clone()),
                (state).clone(),
            )
        }) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        ({
            BitWriterInit_228(
                (field_ptr!(ss, bw)),
                (field_ref!(state, output_queue).as_pointer()),
            )
        });
        ({ DCTCodingStateInit_237((field_ptr!(ss, coding_state))) });
        field!(ss, restarts_to_go).write(restart_interval);
        field!(ss, next_restart_marker).write(0);
        field!(ss, block_scan_index).write(0);
        field!(ss, extra_zero_runs_pos).write(0_usize);
        let __rhs = ({ (*get_next_extra_zero_run_index.borrow()).call() }).clone();
        field!(ss, next_extra_zero_run_index).write(__rhs);
        field!(ss, next_reset_point_pos).write(0_usize);
        let __rhs = ({ (*get_next_reset_point.borrow()).call() }).clone();
        field!(ss, next_reset_point).write(__rhs);
        field!(ss, mcu_y).write(0);
        {
            let mut __tmp_29 = { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
            (__tmp_29).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
            ((__tmp_29).clone())
        };
        field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_BODY);
    }
    let mut bw: Ptr<brunsli_internal_dec_BitWriter> = (field_ptr!(ss, bw));
    let mut coding_state: Ptr<brunsli_internal_dec_DCTCodingState> = (field_ptr!(ss, coding_state));
    if !((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"jpeg_data_writer.cc"),
                741,
                Ptr::<i8>::from_string_literal(b"DoEncodeScan"),
            )
        });
        'loop_: while true {}
    };
    let mut is_interleaved: bool = (scan_info.with(|__s| __s.num_components) > 1_usize);
    let base_component: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
        (field_ptr!(jpg, components)).bind_lvalue_const(),
        (elem!(field_ref!(scan_info, components).decay(), 0_usize).with(|__s| __s.comp_idx)
            as usize),
    );
    let mut h_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.h_samp_factor)
    };
    let mut v_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.v_samp_factor)
    };
    let mut MCUs_per_row: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.width) } * { h_group }),
            (8 * jpg.with(|__s| __s.max_h_samp_factor)),
        )
    });
    let mut MCU_rows: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.height) } * { v_group }),
            (8 * jpg.with(|__s| __s.max_v_samp_factor)),
        )
    });
    let mut is_progressive: bool = state.with(|__s| __s.is_progressive);
    let mut Al: i32 = if is_progressive {
        scan_info.with(|__s| __s.Al)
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
    let mut want_ac: bool = ((Ss != 0) || (Se != 0));
    let mut complete_ac: bool =
        (parsing_state.with(|__s| __s.stage) == brunsli_internal_dec_Stage_DONE);
    let mut has_ac: bool = (complete_ac)
        || ({
            HasSection_194(
                (parsing_state).clone(),
                (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as u32),
            )
        });
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let mut complete_dc: bool = has_ac;
    let mut complete: bool = if want_ac { complete_ac } else { complete_dc };
    let mut last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        ({
            (parsing_state.with(|__s| __s.internal.clone()))
                .as_pointer()
                .with(|__s| __s.ac_dc.next_mcu_y)
        } * { v_group })
    };
    'loop_: while ({ ss.with(|__s| __s.mcu_y) } < { last_mcu_y }) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while (mcu_x < MCUs_per_row) {
                    'for_body: {
                        if (restart_interval > 0) && (ss.with(|__s| __s.restarts_to_go) == 0) {
                            ({ Flush_238((coding_state).clone(), (bw).clone()) });
                            if !({
                                JumpToByteBoundary_235(
                                    (bw).clone(),
                                    (field_ptr!(state, pad_bits)),
                                    state.with(|__s| __s.pad_bits_end.clone()),
                                )
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            ({
                                EmitMarker_234(
                                    (bw).clone(),
                                    (208 + ss.with(|__s| __s.next_restart_marker)),
                                )
                            });
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v + 1)
                            };
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v & 7)
                            };
                            field!(ss, restarts_to_go).write(restart_interval);
                            {
                                let mut __tmp_30 =
                                    { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
                                (__tmp_30).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
                                ((__tmp_30).clone())
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ({ i } < { scan_info.with(|__s| __s.num_components) }) {
                                'for_body: {
                                    let si: Ptr<brunsli_JPEGComponentScanInfo> =
                                        field_ref!(scan_info, components).decay().offset(i);
                                    let c: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
                                        (field_ptr!(jpg, components)).bind_lvalue_const(),
                                        (si.with(|__s| __s.comp_idx) as usize),
                                    );
                                    let dc_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, dc_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.dc_tbl_idx) as usize),
                                    );
                                    let ac_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, ac_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.ac_tbl_idx) as usize),
                                    );
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        c.with(|__s| __s.v_samp_factor)
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        c.with(|__s| __s.h_samp_factor)
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while (iy < n_blocks_y) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while (ix < n_blocks_x) {
                                                        'for_body: {
                                                            let mut block_y: i32 = ({
                                                                ({ ss.with(|__s| __s.mcu_y) } * {
                                                                    n_blocks_y
                                                                })
                                                            } + { iy });
                                                            let mut block_x: i32 =
                                                                ((mcu_x * n_blocks_x) + ix);
                                                            let mut block_idx: i32 = ((((block_y
                                                                as u32)
                                                                .wrapping_mul(c.with(|__s| {
                                                                    __s.width_in_blocks
                                                                })))
                                                            .wrapping_add((block_x as u32)))
                                                                as i32);
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| __s.next_reset_point)
                                                            }) {
                                                                ({
                                                                    Flush_238(
                                                                        (coding_state).clone(),
                                                                        (bw).clone(),
                                                                    )
                                                                });
                                                                let __rhs = ({
                                                                    (*get_next_reset_point.borrow())
                                                                        .call()
                                                                })
                                                                .clone();
                                                                field!(ss, next_reset_point)
                                                                    .write(__rhs);
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| {
                                                                    __s.next_extra_zero_run_index
                                                                })
                                                            }) {
                                                                num_zero_runs =
                                                                    CxxVector::element_const(
                                                                        (field_ptr!(
                                                                            scan_info,
                                                                            extra_zero_runs
                                                                        ))
                                                                        .bind_lvalue_const(),
                                                                        (ss.with(|__s| {
                                                                            __s.extra_zero_runs_pos
                                                                        })),
                                                                    )
                                                                    .with(|__s| {
                                                                        __s.num_extra_zero_runs
                                                                    });
                                                                field!(ss, extra_zero_runs_pos)
                                                                    .with_mut(|__v| {
                                                                        __v.prefix_inc();
                                                                    });
                                                                let __rhs = ({
                                                                    (*get_next_extra_zero_run_index
                                                                        .borrow())
                                                                    .call()
                                                                })
                                                                .clone();
                                                                field!(
                                                                    ss,
                                                                    next_extra_zero_run_index
                                                                )
                                                                .write(__rhs);
                                                            }
                                                            let mut coeffs: Ptr<i16> =
                                                                (CxxVector::element_const(
                                                                    (field_ptr!(c, coeffs))
                                                                        .bind_lvalue_const(),
                                                                    ((block_idx << 6) as usize),
                                                                ));
                                                            let mut ok: bool = false;
                                                            {
                                                                {
                                                                    ok = ({
                                                                        EncodeDCTBlockProgressive_253 ( (coeffs ).clone() , LvalueRef ::bind ( (dc_huff ).clone() ) , LvalueRef ::bind ( (ac_huff ).clone() ) , Ss , Se , Al , num_zero_runs , (coding_state ).clone() , array_field_ptr!(ss , last_dc_coeff) . offset ( ( ( si.with(|__s| __s . comp_idx ) as i32 ) ) as isize ) , (bw ).clone() , )
                                                                    });
                                                                }
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            field!(ss, block_scan_index).with_mut(
                                                                |__v| {
                                                                    __v.prefix_inc();
                                                                },
                                                            );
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
                        field!(ss, restarts_to_go).with_mut(|__v| {
                            __v.prefix_dec();
                        });
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        field!(ss, mcu_y).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    if ({ ss.with(|__s| __s.mcu_y) } < { MCU_rows }) {
        if !(bw.with(|__s| __s.healthy)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    ({ Flush_238((coding_state).clone(), (bw).clone()) });
    if !({
        JumpToByteBoundary_235(
            (bw).clone(),
            (field_ptr!(state, pad_bits)),
            state.with(|__s| __s.pad_bits_end.clone()),
        )
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    ({ BitWriterFinish_236((bw).clone()) });
    field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_HEAD);
    field!(state, scan_index).with_mut(|__v| __v.postfix_inc());
    if !(bw.with(|__s| __s.healthy)) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub fn DoEncodeScan_257(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = jpg.as_pointer();
    let parsing_state = parsing_state.as_pointer();
    let scan_info: Ptr<brunsli_JPEGScanInfo> = CxxVector::element_const(
        (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
        (state.with(|__s| __s.scan_index) as usize),
    );
    let ss: Ptr<brunsli_internal_dec_EncodeScanState> = field_ptr!(state, scan_state);
    let mut restart_interval: i32 = if state.with(|__s| __s.seen_dri_marker) {
        jpg.with(|__s| __s.restart_interval)
    } else {
        0
    };
    let get_next_extra_zero_run_index: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.extra_zero_runs_pos) } < {
                CxxVector::size((field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const())
            }) {
                return CxxVector::element_const(
                    (field_ptr!(scan_info, extra_zero_runs)).bind_lvalue_const(),
                    (ss.with(|__s| __s.extra_zero_runs_pos)),
                )
                .with(|__s| __s.block_idx);
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    let get_next_reset_point: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_EncodeScanState> = (ss).clone();
            let scan_info: Ptr<brunsli_JPEGScanInfo> = (scan_info).clone();
        },
        || -> i32 {
            if ({ ss.with(|__s| __s.next_reset_point_pos) } < {
                CxxVector::size((field_ptr!(scan_info, reset_points)).bind_lvalue_const())
            }) {
                return (CxxVector::element_const(
                    (field_ptr!(scan_info, reset_points)).bind_lvalue_const(),
                    (field!(ss, next_reset_point_pos).with_mut(|__v| __v.postfix_inc())),
                )
                .read());
            } else {
                return -1_i32;
            }
            panic!("ub: non-void function does not return a value")
        }
    )));
    if ((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_HEAD as i32))
    {
        if !({
            EncodeSOS_244(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((scan_info).clone()),
                (state).clone(),
            )
        }) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        ({
            BitWriterInit_228(
                (field_ptr!(ss, bw)),
                (field_ref!(state, output_queue).as_pointer()),
            )
        });
        ({ DCTCodingStateInit_237((field_ptr!(ss, coding_state))) });
        field!(ss, restarts_to_go).write(restart_interval);
        field!(ss, next_restart_marker).write(0);
        field!(ss, block_scan_index).write(0);
        field!(ss, extra_zero_runs_pos).write(0_usize);
        let __rhs = ({ (*get_next_extra_zero_run_index.borrow()).call() }).clone();
        field!(ss, next_extra_zero_run_index).write(__rhs);
        field!(ss, next_reset_point_pos).write(0_usize);
        let __rhs = ({ (*get_next_reset_point.borrow()).call() }).clone();
        field!(ss, next_reset_point).write(__rhs);
        field!(ss, mcu_y).write(0);
        {
            let mut __tmp_31 = { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
            (__tmp_31).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
            ((__tmp_31).clone())
        };
        field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_BODY);
    }
    let mut bw: Ptr<brunsli_internal_dec_BitWriter> = (field_ptr!(ss, bw));
    let mut coding_state: Ptr<brunsli_internal_dec_DCTCodingState> = (field_ptr!(ss, coding_state));
    if !((ss.with(|__s| __s.stage) as i32)
        == (brunsli_internal_dec_EncodeScanState_Stage_BODY as i32))
    {
        ({
            BrunsliDumpAndAbort_79(
                Ptr::<i8>::from_string_literal(b"jpeg_data_writer.cc"),
                741,
                Ptr::<i8>::from_string_literal(b"DoEncodeScan"),
            )
        });
        'loop_: while true {}
    };
    let mut is_interleaved: bool = (scan_info.with(|__s| __s.num_components) > 1_usize);
    let base_component: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
        (field_ptr!(jpg, components)).bind_lvalue_const(),
        (elem!(field_ref!(scan_info, components).decay(), 0_usize).with(|__s| __s.comp_idx)
            as usize),
    );
    let mut h_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.h_samp_factor)
    };
    let mut v_group: i32 = if is_interleaved {
        1
    } else {
        base_component.with(|__s| __s.v_samp_factor)
    };
    let mut MCUs_per_row: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.width) } * { h_group }),
            (8 * jpg.with(|__s| __s.max_h_samp_factor)),
        )
    });
    let mut MCU_rows: i32 = ({
        DivCeil_226(
            ({ jpg.with(|__s| __s.height) } * { v_group }),
            (8 * jpg.with(|__s| __s.max_v_samp_factor)),
        )
    });
    let mut is_progressive: bool = state.with(|__s| __s.is_progressive);
    let mut Al: i32 = if is_progressive {
        scan_info.with(|__s| __s.Al)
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
    let mut want_ac: bool = ((Ss != 0) || (Se != 0));
    let mut complete_ac: bool =
        (parsing_state.with(|__s| __s.stage) == brunsli_internal_dec_Stage_DONE);
    let mut has_ac: bool = (complete_ac)
        || ({
            HasSection_194(
                (parsing_state).clone(),
                (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as u32),
            )
        });
    if (want_ac) && (!(has_ac)) {
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    let mut complete_dc: bool = has_ac;
    let mut complete: bool = if want_ac { complete_ac } else { complete_dc };
    let mut last_mcu_y: i32 = if complete {
        MCU_rows
    } else {
        ({
            (parsing_state.with(|__s| __s.internal.clone()))
                .as_pointer()
                .with(|__s| __s.ac_dc.next_mcu_y)
        } * { v_group })
    };
    'loop_: while ({ ss.with(|__s| __s.mcu_y) } < { last_mcu_y }) {
        'for_body: {
            {
                let mut mcu_x: i32 = 0;
                'loop_: while (mcu_x < MCUs_per_row) {
                    'for_body: {
                        if (restart_interval > 0) && (ss.with(|__s| __s.restarts_to_go) == 0) {
                            ({ Flush_238((coding_state).clone(), (bw).clone()) });
                            if !({
                                JumpToByteBoundary_235(
                                    (bw).clone(),
                                    (field_ptr!(state, pad_bits)),
                                    state.with(|__s| __s.pad_bits_end.clone()),
                                )
                            }) {
                                return brunsli_internal_dec_SerializationStatus_ERROR;
                            }
                            ({
                                EmitMarker_234(
                                    (bw).clone(),
                                    (208 + ss.with(|__s| __s.next_restart_marker)),
                                )
                            });
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v + 1)
                            };
                            {
                                field!(ss, next_restart_marker).with_mut(|__v| *__v = *__v & 7)
                            };
                            field!(ss, restarts_to_go).write(restart_interval);
                            {
                                let mut __tmp_32 =
                                    { (array_field_ptr!(ss, last_dc_coeff)).to_any() };
                                (__tmp_32).memset((0) as u8, (::std::mem::size_of::<[i16; 4]>()));
                                ((__tmp_32).clone())
                            };
                        }
                        {
                            let mut i: usize = 0_usize;
                            'loop_: while ({ i } < { scan_info.with(|__s| __s.num_components) }) {
                                'for_body: {
                                    let si: Ptr<brunsli_JPEGComponentScanInfo> =
                                        field_ref!(scan_info, components).decay().offset(i);
                                    let c: Ptr<brunsli_JPEGComponent> = CxxVector::element_const(
                                        (field_ptr!(jpg, components)).bind_lvalue_const(),
                                        (si.with(|__s| __s.comp_idx) as usize),
                                    );
                                    let dc_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, dc_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.dc_tbl_idx) as usize),
                                    );
                                    let ac_huff: Ptr<brunsli_HuffmanCodeTable> = CxxVector::element(
                                        (field_ptr!(state, ac_huff_table)).bind_lvalue(),
                                        (si.with(|__s| __s.ac_tbl_idx) as usize),
                                    );
                                    let mut n_blocks_y: i32 = if is_interleaved {
                                        c.with(|__s| __s.v_samp_factor)
                                    } else {
                                        1
                                    };
                                    let mut n_blocks_x: i32 = if is_interleaved {
                                        c.with(|__s| __s.h_samp_factor)
                                    } else {
                                        1
                                    };
                                    {
                                        let mut iy: i32 = 0;
                                        'loop_: while (iy < n_blocks_y) {
                                            'for_body: {
                                                {
                                                    let mut ix: i32 = 0;
                                                    'loop_: while (ix < n_blocks_x) {
                                                        'for_body: {
                                                            let mut block_y: i32 = ({
                                                                ({ ss.with(|__s| __s.mcu_y) } * {
                                                                    n_blocks_y
                                                                })
                                                            } + { iy });
                                                            let mut block_x: i32 =
                                                                ((mcu_x * n_blocks_x) + ix);
                                                            let mut block_idx: i32 = ((((block_y
                                                                as u32)
                                                                .wrapping_mul(c.with(|__s| {
                                                                    __s.width_in_blocks
                                                                })))
                                                            .wrapping_add((block_x as u32)))
                                                                as i32);
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| __s.next_reset_point)
                                                            }) {
                                                                ({
                                                                    Flush_238(
                                                                        (coding_state).clone(),
                                                                        (bw).clone(),
                                                                    )
                                                                });
                                                                let __rhs = ({
                                                                    (*get_next_reset_point.borrow())
                                                                        .call()
                                                                })
                                                                .clone();
                                                                field!(ss, next_reset_point)
                                                                    .write(__rhs);
                                                            }
                                                            let mut num_zero_runs: i32 = 0;
                                                            if ({
                                                                ss.with(|__s| __s.block_scan_index)
                                                            } == {
                                                                ss.with(|__s| {
                                                                    __s.next_extra_zero_run_index
                                                                })
                                                            }) {
                                                                num_zero_runs =
                                                                    CxxVector::element_const(
                                                                        (field_ptr!(
                                                                            scan_info,
                                                                            extra_zero_runs
                                                                        ))
                                                                        .bind_lvalue_const(),
                                                                        (ss.with(|__s| {
                                                                            __s.extra_zero_runs_pos
                                                                        })),
                                                                    )
                                                                    .with(|__s| {
                                                                        __s.num_extra_zero_runs
                                                                    });
                                                                field!(ss, extra_zero_runs_pos)
                                                                    .with_mut(|__v| {
                                                                        __v.prefix_inc();
                                                                    });
                                                                let __rhs = ({
                                                                    (*get_next_extra_zero_run_index
                                                                        .borrow())
                                                                    .call()
                                                                })
                                                                .clone();
                                                                field!(
                                                                    ss,
                                                                    next_extra_zero_run_index
                                                                )
                                                                .write(__rhs);
                                                            }
                                                            let mut coeffs: Ptr<i16> =
                                                                (CxxVector::element_const(
                                                                    (field_ptr!(c, coeffs))
                                                                        .bind_lvalue_const(),
                                                                    ((block_idx << 6) as usize),
                                                                ));
                                                            let mut ok: bool = false;
                                                            {
                                                                {
                                                                    ok = ({
                                                                        EncodeRefinementBits_254(
                                                                            (coeffs).clone(),
                                                                            LvalueRef::bind(
                                                                                (ac_huff).clone(),
                                                                            ),
                                                                            Ss,
                                                                            Se,
                                                                            Al,
                                                                            (coding_state).clone(),
                                                                            (bw).clone(),
                                                                        )
                                                                    });
                                                                }
                                                            }
                                                            if !(ok) {
                                                                return brunsli_internal_dec_SerializationStatus_ERROR ;
                                                            }
                                                            field!(ss, block_scan_index).with_mut(
                                                                |__v| {
                                                                    __v.prefix_inc();
                                                                },
                                                            );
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
                        field!(ss, restarts_to_go).with_mut(|__v| {
                            __v.prefix_dec();
                        });
                    }
                    mcu_x.prefix_inc();
                }
            }
        }
        field!(ss, mcu_y).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    if ({ ss.with(|__s| __s.mcu_y) } < { MCU_rows }) {
        if !(bw.with(|__s| __s.healthy)) {
            return brunsli_internal_dec_SerializationStatus_ERROR;
        }
        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
    }
    ({ Flush_238((coding_state).clone(), (bw).clone()) });
    if !({
        JumpToByteBoundary_235(
            (bw).clone(),
            (field_ptr!(state, pad_bits)),
            state.with(|__s| __s.pad_bits_end.clone()),
        )
    }) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    ({ BitWriterFinish_236((bw).clone()) });
    field!(ss, stage).write(brunsli_internal_dec_EncodeScanState_Stage_HEAD);
    field!(state, scan_index).with_mut(|__v| __v.postfix_inc());
    if !(bw.with(|__s| __s.healthy)) {
        return brunsli_internal_dec_SerializationStatus_ERROR;
    }
    return brunsli_internal_dec_SerializationStatus_DONE;
}
pub fn EncodeScan_258(
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = jpg.as_pointer();
    let parsing_state = parsing_state.as_pointer();
    let scan_info: Ptr<brunsli_JPEGScanInfo> = CxxVector::element_const(
        (field_ptr!(jpg, scan_info)).bind_lvalue_const(),
        (state.with(|__s| __s.scan_index) as usize),
    );
    let mut is_progressive: bool = state.with(|__s| __s.is_progressive);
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
    let mut need_sequential: bool =
        (!(is_progressive)) || ((((Ah == 0) && (Al == 0)) && (Ss == 0)) && (Se == 63));
    if need_sequential {
        return ({
            DoEncodeScan_255(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((parsing_state).clone()),
                state,
            )
        });
    } else if (Ah == 0) {
        return ({
            DoEncodeScan_256(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((parsing_state).clone()),
                state,
            )
        });
    } else {
        return ({
            DoEncodeScan_257(
                LvalueRef::bind((jpg).clone()),
                LvalueRef::bind((parsing_state).clone()),
                state,
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn SerializeSection_259(
    mut marker: u8,
    parsing_state: LvalueRef<Const<brunsli_internal_dec_State>>,
    mut state: Ptr<brunsli_internal_dec_SerializationState>,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
) -> brunsli_internal_dec_SerializationStatus {
    let parsing_state = parsing_state.as_pointer();
    let jpg = jpg.as_pointer();
    let to_status: Value<FnPtr<fn(bool) -> brunsli_internal_dec_SerializationStatus>> =
        Rc::new(RefCell::new(FnPtr::<
            fn(bool) -> brunsli_internal_dec_SerializationStatus,
        >::new(
            |mut result: bool| -> brunsli_internal_dec_SerializationStatus {
                {
                    return if result {
                        brunsli_internal_dec_SerializationStatus_DONE
                    } else {
                        brunsli_internal_dec_SerializationStatus_ERROR
                    };
                }
            },
        )));
    'switch: {
        match { (marker as i32) } {
            __v if __v == 192 || __v == 193 || __v == 194 || __v == 201 || __v == 202 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeSOF_243(LvalueRef::bind((jpg).clone()), marker, state) }))
                });
            }
            __v if __v == 196 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeDHT_245(LvalueRef::bind((jpg).clone()), state) }))
                });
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
                return ({ (*to_status.borrow()).call(({ EncodeRestart_248(marker, state) })) });
            }
            __v if __v == 217 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeEOI_242(LvalueRef::bind((jpg).clone()), state) }))
                });
            }
            __v if __v == 218 => {
                return ({
                    EncodeScan_258(
                        LvalueRef::bind((jpg).clone()),
                        LvalueRef::bind((parsing_state).clone()),
                        state,
                    )
                });
            }
            __v if __v == 219 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeDQT_246(LvalueRef::bind((jpg).clone()), state) }))
                });
            }
            __v if __v == 221 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeDRI_247(LvalueRef::bind((jpg).clone()), state) }))
                });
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
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeAPP_249(LvalueRef::bind((jpg).clone()), marker, state) }))
                });
            }
            __v if __v == 254 => {
                return ({
                    (*to_status.borrow())
                        .call(({ EncodeCOM_250(LvalueRef::bind((jpg).clone()), state) }))
                });
            }
            __v if __v == 255 => {
                return ({
                    (*to_status.borrow()).call(
                        ({ EncodeInterMarkerData_251(LvalueRef::bind((jpg).clone()), state) }),
                    )
                });
            }
            _ => {
                return brunsli_internal_dec_SerializationStatus_ERROR;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn PushOutput_260(
    mut in_: Ptr<Vec<brunsli_internal_dec_OutputChunk>>,
    mut available_out: Ptr<usize>,
    mut next_out: Ptr<Ptr<u8>>,
) {
    'loop_: while ((available_out.read()) > 0_usize) {
        if (*in_.upgrade().deref()).is_empty() {
            return;
        }
        let chunk: Ptr<brunsli_internal_dec_OutputChunk> = in_.decay();
        let mut to_copy: usize = {
            temporary!(__tmp_33: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (({
                temporary!(__tmp_33 = Rc::new(RefCell::new((chunk.with(|__s| __s.len) as u64))));
                temporary!(__tmp_34 = Rc::new(RefCell::new(((available_out.read()) as u64))));
                (if LessThanComparable::is_less(
                    (__tmp_33.as_pointer()).clone().bind_lvalue_const(),
                    (__tmp_34.as_pointer()).clone().bind_lvalue_const(),
                ) {
                    (__tmp_33.as_pointer())
                } else {
                    (__tmp_34.as_pointer())
                }
                .read())
            }) as usize)
        };
        if (to_copy > 0_usize) {
            {
                let mut __tmp_35 = { (next_out.read()).to_any() };
                (__tmp_35).memcpy(&((chunk.with(|__s| __s.next.clone())).to_any()), (to_copy));
                ((__tmp_35).clone())
            };
            {
                let _ptr = next_out.clone();
                _ptr.write(_ptr.read() + to_copy)
            };
            available_out.write({ (available_out.read()).wrapping_sub(to_copy) });
            {
                let _ptr = field!(chunk, next);
                _ptr.write(_ptr.read() + to_copy)
            };
            field!(chunk, len).write({ (chunk.with(|__s| __s.len)).wrapping_sub(to_copy) });
        }
        if (chunk.with(|__s| __s.len) == 0_usize) {
            in_.with_mut(|__v: &mut Vec<brunsli_internal_dec_OutputChunk>| __v.remove(0));
        }
    }
}
pub fn WriteJpeg_261(jpg: LvalueRef<Const<brunsli_JPEGData>>, out: brunsli_JPEGOutput) -> bool {
    let jpg = jpg.as_pointer();
    let out: Value<brunsli_JPEGOutput> = Rc::new(RefCell::new(out));
    object!(state, brunsli_internal_dec_State::constructor_1());
    (*state.borrow_mut()).stage = brunsli_internal_dec_Stage_DONE;
    object!(buffer, (CxxVector<u8>), |buffer| Constructor::construct(
        (buffer.clone()),
        ((16384_usize),)
    ));
    'loop_: while true {
        let next_out: Value<Ptr<u8>> = Rc::new(RefCell::new(CxxVector::data(
            (buffer.as_pointer()).bind_lvalue(),
        )));
        let available_out: Value<usize> = Rc::new(RefCell::new(CxxVector::size(
            (buffer.as_pointer()).bind_lvalue_const(),
        )));
        let mut status: brunsli_internal_dec_SerializationStatus = ({
            SerializeJpeg_206(
                (state.as_pointer()),
                LvalueRef::bind((jpg).clone()),
                (available_out.as_pointer()),
                (next_out.as_pointer()),
            )
        });
        if (status != brunsli_internal_dec_SerializationStatus_DONE)
            && (status != brunsli_internal_dec_SerializationStatus_NEEDS_MORE_OUTPUT)
        {
            return false;
        }
        let mut to_write: usize =
            ((CxxVector::size((buffer.as_pointer()).bind_lvalue_const()) as u64)
                .wrapping_sub(((*available_out.borrow()) as u64)) as usize);
        if !({
            brunsli_JPEGOutput::Write(
                LvalueRef::bind(out.as_pointer()),
                CxxVector::data((buffer.as_pointer()).bind_lvalue()),
                to_write,
            )
        }) {
            return false;
        }
        if (status == brunsli_internal_dec_SerializationStatus_DONE) {
            return true;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn SerializeJpeg_206(
    mut state: Ptr<brunsli_internal_dec_State>,
    jpg: LvalueRef<Const<brunsli_JPEGData>>,
    available_out: Ptr<usize>,
    next_out: Ptr<Ptr<u8>>,
) -> brunsli_internal_dec_SerializationStatus {
    let jpg = jpg.as_pointer();
    let available_out: Value<Ptr<usize>> = Rc::new(RefCell::new(available_out));
    let next_out: Value<Ptr<Ptr<u8>>> = Rc::new(RefCell::new(next_out));
    let ss: Ptr<brunsli_internal_dec_SerializationState> = field_ptr!(
        (state.with(|__s| __s.internal.clone())).as_pointer(),
        serialization
    );
    let maybe_push_output: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            let ss: Ptr<brunsli_internal_dec_SerializationState> = (ss).clone();
            let available_out: Ptr<Ptr<usize>> = available_out.as_pointer();
            let next_out: Ptr<Ptr<Ptr<u8>>> = next_out.as_pointer();
        },
        || {
            if ((ss.with(|__s| __s.stage) as i32)
                != (brunsli_internal_dec_SerializationState_Stage_ERROR as i32))
            {
                ({
                    PushOutput_260(
                        (field_ref!(ss, output_queue).as_pointer()),
                        (available_out.read()),
                        (next_out.read()),
                    )
                });
            }
        }
    )));
    ({ (*maybe_push_output.borrow()).call() });
    'loop_: while true {
        switch!(match (ss.with(|__s| __s.stage) as i32) {
            __v if __v == (brunsli_internal_dec_SerializationState_Stage_INIT as i32) => {
                {
                    let mut can_start_serialization: bool =
                        (state.with(|__s| __s.stage) == brunsli_internal_dec_Stage_DONE);
                    if ({
                        HasSection_194(
                            (state).clone(),
                            (kBrunsliDCDataTag_36.with(|rc| *rc.borrow()) as u32),
                        )
                    }) || ({
                        HasSection_194(
                            (state).clone(),
                            (kBrunsliACDataTag_37.with(|rc| *rc.borrow()) as u32),
                        )
                    }) {
                        can_start_serialization = true;
                    }
                    if !(can_start_serialization) {
                        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
                    }
                    if ({ jpg.with(|__s| __s.version) } == {
                        kFallbackVersion_2.with(|rc| *rc.borrow())
                    }) {
                        if (jpg.with(|__s| __s.original_jpg.clone())).is_null() {
                            field!(ss, stage)
                                .write(brunsli_internal_dec_SerializationState_Stage_ERROR);
                            break;
                        }
                        deque_emplace_back::<
                            brunsli_internal_dec_OutputChunk,
                            CxxAllocator<brunsli_internal_dec_OutputChunk>,
                            _,
                            _,
                        >(
                            (field_ref!(ss, output_queue).as_pointer()).bind_lvalue(),
                            (
                                <LvalueRef<Const<Ptr<u8>>>>::bind(field_ptr!(jpg, original_jpg)),
                                <LvalueRef<Const<u64>>>::bind(
                                    (field_ptr!(jpg, original_jpg_size)).reinterpret_cast::<u64>(),
                                ),
                            ),
                        );
                        field!(ss, stage).write(brunsli_internal_dec_SerializationState_Stage_DONE);
                        break;
                    }
                    if ({ (jpg.with(|__s| __s.version) & 1) } == {
                        kFallbackVersion_2.with(|rc| *rc.borrow())
                    }) {
                        field!(ss, stage)
                            .write(brunsli_internal_dec_SerializationState_Stage_ERROR);
                        break;
                    }
                    if CxxVector::empty((field_ptr!(jpg, marker_order)).bind_lvalue_const()) {
                        field!(ss, stage)
                            .write(brunsli_internal_dec_SerializationState_Stage_ERROR);
                        break;
                    }
                    CxxVector::resize(
                        (field_ptr!(ss, dc_huff_table)).bind_lvalue(),
                        (kMaxHuffmanTables_6.with(|rc| *rc.borrow()) as usize),
                    );
                    CxxVector::resize(
                        (field_ptr!(ss, ac_huff_table)).bind_lvalue(),
                        (kMaxHuffmanTables_6.with(|rc| *rc.borrow()) as usize),
                    );
                    if jpg.with(|__s| __s.has_zero_padding_bit) {
                        field!(ss, pad_bits).write(CxxVector::data_const(
                            (field_ptr!(jpg, padding_bits)).bind_lvalue_const(),
                        ));
                        field!(ss, pad_bits_end).write(ss.with(|__s| __s.pad_bits.clone()).offset(
                            (CxxVector::size((field_ptr!(jpg, padding_bits)).bind_lvalue_const()))
                                as isize,
                        ));
                    }
                    ({ EncodeSOI_241((ss).clone()) });
                    ({ (*maybe_push_output.borrow()).call() });
                    field!(ss, stage)
                        .write(brunsli_internal_dec_SerializationState_Stage_SERIALIZE_SECTION);
                    break;
                }
            }
            __v if __v
                == (brunsli_internal_dec_SerializationState_Stage_SERIALIZE_SECTION as i32) =>
            {
                {
                    if ({ ss.with(|__s| __s.section_index) } >= {
                        CxxVector::size((field_ptr!(jpg, marker_order)).bind_lvalue_const())
                    }) {
                        field!(ss, stage).write(brunsli_internal_dec_SerializationState_Stage_DONE);
                        break;
                    }
                    let mut marker: u8 = (CxxVector::element_const(
                        (field_ptr!(jpg, marker_order)).bind_lvalue_const(),
                        (ss.with(|__s| __s.section_index)),
                    )
                    .read());
                    let mut status: brunsli_internal_dec_SerializationStatus = ({
                        SerializeSection_259(
                            marker,
                            LvalueRef::bind((state).clone()),
                            (ss).clone(),
                            LvalueRef::bind((jpg).clone()),
                        )
                    });
                    if (status == brunsli_internal_dec_SerializationStatus_ERROR) {
                        {}
                        field!(ss, stage)
                            .write(brunsli_internal_dec_SerializationState_Stage_ERROR);
                        break;
                    }
                    ({ (*maybe_push_output.borrow()).call() });
                    if (status == brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT) {
                        return brunsli_internal_dec_SerializationStatus_NEEDS_MORE_INPUT;
                    } else if (status != brunsli_internal_dec_SerializationStatus_DONE) {
                        {
                            ({
                                BrunsliDumpAndAbort_79(
                                    Ptr::<i8>::from_string_literal(b"jpeg_data_writer.cc"),
                                    1073,
                                    Ptr::<i8>::from_string_literal(b"SerializeJpeg"),
                                )
                            });
                            'loop_: while true {}
                        };
                        field!(ss, stage)
                            .write(brunsli_internal_dec_SerializationState_Stage_ERROR);
                        break;
                    }
                    field!(ss, section_index).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    break;
                }
            }
            __v if __v == (brunsli_internal_dec_SerializationState_Stage_DONE as i32) => {
                {
                    if !(((*ss.upgrade().deref()).output_queue).is_empty()) {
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
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            brunsli_internal_dec_OutputChunk::constructor_7(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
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
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Const<CxxVector<u8>>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            brunsli_internal_dec_OutputChunk::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<u64>,), OrphanRuleMarker>
    for brunsli_internal_dec_OutputChunk
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<u64>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            brunsli_internal_dec_OutputChunk::constructor_3(__p.clone(), ((args.read()) as usize));
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for brunsli_internal_dec_OutputChunk
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            brunsli_internal_dec_OutputChunk::constructor_3(__p.clone(), ((args.read()) as usize));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<Const<Ptr<u8>>>, LvalueRef<Const<u64>>),
        OrphanRuleMarker,
    > for brunsli_internal_dec_OutputChunk
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Const<Ptr<u8>>>, LvalueRef<Const<u64>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            brunsli_internal_dec_OutputChunk::constructor_2(
                __p.clone(),
                (args_2.read()),
                ((args_3.read()) as usize),
            );
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_internal_dec_OutputChunk {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        brunsli_internal_dec_OutputChunk::constructor_7(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<()> for brunsli_HuffmanCodeTable {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for brunsli_HuffmanCodeTable {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl brunsli_internal_dec_State {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, stage).write(brunsli_internal_dec_Stage_SIGNATURE);
        field!(this, tags_met).write(0_u32);
        field!(this, skip_tags).write(0_u32);
        field!(this, data).write(Ptr::<u8>::null());
        field!(this, len).write(0_usize);
        field!(this, pos).write(0_usize);
        field!(this, context_map).write(Ptr::<u8>::null());
        field!(this, entropy_codes).write(Ptr::<brunsli_ANSDecodingData>::null());
        field!(this, use_legacy_context_model).write(false);
        field!(this, is_storage_allocated).write(false);
        Constructor::construct((field_ptr!(this, meta)), ());
        field!(this, internal).write(
            ({
                let __p = Ptr::alloc(<brunsli_internal_dec_InternalState>::zero_init());
                brunsli_internal_dec_InternalState::constructor_1(__p.clone());
                __p
            })
            .to_owned_opt(),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<brunsli_internal_dec_State>) {
        let _a0 = _a0.as_pointer();
        field!(this, stage).write({ (*_a0.upgrade().deref()).stage });
        field!(this, tags_met).write({ (*_a0.upgrade().deref()).tags_met });
        field!(this, skip_tags).write({ (*_a0.upgrade().deref()).skip_tags });
        field!(this, data).write({ (*_a0.upgrade().deref()).data.clone() });
        field!(this, len).write({ (*_a0.upgrade().deref()).len });
        field!(this, pos).write({ (*_a0.upgrade().deref()).pos });
        field!(this, context_map).write({ (*_a0.upgrade().deref()).context_map.clone() });
        field!(this, entropy_codes).write({ (*_a0.upgrade().deref()).entropy_codes.clone() });
        field!(this, use_legacy_context_model)
            .write({ (*_a0.upgrade().deref()).use_legacy_context_model });
        field!(this, is_storage_allocated).write({ (*_a0.upgrade().deref()).is_storage_allocated });
        Constructor::construct(
            (field_ptr!(this, meta)),
            ((field_ptr!(_a0, meta)).bind_rvalue(),),
        );
        field!(this, internal)
            .write(field!(_a0, internal).with_mut(
                |__v: &mut Option<Value<brunsli_internal_dec_InternalState>>| __v.take(),
            ));
    }
}
impl brunsli_internal_dec_State {}
impl brunsli_internal_dec_State {}
impl Destructible for brunsli_internal_dec_State {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, internal)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, meta)));
    }
}
impl Destructible for brunsli_internal_dec_MetadataState {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.brotli.clone())).is_null()) {
            BrotliDecoderDestroyInstance((this.with(|__s| __s.brotli.clone())));
            field!(this, brotli).write(Ptr::null());
        }
    }
}
pub fn HasSection_194(mut state: Ptr<brunsli_internal_dec_State>, mut tag: u32) -> bool {
    return (({
        (state.with(|__s| __s.internal.clone()))
            .as_pointer()
            .with(|__s| __s.section.tags_met)
    } & { (1_u32 << tag) })
        != 0);
}
pub fn StringWriter_262(mut data: AnyPtr, mut buf: Ptr<u8>, mut count: usize) -> usize {
    let mut output: Ptr<Vec<i8>> = data.reinterpret_cast::<Vec<i8>>();
    output.with_mut(|__b0| {
        (*__b0).pop();
        (buf.reinterpret_cast::<i8>()).with_slice((count), |__s| (*__b0).extend_from_slice(__s));
        (*__b0).push(0);
    });
    return count;
}
pub fn ReadFileInternal_263(mut file: Ptr<CFile>, mut content: Ptr<Vec<i8>>) -> bool {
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
pub fn ReadFile_264(file_name: LvalueRef<Const<Vec<i8>>>, mut content: Ptr<Vec<i8>>) -> bool {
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
    let mut ok: bool = ({ ReadFileInternal_263((file).clone(), (content).clone()) });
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
pub fn WriteFileInternal_265(mut file: Ptr<CFile>, content: LvalueRef<Const<Vec<i8>>>) -> bool {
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
pub fn WriteFile_266(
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
        ({ WriteFileInternal_265((file).clone(), LvalueRef::bind((content).clone())) });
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
pub fn ProcessFile_267(
    file_name: LvalueRef<Const<Vec<i8>>>,
    outfile_name: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let file_name = file_name.as_pointer();
    let outfile_name = outfile_name.as_pointer();
    let input: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_input = DestroyGuard::new(&input);
    let mut ok: bool =
        ({ ReadFile_264(LvalueRef::bind((file_name).clone()), (input.as_pointer())) });
    if !(ok) {
        return false;
    }
    let output: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_output = DestroyGuard::new(&output);
    {
        object!(jpg, brunsli_JPEGData::constructor_1());
        let mut input_data: Ptr<u8> = (input.decay()).reinterpret_cast::<u8>();
        let mut status: brunsli_BrunsliStatus = ({
            BrunsliDecodeJpeg_204(
                (input_data).clone(),
                { ((*input.borrow()).len() - 1) },
                (jpg.as_pointer()),
            )
        });
        ok = ((status as i32) == (brunsli_BrunsliStatus_BRUNSLI_OK as i32));
        if ({ (*jpg.borrow()).version } != kFallbackVersion_2.with(|rc| *rc.borrow())) {
            input.with_mut(|__b0| {
                (*__b0).clear();
                (*__b0).push(0)
            });
            (*input.borrow_mut()).shrink_to_fit();
        }
        if !(ok) {
            fprintf!(libcc2rs::c_stderr(), b"Failed to parse Brunsli input.\n");
            return false;
        }
        object!(
            writer,
            brunsli_JPEGOutput::constructor_1(
                FnPtr::<fn(AnyPtr, Ptr<u8>, usize) -> usize>::new(StringWriter_262),
                (output.as_pointer()).to_any()
            )
        );
        ok = ({
            WriteJpeg_261(LvalueRef::bind(jpg.as_pointer()), {
                (*writer.borrow()).clone()
            })
        });
        if !(ok) {
            fprintf!(libcc2rs::c_stderr(), b"Failed to serialize JPEG data.\n");
            return false;
        }
    }
    ok = ({
        WriteFile_266(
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
            b"Usage: dbrunsli FILE [OUTPUT_FILE, default=FILE.jpg]\n"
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
            (Ptr::<i8>::from_string_literal(b".jpg")).with_c_str(|__s| r.extend_from_slice(__s));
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
        ProcessFile_267(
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
    let _ = kBitMask_120.with(|_| ());
    let _ = kNumDirectCodes_135.with(|_| ());
    let _ = kCoeffAlphabetSize_136.with(|_| ());
    let _ = kKnownSectionTags_137.with(|_| ());
    let _ = kKnownHeaderVarintTags_138.with(|_| ());
    let _ = kBufferMaxReadAhead_199.with(|_| ());
    let _ = kLengthTree_210.with(|_| ());
    let _ = kLogCountTree_211.with(|_| ());
    let _ = kCodeLengthCodes_213.with(|_| ());
    let _ = kCodeLengthCodeOrder_214.with(|_| ());
    let _ = kDefaultCodeLength_215.with(|_| ());
    let _ = kCodeLengthRepeatCode_216.with(|_| ());
    let _ = kJpegPrecision_224.with(|_| ());
    let _ = kBitWriterChunkSize_225.with(|_| ());
}

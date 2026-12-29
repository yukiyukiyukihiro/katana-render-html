use super::{HtmlRenderInput, HtmlRenderer};
use base64::Engine as _;

type TestResult<T = ()> = Result<T, String>;

const LARGE_IDAT_BYTES: usize = 256 * 1024;
const LARGE_PNG_WIDTH: u32 = 16_383;
const LARGE_PNG_HEIGHT: u32 = 16;
const ADLER32_MODULUS: usize = 65_521;
const ADLER32_HIGH_SHIFT: u32 = 16;
const PNG_CHUNK_TYPE_BYTES: usize = 4;
const PNG_IHDR_BYTES: usize = 13;
const PNG_WIDTH_OFFSET: usize = 0;
const PNG_WIDTH_END: usize = 4;
const PNG_IHDR_HEIGHT_OFFSET: usize = 4;
const PNG_IHDR_HEIGHT_END: usize = 8;
const PNG_BIT_DEPTH_OFFSET: usize = 8;
const PNG_GRAYSCALE_BIT_DEPTH: u8 = 8;
const PNG_ONE_BIT_DEPTH: u8 = 1;
const PNG_CRC32_POLYNOMIAL: u32 = 0xedb8_8320;
const BITS_PER_BYTE: usize = 8;
const PNG_SINGLE_PIXEL_DIMENSION: u32 = 1;
const HIGHLY_COMPRESSIBLE_PNG_WIDTH: u32 = 16_384;
const HIGHLY_COMPRESSIBLE_PNG_HEIGHT: u32 = 16_384;
const DEFLATE_MAX_MATCH_LENGTH: usize = 258;
const DEFLATE_FINAL_BLOCK: usize = 1;
const DEFLATE_FIXED_HUFFMAN_BLOCK: usize = 1;
const DEFLATE_FINAL_BIT_COUNT: usize = 1;
const DEFLATE_BLOCK_TYPE_BIT_COUNT: usize = 2;
const DEFLATE_FIRST_ZERO_SYMBOL: usize = 0;
const DEFLATE_END_OF_BLOCK_SYMBOL: usize = 256;
const DEFLATE_LENGTH_258_SYMBOL: usize = 285;
const DEFLATE_LENGTH_113_SYMBOL: usize = 279;
const DEFLATE_LENGTH_113_BASE: usize = 99;
const DEFLATE_LENGTH_113_MAX: usize = 114;
const DEFLATE_LENGTH_113_EXTRA_BITS: usize = 4;
const DEFLATE_DISTANCE_ONE_SYMBOL: usize = 0;
const DEFLATE_DISTANCE_SYMBOL_BITS: usize = 5;
const FIXED_LITERAL_MAX_SYMBOL: usize = 143;
const FIXED_LITERAL_CODE_BASE: usize = 0x30;
const FIXED_LITERAL_CODE_BITS: usize = 8;
const FIXED_LENGTH_MIN_SYMBOL: usize = 144;
const FIXED_LENGTH_MAX_SYMBOL: usize = 255;
const FIXED_LENGTH_CODE_BASE: usize = 0x190;
const FIXED_LENGTH_CODE_BITS: usize = 9;
const FIXED_CODE_MIN_SYMBOL: usize = 256;
const FIXED_CODE_MAX_SYMBOL: usize = 279;
const FIXED_CODE_CODE_BITS: usize = 7;
const FIXED_DISTANCE_MIN_SYMBOL: usize = 280;
const FIXED_DISTANCE_MAX_SYMBOL: usize = 287;
const FIXED_DISTANCE_CODE_BASE: usize = 0xc0;
const FIXED_DISTANCE_CODE_BITS: usize = 8;
const ZLIB_HEADER: [u8; 2] = [0x78, 0x01];
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const IHDR_CHUNK_TYPE: &[u8; PNG_CHUNK_TYPE_BYTES] = b"IHDR";
const IDAT_CHUNK_TYPE: &[u8; PNG_CHUNK_TYPE_BYTES] = b"IDAT";
const IEND_CHUNK_TYPE: &[u8; PNG_CHUNK_TYPE_BYTES] = b"IEND";

fn write_zero_match_run(deflate: &mut FixedDeflateWriter, repeated: usize) -> TestResult {
    let full_matches = repeated / DEFLATE_MAX_MATCH_LENGTH;
    let remainder = repeated % DEFLATE_MAX_MATCH_LENGTH;
    for _ in 0..full_matches {
        deflate.write_fixed_symbol(DEFLATE_LENGTH_258_SYMBOL)?;
        deflate.write_bits(DEFLATE_DISTANCE_ONE_SYMBOL, DEFLATE_DISTANCE_SYMBOL_BITS);
    }
    if remainder > 0 {
        let (symbol, extra, extra_bits) = match remainder {
            DEFLATE_LENGTH_113_BASE..=DEFLATE_LENGTH_113_MAX => (
                DEFLATE_LENGTH_113_SYMBOL,
                remainder - DEFLATE_LENGTH_113_BASE,
                DEFLATE_LENGTH_113_EXTRA_BITS,
            ),
            _ => return Err("fixture remainder must fit one fixed length symbol".to_string()),
        };
        deflate.write_fixed_symbol(symbol)?;
        deflate.write_bits(extra, extra_bits);
        deflate.write_bits(DEFLATE_DISTANCE_ONE_SYMBOL, DEFLATE_DISTANCE_SYMBOL_BITS);
    }
    Ok(())
}

#[derive(Default)]
struct FixedDeflateWriter {
    bytes: Vec<u8>,
    bit_offset: usize,
}

impl FixedDeflateWriter {
    fn write_bits(&mut self, value: usize, count: usize) {
        for bit in 0..count {
            let byte_offset = self.bit_offset / BITS_PER_BYTE;
            if byte_offset == self.bytes.len() {
                self.bytes.push(0);
            }
            if value & (1 << bit) != 0 {
                self.bytes[byte_offset] |= 1 << (self.bit_offset % BITS_PER_BYTE);
            }
            self.bit_offset += 1;
        }
    }

    fn write_fixed_symbol(&mut self, symbol: usize) -> TestResult {
        let (code, bit_count) = match symbol {
            DEFLATE_FIRST_ZERO_SYMBOL..=FIXED_LITERAL_MAX_SYMBOL => {
                (FIXED_LITERAL_CODE_BASE + symbol, FIXED_LITERAL_CODE_BITS)
            }
            FIXED_LENGTH_MIN_SYMBOL..=FIXED_LENGTH_MAX_SYMBOL => (
                FIXED_LENGTH_CODE_BASE + symbol - FIXED_LENGTH_MIN_SYMBOL,
                FIXED_LENGTH_CODE_BITS,
            ),
            FIXED_CODE_MIN_SYMBOL..=FIXED_CODE_MAX_SYMBOL => {
                (symbol - FIXED_CODE_MIN_SYMBOL, FIXED_CODE_CODE_BITS)
            }
            FIXED_DISTANCE_MIN_SYMBOL..=FIXED_DISTANCE_MAX_SYMBOL => (
                FIXED_DISTANCE_CODE_BASE + symbol - FIXED_DISTANCE_MIN_SYMBOL,
                FIXED_DISTANCE_CODE_BITS,
            ),
            _ => return Err("symbol must be in the fixed Huffman alphabet".to_string()),
        };
        let reversed =
            (0..bit_count).fold(0, |reversed, bit| (reversed << 1) | ((code >> bit) & 1));
        self.write_bits(reversed, bit_count);
        Ok(())
    }

    fn finish(mut self) -> Vec<u8> {
        let required_bytes = self.bit_offset.div_ceil(BITS_PER_BYTE);
        self.bytes.resize(required_bytes, 0);
        self.bytes
    }
}

fn png_crc32(bytes: &[u8]) -> u32 {
    bytes.iter().fold(!0_u32, |crc, byte| {
        (0..BITS_PER_BYTE).fold(crc ^ u32::from(*byte), |value, _| {
            if value & 1 == 0 {
                value >> 1
            } else {
                (value >> 1) ^ PNG_CRC32_POLYNOMIAL
            }
        })
    }) ^ !0_u32
}

#[path = "html_runtime_png_decoder_dispatches_error_tests.rs"]
mod dispatches_error;

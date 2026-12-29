use super::super::tests::{first_text_x, test_error};
use super::{
    DEVICE_SCALE, HTML, RGBA_CHANNELS, SELECT_HEIGHT, UA_BORDER, UA_BORDER_OFFSET, UA_FILL,
    UA_FILL_OFFSET, assert_pixels, box_for, session_at_device_scale,
};

const UA_TEXT_X: f32 = 5.0;
const CHEVRON_FIXTURE_WIDTH: f32 = 58.0;
const UA_CHEVRON_ORIGIN: (u32, u32) = (46, 6);
const OPAQUE_CHANNEL: u8 = 255;
const BLACK_CHANNEL: u8 = 0;
const AA_LIGHT_CHANNEL: u8 = 191;
const AA_MID_CHANNEL: u8 = 128;
const AA_DARK_CHANNEL: u8 = 64;
const DOUBLE_DEVICE_SCALE: f32 = 2.0;
const DOUBLE_VIEWPORT_WIDTH: u32 = 320;
const DOUBLE_VIEWPORT_HEIGHT: u32 = 554;
/* scale=1で同じ2px vectorを比較したChrome/KRR 60画素の灰度絶対誤差和。 */
const MAX_CHEVRON_GRAY_ERROR: u32 = 1156;
const UA_CHEVRON_BLACK_OFFSETS: [(u32, u32); 8] = [
    (47, 7),
    (54, 7),
    (48, 8),
    (53, 8),
    (49, 9),
    (52, 9),
    (50, 10),
    (51, 10),
];
const UA_CHEVRON_GRAYSCALE_ROWS: [[u8; 10]; 6] = [
    [
        OPAQUE_CHANNEL,
        AA_LIGHT_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_MID_CHANNEL,
        OPAQUE_CHANNEL,
    ],
    [
        AA_MID_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        AA_LIGHT_CHANNEL,
    ],
    [
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
    ],
    [
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
    ],
    [
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        BLACK_CHANNEL,
        BLACK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
    ],
    [
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        AA_DARK_CHANNEL,
        AA_DARK_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
        OPAQUE_CHANNEL,
    ],
];

#[path = "layout_select_appearance_chevron_frame_pixels_tests.rs"]
mod frame_pixels;

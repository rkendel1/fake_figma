use skia_safe as skia;

use crate::mem;
use crate::shapes::{Blur, Shadow};
use crate::wasm::blurs::RawBlurType;
use crate::wasm::shadows::RawShadowStyle;
use crate::{with_current_shape_mut, STATE};

/// Binary layout for batched blur + shadows data.
///
/// Header (8 bytes):
///   [0]   u8   blur_present (0 = no blur, 1 = has blur)
///   [1]   u8   blur_type
///   [2]   u8   blur_hidden (0 = false, 1 = true)
///   [3]   u8   padding
///   [4-7] f32  blur_value
///
/// Shadow count (4 bytes):
///   [8-11] u32  shadow_count (little-endian)
///
/// Per shadow (24 bytes each):
///   [0-3]   u32  color (ARGB)
///   [4-7]   f32  blur
///   [8-11]  f32  spread
///   [12-15] f32  offset_x
///   [16-19] f32  offset_y
///   [20]    u8   style
///   [21]    u8   hidden (0 = false, 1 = true)
///   [22-23] u8   padding

const HEADER_SIZE: usize = 12; // 8 bytes blur + 4 bytes shadow count
const SHADOW_ENTRY_SIZE: usize = 24;

#[no_mangle]
pub extern "C" fn set_shape_effects() {
    let bytes = mem::bytes();

    if bytes.len() < HEADER_SIZE {
        return;
    }

    with_current_shape_mut!(state, |shape: &mut Shape| {
        // Parse blur
        let blur_present = bytes[0];
        if blur_present != 0 {
            let blur_type = RawBlurType::from(bytes[1]);
            let blur_hidden = bytes[2] != 0;
            let blur_value = f32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
            shape.set_blur(Some(Blur::new(blur_type.into(), blur_hidden, blur_value)));
        } else {
            shape.set_blur(None);
        }

        // Parse shadow count
        let shadow_count =
            u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;

        // Clear and set shadows
        shape.clear_shadows();
        let shadows_data = &bytes[HEADER_SIZE..];
        for i in 0..shadow_count {
            let offset = i * SHADOW_ENTRY_SIZE;
            if offset + SHADOW_ENTRY_SIZE > shadows_data.len() {
                break;
            }

            let entry = &shadows_data[offset..offset + SHADOW_ENTRY_SIZE];
            let color = u32::from_le_bytes([entry[0], entry[1], entry[2], entry[3]]);
            let blur = f32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]);
            let spread = f32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]);
            let offset_x = f32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]);
            let offset_y = f32::from_le_bytes([entry[16], entry[17], entry[18], entry[19]]);
            let style = RawShadowStyle::from(entry[20]);
            let hidden = entry[21] != 0;

            let shadow = Shadow::new(
                skia::Color::new(color),
                blur,
                spread,
                (offset_x, offset_y),
                style.into(),
                hidden,
            );
            shape.add_shadow(shadow);
        }
    });
}

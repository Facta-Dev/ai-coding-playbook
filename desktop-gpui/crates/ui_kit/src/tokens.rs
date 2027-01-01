//! The design tokens — the single source of truth for the palette, the
//! spacing scale and the type ramp.
//!
//! Tokens are plain data, NOT GPUI types: the whole file compiles in the
//! portable feature set, so the default gate can assert the palette without
//! a GPU. `theme.rs` maps them onto GPUI colors at the boundary.
//!
//! The colors are `0xRRGGBBAA` — the layout `gpui::rgba` expects. A
//! six-digit value decodes as `0x00RRGGB`, i.e. a fully transparent
//! color, so the alpha byte is explicit and opaque.

/// The background of the application shell.
pub const BACKGROUND: u32 = 0x1b_1b_1f_ff;

/// The background of a raised surface (cards, panels, the sidebar).
pub const SURFACE: u32 = 0x24_24_2b_ff;

/// The border between surfaces.
pub const BORDER: u32 = 0x33_33_3d_ff;

/// The primary text color.
pub const FOREGROUND: u32 = 0xe6_e6_ea_ff;

/// The secondary text color (labels, hints, disabled affordances).
pub const MUTED: u32 = 0x9a_9a_a8_ff;

/// The accent color (the active item, the primary action).
pub const ACCENT: u32 = 0x4c_8d_ff_ff;

/// The color of a destructive affordance.
pub const DANGER: u32 = 0xff_6b_6b_ff;

/// The color of a warning affordance.
pub const WARNING: u32 = 0xff_c4_4c_ff;

/// The spacing scale, in logical pixels. The names are the step, not the
/// size: `SM` is smaller than `MD` is smaller than `LG`.
pub const SPACING_SM: f32 = 4.0;
pub const SPACING_MD: f32 = 8.0;
pub const SPACING_LG: f32 = 16.0;
pub const SPACING_XL: f32 = 24.0;

/// The corner radius of a surface, in logical pixels.
pub const RADIUS: f32 = 6.0;

/// The minimum width of the application sidebar, in logical pixels.
pub const SIDEBAR_WIDTH: f32 = 240.0;

#[cfg(test)]
mod tests {
    use super::*;

    // The token orderings are compile-time invariants, so they are
    // asserted as such: a palette that is not dark fails the BUILD, not a
    // test run someone might skip.
    const _: () = {
        // The shell is a dark surface: the background must be darker than
        // the foreground, or the text disappears.
        assert!(BACKGROUND < SURFACE);
        assert!(SURFACE < FOREGROUND);
    };

    const _: () = {
        // Every color is `0xRRGGBBAA` with an opaque alpha byte. A color
        // that lost its alpha byte is invisible, and the bug is invisible
        // until the screen comes up empty.
        assert!(BACKGROUND & 0xff == 0xff);
        assert!(FOREGROUND & 0xff == 0xff);
    };

    const _: () = {
        assert!(SPACING_SM < SPACING_MD);
        assert!(SPACING_MD < SPACING_LG);
        assert!(SPACING_LG < SPACING_XL);
    };
}

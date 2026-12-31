// Copyright (c) 2026 Enzo Lombardi
// SPDX-License-Identifier: MIT

//! The Paper theme: dark ink on cream, in true colors.
//!
//! The values are those of the Paper theme in `turbo-vision`'s `true_color`
//! example. Two things need coloring, by different routes:
//!
//! - Menus, frames, dialogs and the status line take their colors from the
//!   application palette, which [`app_colors`] replaces.
//! - Scrollback cells carry the ANSI colors of the stream, which assume a
//!   black terminal. [`stream_attr`] translates them when they are drawn, so
//!   the stored cells keep the colors the producer sent.

use turbo_vision::core::palette::{Attr, TvColor, palettes};

/// Text colors, by [`TvColor::to_index`].
#[rustfmt::skip]
const TEXT: [u32; 16] = [
    0x2E_2A25, 0x1F_4E8C, 0x2F_6B3F, 0x1F_6F78, 0xA6_3228, 0x7A_3B84, 0x8A_5A1E, 0x4A_453D,
    0x95_8C7C, 0x2A_66B8, 0x2F_7D3C, 0x17_697A, 0xC0_392B, 0x9B_3FA0, 0xA8_480F, 0x14_110E,
];

/// Background colors, by the low three bits of [`TvColor::to_index`].
const GROUND: [u32; 8] = [
    0xB9_AE98, 0xFB_F6E9, 0xC5_DDB4, 0xE6_DBBF, 0xF0_C4BC, 0xE2_CBE6, 0xE8_D3AE, 0xF3_EAD6,
];

/// The sheet a stream is written on: the ground of a session window.
const SHEET: TvColor = rgb(GROUND[1]);

/// Gray stream text (thinking, timestamps). The palette's own gray is meant
/// for disabled controls and is too faint to read a paragraph in.
const FADED_INK: TvColor = rgb(0x75_6D5F);

/// Ground for a stream's blue background, whose palette entry is [`SHEET`].
const BLUE_GROUND: TvColor = rgb(0xC6_D6EA);

/// The desktop's `░` pattern.
pub const DESKTOP: Attr = Attr::new(rgb(0xC2_B596), rgb(0xD6_CAAE));

/// Track of a scrollback's scrollbar.
pub const SCROLL_TRACK: Attr = Attr::new(rgb(GROUND[0]), SHEET);

/// Thumb and arrows of a scrollback's scrollbar.
pub const SCROLL_THUMB: Attr = Attr::new(rgb(TEXT[7]), SHEET);

/// The application palette entry that colors the shadow of a button.
const BUTTON_SHADOW_ENTRY: usize = 46;

const fn rgb(value: u32) -> TvColor {
    let [_, r, g, b] = value.to_be_bytes();
    TvColor::Rgb { r, g, b }
}

/// Every entry of the standard application palette in Paper colors, for
/// `Application::set_colors`.
#[must_use]
pub fn app_colors() -> Vec<Attr> {
    let mut colors: Vec<Attr> = palettes::CP_APP_COLOR
        .iter()
        .map(|&byte| {
            Attr::new(
                rgb(TEXT[usize::from(byte & 0x0F)]),
                rgb(GROUND[usize::from(byte >> 4 & 0x07)]),
            )
        })
        .collect();
    // The shadow is the text color of its entry, black in the original.
    colors[BUTTON_SHADOW_ENTRY - 1].fg = rgb(0xAA_9E84);
    colors
}

/// The Paper attribute for one a stream set for a black terminal. The style
/// is kept.
///
/// Named colors are looked up. An RGB color the producer chose is kept, but
/// text that would not show on its ground is replaced by ink or sheet.
#[must_use]
pub fn stream_attr(attr: Attr) -> Attr {
    let fg = match attr.fg {
        TvColor::Rgb { .. } => attr.fg,
        TvColor::DarkGray => FADED_INK,
        named => rgb(TEXT[usize::from(named.to_index())]),
    };
    let bg = match attr.bg {
        TvColor::Rgb { .. } => attr.bg,
        TvColor::Black => SHEET,
        TvColor::Blue | TvColor::LightBlue => BLUE_GROUND,
        named => rgb(GROUND[usize::from(named.to_index() & 0x07)]),
    };
    let fg = if contrast(fg, bg) >= 3.0 {
        fg
    } else {
        let ink = rgb(TEXT[15]);
        if contrast(ink, bg) >= contrast(SHEET, bg) {
            ink
        } else {
            SHEET
        }
    };
    Attr::new(fg, bg).with_style(attr.style)
}

/// WCAG contrast ratio of two colors, from 1 to 21.
fn contrast(a: TvColor, b: TvColor) -> f32 {
    let luminance = |color: TvColor| {
        let linear = |channel: u8| {
            let c = f32::from(channel) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let (r, g, b) = color.to_rgb();
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use turbo_vision::core::palette::Style;

    fn named() -> impl Iterator<Item = TvColor> {
        (0..16).map(|i| Attr::from_u8(i).fg)
    }

    #[test]
    fn every_named_text_color_is_readable_and_distinct_on_the_sheet() {
        let mut seen = Vec::new();
        for color in named() {
            let attr = stream_attr(Attr::new(color, TvColor::Black));
            assert_eq!(attr.bg, SHEET);
            assert!(contrast(attr.fg, attr.bg) >= 4.5, "{color:?} is too faint");
            assert!(!seen.contains(&attr.fg), "{color:?} looks like another");
            seen.push(attr.fg);
        }
    }

    #[test]
    fn text_shows_on_every_ground_a_stream_can_set() {
        let grounds = named().chain([rgb(0), rgb(0x10_2040), rgb(0x80_8080), rgb(0xFF_FFFF)]);
        for bg in grounds {
            for fg in named().chain([bg]) {
                let attr = stream_attr(Attr::new(fg, bg));
                assert!(contrast(attr.fg, attr.bg) >= 3.0, "{fg:?} on {bg:?}");
            }
        }
    }

    #[test]
    fn a_readable_rgb_color_and_the_style_are_kept() {
        let teal = rgb(0x00_5F5F);
        let attr = stream_attr(Attr::new(teal, TvColor::Black).with_style(Style::ITALIC));
        assert_eq!(attr.fg, teal);
        assert!(attr.style.contains(Style::ITALIC));
    }

    #[test]
    fn session_windows_and_their_streams_share_a_ground() {
        // Entries 8-15 are the default (blue) window's; 9 is its active frame.
        assert_eq!(app_colors()[9 - 1].bg, SHEET);
    }
}

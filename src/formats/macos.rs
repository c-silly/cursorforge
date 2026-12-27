//! macOS `.cursor` / Mousecape `.cape` theme writer.
//! Plist with Apple cursor identifiers and uncompressed RGBA TIFF representations
//! (compatible with MaCursor and Mousecape).

use crate::formats::SizedImage;
use crate::pack::PixelImage;

/// Minimal baseline TIFF (little-endian, uncompressed 8-bit RGBA, extra sample = unassociated alpha).
/// Layout matches the 24/48pt representations used by real macOS cursor themes.
pub fn encode_tiff(image: &PixelImage) -> Vec<u8> {
    let w = image.width;
    let h = image.height;
    let pixels_len = w * h * 4;
    const IFD_OFFSET: u32 = 8;
    const ENTRY_COUNT: u16 = 11;
    const IFD_END: u32 = 8 + 2 + 11 * 12 + 4; // 146
    const BITS_OFFSET: u32 = IFD_END;
    const DATA_OFFSET: u32 = BITS_OFFSET + 8; // 154

    let mut out = Vec::with_capacity(DATA_OFFSET as usize + pixels_len as usize);
    out.extend_from_slice(b"II");
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&IFD_OFFSET.to_le_bytes());
    out.extend_from_slice(&ENTRY_COUNT.to_le_bytes());

    // (tag, type: 3=SHORT, 4=LONG, count, value or offset)
    let entries: [(u16, u16, u32, u32); 11] = [
        (256, 4, 1, w),
        (257, 4, 1, h),
        (258, 3, 4, BITS_OFFSET),
        (259, 3, 1, 1),
        (262, 3, 1, 2),
        (273, 4, 1, DATA_OFFSET),
        (277, 3, 1, 4),
        (278, 4, 1, h),
        (279, 4, 1, pixels_len),
        (284, 3, 1, 1),
        (338, 3, 1, 2),
    ];
    for (tag, ty, count, value) in entries {
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&ty.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
    }
    out.extend_from_slice(&0u32.to_le_bytes()); // next IFD
    debug_assert_eq!(out.len() as u32, BITS_OFFSET);
    for _ in 0..4 {
        out.extend_from_slice(&8u16.to_le_bytes()); // 8 bits per sample
    }
    debug_assert_eq!(out.len() as u32, DATA_OFFSET);
    out.extend_from_slice(&image.rgba_bytes());
    out
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn deterministic_uuid(slug: &str) -> String {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    for b in slug.bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x1000_0000_01b3);
    }
    let h2 = h1.rotate_left(17).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    format!(
        "{:08x}-{:04x}-4{:03x}-a{:03x}-{:012x}",
        (h1 >> 32) as u32,
        (h1 & 0xffff) as u16,
        ((h2 >> 20) & 0x0fff) as u16,
        ((h1 >> 8) & 0x0fff) as u16,
        h2 & 0xffff_ffff_ffff
    )
}

/// Build a complete macOS theme plist.
///
/// `cursors` maps Apple cursor identifiers (e.g. `com.apple.coregraphics.Arrow`)
/// to the size variants used for both standard and Retina representations.
pub fn encode_theme(
    pack_name: &str,
    slug: &str,
    author: &str,
    point_size: f64,
    cursors: &[(&str, Vec<SizedImage>)],
) -> Vec<u8> {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n");
    out.push_str("<plist version=\"1.0\">\n<dict>\n");
    out.push_str(&format!(
        "\t<key>Creator</key>\n\t<string>{}</string>\n",
        xml_escape(if author.is_empty() {
            "CursorForge"
        } else {
            author
        })
    ));
    out.push_str(&format!(
        "\t<key>Identifier</key>\n\t<string>{}</string>\n",
        xml_escape(slug)
    ));
    out.push_str(&format!(
        "\t<key>ThemeName</key>\n\t<string>{}</string>\n",
        xml_escape(pack_name)
    ));
    out.push_str("\t<key>ThemeVersion</key>\n\t<string>1.0</string>\n");
    out.push_str("\t<key>HiDPI</key>\n\t<true/>\n");
    out.push_str(&format!(
        "\t<key>UUID</key>\n\t<string>{}</string>\n",
        deterministic_uuid(slug)
    ));
    out.push_str("\t<key>Cursors</key>\n\t<dict>\n");
    for (id, frames) in cursors {
        if frames.is_empty() {
            continue;
        }
        let primary = &frames[0];
        let hx = primary.hotspot.0 as f64 * point_size / primary.size.max(1) as f64;
        let hy = primary.hotspot.1 as f64 * point_size / primary.size.max(1) as f64;
        out.push_str(&format!("\t\t<key>{}</key>\n\t\t<dict>\n", xml_escape(id)));
        out.push_str("\t\t\t<key>FrameCount</key>\n\t\t\t<integer>1</integer>\n");
        out.push_str("\t\t\t<key>FrameDuration</key>\n\t\t\t<real>1.0</real>\n");
        out.push_str(&format!(
            "\t\t\t<key>HotSpotX</key>\n\t\t\t<real>{hx:.2}</real>\n"
        ));
        out.push_str(&format!(
            "\t\t\t<key>HotSpotY</key>\n\t\t\t<real>{hy:.2}</real>\n"
        ));
        out.push_str(&format!(
            "\t\t\t<key>PointsWide</key>\n\t\t\t<real>{point_size:.1}</real>\n"
        ));
        out.push_str(&format!(
            "\t\t\t<key>PointsHigh</key>\n\t\t\t<real>{point_size:.1}</real>\n"
        ));
        out.push_str("\t\t\t<key>Representations</key>\n\t\t\t<array>\n");
        for frame in frames {
            let tiff = encode_tiff(&frame.image);
            out.push_str(&format!(
                "\t\t\t\t<data>{}</data>\n",
                base64::Engine::encode(&base64::engine::general_purpose::STANDARD, tiff)
            ));
        }
        out.push_str("\t\t\t</array>\n");
        out.push_str("\t\t</dict>\n");
    }
    out.push_str("\t</dict>\n</dict>\n</plist>\n");
    out.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiff_header_and_pixels() {
        let mut img = PixelImage::new(2, 2);
        img.set(1, 0, [1, 2, 3, 4]);
        let tiff = encode_tiff(&img);
        assert_eq!(&tiff[0..4], b"II*\0");
        assert_eq!(u32::from_le_bytes(tiff[4..8].try_into().unwrap()), 8);
        assert_eq!(u16::from_le_bytes(tiff[8..10].try_into().unwrap()), 11);
        // Tag 273 (StripOffsets) is the 6th IFD entry -> value at 8 + 2 + 5*12 + 8 = 78.
        assert_eq!(u32::from_le_bytes(tiff[78..82].try_into().unwrap()), 154);
        assert_eq!(&tiff[146..154], &[8, 0, 8, 0, 8, 0, 8, 0]);
        assert_eq!(&tiff[154..166], &[0, 0, 0, 0, 1, 2, 3, 4, 0, 0, 0, 0]);
    }

    #[test]
    fn theme_plist_is_well_formed_xml() {
        let img = PixelImage::new(2, 2);
        let bytes = encode_theme(
            "Test & Pack",
            "test-pack",
            "",
            24.0,
            &[(
                "com.apple.coregraphics.Arrow",
                vec![SizedImage {
                    size: 2,
                    image: img,
                    hotspot: (1, 1),
                }],
            )],
        );
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("Test &amp; Pack"));
        assert!(text.contains("<key>com.apple.coregraphics.Arrow</key>"));
        assert!(text.contains("<data>"));
        assert!(text.contains("</plist>"));
    }
}

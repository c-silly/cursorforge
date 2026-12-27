//! Xcursor (X11 / Wayland) binary format writer.
//! Spec: https://xorg.freedesktop.org/archive/current/doc/man/man3/Xcursor.3.xhtml

use crate::formats::SizedImage;

const MAGIC: u32 = 0x7275_6358; // "Xcur" in little-endian byte order
const IMAGE_TYPE: u32 = 0xfffd_0002;
const COMMENT_TYPE: u32 = 0xfffe_0001;

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// Encode a multi-resolution Xcursor file (optionally with a comment).
pub fn encode_xcursor(frames: &[SizedImage], comment: Option<&str>) -> Result<Vec<u8>, String> {
    if frames.is_empty() {
        return Err("cannot encode an Xcursor with zero images".into());
    }
    let ntoc = frames.len() + usize::from(comment.is_some());
    let header_len = 16u32;
    let mut out = Vec::new();
    push_u32(&mut out, MAGIC);
    push_u32(&mut out, header_len);
    push_u32(&mut out, 1); // version
    push_u32(&mut out, ntoc as u32);

    let toc_start = out.len();
    // Placeholder TOC (12 bytes per entry).
    out.resize(toc_start + ntoc * 12, 0);

    let mut toc: Vec<(u32, u32, u32)> = Vec::with_capacity(ntoc);

    if let Some(text) = comment {
        let position = out.len() as u32;
        let bytes = text.as_bytes();
        push_u32(&mut out, 20); // chunk header length
        push_u32(&mut out, COMMENT_TYPE);
        push_u32(&mut out, 1); // subtype: OTHER
        push_u32(&mut out, 1); // version
        push_u32(&mut out, bytes.len() as u32);
        out.extend_from_slice(bytes);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        toc.push((COMMENT_TYPE, 1, position));
    }

    for frame in frames {
        let (w, h) = (frame.image.width, frame.image.height);
        if w == 0 || h == 0 || w > 0x7fff || h > 0x7fff {
            return Err("invalid Xcursor image dimensions".into());
        }
        let position = out.len() as u32;
        push_u32(&mut out, 36); // chunk header length
        push_u32(&mut out, IMAGE_TYPE);
        push_u32(&mut out, frame.size); // nominal size
        push_u32(&mut out, 1); // chunk version
        push_u32(&mut out, w);
        push_u32(&mut out, h);
        push_u32(&mut out, frame.hotspot.0.min(w));
        push_u32(&mut out, frame.hotspot.1.min(h));
        push_u32(&mut out, 0); // animation delay
        for p in &frame.image.pixels {
            // Packed ARGB (A in high byte), written little-endian -> bytes B,G,R,A.
            let argb = ((p[3] as u32) << 24)
                | ((p[0] as u32) << 16)
                | ((p[1] as u32) << 8)
                | (p[2] as u32);
            push_u32(&mut out, argb);
        }
        toc.push((IMAGE_TYPE, frame.size, position));
    }

    for (i, (ty, subtype, position)) in toc.iter().enumerate() {
        let start = toc_start + i * 12;
        out[start..start + 4].copy_from_slice(&ty.to_le_bytes());
        out[start + 4..start + 8].copy_from_slice(&subtype.to_le_bytes());
        out[start + 8..start + 12].copy_from_slice(&position.to_le_bytes());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::PixelImage;

    #[test]
    fn xcursor_layout_and_argb_pixels() {
        let mut img = PixelImage::new(2, 2);
        img.set(0, 0, [10, 20, 30, 40]);
        let bytes = encode_xcursor(
            &[SizedImage {
                size: 2,
                image: img,
                hotspot: (1, 1),
            }],
            None,
        )
        .unwrap();
        assert_eq!(&bytes[0..4], b"Xcur");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 16);
        assert_eq!(u32::from_le_bytes(bytes[12..16].try_into().unwrap()), 1); // 1 toc
        assert_eq!(
            u32::from_le_bytes(bytes[16..20].try_into().unwrap()),
            IMAGE_TYPE
        );
        assert_eq!(u32::from_le_bytes(bytes[20..24].try_into().unwrap()), 2); // size 2
        assert_eq!(u32::from_le_bytes(bytes[24..28].try_into().unwrap()), 28); // chunk offset
        assert_eq!(u32::from_le_bytes(bytes[28..32].try_into().unwrap()), 36); // chunk header
        assert_eq!(u32::from_le_bytes(bytes[44..48].try_into().unwrap()), 2); // width
        assert_eq!(u32::from_le_bytes(bytes[48..52].try_into().unwrap()), 2); // height
        assert_eq!(u32::from_le_bytes(bytes[52..56].try_into().unwrap()), 1); // xhot
        assert_eq!(u32::from_le_bytes(bytes[56..60].try_into().unwrap()), 1); // yhot
        assert_eq!(&bytes[64..68], &[30, 20, 10, 40]); // BGRA on little-endian
    }
}

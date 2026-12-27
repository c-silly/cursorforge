//! Windows `.cur` cursor writer (ICO-style directory + 32bpp BMP DIB with AND mask).

use crate::formats::SizedImage;
use crate::pack::PixelImage;

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn build_dib(image: &PixelImage) -> Vec<u8> {
    let w = image.width as usize;
    let h = image.height as usize;
    let row_bytes = w.div_ceil(32) * 4;
    let and_size = row_bytes * h;
    let xor_size = w * h * 4;

    let mut dib = Vec::with_capacity(40 + xor_size + and_size);
    push_u32(&mut dib, 40); // biSize
    push_u32(&mut dib, w as u32); // biWidth
    push_u32(&mut dib, (h * 2) as u32); // biHeight (XOR + AND)
    push_u16(&mut dib, 1); // biPlanes
    push_u16(&mut dib, 32); // biBitCount
    push_u32(&mut dib, 0); // BI_RGB
    push_u32(&mut dib, (xor_size + and_size) as u32); // biSizeImage
    push_u32(&mut dib, 0); // biXPelsPerMeter
    push_u32(&mut dib, 0); // biYPelsPerMeter
    push_u32(&mut dib, 0); // biClrUsed
    push_u32(&mut dib, 0); // biClrImportant

    // XOR mask: bottom-up rows of BGRA.
    for y in (0..h).rev() {
        for x in 0..w {
            let p = image.get(x as u32, y as u32).unwrap_or_default();
            dib.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }

    // AND mask: bottom-up rows, 1 = transparent, padded to 4-byte boundary.
    for y in (0..h).rev() {
        for byte_index in 0..row_bytes {
            let mut bits = 0u8;
            for bit in 0..8 {
                let x = byte_index * 8 + bit;
                if x < w {
                    let transparent = image.get(x as u32, y as u32).is_none_or(|p| p[3] < 128);
                    if transparent {
                        bits |= 1 << (7 - bit);
                    }
                }
            }
            dib.push(bits);
        }
    }
    dib
}

/// Encode a multi-resolution Windows cursor file.
pub fn encode_cur(frames: &[SizedImage]) -> Result<Vec<u8>, String> {
    if frames.is_empty() {
        return Err("cannot encode a .cur with zero images".into());
    }
    let mut out = Vec::new();
    push_u16(&mut out, 0); // idReserved
    push_u16(&mut out, 2); // idType = cursor
    push_u16(&mut out, frames.len() as u16);

    let mut offset = 6 + 16 * frames.len() as u32;
    let mut blobs = Vec::with_capacity(frames.len());
    for frame in frames {
        if frame.image.width > 256 || frame.image.height > 256 {
            return Err("CUR frames must be at most 256x256".into());
        }
        let dib = build_dib(&frame.image);
        out.push(frame.image.width as u8); // 0 encodes 256
        out.push(frame.image.height as u8);
        out.push(0); // bColorCount
        out.push(0); // bReserved
        push_u16(&mut out, frame.hotspot.0 as u16);
        push_u16(&mut out, frame.hotspot.1 as u16);
        push_u32(&mut out, dib.len() as u32);
        push_u32(&mut out, offset);
        offset += dib.len() as u32;
        blobs.push(dib);
    }
    for blob in blobs {
        out.extend_from_slice(&blob);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::PixelImage;

    #[test]
    fn cur_header_and_hotspot() {
        let mut img = PixelImage::new(2, 2);
        img.set(0, 0, [255, 0, 0, 255]);
        img.set(1, 1, [0, 0, 255, 255]);
        let bytes = encode_cur(&[SizedImage {
            size: 2,
            image: img,
            hotspot: (1, 0),
        }])
        .unwrap();
        assert_eq!(&bytes[0..4], &[0, 0, 2, 0]); // type 2, 1 image
        assert_eq!(bytes[6], 2); // width
        assert_eq!(bytes[7], 2); // height
        assert_eq!(u16::from_le_bytes([bytes[10], bytes[11]]), 1); // xhot
        assert_eq!(u16::from_le_bytes([bytes[12], bytes[13]]), 0); // yhot
        assert_eq!(u32::from_le_bytes(bytes[14..18].try_into().unwrap()), 64); // DIB bytes
        assert_eq!(u32::from_le_bytes(bytes[18..22].try_into().unwrap()), 22); // offset
                                                                               // DIB header
        assert_eq!(u32::from_le_bytes(bytes[22..26].try_into().unwrap()), 40);
        assert_eq!(u32::from_le_bytes(bytes[30..34].try_into().unwrap()), 4);
        assert_eq!(u16::from_le_bytes([bytes[36], bytes[37]]), 32); // 32bpp
                                                                    // First XOR pixel is bottom-left (0,1) = transparent -> BGRA 0
        assert_eq!(&bytes[62..66], &[0, 0, 0, 0]);
    }
}

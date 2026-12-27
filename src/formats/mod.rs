//! Binary cursor formats for Windows, X11/Wayland, and macOS.

pub mod cur;
pub mod macos;
pub mod xcursor;

/// One cursor frame/image at a specific nominal size with its hotspot.
#[derive(Clone, Debug)]
pub struct SizedImage {
    pub size: u32,
    pub image: crate::pack::PixelImage,
    pub hotspot: (u32, u32),
}

impl SizedImage {
    /// Scale a base image to `size x size`, scaling the hotspot proportionally.
    pub fn from_base(base: &crate::pack::PixelImage, base_hotspot: (u32, u32), size: u32) -> Self {
        let image = base.scale_nearest(size, size);
        let sx = if base.width > 0 {
            (base_hotspot.0 as u64 * size as u64 / base.width as u64) as u32
        } else {
            0
        };
        let sy = if base.height > 0 {
            (base_hotspot.1 as u64 * size as u64 / base.height as u64) as u32
        } else {
            0
        };
        Self {
            size,
            image,
            hotspot: (
                sx.min(size.saturating_sub(1)),
                sy.min(size.saturating_sub(1)),
            ),
        }
    }
}

//! Camera RAW input (CR2, CR3, NEF, ARW, DNG, ORF, RW2, RAF, PEF, …).
//!
//! One `Format::Raw` covers the lot: the extensions are all "camera RAW", and
//! every one of them is read by the same Windows codec, so a chip per vendor
//! would be noise in the UI. Input only — writing RAW is a raw developer's job.
//!
//! The decode itself is [`crate::wic`]: this machine's Raw Image Extension does
//! the demosaicing, which also means the pixel result is exactly what Windows'
//! own photo viewer shows.

use std::path::Path;

use uberconv_core::{Error, Result};

/// Can this machine decode camera RAW?
pub fn available() -> bool {
    #[cfg(windows)]
    {
        return crate::wic::decoder_installed("RAW");
    }
    #[allow(unreachable_code)]
    false
}

/// Why RAW can't be read here.
pub fn unavailable_reason() -> &'static str {
    #[cfg(windows)]
    {
        return "this PC has no RAW decoder: install “Raw Image Extension” from the Microsoft \
                Store to read camera RAW files.";
    }
    #[allow(unreachable_code)]
    "camera RAW is read through the Windows Imaging Component, so it needs the Windows build."
}

/// Decode a RAW file's embedded preview into 8-bit RGBA.
pub fn decode(path: &Path) -> Result<image::RgbaImage> {
    #[cfg(windows)]
    {
        return crate::wic::decode("RAW", path);
    }
    #[allow(unreachable_code)]
    {
        let _ = path;
        Err(Error::failed(unavailable_reason()))
    }
}

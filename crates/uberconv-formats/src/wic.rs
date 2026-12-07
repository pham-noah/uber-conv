//! Windows Imaging Component: the system codecs for HEIC and camera RAW.
//!
//! Windows ships the containers but not the decoders — the HEIF and Raw Image
//! Extensions come from the Microsoft Store — so everything here is written to
//! answer "is it there?" honestly before it is used, and to name the fix when it
//! isn't. Reading through the system codec rather than a bundled decoder keeps
//! the dependency list and the licence clear; the cost is that the file only
//! converts on a PC that has the extension.

use std::path::Path;

use uberconv_core::{Error, Result};
use windows::{
    core::{GUID, HSTRING},
    Win32::{
        Foundation::GENERIC_READ,
        Graphics::Imaging::{
            CLSID_WICImagingFactory, GUID_ContainerFormatHeif, GUID_ContainerFormatRaw,
            GUID_WICPixelFormat32bppRGBA, IWICImagingFactory, WICBitmapDitherTypeNone,
            WICBitmapPaletteTypeMedianCut, WICDecodeMetadataCacheOnLoad,
        },
        System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
        },
    },
};

/// What the user has to install when the codec for `what` is missing.
pub(crate) fn hint(what: &str) -> &'static str {
    if what == "RAW" {
        "Windows needs the “Raw Image Extension” from the Microsoft Store to read camera RAW files."
    } else {
        "Windows needs the “HEIF Image Extensions” (and, for HEVC files, the HEVC video extension) from the Microsoft Store."
    }
}

fn container(what: &str) -> GUID {
    if what == "RAW" {
        GUID_ContainerFormatRaw
    } else {
        GUID_ContainerFormatHeif
    }
}

fn factory(what: &str) -> Result<IWICImagingFactory> {
    // Worker threads aren't COM-initialised; S_FALSE (already done) is fine.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| Error::failed(format!("{what}: starting WIC failed ({e})")))
    }
}

/// Is a decoder for this container actually registered on this machine? Without
/// the Store extension Windows fails the request with WINCODEC_ERR_COMPONENTNOTFOUND,
/// and every file we hand over would fail the same way — better to say so up front.
pub(crate) fn decoder_installed(what: &str) -> bool {
    match factory(what) {
        Ok(f) => unsafe { f.CreateDecoder(&container(what), std::ptr::null()).is_ok() },
        Err(_) => false,
    }
}

/// Decode the primary image of `path` to 8-bit RGBA through the system codec.
pub(crate) fn decode(what: &str, path: &Path) -> Result<image::RgbaImage> {
    let fail = |step: &str, e: windows::core::Error| {
        Error::failed(format!("{what}: {step} failed ({e}). {}", hint(what)))
    };

    unsafe {
        let factory = factory(what)?;

        let hpath = HSTRING::from(path.as_os_str());
        let decoder = factory
            .CreateDecoderFromFilename(&hpath, None, GENERIC_READ, WICDecodeMetadataCacheOnLoad)
            .map_err(|e| fail("opening the file (unsupported variant?)", e))?;

        let frame = decoder
            .GetFrame(0)
            .map_err(|e| fail("reading frame 0", e))?;
        let (mut w, mut h) = (0u32, 0u32);
        frame
            .GetSize(&mut w, &mut h)
            .map_err(|e| fail("reading the size", e))?;
        if w == 0 || h == 0 {
            return Err(Error::failed(format!(
                "{what}: the decoder returned an empty image"
            )));
        }

        let converter = factory
            .CreateFormatConverter()
            .map_err(|e| fail("creating the pixel converter", e))?;
        converter
            .Initialize(
                &frame,
                &GUID_WICPixelFormat32bppRGBA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeMedianCut,
            )
            .map_err(|e| fail("converting to RGBA", e))?;

        let stride = w * 4;
        let mut buf = vec![0u8; (stride * h) as usize];
        converter
            .CopyPixels(std::ptr::null(), stride, &mut buf)
            .map_err(|e| fail("copying pixels", e))?;

        image::RgbaImage::from_raw(w, h, buf)
            .ok_or_else(|| Error::failed(format!("{what}: decoded buffer has the wrong size")))
    }
}

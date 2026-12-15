//! Conversion into the daemon's HDR pixel format (`xbgr2101010`, PQ-encoded BT.2020).
//!
//! Images are worked on as 16-bit RGBA holding PQ signal values (8 bytes per pixel, native
//! endian, as `fast_image_resize`'s `U16x4` expects) and packed to 10 bits as the last step.
//! SDR content is placed with its white at the PQ reference white of 203 cd/m², which is where
//! the compositor shows SDR white, so SDR wallpapers look the same as without HDR.

use std::sync::OnceLock;

use image::DynamicImage;

/// Reference white for SDR content in a PQ signal (BT.2408)
const SDR_WHITE_NITS: f32 = 203.0;
/// HLG nominal peak, as used for its conversion to PQ (BT.2100)
const HLG_PEAK_NITS: f32 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Transfer {
    Sdr,
    Pq,
    Hlg,
}

/// Reads the transfer characteristics from an image's container: the `colr`/`nclx` box of
/// AVIF/HEIF files, or the `cICP` chunk of PNGs. Anything else is SDR.
pub fn detect_transfer(bytes: &[u8]) -> Transfer {
    let head = &bytes[..bytes.len().min(1 << 20)];
    let code = if let Some(i) = find(head, b"colrnclx") {
        head.get(i + 10..i + 12).map(|b| u16::from_be_bytes([b[0], b[1]]))
    } else if head.starts_with(b"\x89PNG") {
        find(head, b"cICP").and_then(|i| head.get(i + 5)).map(|&b| b as u16)
    } else {
        None
    };
    match code {
        Some(16) => Transfer::Pq,
        Some(18) => Transfer::Hlg,
        _ => Transfer::Sdr,
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Absolute luminance (cd/m²) to PQ signal (SMPTE ST 2084 inverse EOTF)
fn pq_from_nits(nits: f32) -> f32 {
    const M1: f32 = 0.159_301_76;
    const M2: f32 = 78.843_75;
    const C1: f32 = 0.835_937_5;
    const C2: f32 = 18.851_563;
    const C3: f32 = 18.6875;
    let p = (nits / 10000.0).clamp(0.0, 1.0).powf(M1);
    ((C1 + C2 * p) / (1.0 + C3 * p)).powf(M2)
}

/// HLG signal to scene-linear light (BT.2100 inverse OETF), 0..1
fn hlg_to_scene(e: f32) -> f32 {
    const A: f32 = 0.178_832_77;
    const B: f32 = 0.284_668_92;
    const C: f32 = 0.559_910_7;
    if e <= 0.5 {
        e * e / 3.0
    } else {
        (((e - C) / A).exp() + B) / 12.0
    }
}

const BT709_TO_BT2020: [[f32; 3]; 3] = [
    [0.627_404, 0.329_283, 0.043_313],
    [0.069_097, 0.919_540, 0.011_362],
    [0.016_391, 0.088_013, 0.895_595],
];

struct SdrTables {
    /// sRGB 8-bit to linear, 0..1
    linear: [f32; 256],
    /// linear 0..1 (times SDR white), in 65536 steps, to 16-bit PQ
    pq: Vec<u16>,
}

fn sdr_tables() -> &'static SdrTables {
    static TABLES: OnceLock<SdrTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut linear = [0.0; 256];
        for (i, l) in linear.iter_mut().enumerate() {
            let v = i as f32 / 255.0;
            *l = if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            };
        }
        let pq = (0..=u16::MAX)
            .map(|i| to_u16(pq_from_nits(i as f32 / 65535.0 * SDR_WHITE_NITS)))
            .collect();
        SdrTables { linear, pq }
    })
}

fn to_u16(v: f32) -> u16 {
    (v.clamp(0.0, 1.0) * 65535.0 + 0.5) as u16
}

/// One straight-alpha sRGB pixel to 16-bit PQ BT.2020 RGBA
fn sdr_pixel(t: &SdrTables, p: [u8; 4]) -> [u16; 4] {
    let rgb = [t.linear[p[0] as usize], t.linear[p[1] as usize], t.linear[p[2] as usize]];
    let mut out = [0u16; 4];
    for (o, row) in out.iter_mut().zip(BT709_TO_BT2020) {
        let l = row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2];
        *o = t.pq[(l.clamp(0.0, 1.0) * 65535.0 + 0.5) as usize];
    }
    out[3] = p[3] as u16 * 257;
    out
}

/// Straight-alpha sRGB RGBA8 to 16-bit PQ BT.2020 RGBA, as native-endian bytes
pub fn sdr_rgba8_to_pq16(rgba: &[u8]) -> Box<[u8]> {
    let t = sdr_tables();
    let mut out = Vec::with_capacity(rgba.len() * 2);
    for p in rgba.chunks_exact(4) {
        for v in sdr_pixel(t, [p[0], p[1], p[2], p[3]]) {
            out.extend_from_slice(&v.to_ne_bytes());
        }
    }
    out.into_boxed_slice()
}

/// A decoded image to 16-bit PQ BT.2020 RGBA, as native-endian bytes. PQ and HLG images are
/// assumed to use BT.2020 primaries, as they practically always do.
pub fn to_pq16(img: DynamicImage, transfer: Transfer) -> Box<[u8]> {
    match transfer {
        Transfer::Sdr => sdr_rgba8_to_pq16(img.into_rgba8().as_raw()),
        Transfer::Pq => {
            let raw = img.into_rgba16().into_raw();
            raw.iter().flat_map(|v| v.to_ne_bytes()).collect()
        }
        Transfer::Hlg => {
            let raw = img.into_rgba16().into_raw();
            let mut out = Vec::with_capacity(raw.len() * 2);
            for p in raw.chunks_exact(4) {
                let s = [p[0], p[1], p[2]].map(|v| hlg_to_scene(v as f32 / 65535.0));
                // BT.2100 OOTF with the nominal system gamma of 1.2
                let ys = 0.2627 * s[0] + 0.6780 * s[1] + 0.0593 * s[2];
                let gain = HLG_PEAK_NITS * ys.max(1e-6).powf(0.2);
                for v in s {
                    out.extend_from_slice(&to_u16(pq_from_nits(v * gain)).to_ne_bytes());
                }
                out.extend_from_slice(&p[3].to_ne_bytes());
            }
            out.into_boxed_slice()
        }
    }
}

/// A padding/fill color as one 16-bit PQ pixel, as native-endian bytes
pub fn color_pq16(color: [u8; 4]) -> [u8; 8] {
    let p = sdr_pixel(sdr_tables(), color);
    let mut out = [0; 8];
    for (o, v) in out.chunks_exact_mut(2).zip(p) {
        o.copy_from_slice(&v.to_ne_bytes());
    }
    out
}

/// 16-bit PQ RGBA (native-endian bytes) to `xbgr2101010`
pub fn pack(pq16: &[u8]) -> Box<[u8]> {
    let mut out = Vec::with_capacity(pq16.len() / 2);
    for p in pq16.chunks_exact(8) {
        let c = |i: usize| {
            let v = u16::from_ne_bytes([p[i], p[i + 1]]) as u32;
            (v * 1023 + 32767) / 65535
        };
        let px = c(0) | c(2) << 10 | c(4) << 20 | 0b11 << 30;
        out.extend_from_slice(&px.to_le_bytes());
    }
    out.into_boxed_slice()
}

/// A solid color as one `xbgr2101010` pixel
pub fn color_pixel(color: [u8; 4]) -> [u8; 4] {
    let packed = pack(&color_pq16(color));
    [packed[0], packed[1], packed[2], packed[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channels(px: [u8; 4]) -> [u32; 3] {
        let v = u32::from_le_bytes(px);
        [v & 0x3ff, (v >> 10) & 0x3ff, (v >> 20) & 0x3ff]
    }

    #[test]
    fn sdr_white_is_pq_reference_white() {
        // 203 cd/m² is 0.5806 in PQ, i.e. code 594 of 1023
        let [r, g, b] = channels(color_pixel([255, 255, 255, 255]));
        assert_eq!((r, g, b), (594, 594, 594));
        assert_eq!(channels(color_pixel([0, 0, 0, 255])), [0, 0, 0]);
    }

    #[test]
    fn sdr_red_is_inside_bt2020() {
        let [r, g, b] = channels(color_pixel([255, 0, 0, 255]));
        assert!(r > g && g > b && r < 594, "{r} {g} {b}");
    }

    #[test]
    fn pq_passes_through() {
        let img = image::Rgba::<u16>([65535, 32768, 0, 65535]);
        let img = DynamicImage::ImageRgba16(image::ImageBuffer::from_pixel(1, 1, img));
        let packed = pack(&to_pq16(img, Transfer::Pq));
        let [r, g, b] = channels([packed[0], packed[1], packed[2], packed[3]]);
        assert_eq!((r, g, b), (1023, 512, 0));
    }

    #[test]
    fn hlg_reference_white_lands_near_203_nits() {
        // HLG 0.75 is reference white (BT.2408), ~203 cd/m² at a 1000 cd/m² peak
        let v = (0.75 * 65535.0) as u16;
        let img = image::Rgba::<u16>([v, v, v, 65535]);
        let img = DynamicImage::ImageRgba16(image::ImageBuffer::from_pixel(1, 1, img));
        let packed = pack(&to_pq16(img, Transfer::Hlg));
        let [r, ..] = channels([packed[0], packed[1], packed[2], packed[3]]);
        assert!((585..=605).contains(&r), "{r}");
    }

    #[test]
    fn detects_avif_nclx() {
        let mut avif = b"....ftypavif....colrnclx".to_vec();
        avif.extend_from_slice(&[0, 9, 0, 16, 0, 9, 0x80]);
        assert_eq!(detect_transfer(&avif), Transfer::Pq);
        let mut png = b"\x89PNG\r\n\x1a\n....cICP".to_vec();
        png.extend_from_slice(&[9, 18, 0, 1]);
        assert_eq!(detect_transfer(&png), Transfer::Hlg);
        assert_eq!(detect_transfer(b"\xff\xd8\xff"), Transfer::Sdr);
    }
}

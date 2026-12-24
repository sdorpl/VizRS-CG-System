//! Obrazy z assets: PNG, JPEG i WebP (nieruchomy i animowany) → `Pixmap` (alfa przemnożona, jak w Skia). Inne formaty
//! (GIF, SVG, wideo) renderer natywny zgłasza jako nieobsługiwane (strona wraca do Chromium).

use std::sync::Arc;

use tiny_skia::{IntSize, Pixmap};

/// Najwięcej pamięci na klatki jednej animacji: klatki trzymane są rozpakowane, bo dekodowanie pełnego kadru WebP
/// w trakcie rysowania nie mieści się w czasie klatki kanału na jednym rdzeniu Ampere A1.
pub const ANIM_MAX_BYTES: usize = 128 << 20;

/// Animacja: klatki złożone na pełnym płótnie i ich końce (ms od początku), liczba odtworzeń (0 – bez końca).
pub struct Anim {
    pub frames: Vec<Arc<Pixmap>>,
    pub ends: Vec<f64>,
    pub plays: u32,
}

impl Anim {
    /// Klatka w chwili `ms` od początku odtwarzania; po ostatnim odtworzeniu zostaje ostatnia.
    pub fn frame_at(&self, ms: f64) -> usize {
        let last = self.frames.len().saturating_sub(1);
        let total = self.ends.last().copied().unwrap_or(0.0);
        if total <= 0.0 || (self.plays > 0 && ms >= total * f64::from(self.plays)) {
            return last;
        }
        let t = ms.max(0.0) % total;
        self.ends.iter().position(|e| t < *e).unwrap_or(last)
    }
}

/// Wynik wczytania obrazu.
pub enum Decoded {
    Still(Pixmap),
    Anim(Anim),
    /// Animacja za duża do trzymania w pamięci (`ANIM_MAX_BYTES`) – rysuje ją Chromium.
    TooBig,
}

pub fn decode(data: &[u8]) -> Result<Decoded, String> {
    if data.len() >= 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        return decode_webp(data);
    }
    decode_still(data).map(Decoded::Still)
}

fn decode_still(data: &[u8]) -> Result<Pixmap, String> {
    if data.starts_with(b"\x89PNG") {
        return decode_png(data);
    }
    if data.starts_with(&[0xff, 0xd8]) {
        return decode_jpeg(data);
    }
    Err("nieobsługiwany format obrazu".into())
}

/// Czy renderer natywny umie narysować plik o tej nazwie (lista rozszerzeń – `vizrs_model::native::IMAGE_EXTS`).
pub use vizrs_model::native::image_supported as supported_name;

fn premultiplied(mut rgba: Vec<u8>, w: u32, h: u32) -> Result<Pixmap, String> {
    for p in rgba.as_chunks_mut::<4>().0 {
        let a = u16::from(p[3]);
        if a < 255 {
            for c in &mut p[..3] {
                *c = ((u16::from(*c) * a + 127) / 255) as u8;
            }
        }
    }
    Pixmap::from_vec(rgba, IntSize::from_wh(w, h).ok_or("pusty obraz")?).ok_or_else(|| "zły rozmiar obrazu".into())
}

fn decode_png(data: &[u8]) -> Result<Pixmap, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(data));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|e| format!("PNG: {e}"))?;
    let size = reader.output_buffer_size().ok_or("PNG: za duży")?;
    if size > 256 << 20 {
        return Err("PNG: za duży".into());
    }
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("PNG: {e}"))?;
    buf.truncate(info.buffer_size());
    let (w, h) = (info.width, info.height);
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err("PNG: paleta bez rozwinięcia".into()),
    };
    premultiplied(rgba, w, h)
}

/// WebP stratny i bezstratny, z alfą i bez, nieruchomy i animowany.
fn decode_webp(data: &[u8]) -> Result<Decoded, String> {
    let mut dec = image_webp::WebPDecoder::new(std::io::Cursor::new(data)).map_err(|e| format!("WebP: {e}"))?;
    let (w, h) = dec.dimensions();
    let size = dec.output_buffer_size().ok_or("WebP: za duży")?;
    if size > 256 << 20 {
        return Err("WebP: za duży".into());
    }
    let alpha = dec.has_alpha();
    let rgba = |buf: Vec<u8>| if alpha { buf } else { buf.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect() };
    if !dec.is_animated() {
        let mut buf = vec![0; size];
        dec.read_image(&mut buf).map_err(|e| format!("WebP: {e}"))?;
        return premultiplied(rgba(buf), w, h).map(Decoded::Still);
    }
    let count = dec.num_frames() as usize;
    if (w as usize * h as usize * 4).saturating_mul(count) > ANIM_MAX_BYTES {
        return Ok(Decoded::TooBig);
    }
    let plays = match dec.loop_count() {
        image_webp::LoopCount::Forever => 0,
        image_webp::LoopCount::Times(n) => u32::from(n.get()),
    };
    let mut a = Anim { frames: Vec::with_capacity(count), ends: Vec::with_capacity(count), plays };
    let mut end = 0.0;
    for _ in 0..count {
        let mut buf = vec![0; size];
        let ms = dec.read_frame(&mut buf).map_err(|e| format!("WebP: {e}"))?;
        // jak przeglądarki: klatka do 10 ms trwa 100 ms
        end += if ms <= 10 { 100.0 } else { f64::from(ms) };
        a.frames.push(Arc::new(premultiplied(rgba(buf), w, h)?));
        a.ends.push(end);
    }
    if a.frames.is_empty() {
        return Err("WebP: animacja bez klatek".into());
    }
    Ok(Decoded::Anim(a))
}

fn decode_jpeg(data: &[u8]) -> Result<Pixmap, String> {
    let mut dec = jpeg_decoder::Decoder::new(std::io::Cursor::new(data));
    let px = dec.decode().map_err(|e| format!("JPEG: {e}"))?;
    let info = dec.info().ok_or("JPEG: brak nagłówka")?;
    let (w, h) = (u32::from(info.width), u32::from(info.height));
    let rgba: Vec<u8> = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => px.as_chunks::<3>().0.iter().flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        jpeg_decoder::PixelFormat::L16 => px.as_chunks::<2>().0.iter().flat_map(|p| [p[0], p[0], p[0], 255]).collect(),
        jpeg_decoder::PixelFormat::CMYK32 => px
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| {
                let k = 255 - u16::from(p[3]);
                let ch = |c: u8| ((255 - u16::from(c)) * k / 255) as u8;
                [ch(p[0]), ch(p[1]), ch(p[2]), 255]
            })
            .collect(),
    };
    premultiplied(rgba, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn still(data: &[u8]) -> Pixmap {
        match decode(data).unwrap() {
            Decoded::Still(p) => p,
            _ => panic!("nieruchomy obraz"),
        }
    }

    /// Animowany WebP z klatek VP8L (koder z image-webp): (x, y, w, h, ms, mieszanie, sprzątanie, RGBA).
    #[allow(clippy::type_complexity)]
    fn animated(w: u32, h: u32, plays: u16, frames: &[(u32, u32, u32, u32, u32, bool, bool, [u8; 4])]) -> Vec<u8> {
        let le3 = |v: u32| v.to_le_bytes()[..3].to_vec();
        let mut body = b"WEBPVP8X\x0a\0\0\0".to_vec();
        body.extend([0b0001_0010, 0, 0, 0]);
        body.extend(le3(w - 1));
        body.extend(le3(h - 1));
        body.extend(b"ANIM\x06\0\0\0\0\0\0\0");
        body.extend(plays.to_le_bytes());
        for &(x, y, fw, fh, ms, blend, dispose, c) in frames {
            let mut one = Vec::new();
            let px: Vec<u8> = (0..fw * fh).flat_map(|_| c).collect();
            image_webp::WebPEncoder::new(&mut one).encode(&px, fw, fh, image_webp::ColorType::Rgba8).unwrap();
            let at = one.windows(4).position(|t| t == b"VP8L").unwrap();
            let mut f = Vec::new();
            for v in [x / 2, y / 2, fw - 1, fh - 1, ms] {
                f.extend(le3(v));
            }
            f.push(u8::from(!blend) << 1 | u8::from(dispose));
            f.extend(&one[at..]);
            body.extend(b"ANMF");
            body.extend((f.len() as u32).to_le_bytes());
            body.extend(f);
        }
        let mut out = b"RIFF".to_vec();
        out.extend((body.len() as u32).to_le_bytes());
        out.extend(body);
        out
    }

    #[test]
    fn animated_webp_frames_and_timing() {
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let data = animated(
            4,
            2,
            2,
            &[(0, 0, 4, 2, 40, true, false, red), (2, 0, 2, 2, 5, true, true, blue), (0, 0, 2, 2, 60, true, false, blue)],
        );
        let Decoded::Anim(a) = decode(&data).unwrap() else { panic!("animacja") };
        assert_eq!((a.frames.len(), a.plays, a.ends.as_slice()), (3, 2, &[40.0, 140.0, 200.0][..]));
        let px = |f: usize, x: usize| a.frames[f].data()[x * 4..x * 4 + 4].to_vec();
        assert_eq!((px(0, 3), px(1, 0), px(1, 3)), (red.to_vec(), red.to_vec(), blue.to_vec()));
        assert_eq!((px(2, 0), px(2, 3)), (blue.to_vec(), vec![0; 4]), "sprzątanie prostokąta poprzedniej klatki");
        assert_eq!([0.0, 39.0, 40.0, 150.0, 200.0, 399.0, 400.0, 9e9].map(|t| a.frame_at(t)), [0, 0, 1, 2, 0, 2, 2, 2]);
    }

    #[test]
    fn png_round_trip_premultiplies() {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, 1, 1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().unwrap().write_image_data(&[255, 0, 0, 128]).unwrap();
        }
        let p = still(&out);
        assert_eq!(&p.data()[..4], &[128, 0, 0, 128]);
        assert!(decode(b"GIF89a").is_err());
        assert!(supported_name("Logo.PNG") && supported_name("a.WEBP") && !supported_name("a.gif"));
        // WebP bezstratny z alfą (koder z image-webp): ten sam piksel co PNG wyżej
        let mut webp = Vec::new();
        image_webp::WebPEncoder::new(&mut webp).encode(&[255, 0, 0, 128, 0, 0, 255, 255], 2, 1, image_webp::ColorType::Rgba8).unwrap();
        let p = still(&webp);
        assert_eq!((p.width(), p.height()), (2, 1));
        assert_eq!(&p.data()[..8], &[128, 0, 0, 128, 0, 0, 255, 255]);
    }
}

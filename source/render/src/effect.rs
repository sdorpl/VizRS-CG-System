//! Efekty całego elementu (`motion`) na gotowej warstwie: cień sylwetki (`drop-shadow` – rozdzielenie RGB i poświata),
//! żaluzja (`mask-image`) i rzut z perspektywą (odwrócenia 3D). Zwykłe pętle po pikselach, bez kodu zależnego od
//! procesora – na x86 i ARM (Ampere A1) ten sam wynik, wektoryzację robi kompilator.

use tiny_skia::{IntRect, Pixmap, Transform};

use crate::blur;
use crate::display::{Color, Homography};

/// Punkt płaszczyzny po rzucie; `None` – za kamerą albo tuż przy niej.
pub fn project(h: &Homography, x: f32, y: f32) -> Option<(f32, f32)> {
    let w = h[6] * x + h[7] * y + h[8];
    (w > 1e-3).then(|| ((h[0] * x + h[1] * y + h[2]) / w, (h[3] * x + h[4] * y + h[5]) / w))
}

/// `a · b` (najpierw `b`).
pub fn mul3(a: &Homography, b: &Homography) -> Homography {
    let mut o = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            o[r * 3 + c] = (0..3).map(|k| a[r * 3 + k] * b[k * 3 + c]).sum();
        }
    }
    o
}

/// Przekształcenie afiniczne jako macierz 3 × 3.
pub fn affine3(t: &Transform) -> Homography {
    [t.sx, t.kx, t.tx, t.ky, t.sy, t.ty, 0.0, 0.0, 1.0]
}

/// Odwrotność (`None` – element stoi bokiem do widza).
pub fn invert3(m: &Homography) -> Option<Homography> {
    let m: [f64; 9] = m.map(f64::from);
    let co = |a: usize, b: usize, c: usize, d: usize| m[a] * m[b] - m[c] * m[d];
    let adj = [
        co(4, 8, 5, 7),
        co(2, 7, 1, 8),
        co(1, 5, 2, 4),
        co(5, 6, 3, 8),
        co(0, 8, 2, 6),
        co(2, 3, 0, 5),
        co(3, 7, 4, 6),
        co(1, 6, 0, 7),
        co(0, 4, 1, 3),
    ];
    let det = m[0] * adj[0] + m[1] * adj[3] + m[2] * adj[6];
    (det.abs() > 1e-9).then(|| adj.map(|v| (v / det) as f32))
}

/// `perspective(d) rotateX(ax) rotateY(ay)` na płaszczyźnie z = 0 (stopnie).
pub fn flip(ax: f64, ay: f64, d: f64) -> Homography {
    let ((sa, ca), (sb, cb)) = (ax.to_radians().sin_cos(), ay.to_radians().sin_cos());
    // z = y·sin(ax) − x·sin(ay)·cos(ax); w = 1 − z / d
    [cb, 0.0, 0.0, sa * sb, ca, 0.0, sb * ca / d, -sa / d, 1.0].map(|v| v as f32)
}

/// Rzut warstwy na prostokąt `r` płótna: `m` · `h` · `to_flat` (piksel warstwy → układ elementu), próbkowanie dwuliniowe,
/// poza warstwą przezroczysto (krawędź elementu wychodzi wygładzona).
pub fn warp(layer: &Pixmap, m: &Transform, h: &Homography, to_flat: &Transform, r: IntRect) -> Option<Pixmap> {
    let inv = invert3(&mul3(&mul3(&affine3(m), h), &affine3(to_flat)))?;
    let mut out = Pixmap::new(r.width(), r.height())?;
    let (lw, lh) = (layer.width() as i32, layer.height() as i32);
    let src = layer.data();
    let texel = |x: i32, y: i32| -> [f32; 4] {
        if x < 0 || y < 0 || x >= lw || y >= lh {
            return [0.0; 4];
        }
        let i = (y as usize * lw as usize + x as usize) * 4;
        [src[i], src[i + 1], src[i + 2], src[i + 3]].map(f32::from)
    };
    let stride = r.width() as usize * 4;
    for (j, row) in out.data_mut().chunks_exact_mut(stride).enumerate() {
        let y = r.y() as f32 + j as f32 + 0.5;
        for (i, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = r.x() as f32 + i as f32 + 0.5;
            let Some((u, v)) = project(&inv, x, y) else { continue };
            let (u, v) = (u - 0.5, v - 0.5);
            if !(u > -1.0 && v > -1.0 && u < lw as f32 && v < lh as f32) {
                continue;
            }
            let (iu, iv) = (u.floor(), v.floor());
            let (fu, fv) = (u - iu, v - iv);
            let (iu, iv) = (iu as i32, iv as i32);
            let (a, b, c, d) = (texel(iu, iv), texel(iu + 1, iv), texel(iu, iv + 1), texel(iu + 1, iv + 1));
            for k in 0..4 {
                let top = a[k] + (b[k] - a[k]) * fu;
                let low = c[k] + (d[k] - c[k]) * fu;
                px[k] = (top + (low - top) * fv + 0.5) as u8;
            }
            for k in 0..3 {
                px[k] = px[k].min(px[3]);
            }
        }
    }
    Some(out)
}

/// `v / 255` z zaokrągleniem dla v ≤ 255 · 255 (bez dzielenia, mieści się w `u16`).
#[inline(always)]
fn div255(v: u16) -> u16 {
    let v = v + 128;
    (v + (v >> 8)) >> 8
}

/// Obraz `src` na `dst` w pełnych pikselach (`x`, `y`) z kryciem `alpha` – zwykłe nakładanie (przemnożona alfa).
/// Warstwy i rastry z pamięci idą zawsze tędy: arytmetyka całkowita jest kilka razy szybsza od `draw_pixmap`,
/// który ten sam przypadek liczy zmiennoprzecinkowo, przez wzorzec.
pub fn over(dst: &mut Pixmap, src: &Pixmap, x: i32, y: i32, alpha: f32) {
    let k = (alpha.clamp(0.0, 1.0) * 255.0).round() as u16;
    let (dw, dh, sw, sh) = (dst.width() as i64, dst.height() as i64, src.width() as i64, src.height() as i64);
    let (x, y) = (i64::from(x), i64::from(y));
    let (x0, x1, y0, y1) = (x.max(0), (x + sw).min(dw), y.max(0), (y + sh).min(dh));
    if k == 0 || x1 <= x0 || y1 <= y0 {
        return;
    }
    let n = (x1 - x0) as usize * 4;
    let from = src.data();
    let to = dst.data_mut();
    for row in y0..y1 {
        let s = ((row - y) * sw + x0 - x) as usize * 4;
        let d = (row * dw + x0) as usize * 4;
        // po 8 px: puste kawałki (większość warstwy tekstu i cienia) i pełne krycie bez liczenia
        for (d, s) in to[d..d + n].chunks_mut(32).zip(from[s..s + n].chunks(32)) {
            let (dp, sp) = (d.as_chunks_mut::<4>().0, s.as_chunks::<4>().0);
            let (any, all) = sp.iter().fold((0, 255), |(o, a), p| (o | p[3], a & p[3]));
            if any == 0 {
                continue;
            }
            if all == 255 && k == 255 {
                dp.copy_from_slice(sp);
                continue;
            }
            for (d, s) in dp.iter_mut().zip(sp) {
                let s = s.map(|v| div255(u16::from(v) * k));
                let rest = 255 - s[3];
                for (d, s) in d.iter_mut().zip(s) {
                    *d = (s + div255(u16::from(*d) * rest)).min(255) as u8;
                }
            }
        }
    }
}

/// `drop-shadow(ox oy σ color)`: sylwetka warstwy w kolorze cienia, rozmyta i przesunięta, pod warstwą.
pub fn drop_shadow(pix: &mut Pixmap, ox: f32, oy: f32, sigma: f32, color: Color) {
    let (w, h) = (pix.width() as usize, pix.height() as usize);
    let mut alpha: Vec<u8> = pix.data().as_chunks::<4>().0.iter().map(|p| p[3]).collect();
    blur::gaussian(&mut alpha, w, h, 1, sigma);
    let (ix, iy) = (ox.floor(), oy.floor());
    let (fx, fy) = (((ox - ix) * 256.0) as u32, ((oy - iy) * 256.0) as u32);
    let (ix, iy) = (ix as isize, iy as isize);
    // wiersz sylwetki przesunięty w poziomie (z ułamkiem piksela); `None` – poza warstwą
    let shifted = |y: isize, out: &mut [u32]| {
        out.fill(0);
        if y < 0 || y >= h as isize {
            return;
        }
        let src = &alpha[y as usize * w..(y as usize + 1) * w];
        for (off, k) in [(ix, 256 - fx), (ix + 1, fx)] {
            if k == 0 {
                continue;
            }
            let (from, to) = (off.max(0) as usize, (-off).max(0) as usize);
            for (o, s) in out.iter_mut().skip(from).zip(src.iter().skip(to)) {
                *o += u32::from(*s) * k;
            }
        }
    };
    let rgba =
        [color[0] * color[3], color[1] * color[3], color[2] * color[3], color[3]].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u32);
    let (mut a, mut b) = (vec![0u32; w], vec![0u32; w]);
    for (y, row) in pix.data_mut().chunks_exact_mut(w * 4).enumerate() {
        shifted(y as isize - iy, &mut a);
        if fy > 0 {
            shifted(y as isize - iy - 1, &mut b);
        }
        for ((px, a), b) in row.as_chunks_mut::<4>().0.iter_mut().zip(&a).zip(&b) {
            // pokrycie cienia 0–255 (z 16 bitów ułamka)
            let cover = (a * (256 - fy) + b * fy + (1 << 15)) >> 16;
            if cover == 0 || px[3] == 255 {
                continue;
            }
            let k = cover * (255 - u32::from(px[3]));
            for (p, c) in px.iter_mut().zip(rgba) {
                *p = (u32::from(*p) + (c * k + 32512) / 65025).min(255) as u8;
            }
        }
    }
}

/// Żaluzja: 8 listew pola `w`×`h`, z każdej widać od góry część `open`; poza polem nic (maska obejmuje pole elementu).
/// Krawędzie twarde – o pikselu decyduje jego środek, jak w `repeating-linear-gradient`.
pub fn shutter(pix: &mut Pixmap, m: &Transform, w: f32, h: f32, open: f32) {
    let Some(inv) = m.invert() else {
        pix.fill(tiny_skia::Color::TRANSPARENT);
        return;
    };
    let stride = pix.width() as usize * 4;
    let slat = h / 8.0;
    for (j, row) in pix.data_mut().chunks_exact_mut(stride).enumerate() {
        let y = j as f32 + 0.5;
        for (i, px) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = i as f32 + 0.5;
            let u = inv.sx * x + inv.kx * y + inv.tx;
            let v = inv.ky * x + inv.sy * y + inv.ty;
            if u < 0.0 || v < 0.0 || u >= w || v >= h || (v / slat).fract() >= open {
                *px = [0; 4];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(w: u32, h: u32, x: std::ops::Range<u32>, y: std::ops::Range<u32>) -> Pixmap {
        let mut p = Pixmap::new(w, h).unwrap();
        for j in y {
            for i in x.clone() {
                let k = ((j * w + i) * 4) as usize;
                p.data_mut()[k..k + 4].copy_from_slice(&[255; 4]);
            }
        }
        p
    }
    fn at(p: &Pixmap, x: u32, y: u32) -> [u8; 4] {
        let c = p.pixel(x, y).unwrap();
        [c.red(), c.green(), c.blue(), c.alpha()]
    }

    /// Tak samo jak `draw_pixmap` (różnica najwyżej 1 w kanale: tam liczby zmiennoprzecinkowe), także z wyjściem za brzeg.
    #[test]
    fn over_like_draw_pixmap() {
        let mut src = Pixmap::new(41, 9).unwrap();
        for (i, p) in src.data_mut().as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let a = [0, 255, 13, 128, 200, 1][i / 7 % 6];
            *p = [a, a / 2, (i % 256).min(a as usize) as u8, a];
        }
        for (x, y, alpha) in [(3, 2, 1.0), (-5, -3, 0.4), (30, 8, 0.99), (60, 0, 1.0), (2, 1, 0.0)] {
            let mut a = Pixmap::new(50, 12).unwrap();
            a.fill(tiny_skia::Color::from_rgba8(40, 90, 200, 180));
            let mut b = a.clone();
            over(&mut a, &src, x, y, alpha);
            let paint = tiny_skia::PixmapPaint { opacity: alpha, ..Default::default() };
            b.draw_pixmap(x, y, src.as_ref(), &paint, Transform::identity(), None);
            let worst = a.data().iter().zip(b.data()).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(worst <= Some(1), "{x},{y} {alpha}: {worst:?}");
        }
        assert!((0..=255 * 255u32).all(|v| u32::from(div255(v as u16)) == (v + 127) / 255));
    }

    #[test]
    fn inverse_and_perspective() {
        let h = flip(0.0, 60.0, 1200.0);
        // x = 600: cos 60° = ½, oddala się o 600·sin 60° → mniejszy
        let (x, y) = project(&h, 600.0, 100.0).unwrap();
        let w = 1.0 + 600.0 * 60f32.to_radians().sin() / 1200.0;
        assert!((x - 300.0 / w).abs() < 1e-2 && (y - 100.0 / w).abs() < 1e-2);
        let (a, b) = project(&invert3(&h).unwrap(), x, y).unwrap();
        assert!((a - 600.0).abs() < 0.05 && (b - 100.0).abs() < 0.05);
        assert!(invert3(&flip(0.0, 90.0, 1200.0)).is_none(), "bokiem do widza");
    }

    #[test]
    fn warp_without_rotation_is_identity() {
        let src = filled(20, 10, 3..9, 2..7);
        let r = IntRect::from_xywh(0, 0, 20, 10).unwrap();
        let id = Transform::identity();
        assert_eq!(warp(&src, &id, &flip(0.0, 0.0, 1200.0), &id, r).unwrap().data(), src.data());
    }

    #[test]
    fn drop_shadow_goes_under() {
        let mut p = filled(20, 5, 5..10, 0..5);
        drop_shadow(&mut p, 3.0, 0.0, 0.0, [1.0, 0.0, 0.0, 0.5]);
        assert_eq!(at(&p, 7, 2), [255; 4]);
        assert_eq!(at(&p, 11, 2), [128, 0, 0, 128]);
        assert_eq!((at(&p, 13, 2)[3], at(&p, 4, 2)[3]), (0, 0));
        let mut q = filled(20, 5, 5..10, 0..5);
        drop_shadow(&mut q, -2.5, 0.0, 0.0, [0.0, 0.0, 1.0, 1.0]);
        assert_eq!((at(&q, 3, 2)[3], at(&q, 2, 2)[3], at(&q, 1, 2)[3]), (255, 128, 0));
    }

    #[test]
    fn shutter_opens_slats_from_the_top() {
        let mut p = filled(4, 80, 0..4, 0..80);
        shutter(&mut p, &Transform::identity(), 4.0, 80.0, 0.3);
        assert_eq!((at(&p, 1, 2)[3], at(&p, 1, 3)[3], at(&p, 1, 12)[3], at(&p, 1, 19)[3]), (255, 0, 255, 0));
    }
}

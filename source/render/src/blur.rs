//! Rozmycie gaussowskie przybliżone trzema rozmyciami pudełkowymi (jak SVG/CSS `feGaussianBlur` w Skia):
//! `filter: blur(σ)`, cienie pól (`box-shadow`, σ = promień / 2) i tekstu (`text-shadow`).

/// Długość pudełka dla σ (Filter Effects §feGaussianBlur: d = ⌊σ · 3√(2π) / 4 + 0,5⌋).
fn box_size(sigma: f32) -> usize {
    ((sigma * 3.0 * (2.0 * std::f32::consts::PI).sqrt() / 4.0) + 0.5).floor().max(1.0) as usize
}

/// Trzy przejścia pudełkowe (σ ≈ gauss): długość okna i przesunięcie początku okna wobec piksela.
fn passes(sigma: f32) -> [(usize, usize); 3] {
    let d = box_size(sigma);
    if d % 2 == 1 {
        [(d, d / 2); 3]
    } else {
        // parzyste d: dwa pudełka przesunięte w przeciwne strony i jedno d+1 wyśrodkowane
        [(d, d / 2), (d, d / 2 - 1), (d + 1, d / 2)]
    }
}

/// Średnia okna z zaokrągleniem, bez dzielenia: `(sum + d/2) / d` jako mnożenie przez odwrotność w 24 bitach ułamka
/// (wynik co do bitu ten sam dla d < 256, mieści się w `u32`).
#[derive(Clone, Copy)]
struct Mean {
    half: u32,
    inv: u32,
}

impl Mean {
    fn new(d: usize) -> Mean {
        Mean { half: d as u32 / 2, inv: (1u32 << 24).div_ceil(d as u32) }
    }

    #[inline(always)]
    fn of(self, sum: u32) -> u8 {
        (((sum + self.half) * self.inv) >> 24) as u8
    }
}

/// Dodaje do sum wiersz wchodzący do okna.
#[inline]
fn enter(sum: &mut [u32], row: &[u8]) {
    for (s, v) in sum.iter_mut().zip(row) {
        *s += u32::from(*v);
    }
}

/// Odejmuje od sum wiersz wychodzący z okna.
#[inline]
fn leave(sum: &mut [u32], row: &[u8]) {
    for (s, v) in sum.iter_mut().zip(row) {
        *s -= u32::from(*v);
    }
}

/// Przejście w pionie: sumy okna dla wszystkich kolumn naraz (proste pętle po wierszu – kompilator zamienia je
/// na instrukcje wektorowe, SSE i NEON tak samo). `row` – bajtów w wierszu.
fn down(src: &[u8], dst: &mut [u8], row: usize, sum: &mut Vec<u32>, (d, lead): (usize, usize)) {
    let h = src.len() / row;
    let line = |y: usize| &src[y * row..(y + 1) * row];
    let mean = Mean::new(d);
    sum.clear();
    sum.resize(row, 0);
    // okno [y - lead, y - lead + d); przed pierwszym wierszem weszły wiersze 0 .. d - lead
    for y in 0..(d - lead).min(h) {
        enter(sum, line(y));
    }
    for (y, out) in dst.chunks_exact_mut(row).enumerate() {
        for (o, s) in out.iter_mut().zip(sum.iter()) {
            *o = mean.of(*s);
        }
        if y + d - lead < h {
            enter(sum, line(y + d - lead));
        }
        if y >= lead {
            leave(sum, line(y - lead));
        }
    }
}

/// Przejście w poziomie jednego wiersza; `N` – kanałów na piksel.
fn across<const N: usize>(src: &[u8], dst: &mut [u8], (d, lead): (usize, usize)) {
    let (src, dst) = (src.as_chunks::<N>().0, dst.as_chunks_mut::<N>().0);
    let w = src.len();
    let mean = Mean::new(d);
    let mut sum = [0u32; N];
    for p in &src[..(d - lead).min(w)] {
        enter(&mut sum, p);
    }
    for (x, out) in dst.iter_mut().enumerate() {
        for (o, s) in out.iter_mut().zip(sum) {
            *o = mean.of(s);
        }
        if let Some(p) = src.get(x + d - lead) {
            enter(&mut sum, p);
        }
        if x >= lead {
            leave(&mut sum, &src[x - lead]);
        }
    }
}

/// Rozmywa obraz `w`×`h` o `ch` kanałach (1 – alfa, 4 – RGBA z przemnożoną alfą).
pub fn gaussian(data: &mut [u8], w: usize, h: usize, ch: usize, sigma: f32) {
    if sigma < 0.3 || w == 0 || h == 0 {
        return;
    }
    let data = &mut data[..w * h * ch];
    let (row, steps) = (w * ch, passes(sigma));
    let (mut a, mut b) = (vec![0u8; row], vec![0u8; row]);
    for line in data.chunks_exact_mut(row) {
        a.copy_from_slice(line);
        for step in steps {
            if ch == 4 {
                across::<4>(&a, &mut b, step);
            } else {
                across::<1>(&a, &mut b, step);
            }
            std::mem::swap(&mut a, &mut b);
        }
        line.copy_from_slice(&a);
    }
    let (mut tmp, mut sum) = (vec![0u8; data.len()], Vec::new());
    down(data, &mut tmp, row, &mut sum, steps[0]);
    down(&tmp, data, row, &mut sum, steps[1]);
    down(data, &mut tmp, row, &mut sum, steps[2]);
    data.copy_from_slice(&tmp);
    if ch == 4 {
        // po zaokrągleniach kolor nie może przekroczyć alfy (przemnożenie)
        for p in data.as_chunks_mut::<4>().0 {
            for k in 0..3 {
                p[k] = p[k].min(p[3]);
            }
        }
    }
}

/// Rozmycie obrazu w jednym kolorze `rgb` (cienie): rozmywa samą alfę, kolor nakłada na wynik.
pub fn tinted(data: &mut [u8], w: usize, h: usize, sigma: f32, rgb: [f32; 3]) {
    let px = data.as_chunks_mut::<4>().0;
    let mut alpha: Vec<u8> = px.iter().map(|p| p[3]).collect();
    gaussian(&mut alpha, w, h, 1, sigma);
    let c = rgb.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u32);
    for (p, a) in px.iter_mut().zip(alpha) {
        let k = u32::from(a);
        *p = [((c[0] * k + 127) / 255) as u8, ((c[1] * k + 127) / 255) as u8, ((c[2] * k + 127) / 255) as u8, a];
    }
}

/// Margines, który rozmycie σ dokłada wokół kształtu (px).
pub fn extent(sigma: f32) -> f32 {
    if sigma < 0.3 {
        0.0
    } else {
        (box_size(sigma) as f32 * 1.5).ceil() + 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_keeps_mass_and_spreads() {
        let (w, h) = (21, 21);
        let mut a = vec![0u8; w * h];
        for y in 8..13 {
            for x in 8..13 {
                a[y * w + x] = 255;
            }
        }
        let before: u32 = a.iter().map(|&v| u32::from(v)).sum();
        gaussian(&mut a, w, h, 1, 2.0);
        let after: u32 = a.iter().map(|&v| u32::from(v)).sum();
        assert!((before as i64 - after as i64).abs() < before as i64 / 50, "{before} {after}");
        assert!(a[10 * w + 5] > 0 && a[10 * w + 10] < 255);
        // symetria
        assert_eq!(a[10 * w + 6], a[10 * w + 14]);
    }

    /// Wynik liczony wprost z definicji (dzielenie, okno po okienku) – wersja szybka ma być co do bitu taka sama.
    fn plain(data: &mut [u8], w: usize, h: usize, ch: usize, sigma: f32) {
        let line = |v: Vec<u32>| {
            passes(sigma).iter().fold(v, |v, &(d, lead)| {
                (0..v.len())
                    .map(|i| {
                        let sum: u32 = (0..d).filter_map(|k| (i + k).checked_sub(lead).and_then(|j| v.get(j))).sum();
                        (sum + d as u32 / 2) / d as u32
                    })
                    .collect()
            })
        };
        for c in 0..ch {
            for y in 0..h {
                let v = line((0..w).map(|x| u32::from(data[(y * w + x) * ch + c])).collect());
                (0..w).for_each(|x| data[(y * w + x) * ch + c] = v[x] as u8);
            }
            for x in 0..w {
                let v = line((0..h).map(|y| u32::from(data[(y * w + x) * ch + c])).collect());
                (0..h).for_each(|y| data[(y * w + x) * ch + c] = v[y] as u8);
            }
        }
    }

    #[test]
    fn fast_equals_plain() {
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as u8
        };
        for (w, h, sigma) in [(37, 23, 0.6), (37, 23, 1.0), (40, 9, 2.4), (5, 60, 7.0), (64, 48, 20.0), (3, 3, 90.0)] {
            let mut a: Vec<u8> = (0..w * h).map(|_| if next() > 100 { 255 } else { next() }).collect();
            let mut b = a.clone();
            gaussian(&mut a, w, h, 1, sigma);
            plain(&mut b, w, h, 1, sigma);
            assert_eq!(a, b, "{w}x{h} σ {sigma}");
            // RGBA: ten sam wynik w każdym kanale
            let mut c: Vec<u8> = (0..w * h)
                .flat_map(|_| {
                    let v = next();
                    [v; 4]
                })
                .collect();
            let mut d = c.clone();
            gaussian(&mut c, w, h, 4, sigma);
            plain(&mut d, w, h, 4, sigma);
            assert_eq!(c, d, "RGBA {w}x{h} σ {sigma}");
        }
        for d in 1..256u32 {
            let m = Mean::new(d as usize);
            assert!((0..=255 * d).all(|s| u32::from(m.of(s)) == (s + d / 2) / d), "d = {d}");
        }
    }

    #[test]
    fn tiny_sigma_does_nothing() {
        let mut a = vec![0, 255, 0];
        gaussian(&mut a, 3, 1, 1, 0.1);
        assert_eq!(a, vec![0, 255, 0]);
        assert_eq!(extent(0.0), 0.0);
    }
}

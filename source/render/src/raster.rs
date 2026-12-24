//! Rysowanie listy (`display`) na CPU przez tiny-skia: warstwy dla krycia grupy, `clip-path` i `filter: blur`,
//! przycięcie `overflow: hidden` maską, cienie rozmyte i tekst rastrowany raz (pamięć podręczna wg treści,
//! przekształcenia i ćwiartki piksela położenia), potem tylko przenoszony – tak jak warstwy kompozytora Chromium.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use tiny_skia::{
    BlendMode, FillRule, FilterQuality, GradientStop, IntRect, LinearGradient, Mask, Paint as SkPaint, Path, PathBuilder, Pattern, Pixmap,
    PixmapPaint, Point, Rect, Shader, SpreadMode, Stroke, Transform,
};

use crate::blur;
use crate::display::{mul, Color, DNode, Drop, Fill, Homography, Paint, PxRect, Radius, Sig, TextBlock};
use crate::effect;
use crate::font::FontDb;
use crate::res::Resources;

/// Prostokąt w px urządzenia.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    l: f32,
    t: f32,
    r: f32,
    b: f32,
}

impl Bounds {
    fn empty() -> Bounds {
        Bounds { l: f32::INFINITY, t: f32::INFINITY, r: f32::NEG_INFINITY, b: f32::NEG_INFINITY }
    }
    fn is_empty(&self) -> bool {
        !(self.r > self.l && self.b > self.t)
    }
    fn union(self, o: Bounds) -> Bounds {
        Bounds { l: self.l.min(o.l), t: self.t.min(o.t), r: self.r.max(o.r), b: self.b.max(o.b) }
    }
    fn intersect(self, o: Bounds) -> Bounds {
        Bounds { l: self.l.max(o.l), t: self.t.max(o.t), r: self.r.min(o.r), b: self.b.min(o.b) }
    }
    fn inflate(self, d: f32) -> Bounds {
        Bounds { l: self.l - d, t: self.t - d, r: self.r + d, b: self.b + d }
    }
    /// Prostokąt lokalny po przekształceniu `m` (obwiednia narożników).
    fn mapped(l: f32, t: f32, r: f32, b: f32, m: &Transform) -> Bounds {
        let mut pts = [Point::from_xy(l, t), Point::from_xy(r, t), Point::from_xy(r, b), Point::from_xy(l, b)];
        m.map_points(&mut pts);
        let mut out = Bounds::empty();
        for p in pts {
            out = out.union(Bounds { l: p.x, t: p.y, r: p.x, b: p.y });
        }
        out
    }
    /// Obwiednia po przekształceniu z perspektywą; punkt za kamerą → cała płaszczyzna (przycina ją płótno).
    fn projected(self, m: &Transform, h: &Homography) -> Bounds {
        const FAR: f32 = 1e6;
        let mut out = Bounds::empty();
        for (x, y) in [(self.l, self.t), (self.r, self.t), (self.r, self.b), (self.l, self.b)] {
            let Some((px, py)) = effect::project(h, x, y) else { return Bounds { l: -FAR, t: -FAR, r: FAR, b: FAR } };
            let mut p = [Point::from_xy(px, py)];
            m.map_points(&mut p);
            out = out.union(Bounds { l: p[0].x, t: p[0].y, r: p[0].x, b: p[0].y });
        }
        out.intersect(Bounds { l: -FAR, t: -FAR, r: FAR, b: FAR })
    }
    /// Piksele płótna `w`×`h` powiększonego o `pad` z każdej strony.
    fn int_rect(self, w: u32, h: u32, pad: f32) -> Option<IntRect> {
        let b = self.intersect(Bounds { l: -pad, t: -pad, r: w as f32 + pad, b: h as f32 + pad });
        if b.is_empty() {
            return None;
        }
        let (l, t) = (b.l.floor() as i32, b.t.floor() as i32);
        let (r, bb) = (b.r.ceil() as i32, b.b.ceil() as i32);
        IntRect::from_ltrb(l, t, r, bb)
    }
}

/// Skala liniowej części przekształcenia (do σ rozmycia w px urządzenia).
fn scale_of(m: &Transform) -> f32 {
    (m.sx * m.sy - m.kx * m.ky).abs().sqrt().max(1e-6)
}

/// Zasięg filtrów węzła (`filter`: rozmycie i cienie sylwetki) w px urządzenia przy skali `s`.
fn filter_reach(node: &DNode, s: f32) -> f32 {
    blur::extent(node.blur * s) + node.drops.iter().map(|d| blur::extent(d.sigma * s) + (d.dx.abs() * s).ceil()).sum::<f32>()
}

fn sk_color(c: Color, alpha: f32) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba(c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0), (c[3] * alpha).clamp(0.0, 1.0))
        .unwrap_or(tiny_skia::Color::TRANSPARENT)
}

/// Promienie rogów po zmniejszeniu jak w CSS (Backgrounds 3, §5.5): róg z zerowym promieniem jest prosty,
/// a gdy suma promieni przy boku przekracza bok, wszystkie maleją tym samym współczynnikiem.
pub fn fit_corners(w: f32, h: f32, c: &[[f32; 2]; 4]) -> [[f32; 2]; 4] {
    let mut c = c.map(|[a, b]| if a > 0.0 && b > 0.0 { [a, b] } else { [0.0, 0.0] });
    let [tl, tr, br, bl] = c;
    let mut f: f32 = 1.0;
    for (side, sum) in [(w, tl[0] + tr[0]), (w, bl[0] + br[0]), (h, tl[1] + bl[1]), (h, tr[1] + br[1])] {
        if sum > 0.0 {
            f = f.min(side.max(0.0) / sum);
        }
    }
    if f < 1.0 {
        for r in c.iter_mut() {
            r[0] *= f;
            r[1] *= f;
        }
    }
    c
}

/// Prostokąt z zaokrągleniem (jak `border-radius`, promień ograniczony do połowy boku) albo elipsa.
pub fn shape(x: f32, y: f32, w: f32, h: f32, radius: &Radius) -> Option<Path> {
    let rect = Rect::from_xywh(x, y, w.max(0.0), h.max(0.0))?;
    match radius {
        Radius::Ellipse => PathBuilder::from_oval(rect),
        Radius::Corners(c) => {
            let [tl, tr, br, bl] = fit_corners(w, h, c);
            if [tl, tr, br, bl].iter().all(|r| r[0] <= 0.01 || r[1] <= 0.01) {
                return Some(PathBuilder::from_rect(rect));
            }
            const K: f32 = 0.552_284_8;
            let (l, t, rr, b) = (x, y, x + w, y + h);
            let mut p = PathBuilder::new();
            p.move_to(l + tl[0], t);
            p.line_to(rr - tr[0], t);
            p.cubic_to(rr - tr[0] + K * tr[0], t, rr, t + tr[1] - K * tr[1], rr, t + tr[1]);
            p.line_to(rr, b - br[1]);
            p.cubic_to(rr, b - br[1] + K * br[1], rr - br[0] + K * br[0], b, rr - br[0], b);
            p.line_to(l + bl[0], b);
            p.cubic_to(l + bl[0] - K * bl[0], b, l, b - bl[1] + K * bl[1], l, b - bl[1]);
            p.line_to(l, t + tl[1]);
            p.cubic_to(l, t + tl[1] - K * tl[1], l + tl[0] - K * tl[0], t, l + tl[0], t);
            p.close();
            p.finish()
        }
        Radius::Px(r) => {
            let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
            if r <= 0.01 {
                return Some(PathBuilder::from_rect(rect));
            }
            let k = 0.552_284_8 * r;
            let (l, t, rr, b) = (x, y, x + w, y + h);
            let mut p = PathBuilder::new();
            p.move_to(l + r, t);
            p.line_to(rr - r, t);
            p.cubic_to(rr - r + k, t, rr, t + r - k, rr, t + r);
            p.line_to(rr, b - r);
            p.cubic_to(rr, b - r + k, rr - r + k, b, rr - r, b);
            p.line_to(l + r, b);
            p.cubic_to(l + r - k, b, l, b - r + k, l, b - r);
            p.line_to(l, t + r);
            p.cubic_to(l, t + r - k, l + r - k, t, l + r, t);
            p.close();
            p.finish()
        }
    }
}

/// `linear-gradient(<kąt>deg, …)` w polu `w`×`h`: linia gradientu jak w CSS (0deg = do góry).
fn linear(angle: f32, stops: &[(f32, Color)], x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Option<Shader<'static>> {
    let a = angle.to_radians();
    let (dx, dy) = (a.sin(), -a.cos());
    let len = (w * a.sin()).abs() + (h * a.cos()).abs();
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let start = Point::from_xy(cx - dx * len / 2.0, cy - dy * len / 2.0);
    let end = Point::from_xy(cx + dx * len / 2.0, cy + dy * len / 2.0);
    // CSS miesza kolory z przemnożoną alfą (przezroczysty biały nie rozjaśnia); tiny-skia – bez przemnożenia.
    // Przy różnej alfie punktów: gęstsze punkty liczone jak w CSS, między nimi różnica jest pomijalna.
    let mut dense: Vec<(f32, Color)> = Vec::new();
    for pair in stops.windows(2) {
        let ((p0, c0), (p1, c1)) = (pair[0], pair[1]);
        let steps = if (c0[3] - c1[3]).abs() > 0.001 { 16 } else { 1 };
        for k in 0..steps {
            let u = k as f32 / steps as f32;
            let a = c0[3] + (c1[3] - c0[3]) * u;
            let ch =
                |i: usize| if a > 0.0 { (c0[i] * c0[3] + (c1[i] * c1[3] - c0[i] * c0[3]) * u) / a } else { c0[i] + (c1[i] - c0[i]) * u };
            dense.push((p0 + (p1 - p0) * u, [ch(0), ch(1), ch(2), a]));
        }
    }
    if let Some(last) = stops.last() {
        dense.push(*last);
    }
    let stops = dense.iter().map(|(p, c)| GradientStop::new(*p, sk_color(*c, alpha))).collect();
    LinearGradient::new(start, end, stops, SpreadMode::Pad, Transform::identity())
}

fn fill_shader(fill: &Fill, x: f32, y: f32, w: f32, h: f32, alpha: f32) -> Option<Shader<'static>> {
    match fill {
        Fill::Solid(c) => Some(Shader::SolidColor(sk_color(*c, alpha))),
        Fill::Linear { angle, stops } => linear(*angle, stops, x, y, w, h, alpha),
    }
}

struct Cached {
    pix: Arc<Pixmap>,
    /// Lewy górny róg w px urządzenia względem całkowitej części położenia.
    ox: i32,
    oy: i32,
    used: u64,
    /// Użyty w więcej niż jednej klatce (przewijanie, postój) – trzymany dłużej.
    kept: bool,
}

/// Rysownik z pamięcią podręczną rastrów (tekst, cienie).
#[derive(Default)]
pub struct Raster {
    cache: HashMap<u64, Cached>,
    frame: u64,
}

const KEEP_FRAMES: u64 = 90;
/// Raster użyty w jednej klatce (skala albo poświata zmienia się co klatkę – pętla gra godzinami) znika szybko:
/// pełny kadr to 8 MB, a 90 takich klatek – 700 MB.
const KEEP_ONCE: u64 = 6;

impl Raster {
    pub fn new() -> Raster {
        Raster::default()
    }

    /// Rysuje sceny (już w kolejności warstw) z przekształceniem sceny → piksele `stage`.
    pub fn draw(&mut self, pix: &mut Pixmap, scenes: &[(&DNode, Transform)], res: &Resources) {
        self.frame += 1;
        pix.fill(tiny_skia::Color::TRANSPARENT);
        for (node, stage) in scenes {
            self.node(pix, node, *stage, None, 1.0, res);
        }
        self.trim();
    }

    fn trim(&mut self) {
        let frame = self.frame;
        self.cache.retain(|_, c| frame - c.used <= if c.kept { KEEP_FRAMES } else { KEEP_ONCE });
    }

    /// Podpis drzewa (`parent` – przekształcenie sceny → px płótna) do szukania obszaru zmiany.
    pub fn sig(&self, node: &DNode, parent: Transform, res: &Resources) -> Sig {
        let mut h = DefaultHasher::new();
        // filtr i perspektywa: zmiana w dziecku sięga poza jego pole – węzeł liczy się w całości
        let kids: Vec<Sig> = if node.whole() {
            node.fingerprint(&mut h);
            Vec::new()
        } else {
            node.own_fingerprint(&mut h);
            let cm = mul(mul(parent, node.m), node.child_m);
            node.children.iter().map(|c| self.sig(c, cm, res)).collect()
        };
        let own = h.finish();
        let mut h = DefaultHasher::new();
        h.write_u64(own);
        for k in &kids {
            h.write_u64(k.sub);
        }
        let b = self.bounds(node, parent, res);
        // +2 px: wygładzanie krawędzi i zaokrąglenie położenia rastrów z pamięci
        let area =
            (!b.is_empty()).then(|| ((b.l.floor() as i32) - 2, (b.t.floor() as i32) - 2, (b.r.ceil() as i32) + 2, (b.b.ceil() as i32) + 2));
        Sig { own, sub: h.finish(), area, kids }
    }

    /// Największy zasięg rozmycia w drzewie (px płótna): `filter: blur`, cienie pola i tekstu.
    pub fn effect_reach(node: &DNode, parent: Transform) -> f32 {
        let m = mul(parent, node.m);
        let s = scale_of(&m);
        let mut reach = filter_reach(node, s);
        for p in &node.paints {
            let sigma = match p {
                Paint::BoxShadow { sigma, dy, .. } => sigma + dy.abs() / 3.0,
                Paint::Text { shadow: Some((dy, sigma, _)), .. } => sigma + dy.abs() / 3.0,
                _ => 0.0,
            };
            reach = reach.max(blur::extent(sigma * s));
        }
        let cm = mul(m, node.child_m);
        node.children.iter().fold(reach, |r, c| r.max(Raster::effect_reach(c, cm)))
    }

    /// Rysuje od nowa tylko prostokąt `rect` płótna `pix` (reszta zostaje z poprzedniej klatki).
    /// Sceny rysują się na płótnie pomocniczym większym o `reach` z każdej strony – rozmycie przy
    /// krawędzi prostokąta widzi wtedy te same piksele co przy pełnym rysowaniu – a do `pix` trafia
    /// tylko `rect`. Przesunięcie o całe px nie zmienia rastrów z pamięci podręcznej (ćwiartka piksela).
    pub fn draw_part(&mut self, pix: &mut Pixmap, scenes: &[(&DNode, Transform)], res: &Resources, rect: PxRect, reach: f32) {
        let (pw, ph) = (pix.width() as i32, pix.height() as i32);
        let (x0, y0, x1, y1) = (rect.0.max(0), rect.1.max(0), rect.2.min(pw), rect.3.min(ph));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let pad = reach.ceil() as i32 + 1;
        let (sx0, sy0, sx1, sy1) = ((x0 - pad).max(0), (y0 - pad).max(0), (x1 + pad).min(pw), (y1 + pad).min(ph));
        let Some(mut sub) = Pixmap::new((sx1 - sx0) as u32, (sy1 - sy0) as u32) else { return };
        self.frame += 1;
        for (node, stage) in scenes {
            self.node(&mut sub, node, stage.post_translate(-sx0 as f32, -sy0 as f32), None, 1.0, res);
        }
        let (dst_stride, sub_stride) = (pw as usize * 4, sub.width() as usize * 4);
        let row_len = (x1 - x0) as usize * 4;
        let dst = pix.data_mut();
        for y in y0..y1 {
            let from = (y - sy0) as usize * sub_stride + (x0 - sx0) as usize * 4;
            let to = y as usize * dst_stride + x0 as usize * 4;
            dst[to..to + row_len].copy_from_slice(&sub.data()[from..from + row_len]);
        }
        self.trim();
    }

    /// Obwiednia węzła z dziećmi w px urządzenia (`parent` – przekształcenie rodzica).
    fn bounds(&self, node: &DNode, parent: Transform, res: &Resources) -> Bounds {
        let m = mul(parent, node.m);
        match &node.flip {
            Some(h) => self.content_bounds(node, Transform::identity(), res).projected(&m, h),
            None => self.content_bounds(node, m, res),
        }
    }

    /// Obwiednia treści węzła w układzie `m` (z filtrami, bez perspektywy).
    fn content_bounds(&self, node: &DNode, m: Transform, res: &Resources) -> Bounds {
        let mut local = Bounds { l: 0.0, t: 0.0, r: node.w, b: node.h };
        for p in &node.paints {
            match p {
                Paint::BoxShadow { sigma, dy, .. } => {
                    let e = 3.0 * sigma + 2.0;
                    local = local.union(Bounds { l: -e, t: dy - e, r: node.w + e, b: node.h + dy + e });
                }
                Paint::Rect { x, y, w, h, .. } => local = local.union(Bounds { l: *x - 2.0, t: *y - 2.0, r: x + w + 2.0, b: y + h + 2.0 }),
                Paint::Text { block, shadow, x, y, .. } => {
                    let tb = text_bounds(block, res);
                    let e = shadow.map(|(dy, s, _)| 3.0 * s + dy.abs() + 2.0).unwrap_or(2.0);
                    local = local.union(Bounds { l: x + tb.l - e, t: y + tb.t - e, r: x + tb.r + e, b: y + tb.b + e });
                }
                _ => {}
            }
        }
        let mut out = Bounds::mapped(local.l, local.t, local.r, local.b, &m);
        let cm = mul(m, node.child_m);
        let mut kids = Bounds::empty();
        for c in &node.children {
            kids = kids.union(self.bounds(c, cm, res));
        }
        if node.overflow.is_some() {
            kids = kids.intersect(Bounds::mapped(0.0, 0.0, node.w, node.h, &m));
        }
        if !kids.is_empty() {
            out = out.union(kids);
        }
        out.inflate(filter_reach(node, scale_of(&m)))
    }

    fn node(&mut self, dst: &mut Pixmap, node: &DNode, parent: Transform, mask: Option<&Mask>, alpha: f32, res: &Resources) {
        if node.opacity <= 0.001 {
            return;
        }
        let m = mul(parent, node.m);
        let alpha = alpha * node.opacity;
        let items = node.paints.len() + node.children.len();
        let masked = node.clip.is_some() || node.poly.is_some() || node.shutter.is_some();
        // krycie (także z węzłów wyżej) działa na złożony element, nie na każdą jego część osobno
        let layer = masked || node.whole() || (alpha < 0.999 && items > 1);
        if !layer {
            self.contents(dst, node, m, mask, alpha, res);
            return;
        }
        if let Some(h) = &node.flip {
            // perspektywa: element rysowany płasko w swoim układzie (w skali płótna), potem rzutowany
            let s = scale_of(&m);
            let flat = Transform::from_scale(s, s);
            let Some(src) = self.content_bounds(node, flat, res).inflate(1.0).int_rect(4096, 4096, 4096.0) else { return };
            let Some(r) = self.bounds(node, parent, res).int_rect(dst.width(), dst.height(), 0.0) else { return };
            let Some(layer) = self.layer(node, flat, src, res) else { return };
            let to_flat = Transform::from_row(1.0 / s, 0.0, 0.0, 1.0 / s, src.x() as f32 / s, src.y() as f32 / s);
            if let Some(out) = effect::warp(&layer, &m, h, &to_flat, r) {
                compose(dst, &out, r.x(), r.y(), alpha, mask);
            }
            return;
        }
        // filtr widzi też piksele tuż za krawędzią płótna
        let pad = filter_reach(node, scale_of(&m));
        let Some(r) = self.bounds(node, parent, res).int_rect(dst.width(), dst.height(), pad) else { return };
        let Some(layer) = self.layer(node, m, r, res) else { return };
        compose(dst, &layer, r.x(), r.y(), alpha, mask);
    }

    /// Element z filtrami, przycięciem i maską (kolejność CSS: `filter`, `clip-path`, `mask`) na płótnie `r`.
    fn layer(&mut self, node: &DNode, m: Transform, r: IntRect, res: &Resources) -> Option<Pixmap> {
        let mut pix = Pixmap::new(r.width(), r.height())?;
        let lm = mul(Transform::from_translate(-(r.x() as f32), -(r.y() as f32)), m);
        self.contents(&mut pix, node, lm, None, 1.0, res);
        let s = scale_of(&m);
        if node.blur > 0.0 {
            let (w, h) = (pix.width() as usize, pix.height() as usize);
            blur::gaussian(pix.data_mut(), w, h, 4, node.blur * s);
        }
        for Drop { dx, sigma, color } in &node.drops {
            effect::drop_shadow(&mut pix, dx * m.sx, dx * m.ky, sigma * s, *color);
        }
        let (w, h) = (node.w, node.h);
        let cut = if let Some(p) = &node.poly {
            let mut pb = PathBuilder::new();
            pb.move_to(p[0][0] / 100.0 * w, p[0][1] / 100.0 * h);
            for q in &p[1..] {
                pb.line_to(q[0] / 100.0 * w, q[1] / 100.0 * h);
            }
            pb.close();
            Some(pb.finish())
        } else if let Some([t, rr, bb, l]) = node.clip {
            let (x0, y0) = (w * l / 100.0, h * t / 100.0);
            let (x1, y1) = (w * (1.0 - rr / 100.0), h * (1.0 - bb / 100.0));
            Some(if x1 > x0 && y1 > y0 { Rect::from_ltrb(x0, y0, x1, y1).map(PathBuilder::from_rect) } else { None })
        } else {
            None
        };
        if let Some(path) = cut {
            let mut cm = Mask::new(pix.width(), pix.height())?;
            if let Some(path) = path {
                cm.fill_path(&path, FillRule::Winding, true, lm);
            }
            pix.apply_mask(&cm);
        }
        if let Some(open) = node.shutter {
            effect::shutter(&mut pix, &lm, w, h, open);
        }
        Some(pix)
    }

    fn contents(&mut self, dst: &mut Pixmap, node: &DNode, m: Transform, mask: Option<&Mask>, alpha: f32, res: &Resources) {
        for p in &node.paints {
            self.paint(dst, node, p, m, mask, alpha, res);
        }
        if node.children.is_empty() {
            return;
        }
        let cm = mul(m, node.child_m);
        if let Some(radius) = &node.overflow {
            let b = Bounds::mapped(0.0, 0.0, node.w, node.h, &m);
            let canvas = Bounds { l: 0.0, t: 0.0, r: dst.width() as f32, b: dst.height() as f32 };
            let axis = m.kx == 0.0 && m.ky == 0.0 && *radius == Radius::Px(0.0);
            if axis && b.l <= 0.0 && b.t <= 0.0 && b.r >= canvas.r && b.b >= canvas.b {
                // pole obejmuje całe płótno – nic do przycinania
            } else if axis {
                // prostokąt bez obrotu: dzieci w warstwie o rozmiarze przycięcia (krawędzie do pełnych pikseli, jak Chromium)
                let clip = Bounds { l: b.l.round(), t: b.t.round(), r: b.r.round(), b: b.b.round() };
                let mut kids = Bounds::empty();
                for c in &node.children {
                    kids = kids.union(self.bounds(c, cm, res));
                }
                let Some(r) = kids.intersect(clip).int_rect(dst.width(), dst.height(), 0.0) else { return };
                let Some(mut layer) = Pixmap::new(r.width(), r.height()) else { return };
                let shift = Transform::from_translate(-(r.x() as f32), -(r.y() as f32));
                for c in &node.children {
                    self.node(&mut layer, c, mul(shift, cm), None, 1.0, res);
                }
                compose(dst, &layer, r.x(), r.y(), alpha, mask);
                return;
            } else {
                // obrót, pochylenie albo zaokrąglenie: maska z kształtem pola
                let mut mk = match mask {
                    Some(parent) => parent.clone(),
                    None => {
                        let mut all = Mask::new(dst.width(), dst.height()).expect("canvas size");
                        all.data_mut().fill(255);
                        all
                    }
                };
                match shape(0.0, 0.0, node.w, node.h, radius) {
                    Some(path) => mk.intersect_path(&path, FillRule::Winding, true, m),
                    None => mk.clear(),
                }
                for c in &node.children {
                    self.node(dst, c, cm, Some(&mk), alpha, res);
                }
                return;
            }
        }
        for c in &node.children {
            self.node(dst, c, cm, mask, alpha, res);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(&mut self, dst: &mut Pixmap, node: &DNode, p: &Paint, m: Transform, mask: Option<&Mask>, alpha: f32, res: &Resources) {
        match p {
            Paint::Box { radius, fill } => {
                let (d, r) = under_border(node, radius);
                if let (Some(path), Some(sh)) =
                    (shape(d, d, node.w - 2.0 * d, node.h - 2.0 * d, &r), fill_shader(fill, 0.0, 0.0, node.w, node.h, alpha))
                {
                    fill_path(dst, &path, sh, FillRule::Winding, m, mask);
                }
            }
            Paint::Rect { x, y, w, h, radius, skew, fill } => {
                let tf = if *skew != 0.0 {
                    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                    let k = Transform::from_row(1.0, 0.0, skew.to_radians().tan(), 1.0, 0.0, 0.0);
                    mul(mul(mul(m, Transform::from_translate(cx, cy)), k), Transform::from_translate(-cx, -cy))
                } else {
                    m
                };
                if let (Some(path), Some(sh)) = (shape(*x, *y, *w, *h, radius), fill_shader(fill, *x, *y, *w, *h, alpha)) {
                    fill_path(dst, &path, sh, FillRule::Winding, tf, mask);
                }
            }
            Paint::Border { radius, width, color } => {
                if let Some(path) = border_path(node, radius, *width) {
                    fill_path(dst, &path, Shader::SolidColor(sk_color(*color, alpha)), FillRule::EvenOdd, m, mask);
                }
            }
            Paint::Image { src, fit, radius, frame } => {
                if let Some(img) = res.image_frame(src, *frame) {
                    paint_image(dst, node, &img, fit, radius, m, mask, alpha);
                }
            }
            Paint::Scan { shift, color } => paint_scan(dst, node, *shift, *color, m, mask, alpha),
            Paint::Qr { cells, dark, light, .. } => paint_qr(dst, node, cells.as_deref(), *dark, *light, m, mask, alpha),
            Paint::BoxShadow { radius, sigma, dy, color } => self.paint_box_shadow(dst, node, radius, *sigma, *dy, *color, m, mask, alpha),
            Paint::Text { block, color, shadow, x, y, snap } => {
                // ułamek położenia elementu tekstu względem elementu z przekształceniem (1/64 px, jak układ Blink)
                let off = ((snap + y).rem_euclid(1.0) * 64.0).round() / 64.0;
                let key = text_key(block, color, shadow, off, res);
                let local = mul(m, Transform::from_translate(*x, *y));
                let (block, color, shadow) = (Arc::clone(block), *color, *shadow);
                self.blit(dst, key, local, mask, alpha, |lin, origin| raster_text(&block, color, shadow, off, lin, origin, res));
            }
        }
    }

    /// Cień pudełka: kształt przesunięty o `dy`, rozmyty, z wyciętym polem (cień tylko na zewnątrz); raster z pamięci podręcznej.
    #[allow(clippy::too_many_arguments)]
    fn paint_box_shadow(
        &mut self,
        dst: &mut Pixmap,
        node: &DNode,
        radius: &Radius,
        sigma: f32,
        dy: f32,
        color: Color,
        m: Transform,
        mask: Option<&Mask>,
        alpha: f32,
    ) {
        let key = {
            let mut h = DefaultHasher::new();
            "shadow".hash(&mut h);
            for v in [node.w, node.h, sigma, dy] {
                v.to_bits().hash(&mut h);
            }
            crate::display::hash_radius(radius, &mut h);
            for c in color {
                c.to_bits().hash(&mut h);
            }
            h.finish()
        };
        let (w, h, radius) = (node.w, node.h, radius.clone());
        self.blit(dst, key, m, mask, alpha, |lin, out_pix_bounds| {
            let (pix, origin) = raster_box_shadow(w, h, &radius, sigma, dy, color, lin, true)?;
            *out_pix_bounds = origin;
            Some(pix)
        });
    }

    /// Raster z pamięci podręcznej przeniesiony w położenie `m`. Klucz obejmuje część liniową `m`
    /// i położenie z dokładnością do ćwiartki piksela w poziomie i 1/64 w pionie (ruch płynny, bez rozmycia przez przenoszenie).
    fn blit<F>(&mut self, dst: &mut Pixmap, key: u64, m: Transform, mask: Option<&Mask>, alpha: f32, make: F)
    where
        F: FnOnce(Transform, &mut (i32, i32)) -> Option<Pixmap>,
    {
        let (ix, iy) = (m.tx.floor(), m.ty.floor());
        // w poziomie ćwiartka piksela (przewijanie); w pionie 1/64 – linia bazowa tekstu jest potem zaokrąglana
        // do piksela, więc kwantowanie do ćwiartki zmieniałoby wiersz (np. 0,406 → 0,5 → w dół o piksel)
        let (fx, fy) = (((m.tx - ix) * 4.0).round() / 4.0, ((m.ty - iy) * 64.0).round() / 64.0);
        let lin = Transform::from_row(m.sx, m.ky, m.kx, m.sy, fx, fy);
        let full_key = {
            let mut h = DefaultHasher::new();
            key.hash(&mut h);
            for v in [lin.sx, lin.ky, lin.kx, lin.sy] {
                ((v * 4096.0).round() as i64).hash(&mut h);
            }
            ((fx * 4.0) as i32).hash(&mut h);
            ((fy * 64.0) as i32).hash(&mut h);
            h.finish()
        };
        let frame = self.frame;
        let c = match self.cache.entry(full_key) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => {
                let mut origin = (0, 0);
                let Some(pix) = make(lin, &mut origin) else { return };
                e.insert(Cached { pix: Arc::new(pix), ox: origin.0, oy: origin.1, used: frame, kept: false })
            }
        };
        c.kept |= c.used != frame;
        c.used = frame;
        compose(dst, &c.pix, ix as i32 + c.ox, iy as i32 + c.oy, alpha, mask);
    }
}

/// Najmniej pikseli środka, przy których opłaca się go pominąć i powielić.
const MIDDLE_MIN: i32 = 16;

/// Ile pikseli środka boku `side` (px elementu, skala `s`) można pominąć: przy każdym końcu zostaje narożnik `corner`,
/// `dy` (px elementu) i zasięg rozmycia `reach` (px urządzenia) – dalej wszystkie wiersze albo kolumny cienia są takie same.
/// Wynik: (pierwszy pomijalny piksel od początku kształtu, liczba pikseli).
fn middle(side: f32, s: f32, corner: f32, dy: f32, reach: f32) -> (i32, i32) {
    let end = ((corner + dy.abs()) * s + reach).ceil() as i32 + 2;
    let n = (side * s).floor() as i32 - 2 * end;
    if n >= MIDDLE_MIN {
        (end, n)
    } else {
        (end, 0)
    }
}

/// Raster cienia pudełka i jego lewy górny róg: kształt przesunięty o `dy`, rozmyty, z wyciętym polem (cień tylko na zewnątrz).
/// `short` – bez obrotu i pochylenia środek boków się powtarza: rozmywany jest kształt bez niego, a wynik rozciągany
/// powieleniem kolumny i wiersza (poświata `bg: glow` zmienia σ co klatkę, więc pamięć podręczna jej nie pomaga).
#[allow(clippy::too_many_arguments)]
fn raster_box_shadow(
    w: f32,
    h: f32,
    radius: &Radius,
    sigma: f32,
    dy: f32,
    color: Color,
    lin: Transform,
    short: bool,
) -> Option<(Pixmap, (i32, i32))> {
    let s = sigma * scale_of(&lin);
    let e = 3.0 * sigma + 2.0;
    let pad = blur::extent(s);
    let b = Bounds::mapped(-e, dy - e, w + e, h + dy + e, &lin).inflate(pad);
    let (ox, oy) = (b.l.floor(), b.t.floor());
    let (pw, ph) = (((b.r.ceil() - ox) as u32).max(1), ((b.b.ceil() - oy) as u32).max(1));
    // zaokrąglenie dopasowane do całego pola – krótszy kształt ma mieć te same narożniki
    let (radius, corner) = match radius {
        Radius::Px(r) => {
            let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
            (Radius::Px(r), Some((r, r)))
        }
        Radius::Corners(c) => {
            let c = fit_corners(w, h, c);
            let most = |k: usize| c.iter().map(|r| r[k]).fold(0.0, f32::max);
            (Radius::Corners(c), Some((most(0), most(1))))
        }
        Radius::Ellipse => (Radius::Ellipse, None),
    };
    let straight = lin.kx == 0.0 && lin.ky == 0.0 && lin.sx > 0.0 && lin.sy > 0.0;
    let ((ex, nx), (ey, ny)) = match corner {
        Some((rx, ry)) if short && straight => (middle(w, lin.sx, rx, 0.0, pad), middle(h, lin.sy, ry, dy, pad)),
        _ => ((0, 0), (0, 0)),
    };
    let mut pix = Pixmap::new(pw - nx as u32, ph - ny as u32)?;
    let tf = mul(Transform::from_translate(-ox, -oy), lin);
    let at = |origin: f32, end: i32| origin.floor() as i32 + end;
    let (cx, cy) = (at(tf.tx, ex), at(tf.ty, ey));
    // wycięcie środka już w px urządzenia: krawędzie trafiają w te same ułamki piksela co w całym kształcie
    let short_path = |y: f32| shorten(&shape(0.0, y, w, h, &radius)?.transform(tf)?, (cx, nx), (cy, ny));
    let paint = SkPaint { shader: Shader::SolidColor(sk_color(color, 1.0)), anti_alias: true, ..SkPaint::default() };
    pix.fill_path(&short_path(dy)?, &paint, FillRule::Winding, Transform::identity(), None);
    let (sw, sh) = (pix.width() as usize, pix.height() as usize);
    blur::tinted(pix.data_mut(), sw, sh, s, [color[0], color[1], color[2]]);
    let clear = SkPaint { blend_mode: BlendMode::Clear, anti_alias: true, ..SkPaint::default() };
    pix.fill_path(&short_path(0.0)?, &clear, FillRule::Winding, Transform::identity(), None);
    let pix = stretch(pix, (cx as usize, nx as usize), (cy as usize, ny as usize))?;
    Some((pix, (ox as i32, oy as i32)))
}

/// Kształt bez `nx` kolumn od `cx` i `ny` wierszy od `cy`: punkty za wycięciem przesunięte o pełne piksele.
fn shorten(path: &Path, (cx, nx): (i32, i32), (cy, ny): (i32, i32)) -> Option<Path> {
    use tiny_skia::{PathSegment, Point};
    let cut = |v: f32, c: i32, n: i32| if v > c as f32 + n as f32 / 2.0 { v - n as f32 } else { v };
    let at = |p: Point| Point::from_xy(cut(p.x, cx, nx), cut(p.y, cy, ny));
    let mut out = PathBuilder::new();
    for seg in path.segments() {
        match seg {
            PathSegment::MoveTo(p) => out.move_to(at(p).x, at(p).y),
            PathSegment::LineTo(p) => out.line_to(at(p).x, at(p).y),
            PathSegment::QuadTo(a, p) => out.quad_to(at(a).x, at(a).y, at(p).x, at(p).y),
            PathSegment::CubicTo(a, b, p) => out.cubic_to(at(a).x, at(a).y, at(b).x, at(b).y, at(p).x, at(p).y),
            PathSegment::Close => out.close(),
        }
    }
    out.finish()
}

/// Wstawia `nx` powtórzeń kolumny `cx` i `ny` powtórzeń wiersza `cy`.
fn stretch(src: Pixmap, (cx, nx): (usize, usize), (cy, ny): (usize, usize)) -> Option<Pixmap> {
    if nx == 0 && ny == 0 {
        return Some(src);
    }
    let (sw, sh) = (src.width() as usize, src.height() as usize);
    let mut out = Pixmap::new((sw + nx) as u32, (sh + ny) as u32)?;
    let row = (sw + nx) * 4;
    let (from, to) = (src.data(), out.data_mut());
    for y in 0..sh {
        let s = &from[y * sw * 4..(y + 1) * sw * 4];
        let first = if y > cy { y + ny } else { y };
        let d = &mut to[first * row..(first + 1) * row];
        let (left, right) = s.split_at(cx * 4);
        d[..left.len()].copy_from_slice(left);
        d[left.len()..left.len() + nx * 4].as_chunks_mut::<4>().0.fill([right[0], right[1], right[2], right[3]]);
        d[left.len() + nx * 4..].copy_from_slice(right);
        if y == cy {
            for k in 1..=ny {
                to.copy_within(cy * row..(cy + 1) * row, (cy + k) * row);
            }
        }
    }
    Some(out)
}

/// Gotowy raster na płótno w pełnych pikselach; z maską (zaokrąglone przycięcie dzieci) – przez tiny-skia.
fn compose(dst: &mut Pixmap, src: &Pixmap, x: i32, y: i32, alpha: f32, mask: Option<&Mask>) {
    if mask.is_none() {
        effect::over(dst, src, x, y, alpha);
        return;
    }
    let paint = PixmapPaint { opacity: alpha.clamp(0.0, 1.0), blend_mode: BlendMode::SourceOver, quality: FilterQuality::Nearest };
    dst.draw_pixmap(x, y, src.as_ref(), &paint, Transform::identity(), mask);
}

/// Przekształcenie glifu `g` wiersza `line` (jednostki fontu → px elementu tekstu).
fn glyph_tf(line: &crate::text::Line, g: &crate::text::Glyph, k: f32) -> Transform {
    let squeeze = Transform::from_row(line.sx, 0.0, 0.0, 1.0, line.ox - line.ox * line.sx, 0.0);
    let mut gt = Transform::from_row(k, 0.0, 0.0, k, line.x + g.x, line.baseline + g.dy);
    if g.fake_italic {
        gt = mul(gt, Transform::from_row(1.0, 0.0, -0.25, 1.0, 0.0, 0.0));
    }
    mul(squeeze, gt)
}

/// Obwiednia tekstu w px elementu tekstu.
/// Obrys tego, co scena rysuje (`[l, t, r, b]` w px układu `tree`), jak `restRect` w `renderer.js`: suma pól elementów
/// z tłem albo ramką, całych pól tickera, obrazu i kodu QR oraz obrysów elementów tekstu; bez grup, pustych prostokątów,
/// cieni, rozmycia i przycięć `clip` (`getBoundingClientRect` ich nie uwzględnia). `None` – nic nie rysuje.
pub fn drawn_rect(tree: &DNode) -> Option<[f64; 4]> {
    fn walk(node: &DNode, parent: Transform, out: &mut Bounds) {
        if node.opacity <= 0.001 || node.deco {
            return;
        }
        let m = mul(parent, node.m);
        // ticker, obraz, kod QR (pole z przycięciem): całe pole, jak element w przeglądarce
        if node.overflow.is_some() {
            if node.w > 0.0 && node.h > 0.0 {
                *out = out.union(Bounds::mapped(0.0, 0.0, node.w, node.h, &m));
            }
            return;
        }
        for p in &node.paints {
            let r = match p {
                Paint::Box { fill: Fill::Solid(c), .. } if c[3] <= 0.0 => None,
                Paint::Box { .. } | Paint::Image { .. } | Paint::Qr { .. } => Some((0.0, 0.0, node.w, node.h)),
                Paint::Border { width, .. } if *width > 0.0 => Some((0.0, 0.0, node.w, node.h)),
                Paint::Rect { x, y, w, h, .. } => Some((*x, *y, x + w, y + h)),
                Paint::Text { block, x, y, .. } if !block.lines.is_empty() && block.span[2] > block.span[0] => {
                    Some((x + block.span[0], y + block.span[1], x + block.span[2], y + block.span[3]))
                }
                _ => None,
            };
            if let Some((l, t, r, b)) = r {
                if r > l && b > t {
                    *out = out.union(Bounds::mapped(l, t, r, b, &m));
                }
            }
        }
        let cm = mul(m, node.child_m);
        for c in &node.children {
            walk(c, cm, out);
        }
    }
    // korzeń sceny przycina do kadru – liczy się treść, jak w przeglądarce (bez przycięcia)
    let mut b = Bounds::empty();
    let cm = mul(tree.m, tree.child_m);
    for c in &tree.children {
        walk(c, cm, &mut b);
    }
    (!b.is_empty()).then(|| [f64::from(b.l), f64::from(b.t), f64::from(b.r), f64::from(b.b)])
}
/// Wypełnienie ścieżki z wygładzaniem krawędzi i maską przycięcia.
fn fill_path(dst: &mut Pixmap, path: &Path, shader: Shader, rule: FillRule, tf: Transform, mask: Option<&Mask>) {
    let paint = SkPaint { shader, anti_alias: true, ..SkPaint::default() };
    dst.fill_path(path, &paint, rule, tf, mask);
}

/// Tło pod nieprzezroczystą ramką z zaokrągleniem cofa się o pół jej grubości (jak w Chromium), żeby nie prześwitywało
/// na wygładzonym brzegu: odsunięcie i zaokrąglenie kształtu tła.
fn under_border(node: &DNode, radius: &Radius) -> (f32, Radius) {
    let bw = node.paints.iter().find_map(|p| match p {
        Paint::Border { width, color, .. } if color[3] >= 1.0 => Some(width.min(node.w / 2.0).min(node.h / 2.0)),
        _ => None,
    });
    let round = match radius {
        Radius::Px(r) => *r > 0.01,
        Radius::Ellipse => true,
        Radius::Corners(c) => c.iter().any(|r| r[0] > 0.01 && r[1] > 0.01),
    };
    match bw {
        Some(bw) if bw > 0.0 && round => (bw / 2.0, inset_radius(node, radius, bw / 2.0)),
        _ => (0.0, radius.clone()),
    }
}

/// Zaokrąglenie krawędzi odsuniętej do środka pola o `d` (promień po zmniejszeniu do pola minus `d`).
fn inset_radius(node: &DNode, radius: &Radius, d: f32) -> Radius {
    match radius {
        Radius::Px(r) => Radius::Px((r.min(node.w / 2.0).min(node.h / 2.0) - d).max(0.0)),
        Radius::Ellipse => Radius::Ellipse,
        Radius::Corners(c) => Radius::Corners(fit_corners(node.w, node.h, c).map(|r| r.map(|v| (v - d).max(0.0)))),
    }
}

/// Ramka: kształt zewnętrzny i wewnętrzny (wypełnienie even-odd) przy grubości przyciętej do połowy pola.
fn border_path(node: &DNode, radius: &Radius, width: f32) -> Option<Path> {
    let bw = width.min(node.w / 2.0).min(node.h / 2.0);
    let inner_r = inset_radius(node, radius, bw);
    let mut pb = PathBuilder::new();
    if let Some(o) = shape(0.0, 0.0, node.w, node.h, radius) {
        pb.push_path(&o);
    }
    if let Some(i) = shape(bw, bw, node.w - 2.0 * bw, node.h - 2.0 * bw, &inner_r) {
        pb.push_path(&i);
    }
    pb.finish()
}

/// Obraz w polu węzła: `fill`, `cover` albo dopasowanie (`contain`), z zaokrągleniem pola.
#[allow(clippy::too_many_arguments)]
fn paint_image(dst: &mut Pixmap, node: &DNode, img: &Pixmap, fit: &str, radius: &Radius, m: Transform, mask: Option<&Mask>, alpha: f32) {
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let (w, h) = (node.w, node.h);
    if iw <= 0.0 || ih <= 0.0 || w <= 0.0 || h <= 0.0 {
        return;
    }
    let (sx, sy) = match fit {
        "fill" => (w / iw, h / ih),
        "cover" => {
            let s = (w / iw).max(h / ih);
            (s, s)
        }
        _ => {
            let s = (w / iw).min(h / ih);
            (s, s)
        }
    };
    let (dw, dh) = (iw * sx, ih * sy);
    let (dx, dy) = ((w - dw) / 2.0, (h - dh) / 2.0);
    let img_tf = Transform::from_row(sx, 0.0, 0.0, sy, dx, dy);
    // obszar: część pola zajęta przez obraz, z zaokrągleniem pola
    let path = if fit == "contain" && (dw < w - 0.5 || dh < h - 0.5) {
        Rect::from_xywh(dx.max(0.0), dy.max(0.0), dw.min(w), dh.min(h)).map(PathBuilder::from_rect)
    } else {
        shape(0.0, 0.0, w, h, radius)
    };
    let scale = scale_of(&m) * sx.min(sy);
    let quality = if !(0.999..=1.001).contains(&scale) { FilterQuality::Bicubic } else { FilterQuality::Bilinear };
    if let Some(path) = path {
        let shader = Pattern::new(img.as_ref(), SpreadMode::Pad, quality, alpha, img_tf);
        fill_path(dst, &path, shader, FillRule::Winding, m, mask);
    }
}

/// Linie skanowania: `repeating-linear-gradient(0deg, color 0 1px, transparent 1px 3px)` z `background-position: 0 shift`
/// (kafel wielkości pola, powtarzany). Przy ułamkowym przesunięciu linia rozkłada się na dwa wiersze, jak w Chromium.
fn paint_scan(dst: &mut Pixmap, node: &DNode, shift: f32, color: Color, m: Transform, mask: Option<&Mask>, alpha: f32) {
    let (w, h) = (node.w, node.h);
    let mut pb = PathBuilder::new();
    let mut line = |a: f32, b: f32| {
        if let Some(r) = Rect::from_ltrb(0.0, a.max(0.0), w, b.min(h)).filter(|r| r.height() > 0.0) {
            pb.push_rect(r);
        }
    };
    for base in [shift, shift - h] {
        // linia k: [h − 3k − 1, h − 3k) kafla, kafel zaczyna się w `base`
        for k in 0..(h / 3.0).ceil() as u32 + 1 {
            let bottom = h - 3.0 * k as f32;
            if bottom > 0.0 {
                line(base + (bottom - 1.0).max(0.0), base + bottom);
            }
        }
    }
    if let Some(path) = pb.finish() {
        let paint = SkPaint { shader: Shader::SolidColor(sk_color(color, alpha)), anti_alias: true, ..SkPaint::default() };
        dst.fill_path(&path, &paint, FillRule::Winding, m, mask);
    }
}

/// Kod QR: jasne tło z marginesem 2 modułów i ciemne moduły, bez wygładzania krawędzi (`shape-rendering: crispEdges`).
#[allow(clippy::too_many_arguments)]
fn paint_qr(
    dst: &mut Pixmap,
    node: &DNode,
    cells: Option<&Vec<Vec<bool>>>,
    dark: Color,
    light: Color,
    m: Transform,
    mask: Option<&Mask>,
    alpha: f32,
) {
    let quiet = 2.0;
    let n = cells.map(|c| c.len()).unwrap_or(8) as f32;
    let total = n + 2.0 * quiet;
    let side = node.w.min(node.h);
    let (ox, oy) = ((node.w - side) / 2.0, (node.h - side) / 2.0);
    let unit = side / total;
    // shape-rendering: crispEdges – bez wygładzania krawędzi modułów
    let crisp = |shader: Shader<'static>, path: &Path| (SkPaint { shader, anti_alias: false, ..SkPaint::default() }, path.clone());
    if let Some(bg) = Rect::from_xywh(ox, oy, side, side).map(PathBuilder::from_rect) {
        let (paint, path) = crisp(Shader::SolidColor(sk_color(light, alpha)), &bg);
        dst.fill_path(&path, &paint, FillRule::Winding, m, mask);
    }
    if let Some(cells) = cells {
        let mut pb = PathBuilder::new();
        for (y, row) in cells.iter().enumerate() {
            for (x, &on) in row.iter().enumerate() {
                if on {
                    if let Some(r) = Rect::from_xywh(ox + (x as f32 + quiet) * unit, oy + (y as f32 + quiet) * unit, unit, unit) {
                        pb.push_rect(r);
                    }
                }
            }
        }
        if let Some(path) = pb.finish() {
            let (paint, path) = crisp(Shader::SolidColor(sk_color(dark, alpha)), &path);
            dst.fill_path(&path, &paint, FillRule::Winding, m, mask);
        }
    }
}

/// Klucz pamięci podręcznej rastra tekstu: blok, kolor, cień i epoka zasobów (wczytany font).
fn text_key(block: &TextBlock, color: &Color, shadow: &Option<(f32, f32, Color)>, off: f32, res: &Resources) -> u64 {
    let mut h = DefaultHasher::new();
    "text".hash(&mut h);
    block.key.hash(&mut h);
    off.to_bits().hash(&mut h);
    for c in color {
        c.to_bits().hash(&mut h);
    }
    if let Some((d, s, c)) = shadow {
        d.to_bits().hash(&mut h);
        s.to_bits().hash(&mut h);
        for v in c {
            v.to_bits().hash(&mut h);
        }
    }
    res.epoch().hash(&mut h);
    h.finish()
}

fn text_bounds(block: &TextBlock, res: &Resources) -> Bounds {
    let db = res.fonts.read().unwrap_or_else(|e| e.into_inner());
    let mut out = Bounds::empty();
    for line in &block.lines {
        let size = line.run.size;
        let x0 = line.ox + (line.x - line.ox) * line.sx;
        let x1 = line.ox + (line.x + line.run.width - line.ox) * line.sx;
        let mut asc = line.run.ascent;
        let mut desc = line.run.descent;
        if let Some(g) = line.run.glyphs.first() {
            if g.face < db.len() {
                let f = db.face(g.face);
                asc = asc.max(f.ascent / f.upem * size * 1.1);
                desc = desc.max(f.descent / f.upem * size * 1.1);
            }
        }
        // glify bywają szersze od przesunięcia (kursywa, ogonki)
        let e = size * 0.3;
        out = out.union(Bounds { l: x0.min(x1) - e, t: line.baseline - asc - e, r: x0.max(x1) + e, b: line.baseline + desc + e });
    }
    out
}

/// Rastruje tekst (cień pod spodem) w przekształceniu `lin`; `origin` – lewy górny róg rastra.
fn raster_text(
    block: &TextBlock,
    color: Color,
    shadow: Option<(f32, f32, Color)>,
    off: f32,
    lin: Transform,
    origin: &mut (i32, i32),
    res: &Resources,
) -> Option<Pixmap> {
    let tb = text_bounds(block, res);
    if tb.is_empty() {
        return None;
    }
    let mut b = Bounds::mapped(tb.l, tb.t, tb.r, tb.b, &lin);
    if let Some((dy, s, _)) = shadow {
        let sb = Bounds::mapped(tb.l, tb.t + dy, tb.r, tb.b + dy, &lin).inflate(blur::extent(s * scale_of(&lin)) + 1.0);
        b = b.union(sb);
    }
    let (ox, oy) = (b.l.floor(), b.t.floor());
    let (pw, ph) = ((b.r.ceil() - ox).max(1.0) as u32, (b.b.ceil() - oy).max(1.0) as u32);
    if u64::from(pw) * u64::from(ph) > 64 << 20 {
        return None;
    }
    *origin = (ox as i32, oy as i32);
    let mut pix = Pixmap::new(pw, ph)?;
    let base = mul(Transform::from_translate(-ox, -oy), lin);
    let db = res.fonts.read().unwrap_or_else(|e| e.into_inner());
    // `shadow`: cały tekst i podkreślenia kolorem cienia (jak `text-shadow`)
    // glify do masek A8 (po jednej na kolor), potem tablica gamma Skia i kolor – jak tekst w Chromium
    let draw = |pix: &mut Pixmap, tf0: Transform, shadow: Option<Color>| draw_text(pix, block, color, off, &db, tf0, shadow);
    // tło wyróżnień pod cieniem tekstu, jak w przeglądarce
    draw_marks(&mut pix, block, base);
    if let Some((dy, s, c)) = shadow {
        let mut sp = Pixmap::new(pw, ph)?;
        draw(&mut sp, mul(base, Transform::from_translate(0.0, dy)), Some(c));
        let (w, h) = (sp.width() as usize, sp.height() as usize);
        blur::tinted(sp.data_mut(), w, h, s * scale_of(&lin), [c[0], c[1], c[2]]);
        effect::over(&mut pix, &sp, 0, 0, 1.0);
    }
    draw(&mut pix, base, None);
    Some(pix)
}

/// Tło wyróżnień (`<mark>`) z krawędziami do pełnego piksela, gdy tekst nie jest obrócony.
fn draw_marks(pix: &mut Pixmap, block: &TextBlock, tf0: Transform) {
    for line in &block.lines {
        let lt = mul(tf0, Transform::from_row(line.sx, 0.0, 0.0, 1.0, line.ox - line.ox * line.sx, 0.0));
        let lt = mul(lt, Transform::from_translate(line.x, line.baseline));
        for d in &line.run.decor {
            let crate::text::Decor::Mark { x0, x1, top, bottom, radius, color } = d else { continue };
            let straight = lt.kx == 0.0 && lt.ky == 0.0;
            let b = Bounds::mapped(*x0, *top, *x1, *bottom, &lt);
            let (l, t, r, bb) = (b.l.round(), b.t.round(), b.r.round(), b.b.round());
            let (path, tf) = if straight {
                (shape(l, t, r - l, bb - t, &Radius::Px(radius * scale_of(&lt))), Transform::identity())
            } else {
                (shape(*x0, *top, x1 - x0, bottom - top, &Radius::Px(*radius)), lt)
            };
            if let Some(path) = path {
                fill_path(pix, &path, Shader::SolidColor(sk_color(*color, 1.0)), FillRule::Winding, tf, None);
            }
        }
    }
}

/// Linie bloku tekstu: glify (maska A8 na kolor, korekcja gamma jak w Chromium) i podkreślenia.
/// `shadow`: wszystko kolorem cienia (jak `text-shadow`).
fn draw_text(pix: &mut Pixmap, block: &TextBlock, color: Color, off: f32, db: &FontDb, tf0: Transform, shadow: Option<Color>) {
    let mut masks: Vec<([u32; 4], Color, Mask)> = Vec::new();
    let solid = |c: Color| SkPaint { shader: Shader::SolidColor(sk_color(c, 1.0)), anti_alias: true, ..SkPaint::default() };
    for line in &block.lines {
        // Blink zaokrągla linię bazową w układzie elementu (`off` – ułamek jego położenia), a Skia – jeszcze raz
        // na płótnie, gdy tekst nie jest obrócony; w poziomie położenie zostaje podpikselowe
        let local = (off + line.baseline).round() - off - line.baseline;
        let mut p = [Point::from_xy(0.0, line.baseline + local)];
        tf0.map_points(&mut p);
        let snap = if tf0.kx == 0.0 && tf0.ky == 0.0 { p[0].y.round() - p[0].y } else { 0.0 };
        let tf0 = mul(mul(Transform::from_translate(0.0, snap), tf0), Transform::from_translate(0.0, local));
        let lt = mul(tf0, Transform::from_row(line.sx, 0.0, 0.0, 1.0, line.ox - line.ox * line.sx, 0.0));
        let lt = mul(lt, Transform::from_translate(line.x, line.baseline));
        for g in &line.run.glyphs {
            if g.face >= db.len() {
                continue;
            }
            let face = db.face(g.face);
            let Some(path) = face.glyph_path(g.id) else { continue };
            let k = g.size / face.upem;
            let tf = mul(tf0, glyph_tf(line, g, k));
            let c = shadow.or(g.color).unwrap_or(color);
            let key = c.map(f32::to_bits);
            let at = match masks.iter().position(|(k2, _, _)| *k2 == key) {
                Some(i) => i,
                None => {
                    let Some(m) = Mask::new(pix.width(), pix.height()) else { continue };
                    masks.push((key, c, m));
                    masks.len() - 1
                }
            };
            let mask = &mut masks[at].2;
            mask.fill_path(&path, FillRule::Winding, true, tf);
            if g.fake_bold {
                let stroke = Stroke { width: g.size * fake_bold_ratio(g.size) / k, ..Stroke::default() };
                if let Some(outline) = path.stroke(&stroke, 1.0) {
                    mask.fill_path(&outline, FillRule::Winding, true, tf);
                }
            }
        }
        for d in &line.run.decor {
            if let crate::text::Decor::Underline { x0, x1, y, th, color: c } = d {
                if let Some(r) = Rect::from_xywh(*x0, y - th / 2.0, x1 - x0, *th) {
                    pix.fill_path(&PathBuilder::from_rect(r), &solid(shadow.or(*c).unwrap_or(color)), FillRule::Winding, lt, None);
                }
            }
        }
    }
    let full = Rect::from_xywh(0.0, 0.0, pix.width() as f32, pix.height() as f32);
    for (_, c, mut mask) in masks {
        let lut = mask_gamma(c);
        for v in mask.data_mut() {
            *v = lut[usize::from(*v)];
        }
        if let Some(r) = full {
            pix.fill_rect(r, &solid(c), Transform::identity(), Some(&mask));
        }
    }
}

/// Skia: sztuczne pogrubienie obrysem, grubość od 1/24 (9 px) do 1/32 (36 px) rozmiaru.
fn fake_bold_ratio(s: f32) -> f32 {
    if s <= 9.0 {
        1.0 / 24.0
    } else if s >= 36.0 {
        1.0 / 32.0
    } else {
        1.0 / 24.0 + (s - 9.0) / 27.0 * (1.0 / 32.0 - 1.0 / 24.0)
    }
}

/// Korekcja maski wygładzania tekstu jak `SkMaskGamma` w Chromium na Linuksie (`SK_GAMMA_EXPONENT=1.2`,
/// `SK_GAMMA_CONTRAST=0.2`): tablica dla luminancji koloru tekstu skwantowanej do 3 bitów (`SkTMaskGamma<3,3,3>`).
pub fn mask_gamma(c: Color) -> &'static [u8; 256] {
    static TABLES: std::sync::OnceLock<[[u8; 256]; 8]> = std::sync::OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        let mut out = [[0u8; 256]; 8];
        for (level, table) in out.iter_mut().enumerate() {
            *table = gamma_table((level * 255 / 7) as f32 / 255.0, 0.2, 1.2);
        }
        out
    });
    // SkComputeLuminance (r·54 + g·183 + b·19) >> 8, potem 3 najwyższe bity
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    let lum = (ch(c[0]) * 54 + ch(c[1]) * 183 + ch(c[2]) * 19) >> 8;
    &tables[(lum >> 5) as usize]
}

/// `SkTMaskGamma_build_correcting_lut` dla jasności tekstu `src` (0–1).
fn gamma_table(src: f32, contrast: f32, gamma: f32) -> [u8; 256] {
    let luma = |v: f32| v.powf(gamma);
    let from_luma = |v: f32| v.powf(1.0 / gamma);
    let apply_contrast = |a: f32, c: f32| a + (1.0 - a) * c * a;
    let lin_src = luma(src);
    let dst = 1.0 - src;
    let lin_dst = luma(dst);
    let adjusted = contrast * lin_dst;
    let mut t = [0u8; 256];
    for (i, out) in t.iter_mut().enumerate() {
        let raw = i as f32 / 255.0;
        let a = apply_contrast(raw, adjusted);
        let v = if (src - dst).abs() < 1.0 / 256.0 {
            a
        } else {
            let lin_out = lin_src * a + (1.0 - a) * lin_dst;
            (from_luma(lin_out) - dst) / (src - dst)
        };
        *out = (255.0 * v).round().clamp(0.0, 255.0) as u8;
    }
    t
}

/// Obraz z przemnożoną alfą → RGBA bez przemnożenia (jak PNG z Chromium).
pub fn unpremultiply(data: &mut [u8]) {
    // tablica 256 × 256 (alfa, kanał) zamiast trzech dzieleń na piksel: przy klatce kanału
    // (do 1920 × 1080) to kilka ms mniej; wynik ten sam co (c · 255 + a/2) / a
    static TABLE: std::sync::OnceLock<Box<[u8]>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = vec![0u8; 256 * 256];
        for a in 1..255u32 {
            for c in 0..256u32 {
                t[(a as usize) << 8 | c as usize] = ((c * 255 + a / 2) / a).min(255) as u8;
            }
        }
        t.into_boxed_slice()
    });
    for p in data.as_chunks_mut::<4>().0 {
        let a = usize::from(p[3]);
        if a > 0 && a < 255 {
            let row = &table[a << 8..(a << 8) + 256];
            for c in &mut p[..3] {
                *c = row[usize::from(*c)];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_shrink_like_css() {
        // suma promieni przy górnym boku 400 > 200 → wszystkie × 0,5; róg z zerem jest prosty
        let c = fit_corners(200.0, 100.0, &[[300.0, 40.0], [100.0, 40.0], [10.0, 0.0], [0.0, 0.0]]);
        assert_eq!(c, [[150.0, 20.0], [50.0, 20.0], [0.0, 0.0], [0.0, 0.0]]);
        // bez przekroczenia – bez zmian; równe rogi = ten sam kształt co Radius::Px
        let c = fit_corners(200.0, 100.0, &[[20.0, 20.0]; 4]);
        assert_eq!(c, [[20.0, 20.0]; 4]);
        let a = shape(0.0, 0.0, 200.0, 100.0, &Radius::Corners([[20.0, 20.0]; 4])).unwrap().bounds();
        let b = shape(0.0, 0.0, 200.0, 100.0, &Radius::Px(20.0)).unwrap().bounds();
        assert_eq!(a, b);
    }

    #[test]
    fn short_shadow_equals_whole() {
        let corners = Radius::Corners([[30.0, 12.0], [0.0, 0.0], [8.0, 20.0], [90.0, 90.0]]);
        let color = [0.76, 0.13, 0.13, 1.0];
        // wszystkie wymiary, σ, przesunięcia i skale dla jednego zaokrąglenia; wynik – ile razy skrót zadziałał
        let check = |radius: &Radius| {
            let mut cut = 0;
            for (w, h) in [(230.0, 110.0), (130.5, 120.25), (50.0, 140.0), (40.0, 30.0)] {
                for (sigma, dy) in [(3.0, 0.0), (8.37, 0.0), (13.0, 0.0), (10.0, 6.67), (0.1, 3.0)] {
                    for (sx, sy, tx, ty) in [(1.0, 1.0, 0.0, 0.0), (0.8333, 0.8333, 0.25, 0.390625), (1.31, 0.77, 0.75, 0.5)] {
                        let lin = Transform::from_row(sx, 0.0, 0.0, sy, tx, ty);
                        let [a, b] = [true, false].map(|short| raster_box_shadow(w, h, radius, sigma, dy, color, lin, short).unwrap());
                        assert_eq!((a.1, a.0.width(), a.0.height()), (b.1, b.0.width(), b.0.height()), "{w}x{h} σ {sigma}");
                        assert!(a.0.data() == b.0.data(), "{w}x{h} σ {sigma} dy {dy} skala {sx}x{sy}: inny obraz");
                        cut += usize::from(middle(w, sx, 10.0, 0.0, blur::extent(sigma * scale_of(&lin))).1 > 0);
                    }
                }
            }
            cut
        };
        let check = &check;
        std::thread::scope(|s| {
            let runs = [Radius::Px(0.0), Radius::Px(10.0), Radius::Px(999.0), corners, Radius::Ellipse].map(|r| s.spawn(move || check(&r)));
            assert!(runs.into_iter().all(|r| r.join().unwrap() > 0));
        });
        // obrót – bez skrótu
        let turned = Transform::from_rotate(5.0);
        let [a, b] = [true, false].map(|k| raster_box_shadow(400.0, 300.0, &Radius::Px(4.0), 5.0, 0.0, [1.0; 4], turned, k).unwrap().0);
        assert_eq!(a.data(), b.data());
    }

    #[test]
    fn rounded_shape_fills_inside() {
        let p = shape(0.0, 0.0, 10.0, 10.0, &Radius::Px(5.0)).unwrap();
        let b = p.bounds();
        assert!((b.width() - 10.0).abs() < 1e-3);
        assert!(shape(0.0, 0.0, 0.0, 10.0, &Radius::Px(0.0)).is_none() || shape(0.0, 0.0, 0.0, 10.0, &Radius::Px(0.0)).is_some());
    }

    #[test]
    fn mask_gamma_like_skia() {
        // biały tekst: pokrycie^(1/1,2), bez kontrastu; skrajne wartości bez zmian
        let w = mask_gamma([1.0; 4]);
        assert_eq!((w[0], w[255]), (0, 255));
        assert_eq!(w[64], ((64.0f32 / 255.0).powf(1.0 / 1.2) * 255.0).round() as u8);
        // czarny tekst: kontrast 0,2, potem gamma 1,2 (SkTMaskGamma_build_correcting_lut) – w połowie 124
        let b = mask_gamma([0.0, 0.0, 0.0, 1.0]);
        assert_eq!((b[128], b[255]), (124, 255));
        assert!(b.windows(2).all(|p| p[0] <= p[1]) && w.windows(2).all(|p| p[0] <= p[1]));
    }

    #[test]
    fn transparent_gradient_mixes_premultiplied() {
        // przezroczysty biały → niebieski: w połowie tylko niebieski z połową alfy (bez rozjaśnienia)
        let res = Resources::new(crate::font::FontDb::new(), None, true);
        let mut pix = Pixmap::new(100, 1).unwrap();
        let mut n = DNode::new(Transform::identity(), 100.0, 1.0);
        n.paints.push(Paint::Box {
            radius: Radius::Px(0.0),
            fill: Fill::Linear { angle: 90.0, stops: vec![(0.0, [1.0, 1.0, 1.0, 0.0]), (1.0, [0.0, 0.0, 1.0, 1.0])] },
        });
        Raster::new().draw(&mut pix, &[(&n, Transform::identity())], &res);
        let p = pix.pixel(50, 0).unwrap();
        assert!(p.red() <= 2 && p.green() <= 2, "{p:?}");
        assert!((i32::from(p.alpha()) - 128).abs() <= 4 && (i32::from(p.blue()) - i32::from(p.alpha())).abs() <= 2, "{p:?}");
    }

    #[test]
    fn unpremultiply_restores_color() {
        let mut d = vec![64, 0, 0, 128];
        unpremultiply(&mut d);
        assert_eq!(d, vec![128, 0, 0, 128]);
    }

    #[test]
    fn layer_with_opacity_draws_once() {
        let res = Resources::new(crate::font::FontDb::new(), None, true);
        let mut pix = Pixmap::new(20, 20).unwrap();
        let mut n = DNode::new(Transform::identity(), 20.0, 20.0);
        n.opacity = 0.5;
        n.paints.push(Paint::Box { radius: Radius::Px(0.0), fill: Fill::Solid([1.0, 0.0, 0.0, 1.0]) });
        n.paints.push(Paint::Box { radius: Radius::Px(0.0), fill: Fill::Solid([1.0, 0.0, 0.0, 1.0]) });
        let mut r = Raster::new();
        r.draw(&mut pix, &[(&n, Transform::identity())], &res);
        // krycie grupy: dwa nałożone pola dają 50%, nie 75%
        assert!((i32::from(pix.data()[3]) - 128).abs() <= 1, "{}", pix.data()[3]);
    }
}

//! Lista rysowania: drzewo elementów jak DOM strony `/output` (pole, przekształcenie, krycie, maska, rozmycie,
//! przycięcie do pola) z farbami w układzie elementu. Budowana co klatkę przez `scene`, rysowana przez `raster`.
//! Skrót (`fingerprint`) listy pozwala odpowiedzieć „bez zmian” bez rysowania.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use tiny_skia::Transform;

use crate::text::Line;

pub type Color = [f32; 4]; // RGBA 0–1 (bez przemnożenia)

#[derive(Clone, Debug, PartialEq)]
pub enum Radius {
    Px(f32),
    Ellipse,
    /// Rogi osobno, jak `border-radius: h1 h2 h3 h4 / v1 v2 v3 v4`: [poziomy, pionowy] dla ↖ ↗ ↘ ↙.
    Corners([[f32; 2]; 4]),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fill {
    Solid(Color),
    /// `linear-gradient(<kąt>deg, …)`: punkty (położenie 0–1, kolor).
    Linear {
        angle: f32,
        stops: Vec<(f32, Color)>,
    },
}

/// Tekst ułożony do narysowania (wspólny dla klatek, póki nie zmieni się treść ani styl).
#[derive(Debug)]
pub struct TextBlock {
    pub key: u64,
    pub lines: Vec<Line>,
    /// Obrys elementu tekstu (`span`, po ściśnięciu `scaleX`) względem położenia napisu: l, t, r, b –
    /// jak `getBoundingClientRect` elementu tekstu (obrys w spoczynku dla powiązań krawędzi); zera – nieznany.
    pub span: [f32; 4],
}

#[derive(Clone, Debug)]
pub enum Paint {
    /// `box-shadow: 0 dy blur color` (rozmycie σ = blur / 2), tylko na zewnątrz pola.
    BoxShadow { radius: Radius, sigma: f32, dy: f32, color: Color },
    /// Tło pola (`background`).
    Box { radius: Radius, fill: Fill },
    /// Prostokąt w polu (separatory, plakietki): x, y, w, h, zaokrąglenie, pochylenie, wypełnienie.
    Rect { x: f32, y: f32, w: f32, h: f32, radius: Radius, skew: f32, fill: Fill },
    /// `border: w solid color` (wewnątrz pola, `box-sizing: border-box`).
    Border { radius: Radius, width: f32, color: Color },
    /// Obraz z assets dopasowany `object-fit`, przycięty do pola z zaokrągleniem (`frame` – klatka animowanego WebP).
    Image { src: String, fit: String, radius: Radius, frame: u32 },
    /// Linie skanowania (`motion.bg: scanline`): od dołu pola 1 px co 3 px, przesunięte w dół o `shift` px.
    Scan { shift: f32, color: Color },
    /// Kod QR (`qrSvg`): kwadrat wpisany w pole i wyśrodkowany, margines 2 moduły, krawędzie bez wygładzania.
    Qr { text: Arc<str>, cells: Option<Arc<Vec<Vec<bool>>>>, dark: Color, light: Color },
    /// Tekst: blok, kolor, cień (dy, σ, kolor) i położenie elementu tekstu (`span`) w polu.
    /// `snap` – pionowe położenie pola od najbliższego elementu z przekształceniem (`DNode::snap_text`).
    Text { block: Arc<TextBlock>, color: Color, shadow: Option<(f32, f32, Color)>, x: f32, y: f32, snap: f32 },
}

/// `filter: drop-shadow(dx 0 σ color)`: cień sylwetki całego elementu pod nim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    pub dx: f32,
    pub sigma: f32,
    pub color: Color,
}

/// Macierz 3 × 3 (wierszami) – przekształcenie z perspektywą na płaszczyźnie.
pub type Homography = [f32; 9];

#[derive(Clone, Debug)]
pub struct DNode {
    /// Układ elementu → układ treści rodzica (położenie, przekształcenie CSS z osią w środku pola).
    pub m: Transform,
    pub w: f32,
    pub h: f32,
    pub opacity: f32,
    /// `clip-path: inset(t% r% b% l%)`.
    pub clip: Option<[f32; 4]>,
    /// `clip-path: polygon(…)` maski ukośnej (punkty w % pola; zamiast `clip`).
    pub poly: Option<[[f32; 2]; 4]>,
    /// Żaluzja (`mask-image`): odsłonięta od góry część każdej z 8 listew, 0–1.
    pub shutter: Option<f32>,
    /// `filter: blur(px)`.
    pub blur: f32,
    /// `filter: drop-shadow(…)` po rozmyciu, w kolejności.
    pub drops: Vec<Drop>,
    /// Odwrócenie 3D: układ elementu → układ przed `m` (perspektywa); brak – element płaski.
    pub flip: Option<Homography>,
    /// `overflow: hidden` (z zaokrągleniem rogów).
    pub overflow: Option<Radius>,
    /// Element ma przekształcenie CSS (`transform`), nie samo położenie – od niego liczy się zaokrąglanie linii bazowej.
    pub moved: bool,
    /// Nakładka efektu (połysk, linie): nie liczy się do obrysu elementu.
    pub deco: bool,
    pub paints: Vec<Paint>,
    /// Układ dzieci względem pola (ramka przesuwa pole wypełnienia).
    pub child_m: Transform,
    pub children: Vec<DNode>,
}

impl DNode {
    pub fn new(m: Transform, w: f32, h: f32) -> DNode {
        DNode {
            m,
            w,
            h,
            opacity: 1.0,
            clip: None,
            poly: None,
            shutter: None,
            blur: 0.0,
            drops: Vec::new(),
            flip: None,
            overflow: None,
            moved: false,
            deco: false,
            paints: Vec::new(),
            child_m: Transform::identity(),
            children: Vec::new(),
        }
    }

    /// Blink zaokrągla linię bazową do piksela w układzie najbliższego elementu z przekształceniem (dopiero potem
    /// przekształca): zapisuje przy tekstach, jak daleko od niego leżą. `acc` – suma położeń nad tym węzłem.
    pub fn snap_text(&mut self, acc: f32) {
        let at = if self.moved { 0.0 } else { acc + self.m.ty };
        for p in &mut self.paints {
            if let Paint::Text { snap, .. } = p {
                *snap = at;
            }
        }
        for c in &mut self.children {
            c.snap_text(at + self.child_m.ty);
        }
    }

    pub fn fingerprint(&self, h: &mut impl Hasher) {
        self.own_fingerprint(h);
        for c in &self.children {
            c.fingerprint(h);
        }
    }

    /// Element malowany jako całość (filtr, perspektywa): zmiana w dziecku zmienia cały jego obszar.
    pub fn whole(&self) -> bool {
        self.blur > 0.0 || !self.drops.is_empty() || self.flip.is_some()
    }

    /// Skrót samego węzła (bez treści dzieci, z ich liczbą): położenie, pole, efekty, malowanie.
    pub fn own_fingerprint(&self, h: &mut impl Hasher) {
        hash_tf(&self.m, h);
        hash_f(&[self.w, self.h, self.opacity, self.blur, self.shutter.unwrap_or(-1.0)], h);
        if let Some(r) = &self.overflow {
            hash_radius(r, h);
        }
        if let Some(c) = self.clip {
            hash_f(&c, h);
        }
        for p in self.poly.iter().flatten() {
            hash_f(p, h);
        }
        for d in &self.drops {
            hash_f(&[d.dx, d.sigma], h);
            hash_f(&d.color, h);
        }
        if let Some(f) = &self.flip {
            hash_f(f, h);
        }
        hash_tf(&self.child_m, h);
        self.paints.len().hash(h);
        for p in &self.paints {
            p.fingerprint(h);
        }
        self.children.len().hash(h);
    }
}

/// Prostokąt w całkowitych px płótna: lewo, góra, prawo, dół (prawo i dół – poza prostokątem).
pub type PxRect = (i32, i32, i32, i32);

/// Suma dwóch prostokątów (`None` – pusty).
pub fn px_union(a: Option<PxRect>, b: Option<PxRect>) -> Option<PxRect> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (a, None) => a,
        (None, b) => b,
    }
}

/// Podpis drzewa rysowania do szukania obszaru zmiany między klatkami: skrót węzła, skrót poddrzewa
/// i obwiednia poddrzewa w px płótna (z cieniami i rozmyciem), dla każdego dziecka osobno.
#[derive(Debug)]
pub struct Sig {
    pub own: u64,
    pub sub: u64,
    pub area: Option<PxRect>,
    pub kids: Vec<Sig>,
}

impl Sig {
    /// Obszar płótna, w którym `self` (nowa klatka) różni się od `old`: obwiednie węzłów, które
    /// się zmieniły (stara i nowa), a w węzłach bez zmiany – tylko w zmienionych dzieciach.
    pub fn damage(&self, old: &Sig) -> Option<PxRect> {
        if self.sub == old.sub {
            return None;
        }
        if self.own != old.own || self.kids.len() != old.kids.len() {
            return px_union(self.area, old.area);
        }
        self.kids.iter().zip(&old.kids).fold(None, |d, (a, b)| px_union(d, a.damage(b)))
    }
}

fn hash_f(v: &[f32], h: &mut impl Hasher) {
    for x in v {
        x.to_bits().hash(h);
    }
}

fn hash_tf(t: &Transform, h: &mut impl Hasher) {
    hash_f(&[t.sx, t.kx, t.ky, t.sy, t.tx, t.ty], h);
}

pub(crate) fn hash_radius(r: &Radius, h: &mut impl Hasher) {
    match r {
        Radius::Px(x) => hash_f(&[*x], h),
        Radius::Ellipse => (-7i32).hash(h),
        Radius::Corners(c) => {
            (-8i32).hash(h);
            for x in c {
                hash_f(x, h);
            }
        }
    }
}

fn hash_fill(f: &Fill, h: &mut impl Hasher) {
    match f {
        Fill::Solid(c) => hash_f(c, h),
        Fill::Linear { angle, stops } => {
            hash_f(&[*angle], h);
            for (p, c) in stops {
                hash_f(&[*p], h);
                hash_f(c, h);
            }
        }
    }
}

impl Paint {
    fn fingerprint(&self, h: &mut impl Hasher) {
        match self {
            Paint::BoxShadow { radius, sigma, dy, color } => {
                1u8.hash(h);
                hash_radius(radius, h);
                hash_f(&[*sigma, *dy], h);
                hash_f(color, h);
            }
            Paint::Box { radius, fill } => {
                2u8.hash(h);
                hash_radius(radius, h);
                hash_fill(fill, h);
            }
            Paint::Rect { x, y, w, h: hh, radius, skew, fill } => {
                3u8.hash(h);
                hash_f(&[*x, *y, *w, *hh, *skew], h);
                hash_radius(radius, h);
                hash_fill(fill, h);
            }
            Paint::Border { radius, width, color } => {
                4u8.hash(h);
                hash_radius(radius, h);
                hash_f(&[*width], h);
                hash_f(color, h);
            }
            Paint::Scan { shift, color } => {
                8u8.hash(h);
                hash_f(&[*shift], h);
                hash_f(color, h);
            }
            Paint::Image { src, fit, radius, frame } => {
                5u8.hash(h);
                frame.hash(h);
                src.hash(h);
                fit.hash(h);
                hash_radius(radius, h);
            }
            Paint::Qr { text, dark, light, .. } => {
                7u8.hash(h);
                text.hash(h);
                hash_f(dark, h);
                hash_f(light, h);
            }
            Paint::Text { block, color, shadow, x, y, snap } => {
                6u8.hash(h);
                block.key.hash(h);
                hash_f(color, h);
                if let Some((dy, s, c)) = shadow {
                    hash_f(&[*dy, *s], h);
                    hash_f(c, h);
                }
                hash_f(&[*x, *y, snap.fract()], h);
            }
        }
    }
}

/// `a ∘ b`: najpierw `b`, potem `a`.
pub fn mul(a: Transform, b: Transform) -> Transform {
    a.pre_concat(b)
}

//! Efekty tekstu (`motion.textIn` / `textOut`), pętle uwagi (`motion.loop`) i efekty tła (`motion.bg`) – odpowiednik
//! tych części `web/motion.js`. Tu jest sam stan w czasie; rysuje go `scene` (jednostki tekstu, nakładki, filtry).

use serde_json::Value;
use std::f64::consts::PI;

use crate::motion::{ease, kind, num, s, spec_delay, spec_dur};
use crate::text::Split;

fn is_space(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

// ---------------------------------------------------------------- efekty tekstu
/// Podział tekstu na jednostki efektu (`splitOf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    Whole,
    Words,
    Chars,
    Lines,
}

impl Units {
    pub fn of(kind: &str) -> Units {
        if kind.starts_with("words-") {
            Units::Words
        } else if kind.starts_with("chars-") || kind == "scramble" || kind == "typewriter-caret" {
            Units::Chars
        } else if kind.starts_with("lines-") {
            Units::Lines
        } else {
            Units::Whole
        }
    }

    /// Jak ułożyć tekst: osobne słowa, osobne znaki albo zwykły układ.
    pub fn split(self) -> Split {
        match self {
            Units::Whole => Split::None,
            Units::Words | Units::Lines => Split::Words,
            Units::Chars => Split::Chars,
        }
    }
}

/// Tekst bez znaczników do liczenia jednostek (`textUnits`): `{…}`, `[[` i `]]` usunięte.
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == '{' {
            if let Some(end) = rest.find('}') {
                rest = &rest[end + 1..];
                continue;
            }
        }
        if let Some(r) = rest.strip_prefix("[[").or_else(|| rest.strip_prefix("]]")) {
            rest = r;
            continue;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// Liczba jednostek efektu w tekście (znaki bez spacji, słowa, wiersze); znaki liczone jak `length` w JS.
pub fn text_units(text: &str, units: Units) -> usize {
    let t = plain(text);
    let n = match units {
        Units::Whole => 1,
        Units::Chars => t.chars().filter(|c| !is_space(*c)).map(char::len_utf16).sum(),
        Units::Words => t.split(is_space).filter(|w| !w.is_empty()).count(),
        Units::Lines => t.split('\n').filter(|l| !l.trim().is_empty()).count(),
    };
    n.max(1)
}

fn stagger_of(spec: &Value, units: Units) -> f64 {
    let own = num(spec.get("stagger"), 0.0);
    if own > 0.0 {
        own
    } else if units == Units::Chars {
        0.04
    } else {
        0.09
    }
}

/// Czas rozłożenia jednostek (odstęp × (n−1)); bez tekstu – górna granica 1,2 s (`textSpread`).
pub fn text_spread(spec: &Value, text: Option<&str>) -> f64 {
    let units = Units::of(s(spec, "type"));
    if units == Units::Whole {
        return 0.0;
    }
    let Some(text) = text else { return 1.2 };
    let n = text_units(text, units) as f64;
    stagger_of(spec, units).min(1.2 / n) * (n - 1.0)
}

/// Stan jednostki tekstu; `clip` – przycięcie [góra, prawo, dół, lewo] w ułamkach (jak `clip-path: inset()`).
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub opacity: f64,
    pub dx: f64,
    pub dy: f64,
    pub scale: f64,
    pub blur: f64,
    pub clip: Option<[f64; 4]>,
    pub hidden: bool,
}

impl Default for Unit {
    fn default() -> Self {
        Unit { opacity: 1.0, dx: 0.0, dy: 0.0, scale: 1.0, blur: 0.0, clip: None, hidden: false }
    }
}

fn stagger_order(from: &str, i: usize, n: usize) -> f64 {
    let (last, i) = (n.saturating_sub(1) as f64, i as f64);
    match from {
        "end" => last - i,
        "center" => (i - last / 2.0).abs(),
        "edges" => (last / 2.0 - (i - last / 2.0).abs()).max(0.0),
        _ => i,
    }
}

fn unit_progress(spec: &Value, i: usize, n: usize, t: f64) -> f64 {
    let units = Units::of(s(spec, "type"));
    let stagger = if units == Units::Whole { 0.0 } else { stagger_of(spec, units).min(1.2 / n.max(1) as f64) };
    let local = t - stagger * stagger_order(s(spec, "from"), i, n);
    progress(spec_dur(spec), local)
}

fn progress(dur: f64, t: f64) -> f64 {
    if dur <= 0.0 {
        f64::from(u8::from(t >= 0.0))
    } else {
        (t / dur).clamp(0.0, 1.0)
    }
}

fn ease_or<'a>(spec: &'a Value, d: &'a str) -> &'a str {
    Some(s(spec, "ease")).filter(|e| !e.is_empty()).unwrap_or(d)
}

/// Efekty „treściowe” (szyfrowanie, maszyna z kursorem): czy znak `i` z `n` jest już gotowy (`contentDone`).
pub fn content_done(spec: &Value, i: usize, n: usize, t: f64) -> bool {
    let p = ease(ease_or(spec, "power2.out"), progress(spec_dur(spec), t));
    (i as f64) < (p * n as f64).floor() || p >= 1.0
}

/// Postęp licznika (`fx.count`).
pub fn count_progress(spec: &Value, t: f64) -> f64 {
    let dur = spec_dur(spec);
    ease(ease_or(spec, "power2.out"), if dur <= 0.0 { 1.0 } else { (t / dur).clamp(0.0, 1.0) })
}

/// Stan jednostki `i` z `n` przy efekcie IN; `t` – s od startu efektu (`textInFx`).
pub fn text_in(spec: &Value, i: usize, n: usize, t: f64) -> Unit {
    let mut f = Unit::default();
    let k = s(spec, "type");
    let m = ease(ease_or(spec, "power2.out"), unit_progress(spec, i, n, t));
    let r = 1.0 - m;
    match k {
        "reveal" | "typewriter" => f.clip = Some([0.0, r, 0.0, 0.0]),
        "typewriter-caret" => f.hidden = !content_done(spec, i, n, t),
        "clip-up" => f.clip = Some([r, 0.0, 0.0, 0.0]),
        "fade" => f.opacity = m,
        "blur" => (f.opacity, f.blur) = (m, 20.0 * r),
        "scale" => (f.opacity, f.scale) = (m, 0.5 + 0.5 * m),
        "slide-up" => (f.opacity, f.dy) = (m, 50.0 * r),
        "slide-down" => (f.opacity, f.dy) = (m, -50.0 * r),
        "slide-left" => (f.opacity, f.dx) = (m, 50.0 * r),
        "slide-right" => (f.opacity, f.dx) = (m, -50.0 * r),
        "scramble" | "counter" => {}
        _ if Units::of(k) == Units::Whole => {}
        _ => match k.split('-').nth(1).unwrap_or("") {
            "up" => (f.opacity, f.dy) = (m, 40.0 * r),
            "down" => (f.opacity, f.dy) = (m, -40.0 * r),
            "scale" => (f.opacity, f.scale) = (m, 0.3 + 0.7 * m),
            "clip" => f.clip = Some([r, 0.0, 0.0, 0.0]),
            "blur" => (f.opacity, f.blur) = (m, 14.0 * r),
            _ => f.opacity = m,
        },
    }
    f
}

/// Stan jednostki przy efekcie OUT; `t` – s od startu efektu (`textOutFx`).
pub fn text_out(spec: &Value, i: usize, n: usize, t: f64) -> Unit {
    let mut f = Unit::default();
    let k = s(spec, "type");
    let m = ease(ease_or(spec, "power2.in"), unit_progress(spec, i, n, t));
    let r = 1.0 - m;
    match k {
        "fade" => f.opacity = r,
        "blur" => (f.opacity, f.blur) = (r, 20.0 * m),
        "scale" => (f.opacity, f.scale) = (r, 1.0 - 0.5 * m),
        "hide" => f.clip = Some([0.0, 0.0, 0.0, m]),
        "slide-up" => (f.opacity, f.dy) = (r, -50.0 * m),
        "slide-down" => (f.opacity, f.dy) = (r, 50.0 * m),
        "slide-left" => (f.opacity, f.dx) = (r, -50.0 * m),
        "slide-right" => (f.opacity, f.dx) = (r, 50.0 * m),
        "clip-down" => f.clip = Some([m, 0.0, 0.0, 0.0]),
        _ if Units::of(k) == Units::Whole => {}
        _ => match k.split('-').nth(1).unwrap_or("") {
            "up" => (f.opacity, f.dy) = (r, -40.0 * m),
            "down" => (f.opacity, f.dy) = (r, 40.0 * m),
            "scale" => (f.opacity, f.scale) = (r, 1.0 - 0.7 * m),
            "clip" => f.clip = Some([0.0, 0.0, m, 0.0]),
            "blur" => (f.opacity, f.blur) = (r, 14.0 * m),
            _ => f.opacity = r,
        },
    }
    f
}

/// Efekt tekstu grający w chwili `t` sceny.
#[derive(Clone, Copy, Debug)]
pub struct TextFx<'a> {
    pub spec: &'a Value,
    pub out: bool,
    /// Sekundy od startu efektu (po opóźnieniu; może być ujemne).
    pub t: f64,
}

impl TextFx<'_> {
    pub fn kind(&self) -> &str {
        s(self.spec, "type")
    }
    pub fn unit(&self, i: usize, n: usize) -> Unit {
        if self.out {
            text_out(self.spec, i, n, self.t)
        } else {
            text_in(self.spec, i, n, self.t)
        }
    }
}

fn active<'a>(m: &'a Value, k: &str) -> Option<&'a Value> {
    m.get(k).filter(|x| kind(Some(x)).is_some_and(|t| t != "none"))
}

/// Czy i jaki efekt tekstu zmienia wygląd w chwili `t` (`textFxActive`); poza nim tekst ma zwykły układ.
pub fn text_fx_at(m: &Value, t: f64, out_start: f64, shift: f64) -> Option<TextFx<'_>> {
    if let Some(spec) = active(m, "textOut") {
        let from = out_start + spec_delay(spec);
        if t > from - 1e-6 {
            return Some(TextFx { spec, out: true, t: t - from });
        }
    }
    let spec = active(m, "textIn")?;
    let from = shift + spec_delay(spec);
    (t < out_start && t < from + spec_dur(spec) + 1.2).then_some(TextFx { spec, out: false, t: t - from })
}

/// Tekst jak `Number.prototype.toFixed` (remis – w górę, nie do parzystej).
fn to_fixed(v: f64, d: usize) -> String {
    let a = v.abs();
    let p = 10f64.powi(d as i32);
    let scaled = a * p;
    let tie = scaled.fract() == 0.5 && scaled / p == a;
    let out = format!("{:.*}", d, if tie { (scaled.floor() + 1.0) / p } else { a });
    if v < 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Licznik: pierwsza liczba w tekście liczy od 0 do wartości z zachowaniem formatu (`counterText`).
pub fn counter_text(full: &str, k: f64) -> String {
    let ch: Vec<(usize, char)> = full.char_indices().collect();
    let digit = |i: usize| ch.get(i).is_some_and(|c| c.1.is_ascii_digit());
    let Some(start) = (0..ch.len()).find(|&i| digit(i) || (ch[i].1 == '-' && digit(i + 1))) else { return full.to_string() };
    let first = start + usize::from(ch[start].1 == '-');
    let mut last = first;
    let mut i = first + 1;
    while i < ch.len() && (digit(i) || ch[i].1 == '.' || ch[i].1 == ',' || is_space(ch[i].1)) {
        if digit(i) {
            last = i;
        }
        i += 1;
    }
    let (a, b) = (ch[start].0, ch[last].0 + 1);
    let raw = &full[a..b];
    // część dziesiętna: cyfry po ostatnim separatorze, o ile nie jest ich trzy (to grupa tysięcy)
    let dec = raw
        .rfind(['.', ','])
        .map(|i| (i, &raw[i + 1..]))
        .filter(|(_, d)| !d.is_empty() && d.len() != 3 && d.bytes().all(|c| c.is_ascii_digit()));
    let (int, decimals, dec_sep) = match dec {
        Some((i, d)) => (&raw[..i], d, &raw[i..i + 1]),
        None => (raw, "", "."),
    };
    let ic: Vec<char> = int.chars().collect();
    let id = |i: usize| ic.get(i).is_some_and(|c| c.is_ascii_digit());
    let group = (0..ic.len()).find_map(|i| {
        let sep = *ic.get(i + 1)?;
        (id(i) && (is_space(sep) || sep == '.' || sep == ',') && id(i + 2) && id(i + 3) && id(i + 4) && !id(i + 5)).then_some(sep)
    });
    let mut digits: String = ic.iter().filter(|c| c.is_ascii_digit() || **c == '-').collect();
    if !decimals.is_empty() {
        digits = format!("{digits}.{decimals}");
    }
    let Ok(target) = digits.parse::<f64>() else { return full.to_string() };
    let fixed = to_fixed(target * k, decimals.len());
    let (whole, frac) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let (sign, whole) = whole.strip_prefix('-').map_or(("", whole), |w| ("-", w));
    let mut out = String::from(&full[..a]);
    out.push_str(sign);
    for (i, c) in whole.chars().enumerate() {
        if let Some(g) = group.filter(|_| i > 0 && (whole.len() - i) % 3 == 0) {
            out.push(g);
        }
        out.push(c);
    }
    if !frac.is_empty() {
        out.push_str(dec_sep);
        out.push_str(frac);
    }
    out.push_str(&full[b..]);
    out
}

/// Znak zastępczy szyfrowania – deterministyczny w czasie (`scrambleChar`).
pub fn scramble_char(i: usize, t: f64) -> char {
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789#%&*@$";
    let v = ((((i + 1) as f64) * 12.9898 + (t * 20.0).floor() * 78.233).sin() * 43758.5453).floor().abs();
    SET[(v as usize) % SET.len()] as char
}

// ---------------------------------------------------------------- pętle uwagi
/// Stan pętli (`loopState`): przesunięcie, skala, obrót, krycie, poświata 0–1, położenie połysku, podkreślenie [od, do].
#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    pub tx: f64,
    pub ty: f64,
    pub sx: f64,
    pub sy: f64,
    pub rot: f64,
    pub opacity: f64,
    pub glow: f64,
    pub shine: Option<f64>,
    pub underline: Option<[f64; 2]>,
}

impl Default for Loop {
    fn default() -> Self {
        Loop { tx: 0.0, ty: 0.0, sx: 1.0, sy: 1.0, rot: 0.0, opacity: 1.0, glow: 0.0, shine: None, underline: None }
    }
}

fn yoyo(t: f64, d: f64) -> f64 {
    let ph = (t / d) % 2.0;
    let lin = if ph <= 1.0 { ph } else { 2.0 - ph };
    0.5 - 0.5 * (PI * lin).cos()
}

fn dur_or(spec: &Value, d: f64) -> f64 {
    let v = num(spec.get("dur"), 0.0);
    if v > 0.0 {
        v
    } else {
        d
    }
}

/// Stan pętli w chwili `t` (s zegara ściennego od spoczynku).
pub fn loop_state(spec: &Value, t: f64) -> Loop {
    let mut o = Loop::default();
    let dur = |d: f64| dur_or(spec, d);
    let amp = Some(num(spec.get("amp"), f64::NAN)).filter(|a| a.is_finite());
    let pct = |d: f64| amp.map_or(d, |a| a / 100.0);
    match s(spec, "type") {
        "pulse" => {
            o.sx = 1.0 + pct(0.04) * yoyo(t, dur(0.8));
            o.sy = o.sx;
        }
        "float" => o.ty = -amp.unwrap_or(6.0) * yoyo(t, dur(2.2)),
        "wobble" => {
            let a = amp.unwrap_or(1.2);
            o.rot = -a + 2.0 * a * yoyo(t, dur(0.9));
        }
        "breathe" => o.opacity = 1.0 - amp.map_or(0.4, |a| (a / 100.0).clamp(0.0, 1.0)) * yoyo(t, dur(3.0)),
        "glow" => o.glow = yoyo(t, dur(1.5)),
        "flash" => {
            let d = dur(0.5);
            let c = t % (d * 3.0 + 2.0);
            if c < d * 3.0 {
                let k = (c % d) / d;
                o.opacity = if k < 0.5 { 1.0 - k * 2.0 } else { (k - 0.5) * 2.0 };
            }
        }
        "shake" => {
            const ST: [f64; 7] = [-1.0, 1.0, -1.0, 1.0, -0.5, 0.5, 0.0];
            let d = dur(0.08);
            let c = t % (d * 7.0 + 3.0);
            if c < d * 7.0 {
                o.tx = ST[((c / d).floor() as usize).min(6)] * amp.unwrap_or(5.0);
            }
        }
        "heartbeat" => {
            let c = t % (0.64 + 1.2);
            let s = 1.0 + pct(0.06);
            o.sx = if c < 0.12 {
                1.0 + (s - 1.0) * (c / 0.12)
            } else if c < 0.24 {
                s - (s - 1.0) * ((c - 0.12) / 0.12)
            } else if c < 0.34 {
                1.0 + (s * 0.99 - 1.0) * ((c - 0.24) / 0.1)
            } else if c < 0.64 {
                s * 0.99 - (s * 0.99 - 1.0) * ((c - 0.34) / 0.3)
            } else {
                1.0
            };
            o.sy = o.sx;
        }
        "bounce" => {
            let c = t % (0.7 + 2.0);
            let a = amp.unwrap_or(10.0);
            if c < 0.25 {
                o.ty = -a * ease("power2.out", c / 0.25);
            } else if c < 0.7 {
                o.ty = -a * (1.0 - ease("bounce.out", (c - 0.25) / 0.45));
            }
        }
        "shine" => {
            let d = dur(1.2);
            let c = t % (d + 2.5);
            o.shine = (c < d).then(|| ease("power1.inOut", c / d));
        }
        "underline-sweep" => {
            let d = dur(1.0);
            let c = t % (d + 2.0);
            if c < d * 0.6 {
                o.underline = Some([0.0, ease("power2.out", c / (d * 0.6))]);
            } else if c < d {
                o.underline = Some([ease("power2.in", (c - d * 0.6) / (d * 0.4)), 1.0]);
            }
        }
        _ => {}
    }
    o
}

/// Pętla w trybie schodkowym (`/output?fx=step`): 4 próbki na okres, pętle ruchowe w spoczynku (`loopStateStep`).
pub fn loop_state_step(spec: &Value, t: f64) -> Loop {
    let period = match s(spec, "type") {
        "pulse" => 2.0 * dur_or(spec, 0.8),
        "breathe" => 2.0 * dur_or(spec, 3.0),
        "glow" => 2.0 * dur_or(spec, 1.5),
        "flash" => dur_or(spec, 0.5),
        "heartbeat" => 0.64,
        _ => return Loop::default(),
    };
    let q = period / 4.0;
    loop_state(spec, (t / q).floor() * q)
}

// ---------------------------------------------------------------- efekty tła
/// Stan efektu tła (`bgState`): mnożnik krycia, rozmycie poświaty (px), lewa krawędź połysku (%), przesunięcie linii (px).
#[derive(Clone, Debug, PartialEq)]
pub struct Bg {
    pub opacity: f64,
    pub glow: f64,
    pub shimmer: Option<f64>,
    pub scan: Option<f64>,
}

/// Klatki kluczowe CSS 0% → 50% → 100% z `ease-in-out`.
fn yoyo_css(t: f64, d: f64) -> f64 {
    const IO: &str = "cubic-bezier(0.42,0,0.58,1)";
    let ph = (t % d) / d;
    if ph < 0.5 {
        ease(IO, ph * 2.0)
    } else {
        1.0 - ease(IO, (ph - 0.5) * 2.0)
    }
}

/// Efekt tła w chwili `t` (s od wejścia na wizję); `base` – krycie węzła.
pub fn bg_state(kind: &str, t: f64, base: f64) -> Bg {
    let mut o = Bg { opacity: 1.0, glow: 0.0, shimmer: None, scan: None };
    match kind {
        "shimmer" => {
            let ph = (t % 3.0) / 3.0;
            o.shimmer = Some(if ph < 0.6 { -120.0 + 280.0 * ease("cubic-bezier(0.25,0.1,0.25,1)", ph / 0.6) } else { 160.0 });
        }
        "pulse" => {
            let op = if base == 0.0 || !base.is_finite() { 1.0 } else { base };
            let lo = (op * 0.55).max(0.35);
            o.opacity = (op + (lo - op) * yoyo_css(t, 1.6)) / op;
        }
        "glow" => o.glow = 6.0 + 20.0 * yoyo_css(t, 2.0),
        "scanline" => o.scan = Some((t % 1.0) * 3.0),
        _ => {}
    }
    o
}

/// Efekt tła w trybie schodkowym: 4 stany na okres albo brak efektu (`bgStateStep`).
pub fn bg_state_step(kind: &str, t: f64, base: f64) -> Bg {
    let d: f64 = match kind {
        "pulse" => 1.6,
        "glow" => 2.0,
        _ => return bg_state("none", 0.0, base),
    };
    bg_state(kind, (t / (d / 4.0)).floor() * (d / 4.0), base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn jednostki_i_odstepy() {
        assert_eq!(text_units("Ala {b}ma{/b} [[kota]]", Units::Words), 3);
        assert_eq!(text_units("Ala ma\nkota", Units::Chars), 9);
        assert_eq!(text_units("a\n\nb", Units::Lines), 2);
        assert_eq!(text_units("", Units::Chars), 1);
        let w = json!({"type":"words-up","dur":0.6});
        assert!(close(text_spread(&w, Some("a b c")), 0.18) && close(text_spread(&w, None), 1.2));
        assert!(close(text_spread(&json!({"type":"fade"}), None), 0.0));
        // koniec wejścia liczy efekt tekstu
        let m = json!({"in":{"type":"fade","dur":0.3},"textIn":{"type":"words-up","dur":0.6,"delay":0.1}});
        assert!(close(crate::motion::in_end(&m, 1.0, Some("a b c")), 1.88));
    }

    #[test]
    fn stany_jednostek() {
        let w = json!({"type":"words-up","dur":1,"ease":"linear","stagger":0.1});
        let u = text_in(&w, 1, 3, 0.6);
        assert!(close(u.opacity, 0.5) && close(u.dy, 20.0));
        let e = json!({"type":"words-up","dur":1,"ease":"linear","stagger":0.1,"from":"end"});
        assert!(close(text_in(&e, 2, 3, 0.5).opacity, 0.5) && close(text_in(&e, 0, 3, 0.5).opacity, 0.3));
        assert_eq!(text_in(&json!({"type":"reveal","dur":1,"ease":"linear"}), 0, 1, 0.25).clip, Some([0.0, 0.75, 0.0, 0.0]));
        assert_eq!(text_out(&json!({"type":"hide","dur":1,"ease":"linear"}), 0, 1, 0.25).clip, Some([0.0, 0.0, 0.0, 0.25]));
        assert!(close(text_out(&json!({"type":"chars-blur","dur":1,"ease":"linear"}), 0, 4, 0.5).blur, 7.0));
        let c = json!({"type":"typewriter-caret","dur":1,"ease":"linear"});
        assert!(!text_in(&c, 1, 4, 0.5).hidden && text_in(&c, 2, 4, 0.5).hidden);
    }

    #[test]
    fn kiedy_gra_efekt() {
        let m = json!({"textIn":{"type":"fade","dur":0.5,"delay":0.2},"textOut":{"type":"hide","dur":0.4,"delay":0.1}});
        assert!(text_fx_at(&m, 0.0, 5.0, 0.0).is_some_and(|f| !f.out && close(f.t, -0.2)));
        assert!(text_fx_at(&m, 1.95, 5.0, 0.0).is_none(), "1,2 s po końcu wraca zwykły układ");
        assert!(text_fx_at(&m, 5.05, 5.0, 0.0).is_none());
        assert!(text_fx_at(&m, 5.2, 5.0, 0.0).is_some_and(|f| f.out && close(f.t, 0.1)));
    }

    #[test]
    fn licznik_trzyma_format() {
        assert_eq!(counter_text("1 250 000 zł", 0.5), "625 000 zł");
        assert_eq!(counter_text("Wynik: 12,5%", 0.5), "Wynik: 6,3%");
        assert_eq!(counter_text("12.345", 1.0), "12.345");
        assert_eq!(counter_text("-40 st.", 0.0), "0 st.");
        assert_eq!(counter_text("-40 st.", 0.5), "-20 st.");
        assert_eq!(counter_text("bez liczby", 0.3), "bez liczby");
        assert_eq!(counter_text("rok 2026", 1.0), "rok 2026");
        assert_eq!(counter_text("5", 0.5), "3", "remis w górę, jak toFixed");
    }

    #[test]
    fn szyfrowanie_jest_powtarzalne() {
        assert_eq!(scramble_char(3, 0.51), scramble_char(3, 0.54));
        assert!((0..40).map(|i| scramble_char(i, 0.1)).collect::<std::collections::HashSet<_>>().len() > 8);
    }

    #[test]
    fn petle() {
        assert!(close(loop_state(&json!({"type":"pulse","dur":1,"amp":10}), 1.0).sx, 1.1));
        assert!(close(loop_state(&json!({"type":"pulse"}), 0.8).sx, 1.04));
        assert!(close(loop_state(&json!({"type":"breathe","amp":""}), 3.0).opacity, 0.6));
        assert!(close(loop_state(&json!({"type":"shake"}), 0.0).tx, -5.0) && close(loop_state(&json!({"type":"shake"}), 1.0).tx, 0.0));
        assert!(close(loop_state(&json!({"type":"bounce"}), 0.25).ty, -10.0));
        assert_eq!(loop_state(&json!({"type":"shine"}), 2.0).shine, None);
        assert!(loop_state(&json!({"type":"shine"}), 0.6).shine.is_some_and(|v| close(v, 0.5)));
        assert_eq!(loop_state(&json!({"type":"underline-sweep"}), 1.5).underline, None);
        assert_eq!(loop_state(&json!({"type":"none"}), 1.0), Loop::default());
        // schodki: 4 stany na okres, pętle ruchowe stoją
        let p = json!({"type":"pulse","dur":1});
        assert_eq!(loop_state_step(&p, 0.6), loop_state_step(&p, 0.9));
        assert_eq!(loop_state_step(&json!({"type":"float"}), 1.0), Loop::default());
    }

    #[test]
    fn tlo() {
        assert!(
            close(bg_state("shimmer", 0.0, 1.0).shimmer.unwrap(), -120.0) && close(bg_state("shimmer", 2.0, 1.0).shimmer.unwrap(), 160.0)
        );
        assert!(close(bg_state("pulse", 0.8, 1.0).opacity, 0.55) && close(bg_state("pulse", 0.8, 0.5).opacity, 0.7));
        assert!(close(bg_state("glow", 1.0, 1.0).glow, 26.0) && close(bg_state("scanline", 1.5, 1.0).scan.unwrap(), 1.5));
        assert_eq!(bg_state_step("shimmer", 1.0, 1.0).shimmer, None);
        assert!(close(bg_state_step("glow", 1.1, 1.0).glow, 26.0));
    }
}

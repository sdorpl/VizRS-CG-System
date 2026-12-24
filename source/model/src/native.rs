//! „Pójdzie natywnie?” – statyczne sprawdzenie sceny: czego renderer natywny `vizrs-render` na pewno nie narysuje
//! (scena idzie wtedy w kanale przez Chromium). Jedno źródło prawdy dla `vizrs-render check`, flagi `unsupported`
//! w klatce renderera i VizRS CG Artist (plan Artist `docs/plany/PLAN-kanal-natywny.md`, KN1).
//!
//! Zmiana obsługi w `source/render/` (nowy preset ruchu, format obrazu, tryb tickera) = ta sama zmiana tutaj
//! (zasada w `docs/plany/PLAN-native.md`).
//!
//! Wynik to struktura (`Issue`), nie zdanie: tekst powodu składa odbiorca (renderer po polsku w CLI, Artist
//! w języku UI).

use crate::json::Json;

/// Presety wejścia i wyjścia (`motion.in` / `motion.out`), które renderer natywny rysuje (`ANIM_TYPES` w `motion.js`).
pub const MOTION_TYPES: &[&str] = &[
    "none",
    "",
    "slide",
    "fade",
    "zoom",
    "zoom-in",
    "pop",
    "wipe",
    "wipe-y",
    "clip",
    "blur",
    "flip",
    "flip-x",
    "rotate",
    "skew",
    "drop",
    "glitch",
    "slide-overshoot",
    "split-reveal",
    "mask-diag",
    "shutter",
    "bar-grow",
    "rgb-split",
];

/// Efekty tekstu przy wejściu: te bez podziału na jednostki i „treściowe” (`TEXT_IN` w `motion.js`).
pub const TEXT_IN_TYPES: &[&str] = &[
    "none",
    "reveal",
    "typewriter",
    "typewriter-caret",
    "clip-up",
    "fade",
    "blur",
    "scale",
    "slide-up",
    "slide-down",
    "slide-left",
    "slide-right",
    "scramble",
    "counter",
];

/// Efekty tekstu przy wyjściu bez podziału na jednostki (`TEXT_OUT` w `motion.js`).
pub const TEXT_OUT_TYPES: &[&str] =
    &["none", "fade", "blur", "scale", "hide", "clip-down", "slide-up", "slide-down", "slide-left", "slide-right"];

/// Efekty słów, znaków i wierszy – przy wejściu i wyjściu.
pub const TEXT_UNIT_TYPES: &[&str] = &[
    "words-up",
    "words-down",
    "words-fade",
    "words-blur",
    "words-scale",
    "words-clip",
    "chars-up",
    "chars-down",
    "chars-fade",
    "chars-blur",
    "chars-scale",
    "chars-clip",
    "lines-up",
    "lines-down",
    "lines-fade",
    "lines-scale",
    "lines-clip",
];

/// Pętle uwagi (`motion.loop`, `LOOP_TYPES` w `motion.js`).
pub const LOOP_TYPES: &[&str] =
    &["none", "pulse", "breathe", "heartbeat", "float", "bounce", "wobble", "shake", "flash", "glow", "shine", "underline-sweep"];

/// Efekty tła (`motion.bg`, `BG_TYPES` w `motion.js`).
pub const BG_TYPES: &[&str] = &["none", "shimmer", "pulse", "glow", "scanline"];

/// Rozszerzenia obrazów z assets, które renderer natywny dekoduje (PNG, JPEG, WebP – także animowany).
pub const IMAGE_EXTS: &[&str] = &[".png", ".jpg", ".jpeg", ".webp"];

/// Rozszerzenia plików fontów (font z assets wskazany nazwą pliku).
pub const FONT_EXTS: &[&str] = &[".ttf", ".otf", ".woff", ".woff2"];

/// Tryby tickera rysowane natywnie.
pub const TICKER_MODES: &[&str] = &["crawl", "roll", "wipe", "whip"];

/// Rodziny systemowe, którym w rendererze odpowiada font zastępczy (bez pobierania z Google Fonts).
/// Innych fontów renderer nie ma wbudowanych – rodziny pakietu przychodzą z `/fonts` serwera (albo `--fonts`).
pub const SYSTEM_FAMILIES: [&str; 11] =
    ["Arial", "Helvetica", "Verdana", "Georgia", "Times New Roman", "Courier New", "Tahoma", "Impact", "sans-serif", "serif", "monospace"];

fn ends_with_any(name: &str, exts: &[&str]) -> bool {
    let l = name.to_ascii_lowercase();
    exts.iter().any(|e| l.ends_with(e))
}

/// Czy renderer natywny umie narysować obraz o tej nazwie pliku.
pub fn image_supported(name: &str) -> bool {
    ends_with_any(name, IMAGE_EXTS)
}

/// Czy nazwa wskazuje plik fontu (a nie rodzinę).
pub fn is_font_file(name: &str) -> bool {
    ends_with_any(name, FONT_EXTS)
}

/// Czy tryb tickera jest rysowany natywnie.
pub fn ticker_mode_supported(mode: &str) -> bool {
    TICKER_MODES.contains(&mode)
}

/// Czy rodzina jest systemowa (font zastępczy w rendererze), bez względu na wielkość liter.
pub fn is_system_family(family: &str) -> bool {
    SYSTEM_FAMILIES.iter().any(|f| f.eq_ignore_ascii_case(family))
}

/// Rodzaj braku.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Ruch węzła (`node.motion`); `slot` mówi, która część.
    Motion,
    /// Obraz w formacie spoza `IMAGE_EXTS`.
    Image,
    /// Ticker w trybie spoza `TICKER_MODES`.
    Ticker,
    /// Font wskazany rodziną, której renderer nie zna.
    Font,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Motion => "motion",
            Kind::Image => "image",
            Kind::Ticker => "ticker",
            Kind::Font => "font",
        }
    }
}

/// Jeden powód, dla którego scena pójdzie przez Chromium.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    /// `id` węzła.
    pub node: String,
    /// Nazwa węzła do komunikatów (`name || id`).
    pub label: String,
    pub kind: Kind,
    /// Część ruchu (`in`, `out`, `textIn`, `textOut`, `loop`, `bg`); przy innych rodzajach pusto.
    pub slot: &'static str,
    /// Nazwa presetu / efektu, pliku obrazu, trybu tickera albo rodziny fontu.
    pub arg: String,
}

impl Issue {
    /// `{"node","label","kind","slot","arg"}` – dla strony Artist.
    pub fn to_json(&self) -> Json {
        Json::obj()
            .with("node", self.node.as_str())
            .with("label", self.label.as_str())
            .with("kind", self.kind.as_str())
            .with("slot", self.slot)
            .with("arg", self.arg.as_str())
    }
}

/// Wartość jako tekst, jak `String(v)` w rendererze (`null` → pusto).
fn text_of(v: &Json) -> String {
    match v {
        Json::Str(s) => s.clone(),
        Json::Null => String::new(),
        other => other.dump(),
    }
}

/// Typ presetu (`spec.type`), niepusty.
fn type_of(spec: Option<&Json>) -> Option<&str> {
    spec.and_then(|s| s.str("type")).filter(|t| !t.is_empty())
}

/// Czego z ruchu węzła (`node.motion`) renderer natywny nie narysuje: pary (część, nazwa); puste – wszystko natywnie.
pub fn motion_unsupported(m: &Json) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let mut check = |slot: &'static str, name: Option<&str>, known: &[&[&str]]| {
        if let Some(t) = name.filter(|t| !t.is_empty() && !known.iter().any(|l| l.contains(t))) {
            out.push((slot, t.to_string()));
        }
    };
    for k in ["in", "out"] {
        check(k, type_of(m.get(k)), &[MOTION_TYPES]);
    }
    check("textIn", type_of(m.get("textIn")), &[TEXT_IN_TYPES, TEXT_UNIT_TYPES]);
    check("textOut", type_of(m.get("textOut")), &[TEXT_OUT_TYPES, TEXT_UNIT_TYPES]);
    check("loop", type_of(m.get("loop")), &[LOOP_TYPES]);
    check("bg", m.str("bg"), &[BG_TYPES]);
    out
}

/// Tekstowa właściwość węzła na początku sceny bez pól strony (`propAt(prop, 0, {})` w rendererze):
/// ścieżka animacji, potem `props`, potem wartość domyślna.
fn text_prop(n: &Json, prop: &str, default: &str) -> String {
    let track = n.get("anim").map(|a| a.arr(prop)).unwrap_or(&[]);
    if let (Some(first), Some(last)) = (track.first(), track.last()) {
        let key_t = |k: &Json| k.num("t").unwrap_or(0.0);
        let key_v = |k: &Json| k.get("v").map(text_of).unwrap_or_default();
        if 0.0 <= key_t(first) {
            return key_v(first);
        }
        if 0.0 >= key_t(last) {
            return key_v(last);
        }
        // tekst się nie przenika: do następnego klucza obowiązuje poprzedni
        for pair in track.windows(2) {
            if 0.0 < key_t(&pair[1]) {
                return if key_t(&pair[1]) - key_t(&pair[0]) <= 0.0 { key_v(&pair[1]) } else { key_v(&pair[0]) };
            }
        }
        return key_v(last);
    }
    match n.get("props").and_then(|p| p.get(prop)) {
        Some(v) => text_of(v),
        None => default.to_string(),
    }
}

/// Statyczny przegląd sceny (`show.scenes[]`): co na pewno nie jest obsługiwane natywnie (bez rysowania).
/// `known_family` – czy renderer zna rodzinę fontu (fonty `/fonts` serwera albo `--fonts`); rodziny systemowe
/// i pliki fontów z assets uznaje samo sprawdzenie. Wynik w kolejności drzewa, bez powtórzeń w węźle.
pub fn check_scene(scene: &Json, known_family: &dyn Fn(&str) -> bool) -> Vec<Issue> {
    let mut out = Vec::new();
    walk(scene.arr("nodes"), known_family, &mut out);
    out
}

fn walk(nodes: &[Json], known_family: &dyn Fn(&str) -> bool, out: &mut Vec<Issue>) {
    for n in nodes {
        let id = n.get("id").map(text_of).unwrap_or_default();
        let name = n.get("name").map(text_of).unwrap_or_default();
        let label = if name.is_empty() { id.clone() } else { name };
        let kind = n.get("type").map(text_of).unwrap_or_default();
        let mut add = |kind: Kind, slot: &'static str, arg: String| {
            let issue = Issue { node: id.clone(), label: label.clone(), kind, slot, arg };
            if !out.contains(&issue) {
                out.push(issue);
            }
        };
        if let Some(m) = n.get("motion").filter(|m| m.is_obj()) {
            for (slot, arg) in motion_unsupported(m) {
                add(Kind::Motion, slot, arg);
            }
        }
        match kind.as_str() {
            "image" => {
                let src = text_prop(n, "src", "");
                if !src.is_empty() && !image_supported(&src) {
                    add(Kind::Image, "", src);
                }
            }
            "ticker" => {
                let mode = text_prop(n, "tickerMode", "crawl");
                if !ticker_mode_supported(&mode) {
                    add(Kind::Ticker, "", mode);
                }
            }
            _ => {}
        }
        if matches!(kind.as_str(), "text" | "clock" | "ticker") {
            let font = text_prop(n, "font", "Inter");
            if !is_font_file(&font) && !is_system_family(&font) && !known_family(&font) {
                add(Kind::Font, "", font);
            }
        }
        walk(n.arr("children"), known_family, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Json {
        Json::parse(s).unwrap()
    }

    /// Rodziny z `source/web/fonts` (to, co serwer podaje w `/fonts`).
    fn package_family(f: &str) -> bool {
        ["Inter", "Barlow", "Barlow Condensed", "Bebas Neue", "Montserrat", "Oswald", "Roboto", "Roboto Condensed", "Roboto Mono"]
            .iter()
            .any(|x| x.eq_ignore_ascii_case(f))
    }

    #[test]
    fn examples_go_native() {
        for src in [include_str!("../../../examples/archiwum/INFO24.show.json"), include_str!("../../../examples/archiwum/R7_NEWS.show.json")] {
            let show = p(src);
            assert!(!show.arr("scenes").is_empty());
            for s in show.arr("scenes") {
                assert_eq!(check_scene(s, &package_family), vec![], "{}", s.str("name").unwrap_or(""));
            }
        }
    }

    #[test]
    fn motion_parts() {
        assert!(motion_unsupported(&p(r#"{"in":{"type":"wipe"},"out":{"type":"clip"},"origin":[0,0]}"#)).is_empty());
        assert!(motion_unsupported(&p(
            r#"{"in":{"type":"flip"},"textIn":{"type":"scramble"},"textOut":{"type":"chars-up"},"loop":{"type":"pulse"},"bg":"glow"}"#
        ))
        .is_empty());
        // nazwy spoza list (nowszy pakiet, literówka) i efekt tylko wejściowy przy wyjściu
        let u = motion_unsupported(&p(
            r#"{"in":{"type":"warp"},"textIn":{"type":"hide"},"textOut":{"type":"counter"},"loop":{"type":"spin"},"bg":"fire"}"#
        ));
        assert_eq!(
            u,
            vec![
                ("in", "warp".into()),
                ("textIn", "hide".into()),
                ("textOut", "counter".into()),
                ("loop", "spin".into()),
                ("bg", "fire".into())
            ]
        );
        assert!(motion_unsupported(&p(r#"{"in":{"type":"none"},"loop":{"type":"none"},"bg":"none","textOut":{"type":""}}"#)).is_empty());
    }

    /// Listy zgodne z `web/motion.js`: nowy efekt w przeglądarce bez obsługi natywnej ma być zgłaszany świadomie.
    #[test]
    fn lists_match_motion_js() {
        let js = include_str!("../../web/motion.js");
        let list = |name: &str| -> Vec<String> {
            let from = js.find(&format!("export const {name} = [")).unwrap();
            let body = &js[from..from + js[from..].find("];").unwrap()];
            body.split('\'').skip(1).step_by(2).map(str::to_string).collect()
        };
        let same = |name: &str, known: &[&[&str]]| {
            let (mut a, mut b) = (list(name), known.iter().flat_map(|l| l.iter()).filter(|t| !t.is_empty()).map(|t| t.to_string()).collect::<Vec<_>>());
            a.sort();
            b.sort();
            assert_eq!(a, b, "{name}");
        };
        same("ANIM_TYPES", &[MOTION_TYPES]);
        same("TEXT_IN", &[TEXT_IN_TYPES, TEXT_UNIT_TYPES]);
        same("TEXT_OUT", &[TEXT_OUT_TYPES, TEXT_UNIT_TYPES]);
        same("LOOP_TYPES", &[LOOP_TYPES]);
        same("BG_TYPES", &[BG_TYPES]);
    }

    #[test]
    fn scene_issues_in_tree_order() {
        let scene = p(r#"{"nodes":[
            {"id":"a","name":"Belka","type":"rect","motion":{"in":{"type":"warp"},"out":{"type":"warp"}}},
            {"id":"b","type":"image","props":{"src":"logo.gif"}},
            {"id":"c","type":"image","props":{"src":"Logo.PNG"}},
            {"id":"d","type":"ticker","props":{"tickerMode":"fade","font":"Comic Neue"}},
            {"id":"e","type":"text","props":{"font":"moj.woff2"}},
            {"id":"f","type":"group","children":[
                {"id":"g","type":"clock","anim":{"font":[{"t":0,"v":"Papyrus"},{"t":1,"v":"Inter"}]}},
                {"id":"h","type":"text","props":{"font":"arial"}},
                {"id":"i","type":"text"}]},
            {"id":"l","type":"ticker"}
        ]}"#);
        let got: Vec<(String, &str, &str, String)> =
            check_scene(&scene, &package_family).into_iter().map(|i| (i.label, i.kind.as_str(), i.slot, i.arg)).collect();
        let want = [
            ("Belka", "motion", "in", "warp"),
            ("Belka", "motion", "out", "warp"),
            ("b", "image", "", "logo.gif"),
            ("d", "ticker", "", "fade"),
            ("d", "font", "", "Comic Neue"),
            ("g", "font", "", "Papyrus"),
        ];
        assert_eq!(got, want.map(|(l, k, s, a)| (l.to_string(), k, s, a.to_string())));
        // bez fontów pakietu: Inter (domyślny) też jest brakiem
        assert!(check_scene(&scene, &|_| false).iter().any(|i| i.node == "i" && i.kind == Kind::Font && i.arg == "Inter"));
    }

    #[test]
    fn text_prop_follows_track_then_props_then_default() {
        let n = p(r#"{"props":{"font":"A"},"anim":{"font":[{"t":-2,"v":"B"},{"t":-1,"v":"C"},{"t":3,"v":"D"}]}}"#);
        assert_eq!(text_prop(&n, "font", "Inter"), "C");
        assert_eq!(text_prop(&p(r#"{"props":{"font":"A"}}"#), "font", "Inter"), "A");
        assert_eq!(text_prop(&p(r#"{"props":{"font":null}}"#), "font", "Inter"), "");
        assert_eq!(text_prop(&p("{}"), "font", "Inter"), "Inter");
        assert_eq!(text_prop(&p(r#"{"props":{"src":12}}"#), "src", ""), "12");
    }

    #[test]
    fn issue_json() {
        let i = Issue { node: "n1".into(), label: "Tytuł".into(), kind: Kind::Motion, slot: "in", arg: "flip".into() };
        assert_eq!(i.to_json().dump(), r#"{"node":"n1","label":"Tytuł","kind":"motion","slot":"in","arg":"flip"}"#);
    }

    #[test]
    fn names() {
        assert!(image_supported("Logo.PNG") && image_supported("a.WEBP") && !image_supported("a.gif"));
        assert!(is_font_file("x.WOFF2") && !is_font_file("Inter"));
        assert!(is_system_family("times new roman") && !is_system_family("Inter"));
        assert!(ticker_mode_supported("whip") && !ticker_mode_supported("slots"));
    }
}

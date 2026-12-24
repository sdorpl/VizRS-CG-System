//! Treść węzłów tekstowych i zegara (`text_content`): wartość pola, formatowanie, układ, dopasowanie.

use super::*;
use crate::fx::{TextFx, Units};
use crate::text::{Decor, Line, Plan, Run};

/// Tekst podzielony na jednostki efektu (`splitText` w `renderer.js`), ułożony raz na treść i podział.
pub(super) struct FxText {
    key: String,
    units: Units,
    layout: Layout,
    rows: Vec<FxRow>,
    /// Liczba jednostek (przy `lines-*` – wierszy, a pudełkami są słowa).
    count: usize,
}

/// Wiersz: ściśnięcie poziome z jego osią, ozdoby (stoją w miejscu) i pudełka jednostek.
struct FxRow {
    x: f32,
    sx: f32,
    ox: f32,
    decor: Option<Arc<TextBlock>>,
    boxes: Vec<FxBox>,
}

struct FxBox {
    unit: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    size: f32,
    color: Option<Color>,
    block: Arc<TextBlock>,
}

/// Skrót zawartości bloku: te same litery w tym samym układzie = ten sam raster (szyfrowanie, kolejne klatki).
fn run_key(run: &Run, baseline: f32) -> u64 {
    let mut h = DefaultHasher::new();
    let put = |v: f32, h: &mut DefaultHasher| v.to_bits().hash(h);
    put(baseline, &mut h);
    for g in &run.glyphs {
        (g.face, g.id, g.fake_bold, g.fake_italic).hash(&mut h);
        for v in [g.x, g.dy, g.size].into_iter().chain(g.color.into_iter().flatten()) {
            put(v, &mut h);
        }
    }
    for d in &run.decor {
        let (kind, v, c) = match d {
            Decor::Mark { x0, x1, top, bottom, radius, color } => (0u8, [*x0, *x1, *top, *bottom, *radius], Some(*color)),
            Decor::Underline { x0, x1, y, th, color } => (1u8, [*x0, *x1, *y, *th, 0.0], *color),
        };
        kind.hash(&mut h);
        for v in v.into_iter().chain(c.into_iter().flatten()) {
            put(v, &mut h);
        }
    }
    h.finish()
}

impl FxText {
    fn new(key: String, units: Units, layout: Layout, lh: f32) -> FxText {
        let mut rows = Vec::new();
        let (mut n, mut tops) = (0usize, Vec::<f32>::new());
        for l in &layout.lines {
            let mut boxes = Vec::new();
            for u in &l.run.units {
                let (above, h) = text::unit_box(u, lh);
                let mut run = Run { size: u.size, ascent: u.ascent, descent: u.descent, width: u.x1 - u.x0, ..Run::default() };
                run.glyphs.extend(l.run.glyphs[u.glyphs.clone()].iter().map(|g| text::Glyph { x: g.x - u.x0, ..g.clone() }));
                let block = TextBlock {
                    key: run_key(&run, above),
                    lines: vec![Line { run, x: 0.0, baseline: above, sx: 1.0, ox: 0.0 }],
                    span: [0.0, 0.0, u.x1 - u.x0, h],
                };
                let y = l.baseline - above;
                let unit = if units == Units::Lines {
                    // wiersze: słowa o tej samej górnej krawędzi (różnica do 4 px)
                    let top = y.round();
                    tops.iter().position(|t| (t - top).abs() < 4.0).unwrap_or_else(|| {
                        tops.push(top);
                        tops.len() - 1
                    })
                } else {
                    n += 1;
                    n - 1
                };
                boxes.push(FxBox { unit, x: l.x + u.x0, y, w: u.x1 - u.x0, h, size: u.size, color: u.color, block: Arc::new(block) });
            }
            // tło wyróżnień i podkreślenia odstępów nie należą do jednostek
            let decor = (!l.run.decor.is_empty()).then(|| {
                let run = Run { glyphs: Vec::new(), units: Vec::new(), ..l.run.clone() };
                let key = run_key(&run, l.baseline);
                Arc::new(TextBlock { key, lines: vec![Line { run, sx: 1.0, ..l.clone() }], span: [0.0; 4] })
            });
            rows.push(FxRow { x: l.x, sx: l.sx, ox: l.ox, decor, boxes });
        }
        if units == Units::Lines {
            // kolejność wierszy z góry na dół
            let mut order: Vec<usize> = (0..tops.len()).collect();
            order.sort_by(|a, b| tops[*a].total_cmp(&tops[*b]));
            for b in rows.iter_mut().flat_map(|r| &mut r.boxes) {
                b.unit = order.iter().position(|o| *o == b.unit).unwrap_or(0);
            }
            n = tops.len();
        }
        FxText { key, units, layout, rows, count: n }
    }
}

/// Treść zmieniona przez efekt: licznik (pierwsza liczba) albo szyfrowanie (znaki jeszcze niegotowe).
fn fx_edit<'a>(fx: &'a TextFx, count: usize) -> Box<dyn FnMut(&str) -> String + 'a> {
    match fx.kind() {
        "counter" if !fx.out => {
            let k = fx::count_progress(fx.spec, fx.t);
            let mut done = false;
            Box::new(move |t: &str| {
                text::map_plain(t, &mut |p| {
                    if done || !p.bytes().any(|b| b.is_ascii_digit()) {
                        return p.to_string();
                    }
                    done = true;
                    fx::counter_text(p, k)
                })
            })
        }
        "scramble" if !fx.out => {
            let mut i = 0usize;
            Box::new(move |t: &str| {
                text::map_plain(t, &mut |p| {
                    let mut out = String::new();
                    for (tok, space) in text::tokens(p) {
                        if space {
                            out.push_str(tok);
                            continue;
                        }
                        for g in text::graphemes(tok) {
                            if fx::content_done(fx.spec, i, count, fx.t) {
                                out.push_str(g);
                            } else {
                                out.push(fx::scramble_char(i, fx.t));
                            }
                            i += 1;
                        }
                    }
                    out
                })
            })
        }
        _ => Box::new(str::to_string),
    }
}

/// Stan jednostki na elemencie `d`: przesunięcie i skala wokół `(ox, oy)`, krycie, rozmycie, przycięcie.
fn unit_style(d: &mut DNode, u: &fx::Unit, (ox, oy): (f32, f32), base: Transform) {
    let mv = Transform::from_translate(ox + u.dx as f32, oy + u.dy as f32);
    let sc = Transform::from_scale(u.scale as f32, u.scale as f32);
    d.m = mul(d.m, mul(mul(mul(mv, sc), base), Transform::from_translate(-ox, -oy)));
    d.moved = u.dx != 0.0 || u.dy != 0.0 || u.scale != 1.0 || base != Transform::identity();
    d.opacity = u.opacity.clamp(0.0, 1.0) as f32;
    d.clip = u.clip.map(|c| c.map(|v| (v * 100.0) as f32));
    d.blur = if u.blur > 0.05 { u.blur as f32 } else { 0.0 };
}

impl Player {
    pub(super) fn text_content(&mut self, i: usize, node: &Node, clk: Clock, res: &Resources, epoch: u64) {
        let mut text = if node.kind == "clock" {
            self.live = true;
            let mode = self.txt(i, "mode");
            let el_s = (clk.now - self.wall_start) / 1000.0;
            let tz = self.txt(i, "tz");
            let secs = match mode.as_str() {
                "up" => el_s,
                "down" => f64::from(self.num(i, "seconds")) - el_s,
                "target" => {
                    let tg = clock::zone_time(&self.txt(i, "target"), &tz);
                    if tg.is_nan() {
                        0.0
                    } else {
                        (tg - clk.wall) / 1000.0
                    }
                }
                _ => 0.0,
            };
            let fmt = self.txt(i, "format");
            clock::fmt_clock(if fmt.is_empty() { "HH:mm:ss" } else { &fmt }, &mode, secs, &tz, clk.wall)
        } else {
            self.txt(i, "text")
        };
        self.states[i].cy_op = 1.0;
        let cyc = if node.kind == "text" { self.num(i, "cycle") } else { 0.0 };
        if cyc > 0.0 && text.contains('\n') {
            self.live = true;
            let lines: Vec<&str> = text.split('\n').filter(|l| !l.trim().is_empty()).collect();
            let el_s = (clk.now - self.wall_start) / 1000.0;
            let cyc = f64::from(cyc);
            let pick = if lines.is_empty() { "" } else { lines[(el_s / cyc).floor() as usize % lines.len()] };
            text = pick.to_string();
            let ph = el_s % cyc;
            let f = (cyc / 4.0).min(0.35);
            self.states[i].cy_op = (ph / f).min((cyc - ph) / f).clamp(0.0, 1.0) as f32;
        }
        if truthy(&self.prop(i, "upper")) {
            text = text.to_uppercase();
        }
        let font = self.txt(i, "font");
        // font z assets jeszcze się wczytuje: tekstu nie ma (`font-display: block`); font spoza wbudowanych –
        // zastępczy z łańcucha (jak Chromium bez Google Fonts), zgłoszony w `issues`
        if !self.font_ok(i, &font, res) && crate::font::is_font_file(&font) {
            return;
        }
        let size = self.num(i, "size");
        let pad_x = self.num(i, "padX");
        let w = self.states[i].w;
        let h = self.states[i].h;
        let align = self.txt(i, "align");
        let valign = self.txt(i, "valign");
        let fit_mode = self.txt(i, "textFit");
        let max_lines = self.num(i, "maxLines");
        let lh = self.num(i, "lineHeight");
        let sq_min = self.num(i, "squeezeMin");
        let line_break = self.txt(i, "lineBreak");
        let fill_sq = self.num(i, "fillSqueeze");
        let mut style = self.style(i, size, true);
        style.hl = Some((
            crate::text::css_color(&self.txt(i, "hlColor")).unwrap_or([0.0; 4]),
            crate::text::css_color(&self.txt(i, "hlText")).unwrap_or([1.0; 4]),
        ));
        let fo = Fit {
            avail: w - 2.0 * pad_x,
            size,
            max_lines,
            mode: &fit_mode,
            align: &align,
            line_height: lh,
            min_squeeze: sq_min,
            line_break: &line_break,
            fill_squeeze: fill_sq,
        };
        let key = format!("{text}|{style:?}|{fit_mode}|{max_lines}|{sq_min}|{line_break}|{fill_sq}|{w}|{pad_x}|{lh}|{align}|{epoch}");
        if self.states[i].key != key || self.states[i].layout.is_none() {
            let db = res.fonts.read().unwrap_or_else(|e| e.into_inner());
            let layout = if fit_mode == "squeeze-lines" || fit_mode == "squeeze-each" {
                text::fit_lines(&db, &style, &text, &fo)
            } else {
                text::fit_text(&db, &style, &text, &fo)
            };
            drop(db);
            // Blink: element z przekształceniem innym niż przesunięcie (tu `scaleX`) ma położenie zaokrąglone do piksela –
            // w `fitLines` każdy ściśnięty wiersz osobno (jego lewa krawędź w układzie pola)
            let x0 = span_x(&layout, pad_x, w, &align);
            let mut lines = layout.lines.clone();
            if layout.per_line {
                for l in lines.iter_mut().filter(|l| l.sx < 0.999) {
                    let d = (x0 + l.x).round() - (x0 + l.x);
                    l.x += d;
                    l.ox += d;
                }
            }
            let st = &mut self.states[i];
            st.mw = Some(layout.w);
            st.mh = Some(layout.h);
            // obrys elementu tekstu: ściśnięcie całego elementu (`scaleX`) wokół osi wg wyrównania, jak w renderer.js
            let sx0 = if layout.per_line { 1.0 } else { layout.lines.first().map_or(1.0, |l| l.sx) };
            let l0 = match align.as_str() {
                "right" => layout.span_w * (1.0 - sx0),
                "center" => layout.span_w * (1.0 - sx0) / 2.0,
                _ => 0.0,
            };
            let span = [l0, 0.0, l0 + layout.span_w * sx0, layout.span_h];
            st.block = Some(Arc::new(TextBlock { key: hash_str(&[&key]), lines, span }));
            if std::env::var_os("VIZRS_RENDER_LAYOUT").is_some() {
                // diagnostyka zgodności z Chromium: rozmiar fontu, ściśnięcie i wymiary elementu tekstu
                let lines: Vec<String> =
                    layout.lines.iter().map(|l| format!("{:.4}px sx {:.6} w {:.0}", l.run.size, l.sx, l.run.offset_width())).collect();
                eprintln!("layout {}: span {}x{} {:?}", self.nodes[i].label(), layout.span_w, layout.span_h, lines);
            }
            st.layout = Some(Arc::new(layout));
            st.key = key;
        }
        let Some(layout) = self.states[i].layout.clone() else { return };
        let Some(block) = self.states[i].block.clone() else { return };
        let Some(col) = color(&self.txt(i, "color")) else { return };
        let sh = self.num(i, "shadow");
        let shadow = (sh > 0.0).then(|| ((sh / 4.0).max(1.0), sh / 2.0, [0.0, 0.0, 0.0, 0.65]));
        let place = |l: &Layout| {
            let y = match valign.as_str() {
                "top" => 0.0,
                "bottom" => h - l.span_h,
                _ => (h - l.span_h) / 2.0,
            };
            // ściśnięty element tekstu (`scaleX`): położenie do pełnego piksela, jak w Blink
            let (x, squeezed) = (span_x(l, pad_x, w, &align), !l.per_line && l.lines.first().is_some_and(|l| l.sx < 0.999));
            if squeezed {
                (x.round(), y.round())
            } else {
                (x, y)
            }
        };
        let effect = node.motion.as_ref().and_then(|m| fx::text_fx_at(m, self.t, self.out_start, self.states[i].shift));
        if let Some(e) = effect {
            let units = Units::of(e.kind());
            // inny podział niż w poprzedniej klatce (znaki przy IN, słowa przy OUT): przeglądarka pokazuje najpierw zwykły układ
            if self.states[i].fx.as_ref().is_some_and(|f| f.units != units) {
                self.states[i].fx = None;
            } else {
                style.split = units.split();
                let base_key = format!("{:?}|{}", style.split, self.states[i].key);
                let count = text::graphemes_in(&text);
                // klucz z treścią po zmianie: licznik i szyfrowanie układają tekst od nowa
                let edited = match &layout.plan {
                    Plan::Block { .. } => vec![fx_edit(&e, count)(&text)],
                    Plan::Lines(l) => {
                        let mut edit = fx_edit(&e, count);
                        l.iter().map(|x| edit(&x.0)).collect()
                    }
                };
                let fx_key = format!("{base_key}|{edited:?}");
                if self.states[i].fx.as_ref().is_none_or(|f| f.key != fx_key) {
                    let db = res.fonts.read().unwrap_or_else(|e| e.into_inner());
                    let mut next = edited.into_iter();
                    let l = text::relayout(&db, &style, &text, &fo, &layout.plan, &mut |_| next.next().unwrap_or_default());
                    drop(db);
                    self.states[i].fx = Some(FxText::new(fx_key, units, l, lh));
                }
                if let Some(f) = self.states[i].fx.take() {
                    let at = place(&f.layout);
                    let extra =
                        if units == Units::Whole { whole_fx(&f, &e, at, &align, col, shadow) } else { units_fx(&f, &e, at, col, shadow) };
                    self.states[i].extra = vec![extra];
                    self.states[i].fx = Some(f);
                }
                return;
            }
        } else {
            self.states[i].fx = None;
        }
        // flex: wyrównanie elementu tekstu w polu (z marginesem X), w pionie wg `valign`
        let (x, y) = place(&layout);
        self.states[i].content = vec![Paint::Text { block, color: col, shadow, x, y, snap: 0.0 }];
    }
}

/// Efekt na całym tekście: element tekstu z przekształceniem przed swoim ściśnięciem (`scaleX`).
fn whole_fx(f: &FxText, e: &TextFx, (x, y): (f32, f32), align: &str, color: Color, shadow: Option<(f32, f32, Color)>) -> DNode {
    let l = &f.layout;
    let (w, h) = (l.span_w, l.span_h);
    let mut d = DNode::new(Transform::from_translate(x, y), w, h);
    let mut lines = l.lines.clone();
    // `fitText`: ściśnięcie całego elementu wokół osi wg wyrównania; `fitLines`: wiersze ściśnięte osobno
    let sx = if l.per_line { 1.0 } else { lines.first().map_or(1.0, |l| l.sx) };
    let ox = match align {
        _ if l.per_line => w / 2.0,
        "right" => w,
        "center" => w / 2.0,
        _ => 0.0,
    };
    if !l.per_line {
        lines.iter_mut().for_each(|l| l.sx = 1.0);
    }
    let block = Arc::new(TextBlock { key: hash_str(&["fx", &f.key]), lines, span: [0.0, 0.0, w, h] });
    let sx = if sx < 0.999 { sx } else { 1.0 };
    unit_style(&mut d, &e.unit(0, 1), (ox, h / 2.0), Transform::from_scale(sx, 1.0));
    d.paints.push(Paint::Text { block, color, shadow, x: 0.0, y: 0.0, snap: 0.0 });
    d
}

/// Efekt na słowach, znakach albo wierszach: każde pudełko z własnym stanem (skala wokół jego środka).
fn units_fx(f: &FxText, e: &TextFx, (x, y): (f32, f32), color: Color, shadow: Option<(f32, f32, Color)>) -> DNode {
    let (w, h) = (f.layout.span_w, f.layout.span_h);
    let mut root = DNode::new(Transform::from_translate(x, y), w, h);
    let blink_on = (e.t * 2.5).floor() as i64 % 2 == 0 || e.t < crate::motion::spec_dur(e.spec) + 0.4;
    let caret = (e.kind() == "typewriter-caret" && blink_on).then(|| (0..f.count).rev().find(|&i| !e.unit(i, f.count).hidden)).flatten();
    for row in &f.rows {
        let squeeze = Transform::from_row(if row.sx < 0.999 { row.sx } else { 1.0 }, 0.0, 0.0, 1.0, 0.0, 0.0);
        let about = |ox: f32| mul(mul(Transform::from_translate(ox, 0.0), squeeze), Transform::from_translate(-ox, 0.0));
        let mut line = DNode::new(about(row.ox), w, h);
        line.moved = row.sx < 0.999;
        if f.layout.per_line && line.moved {
            // ściśnięty wiersz: położenie do pełnego piksela, jak w zwykłym układzie
            line.m = line.m.post_translate((x + row.x).round() - (x + row.x), 0.0);
        }
        if let Some(b) = &row.decor {
            line.paints.push(Paint::Text { block: Arc::clone(b), color, shadow, x: 0.0, y: 0.0, snap: 0.0 });
        }
        for b in &row.boxes {
            let u = e.unit(b.unit, f.count);
            if u.hidden || u.opacity <= 0.001 {
                continue;
            }
            let mut d = DNode::new(Transform::from_translate(b.x, b.y), b.w, b.h);
            unit_style(&mut d, &u, (b.w / 2.0, b.h / 2.0), Transform::identity());
            if caret == Some(b.unit) {
                // kursor: cień pudełka znaku przesunięty o 0,07 em w prawo – widać pasek za znakiem
                let bar = Paint::Rect {
                    x: b.w,
                    y: 0.0,
                    w: 0.07 * b.size,
                    h: b.h,
                    radius: Radius::Px(0.0),
                    skew: 0.0,
                    fill: Fill::Solid(b.color.unwrap_or(color)),
                };
                d.paints.push(bar);
            }
            d.paints.push(Paint::Text { block: Arc::clone(&b.block), color, shadow, x: 0.0, y: 0.0, snap: 0.0 });
            line.children.push(d);
        }
        root.children.push(line);
    }
    root
}

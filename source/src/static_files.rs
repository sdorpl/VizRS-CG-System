//! Pliki statyczne: UI wbudowane w binarkę (`include_str!`, tablica `STATIC`), fonty offline
//! i zasoby z katalogu danych (`/assets/*`).

use crate::config::Config;
use crate::engine::Engine;
use crate::fonts;
use crate::http::{Request, Response};

pub(crate) struct Static {
    path: &'static str,
    ctype: &'static str,
    body: &'static str,
}

pub(crate) const STATIC: &[Static] = &[
    Static { path: "/", ctype: "text/html; charset=utf-8", body: include_str!("../web/index.html") },
    Static { path: "/artist", ctype: "text/html; charset=utf-8", body: include_str!("../web/artist.html") },
    Static { path: "/trio", ctype: "text/html; charset=utf-8", body: include_str!("../web/trio.html") },
    Static { path: "/trio/core.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/core.js") },
    Static { path: "/trio/pages.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/pages.js") },
    Static { path: "/trio/preview.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/preview.js") },
    Static { path: "/trio/fields.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/fields.js") },
    Static { path: "/trio/onair.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/onair.js") },
    Static { path: "/trio/rundown.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/rundown.js") },
    Static { path: "/trio/system.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/system.js") },
    Static { path: "/trio/mobile.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/mobile.js") },
    Static { path: "/trio/main.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio/main.js") },
    Static { path: "/trio.webmanifest", ctype: "application/manifest+json; charset=utf-8", body: include_str!("../web/trio.webmanifest") },
    Static { path: "/trio-sw.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/trio-sw.js") },
    Static { path: "/trio-icon.svg", ctype: "image/svg+xml", body: include_str!("../web/trio-icon.svg") },
    Static { path: "/output", ctype: "text/html; charset=utf-8", body: include_str!("../web/output.html") },
    Static { path: "/output.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/output.js") },
    Static { path: "/artist.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/artist.js") },
    Static { path: "/index.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/index.js") },
    Static { path: "/ui-kit", ctype: "text/html; charset=utf-8", body: include_str!("../web/ui-kit.html") },
    Static { path: "/ui-kit.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/ui-kit.js") },
    Static { path: "/login.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/login.js") },
    Static { path: "/i18n.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/i18n.js") },
    Static { path: "/i18n-en.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/i18n-en.js") },
    Static { path: "/native-class.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/native-class.js") },
    Static { path: "/renderer.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/renderer.js") },
    Static { path: "/richtext.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/richtext.js") },
    Static { path: "/cgpack.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/cgpack.js") },
    Static { path: "/pack-ui.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/pack-ui.js") },
    Static { path: "/motion.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/motion.js") },
    Static { path: "/text-model.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/text-model.js") },
    Static { path: "/qr.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/qr.js") },
    Static { path: "/dom.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/dom.js") },
    Static { path: "/field-rules.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/field-rules.js") },
    Static { path: "/ticker-model.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/ticker-model.js") },
    Static { path: "/ticker-items.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/ticker-items.js") },
    Static { path: "/native.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/native.js") },
    Static { path: "/dialogs.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/dialogs.js") },
    Static { path: "/toast.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/toast.js") },
    Static { path: "/menu.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/menu.js") },
    Static { path: "/color-picker.js", ctype: "text/javascript; charset=utf-8", body: include_str!("../web/color-picker.js") },
    Static { path: "/ui.css", ctype: "text/css; charset=utf-8", body: include_str!("../web/ui.css") },
    Static { path: "/ui-frozen.css", ctype: "text/css; charset=utf-8", body: include_str!("../web/ui-frozen.css") },
    Static { path: "/vizrs-ui.css", ctype: "text/css; charset=utf-8", body: include_str!("../web/vizrs-ui.css") },
];

/// CSP stron UI (Trio, `/output`, `/artist`, strona startowa, logowanie, wzorzec UI `/ui-kit`): skrypty tylko z plików serwera –
/// bez skryptów inline, `eval` i obcych skryptów. Style inline zostają (sceny i edytor ustawiają `style`),
/// obrazy i wideo scen mogą być z dowolnego adresu (`src` z `http(s):`), fonty Google z `renderer.js`.
/// `ipc:` i `ipc.localhost` – most okna natywnego (Tauri). Bez `frame-ancestors`: `/output` osadza panel
/// VizRS CG Playout i podgląd Trio.
pub(crate) const PAGE_CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline' https://fonts.googleapis.com; \
font-src 'self' data: https://fonts.gstatic.com; img-src * data: blob:; media-src * data: blob:; \
connect-src 'self' data: blob: ipc: http://ipc.localhost; worker-src 'self'; manifest-src 'self'; frame-src 'self'; \
object-src 'none'; base-uri 'self'; form-action 'self'";

/// Odpowiedź z treścią strony albo pliku: strony HTML dostają [`PAGE_CSP`].
fn page(ctype: &'static str, body: impl Into<Vec<u8>>) -> Response {
    let r = Response::new(200, ctype, body);
    if ctype.starts_with("text/html") { r.header("Content-Security-Policy", PAGE_CSP) } else { r }
}

/// Ikona dla ekranu początkowego iOS, który nie przyjmuje SVG.
pub(crate) const TRIO_ICON_PNG: &[u8] = include_bytes!("../web/trio-icon.png");
/// Ekran logowania `/trio`: aplikacja z ikony telefonu nie ma jak dostać `?token=`.
pub(crate) const LOGIN: &str = include_str!("../web/login.html");

/// Odpowiedź na GET pliku statycznego albo `None`, gdy ścieżka nie jest plikiem statycznym.
pub(crate) fn serve(req: &Request, s: &[&str], engine: &Engine, cfg: &Config) -> Option<Response> {
    if req.path == "/trio-icon.png" {
        return Some(Response::new(200, "image/png", TRIO_ICON_PNG).header("Cache-Control", "max-age=86400"));
    }
    let p = req.path.trim_end_matches(".html");
    let p = if p.is_empty() { "/" } else { p };
    if let Some(st) = STATIC.iter().find(|st| st.path == p) {
        if let Some(dir) = &cfg.web_dir {
            let file = if st.path == "/" { "index.html".to_string() } else {
                let f = st.path.trim_start_matches('/');
                if f.contains('.') { f.to_string() } else { format!("{f}.html") }
            };
            if let Ok(b) = std::fs::read(dir.join(file)) {
                return Some(page(st.ctype, b));
            }
        }
        return Some(page(st.ctype, st.body));
    }
    if s.len() == 2 && s[0] == "fonts" {
        if s[1] == "fonts.css" {
            return Some(Response::new(200, "text/css; charset=utf-8", fonts::css()).header("Cache-Control", "max-age=3600"));
        }
        return Some(match fonts::find(s[1]) {
            Some(f) => Response::new(200, "font/woff2", f.data).header("Cache-Control", "max-age=86400"),
            None => Response::err(404, "brak fontu"),
        });
    }
    if s.len() == 2 && s[0] == "assets" {
        if let Some(n) = safe_name(s[1]) {
            if let Ok(b) = std::fs::read(engine.data_dir.join("assets").join(&n)) {
                return Some(
                    Response::new(200, mime(&n), b)
                        .header("Cache-Control", "max-age=60")
                        .header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox"),
                );
            }
        }
        return Some(Response::err(404, "brak pliku"));
    }
    if req.path == "/favicon.ico" {
        return Some(Response::new(204, "text/plain", ""));
    }
    None
}

fn mime(name: &str) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "json" => "application/json",
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        _ => "application/octet-stream",
    }
}

pub(crate) fn safe_name(name: &str) -> Option<String> {
    let n: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let n = n.trim_start_matches('.').to_string();
    if n.is_empty() || n.len() > 120 { None } else { Some(n) }
}

#[cfg(test)]
mod csp_tests {
    use super::*;

    /// Każdy `<script>` stron ma `src` – CSP (`script-src 'self'`) i tak zatrzymałby skrypt inline.
    #[test]
    fn pages_have_no_inline_scripts_or_handlers() {
        let pages = STATIC.iter().filter(|s| s.ctype.starts_with("text/html")).map(|s| (s.path, s.body));
        for (path, body) in pages.chain([("login", LOGIN)]) {
            for tag in body.split("<script").skip(1) {
                let open = &tag[..tag.find('>').unwrap_or(tag.len())];
                assert!(open.contains("src="), "{path}: skrypt inline");
            }
            let lower = body.to_ascii_lowercase();
            for ev in [" onclick=", " onload=", " onerror=", " oninput=", " onchange=", " onsubmit=", "javascript:"] {
                assert!(!lower.contains(ev), "{path}: {ev}");
            }
        }
    }

    #[test]
    fn pages_get_csp_files_do_not() {
        let csp = |r: &Response| r.extra.iter().any(|(k, v)| k == "Content-Security-Policy" && v == PAGE_CSP);
        assert!(csp(&page("text/html; charset=utf-8", "x")));
        assert!(!csp(&page("text/javascript; charset=utf-8", "x")));
        assert!(PAGE_CSP.contains("script-src 'self';") && !PAGE_CSP.contains("'unsafe-eval'"));
    }
}

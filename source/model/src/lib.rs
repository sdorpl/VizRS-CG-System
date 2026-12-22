//! `vizrs-model` – format show VizRS bez zależności: JSON (`json`), walidacja show przed zapisem i na antenie
//! (`validate`), model tekstu tickera (`ticker`, odpowiednik `web/ticker-model.js`) oraz sprawdzenie „pójdzie natywnie?”
//! (`native` – czego renderer `vizrs-render` nie narysuje) i skrót treści zasobów (`sha256`).
//!
//! Serwer `vizrs` jest właścicielem formatu show i korzysta z tego crate'u (plan wydzielenia Artist, A1);
//! VizRS CG Artist może sprawdzać show tą samą walidacją (zależność git z tagiem CG System).

pub mod json;
pub mod native;
pub mod sha256;
pub mod ticker;
pub mod validate;

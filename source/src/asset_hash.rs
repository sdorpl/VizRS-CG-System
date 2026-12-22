//! Skróty SHA-256 zasobów (`GET /api/assets?hash=1`): klient wysyłający sceny (VizRS CG Artist) poznaje, że plik
//! o tej samej nazwie ma inną treść, bez pobierania go. Liczone przy pierwszym pytaniu i zapamiętane do zmiany
//! pliku (rozmiar albo czas modyfikacji); bez `hash=1` lista zasobów niczego nie czyta z dysku.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

type Known = HashMap<PathBuf, (u64, Option<SystemTime>, String)>;
static KNOWN: Mutex<Option<Known>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Known) -> T) -> T {
    let mut g = KNOWN.lock().unwrap_or_else(|p| p.into_inner());
    f(g.get_or_insert_with(HashMap::new))
}

/// Rozmiar i skrót pliku; `None` – nie ma go albo nie da się odczytać.
pub fn of(path: &Path) -> Option<(u64, String)> {
    let m = std::fs::metadata(path).ok().filter(|m| m.is_file())?;
    let (len, time) = (m.len(), m.modified().ok());
    if let Some(h) = with(|k| k.get(path).filter(|(l, t, _)| *l == len && *t == time).map(|(_, _, h)| h.clone())) {
        return Some((len, h));
    }
    // czytanie i liczenie bez blokady – inne żądania nie czekają
    let data = std::fs::read(path).ok()?;
    let hash = vizrs_model::sha256::hex_of(&data);
    with(|k| k.insert(path.to_path_buf(), (len, time, hash.clone())));
    Some((data.len() as u64, hash))
}

/// Plik zapisany albo usunięty – skrót do policzenia od nowa.
pub fn forget(path: &Path) {
    with(|k| k.remove(path));
}

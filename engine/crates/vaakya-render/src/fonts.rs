//! Font pack: manifest loading, family/weight lookup, per-script fallback, coverage (tofu) checks, search.
//!
//! The pack lives in `fonts/` at the repo root (env `VAAKYA_FONTS_DIR` overrides): one folder per family
//! with its licence file, plus `manifest.json` (launch set) / `manifest.full.json` (every vetted candidate).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontFile {
    pub file: String,
    pub weight: u16,
    pub style: String,
    #[serde(default)]
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FamilyEntry {
    pub id: String,
    pub family: String,
    pub group: String,
    pub category: String,
    #[serde(default)]
    pub designer: String,
    pub licence: String,
    pub licence_file: String,
    pub scripts: Vec<String>,
    pub variable: bool,
    pub weight_range: Vec<u16>,
    pub files: Vec<FontFile>,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub families: Vec<FamilyEntry>,
}

#[derive(Debug, thiserror::Error)]
pub enum FontError {
    #[error("font manifest: {0}")]
    Manifest(String),
    #[error("font {0:?} not in pack")]
    Missing(String),
    #[error("io {0}: {1}")]
    Io(String, std::io::Error),
    #[error("font file {0} is not a valid font")]
    Parse(String),
}

/// Script of a piece of text, by Unicode block of its first strong character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Script {
    Latin,
    Devanagari,
    Bengali,
    Gurmukhi,
    Gujarati,
    Odia,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
    Arabic,
    Other,
}

impl Script {
    pub fn of_char(c: char) -> Option<Script> {
        let u = c as u32;
        Some(match u {
            0x0041..=0x005A | 0x0061..=0x007A | 0x00C0..=0x024F | 0x1E00..=0x1EFF => Script::Latin,
            0x0900..=0x097F | 0xA8E0..=0xA8FF => Script::Devanagari,
            0x0980..=0x09FF => Script::Bengali,
            0x0A00..=0x0A7F => Script::Gurmukhi,
            0x0A80..=0x0AFF => Script::Gujarati,
            0x0B00..=0x0B7F => Script::Odia,
            0x0B80..=0x0BFF => Script::Tamil,
            0x0C00..=0x0C7F => Script::Telugu,
            0x0C80..=0x0CFF => Script::Kannada,
            0x0D00..=0x0D7F => Script::Malayalam,
            0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => Script::Arabic,
            _ => return None,
        })
    }

    pub fn detect(text: &str) -> Script {
        text.chars()
            .find_map(Script::of_char)
            .unwrap_or(Script::Latin)
    }

    pub fn manifest_name(self) -> &'static str {
        match self {
            Script::Latin => "Latin",
            Script::Devanagari => "Devanagari",
            Script::Bengali => "Bengali",
            Script::Gurmukhi => "Gurmukhi",
            Script::Gujarati => "Gujarati",
            Script::Odia => "Odia",
            Script::Tamil => "Tamil",
            Script::Telugu => "Telugu",
            Script::Kannada => "Kannada",
            Script::Malayalam => "Malayalam",
            Script::Arabic => "Arabic",
            Script::Other => "Other",
        }
    }

    /// Last-resort Noto family per script (always in the launch set).
    pub fn noto(self) -> &'static str {
        match self {
            Script::Devanagari => "Noto Sans Devanagari",
            Script::Bengali => "Noto Sans Bengali",
            Script::Gurmukhi => "Noto Sans Gurmukhi",
            Script::Gujarati => "Noto Sans Gujarati",
            Script::Odia => "Noto Sans Oriya",
            Script::Tamil => "Noto Sans Tamil",
            Script::Telugu => "Noto Sans Telugu",
            Script::Kannada => "Noto Sans Kannada",
            Script::Malayalam => "Noto Sans Malayalam",
            Script::Arabic => "Noto Naskh Arabic",
            Script::Latin | Script::Other => "Noto Sans",
        }
    }

    /// Bold display fallback per script (keeps heavy styles heavy in native script).
    pub fn display(self) -> &'static str {
        match self {
            Script::Devanagari => "Baloo 2",
            Script::Bengali => "Baloo Da 2",
            Script::Gurmukhi => "Baloo Paaji 2",
            Script::Gujarati => "Baloo Bhai 2",
            Script::Odia => "Baloo Bhaina 2",
            Script::Tamil => "Baloo Thambi 2",
            Script::Telugu => "Baloo Tammudu 2",
            Script::Kannada => "Baloo Tamma 2",
            Script::Malayalam => "Baloo Chettan 2",
            Script::Arabic => "Noto Naskh Arabic",
            Script::Latin | Script::Other => "Noto Sans",
        }
    }
}

/// A font file loaded in memory plus the variation to apply.
#[derive(Clone)]
pub struct LoadedFont {
    pub family: String,
    pub data: Arc<Vec<u8>>,
    /// `wght` axis value for variable fonts.
    pub wght: Option<f32>,
    /// Weight of the static file picked (or requested weight for variable fonts).
    pub weight: u16,
    pub italic: bool,
}

impl LoadedFont {
    pub fn face(&self) -> Option<rustybuzz::Face<'_>> {
        let mut f = rustybuzz::Face::from_slice(&self.data, 0)?;
        if let Some(w) = self.wght {
            f.set_variations(&[rustybuzz::Variation {
                tag: rustybuzz::ttf_parser::Tag::from_bytes(b"wght"),
                value: w,
            }]);
        }
        Some(f)
    }

    /// True if every non-space char of `text` has a glyph (no tofu).
    pub fn covers(&self, text: &str) -> bool {
        let Some(face) = self.face() else {
            return false;
        };
        text.chars()
            .filter(|c| !c.is_whitespace() && !is_invisible(*c))
            .all(|c| face.glyph_index(c).is_some())
    }
}

/// Joiners and marks that fonts legitimately omit from cmap.
fn is_invisible(c: char) -> bool {
    matches!(c as u32, 0x200B..=0x200D | 0x2060 | 0xFEFF)
}

/// Downloads one font file by URL (installed by the server; the render crate itself never touches the network).
pub type FontFetcher = Box<dyn Fn(&str) -> Result<Vec<u8>, String> + Send + Sync>;

/// Only files from the pinned Google Fonts repository are ever fetched.
pub const GOOGLE_FONTS_RAW: &str = "https://raw.githubusercontent.com/google/fonts/";
const MAX_FONT_BYTES: usize = 40 * 1024 * 1024;

pub struct FontDb {
    pub root: PathBuf,
    pub families: Vec<FamilyEntry>,
    by_name: HashMap<String, usize>,
    cache: Mutex<HashMap<String, Arc<Vec<u8>>>>,
    /// Where on-demand (catalogue) files are stored: `$VAAKYA_FONT_CACHE`, else `<root>/cache`.
    pub cache_dir: PathBuf,
    fetcher: Option<FontFetcher>,
    /// Fonts users uploaded (brand fonts), by id `user-<sha256 prefix>`; stored under `<cache_dir>/user/`.
    user: Mutex<HashMap<String, Arc<Vec<u8>>>>,
}

/// Largest brand font a user may upload.
pub const MAX_USER_FONT_BYTES: usize = 15 * 1024 * 1024;

fn key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

impl FontDb {
    /// Default location: `$VAAKYA_FONTS_DIR`, else `<repo>/fonts` relative to this crate.
    pub fn default_dir() -> PathBuf {
        if let Ok(d) = std::env::var("VAAKYA_FONTS_DIR") {
            return PathBuf::from(d);
        }
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../fonts")
    }

    pub fn open_default() -> Result<FontDb, FontError> {
        Self::open(&Self::default_dir())
    }

    /// Load `manifest.json` (launch set), falling back to `manifest.full.json`.
    pub fn open(dir: &Path) -> Result<FontDb, FontError> {
        let path = [dir.join("manifest.json"), dir.join("manifest.full.json")]
            .into_iter()
            .find(|p| p.exists())
            .ok_or_else(|| FontError::Manifest(format!("no manifest in {}", dir.display())))?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| FontError::Io(path.display().to_string(), e))?;
        let mut m: Manifest =
            serde_json::from_str(&text).map_err(|e| FontError::Manifest(e.to_string()))?;
        // fonts/catalog.json: the rest of the Google Fonts library, fetched on first use (see `set_fetcher`)
        let cat = dir.join("catalog.json");
        if cat.exists() {
            let text = std::fs::read_to_string(&cat)
                .map_err(|e| FontError::Io(cat.display().to_string(), e))?;
            let c: Manifest = serde_json::from_str(&text)
                .map_err(|e| FontError::Manifest(format!("catalog: {e}")))?;
            let have: std::collections::HashSet<String> =
                m.families.iter().map(|f| key(&f.family)).collect();
            m.families.extend(
                c.families
                    .into_iter()
                    .filter(|f| !have.contains(&key(&f.family))),
            );
        }
        Ok(Self::from_manifest(dir, m))
    }

    /// Store on-demand files here instead of `$VAAKYA_FONT_CACHE` / `<root>/cache`.
    pub fn set_cache_dir(&mut self, dir: PathBuf) {
        self.cache_dir = dir;
    }

    /// Install the downloader for catalogue fonts. Without one, catalogue families are listed but fail to load.
    pub fn set_fetcher(&mut self, f: FontFetcher) {
        self.fetcher = Some(f);
    }

    /// True when the family's files are not shipped on disk and come from the on-demand catalogue.
    pub fn is_on_demand(f: &FamilyEntry) -> bool {
        f.files.iter().any(|x| x.file.starts_with("gf/"))
    }

    pub fn from_manifest(dir: &Path, m: Manifest) -> FontDb {
        let by_name = m
            .families
            .iter()
            .enumerate()
            .flat_map(|(i, f)| [(key(&f.family), i), (key(&f.id), i)])
            .collect();
        let cache_dir = std::env::var("VAAKYA_FONT_CACHE")
            .map(PathBuf::from)
            .unwrap_or_else(|_| dir.join("cache"));
        FontDb {
            root: dir.to_path_buf(),
            families: m.families,
            by_name,
            cache: Mutex::new(HashMap::new()),
            cache_dir,
            fetcher: None,
            user: Mutex::new(HashMap::new()),
        }
    }

    pub fn family(&self, name: &str) -> Option<&FamilyEntry> {
        self.by_name.get(&key(name)).map(|&i| &self.families[i])
    }

    fn bytes(&self, rel: &str, source: &str) -> Result<Arc<Vec<u8>>, FontError> {
        let mut cache = self.cache.lock().expect("font cache");
        if let Some(b) = cache.get(rel) {
            return Ok(b.clone());
        }
        let data = match rel.strip_prefix("gf/") {
            Some(sub) => self.on_demand(sub, source)?,
            None => {
                let p = self.root.join(rel);
                std::fs::read(&p).map_err(|e| FontError::Io(p.display().to_string(), e))?
            }
        };
        let arc = Arc::new(data);
        cache.insert(rel.to_string(), arc.clone());
        Ok(arc)
    }

    /// A catalogue file: from the cache dir, else downloaded once from the pinned Google Fonts commit.
    fn on_demand(&self, sub: &str, source: &str) -> Result<Vec<u8>, FontError> {
        if sub.contains("..") || sub.starts_with('/') {
            return Err(FontError::Parse(format!("bad font path {sub}")));
        }
        let path = self.cache_dir.join(sub);
        if let Ok(d) = std::fs::read(&path) {
            return Ok(d);
        }
        if !source.starts_with(GOOGLE_FONTS_RAW) {
            return Err(FontError::Missing(format!(
                "{sub}: not on disk and no catalogue source"
            )));
        }
        let Some(fetch) = self.fetcher.as_ref() else {
            return Err(FontError::Missing(format!(
                "{sub}: on-demand fonts are not enabled"
            )));
        };
        let url = format!("{}{}", source, sub.replace('[', "%5B").replace(']', "%5D"));
        let data =
            fetch(&url).map_err(|e| FontError::Missing(format!("{sub}: download failed: {e}")))?;
        if data.len() < 1000
            || data.len() > MAX_FONT_BYTES
            || rustybuzz::ttf_parser::Face::parse(&data, 0).is_err()
        {
            return Err(FontError::Parse(format!(
                "{sub}: downloaded file is not a font"
            )));
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
            let tmp = path.with_extension("part");
            if std::fs::write(&tmp, &data).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
        Ok(data)
    }

    /// Store a user's own font (TTF/OTF). Returns `(id, family name from the font)`. The id is content-derived,
    /// so the same file uploaded twice gets the same id; renders refer to it as the font family.
    pub fn add_user_font(&self, data: Vec<u8>) -> Result<(String, String), FontError> {
        use sha2::{Digest, Sha256};
        if data.len() < 1000 || data.len() > MAX_USER_FONT_BYTES {
            return Err(FontError::Parse("font file must be 1 KB to 15 MB".into()));
        }
        let face = rustybuzz::ttf_parser::Face::parse(&data, 0)
            .map_err(|_| FontError::Parse("not a TrueType or OpenType font".into()))?;
        let family = face
            .names()
            .into_iter()
            .filter(|n| n.name_id == rustybuzz::ttf_parser::name_id::FAMILY && n.is_unicode())
            .find_map(|n| n.to_string())
            .unwrap_or_else(|| "Custom font".into());
        let hex: String = Sha256::digest(&data)[..8]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let id = format!("user-{hex}");
        let path = self.cache_dir.join("user").join(format!("{id}.font"));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| FontError::Io(dir.display().to_string(), e))?;
        }
        std::fs::write(&path, &data).map_err(|e| FontError::Io(path.display().to_string(), e))?;
        self.user
            .lock()
            .expect("user fonts")
            .insert(id.clone(), Arc::new(data));
        Ok((id, family))
    }

    fn user_font(&self, id: &str) -> Option<Arc<Vec<u8>>> {
        if !id.starts_with("user-")
            || !id[5..].chars().all(|c| c.is_ascii_hexdigit())
            || id.len() != 21
        {
            return None;
        }
        let mut m = self.user.lock().expect("user fonts");
        if let Some(b) = m.get(id) {
            return Some(b.clone());
        }
        let d =
            Arc::new(std::fs::read(self.cache_dir.join("user").join(format!("{id}.font"))).ok()?);
        m.insert(id.to_string(), d.clone());
        Some(d)
    }

    /// Best file of `name` for `weight` / `italic`.
    pub fn load(&self, name: &str, weight: u16, italic: bool) -> Result<LoadedFont, FontError> {
        if let Some(data) = self.user_font(name.trim()) {
            let lf = LoadedFont {
                family: name.trim().to_string(),
                data,
                wght: None,
                weight,
                italic: false,
            };
            return if lf.face().is_some() {
                Ok(lf)
            } else {
                Err(FontError::Parse(name.to_string()))
            };
        }
        let fam = self
            .family(name)
            .ok_or_else(|| FontError::Missing(name.to_string()))?;
        let want_style = if italic { "italic" } else { "normal" };
        let pick = fam
            .files
            .iter()
            .filter(|f| f.style == want_style)
            .chain(fam.files.iter())
            .min_by_key(|f| {
                let var = f.file.contains('[');
                let style_pen = if f.style == want_style { 0 } else { 10_000 };
                let w_pen = if var {
                    0
                } else {
                    (f.weight as i32 - weight as i32).unsigned_abs()
                };
                style_pen + w_pen
            })
            .ok_or_else(|| FontError::Missing(name.to_string()))?;
        let data = self.bytes(&pick.file, &fam.source)?;
        let variable = pick.file.contains('[');
        let wght = if variable {
            let (lo, hi) = match fam.weight_range.as_slice() {
                [lo, hi] => (*lo, *hi),
                _ => (100, 900),
            };
            Some(weight.clamp(lo, hi) as f32)
        } else {
            None
        };
        let lf = LoadedFont {
            family: fam.family.clone(),
            data,
            wght,
            weight: if variable { weight } else { pick.weight },
            italic: pick.style == "italic",
        };
        if lf.face().is_none() {
            return Err(FontError::Parse(pick.file.clone()));
        }
        Ok(lf)
    }

    /// Font chain for a style: main family, its declared fallbacks, then per-script display + Noto.
    pub fn chain(
        &self,
        main: &str,
        fallback: &[String],
        weight: u16,
        italic: bool,
    ) -> Vec<LoadedFont> {
        let mut names: Vec<String> = vec![main.to_string()];
        names.extend(fallback.iter().cloned());
        let mut out: Vec<LoadedFont> = names
            .iter()
            .filter_map(|n| self.load(n, weight, italic).ok())
            .collect();
        for s in [
            Script::Devanagari,
            Script::Bengali,
            Script::Gurmukhi,
            Script::Gujarati,
            Script::Odia,
            Script::Tamil,
            Script::Telugu,
            Script::Kannada,
            Script::Malayalam,
            Script::Arabic,
            Script::Latin,
        ] {
            for n in [s.display(), s.noto()] {
                if !out.iter().any(|f| f.family == n) {
                    if let Ok(f) = self.load(n, weight, false) {
                        out.push(f);
                    }
                }
            }
        }
        if let Ok(f) = self.load("Noto Nastaliq Urdu", weight, false) {
            out.push(f);
        }
        out
    }

    /// Pick the first font of `chain` that draws all of `text`; prefer script-appropriate faces.
    pub fn pick<'a>(chain: &'a [LoadedFont], text: &str) -> Option<&'a LoadedFont> {
        chain.iter().find(|f| f.covers(text))
    }

    /// Case-insensitive search by family name, category, group or script.
    pub fn search(&self, q: &str, script: Option<&str>) -> Vec<&FamilyEntry> {
        let q = q.trim().to_lowercase();
        let mut hits: Vec<(i32, &FamilyEntry)> = self
            .families
            .iter()
            .filter(|f| script.is_none_or(|s| f.scripts.iter().any(|x| x.eq_ignore_ascii_case(s))))
            .filter_map(|f| {
                if q.is_empty() {
                    return Some((0, f));
                }
                let name = f.family.to_lowercase();
                let score = if name == q {
                    100
                } else if name.starts_with(&q) {
                    80
                } else if name.contains(&q) {
                    60
                } else if f.category.to_lowercase().contains(&q)
                    || f.group.to_lowercase().contains(&q)
                {
                    40
                } else if f.scripts.iter().any(|s| s.to_lowercase().contains(&q)) {
                    30
                } else {
                    return None;
                };
                Some((score, f))
            })
            .collect();
        // shipped fonts first, then the on-demand library (catalogue order = Google Fonts popularity)
        hits.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then(Self::is_on_demand(a.1).cmp(&Self::is_on_demand(b.1)))
                .then_with(|| {
                    if Self::is_on_demand(a.1) {
                        std::cmp::Ordering::Equal
                    } else {
                        a.1.family.cmp(&b.1.family)
                    }
                })
        });
        hits.into_iter().map(|(_, f)| f).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_detection() {
        assert_eq!(Script::detect("नमस्ते"), Script::Devanagari);
        assert_eq!(Script::detect("வணக்கம்"), Script::Tamil);
        assert_eq!(Script::detect("hello"), Script::Latin);
        assert_eq!(Script::detect("123 سلام"), Script::Arabic);
    }
}

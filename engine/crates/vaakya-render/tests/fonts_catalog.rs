//! On-demand Google Fonts library: catalogue loads beside the shipped pack, files download once through the
//! installed fetcher (pinned google/fonts URLs only) and are cached; nothing is fetched without a fetcher.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use vaakya_render::fonts::{FontDb, GOOGLE_FONTS_RAW};

fn db_in(cache: &std::path::Path) -> FontDb {
    let mut db = FontDb::open_default().expect("font pack");
    db.set_cache_dir(cache.to_path_buf());
    db
}

#[test]
fn catalogue_adds_the_google_library_without_shadowing_shipped_fonts() {
    let d = tempfile::tempdir().unwrap();
    let db = db_in(d.path());
    let shipped = db
        .families
        .iter()
        .filter(|f| !FontDb::is_on_demand(f))
        .count();
    let lib = db.families.len() - shipped;
    eprintln!(
        "shipped {shipped}, on demand {lib}, total {}",
        db.families.len()
    );
    assert!(shipped >= 150 && lib >= 1500, "shipped {shipped} lib {lib}");
    assert!(db.families.len() >= 1900);
    // a shipped family stays the shipped entry
    assert!(!FontDb::is_on_demand(db.family("Bangers").unwrap()));
    // the library is reachable by name and every source is the pinned repo
    let os = db.family("Open Sans").expect("Open Sans in catalogue");
    assert!(FontDb::is_on_demand(os) && os.source.starts_with(GOOGLE_FONTS_RAW));
    assert!(db
        .families
        .iter()
        .filter(|f| FontDb::is_on_demand(f))
        .all(|f| f.source.starts_with(GOOGLE_FONTS_RAW)));
    // search lists shipped fonts first
    let hits = db.search("", None);
    assert!(!FontDb::is_on_demand(hits[0]));
}

#[test]
fn on_demand_font_downloads_once_then_comes_from_cache() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_in(d.path());
    // no fetcher: listed but not loadable, and nothing touches the network
    assert!(db.load("Open Sans", 700, false).is_err());
    let real = std::fs::read(db.root.join(&db.family("Inter").unwrap().files[0].file)).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let (c2, bytes) = (calls.clone(), real.clone());
    db.set_fetcher(Box::new(move |url: &str| {
        assert!(
            url.starts_with(GOOGLE_FONTS_RAW) && url.contains("/opensans/"),
            "{url}"
        );
        assert!(
            !url.contains('[') && !url.contains(']'),
            "brackets must be escaped: {url}"
        );
        c2.fetch_add(1, Ordering::SeqCst);
        Ok(bytes.clone())
    }));
    let f = db.load("Open Sans", 700, false).expect("downloaded");
    assert!(f.face().is_some());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    db.load("Open Sans", 700, false).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1, "memory cache");
    // a fresh FontDb on the same cache dir reads the stored file, no download
    let mut db2 = db_in(d.path());
    let c3 = calls.clone();
    db2.set_fetcher(Box::new(move |_u: &str| {
        c3.fetch_add(1, Ordering::SeqCst);
        Err("should not fetch".into())
    }));
    db2.load("Open Sans", 700, false).expect("from disk cache");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn a_download_that_is_not_a_font_is_rejected_and_not_cached() {
    let d = tempfile::tempdir().unwrap();
    let mut db = db_in(d.path());
    db.set_fetcher(Box::new(|_u: &str| {
        Ok(b"<html>rate limited</html>".repeat(100))
    }));
    assert!(db.load("Lato", 400, false).is_err());
    assert_eq!(
        std::fs::read_dir(d.path()).map(|r| r.count()).unwrap_or(0),
        0
    );
}

#[test]
fn user_brand_font_is_stored_and_loads_by_id() {
    let d = tempfile::tempdir().unwrap();
    let db = db_in(d.path());
    let bytes = std::fs::read(db.root.join(&db.family("Bangers").unwrap().files[0].file)).unwrap();
    let (id, fam) = db.add_user_font(bytes.clone()).unwrap();
    assert!(id.starts_with("user-") && id.len() == 21, "{id}");
    assert_eq!(fam, "Bangers");
    assert_eq!(db.add_user_font(bytes).unwrap().0, id, "same file, same id");
    let f = db.load(&id, 700, false).unwrap();
    assert!(f.face().is_some());
    // a fresh FontDb on the same cache finds it on disk; the chain puts it first
    let db2 = db_in(d.path());
    let chain = db2.chain(&id, &[], 700, false);
    assert_eq!(chain[0].family, id);
    assert!(db2.add_user_font(b"not a font".repeat(200)).is_err());
    assert!(db2.load("user-../../etc", 400, false).is_err());
}

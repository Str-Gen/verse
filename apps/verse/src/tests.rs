use super::*;
use rune::{Env, Runtime};
use std::error::Error;

fn runtime(root: &std::path::Path, path: &str) -> Result<Runtime<State>, Box<dyn Error>> {
    let mut state = State {
        dir: root.to_owned(),
        ..Default::default()
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    let book = loading::load(path, &root.join("resume.json"), None)?;
    state.loaded(Ok(book));
    let mut rt = application()
        .init(move || state)
        .headless_runtime((1120., 800.), Env::new(true, 1.));
    rt.frame(0.);
    Ok(rt)
}
fn tap(rt: &mut Runtime<State>, key: &str) -> Result<(), Box<dyn Error>> {
    let (x, y) = rt.find(key).ok_or_else(|| format!("missing {key}"))?;
    rt.pointer_down(x, y);
    rt.frame(0.016);
    rt.pointer_up(x, y);
    rt.frame(0.016);
    Ok(())
}
fn key(rt: &mut Runtime<State>, key: Key) {
    rt.key(KeyEvent {
        key,
        mods: Default::default(),
    });
    rt.frame(0.016);
}
#[test]
fn read_reflow_play_and_reopen() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let path = "fixtures/demo.json";
    let mut rt = runtime(root.path(), path)?;
    assert!(rt.find("sidebar").is_some());
    assert!(rt.state.layout.borrow().count() > 1);
    rt.pointer_down(580., 146.);
    rt.frame(0.016);
    rt.pointer_up(580., 146.);
    rt.frame(0.016);
    assert_eq!(rt.state.model().ok_or("book")?.current_text(), "quiet");
    tap(&mut rt, "next")?;
    let at = rt.state.model().ok_or("book")?.current;
    assert!(at > 40);
    tap(&mut rt, "more-Text size")?;
    assert_eq!(rt.state.prefs.size, 21);
    key(&mut rt, Key::Text(" ".into()));
    assert!(rt.find("sidebar").is_none());
    rt.set_viewport((390., 600.), 1.);
    rt.frame(0.016);
    assert_eq!(rt.state.model().ok_or("book")?.current, at);
    key(&mut rt, Key::Down);
    assert!(rt.state.model().ok_or("book")?.current > at);
    key(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.preparing);
    assert!(rt.find("word").is_some());
    for _ in 0..180 {
        rt.frame(1. / 60.);
    }
    assert!(!rt.state.preparing);
    assert!(rt.state.model().ok_or("book")?.current > at + 1);
    key(&mut rt, Key::Escape);
    assert!(!rt.state.playback);
    let at = rt.state.model().ok_or("book")?.current;
    drop(rt);
    let rt = runtime(root.path(), path)?;
    let m = rt.state.model().ok_or("book")?;
    assert_eq!(m.current, at);
    assert!(!m.playing);
    assert!(rt.state.controls);
    Ok(())
}

#[test]
fn notes_chapter_navigation_and_settings() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let mut rt = runtime(
        root.path(),
        "../../crates/reader-core/fixtures/complex.epub",
    )?;
    tap(&mut rt, "notes")?;
    assert!(rt.state.model().ok_or("book")?.follow_notes);
    tap(&mut rt, "more-Speed")?;
    assert_eq!(rt.state.model().ok_or("book")?.speed, 375);
    rt.pointer_down(428., 382.);
    rt.frame(0.016);
    rt.pointer_up(428., 382.);
    rt.frame(0.016);
    assert!(rt.state.panel == Panel::Note);
    assert!(!rt.state.note.is_empty());
    key(&mut rt, Key::Escape);
    tap(&mut rt, "chapter-1")?;
    assert_eq!(rt.state.model().ok_or("book")?.chapter_index(), 1);
    key(&mut rt, Key::Left);
    assert_eq!(rt.state.model().ok_or("book")?.chapter_index(), 0);
    Ok(())
}

#[test]
fn legacy_path_identity_is_adopted_once() -> Result<(), Box<dyn Error>> {
    let root = tempfile::tempdir()?;
    let path = loading::sample(root.path(), true)?;
    let previous = root.path().join("old");
    let id = location::LocalStore::open(&previous)?.identity_for(&path)?;
    let new = location::LocalStore::open(root.path().join("new"))?;
    assert_eq!(new.identity_with_previous(&path, Some(&previous))?, id);
    std::fs::remove_dir_all(previous)?;
    assert_eq!(new.identity_for(&path)?, id);
    Ok(())
}

#![forbid(unsafe_code)]
mod layout;
mod loading;
mod model;
mod theme;
mod ui;
mod vocab;

use layout::Layout;
use loading::LoadedBook;
use model::Model;
use reader_core::{experience::Comfort, location, session};
use rune::{App, AppSpec, FileDialogOptions, Image, ImageCache, Key, KeyEvent, Tx};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    sync::mpsc::{Receiver, TryRecvError},
    time::Duration,
};
use theme::Theme;
use vocab::Words;

#[derive(Clone, Copy, PartialEq, Default)]
enum Panel {
    #[default]
    Closed,
    Note,
    History,
    Feedback,
    Recovery,
    Replace,
    Words,
    Help,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Preferences {
    size: u32,
    mono: bool,
    airy: bool,
    sentences: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            size: 20,
            mono: true,
            airy: false,
            sentences: false,
        }
    }
}

#[derive(Default)]
struct State {
    dir: PathBuf,
    prefs: Preferences,
    book: Option<LoadedBook>,
    loading: Option<Receiver<Result<LoadedBook, String>>>,
    pending: Option<loading::Input>,
    fallback: bool,
    controls: bool,
    playback: bool,
    panel: Panel,
    note: String,
    pace: usize,
    understanding: usize,
    adjust: bool,
    notice: String,
    notice_until: u64,
    theme: Option<Theme>,
    theme_check: u64,
    fonts_loaded: bool,
    now: u64,
    comfort: Comfort,
    due: u64,
    preparing: bool,
    checkpoint: u64,
    layout: RefCell<Layout>,
    fragment: Option<usize>,
    generation: u64,
    images: RefCell<HashMap<String, Option<Image>>>,
    cache: Option<ImageCache>,
    words: Words,
}

impl State {
    fn init() -> Self {
        let mut dir = loading::state_dir();
        let mut input = None;
        let mut demo = false;
        let mut args = std::env::args_os().skip(1).peekable();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--state-dir") => {
                    if let Some(value) = args.next() {
                        dir = value.into()
                    }
                }
                Some("--demo") => demo = true,
                Some("--book-json" | "--epub" | "--") => input = args.next().map(PathBuf::from),
                Some(s) if s.starts_with('-') => {}
                _ => {
                    let path = PathBuf::from(arg);
                    if path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
                    {
                        input = Some(path);
                    }
                }
            }
        }
        let mut s = Self {
            dir,
            theme: theme::load(),
            controls: true,
            ..Self::default()
        };
        match location::read_json::<Preferences>(&s.dir.join("display.json")) {
            Ok(mut prefs) => {
                prefs.size = prefs.size.clamp(13, 38);
                s.prefs = prefs;
            }
            Err(location::LocationError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => s.notify(format!("Cannot read display settings: {e}")),
        }
        if input.is_none() && !demo {
            match loading::read_last_book(&s.dir) {
                Ok(Some(path)) => {
                    s.fallback = true;
                    input = Some(path);
                }
                Ok(None) => {}
                Err(e) => s.notify(e),
            }
        }
        let path = match input
            .map(Ok)
            .unwrap_or_else(|| loading::sample(&s.dir, demo))
        {
            Ok(path) => path,
            Err(e) => {
                s.notify(e);
                return s;
            }
        };
        #[cfg(feature = "tooling")]
        if std::env::args_os().any(|a| a == "--snap" || a == "--tree" || a == "--script") {
            let result = loading::load(path, &s.dir.join("resume.json"), None);
            s.loaded(result);
            return s;
        }
        s.open(path);
        s
    }
    fn model(&self) -> Option<&Model> {
        self.book.as_ref().map(|b| &b.model)
    }
    fn model_mut(&mut self) -> Option<&mut Model> {
        self.book.as_mut().map(|b| &mut b.model)
    }
    fn notify(&mut self, message: String) {
        self.notice = message;
        self.notice_until = self.now + 5000;
    }
    fn open(&mut self, path: impl Into<loading::Input>) {
        let path = path.into();
        if self.loading.is_some() {
            self.pending = Some(path);
            return;
        }
        if self.book.is_some() {
            self.pause(true);
            self.save();
        }
        let held = self.model().map(|m| m.book_id().to_owned());
        match loading::start(path, self.dir.join("resume.json"), held) {
            Ok(rx) => self.loading = Some(rx),
            Err(e) => self.notify(e),
        }
    }
    fn loaded(&mut self, result: Result<LoadedBook, String>) {
        self.loading = None;
        if let Some(path) = self.pending.take() {
            drop(result);
            self.open(path);
            return;
        }
        let fallback = std::mem::take(&mut self.fallback);
        let mut book = match result {
            Err(e) => {
                self.notify(e);
                if fallback {
                    match loading::sample(&self.dir, false) {
                        Ok(path) => self.open(path),
                        Err(e) => self.notify(e),
                    }
                }
                return;
            }
            Ok(book) => book,
        };
        if book.lock.is_none() {
            book.lock = self.book.take().and_then(|b| b.lock);
        }
        if let Ok(path) = book.path.canonicalize()
            && let Err(e) = location::write_json(&self.dir.join("last-book.json"), &path)
        {
            self.notify(format!("Cannot remember this book: {e}"));
        }
        self.controls = true;
        self.panel = if book.model.needs_recovery() {
            Panel::Recovery
        } else {
            Panel::Closed
        };
        if !book.model.needs_recovery()
            && !matches!(
                book.model.status.as_str(),
                "Stopped" | "Restored passage, stopped"
            )
        {
            self.notify(book.model.status.clone());
        }
        self.book = Some(book);
        self.reset_chapter();
        self.comfort = Comfort::default();
    }
    fn reset_chapter(&mut self) {
        self.generation = self.model().map_or(0, |m| m.window_generation);
        self.words = Words::default();
        self.images.get_mut().clear();
        self.fragment = None;
        *self.layout.get_mut() = Layout::default();
    }
    fn picker(&mut self, tx: &mut Tx) {
        self.pause(true);
        tx.pick_file(
            FileDialogOptions::new().filter("EPUB books", &["epub", "EPUB"]),
            |s: &mut Self, result, _| match result {
                Ok(Some(file)) => s.open(loading::Input::Picked(file)),
                Err(e) => s.notify(e.to_string()),
                Ok(None) => {}
            },
        );
    }
    fn save(&mut self) {
        if let Some(m) = self.model()
            && !m.needs_recovery()
            && let Err(e) = m.save(self.dir.join("resume.json"))
        {
            self.notify(e);
        }
        self.checkpoint = self.now + 2000;
    }
    fn display(&mut self, f: impl FnOnce(&mut Preferences)) {
        f(&mut self.prefs);
        self.prefs.size = self.prefs.size.clamp(13, 38);
        self.fragment = None;
        if let Err(e) = location::write_json(&self.dir.join("display.json"), &self.prefs) {
            self.notify(e.to_string());
        }
    }
    fn resize(&mut self, by: i32) {
        self.display(|p| p.size = p.size.saturating_add_signed(by));
    }
    fn speed(&mut self, by: i32) {
        if let Some(m) = self.model_mut() {
            m.speed = session::speed(m.speed.saturating_add_signed(by));
            self.save();
        }
    }
    fn pause(&mut self, return_to_page: bool) {
        self.words.finish(self.now);
        if self.model().is_some_and(|m| m.playing) {
            self.comfort.pause(self.now);
        }
        self.preparing = false;
        if let Some(m) = self.model_mut() {
            if return_to_page {
                m.return_to_text();
                self.playback = false;
            } else {
                m.pause();
            }
        }
    }
    fn close_panel(&mut self) {
        if self.panel == Panel::Feedback {
            self.feedback(false);
        }
        self.panel = Panel::Closed;
    }
    fn space(&mut self) {
        if self.panel != Panel::Closed {
            if !matches!(
                self.panel,
                Panel::Feedback | Panel::Recovery | Panel::Replace
            ) {
                self.close_panel();
            }
        } else if self.controls {
            self.controls = false;
        } else if self.model().is_some_and(|m| m.playing) {
            self.pause(false);
            self.save();
        } else {
            self.play();
        }
    }
    fn play(&mut self) {
        self.controls = false;
        self.fragment = None;
        let Some(m) = self.model_mut() else { return };
        m.start();
        if !m.playing {
            self.stopped();
            return;
        }
        self.playback = true;
        self.comfort.start(self.now);
        self.preparing = self.comfort.preparation_left(self.now) > 0;
        self.checkpoint = self.now + 2000;
        if !self.preparing {
            self.expose();
        }
    }
    fn expose(&mut self) {
        if let Some(m) = self.book.as_ref().map(|b| &b.model) {
            self.due = self.now
                + (f64::from(m.delay_ms()) / self.comfort.fraction(self.now)).round() as u64;
            self.words.exposure = m.exposed_index().map(|i| (i, self.now));
        }
    }
    fn stopped(&mut self) {
        self.comfort.pause(self.now);
        self.playback = false;
        if let Some(m) = self.model() {
            if !m.feedback_chapter().is_empty() {
                self.panel = Panel::Feedback;
                self.pace = 0;
                self.understanding = 0;
                self.adjust = false;
            } else {
                self.notify(m.status.clone());
            }
        }
        self.save();
    }
    fn feedback(&mut self, save: bool) {
        let pace = if save { ui::PACE[self.pace] } else { "" };
        let understanding = ui::FOLLOW[self.understanding];
        let adjust = self.adjust;
        if let Some(m) = self.model_mut() {
            m.finish_feedback(pace, understanding, adjust);
        }
        self.panel = Panel::Closed;
        self.save();
    }
    fn recover(&mut self, replace: bool) {
        let Some(m) = self.model_mut() else { return };
        match if replace {
            m.confirm_current_location()
        } else {
            m.confirm_recovery()
        } {
            Ok(()) => {
                self.panel = Panel::Closed;
                self.fragment = None;
                self.save();
            }
            Err(e) => self.notify(e),
        }
    }
    fn select(&mut self, byte: usize) {
        self.pause(true);
        self.fragment = None;
        if let Some(m) = self.model_mut() {
            m.select_byte(byte);
        }
        self.save();
    }
    fn chapter(&mut self, index: usize) {
        self.pause(true);
        self.fragment = None;
        if let Some(m) = self.model_mut() {
            m.jump_chapter(index);
        }
        self.controls = false;
        self.save();
    }
    fn turn(&mut self, by: i32) {
        if self.playback {
            return;
        }
        let Some(m) = self.model() else { return };
        let layout = self.layout.borrow();
        let page = layout.locate(self.fragment.unwrap_or_else(|| m.current_byte()));
        let target = page
            .checked_add_signed(by as isize)
            .filter(|&p| p < layout.count());
        let start = target
            .and_then(|p| layout.page(p).first())
            .map(|l| l.range.start);
        drop(layout);
        if let Some(byte) = start {
            self.select(byte);
            // A long unbroken token may span several pages. Track its
            // visible fragment as a byte offset so resizing keeps it on screen.
            if let Some(m) = self.model()
                && self.layout.borrow().locate(m.current_byte()) != target.unwrap_or_default()
            {
                self.fragment = Some(byte);
            }
        } else if let Some(m) = self.model_mut() {
            m.turn_window(by);
            self.save();
        }
    }
    fn word(&mut self, by: i32) {
        let layout = self.layout.borrow();
        let Some(m) = self.model() else { return };
        if let Some(byte) = m.adjacent_word_position(by)
            && layout.locate(byte) == layout.locate(m.current_byte())
        {
            drop(layout);
            self.select(byte);
        }
    }
    fn request(&mut self, value: Value) {
        if let Some(book) = &self.book
            && let Err(e) = self.words.request(&self.dir, book.model.book(), value)
        {
            self.notify(e);
        }
    }
    fn review(&mut self) {
        self.pause(true);
        self.panel = Panel::Words;
        self.words.practice = None;
        self.words.definition = None;
        self.request(json!({"action":"review"}));
    }
    fn capture(&mut self) {
        self.words.finish(self.now);
        let request = self.words.capture(self.now, self.prefs.sentences);
        self.request(request);
        if let Some(m) = self.model()
            && m.playing
            && !self.preparing
        {
            self.words.exposure = m.exposed_index().map(|i| (i, self.now));
        }
    }
    fn key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        if e.is_command('o') {
            self.picker(tx);
            return true;
        }
        if self.loading.is_some() {
            return false;
        }
        match &e.key {
            Key::Escape => {
                if self.panel == Panel::Words && self.words.definition.is_some() {
                    self.words.definition = None;
                } else if self.panel != Panel::Closed {
                    self.close_panel();
                } else {
                    self.pause(true);
                    self.controls = false;
                    self.save();
                }
            }
            Key::Text(t) if t == " " => self.space(),
            _ if self.panel != Panel::Closed => return false,
            Key::Text(t) if t == "?" => {
                self.pause(true);
                self.panel = Panel::Help;
            }
            Key::Text(t) if t == "v" => self.review(),
            Key::Text(t) if t == "c" && self.playback => self.capture(),
            Key::Text(t) if t == "m" => {
                self.pause(true);
                self.controls = !self.controls;
            }
            Key::Text(t) if t == "+" || t == "=" => self.resize(1),
            Key::Text(t) if t == "-" => self.resize(-1),
            Key::Text(t) if t == "]" => self.speed(25),
            Key::Text(t) if t == "[" => self.speed(-25),
            Key::Right | Key::PageDown => self.turn(1),
            Key::Left | Key::PageUp => self.turn(-1),
            Key::Up if !self.playback => self.word(-1),
            Key::Down if !self.playback => self.word(1),
            _ => return false,
        }
        tx.blur();
        true
    }
    fn poll(&mut self, t: f64, tx: &mut Tx) -> bool {
        let previous = self.now;
        self.now = (t * 1000.).round() as u64;
        let mut changed = false;
        if !self.fonts_loaded {
            for bytes in FONTS {
                tx.add_static_font(bytes);
            }
            tx.set_font_families("Inter", "IBM Plex Mono");
            self.fonts_loaded = true;
            changed = true;
        }
        if let Some(rx) = &self.loading {
            let result = match rx.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Disconnected) => Some(Err("Book loader stopped".into())),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                self.loaded(result);
                if let Some(m) = self.model() {
                    tx.set_title(format!("{} — Verse", m.title));
                }
                changed = true;
            }
        }
        if self.now >= self.theme_check {
            self.theme_check = self.now + 1000;
            let theme = theme::load();
            if theme != self.theme {
                self.theme = theme;
                changed = true;
            }
        }
        let mut next = self.theme_check;
        if self.loading.is_some() {
            next = next.min(self.now + 16);
        }
        if self.model().is_some_and(|m| m.playing) {
            if self.preparing {
                let left = self.comfort.preparation_left(self.now);
                if left == 0 {
                    self.preparing = false;
                    self.expose();
                } else {
                    next = next.min(self.now + left.min(33));
                }
                changed = true;
            } else if self.now >= self.due {
                self.words.finish(self.now);
                if let Some(m) = self.model_mut() {
                    m.step();
                }
                if self.model().is_some_and(|m| m.playing) {
                    self.expose();
                    if self.now >= self.checkpoint {
                        self.save();
                    }
                } else {
                    self.stopped();
                }
                changed = true;
            }
            if self.playback && !self.preparing {
                next = next.min(self.due);
            }
        }
        if self
            .model()
            .is_some_and(|m| m.window_generation != self.generation)
        {
            self.reset_chapter();
            changed = true;
        }
        if self.words.busy > 0 {
            match self.words.poll(self.now) {
                Ok(Some(msg)) => {
                    if !msg.is_empty() {
                        self.notify(msg);
                    }
                    changed = true;
                }
                Ok(None) => {}
                Err(e) => {
                    self.notify(e);
                    changed = true;
                }
            }
            next = next.min(self.now + 25);
        }
        if self.panel == Panel::Words {
            let until = self.words.flash_until;
            if until > self.now {
                next = next.min(until);
            } else if until > previous {
                changed = true;
            }
            if self.words.busy == 0
                && self.words.practice.is_none()
                && self.words.definition.is_none()
                && self
                    .words
                    .list("captures")
                    .iter()
                    .any(|v| v["status"] == "ranking")
            {
                if self.now >= self.words.next_review {
                    self.request(json!({"action":"review"}));
                    next = next.min(self.now + 25);
                } else {
                    next = next.min(self.words.next_review);
                }
            }
        }
        if !self.notice.is_empty() && self.book.is_some() {
            if self.now >= self.notice_until {
                self.notice.clear();
                changed = true;
            } else {
                next = next.min(self.notice_until);
            }
        }
        tx.wake_after(Duration::from_millis(next.saturating_sub(self.now).max(1)));
        changed
    }
}

const FONTS: &[&[u8]] = &[
    include_bytes!("../../../assets/fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../../../assets/fonts/IBMPlexMono-Italic.ttf"),
    include_bytes!("../../../assets/fonts/IBMPlexMono-Bold.ttf"),
    include_bytes!("../../../assets/fonts/IBMPlexMono-BoldItalic.ttf"),
];
fn application() -> App<State> {
    let spec = AppSpec {
        min_size: Some((350., 380.)),
        setup: Some(|s: &mut State, waker| s.cache = Some(ImageCache::new(waker))),
        poll: Some(State::poll),
        ..AppSpec::new("Verse", (1120., 800.), State::init, ui::view)
    };
    App::new(spec)
        .on_key_capture(State::key)
        .on_open_files(|s, paths, _| {
            if let Some(path) = paths.first() {
                s.open(path.clone())
            }
        })
        .on_close(|s, _| {
            s.pause(true);
            s.save();
        })
        .on_visibility(|s, visible, _| {
            if !visible {
                s.pause(false);
                s.save();
            }
        })
}
pub fn run() {
    rune::set_app_id("io.github.StrGen.Verse");
    application().run();
}

#[cfg(target_os = "android")]
pub use rune::android_main;

#[cfg(test)]
mod tests;

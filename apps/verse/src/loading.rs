use crate::model::Model;
use reader_core::persistence::BookLock;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
};

pub(crate) struct LoadedBook {
    pub model: Model,
    pub lock: Option<BookLock>,
    pub path: PathBuf,
}

pub(crate) fn start(
    path: PathBuf,
    state: PathBuf,
    held_book: Option<String>,
) -> Result<Receiver<Result<LoadedBook, String>>, String> {
    let (send, receive) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("book-loader".into())
        .spawn(move || {
            let result = load(path, &state, held_book.as_deref());
            // A closed receiver means the window has gone away; dropping releases the book lease.
            let _ = send.send(result);
        })
        .map_err(|error| format!("Cannot start book loader: {error}"))?;
    Ok(receive)
}

pub fn load(path: PathBuf, state: &Path, held_book: Option<&str>) -> Result<LoadedBook, String> {
    let imports = std::env::var_os("READER_IMPORT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| state.with_extension("imports"));
    let mut lock = match Model::epub_identity(&path, &imports)? {
        Some(id) if Some(id.as_str()) != held_book => Some(BookLock::acquire(&id)?),
        _ => None,
    };
    let mut model = Model::open(&path, &imports)?;
    if lock.is_none() && Some(model.book_id()) != held_book {
        lock = Some(BookLock::acquire(model.book_id())?);
    }
    if let Err(error) = model.restore(state) {
        model.status = error;
    }
    Ok(LoadedBook { model, lock, path })
}
pub fn read_last_book(directory: &std::path::Path) -> Result<Option<PathBuf>, String> {
    use reader_core::location::{self, LocationError};
    match location::read_json(&directory.join("last-book.json")) {
        Ok(path) => Ok(Some(path)),
        Err(LocationError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            use std::io::Read;
            match std::fs::File::open(directory.join("last-book")) {
                Ok(file) => {
                    let mut path = String::new();
                    file.take(4097)
                        .read_to_string(&mut path)
                        .map_err(|error| error.to_string())?;
                    if path.len() > 4096 {
                        return Err("The remembered book path is too long".into());
                    }
                    Ok(Some(PathBuf::from(path)))
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(format!("Cannot read the last-book path: {error}")),
            }
        }
        Err(error) => Err(format!("Cannot read the last-book path: {error}")),
    }
}

pub fn state_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("READER_STATE_DIR") {
        return dir.into();
    }
    let home = std::env::home_dir().unwrap_or_default();
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or(home)
            .join("Verse");
    }
    if cfg!(target_os = "macos") {
        return home.join("Library/Application Support/Verse");
    }
    let root = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state"));
    let previous = root.join("overnight-qt-reader");
    if previous.is_dir() {
        previous
    } else {
        root.join("verse")
    }
}

pub fn demo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/reader-core/fixtures/complex.epub")
}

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

pub enum Input {
    Local(PathBuf),
    Picked(rune::FileHandle),
}
impl From<PathBuf> for Input {
    fn from(path: PathBuf) -> Self {
        Self::Local(path)
    }
}

impl Input {
    fn resolve(self, dir: &Path) -> Result<PathBuf, String> {
        let file = match self {
            Self::Local(path) => return Ok(path),
            Self::Picked(file) => file,
        };
        if !cfg!(any(target_os = "ios", target_os = "android"))
            && let Some(path) = file.path()
        {
            return Ok(path.to_owned());
        }
        let reader = file.reader().map_err(|e| e.to_string())?;
        reader_core::location::store_epub(dir, reader).map_err(|e| e.to_string())
    }
}

pub(crate) fn start(
    path: Input,
    state: PathBuf,
    held_book: Option<String>,
) -> Result<Receiver<Result<LoadedBook, String>>, String> {
    let (send, receive) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("book-loader".into())
        .spawn(move || {
            let result = path
                .resolve(&state.with_extension("library"))
                .and_then(|path| load(path, &state, held_book.as_deref()));
            // A closed receiver means the window has gone away; dropping releases the book lease.
            let _ = send.send(result);
        })
        .map_err(|error| format!("Cannot start book loader: {error}"))?;
    Ok(receive)
}

fn lock(id: &str) -> Result<BookLock, String> {
    #[cfg(target_os = "android")]
    return BookLock::acquire_in(&state_dir().join("locks"), id);
    #[cfg(not(target_os = "android"))]
    BookLock::acquire(id)
}

pub fn load(path: PathBuf, state: &Path, held_book: Option<&str>) -> Result<LoadedBook, String> {
    let imports = std::env::var_os("READER_IMPORT_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| state.with_extension("imports"));
    let mut lease = match Model::epub_identity(&path, &imports)? {
        Some(id) if Some(id.as_str()) != held_book => Some(lock(&id)?),
        _ => None,
    };
    let mut model = Model::open(&path, &imports)?;
    if lease.is_none() && Some(model.book_id()) != held_book {
        lease = Some(lock(model.book_id())?);
    }
    if let Err(error) = model.restore(state) {
        model.status = error;
    }
    Ok(LoadedBook {
        model,
        lock: lease,
        path,
    })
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
    if let Some(dirs) = rune::dirs::AppDirs::new("Verse")
        && !cfg!(target_os = "linux")
    {
        return dirs.state().to_owned();
    }
    let home = std::env::home_dir().unwrap_or_default();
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

fn materialize(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::{fs, io::Write};
    let parent = path.parent().ok_or("Missing directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    if fs::read(path).is_ok_and(|v| v == bytes) {
        return Ok(());
    }
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create_new(&temp)?;
        file.write_all(bytes)?;
        drop(file);
        fs::rename(&temp, path)
    })();
    result.map_err(|e| format!("Cannot prepare sample book: {e}"))
}
pub fn sample(dir: &Path, demo: bool) -> Result<PathBuf, String> {
    let (name, bytes): (&str, &[u8]) = if demo {
        (
            "demo.epub",
            include_bytes!("../../../crates/reader-core/fixtures/complex.epub"),
        )
    } else {
        (
            "welcome.epub",
            include_bytes!("../../../assets/welcome.epub"),
        )
    };
    let path = dir.join(name);
    materialize(&path, bytes)?;
    Ok(path)
}

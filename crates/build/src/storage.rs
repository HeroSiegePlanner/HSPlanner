use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
};

use fs2::FileExt;

use crate::session::WorkspaceState;

/// The error of a library that another HSPlanner window holds open.
pub const LIBRARY_IN_USE: &str =
    "HSPlanner is already using this library. Switch to the open window.";
const MAX_STATE_BYTES: u64 = 64 * 1024 * 1024;

pub fn data_directory() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("HSPLANNER_DATA_DIR") {
        return Ok(PathBuf::from(path));
    }
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(std::env::var_os("HOME").ok_or("Home directory is unavailable.")?)
        .join("Library/Application Support");
    #[cfg(target_os = "windows")]
    let base = PathBuf::from(
        std::env::var_os("APPDATA").ok_or("Application data directory is unavailable.")?,
    );
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
        });
    Ok(base.join("com.zium.hsplanner").join("gpui"))
}

pub fn load(directory: &Path) -> Result<WorkspaceState, String> {
    let path = directory.join("state.json");
    if !path.exists() {
        return Ok(WorkspaceState::default());
    }
    let state = read_json(&path)?;
    validate(&state)?;
    Ok(state)
}

pub fn restore_backup(directory: &Path) -> Result<WorkspaceState, String> {
    let state: WorkspaceState = read_json(&directory.join("state.backup.json"))?;
    validate(&state)?;
    let original = directory.join("state.json");
    if original.exists() {
        fs::copy(
            &original,
            directory.join(format!("state.recovered-{}.json", uuid::Uuid::new_v4())),
        )
        .map_err(|e| e.to_string())?;
    }
    replace_file(
        &original,
        &serde_json::to_vec(&state).map_err(|e| e.to_string())?,
    )?;
    Ok(state)
}

/// The interface language of a library, also of one that does not open.
pub fn saved_language(directory: &Path) -> Option<String> {
    ["state.json", "state.backup.json"].iter().find_map(|name| {
        let state: serde_json::Value = read_json(&directory.join(name)).ok()?;
        Some(state["settings"]["language"].as_str()?.to_owned())
    })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let file = File::open(path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_STATE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err("The saved data exceeds the supported file size.".into());
    }
    serde_json::from_slice(&bytes).map_err(|e| {
        format!(
            "Cannot read {}: {e}. The original file is unchanged.",
            path.display()
        )
    })
}

fn validate(state: &WorkspaceState) -> Result<(), String> {
    if state.version != 2 {
        return Err("Unsupported saved-data version".into());
    }
    state.library.validate()?;
    state.draft.loadouts.validate()
}

fn replace_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid data path.")?;
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    file.write_all(bytes)
        .and_then(|_| file.as_file().sync_all())
        .map_err(|e| format!("Could not save data: {e}"))?;
    file.persist(path)
        .map_err(|e| format!("Could not replace saved data: {}", e.error))?;
    #[cfg(unix)]
    File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn write_atomic(directory: &Path, state: &WorkspaceState) -> Result<(), String> {
    validate(state)?;
    let bytes = serde_json::to_vec(state).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err("The library is too large to save.".into());
    }
    fs::create_dir_all(directory).map_err(|e| format!("Cannot create data directory: {e}"))?;
    let path = directory.join("state.json");
    if path.exists() {
        if fs::metadata(&path)
            .map_err(|error| error.to_string())?
            .len()
            > MAX_STATE_BYTES
        {
            return Err("The saved data exceeds the supported file size.".into());
        }
        let previous_bytes = fs::read(&path).map_err(|error| error.to_string())?;
        let previous: WorkspaceState =
            serde_json::from_slice(&previous_bytes).map_err(|error| {
                format!("Cannot read saved data: {error}. The original file is unchanged.")
            })?;
        validate(&previous)?;
        let original: serde_json::Value =
            serde_json::from_slice(&previous_bytes).map_err(|error| error.to_string())?;
        if original["version"].as_u64() == Some(1) {
            let archive = directory.join("state.before-loadouts.json");
            if !archive.exists() {
                replace_file(&archive, &previous_bytes)?;
            }
        }
        replace_file(&directory.join("state.backup.json"), &previous_bytes)?;
    }
    replace_file(&path, &bytes)
}

enum WriteCommand {
    Save,
    Flush(mpsc::SyncSender<Result<u64, String>>),
}

#[derive(Clone)]
pub struct Writer {
    sender: mpsc::Sender<WriteCommand>,
    pending: Arc<Mutex<Option<WorkspaceState>>>,
    results: Arc<Mutex<mpsc::Receiver<Result<u64, String>>>>,
}

fn lock_error(error: &std::io::Error) -> String {
    if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
        LIBRARY_IN_USE.to_owned()
    } else {
        error.to_string()
    }
}

impl Writer {
    pub fn open(directory: PathBuf) -> Result<(Self, WorkspaceState), String> {
        Self::open_inner(directory, false)
    }
    pub fn recover(directory: PathBuf) -> Result<(Self, WorkspaceState), String> {
        Self::open_inner(directory, true)
    }
    fn open_inner(directory: PathBuf, recover: bool) -> Result<(Self, WorkspaceState), String> {
        fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join("state.lock"))
            .map_err(|e| e.to_string())?;
        lock.try_lock_exclusive().map_err(|e| lock_error(&e))?;
        let state = if recover {
            restore_backup(&directory)?
        } else {
            load(&directory)?
        };
        let (sender, receiver) = mpsc::channel();
        let (results, result_receiver) = mpsc::channel();
        let revision = state.revision;
        let pending: Arc<Mutex<Option<WorkspaceState>>> = Arc::new(Mutex::new(None));
        let pending_worker = pending.clone();
        std::thread::Builder::new()
            .name("hsplanner-save".into())
            .spawn(move || {
                let _lock = lock;
                let mut saved_revision = revision;
                let mut last_result = Ok(revision);
                while let Ok(command) = receiver.recv() {
                    match command {
                        WriteCommand::Save => {
                            let Some(state) = pending_worker
                                .lock()
                                .ok()
                                .and_then(|mut pending| pending.take())
                            else {
                                continue;
                            };
                            if state.revision < saved_revision {
                                continue;
                            }
                            last_result = write_atomic(&directory, &state).map(|_| state.revision);
                            if let Ok(revision) = last_result {
                                saved_revision = revision;
                            }
                            let _ = results.send(last_result.clone());
                        }
                        WriteCommand::Flush(reply) => {
                            let _ = reply.send(last_result.clone());
                        }
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok((
            Self {
                sender,
                pending,
                results: Arc::new(Mutex::new(result_receiver)),
            },
            state,
        ))
    }
    pub fn save(&self, state: &WorkspaceState) -> Result<(), String> {
        let mut pending = self
            .pending
            .lock()
            .map_err(|_| "The save worker stopped.")?;
        if pending
            .as_ref()
            .is_some_and(|next| next.revision > state.revision)
        {
            return Ok(());
        }
        let wake = pending.is_none();
        *pending = Some(state.clone());
        if wake {
            self.sender
                .send(WriteCommand::Save)
                .map_err(|_| "The save worker stopped.")?;
        }
        Ok(())
    }
    pub fn flush(&self) -> Result<u64, String> {
        let (send, receive) = mpsc::sync_channel(1);
        self.sender
            .send(WriteCommand::Flush(send))
            .map_err(|_| "The save worker stopped.")?;
        receive.recv().map_err(|_| "The save worker stopped.")?
    }
    pub fn result(&self) -> Option<Result<u64, String>> {
        self.results.lock().ok()?.try_iter().last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_held_lock_means_the_library_is_open_elsewhere() {
        let unsupported = std::io::Error::from(std::io::ErrorKind::Unsupported);

        assert_eq!(lock_error(&fs2::lock_contended_error()), LIBRARY_IN_USE);
        assert_eq!(lock_error(&unsupported), unsupported.to_string());
    }
    #[test]
    fn saves_are_atomic_ordered_locked_and_recoverable() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("gpui");
        let (writer, mut state) = Writer::open(directory.clone()).unwrap();
        assert_eq!(
            Writer::open(directory.clone()).err().as_deref(),
            Some(LIBRARY_IN_USE)
        );
        state.revision = 1;
        state.draft.snapshot.level = 20;
        writer.save(&state).unwrap();
        writer.flush().unwrap();
        state.revision = 2;
        state.draft.snapshot.level = 30;
        writer.save(&state).unwrap();
        state.revision = 1;
        state.draft.snapshot.level = 10;
        writer.save(&state).unwrap();
        writer.flush().unwrap();
        assert_eq!(load(&directory).unwrap().draft.snapshot.level, 30);
        fs::write(directory.join("state.json"), b"incomplete").unwrap();
        assert!(load(&directory).is_err());
        assert_eq!(restore_backup(&directory).unwrap().draft.snapshot.level, 20);
        assert!(
            fs::read_dir(&directory)
                .unwrap()
                .filter_map(Result::ok)
                .any(|e| e
                    .file_name()
                    .to_string_lossy()
                    .starts_with("state.recovered-"))
        );
    }
    #[test]
    fn unknown_schema_never_falls_back_to_an_empty_library() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("state.json");
        fs::write(&path, br#"{"version":999}"#).unwrap();
        assert!(load(temp.path()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"version\":999}");

        let library = |version| format!(r#"{{"version":{version},"builds":[],"folders":[]}}"#);
        for (saved, version, reason) in [
            (999, 4, "Unsupported saved-data version"),
            (2, 999, "Unsupported library version at line 1 column 64"),
        ] {
            let library = library(version);
            fs::write(
                &path,
                format!(r#"{{"version":{saved},"library":{library}}}"#),
            )
            .unwrap();
            assert_eq!(
                load(temp.path()).unwrap_err(),
                format!(
                    "Cannot read {}: {reason}. The original file is unchanged.",
                    path.display()
                )
            );
        }
    }
    #[test]
    fn a_library_that_does_not_open_still_tells_its_language() {
        let temp = tempfile::tempdir().unwrap();
        let write = |name, text: &str| fs::write(temp.path().join(name), text).unwrap();
        assert_eq!(saved_language(temp.path()), None);

        write("state.backup.json", r#"{"settings":{"language":"ko"}}"#);
        write("state.json", "incomplete");
        assert_eq!(saved_language(temp.path()).as_deref(), Some("ko"));

        write(
            "state.json",
            r#"{"version":999,"settings":{"language":"ru"}}"#,
        );
        assert_eq!(saved_language(temp.path()).as_deref(), Some("ru"));
    }
}

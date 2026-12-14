//! Marcas en la línea de tiempo del MP4, guardadas junto a la grabación.

use crate::i18n::tr;
use anyhow::{Context, Result};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordingMarker {
    pub position_ms: u64,
    #[serde(default)]
    pub note: String,
}

pub struct RecordingMarkers {
    video: PathBuf,
    position_ms: AtomicU64,
    entries: Mutex<Vec<RecordingMarker>>,
}

impl RecordingMarkers {
    pub(super) fn new(video: PathBuf) -> Self {
        Self { video, position_ms: AtomicU64::new(0), entries: Mutex::default() }
    }

    pub fn open(video: PathBuf) -> Result<Self> {
        let path = sidecar(&video);
        let entries = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).with_context(|| path.display().to_string())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => return Err(error).with_context(|| path.display().to_string()),
        };
        Ok(Self { entries: Mutex::new(entries), ..Self::new(video) })
    }

    pub fn video(&self) -> &Path {
        &self.video
    }

    pub(super) fn presented(&self, millis: u64) {
        self.position_ms.fetch_max(millis, Ordering::Relaxed);
    }

    pub(crate) fn position(&self) -> u64 {
        self.position_ms.load(Ordering::Relaxed)
    }

    pub fn entries(&self) -> Vec<RecordingMarker> {
        self.entries.lock().clone()
    }

    pub(crate) fn add(&self, position_ms: u64) -> Result<()> {
        self.edit(|entries| {
            entries.push(RecordingMarker { position_ms, note: String::new() });
            Ok(true)
        })
    }

    pub fn set_note(&self, index: usize, value: &str) -> Result<()> {
        let note = value.trim().to_owned();
        self.edit(|entries| {
            let entry = entries.get_mut(index)
                .context(tr("El marcador ya no existe", "The marker no longer exists"))?;
            if entry.note == note {
                return Ok(false);
            }
            entry.note = note;
            Ok(true)
        })
    }

    fn edit(&self, change: impl FnOnce(&mut Vec<RecordingMarker>) -> Result<bool>) -> Result<()> {
        let mut entries = self.entries.lock();
        let mut next = entries.clone();
        if change(&mut next)? {
            let path = sidecar(&self.video);
            let dir = path.parent().filter(|dir| !dir.as_os_str().is_empty()).unwrap_or(Path::new("."));
            let mut file = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer_pretty(&mut file, &next)?;
            file.write_all(b"\n")?;
            file.as_file().sync_all()?;
            file.persist(&path).with_context(|| path.display().to_string())?;
            *entries = next;
        }
        Ok(())
    }
}

pub(super) fn sidecar(video: &Path) -> PathBuf {
    video.with_extension("markers.json")
}

mod storage;

pub use storage::{Note, NoteIndex, NoteKind};

use std::path::Path;

/// Load all notes from the notes directory
pub fn load_notes(notes_dir: &Path) -> NoteIndex {
    NoteIndex::load(notes_dir).unwrap_or_default()
}

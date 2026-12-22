use std::fs;
use std::path::{Path, PathBuf};

use crate::quick_look::{classify_quick_look, PreviewKind};

#[derive(Debug, Clone)]
pub struct DirectoryEntryInfo {
    pub name: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub quick_look: PreviewKind,
}

#[derive(Debug, Clone)]
pub struct SplitPaneState {
    pub left_root: PathBuf,
    pub right_root: PathBuf,
    pub quick_look_open: bool,
    pub active_theme: String,
}

pub fn scan_directory_snapshot(dir: &Path, limit: usize) -> Vec<DirectoryEntryInfo> {
    let mut items = Vec::new();
    let Ok(read_dir) = fs::read_dir(dir) else {
        return items;
    };

    for entry in read_dir.flatten().take(limit) {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let is_dir = meta.is_dir();
        let name = entry.file_name().to_string_lossy().into_owned();
        let quick_look = if is_dir {
            PreviewKind::None
        } else {
            classify_quick_look(&path)
        };
        items.push(DirectoryEntryInfo {
            name,
            is_dir,
            size_bytes: if is_dir { 0 } else { meta.len() },
            quick_look,
        });
    }

    items.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
    items
}

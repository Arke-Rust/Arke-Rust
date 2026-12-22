use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewKind {
    None,
    Markdown,
    Image,
    PlainText,
    Archive,
}

pub fn classify_quick_look(path: &Path) -> PreviewKind {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("md" | "markdown") => PreviewKind::Markdown,
        Some("png" | "jpg" | "jpeg" | "webp" | "avif") => PreviewKind::Image,
        Some("txt" | "json" | "toml" | "rs" | "yaml" | "yml" | "log") => PreviewKind::PlainText,
        Some("zip" | "7z" | "tar" | "gz") => PreviewKind::Archive,
        _ => PreviewKind::None,
    }
}

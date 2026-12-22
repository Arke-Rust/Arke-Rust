mod quick_look;
mod snapshot;

use std::env;
use std::path::PathBuf;

use snapshot::scan_directory_snapshot;

fn main() {
    let target = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let entries = scan_directory_snapshot(&target, 64);
    println!("Arke v0.14.1 Rust Directory Snapshot: {}", target.display());
    println!("Entries scanned: {}", entries.len());
    for item in entries {
        let kind = if item.is_dir { "[DIR] " } else { "[FILE]" };
        println!(
            "{} {} ({} B) [{:?}]",
            kind, item.name, item.size_bytes, item.quick_look
        );
    }
}

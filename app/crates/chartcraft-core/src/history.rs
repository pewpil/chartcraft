//! Local version history for `.chartcraft` boards.
//!
//! A snapshot is an ordinary board file written next to a small
//! `<snapshot>.meta.json` sidecar. Keeping the board itself unwrapped means a
//! snapshot can be opened by any ChartCraft tool even if the history code is
//! unavailable; the sidecar only carries the display metadata.
//!
//! History is deliberately file based and local. The caller owns the history
//! directory (usually one directory per board) and decides when to snapshot,
//! list, prune or restore.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::model::Document;

/// One entry in a board's local history.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    /// Stable id of the snapshot inside its history directory.
    pub id: String,
    /// Human label supplied when the snapshot was taken.
    pub label: String,
    /// Wall-clock time of the snapshot in milliseconds since the Unix epoch.
    pub saved_at_ms: u64,
    /// Board title at the time of the snapshot.
    pub title: String,
    /// Board description at the time of the snapshot.
    pub description: String,
    /// Path to the snapshot board file.
    pub path: PathBuf,
}

/// The sidecar metadata stored next to each snapshot.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct SnapshotMeta {
    id: String,
    label: String,
    saved_at_ms: u64,
    title: String,
    description: String,
}

/// Save a snapshot of `doc` in `dir`.
///
/// The directory is created if it does not exist. Snapshot names start with
/// `now_ms` so they remain readable and sortable even without the sidecar;
/// two snapshots taken in the same millisecond still get distinct ids.
pub fn save_snapshot(
    doc: &Document,
    dir: &Path,
    label: &str,
    now_ms: u64,
) -> Result<HistoryEntry, String> {
    std::fs::create_dir_all(dir).map_err(|e| {
        format!(
            "could not create history directory {}: {e}",
            dir.display()
        )
    })?;

    let label = normalised_label(label);
    let id = next_snapshot_id(dir, now_ms, &label);
    let path = dir.join(format!("{id}.chartcraft"));

    // Write the board exactly as it was handed to us. In particular, do not
    // touch `updated_at`: the snapshot is evidence, not a new save.
    let json = serde_json::to_string_pretty(doc)
        .map_err(|e| format!("could not serialise board snapshot: {e}"))?;
    write_atomic(&path, json.as_bytes())?;

    let meta = SnapshotMeta {
        id: id.clone(),
        label: label.clone(),
        saved_at_ms: now_ms,
        title: doc.title.clone(),
        description: doc.description.clone(),
    };
    if let Err(error) = write_meta(&path, &meta) {
        // Do not leave a snapshot behind that `save_snapshot` reported as
        // failed. A failed removal is harmless because the file is still a
        // valid board and can be listed by its fallback metadata.
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }

    Ok(HistoryEntry {
        id,
        label,
        saved_at_ms: now_ms,
        title: doc.title.clone(),
        description: doc.description.clone(),
        path,
    })
}

/// List every snapshot in `dir`, newest first.
///
/// A missing or unreadable directory produces an empty list. Snapshots without
/// a sidecar are still listed with fallback metadata read from the board.
pub fn list_snapshots(dir: &Path) -> Vec<HistoryEntry> {
    let mut entries = read_snapshots(dir).unwrap_or_default();
    sort_entries(&mut entries);
    entries
}

/// Load a snapshot back into a [`Document`].
pub fn load_snapshot(entry: &HistoryEntry) -> Result<Document, String> {
    crate::io::load(&entry.path)
}

/// Remove all but the newest `keep` snapshots from `dir`.
///
/// Returns the number of history entries pruned. Missing snapshot files are
/// treated as already removed so that an interrupted prune can be retried.
pub fn prune(dir: &Path, keep: usize) -> Result<usize, String> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut entries = read_snapshots(dir)?;
    sort_entries(&mut entries);
    if entries.len() <= keep {
        return Ok(0);
    }

    let mut removed = 0usize;
    let mut first_error: Option<String> = None;
    for entry in entries.into_iter().skip(keep) {
        match remove_if_exists(&entry.path) {
            Ok(()) => removed += 1,
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
        if let Err(error) = remove_if_exists(&meta_path(&entry.path)) {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }

    match first_error {
        Some(error) => Err(error),
        None => Ok(removed),
    }
}

/// Restore a snapshot over `target`, normally the board's own `.chartcraft`
/// file. The restored board is written through the normal atomic save path.
pub fn restore(entry: &HistoryEntry, target: &Path) -> Result<(), String> {
    if entry.path == target {
        return Err("refusing to restore a snapshot over itself".into());
    }
    let doc = load_snapshot(entry)?;
    crate::io::save(&doc, target)
}

// ---------------------------------------------------------------------------
// Internals
// ---------------------------------------------------------------------------

fn read_snapshots(dir: &Path) -> Result<Vec<HistoryEntry>, String> {
    let read = std::fs::read_dir(dir)
        .map_err(|e| format!("could not read history directory {}: {e}", dir.display()))?;
    let mut entries = Vec::new();
    for item in read.flatten() {
        let path = item.path();
        if !is_snapshot_file(&path) {
            continue;
        }
        let Ok(file_type) = item.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        if let Some(entry) = entry_from_snapshot(&path) {
            entries.push(entry);
        }
    }
    Ok(entries)
}

fn entry_from_snapshot(path: &Path) -> Option<HistoryEntry> {
    let file_id = path.file_stem()?.to_string_lossy().to_string();
    let meta_file = meta_path(path);
    if let Ok(text) = std::fs::read_to_string(&meta_file) {
        if let Ok(meta) = serde_json::from_str::<SnapshotMeta>(&text) {
            let id = if meta.id.is_empty() {
                file_id
            } else {
                meta.id
            };
            let label = if meta.label.trim().is_empty() {
                "Snapshot".to_string()
            } else {
                meta.label
            };
            return Some(HistoryEntry {
                id,
                label,
                saved_at_ms: meta.saved_at_ms,
                title: meta.title,
                description: meta.description,
                path: path.to_path_buf(),
            });
        }
    }

    // Tolerate snapshots with a lost sidecar, or board files copied into the
    // history directory by hand. The board is still valid JSON, so only the
    // small header fields are read here.
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let title = value
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let description = value
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    Some(HistoryEntry {
        id: file_id.clone(),
        label: "Snapshot".to_string(),
        saved_at_ms: modified_ms(path).max(modified_ms(&meta_file)),
        title: if title.is_empty() { file_id } else { title },
        description,
        path: path.to_path_buf(),
    })
}

fn sort_entries(entries: &mut [HistoryEntry]) {
    entries.sort_by(|a, b| {
        b.saved_at_ms
            .cmp(&a.saved_at_ms)
            .then_with(|| b.id.cmp(&a.id))
    });
}

fn is_snapshot_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("chartcraft"))
        .unwrap_or(false)
}

fn normalised_label(label: &str) -> String {
    let trimmed = label.trim();
    if trimmed.is_empty() {
        "Snapshot".to_string()
    } else {
        trimmed.to_string()
    }
}

fn slugify(label: &str) -> String {
    let mut out = String::new();
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let mut slug: String = out.trim_matches('-').chars().take(48).collect();
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "snapshot".to_string()
    } else {
        slug
    }
}

fn next_snapshot_id(dir: &Path, now_ms: u64, label: &str) -> String {
    let base = format!("{now_ms:013}-{}", slugify(label));
    let mut id = base.clone();
    let mut suffix = 2u32;
    while dir.join(format!("{id}.chartcraft")).exists()
        || dir.join(format!("{id}.chartcraft.meta.json")).exists()
    {
        id = format!("{base}-{suffix}");
        suffix += 1;
    }
    id
}

fn meta_path(snapshot: &Path) -> PathBuf {
    let mut name = snapshot
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_else(|| "snapshot.chartcraft".into());
    name.push(".meta.json");
    snapshot.with_file_name(name)
}

fn write_meta(snapshot: &Path, meta: &SnapshotMeta) -> Result<(), String> {
    let json = serde_json::to_string_pretty(meta)
        .map_err(|e| format!("could not serialise snapshot metadata: {e}"))?;
    write_atomic(&meta_path(snapshot), json.as_bytes())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = tmp_path(path);
    if let Err(error) = std::fs::write(&tmp, bytes) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("could not write {}: {error}", tmp.display()));
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("could not save {}: {e}", path.display())
    })
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_else(|| "snapshot.chartcraft".into());
    name.push(".tmp");
    path.with_file_name(name)
}

fn remove_if_exists(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("could not remove {}: {error}", path.display())),
    }
}

fn modified_ms(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Node;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let count = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!(
                "chartcraft-{tag}-{}-{nanos}-{count}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn sample_doc(title: &str, note: &str) -> Document {
        let mut doc = Document::new(title);
        doc.description = format!("{title} notes");
        let id = doc.alloc_id("n");
        doc.active_page_mut()
            .unwrap()
            .add_node(Node::text(id, note, 20.0, 40.0, 220.0, 50.0));
        doc
    }

    #[test]
    fn snapshots_round_trip_and_list_newest_first() {
        let temp = TempDir::new("history-round-trip");
        let dir = temp.path().join("history");

        let first = save_snapshot(
            &sample_doc("Board one", "first draft"),
            &dir,
            "Manual save",
            1_700_000_000_000,
        )
        .unwrap();
        assert_eq!(first.label, "Manual save");
        assert_eq!(first.title, "Board one");
        assert!(first.path.exists());
        assert_eq!(first.path.extension().and_then(|e| e.to_str()), Some("chartcraft"));

        let second = save_snapshot(
            &sample_doc("Board one v2", "second draft"),
            &dir,
            "After edits",
            1_700_000_100_000,
        )
        .unwrap();
        assert_ne!(first.id, second.id);

        let entries = list_snapshots(&dir);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, second.id);
        assert_eq!(entries[0].label, "After edits");
        assert_eq!(entries[1].id, first.id);

        let loaded = load_snapshot(&entries[0]).unwrap();
        assert_eq!(loaded.title, "Board one v2");
        assert_eq!(loaded.page_or_first().nodes[0].text, "second draft");

        let loaded_first = load_snapshot(&entries[1]).unwrap();
        assert_eq!(loaded_first.title, "Board one");
        assert_eq!(loaded_first.page_or_first().nodes[0].text, "first draft");
    }

    #[test]
    fn snapshots_in_the_same_millisecond_stay_distinct() {
        let temp = TempDir::new("history-same-ms");
        let dir = temp.path().join("history");
        let doc = sample_doc("Same instant", "note");

        let first = save_snapshot(&doc, &dir, "Same label", 42).unwrap();
        let second = save_snapshot(&doc, &dir, "Same label", 42).unwrap();

        assert_ne!(first.id, second.id);
        assert_ne!(first.path, second.path);
        assert_eq!(list_snapshots(&dir).len(), 2);
    }

    #[test]
    fn prune_keeps_only_the_newest_entries() {
        let temp = TempDir::new("history-prune");
        let dir = temp.path().join("history");

        let first = save_snapshot(&sample_doc("One", "1"), &dir, "One", 1_000).unwrap();
        let second = save_snapshot(&sample_doc("Two", "2"), &dir, "Two", 2_000).unwrap();
        let third = save_snapshot(&sample_doc("Three", "3"), &dir, "Three", 3_000).unwrap();
        assert_eq!(list_snapshots(&dir).len(), 3);

        assert_eq!(prune(&dir, 2).unwrap(), 1);
        let entries = list_snapshots(&dir);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, third.id);
        assert_eq!(entries[1].id, second.id);
        assert!(!first.path.exists());
        assert!(!meta_path(&first.path).exists());

        assert_eq!(prune(&dir, 10).unwrap(), 0);
        assert_eq!(prune(&temp.path().join("missing"), 1).unwrap(), 0);
    }

    #[test]
    fn restore_writes_the_snapshot_to_a_new_board_path() {
        let temp = TempDir::new("history-restore");
        let dir = temp.path().join("history");
        let entry = save_snapshot(
            &sample_doc("Snapshot board", "restored text"),
            &dir,
            "Before experiment",
            1_700_000_000_000,
        )
        .unwrap();

        let target = temp.path().join("boards").join("restored.chartcraft");
        restore(&entry, &target).unwrap();

        let restored = crate::io::load(&target).unwrap();
        assert_eq!(restored.title, "Snapshot board");
        assert_eq!(
            restored.page_or_first().nodes[0].text,
            "restored text"
        );
    }

    #[test]
    fn list_snapshots_tolerates_a_missing_sidecar() {
        let temp = TempDir::new("history-sidecar");
        let dir = temp.path().join("history");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hand-copied.chartcraft");
        let doc = sample_doc("Hand copied board", "note");
        std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap()).unwrap();

        let entries = list_snapshots(&dir);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Hand copied board");
        assert_eq!(entries[0].label, "Snapshot");
        assert_eq!(entries[0].path, path);
    }
}

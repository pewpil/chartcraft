//! A lightweight local library index for `.chartcraft` boards.
//!
//! The index is rebuilt by walking a folder, so it needs no database and stays
//! equally useful to the GUI, the CLI and the MCP server. Scanning is bounded
//! in depth and in the number of directory entries examined; unreadable or
//! invalid files are skipped rather than failing the whole scan.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Maximum number of nested directories below the scan root.
pub const MAX_SCAN_DEPTH: usize = 8;

/// Maximum number of directory entries examined during one scan.
pub const MAX_SCAN_FILES: usize = 5_000;

/// Directory names that are build output or tool caches, never board folders.
const IGNORED_DIRS: &[&str] = &[
    "target",
    "node_modules",
    "dist",
    "build",
    "out",
    "vendor",
    "__pycache__",
    "venv",
];

/// One board in the local library index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardEntry {
    /// Absolute or scan-relative path to the board, as discovered by [`scan`].
    pub path: PathBuf,
    /// Board title, falling back to the file stem when the title is empty.
    pub title: String,
    /// Short board description from the JSON header.
    pub description: String,
    /// File modification time in milliseconds since the Unix epoch.
    pub modified_ms: u64,
    /// Number of pages in the board.
    pub page_count: usize,
    /// Total number of nodes across every page.
    pub node_count: usize,
}

/// Recursively scan `dir` for `.chartcraft` boards.
///
/// Hidden directories, common build directories and symlinks are skipped.
/// Files are read as JSON headers only: a board's title, description, page
/// count and node count are indexed, not its full object graph. The result is
/// sorted newest first, with the path as a stable tie-breaker.
pub fn scan(dir: &Path) -> Vec<BoardEntry> {
    if !dir.is_dir() {
        return Vec::new();
    }

    let mut boards = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    let mut examined = 0usize;

    while let Some((current, depth)) = stack.pop() {
        let read = match std::fs::read_dir(&current) {
            Ok(read) => read,
            Err(_) => continue,
        };
        for item in read.flatten() {
            if examined >= MAX_SCAN_FILES {
                break;
            }
            examined += 1;

            let path = item.path();
            let file_type = match item.file_type() {
                Ok(file_type) => file_type,
                Err(_) => continue,
            };
            let name = item.file_name();
            let name = name.to_string_lossy();

            if file_type.is_dir() {
                if depth < MAX_SCAN_DEPTH
                    && !name.starts_with('.')
                    && !IGNORED_DIRS
                        .iter()
                        .any(|ignored| name.eq_ignore_ascii_case(ignored))
                {
                    stack.push((path, depth + 1));
                }
            } else if file_type.is_file() && is_board_file(&path) {
                if let Some(board) = read_board(&path) {
                    boards.push(board);
                }
            }
        }
        if examined >= MAX_SCAN_FILES {
            break;
        }
    }

    boards.sort_by(|a, b| {
        b.modified_ms
            .cmp(&a.modified_ms)
            .then_with(|| a.path.cmp(&b.path))
    });
    boards
}

/// Case-insensitive search over title, description and path.
///
/// An empty or whitespace-only query returns a copy of every entry. Results
/// keep the order of `entries`.
pub fn search(entries: &[BoardEntry], query: &str) -> Vec<BoardEntry> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return entries.to_vec();
    }
    entries
        .iter()
        .filter(|entry| {
            entry.title.to_lowercase().contains(&query)
                || entry.description.to_lowercase().contains(&query)
                || entry
                    .path
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&query)
        })
        .cloned()
        .collect()
}

/// The most recently modified `limit` boards, newest first.
pub fn recent(entries: &[BoardEntry], limit: usize) -> Vec<BoardEntry> {
    let mut recent = entries.to_vec();
    recent.sort_by(|a, b| {
        b.modified_ms
            .cmp(&a.modified_ms)
            .then_with(|| a.path.cmp(&b.path))
    });
    recent.truncate(limit);
    recent
}

/// Find an entry by path.
///
/// Exact path equality is tried first. If that fails, both paths are
/// canonicalised so that `./`, symlinks and absolute-versus-relative spellings
/// still match.
pub fn find_by_path<'a, P: AsRef<Path>>(
    entries: &'a [BoardEntry],
    path: P,
) -> Option<&'a BoardEntry> {
    let path = path.as_ref();
    if let Some(entry) = entries.iter().find(|entry| entry.path == path) {
        return Some(entry);
    }
    let target = path.canonicalize().ok()?;
    entries.iter().find(|entry| {
        entry
            .path
            .canonicalize()
            .map(|candidate| candidate == target)
            .unwrap_or(false)
    })
}

// ---------------------------------------------------------------------------
// Internals
// ---------------------------------------------------------------------------

fn is_board_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("chartcraft"))
        .unwrap_or(false)
}

fn read_board(path: &Path) -> Option<BoardEntry> {
    let metadata = std::fs::metadata(path).ok()?;
    let modified_ms = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0);

    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let header = value.as_object()?;

    if let Some(format) = header.get("format") {
        let valid = format
            .as_str()
            .map(|format| format.is_empty() || format.eq_ignore_ascii_case("chartcraft"))
            .unwrap_or(false);
        if !valid {
            return None;
        }
    }

    let title = header
        .get("title")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let title = if title.is_empty() {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .map(|stem| stem.trim().to_string())
            .filter(|stem| !stem.is_empty())
            .unwrap_or_else(|| "Untitled board".to_string())
    } else {
        title
    };
    let description = header
        .get("description")
        .and_then(|value| value.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let pages = header.get("pages").and_then(|value| value.as_array());
    let page_count = pages.map(|pages| pages.len()).unwrap_or(0);
    let node_count: usize = pages
        .map(|pages| {
            pages
                .iter()
                .map(|page| {
                    page.get("nodes")
                        .and_then(|value| value.as_array())
                        .map(|nodes| nodes.len())
                        .unwrap_or(0)
                })
                .sum()
        })
        .unwrap_or(0);

    Some(BoardEntry {
        path: path.to_path_buf(),
        title,
        description,
        modified_ms,
        page_count,
        node_count,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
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

    fn write_json(path: &Path, value: &Value) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    }

    fn entry(path: &str, title: &str, description: &str, modified_ms: u64) -> BoardEntry {
        BoardEntry {
            path: PathBuf::from(path),
            title: title.to_string(),
            description: description.to_string(),
            modified_ms,
            page_count: 1,
            node_count: 0,
        }
    }

    #[test]
    fn scan_finds_boards_and_skips_build_and_hidden_dirs() {
        let temp = TempDir::new("library-scan");
        let root = temp.path();

        write_json(
            &root.join("alpha.chartcraft"),
            &json!({
                "format": "chartcraft",
                "version": 1,
                "title": "Alpha Plan",
                "description": "Launch planning",
                "pages": [
                    {"id": "p1", "name": "Page 1", "nodes": [{"id": "n1"}, {"id": "n2"}]},
                    {"id": "p2", "name": "Page 2", "nodes": []}
                ]
            }),
        );
        write_json(
            &root.join("nested").join("beta.chartcraft"),
            &json!({
                "title": "Beta Review",
                "description": "Design review",
                "pages": [
                    {"id": "p3", "name": "Only page", "nodes": [
                        {"id": "n1"}, {"id": "n2"}, {"id": "n3"}
                    ]}
                ]
            }),
        );
        write_json(
            &root.join("target").join("ignored.chartcraft"),
            &json!({"title": "Build output"}),
        );
        write_json(
            &root.join(".hidden").join("ignored.chartcraft"),
            &json!({"title": "Hidden"}),
        );
        write_json(
            &root.join("fake.chartcraft"),
            &json!({"format": "something-else", "title": "Not a board"}),
        );
        std::fs::write(root.join("broken.chartcraft"), "{not json").unwrap();
        std::fs::write(root.join("notes.txt"), "not a board").unwrap();

        let entries = scan(root);
        assert_eq!(entries.len(), 2);
        assert!(entries
            .iter()
            .all(|entry| !entry.path.ends_with("ignored.chartcraft")));
        assert!(!entries.iter().any(|entry| entry.title == "Not a board"));

        let alpha = find_by_path(&entries, root.join("alpha.chartcraft")).expect("alpha board");
        assert_eq!(alpha.title, "Alpha Plan");
        assert_eq!(alpha.description, "Launch planning");
        assert_eq!(alpha.page_count, 2);
        assert_eq!(alpha.node_count, 2);
        assert!(!alpha.path.is_relative());

        let beta = find_by_path(&entries, root.join("nested").join("beta.chartcraft"))
            .expect("beta board");
        assert_eq!(beta.title, "Beta Review");
        assert_eq!(beta.description, "Design review");
        assert_eq!(beta.page_count, 1);
        assert_eq!(beta.node_count, 3);

        assert!(scan(&root.join("missing")).is_empty());
    }

    #[test]
    fn scan_stops_at_the_depth_limit() {
        let temp = TempDir::new("library-depth");
        let mut deep = temp.path().to_path_buf();
        for index in 0..=MAX_SCAN_DEPTH {
            deep = deep.join(format!("d{index}"));
        }
        write_json(&deep.join("too-deep.chartcraft"), &json!({"title": "Too deep"}));
        write_json(
            &temp.path().join("shallow.chartcraft"),
            &json!({"title": "Shallow"}),
        );

        let entries = scan(temp.path());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "Shallow");
    }

    #[test]
    fn search_matches_title_description_and_path_case_insensitively() {
        let entries = vec![
            entry("boards/alpha.chartcraft", "Alpha Plan", "Launch planning", 100),
            entry("boards/beta.chartcraft", "Beta Review", "Design review", 300),
        ];

        let by_title = search(&entries, "alpha");
        assert_eq!(by_title.len(), 1);
        assert_eq!(by_title[0].title, "Alpha Plan");

        let by_description = search(&entries, "LAUNCH");
        assert_eq!(by_description.len(), 1);
        assert_eq!(by_description[0].title, "Alpha Plan");

        let by_path = search(&entries, "boards/beta");
        assert_eq!(by_path.len(), 1);
        assert_eq!(by_path[0].title, "Beta Review");

        assert!(search(&entries, "gamma").is_empty());
        assert_eq!(search(&entries, "   ").len(), entries.len());
    }

    #[test]
    fn recent_is_newest_first_and_respects_the_limit() {
        let entries = vec![
            entry("boards/middle.chartcraft", "Middle", "", 200),
            entry("boards/old.chartcraft", "Old", "", 100),
            entry("boards/new.chartcraft", "New", "", 400),
        ];

        let top = recent(&entries, 2);
        assert_eq!(top.len(), 2);
        assert_eq!(top[0].title, "New");
        assert_eq!(top[1].title, "Middle");

        assert!(recent(&entries, 0).is_empty());
        assert_eq!(recent(&entries, 10).len(), 3);
    }

    #[test]
    fn find_by_path_uses_exact_and_canonical_paths() {
        let entries = vec![
            entry("boards/alpha.chartcraft", "Alpha Plan", "", 100),
            entry("boards/beta.chartcraft", "Beta Review", "", 200),
        ];

        let found = find_by_path(&entries, "boards/beta.chartcraft").expect("beta");
        assert_eq!(found.title, "Beta Review");
        assert!(find_by_path(&entries, Path::new("boards/missing.chartcraft")).is_none());
    }
}

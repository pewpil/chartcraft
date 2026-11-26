//! Saving, loading and image import for `.chartcraft` boards.

use std::path::Path;

use base64::Engine;
use serde_json::Value;

use crate::model::{Document, Layer, Page};

pub fn load(path: &Path) -> Result<Document, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let mut doc: Document = serde_json::from_str(&text)
        .map_err(|e| format!("{} is not a valid .chartcraft board: {e}", path.display()))?;
    normalise(&mut doc);
    Ok(doc)
}

pub fn load_from_str(text: &str) -> Result<Document, String> {
    let mut doc: Document =
        serde_json::from_str(text).map_err(|e| format!("not a valid .chartcraft board: {e}"))?;
    normalise(&mut doc);
    Ok(doc)
}

pub fn save(doc: &Document, path: &Path) -> Result<(), String> {
    let mut copy = doc.clone();
    copy.touch();
    let json = serde_json::to_string_pretty(&copy)
        .map_err(|e| format!("could not serialise board: {e}"))?;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("could not create {}: {e}", parent.display()))?;
        }
    }
    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|e| e.to_str()).unwrap_or("chartcraft")
    ));
    std::fs::write(&tmp, json.as_bytes())
        .map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("could not save {}: {e}", path.display())
    })
}

pub fn normalise(doc: &mut Document) {
    if doc.format.is_empty() {
        doc.format = "chartcraft".into();
    }
    if doc.version == 0 {
        doc.version = crate::model::FORMAT_VERSION;
    }
    if doc.pages.is_empty() {
        doc.add_page("Page 1");
    }
    let mut max_id = 0u64;
    for ch in doc
        .pages
        .iter()
        .flat_map(|p| {
            p.layers
                .iter()
                .map(|l| l.id.clone())
                .chain(p.nodes.iter().map(|n| n.id.clone()))
                .chain(p.connectors.iter().map(|c| c.id.clone()))
        })
        .chain(std::iter::once(doc.pages[0].id.clone()))
    {
        let digits: String = ch.chars().skip_while(|c| !c.is_ascii_digit()).collect();
        if let Ok(v) = digits.parse::<u64>() {
            max_id = max_id.max(v);
        }
    }
    if doc.next_id <= max_id {
        doc.next_id = max_id + 1;
    }
    for idx in 0..doc.pages.len() {
        if doc.pages[idx].layers.is_empty() {
            let lid = doc.alloc_id("l");
            doc.pages[idx].layers.push(Layer::new(lid, "Layer 1"));
        }
    }
    for page in &mut doc.pages {
        let first = page.layers[0].id.clone();
        let layer_ids: Vec<String> = page.layers.iter().map(|l| l.id.clone()).collect();
        for node in &mut page.nodes {
            if !layer_ids.contains(&node.layer) {
                node.layer = first.clone();
            }
            if node.w < 1.0 {
                node.w = 100.0;
            }
            if node.h < 1.0 {
                node.h = 60.0;
            }
        }
        for conn in &mut page.connectors {
            if !layer_ids.contains(&conn.layer) {
                conn.layer = first.clone();
            }
        }
        if page.grid_size < 4.0 {
            page.grid_size = 20.0;
        }
    }
    if doc.active_page >= doc.pages.len() {
        doc.active_page = 0;
    }
    if doc.title.is_empty() {
        doc.title = "Untitled board".into();
    }
    if doc.theme.is_empty() {
        doc.theme = "light".into();
    }
}

pub fn image_data_url(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("could not read image {}: {e}", path.display()))?;
    if bytes.len() > 20 * 1024 * 1024 {
        return Err("image is larger than 20 MB".into());
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    };
    if let Some(mime) = mime {
        let payload = base64::engine::general_purpose::STANDARD.encode(&bytes);
        return Ok(format!("data:{mime};base64,{payload}"));
    }
    // Anything else: decode with the image crate and normalise to PNG.
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("could not decode image {}: {e}", path.display()))?;
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .map_err(|e| format!("could not convert image: {e}"))?;
    let payload = base64::engine::general_purpose::STANDARD.encode(&png);
    Ok(format!("data:image/png;base64,{payload}"))
}

pub fn document_from_value(value: Value) -> Result<Document, String> {
    let mut doc: Document =
        serde_json::from_value(value).map_err(|e| format!("not a valid board: {e}"))?;
    normalise(&mut doc);
    Ok(doc)
}

pub fn value_from_document(doc: &Document) -> Value {
    serde_json::to_value(doc).unwrap_or(Value::Null)
}

pub fn page_titles(doc: &Document) -> Vec<String> {
    doc.pages.iter().map(|p: &Page| p.name.clone()).collect()
}

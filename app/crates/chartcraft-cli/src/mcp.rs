//! Minimal stdio MCP server for ChartCraft boards.
//!
//! Supports both newline-delimited JSON (the transport used by most modern
//! clients) and `Content-Length` framed messages. Tools are thin wrappers over
//! the same command registry the GUI and CLI use.

use std::io::{BufRead, Read, Write};
use std::path::PathBuf;

use chartcraft_core::commands;
use chartcraft_core::io;
use chartcraft_core::model::{shape_def, Document};
use serde_json::{json, Value};

struct Session {
    doc: Document,
    path: Option<PathBuf>,
}

pub fn run(raw: &[String]) -> Result<(), String> {
    let mut path: Option<PathBuf> = std::env::var("CHARTCRAFT_BOARD").ok().map(PathBuf::from);
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--file" || raw[i] == "-f" {
            if i + 1 < raw.len() {
                path = Some(PathBuf::from(&raw[i + 1]));
                i += 1;
            }
        }
        i += 1;
    }
    let doc = if let Some(p) = &path {
        if p.exists() {
            io::load(p)?
        } else {
            Document::new("ChartCraft MCP board")
        }
    } else {
        Document::new("ChartCraft MCP board")
    };
    let mut session = Session { doc, path };

    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    loop {
        let mut first = String::new();
        let n = reader
            .read_line(&mut first)
            .map_err(|e| format!("could not read stdin: {e}"))?;
        if n == 0 {
            break;
        }
        let trimmed = first.trim_end();
        if trimmed.is_empty() {
            continue;
        }
        let (body, framed) = if trimmed.to_ascii_lowercase().starts_with("content-length:") {
            let len: usize = trimmed
                .split_once(':')
                .and_then(|(_, v)| v.trim().parse().ok())
                .ok_or_else(|| "bad Content-Length header".to_string())?;
            // Consume any remaining headers.
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).map_err(|e| e.to_string())?;
                if header.trim().is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; len];
            reader.read_exact(&mut buf).map_err(|e| e.to_string())?;
            (String::from_utf8_lossy(&buf).to_string(), true)
        } else {
            (trimmed.to_string(), false)
        };
        let request: Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0", "id": Value::Null,
                    "error": {"code": -32700, "message": format!("parse error: {e}")}
                });
                write_message(&mut out, &err, framed)?;
                continue;
            }
        };
        if let Some(response) = handle(&mut session, &request) {
            write_message(&mut out, &response, framed)?;
        }
    }
    Ok(())
}

fn write_message(out: &mut impl Write, message: &Value, framed: bool) -> Result<(), String> {
    let body = serde_json::to_string(message).map_err(|e| e.to_string())?;
    if framed {
        write!(out, "Content-Length: {}\r\n\r\n", body.len()).map_err(|e| e.to_string())?;
        out.write_all(body.as_bytes()).map_err(|e| e.to_string())?;
    } else {
        writeln!(out, "{body}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

fn handle(session: &mut Session, req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let is_notification = id.is_none();
    let result: Result<Value, (i64, String)> = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {"tools": {"listChanged": false}},
            "serverInfo": {"name": "chartcraft", "version": chartcraft_core::VERSION},
            "instructions": "ChartCraft is an offline diagramming and whiteboard workspace. Create a board, add shapes/connectors/sticky notes/text/pages, then export PNG or SVG. Boards are saved as .chartcraft JSON."
        })),
        "notifications/initialized" | "notifications/cancelled" => return None,
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools()})),
        "tools/call" => call_tool(session, req.get("params").cloned().unwrap_or_else(|| json!({}))),
        "resources/list" => Ok(json!({"resources": []})),
        "prompts/list" => Ok(json!({"prompts": []})),
        _ => Err((-32601, format!("method not found: {method}"))),
    };
    if is_notification {
        return None;
    }
    let id = id.unwrap_or(Value::Null);
    Some(match result {
        Ok(value) => json!({"jsonrpc": "2.0", "id": id, "result": value}),
        Err((code, message)) => {
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
        }
    })
}

fn text_result(value: Value) -> Value {
    let text = serde_json::to_string_pretty(&value).unwrap_or_default();
    json!({"content": [{"type": "text", "text": text}]})
}

fn error_result(message: impl Into<String>) -> Value {
    json!({"content": [{"type": "text", "text": message.into()}], "isError": true})
}

fn tool(
    name: &str,
    description: &str,
    properties: Value,
    required: &[&str],
) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": true
        }
    })
}

fn tools() -> Vec<Value> {
    vec![
        tool("create_board", "Create a new ChartCraft board, optionally from a template. Without path the board is unsaved; with path it saves immediately and refuses to overwrite unless force is true.", json!({
            "title": {"type": "string", "description": "Board title"},
            "template": {"type": "string", "description": "Template id, e.g. flowchart, mind_map, retro, kanban, org_chart"},
            "theme": {"type": "string", "enum": ["light", "dark"]},
            "path": {"type": "string", "description": "Where to save the .chartcraft file"},
            "force": {"type": "boolean", "description": "Overwrite an existing file at path (default false)"}
        }), &[]),
        tool("open_board", "Open an existing .chartcraft board and make it the active board.", json!({
            "path": {"type": "string"}
        }), &["path"]),
        tool("save_board", "Save the active board, optionally to a new path.", json!({
            "path": {"type": "string"}
        }), &[]),
        tool("get_board", "Read the active board. Use include_objects for every node and connector. An unknown page is an error.", json!({
            "include_objects": {"type": "boolean"},
            "page": {"type": ["integer", "string"], "description": "Page index, id or name"}
        }), &[]),
        tool("inspect_board", "Summarise the board: pages, object counts, layers and comments.", json!({}), &[]),
        tool("add_shape", "Add a shape-library shape, frame or line. kind is required and validated with list_shapes. For kind freehand, pass points [[x,y], ...].", json!({
            "kind": {"type": "string", "description": "Required shape kind from list_shapes, or freehand with points"},
            "points": {"type": "array", "description": "Freehand points [[x,y], ...]; required when kind is freehand", "items": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2}, "minItems": 2},
            "x": {"type": "number"}, "y": {"type": "number"},
            "w": {"type": "number"}, "h": {"type": "number"},
            "text": {"type": "string"},
            "fill": {"type": "string", "description": "Hex colour or gradient object"},
            "stroke": {"type": "string"},
            "font_size": {"type": "number"},
            "page": {"type": ["integer", "string"]},
            "layer": {"type": "string"}
        }), &["kind"]),
        tool("update_shape", "Update a shape's position, size, text, fill, line or text style.", json!({
            "id": {"type": "string"},
            "x": {"type": "number"}, "y": {"type": "number"},
            "w": {"type": "number"}, "h": {"type": "number"},
            "text": {"type": "string"},
            "fill": {"type": "string"}, "stroke": {"type": "string"},
            "font_size": {"type": "number"}, "bold": {"type": "boolean"},
            "rotation": {"type": "number"}, "opacity": {"type": "number"},
            "locked": {"type": "boolean"}, "hidden": {"type": "boolean"},
            "layer": {"type": "string"}
        }), &["id"]),
        tool("delete_shape", "Delete a shape and any connectors attached to it.", json!({
            "id": {"type": "string"}
        }), &["id"]),
        tool("add_sticky", "Add a sticky note to the whiteboard.", json!({
            "text": {"type": "string"},
            "x": {"type": "number"}, "y": {"type": "number"},
            "w": {"type": "number"}, "h": {"type": "number"},
            "color": {"type": "string", "description": "Pastel hex colour"},
            "page": {"type": ["integer", "string"]}
        }), &["text"]),
        tool("add_text", "Add standalone text.", json!({
            "text": {"type": "string"},
            "x": {"type": "number"}, "y": {"type": "number"},
            "w": {"type": "number"}, "h": {"type": "number"},
            "size": {"type": "number"}, "color": {"type": "string"},
            "bold": {"type": "boolean"}, "align": {"type": "string"},
            "page": {"type": ["integer", "string"]}
        }), &["text"]),
        tool("add_connector", "Connect two shapes with a straight, elbow or curved connector.", json!({
            "from": {"type": "string", "description": "Source node id"},
            "to": {"type": "string", "description": "Target node id"},
            "label": {"type": "string"},
            "routing": {"type": "string", "enum": ["straight", "elbow", "curved"]},
            "stroke": {"type": "string"},
            "width": {"type": "number"},
            "start_arrow": {"type": "string"},
            "end_arrow": {"type": "string"},
            "page": {"type": ["integer", "string"]}
        }), &["from", "to"]),
        tool("update_connector", "Change a connector's label, routing, colour or arrows.", json!({
            "id": {"type": "string"},
            "label": {"type": "string"},
            "routing": {"type": "string"},
            "stroke": {"type": "string"},
            "width": {"type": "number"},
            "start_arrow": {"type": "string"},
            "end_arrow": {"type": "string"}
        }), &["id"]),
        tool("delete_connector", "Delete a connector.", json!({
            "id": {"type": "string"}
        }), &["id"]),
        tool("add_page", "Add a page to the board.", json!({
            "name": {"type": "string"}
        }), &[]),
        tool("list_pages", "List pages with ids and object counts.", json!({}), &[]),
        tool("set_page", "Make a page active.", json!({
            "page": {"type": ["integer", "string"]}
        }), &["page"]),
        tool("export_board", "Export the active board as PNG or SVG.", json!({
            "path": {"type": "string"},
            "format": {"type": "string", "enum": ["png", "svg"]},
            "page": {"type": ["integer", "string"]},
            "scale": {"type": "number"},
            "padding": {"type": "number"}
        }), &["path"]),
        tool("list_templates", "List the template gallery.", json!({}), &[]),
        tool("list_shapes", "List the shape library, optionally filtered by category.", json!({
            "category": {"type": "string"}
        }), &[]),
        tool("list_commands", "List every command and its arguments.", json!({
            "filter": {"type": "string"}
        }), &[]),
        tool("run_command", "Run any ChartCraft command by name with JSON args.", json!({
            "command": {"type": "string"},
            "args": {"type": "object"}
        }), &["command"]),
    ]
}

fn call_tool(session: &mut Session, params: Value) -> Result<Value, (i64, String)> {
    let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let outcome = call_tool_inner(session, name, &args);
    Ok(match outcome {
        Ok(v) => text_result(v),
        Err(e) => error_result(e),
    })
}

fn call_tool_inner(session: &mut Session, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "create_board" => {
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("Untitled board");
            let mut doc = Document::new(title);
            if let Some(theme) = args.get("theme").and_then(|v| v.as_str()) {
                doc.theme = theme.to_string();
            }
            if let Some(template) = args.get("template").and_then(|v| v.as_str()) {
                chartcraft_core::templates::apply_template(&mut doc, template, false)?;
            }
            let force = args
                .get("force")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                let p = board_path(path);
                if p.exists() && !force {
                    return Err(format!(
                        "{} already exists (pass force: true to overwrite)",
                        p.display()
                    ));
                }
                io::save(&doc, &p)?;
                session.path = Some(p.clone());
                session.doc = doc;
                return Ok(json!({"ok": true, "path": p, "title": title}));
            }
            session.path = None;
            session.doc = doc;
            Ok(json!({"ok": true, "title": title, "path": null}))
        }
        "open_board" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or("path is required")?;
            let p = board_path(path);
            session.doc = io::load(&p)?;
            session.path = Some(p.clone());
            Ok(json!({"ok": true, "path": p, "title": session.doc.title}))
        }
        "save_board" => {
            if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                session.path = Some(board_path(path));
            }
            let path = session
                .path
                .clone()
                .ok_or("no board path yet; pass path to save_board")?;
            io::save(&session.doc, &path)?;
            Ok(json!({"ok": true, "path": path}))
        }
        "get_board" => {
            let include = args
                .get("include_objects")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let selected_page = args
                .get("page")
                .filter(|v| !v.is_null())
                .map(|v| resolve_page(&session.doc, v))
                .transpose()?;
            if !include {
                return commands::execute(&mut session.doc, "board.summary", args);
            }
            let pages: Vec<Value> = session
                .doc
                .pages
                .iter()
                .enumerate()
                .filter(|(i, _)| selected_page.map_or(true, |selected| selected == *i))
                .map(|(i, p)| {
                    let nodes: Vec<Value> = p
                        .nodes
                        .iter()
                        .map(|n| {
                            let mut v = serde_json::to_value(n).unwrap_or(Value::Null);
                            if let Value::Object(o) = &mut v {
                                o.insert("page".into(), json!(i));
                            }
                            v
                        })
                        .collect();
                    let connectors: Vec<Value> = p
                        .connectors
                        .iter()
                        .map(|c| serde_json::to_value(c).unwrap_or(Value::Null))
                        .collect();
                    json!({
                        "index": i, "id": p.id, "name": p.name,
                        "background": p.background, "grid": p.grid,
                        "layers": p.layers, "nodes": nodes,
                        "connectors": connectors, "comments": p.comments
                    })
                })
                .collect();
            Ok(json!({
                "format": session.doc.format, "version": session.doc.version,
                "title": session.doc.title, "theme": session.doc.theme,
                "active_page": session.doc.active_page, "pages": pages,
                "data_tables": session.doc.data_tables,
                "conditional_rules": session.doc.conditional_rules,
                "facilitation": session.doc.facilitation
            }))
        }
        "inspect_board" => commands::execute(&mut session.doc, "board.summary", args),
        "add_shape" => add_shape_tool(session, args),
        "update_shape" => mutating(session, "shape.update", args),
        "delete_shape" => mutating(session, "shape.delete", args),
        "add_sticky" => mutating(session, "sticky.add", args),
        "add_text" => mutating(session, "text.add", args),
        "add_connector" => mutating(session, "connector.add", args),
        "update_connector" => mutating(session, "connector.update", args),
        "delete_connector" => mutating(session, "connector.delete", args),
        "add_page" => mutating(session, "page.add", args),
        "list_pages" => {
            let pages: Vec<Value> = session
                .doc
                .pages
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    json!({
                        "index": i, "id": p.id, "name": p.name,
                        "nodes": p.nodes.len(), "connectors": p.connectors.len(),
                        "layers": p.layers.len(), "active": i == session.doc.active_page
                    })
                })
                .collect();
            Ok(json!({"pages": pages}))
        }
        "set_page" => mutating(session, "page.select", args),
        "export_board" => {
            let result = commands::execute(&mut session.doc, "export", args)?;
            Ok(result)
        }
        "list_templates" => commands::execute(&mut session.doc, "template.list", args),
        "list_shapes" => commands::execute(&mut session.doc, "shape.list", args),
        "list_commands" => {
            let filter = args
                .get("filter")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let specs: Vec<Value> = commands::command_specs()
                .iter()
                .filter(|s| {
                    filter.is_empty()
                        || s.name.to_ascii_lowercase().contains(&filter)
                        || s.summary.to_ascii_lowercase().contains(&filter)
                })
                .map(|s| {
                    json!({
                        "name": s.name, "category": s.category, "summary": s.summary,
                        "args": s.args.iter().map(|(n,d)| json!({"name":n,"description":d})).collect::<Vec<_>>(),
                        "example": s.example
                    })
                })
                .collect();
            Ok(json!({"commands": specs}))
        }
        "run_command" => {
            let command = args
                .get("command")
                .and_then(|v| v.as_str())
                .ok_or("command is required")?;
            let cargs = args.get("args").cloned().unwrap_or_else(|| json!({}));
            mutating(session, command, &cargs)
        }
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn resolve_page(doc: &Document, value: &Value) -> Result<usize, String> {
    match value {
        Value::Number(number) => {
            let index = number
                .as_u64()
                .ok_or("page must be a non-negative integer")? as usize;
            if index < doc.pages.len() {
                Ok(index)
            } else {
                Err(format!(
                    "page index {index} is out of range (board has {} page{})",
                    doc.pages.len(),
                    if doc.pages.len() == 1 { "" } else { "s" }
                ))
            }
        }
        Value::String(raw) => {
            if let Ok(index) = raw.parse::<usize>() {
                if index < doc.pages.len() {
                    return Ok(index);
                }
                return Err(format!(
                    "page index {index} is out of range (board has {} page{})",
                    doc.pages.len(),
                    if doc.pages.len() == 1 { "" } else { "s" }
                ));
            }
            doc.pages
                .iter()
                .position(|page| page.id == *raw || page.name == *raw)
                .ok_or_else(|| format!("unknown page '{raw}' (use an index, id or name)"))
        }
        _ => Err("page must be an index, id or name".into()),
    }
}

fn has_freehand_points(args: &Value) -> bool {
    args.get("points")
        .and_then(|value| value.as_array())
        .map(|points| {
            points
                .iter()
                .filter(|point| {
                    point
                        .as_array()
                        .map(|pair| {
                            pair.len() >= 2
                                && pair[0].is_number()
                                && pair[1].is_number()
                        })
                        .unwrap_or(false)
                })
                .count()
                >= 2
        })
        .unwrap_or(false)
}

fn add_shape_tool(session: &mut Session, args: &Value) -> Result<Value, String> {
    let kind = args
        .get("kind")
        .and_then(|value| value.as_str())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or("kind is required; call list_shapes for valid shape ids")?;
    let mut args = args.clone();
    if let Some(object) = args.as_object_mut() {
        object.insert("kind".into(), json!(kind));
    }
    if kind == "freehand" {
        if !has_freehand_points(&args) {
            return Err(
                "freehand needs points as [[x,y], ...] with at least two points; \
                 alternatively use run_command with freehand.add"
                    .into(),
            );
        }
        return mutating(session, "freehand.add", &args);
    }
    if chartcraft_core::shapes_extra::shape_def_including_extra(&kind).is_none() {
        return Err(format!(
            "unknown shape kind '{kind}'; call list_shapes for valid ids, \
             or use run_command for arbitrary commands"
        ));
    }
    mutating(session, "shape.add", &args)
}

fn mutating(session: &mut Session, command: &str, args: &Value) -> Result<Value, String> {
    let result = commands::execute(&mut session.doc, command, args)?;
    if let Some(path) = &session.path {
        io::save(&session.doc, path)?;
    }
    Ok(result)
}

fn board_path(path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.extension().is_none() {
        p.with_extension("chartcraft")
    } else {
        p
    }
}

//! The ChartCraft command registry.
//!
//! The GUI, `chartcraft-cli` and the MCP server all dispatch through
//! [`execute`], which means a behaviour only has to be written once.

use serde_json::{json, Value};

use crate::data;
use crate::geometry;
use crate::model::*;
use crate::render::{self, ExportOptions};

#[derive(Clone, Debug)]
pub struct CommandSpec {
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub args: &'static [(&'static str, &'static str)],
    pub example: &'static str,
}

const fn c(
    name: &'static str,
    category: &'static str,
    summary: &'static str,
    args: &'static [(&'static str, &'static str)],
    example: &'static str,
) -> CommandSpec {
    CommandSpec {
        name,
        category,
        summary,
        args,
        example,
    }
}

pub fn command_specs() -> Vec<CommandSpec> {
    use std::sync::OnceLock;
    static SPECS: OnceLock<Vec<CommandSpec>> = OnceLock::new();
    SPECS
        .get_or_init(|| {
            vec![
                c("document.new", "Board", "Create a new board, optionally from a template.", &[("title","Board title"),("template","Template id"),("theme","light or dark")], r##"{"title":"My board"}"##),
                c("document.rename", "Board", "Rename the board.", &[("title","New title")], r##"{"title":"Q4 planning"}"##),
                c("document.describe", "Board", "Set the board description.", &[("description","Short description")], r##"{"description":"Launch plan"}"##),
                c("document.theme", "Board", "Switch the board theme.", &[("theme","light or dark")], r##"{"theme":"dark"}"##),
                c("document.save", "Board", "Save the board as .chartcraft JSON.", &[("path","Destination file")], r##"{"path":"board.chartcraft"}"##),
                c("board.summary", "Board", "Summarise pages, nodes and connectors.", &[], "{}"),
                c("template.apply", "Board", "Open a template into a new page or replace the current page.", &[("template","Template id"),("new_page","true to add a page (default true)")], r##"{"template":"flowchart","new_page":true}"##),
                c("template.list", "Board", "List the built-in template gallery.", &[], "{}"),
                c("shape.list", "Board", "List every shape in the shape library.", &[("category","Optional category filter")], r##"{"category":"flowchart"}"##),
                c("shape.add", "Shapes", "Add a shape, text, sticky note, frame or line to a page.", &[("kind","Shape kind"),("x","Left"),("y","Top"),("w","Width"),("h","Height"),("text","Label"),("fill","Fill colour or object"),("stroke","Line colour"),("layer","Layer id or name"),("page","Page index, id or name")], r##"{"kind":"rectangle","x":80,"y":80,"text":"Start","fill":"#dedeff"}"##),
                c("shape.update", "Shapes", "Update one or more objects.", &[("id","Object id"),("ids","Array of object ids"),("text","New text"),("x","Left"),("y","Top"),("w","Width"),("h","Height"),("rotation","Degrees"),("fill","Fill"),("stroke","Line colour"),("font_size","Text size"),("bold","true or false")], r##"{"id":"n4","text":"Reviewed","fill":"#b8f5ed"}"##),
                c("shape.delete", "Shapes", "Delete objects.", &[("id","Object id"),("ids","Array of object ids")], r##"{"ids":["n2","n3"]}"##),
                c("shape.duplicate", "Shapes", "Duplicate objects with a small offset.", &[("id","Object id"),("ids","Array of ids"),("dx","Offset x"),("dy","Offset y")], r##"{"id":"n2","dx":24,"dy":24}"##),
                c("shape.move", "Shapes", "Move objects by a delta or to a position.", &[("id","Object id"),("ids","Array of ids"),("dx","Delta x"),("dy","Delta y"),("x","Absolute x"),("y","Absolute y")], r##"{"ids":["n2"],"dx":40}"##),
                c("shape.resize", "Shapes", "Resize an object.", &[("id","Object id"),("w","Width"),("h","Height")], r##"{"id":"n2","w":220,"h":110}"##),
                c("shape.rotate", "Shapes", "Rotate objects by degrees.", &[("id","Object id"),("ids","Array of ids"),("angle","Degrees")], r##"{"id":"n2","angle":15}"##),
                c("shape.align", "Arrange", "Align objects to their selection bounds.", &[("ids","Object ids"),("mode","left, hcenter, right, top, vcenter or bottom")], r##"{"ids":["n2","n3"],"mode":"top"}"##),
                c("shape.distribute", "Arrange", "Space objects evenly.", &[("ids","Object ids"),("axis","horizontal or vertical")], r##"{"ids":["n2","n3","n4"],"axis":"horizontal"}"##),
                c("shape.order", "Arrange", "Change z-order.", &[("ids","Object ids"),("mode","front, forward, backward or back")], r##"{"ids":["n2"],"mode":"front"}"##),
                c("shape.group", "Arrange", "Group objects so they move and select together.", &[("ids","Object ids"),("group","Optional group id")], r##"{"ids":["n2","n3"]}"##),
                c("shape.ungroup", "Arrange", "Ungroup objects.", &[("ids","Object ids")], r##"{"ids":["n2","n3"]}"##),
                c("shape.lock", "Arrange", "Lock or unlock objects.", &[("ids","Object ids"),("locked","true or false")], r##"{"ids":["n2"],"locked":true}"##),
                c("shape.hide", "Arrange", "Hide or show objects.", &[("ids","Object ids"),("hidden","true or false")], r##"{"ids":["n2"],"hidden":true}"##),
                c("text.add", "Text", "Add standalone text.", &[("text","Text"),("x","Left"),("y","Top"),("w","Width"),("h","Height"),("size","Font size"),("color","Text colour")], r##"{"text":"Launch plan","x":60,"y":40,"size":28}"##),
                c("text.set", "Text", "Replace the text of an object.", &[("id","Object id"),("text","New text")], r##"{"id":"n2","text":"Ready"}"##),
                c("sticky.add", "Text", "Add a sticky note.", &[("text","Note text"),("x","Left"),("y","Top"),("w","Size"),("h","Size"),("color","Pastel colour")], r##"{"text":"Ship it","x":200,"y":120,"color":"#ffd6e8"}"##),
                c("frame.add", "Text", "Add a frame around a region.", &[("text","Frame label"),("x","Left"),("y","Top"),("w","Width"),("h","Height")], r##"{"text":"Onboarding","x":40,"y":120,"w":520,"h":320}"##),
                c("image.add", "Text", "Import an image from a path or data URL.", &[("path","Image file"),("data","Data URL"),("x","Left"),("y","Top"),("w","Width"),("h","Height")], r##"{"path":"logo.png","x":80,"y":80}"##),
                c("freehand.add", "Text", "Add a freehand drawing.", &[("points","Array of [x,y] points"),("stroke","Colour"),("width","Stroke width")], r##"{"points":[[0,0],[20,30],[60,10]]}"##),
                c("connector.add", "Connectors", "Connect two objects or points.", &[("from","Node id"),("to","Node id"),("from_point","{x,y}"),("to_point","{x,y}"),("routing","straight, elbow or curved"),("label","Label"),("stroke","Colour"),("end_arrow","Arrow style")], r##"{"from":"n2","to":"n3","label":"Yes","routing":"elbow"}"##),
                c("connector.update", "Connectors", "Update a connector.", &[("id","Connector id"),("label","Label"),("routing","Route"),("stroke","Colour"),("width","Line width"),("start_arrow","Arrow"),("end_arrow","Arrow")], r##"{"id":"c9","routing":"curved","label":"approved"}"##),
                c("connector.delete", "Connectors", "Delete a connector.", &[("id","Connector id")], r##"{"id":"c9"}"##),
                c("page.add", "Pages", "Add a page.", &[("name","Page name"),("index","Insert position")], r##"{"name":"Roadmap"}"##),
                c("page.rename", "Pages", "Rename a page.", &[("page","Page index, id or name"),("name","New name")], r##"{"page":0,"name":"Overview"}"##),
                c("page.duplicate", "Pages", "Duplicate a page and all of its objects.", &[("page","Page index, id or name")], r##"{"page":0}"##),
                c("page.delete", "Pages", "Delete a page.", &[("page","Page index, id or name")], r##"{"page":1}"##),
                c("page.reorder", "Pages", "Move a page.", &[("page","Page index, id or name"),("to","New index")], r##"{"page":0,"to":1}"##),
                c("page.select", "Pages", "Make a page active.", &[("page","Page index, id or name")], r##"{"page":1}"##),
                c("page.update", "Pages", "Change the background or dot grid.", &[("page","Page"),("background","Colour"),("grid","true or false"),("grid_size","Grid spacing")], r##"{"grid":false}"##),
                c("layer.add", "Layers", "Add a layer.", &[("name","Layer name")], r##"{"name":"Annotations"}"##),
                c("layer.update", "Layers", "Rename, hide or lock a layer.", &[("layer","Layer id or name"),("name","New name"),("visible","true or false"),("locked","true or false")], r##"{"layer":"Annotations","locked":true}"##),
                c("layer.duplicate", "Layers", "Duplicate a layer with all of its objects.", &[("layer","Layer id or name"),("name","New layer name")], r##"{"layer":"l2","name":"Annotations copy"}"##),
                c("layer.delete", "Layers", "Delete a layer, moving its objects to the first layer.", &[("layer","Layer id or name")], r##"{"layer":"l2"}"##),
                c("layer.reorder", "Layers", "Move a layer in the stack.", &[("layer","Layer id or name"),("to","New index")], r##"{"layer":"l2","to":0}"##),
                c("comment.add", "Comments", "Pin a local comment to the board.", &[("text","Comment"),("x","Left"),("y","Top"),("node","Optional node id"),("author","Author")], r##"{"text":"Review this step","x":320,"y":240}"##),
                c("comment.resolve", "Comments", "Resolve or reopen a comment.", &[("id","Comment id"),("resolved","true or false")], r##"{"id":"m4","resolved":true}"##),
                c("comment.delete", "Comments", "Delete a comment.", &[("id","Comment id")], r##"{"id":"m4"}"##),
                c("facilitation.timer.start", "Facilitation", "Start or resume the facilitator timer.", &[("seconds","Optional duration in seconds")], r##"{"seconds":300}"##),
                c("facilitation.timer.pause", "Facilitation", "Pause the facilitator timer.", &[], "{}"),
                c("facilitation.timer.reset", "Facilitation", "Reset the facilitator timer.", &[], "{}"),
                c("facilitation.vote", "Facilitation", "Add a dot vote to an object.", &[("id","Object id"),("ids","Object ids")], r##"{"id":"n4"}"##),
                c("facilitation.unvote", "Facilitation", "Remove a dot vote from an object.", &[("id","Object id"),("ids","Object ids")], r##"{"id":"n4"}"##),
                c("facilitation.votes.clear", "Facilitation", "Clear every dot vote.", &[], "{}"),
                c("facilitation.poll.create", "Facilitation", "Create a poll with 2-6 options.", &[("question","Question"),("options","Array of option labels")], r##"{"question":"Which idea?","options":["A","B"]}"##),
                c("facilitation.poll.vote", "Facilitation", "Vote for a poll option.", &[("option","Option id"),("id","Option id")], r##"{"option":"o1"}"##),
                c("facilitation.poll.close", "Facilitation", "Close the current poll.", &[], "{}"),
                c("board.lock", "Facilitation", "Lock the board against edits.", &[], "{}"),
                c("board.unlock", "Facilitation", "Unlock the board.", &[], "{}"),
                c("history.snapshot", "History", "Save a local version snapshot of the board.", &[("dir","History folder"),("label","Snapshot label")], r##"{"dir":".chartcraft-history","label":"Before redesign"}"##),
                c("history.list", "History", "List local version snapshots.", &[("dir","History folder")], r##"{"dir":".chartcraft-history"}"##),
                c("history.restore", "History", "Restore a local version snapshot.", &[("dir","History folder"),("id","Snapshot id")], r##"{"dir":".chartcraft-history","id":"..."}"##),
                c("history.prune", "History", "Keep only the newest N snapshots.", &[("dir","History folder"),("keep","Number to keep")], r##"{"dir":".chartcraft-history","keep":20}"##),
                c("library.list", "Library", "List local .chartcraft boards in a folder.", &[("dir","Folder to scan"),("limit","Maximum entries")], r##"{"dir":"~/Projects"}"##),
                c("library.search", "Library", "Search local boards by title, description or path.", &[("dir","Folder to scan"),("query","Search text")], r##"{"dir":"~/Projects","query":"launch"}"##),
                c("data.import_csv", "Data", "Import a CSV table for data linking.", &[("path","CSV file"),("text","CSV text"),("name","Table name")], r##"{"path":"data.csv","name":"Teams"}"##),
                c("data.import_json", "Data", "Import a JSON array of objects.", &[("path","JSON file"),("text","JSON text"),("name","Table name")], r##"{"path":"data.json"}"##),
                c("data.list", "Data", "List the board's data tables.", &[], "{}"),
                c("data.delete", "Data", "Delete a data table and its bindings.", &[("table","Table id or name")], r##"{"table":"t1"}"##),
                c("data.bind", "Data", "Bind a node to a data row.", &[("id","Node id"),("table","Table id or name"),("row","Row id or key value")], r##"{"id":"n4","table":"t1","row":"r2"}"##),
                c("data.unbind", "Data", "Remove data bindings from nodes.", &[("ids","Node ids")], r##"{"ids":["n4"]}"##),
                c("data.conditional.add", "Data", "Add a conditional formatting rule.", &[("field","Column key"),("operator","eq, ne, contains, gt, lt, empty, not_empty, …"),("value","Compare value"),("target","fill, stroke or text"),("color","Hex colour")], r##"{"field":"status","operator":"eq","value":"Blocked","target":"fill","color":"#ff8f8f"}"##),
                c("data.conditional.list", "Data", "List conditional formatting rules.", &[], "{}"),
                c("data.conditional.remove", "Data", "Delete a conditional formatting rule.", &[("id","Rule id")], r##"{"id":"rule1"}"##),
                c("data.apply", "Data", "Apply conditional formatting to data-bound nodes.", &[], "{}"),
                c("data.org_chart", "Data", "Generate an org chart from a table.", &[("table","Table id or name"),("id_field","Id column"),("label_field","Label column"),("parent_field","Parent column"),("page","Page")], r##"{"table":"t1","id_field":"id","label_field":"name","parent_field":"reports_to"}"##),
                c("data.process", "Data", "Generate a process chain from a table.", &[("table","Table id or name"),("id_field","Id column"),("label_field","Label column"),("next_field","Next column"),("page","Page")], r##"{"table":"t1","id_field":"id","label_field":"step","next_field":"next"}"##),
                c("export", "Export", "Export the board to PNG or SVG.", &[("path","Output file"),("format","png or svg"),("page","Page"),("scale","PNG scale (default 2)"),("padding","Padding in px"),("background","Include page background")], r##"{"path":"board.png","format":"png","scale":2}"##),
            ]
        })
        .clone()
}

// ---------------------------------------------------------------------------
// Argument helpers
// ---------------------------------------------------------------------------

fn get<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key).filter(|v| !v.is_null())
}

fn s_arg(args: &Value, key: &str) -> Option<String> {
    get(args, key).and_then(|v| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    })
}

fn f_arg(args: &Value, key: &str) -> Option<f64> {
    get(args, key).and_then(|v| match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse::<f64>().ok(),
        _ => None,
    })
}

/// Wall-clock milliseconds, for the facilitator timer and poll timestamps.
fn now_ms() -> u64 {
    now_ts().max(0) as u64 * 1000
}

fn b_arg(args: &Value, key: &str) -> Option<bool> {
    get(args, key).and_then(|v| match v {
        Value::Bool(b) => Some(*b),
        Value::String(s) => match s.to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Some(true),
            "false" | "no" | "0" => Some(false),
            _ => None,
        },
        Value::Number(n) => Some(n.as_f64().unwrap_or(0.0) != 0.0),
        _ => None,
    })
}

fn str_list(args: &Value, key: &str) -> Vec<String> {
    match get(args, key) {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect(),
        Some(Value::String(s)) => vec![s.clone()],
        _ => Vec::new(),
    }
}

fn target_ids(args: &Value) -> Vec<String> {
    let mut ids = str_list(args, "ids");
    if ids.is_empty() {
        if let Some(id) = s_arg(args, "id") {
            ids.push(id);
        }
    }
    ids
}

fn page_index(doc: &Document, args: &Value) -> Result<usize, String> {
    match get(args, "page") {
        Some(Value::Number(n)) => {
            let i = n.as_u64().unwrap_or(0) as usize;
            if i < doc.pages.len() {
                Ok(i)
            } else {
                Err(format!("page index {i} is out of range"))
            }
        }
        Some(Value::String(name)) => {
            if let Ok(i) = name.parse::<usize>() {
                if i < doc.pages.len() {
                    return Ok(i);
                }
            }
            doc.pages
                .iter()
                .position(|p| p.id == *name || p.name == *name)
                .ok_or_else(|| format!("unknown page '{name}'"))
        }
        _ => Ok(doc.active_page.min(doc.pages.len().saturating_sub(1))),
    }
}

fn layer_id(doc: &Document, page: usize, args: &Value) -> String {
    let page = match doc.pages.get(page) {
        Some(p) => p,
        None => return "l1".into(),
    };
    if let Some(name) = s_arg(args, "layer") {
        if let Some(l) = page.layers.iter().find(|l| l.id == name || l.name == name) {
            return l.id.clone();
        }
    }
    page.first_layer_id()
}

fn parse_fill(v: &Value) -> Option<Fill> {
    match v {
        Value::String(s) => {
            if s.is_empty() || s == "none" || s == "transparent" {
                Some(Fill::None)
            } else {
                Some(Fill::solid(s))
            }
        }
        Value::Object(o) => {
            let kind = o
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("solid");
            match kind {
                "none" => Some(Fill::None),
                "gradient" => Some(Fill::Gradient {
                    from: o
                        .get("from")
                        .and_then(|v| v.as_str())
                        .unwrap_or("#ffffff")
                        .into(),
                    to: o
                        .get("to")
                        .and_then(|v| v.as_str())
                        .unwrap_or(LAVENDER)
                        .into(),
                    angle: o.get("angle").and_then(|v| v.as_f64()).unwrap_or(0.0),
                }),
                _ => Some(Fill::solid(
                    o.get("color").and_then(|v| v.as_str()).unwrap_or("#ffffff"),
                )),
            }
        }
        _ => None,
    }
}

fn set_style_from(style: &mut Style, args: &Value) {
    if let Some(v) = get(args, "fill") {
        if let Some(f) = parse_fill(v) {
            style.fill = f;
        }
    }
    if let (Some(from), Some(to)) = (s_arg(args, "gradient_from"), s_arg(args, "gradient_to")) {
        style.fill = Fill::Gradient {
            from,
            to,
            angle: f_arg(args, "gradient_angle").unwrap_or(0.0),
        };
    } else if s_arg(args, "gradient_from").is_some() || s_arg(args, "gradient_to").is_some() {
        let from = s_arg(args, "gradient_from")
            .unwrap_or_else(|| style.fill.primary());
        let to = s_arg(args, "gradient_to").unwrap_or_else(|| LAVENDER.into());
        style.fill = Fill::Gradient {
            from,
            to,
            angle: f_arg(args, "gradient_angle").unwrap_or(0.0),
        };
    }
    if let Some(v) = s_arg(args, "stroke").or_else(|| s_arg(args, "line_color")) {
        style.stroke = v;
    }
    if let Some(v) = f_arg(args, "stroke_width").or_else(|| f_arg(args, "line_width")) {
        style.stroke_width = if v <= 0.0 {
            0.0
        } else {
            (v.clamp(0.5, 10.0) * 10.0).round() / 10.0
        };
    }
    if let Some(v) = s_arg(args, "stroke_dash").or_else(|| s_arg(args, "dash")) {
        style.stroke_dash = match v.to_ascii_lowercase().as_str() {
            "dashed" | "dash" => DashStyle::Dashed,
            "dotted" | "dot" => DashStyle::Dotted,
            _ => DashStyle::Solid,
        };
    }
    if let Some(v) = f_arg(args, "radius") {
        style.radius = v.max(0.0);
    }
    if let Some(v) = f_arg(args, "opacity") {
        style.opacity = v.clamp(0.0, 1.0);
    }
    if let Some(v) = b_arg(args, "shadow") {
        style.shadow = v;
    }
    if let Some(v) = s_arg(args, "font_family").or_else(|| s_arg(args, "font")) {
        style.font_family = v;
    }
    if let Some(v) = f_arg(args, "font_size").or_else(|| f_arg(args, "text_size")) {
        style.font_size = v.clamp(4.0, 400.0);
    }
    if let Some(v) = b_arg(args, "bold") {
        style.bold = v;
    }
    if let Some(v) = b_arg(args, "italic") {
        style.italic = v;
    }
    if let Some(v) = b_arg(args, "underline") {
        style.underline = v;
    }
    if let Some(v) = s_arg(args, "align") {
        style.align = match v.to_ascii_lowercase().as_str() {
            "center" | "centre" | "middle" => TextAlign::Center,
            "right" | "end" => TextAlign::Right,
            _ => TextAlign::Left,
        };
    }
    if let Some(v) = s_arg(args, "valign") {
        style.valign = match v.to_ascii_lowercase().as_str() {
            "top" | "start" => VAlign::Top,
            "bottom" | "end" => VAlign::Bottom,
            _ => VAlign::Middle,
        };
    }
    if let Some(v) = s_arg(args, "text_color").or_else(|| s_arg(args, "color")) {
        style.text_color = v;
    }
    if let Some(v) = f_arg(args, "line_height") {
        style.line_height = v.clamp(0.8, 4.0);
    }
    if let Some(Value::Object(style_obj)) = get(args, "style") {
        let v = Value::Object(style_obj.clone());
        set_style_from(style, &v);
    }
}

fn shape_style_for(kind: &str) -> Style {
    Style::for_shape(kind)
}

fn choose_size(kind: &str) -> (f64, f64) {
    crate::shapes_extra::shape_def_including_extra(kind).map(|d| (d.w, d.h)).unwrap_or((160.0, 90.0))
}

fn add_node_to(doc: &mut Document, page: usize, node: Node) -> Result<String, String> {
    if doc.pages.get(page).is_none() {
        return Err(format!("page index {page} is out of range"));
    }
    let id = node.id.clone();
    doc.pages[page].nodes.push(node);
    Ok(id)
}

fn find_node_page(doc: &Document, id: &str) -> Result<usize, String> {
    doc.node_location(id)
        .map(|(p, _)| p)
        .ok_or_else(|| format!("unknown object '{id}'"))
}

fn node_summary(node: &Node) -> Value {
    json!({
        "id": node.id,
        "type": node.kind_name(),
        "shape": node.shape_kind(),
        "text": node.text,
        "x": node.x, "y": node.y, "w": node.w, "h": node.h,
        "rotation": node.rotation,
        "layer": node.layer,
        "group": node.group,
        "locked": node.locked,
        "hidden": node.hidden,
    })
}

fn doc_summary(doc: &Document) -> Value {
    let pages: Vec<Value> = doc
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| {
            json!({
                "index": i,
                "id": p.id,
                "name": p.name,
                "nodes": p.nodes.len(),
                "connectors": p.connectors.len(),
                "layers": p.layers.len(),
                "comments": p.comments.len(),
            })
        })
        .collect();
    json!({
        "format": doc.format,
        "version": doc.version,
        "title": doc.title,
        "theme": doc.theme,
        "description": doc.description,
        "active_page": doc.active_page,
        "pages": pages,
        "node_count": doc.pages.iter().map(|p| p.nodes.len()).sum::<usize>(),
        "connector_count": doc.pages.iter().map(|p| p.connectors.len()).sum::<usize>(),
        "data_tables": doc.data_tables.len(),
        "conditional_rules": doc.conditional_rules.len(),
        "facilitation": {
            "timer_remaining": doc.facilitation.timer_remaining(now_ms()),
            "timer_running": doc.facilitation.timer.running,
            "votes": doc.facilitation.votes.counts,
            "poll": doc.facilitation.poll,
            "board_locked": doc.facilitation.board_locked,
        },
    })
}

// ---------------------------------------------------------------------------
// Dispatch
// ---------------------------------------------------------------------------

pub fn execute(doc: &mut Document, name: &str, args: &Value) -> Result<Value, String> {
    let args = if args.is_null() { &json!({}) } else { args };
    if doc.facilitation.board_locked
        && !matches!(
            name,
            "document.new"
                | "board.create"
                | "board.lock"
                | "board.unlock"
                | "board.summary"
                | "template.list"
                | "shape.list"
                | "export"
                | "document.export"
                | "document.save"
                | "page.select"
        )
        && !name.starts_with("facilitation.")
    {
        return Err("This board is locked. Unlock it to make changes.".into());
    }
    match name {
        "document.new" | "board.create" => {
            let title = s_arg(args, "title").unwrap_or_else(|| "Untitled board".into());
            *doc = Document::new(title);
            if let Some(theme) = s_arg(args, "theme") {
                doc.theme = theme;
            }
            if let Some(desc) = s_arg(args, "description") {
                doc.description = desc;
            }
            if let Some(template) = s_arg(args, "template") {
                crate::templates::apply_template(doc, &template, false)?;
            }
            Ok(json!({"ok": true, "title": doc.title, "summary": doc_summary(doc)}))
        }
        "document.rename" => {
            doc.title = s_arg(args, "title").ok_or("title is required")?;
            doc.touch();
            Ok(json!({"ok": true, "title": doc.title}))
        }
        "document.describe" => {
            doc.description = s_arg(args, "description").unwrap_or_default();
            doc.touch();
            Ok(json!({"ok": true}))
        }
        "document.theme" => {
            let theme = s_arg(args, "theme").unwrap_or_else(|| "light".into());
            doc.theme = theme.clone();
            doc.touch();
            Ok(json!({"ok": true, "theme": theme}))
        }
        "document.save" => {
            let path = s_arg(args, "path").ok_or("path is required")?;
            crate::io::save(doc, std::path::Path::new(&path))?;
            Ok(json!({"ok": true, "path": path}))
        }
        "board.summary" => Ok(doc_summary(doc)),
        "template.apply" => {
            let template = s_arg(args, "template")
                .or_else(|| s_arg(args, "name"))
                .ok_or("template is required")?;
            let new_page = b_arg(args, "new_page").unwrap_or(true);
            let index = crate::templates::apply_template(doc, &template, new_page)?;
            let name = doc.pages[index].name.clone();
            Ok(json!({"ok": true, "page": index, "name": name}))
        }
        "template.list" => {
            let list: Vec<Value> = crate::templates::all_templates()
                .into_iter()
                .map(|t| {
                    json!({
                        "id": t.id, "name": t.name, "category": t.category,
                        "description": t.description
                    })
                })
                .collect();
            Ok(json!({"templates": list}))
        }
        "shape.list" => {
            let filter = s_arg(args, "category");
            let list: Vec<Value> = crate::shapes_extra::all_shapes()
                .into_iter()
                .filter(|sh| filter.as_deref().map(|f| f == sh.category).unwrap_or(true))
                .map(|sh| {
                    json!({"kind": sh.kind, "label": sh.label, "category": sh.category, "w": sh.w, "h": sh.h})
                })
                .collect();
            Ok(json!({"shapes": list, "categories": crate::shapes_extra::all_shape_categories()}))
        }
        "shape.add" | "text.add" | "sticky.add" | "frame.add" | "freehand.add" | "image.add" => {
            add_object(doc, name, args)
        }
        "shape.update" | "text.set" => update_objects(doc, args),
        "shape.delete" => delete_objects(doc, args),
        "shape.duplicate" => duplicate_objects(doc, args),
        "shape.move" => move_objects(doc, args),
        "shape.resize" => {
            let ids = target_ids(args);
            if ids.is_empty() {
                return Err("id or ids is required".into());
            }
            let requested_w = f_arg(args, "w");
            let requested_h = f_arg(args, "h");
            for id in &ids {
                if !node_editable(doc, id) {
                    continue;
                }
                let node = doc.node_mut(id).ok_or_else(|| format!("unknown object '{id}'"))?;
                let kind = node.shape_kind().map(str::to_string);
                let (w, h) = if let Some(kind) = kind {
                    crate::shapes_extra::constrain_resize(
                        &kind,
                        node.w,
                        node.h,
                        requested_w,
                        requested_h,
                    )
                } else {
                    (
                        requested_w.unwrap_or(node.w),
                        requested_h.unwrap_or(node.h),
                    )
                };
                node.w = w.max(4.0);
                node.h = h.max(4.0);
            }
            doc.touch();
            Ok(json!({"ok": true, "ids": ids}))
        }
        "shape.rotate" => {
            let ids = target_ids(args);
            if ids.is_empty() {
                return Err("id or ids is required".into());
            }
            let angle = f_arg(args, "angle").or_else(|| f_arg(args, "rotation")).unwrap_or(0.0);
            let relative = b_arg(args, "relative").unwrap_or(true);
            for id in &ids {
                if !node_editable(doc, id) {
                    continue;
                }
                let node = doc.node_mut(id).ok_or_else(|| format!("unknown object '{id}'"))?;
                node.rotation = if relative { node.rotation + angle } else { angle };
            }
            doc.touch();
            Ok(json!({"ok": true, "ids": ids}))
        }
        "shape.align" | "arrange.align" => align_objects(doc, args),
        "shape.distribute" | "arrange.distribute" => distribute_objects(doc, args),
        "shape.order" | "arrange.order" => order_objects(doc, args),
        "shape.group" | "group.create" => group_objects(doc, args, true),
        "shape.ungroup" | "group.remove" => group_objects(doc, args, false),
        "shape.lock" => {
            let ids = target_ids(args);
            let locked = b_arg(args, "locked").unwrap_or(true);
            for id in &ids {
                if let Some(n) = doc.node_mut(id) {
                    n.locked = locked;
                }
            }
            doc.touch();
            Ok(json!({"ok": true, "locked": locked, "ids": ids}))
        }
        "shape.hide" => {
            let ids = target_ids(args);
            let hidden = b_arg(args, "hidden").unwrap_or(true);
            for id in &ids {
                if let Some(n) = doc.node_mut(id) {
                    n.hidden = hidden;
                }
            }
            doc.touch();
            Ok(json!({"ok": true, "hidden": hidden, "ids": ids}))
        }
        "connector.add" => add_connector(doc, args),
        "connector.update" => update_connector(doc, args),
        "connector.delete" => {
            let ids = target_ids(args);
            let mut removed = 0;
            for page in &mut doc.pages {
                let before = page.connectors.len();
                page.connectors.retain(|c| !ids.contains(&c.id));
                removed += before - page.connectors.len();
            }
            doc.touch();
            Ok(json!({"ok": true, "removed": removed}))
        }
        "page.add" => {
            let name = s_arg(args, "name").unwrap_or_else(|| format!("Page {}", doc.pages.len() + 1));
            let pid = doc.add_page(name.clone());
            let from = doc.pages.len() - 1;
            if let Some(to) = f_arg(args, "index") {
                let to = (to as usize).min(doc.pages.len() - 1);
                doc.move_page(from, to)?;
            } else {
                doc.active_page = from;
            }
            Ok(json!({"ok": true, "id": pid, "name": name}))
        }
        "page.rename" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "name").ok_or("name is required")?;
            doc.pages[idx].name = name.clone();
            doc.touch();
            Ok(json!({"ok": true, "page": idx, "name": name}))
        }
        "page.duplicate" => {
            let idx = page_index(doc, args)?;
            let id = doc.duplicate_page(idx)?;
            Ok(json!({"ok": true, "page": doc.active_page, "id": id}))
        }
        "page.delete" => {
            let idx = page_index(doc, args)?;
            doc.remove_page(idx)?;
            Ok(json!({"ok": true, "active_page": doc.active_page}))
        }
        "page.reorder" => {
            let idx = page_index(doc, args)?;
            let to = f_arg(args, "to").ok_or("to is required")? as usize;
            doc.move_page(idx, to)?;
            Ok(json!({"ok": true, "active_page": doc.active_page}))
        }
        "page.select" => {
            doc.active_page = page_index(doc, args)?;
            Ok(json!({"ok": true, "active_page": doc.active_page}))
        }
        "page.update" => {
            let idx = page_index(doc, args)?;
            let page = doc.pages.get_mut(idx).ok_or("page missing")?;
            if let Some(v) = s_arg(args, "background") {
                page.background = v;
            }
            if let Some(v) = b_arg(args, "grid") {
                page.grid = v;
            }
            if let Some(v) = f_arg(args, "grid_size") {
                page.grid_size = v.clamp(4.0, 400.0);
            }
            doc.touch();
            Ok(json!({"ok": true, "page": idx}))
        }
        "layer.add" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "name").unwrap_or_else(|| format!("Layer {}", doc.pages[idx].layers.len() + 1));
            let id = doc.alloc_id("l");
            doc.pages[idx].layers.push(Layer::new(id.clone(), name.clone()));
            doc.touch();
            Ok(json!({"ok": true, "id": id, "name": name}))
        }
        "layer.update" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "layer").ok_or("layer is required")?;
            let page = &mut doc.pages[idx];
            let layer = page
                .layers
                .iter_mut()
                .find(|l| l.id == name || l.name == name)
                .ok_or_else(|| format!("unknown layer '{name}'"))?;
            if let Some(n) = s_arg(args, "name") {
                layer.name = n;
            }
            if let Some(v) = b_arg(args, "visible") {
                layer.visible = v;
            }
            if let Some(v) = b_arg(args, "locked") {
                layer.locked = v;
            }
            doc.touch();
            Ok(json!({"ok": true}))
        }
        "layer.duplicate" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "layer").ok_or("layer is required")?;
            let page = doc.pages.get(idx).ok_or("page missing")?;
            let pos = page
                .layers
                .iter()
                .position(|l| l.id == name || l.name == name)
                .ok_or_else(|| format!("unknown layer '{name}'"))?;
            let source = page.layers[pos].clone();
            let source_nodes: Vec<_> = page
                .nodes
                .iter()
                .filter(|n| n.layer == source.id)
                .cloned()
                .collect();
            let source_conns: Vec<_> = page
                .connectors
                .iter()
                .filter(|c| c.layer == source.id)
                .cloned()
                .collect();

            let new_layer_id = doc.alloc_id("l");
            let mut id_map = std::collections::HashMap::new();
            let mut nodes = Vec::with_capacity(source_nodes.len());
            for mut node in source_nodes {
                let new_id = doc.alloc_id("n");
                id_map.insert(node.id.clone(), new_id.clone());
                node.id = new_id;
                node.layer = new_layer_id.clone();
                nodes.push(node);
            }
            let mut connectors = Vec::new();
            for mut conn in source_conns {
                let new_id = doc.alloc_id("c");
                conn.id = new_id;
                conn.layer = new_layer_id.clone();
                let remap = |ep: &mut Endpoint| -> bool {
                    match ep {
                        Endpoint::Attached { node, .. } => {
                            match id_map.get(node) {
                                Some(new_id) => {
                                    *node = new_id.clone();
                                    true
                                }
                                None => false,
                            }
                        }
                        Endpoint::Point { .. } => true,
                        Endpoint::None => false,
                    }
                };
                if remap(&mut conn.from) && remap(&mut conn.to) {
                    connectors.push(conn);
                }
            }
            let new_name = s_arg(args, "name").unwrap_or_else(|| format!("{} copy", source.name));
            let mut copy = source;
            copy.id = new_layer_id.clone();
            copy.name = new_name.clone();
            let page = doc.pages.get_mut(idx).ok_or("page missing")?;
            page.layers.insert(pos + 1, copy);
            page.nodes.extend(nodes);
            page.connectors.extend(connectors);
            doc.touch();
            Ok(json!({"ok": true, "id": new_layer_id, "name": new_name}))
        }
        "layer.delete" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "layer").ok_or("layer is required")?;
            let page = &mut doc.pages[idx];
            if page.layers.len() <= 1 {
                return Err("a page must keep at least one layer".into());
            }
            let Some(pos) = page.layers.iter().position(|l| l.id == name || l.name == name) else {
                return Err(format!("unknown layer '{name}'"));
            };
            let removed = page.layers.remove(pos);
            let fallback = page.first_layer_id();
            for node in page.nodes.iter_mut().filter(|n| n.layer == removed.id) {
                node.layer = fallback.clone();
            }
            for conn in page.connectors.iter_mut().filter(|c| c.layer == removed.id) {
                conn.layer = fallback.clone();
            }
            doc.touch();
            Ok(json!({"ok": true, "moved_to": fallback}))
        }
        "layer.reorder" => {
            let idx = page_index(doc, args)?;
            let name = s_arg(args, "layer").ok_or("layer is required")?;
            let to = f_arg(args, "to").ok_or("to is required")? as usize;
            let page = &mut doc.pages[idx];
            let Some(from) = page.layers.iter().position(|l| l.id == name || l.name == name) else {
                return Err(format!("unknown layer '{name}'"));
            };
            let to = to.min(page.layers.len() - 1);
            let layer = page.layers.remove(from);
            page.layers.insert(to, layer);
            doc.touch();
            Ok(json!({"ok": true, "to": to}))
        }
        "comment.add" => {
            let idx = page_index(doc, args)?;
            let id = doc.alloc_id("m");
            let comment = Comment {
                id: id.clone(),
                text: s_arg(args, "text").unwrap_or_default(),
                author: s_arg(args, "author").unwrap_or_else(|| "You".into()),
                x: f_arg(args, "x").unwrap_or(120.0),
                y: f_arg(args, "y").unwrap_or(120.0),
                node: s_arg(args, "node"),
                resolved: false,
                created_at: now_ts(),
            };
            doc.pages[idx].comments.push(comment);
            doc.touch();
            Ok(json!({"ok": true, "id": id}))
        }
        "comment.resolve" => {
            let ids = target_ids(args);
            let resolved = b_arg(args, "resolved").unwrap_or(true);
            let mut found = 0;
            for page in &mut doc.pages {
                for comment in page.comments.iter_mut().filter(|c| ids.contains(&c.id)) {
                    comment.resolved = resolved;
                    found += 1;
                }
            }
            if found == 0 {
                return Err("unknown comment".into());
            }
            doc.touch();
            Ok(json!({"ok": true, "resolved": resolved, "count": found}))
        }
        "comment.delete" => {
            let ids = target_ids(args);
            let mut removed = 0;
            for page in &mut doc.pages {
                let before = page.comments.len();
                page.comments.retain(|c| !ids.contains(&c.id));
                removed += before - page.comments.len();
            }
            doc.touch();
            Ok(json!({"ok": true, "removed": removed}))
        }
        "facilitation.timer.start" => {
            if let Some(secs) = f_arg(args, "seconds") {
                doc.facilitation.timer.set_duration(secs.max(1.0) as u64);
            }
            let now = now_ms();
            doc.facilitation.start_timer(now);
            doc.touch();
            Ok(json!({"ok": true, "remaining": doc.facilitation.timer_remaining(now), "running": doc.facilitation.timer.running}))
        }
        "facilitation.timer.pause" => {
            let now = now_ms();
            doc.facilitation.pause_timer(now);
            doc.touch();
            Ok(json!({"ok": true, "remaining": doc.facilitation.timer_remaining(now), "running": false}))
        }
        "facilitation.timer.reset" => {
            doc.facilitation.reset_timer();
            doc.touch();
            Ok(json!({"ok": true, "remaining": doc.facilitation.timer.duration_secs, "running": false}))
        }
        "facilitation.vote" => {
            let ids = target_ids(args);
            if ids.is_empty() {
                return Err("id or ids is required".into());
            }
            for id in ids {
                doc.facilitation.cast_vote(id);
            }
            doc.touch();
            Ok(json!({"ok": true, "votes": doc.facilitation.votes.counts}))
        }
        "facilitation.unvote" => {
            let ids = target_ids(args);
            if ids.is_empty() {
                return Err("id or ids is required".into());
            }
            for id in &ids {
                doc.facilitation.remove_vote(id);
            }
            doc.touch();
            Ok(json!({"ok": true, "votes": doc.facilitation.votes.counts}))
        }
        "facilitation.votes.clear" => {
            doc.facilitation.clear_votes();
            doc.touch();
            Ok(json!({"ok": true, "votes": {}}))
        }
        "facilitation.poll.create" => {
            let question = s_arg(args, "question").ok_or("question is required")?;
            let labels: Vec<String> = match get(args, "options") {
                Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
                Some(Value::String(one)) => vec![one.clone()],
                _ => Vec::new(),
            };
            if !(2..=6).contains(&labels.len()) {
                return Err("a poll needs 2 to 6 options".into());
            }
            let poll_id = doc.alloc_id("poll");
            let options: Vec<(String, String)> = labels
                .into_iter()
                .map(|label| (doc.alloc_id("o"), label))
                .collect();
            doc.facilitation.create_poll(poll_id, question, options);
            doc.touch();
            Ok(json!({"ok": true, "poll": doc.facilitation.poll}))
        }
        "facilitation.poll.vote" => {
            let option = s_arg(args, "option")
                .or_else(|| s_arg(args, "id"))
                .ok_or("option is required")?;
            doc.facilitation.cast_poll_vote(&option)?;
            doc.touch();
            Ok(json!({"ok": true, "poll": doc.facilitation.poll}))
        }
        "facilitation.poll.close" => {
            doc.facilitation.close_poll();
            doc.touch();
            Ok(json!({"ok": true, "poll": doc.facilitation.poll}))
        }
        "board.lock" => {
            doc.facilitation.lock_board();
            doc.touch();
            Ok(json!({"ok": true, "locked": true}))
        }
        "board.unlock" => {
            doc.facilitation.unlock_board();
            doc.touch();
            Ok(json!({"ok": true, "locked": false}))
        }
        "history.snapshot" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let label = s_arg(args, "label").unwrap_or_else(|| "Snapshot".into());
            let entry = crate::history::save_snapshot(doc, std::path::Path::new(&dir), &label, now_ms())?;
            Ok(json!({"ok": true, "entry": entry}))
        }
        "history.list" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let entries = crate::history::list_snapshots(std::path::Path::new(&dir));
            Ok(json!({"snapshots": entries}))
        }
        "history.restore" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let id = s_arg(args, "id").ok_or("id is required")?;
            let entries = crate::history::list_snapshots(std::path::Path::new(&dir));
            let entry = entries.iter().find(|e| e.id == id).ok_or_else(|| format!("unknown snapshot '{id}'"))?;
            let restored = crate::history::load_snapshot(entry)?;
            *doc = restored;
            Ok(json!({"ok": true, "title": doc.title, "summary": doc_summary(doc)}))
        }
        "history.prune" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let keep = f_arg(args, "keep").unwrap_or(20.0).max(1.0) as usize;
            let removed = crate::history::prune(std::path::Path::new(&dir), keep)?;
            Ok(json!({"ok": true, "removed": removed, "kept": keep}))
        }
        "library.list" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let limit = f_arg(args, "limit").unwrap_or(50.0).max(1.0) as usize;
            let entries = crate::library::recent(&crate::library::scan(std::path::Path::new(&dir)), limit);
            Ok(json!({"boards": entries}))
        }
        "library.search" => {
            let dir = s_arg(args, "dir").ok_or("dir is required")?;
            let query = s_arg(args, "query").unwrap_or_default();
            let entries = crate::library::search(&crate::library::scan(std::path::Path::new(&dir)), &query);
            Ok(json!({"boards": entries, "query": query}))
        }
        "data.import_csv" | "data.import_json" => {
            let text = if let Some(path) = s_arg(args, "path") {
                std::fs::read_to_string(&path).map_err(|e| format!("couldn't read {path}: {e}"))?
            } else {
                s_arg(args, "text").ok_or("path or text is required")?
            };
            let mut table = if name == "data.import_json" { data::parse_json(&text)? } else { data::parse_csv(&text)? };
            table.id = doc.alloc_id("t");
            if let Some(name) = s_arg(args, "name") {
                table.name = name;
            }
            let summary = json!({"ok": true, "table": {"id": table.id, "name": table.name, "columns": table.columns.len(), "rows": table.rows.len()}});
            doc.data_tables.push(table);
            doc.touch();
            Ok(summary)
        }
        "data.list" => {
            let tables: Vec<Value> = doc.data_tables.iter().map(|t| json!({
                "id": t.id, "name": t.name, "columns": t.columns, "rows": t.rows.len()
            })).collect();
            Ok(json!({"tables": tables}))
        }
        "data.delete" => {
            let key = s_arg(args, "table").ok_or("table is required")?;
            let before = doc.data_tables.len();
            doc.data_tables.retain(|t| t.id != key && t.name != key);
            if doc.data_tables.len() == before {
                return Err(format!("unknown table '{key}'"));
            }
            for page in &mut doc.pages {
                for node in page.nodes.iter_mut() {
                    if node.data.as_ref().is_some_and(|b| b.table_id == key) {
                        node.data = None;
                    }
                }
            }
            doc.touch();
            Ok(json!({"ok": true, "removed": before - doc.data_tables.len()}))
        }
        "data.bind" => {
            let node_id = s_arg(args, "id").ok_or("id is required")?;
            let table_key = s_arg(args, "table").ok_or("table is required")?;
            let row_key = s_arg(args, "row").ok_or("row is required")?;
            let table = doc.data_tables.iter().find(|t| t.id == table_key || t.name == table_key)
                .ok_or_else(|| format!("unknown table '{table_key}'"))?;
            let row = table.row(&row_key)
                .or_else(|| table.row_by_value("id", &row_key))
                .or_else(|| table.rows.iter().find(|r| r.values.values().any(|v| v == &row_key)))
                .ok_or_else(|| format!("unknown row '{row_key}'"))?;
            let binding = data::DataBinding::new(table.id.clone(), row.id.clone());
            let mut found = false;
            for page in &mut doc.pages {
                for node in page.nodes.iter_mut().filter(|n| n.id == node_id) {
                    node.data = Some(binding.clone());
                    found = true;
                }
            }
            if !found { return Err(format!("unknown object '{node_id}'")); }
            doc.touch();
            Ok(json!({"ok": true, "id": node_id, "table": binding.table_id, "row": binding.row_id}))
        }
        "data.unbind" => {
            let ids = target_ids(args);
            let mut found = 0;
            for page in &mut doc.pages {
                for node in page.nodes.iter_mut().filter(|n| ids.contains(&n.id)) {
                    node.data = None;
                    found += 1;
                }
            }
            doc.touch();
            Ok(json!({"ok": true, "unbound": found}))
        }
        "data.conditional.add" => {
            let field = s_arg(args, "field").ok_or("field is required")?;
            let op_key = s_arg(args, "operator").or_else(|| s_arg(args, "op")).unwrap_or_else(|| "eq".into());
            let operator = data::ConditionalOperator::from_key(&op_key).ok_or_else(|| format!("unknown operator '{op_key}'"))?;
            let target_key = s_arg(args, "target").unwrap_or_else(|| "fill".into());
            let target = data::FormatTarget::from_key(&target_key).ok_or_else(|| format!("unknown target '{target_key}'"))?;
            let color = s_arg(args, "color").unwrap_or_else(|| "#ffd6e8".into());
            let value = s_arg(args, "value").unwrap_or_default();
            let rule = data::ConditionalRule::new(field, operator, value)
                .with_id(doc.alloc_id("rule"))
                .with_target(target)
                .with_color(color);
            let id = rule.id.clone();
            doc.conditional_rules.push(rule);
            doc.touch();
            Ok(json!({"ok": true, "id": id, "rule": doc.conditional_rules.last()}))
        }
        "data.conditional.list" => Ok(json!({"rules": doc.conditional_rules})),
        "data.conditional.remove" => {
            let ids = target_ids(args);
            if ids.is_empty() { return Err("id is required".into()); }
            let before = doc.conditional_rules.len();
            doc.conditional_rules.retain(|r| !ids.contains(&r.id));
            doc.touch();
            Ok(json!({"ok": true, "removed": before - doc.conditional_rules.len()}))
        }
        "data.apply" => {
            let mut formatted = 0;
            for page in &mut doc.pages {
                for node in page.nodes.iter_mut() {
                    let Some(binding) = node.data.clone() else { continue };
                    let Some(table) = doc.data_tables.iter().find(|t| t.id == binding.table_id) else { continue };
                    let Some(row) = table.row(&binding.row_id) else { continue };
                    for rule in &doc.conditional_rules {
                        if !rule.matches_row(row) { continue; }
                        match rule.target {
                            data::FormatTarget::Fill => node.style.fill = Fill::solid(rule.color.clone()),
                            data::FormatTarget::Stroke => node.style.stroke = rule.color.clone(),
                            data::FormatTarget::Text => node.style.text_color = rule.color.clone(),
                        }
                        formatted += 1;
                    }
                }
            }
            doc.touch();
            Ok(json!({"ok": true, "formatted": formatted}))
        }
        "data.org_chart" | "data.process" => {
            let table_key = s_arg(args, "table").ok_or("table is required")?;
            let table = doc.data_tables.iter().find(|t| t.id == table_key || t.name == table_key)
                .cloned().ok_or_else(|| format!("unknown table '{table_key}'"))?;
            let id_field = s_arg(args, "id_field").unwrap_or_else(|| "id".into());
            let label_field = s_arg(args, "label_field").unwrap_or_else(|| "name".into());
            let generated = if name == "data.org_chart" {
                let parent_field = s_arg(args, "parent_field").unwrap_or_else(|| "reports_to".into());
                data::generate_org_chart(&table, &id_field, &label_field, &parent_field)?
            } else {
                let next_field = s_arg(args, "next_field").unwrap_or_else(|| "next".into());
                data::generate_process(&table, &id_field, &label_field, &next_field)?
            };
            let idx = page_index(doc, args)?;
            let result = apply_generated(doc, generated, idx, Some(&table), &id_field)?;
            Ok(result)
        }
        "export" | "document.export" => {
            let path = s_arg(args, "path")
                .or_else(|| s_arg(args, "output"))
                .ok_or("path is required")?;
            let format = s_arg(args, "format").unwrap_or_else(|| {
                std::path::Path::new(&path)
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("png")
                    .to_string()
            });
            let page_idx = if get(args, "page").is_some() {
                page_index(doc, args)?
            } else {
                doc.active_page
            };
            let opts = ExportOptions {
                page: page_idx,
                padding: f_arg(args, "padding").unwrap_or(48.0),
                scale: f_arg(args, "scale").unwrap_or(2.0),
                background: b_arg(args, "background").unwrap_or(true),
            };
            render::export_file(doc, std::path::Path::new(&path), &format, &opts)?;
            Ok(json!({"ok": true, "path": path, "format": format, "page": page_idx}))
        }
        other => Err(format!("unknown command '{other}'. Run `chartcraft-cli commands` to list commands.")),
    }
}

// ---------------------------------------------------------------------------
// Object operations
// ---------------------------------------------------------------------------

fn add_object(doc: &mut Document, command: &str, args: &Value) -> Result<Value, String> {
    let idx = page_index(doc, args)?;
    let lid = layer_id(doc, idx, args);
    let kind = if command == "text.add" {
        "text".to_string()
    } else if command == "sticky.add" {
        "sticky".to_string()
    } else if command == "frame.add" {
        "frame".to_string()
    } else if command == "freehand.add" {
        "freehand".to_string()
    } else if command == "image.add" {
        "image".to_string()
    } else {
        s_arg(args, "kind")
            .or_else(|| s_arg(args, "shape"))
            .unwrap_or_else(|| "rectangle".into())
    };
    let (dw, dh) = choose_size(&kind);
    let x = f_arg(args, "x").unwrap_or(80.0);
    let y = f_arg(args, "y").unwrap_or(80.0);
    let (default_w, default_h) = if kind == "text" {
        (320.0, 44.0)
    } else if kind == "sticky" {
        (170.0, 170.0)
    } else {
        (dw, dh)
    };
    let requested_w = if kind == "text" || kind == "frame" {
        f_arg(args, "w")
    } else {
        f_arg(args, "w").or_else(|| f_arg(args, "size"))
    };
    let requested_h = if kind == "text" || kind == "frame" {
        f_arg(args, "h")
    } else {
        f_arg(args, "h")
            .or_else(|| if kind == "sticky" { f_arg(args, "size") } else { None })
    };
    let w = requested_w.unwrap_or(default_w);
    let h = requested_h.unwrap_or(default_h);
    let text = s_arg(args, "text").unwrap_or_default();
    let id = s_arg(args, "id").unwrap_or_else(|| doc.alloc_id("n"));

    if doc.node(&id).is_some() {
        return Err(format!("object '{id}' already exists"));
    }

    if kind == "text" {
        let mut node = Node::text(id.clone(), text, x, y, w, h.max(24.0));
        node.layer = lid;
        node.style.font_size = f_arg(args, "font_size")
            .or_else(|| f_arg(args, "text_size"))
            .or_else(|| f_arg(args, "size"))
            .unwrap_or(16.0);
        set_style_from(&mut node.style, args);
        add_node_to(doc, idx, node)?;
        doc.touch();
        return Ok(json!({"ok": true, "id": id, "type": "text", "page": idx}));
    }

    if kind == "sticky" {
        let color = s_arg(args, "color")
            .or_else(|| s_arg(args, "fill"))
            .unwrap_or_else(|| YELLOW.into());
        let mut node = Node::sticky(id.clone(), text, x, y, w, h, color);
        node.layer = lid;
        set_style_from(&mut node.style, args);
        // `color` selected the note paper above; without an explicit text
        // colour the label should stay ink rather than becoming invisible.
        if get(args, "text_color").is_none() {
            node.style.text_color = INK.into();
        }
        add_node_to(doc, idx, node)?;
        doc.touch();
        return Ok(json!({"ok": true, "id": id, "type": "sticky", "page": idx}));
    }

    if kind == "frame" {
        let mut node = Node::frame(id.clone(), text, x, y, w, h);
        node.layer = lid;
        set_style_from(&mut node.style, args);
        add_node_to(doc, idx, node)?;
        doc.touch();
        return Ok(json!({"ok": true, "id": id, "type": "frame", "page": idx}));
    }

    if kind == "image" {
        let data = if let Some(data) = s_arg(args, "data") {
            data
        } else if let Some(path) = s_arg(args, "path") {
            crate::io::image_data_url(std::path::Path::new(&path))?
        } else {
            return Err("image.add needs a path or data".into());
        };
        let mut node = Node::image(id.clone(), data, x, y, w, h);
        node.layer = lid;
        node.name = s_arg(args, "name").unwrap_or_default();
        set_style_from(&mut node.style, args);
        add_node_to(doc, idx, node)?;
        doc.touch();
        return Ok(json!({"ok": true, "id": id, "type": "image", "page": idx}));
    }

    if kind == "freehand" {
        let raw: Vec<[f64; 2]> = get(args, "points")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|p| {
                        if let Some(a) = p.as_array() {
                            Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?])
                        } else {
                            None
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        if raw.len() < 2 {
            return Err("freehand.add needs at least two points".into());
        }
        let min_x = raw.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min);
        let max_x = raw.iter().map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        let min_y = raw.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
        let max_y = raw.iter().map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
        let bw = (max_x - min_x).max(1.0);
        let bh = (max_y - min_y).max(1.0);
        let points: Vec<[f64; 2]> = raw
            .iter()
            .map(|[px, py]| [(px - min_x) / bw, (py - min_y) / bh])
            .collect();
        let mut node = Node::new(
            id.clone(),
            NodeKind::Freehand {
                points,
                pen_width: f_arg(args, "width").unwrap_or(2.5),
            },
            x + min_x,
            y + min_y,
            bw,
            bh,
        );
        node.layer = lid;
        node.style.stroke = s_arg(args, "stroke").unwrap_or_else(|| INK.into());
        set_style_from(&mut node.style, args);
        add_node_to(doc, idx, node)?;
        doc.touch();
        return Ok(json!({"ok": true, "id": id, "type": "freehand", "page": idx}));
    }

    // Pictorial and strip-shaped symbols have a designed aspect ratio. Keep the
    // placed node proportional so its internal parts cannot be pulled apart.
    let (w, h) = crate::shapes_extra::fit_added_size(&kind, requested_w, requested_h);
    let mut node = if kind == "sticky" {
        Node::sticky(id.clone(), text.clone(), x, y, w, h, YELLOW)
    } else {
        Node::shape(id.clone(), kind.clone(), x, y, w, h)
    };
    node.text = text;
    node.layer = lid;
    if kind == "line" || kind == "arrow" || kind == "double_arrow" {
        node.style.fill = Fill::None;
    }
    set_style_from(&mut node.style, args);
    if let Some(r) = f_arg(args, "rotation") {
        node.rotation = r;
    }
    add_node_to(doc, idx, node)?;
    doc.touch();
    Ok(json!({"ok": true, "id": id, "type": "shape", "kind": kind, "page": idx}))
}

/// Whether a node can be edited: the node itself and its layer must be
/// unlocked and the layer must be visible.
fn node_editable(doc: &Document, id: &str) -> bool {
    let Some((pi, _)) = doc.node_location(id) else { return false };
    let page = &doc.pages[pi];
    let Some(node) = page.node(id) else { return false };
    if node.locked {
        return false;
    }
    page.layer(&node.layer)
        .map(|layer| layer.visible && !layer.locked)
        .unwrap_or(true)
}

fn update_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("id or ids is required".into());
    }
    let mut updated = Vec::new();
    for id in &ids {
        let page_idx = find_node_page(doc, id)?;
        let new_layer = s_arg(args, "layer").and_then(|v| {
            doc.pages
                .get(page_idx)
                .and_then(|p| p.layers.iter().find(|l| l.id == v || l.name == v))
                .map(|l| l.id.clone())
        });
        let editing_visibility = b_arg(args, "locked").is_some() || b_arg(args, "hidden").is_some();
        if !node_editable(doc, id) && !editing_visibility {
            continue;
        }
        let node = doc.node_mut(id).ok_or_else(|| format!("unknown object '{id}'"))?;
        if let Some(v) = f_arg(args, "x") {
            node.x = v;
        }
        if let Some(v) = f_arg(args, "y") {
            node.y = v;
        }
        let requested_w = f_arg(args, "w");
        let requested_h = f_arg(args, "h");
        if requested_w.is_some() || requested_h.is_some() {
            let kind = node.shape_kind().map(str::to_string);
            let (w, h) = if let Some(kind) = kind {
                crate::shapes_extra::constrain_resize(
                    &kind,
                    node.w,
                    node.h,
                    requested_w,
                    requested_h,
                )
            } else {
                (
                    requested_w.unwrap_or(node.w),
                    requested_h.unwrap_or(node.h),
                )
            };
            node.w = w.max(2.0);
            node.h = h.max(2.0);
        }
        if let Some(v) = f_arg(args, "rotation") {
            node.rotation = v;
        }
        if let Some(v) = s_arg(args, "text") {
            node.text = v;
        }
        if let Some(v) = s_arg(args, "name") {
            node.name = v;
        }
        if let Some(v) = b_arg(args, "locked") {
            node.locked = v;
        }
        if let Some(v) = b_arg(args, "hidden") {
            node.hidden = v;
        }
        if let Some(v) = s_arg(args, "group") {
            node.group = if v.is_empty() { None } else { Some(v) };
        }
        if let Some(layer) = new_layer {
            node.layer = layer;
        }
        if let Some(v) = s_arg(args, "link") {
            node.link = v;
        }
        set_style_from(&mut node.style, args);
        updated.push(id.clone());
    }
    doc.touch();
    Ok(json!({"ok": true, "updated": updated}))
}

fn delete_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids: Vec<String> = target_ids(args).into_iter().filter(|id| node_editable(doc, id)).collect();
    if ids.is_empty() {
        return Err("no editable objects to delete".into());
    }
    let mut removed = 0;
    for page in &mut doc.pages {
        let before = page.nodes.len();
        page.nodes.retain(|n| !ids.contains(&n.id));
        removed += before - page.nodes.len();
        page.connectors.retain(|c| {
            let from_removed = c.from.node().map(|n| ids.contains(&n.to_string())).unwrap_or(false);
            let to_removed = c.to.node().map(|n| ids.contains(&n.to_string())).unwrap_or(false);
            !(from_removed || to_removed)
        });
    }
    doc.touch();
    Ok(json!({"ok": true, "removed": removed}))
}

fn duplicate_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("id or ids is required".into());
    }
    let dx = f_arg(args, "dx").unwrap_or(24.0);
    let dy = f_arg(args, "dy").unwrap_or(24.0);
    let mut created = Vec::new();
    for id in &ids {
        let (page_idx, _) = doc
            .node_location(id)
            .ok_or_else(|| format!("unknown object '{id}'"))?;
        let mut node = doc.pages[page_idx].node(id).cloned().unwrap();
        let new_id = doc.alloc_id("n");
        node.id = new_id.clone();
        node.x += dx;
        node.y += dy;
        doc.pages[page_idx].nodes.push(node);
        created.push(new_id);
    }
    doc.touch();
    Ok(json!({"ok": true, "ids": created}))
}

fn move_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids: Vec<String> = target_ids(args).into_iter().filter(|id| node_editable(doc, id)).collect();
    if ids.is_empty() {
        return Err("no editable objects to move".into());
    }
    let dx = f_arg(args, "dx").unwrap_or(0.0);
    let dy = f_arg(args, "dy").unwrap_or(0.0);
    for id in &ids {
        let node = doc.node_mut(id).ok_or_else(|| format!("unknown object '{id}'"))?;
        node.x = f_arg(args, "x").unwrap_or(node.x + dx);
        node.y = f_arg(args, "y").unwrap_or(node.y + dy);
    }
    doc.touch();
    Ok(json!({"ok": true, "ids": ids}))
}

fn align_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("ids is required".into());
    }
    let mode = s_arg(args, "mode").unwrap_or_else(|| "left".into());
    let page_idx = find_node_page(doc, &ids[0])?;
    let mut union: Option<Rect> = None;
    for id in &ids {
        if let Some(n) = doc.node(id) {
            let b = n.rotated_bounds();
            union = Some(union.map(|u| u.union(b)).unwrap_or(b));
        }
    }
    let bounds = union.ok_or("no objects to align")?;
    for id in &ids {
        if let Some(n) = doc.node_mut(id) {
            match mode.as_str() {
                "left" => n.x = bounds.x,
                "hcenter" | "center" => n.x = bounds.center().x - n.w / 2.0,
                "right" => n.x = bounds.right() - n.w,
                "top" => n.y = bounds.y,
                "vcenter" | "middle" => n.y = bounds.center().y - n.h / 2.0,
                "bottom" => n.y = bounds.bottom() - n.h,
                _ => return Err(format!("unknown align mode '{mode}'")),
            }
        }
    }
    doc.touch();
    Ok(json!({"ok": true, "page": page_idx, "mode": mode, "ids": ids}))
}

fn distribute_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.len() < 3 {
        return Err("distribute needs at least three objects".into());
    }
    let axis = s_arg(args, "axis").unwrap_or_else(|| "horizontal".into());
    let page_idx = find_node_page(doc, &ids[0])?;
    if axis == "vertical" {
        let mut items: Vec<(String, f64, f64)> = ids
            .iter()
            .filter_map(|id| doc.node(id).map(|n| (id.clone(), n.y, n.h)))
            .collect();
        items.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let top = items.first().map(|i| i.1).unwrap_or(0.0);
        let bottom = items.last().map(|i| i.1 + i.2).unwrap_or(0.0);
        let sum: f64 = items.iter().map(|i| i.2).sum();
        let gap = (bottom - top - sum) / (items.len() - 1) as f64;
        let mut cursor = top;
        for (id, _, h) in items {
            if let Some(n) = doc.node_mut(&id) {
                n.y = cursor;
            }
            cursor += h + gap;
        }
    } else {
        let mut items: Vec<(String, f64, f64)> = ids
            .iter()
            .filter_map(|id| doc.node(id).map(|n| (id.clone(), n.x, n.w)))
            .collect();
        items.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        let left = items.first().map(|i| i.1).unwrap_or(0.0);
        let right = items.last().map(|i| i.1 + i.2).unwrap_or(0.0);
        let sum: f64 = items.iter().map(|i| i.2).sum();
        let gap = (right - left - sum) / (items.len() - 1) as f64;
        let mut cursor = left;
        for (id, _, w) in items {
            if let Some(n) = doc.node_mut(&id) {
                n.x = cursor;
            }
            cursor += w + gap;
        }
    }
    doc.touch();
    Ok(json!({"ok": true, "page": page_idx, "axis": axis}))
}

fn order_objects(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("ids is required".into());
    }
    let mode = s_arg(args, "mode").unwrap_or_else(|| "front".into());
    let page_idx = find_node_page(doc, &ids[0])?;
    let page = &mut doc.pages[page_idx];
    for id in &ids {
        let Some(pos) = page.nodes.iter().position(|n| &n.id == id) else {
            continue;
        };
        let node = page.nodes.remove(pos);
        match mode.as_str() {
            "front" => page.nodes.push(node),
            "back" => page.nodes.insert(0, node),
            "forward" => {
                let target = (pos + 1).min(page.nodes.len());
                page.nodes.insert(target, node);
            }
            "backward" => {
                let target = pos.saturating_sub(1);
                page.nodes.insert(target, node);
            }
            _ => page.nodes.insert(pos, node),
        }
    }
    doc.touch();
    Ok(json!({"ok": true, "page": page_idx, "mode": mode}))
}

fn group_objects(doc: &mut Document, args: &Value, group: bool) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("ids is required".into());
    }
    let gid = if group {
        Some(
            s_arg(args, "group")
                .unwrap_or_else(|| doc.alloc_id("g")),
        )
    } else {
        None
    };
    for id in &ids {
        if let Some(n) = doc.node_mut(id) {
            n.group = gid.clone();
        }
    }
    doc.touch();
    Ok(json!({"ok": true, "group": gid, "ids": ids}))
}

// ---------------------------------------------------------------------------
// Connectors
// ---------------------------------------------------------------------------

fn parse_endpoint(doc: &Document, value: Option<&Value>, point_key: &str, args: &Value) -> Endpoint {
    if let Some(v) = value {
        if let Some(node_id) = v.as_str() {
            if doc.node(node_id).is_some() {
                let side = match s_arg(args, if point_key == "from" { "from_side" } else { "to_side" }) {
                    Some(s) => match s.to_ascii_lowercase().as_str() {
                        "top" => Anchor::Top,
                        "right" => Anchor::Right,
                        "bottom" => Anchor::Bottom,
                        "left" => Anchor::Left,
                        _ => Anchor::Auto,
                    },
                    None => Anchor::Auto,
                };
                return Endpoint::Attached {
                    node: node_id.to_string(),
                    side,
                };
            }
        }
        if let Some(o) = v.as_object() {
            if let (Some(x), Some(y)) = (o.get("x").and_then(|v| v.as_f64()), o.get("y").and_then(|v| v.as_f64())) {
                return Endpoint::Point { x, y };
            }
        }
    }
    if let Some(p) = get(args, point_key) {
        if let (Some(x), Some(y)) = (
            p.get("x").and_then(|v| v.as_f64()),
            p.get("y").and_then(|v| v.as_f64()),
        ) {
            return Endpoint::Point { x, y };
        }
    }
    Endpoint::None
}

/// Map a generated data diagram into a page, binding nodes to their table rows.
fn apply_generated(
    doc: &mut Document,
    generated: data::GeneratedDiagram,
    page_idx: usize,
    table: Option<&data::DataTable>,
    id_field: &str,
) -> Result<Value, String> {
    let layer = doc.pages.get(page_idx).map(|p| p.first_layer_id()).unwrap_or_else(|| "l1".into());
    let mut nodes = Vec::new();
    let mut ids = std::collections::BTreeMap::new();
    for gn in generated.nodes {
        let id = doc.alloc_id("n");
        let mut node = Node::shape(id.clone(), gn.kind.clone(), gn.x, gn.y, gn.w, gn.h);
        node.text = gn.label.clone();
        node.layer = layer.clone();
        if !gn.fill.is_empty() {
            node.style.fill = Fill::solid(gn.fill.clone());
        }
        if let Some(table) = table {
            if let Some(row) = table.row_by_value(id_field, &gn.key) {
                node.data = Some(data::DataBinding::new(table.id.clone(), row.id.clone()));
            }
        }
        ids.insert(gn.key, id.clone());
        nodes.push(node);
    }
    let mut connectors = Vec::new();
    for gc in generated.connectors {
        let (Some(from), Some(to)) = (ids.get(&gc.from), ids.get(&gc.to)) else { continue };
        let cid = doc.alloc_id("c");
        let mut conn = Connector::new(
            cid,
            Endpoint::Attached { node: from.clone(), side: Anchor::Auto },
            Endpoint::Attached { node: to.clone(), side: Anchor::Auto },
            layer.clone(),
        );
        conn.label = gc.label;
        connectors.push(conn);
    }
    let page = doc.pages.get_mut(page_idx).ok_or("page missing")?;
    let node_count = nodes.len();
    let connector_count = connectors.len();
    page.nodes.extend(nodes);
    page.connectors.extend(connectors);
    doc.touch();
    Ok(json!({"ok": true, "page": page_idx, "nodes": node_count, "connectors": connector_count, "title": generated.title}))
}

fn add_connector(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let idx = page_index(doc, args)?;
    if let Some(Value::String(node)) = get(args, "from") {
        if doc.node(node).is_none() {
            return Err(format!("unknown object '{node}'"));
        }
    }
    if let Some(Value::String(node)) = get(args, "to") {
        if doc.node(node).is_none() {
            return Err(format!("unknown object '{node}'"));
        }
    }
    let from = parse_endpoint(doc, get(args, "from"), "from_point", args);
    let to = parse_endpoint(doc, get(args, "to"), "to_point", args);
    if matches!(from, Endpoint::None) {
        return Err("from is required (a node id or {x,y})".into());
    }
    if matches!(to, Endpoint::None) {
        return Err("to is required (a node id or {x,y})".into());
    }
    let id = s_arg(args, "id").unwrap_or_else(|| doc.alloc_id("c"));
    let layer = from
        .node()
        .and_then(|n| doc.node(n))
        .map(|n| n.layer.clone())
        .unwrap_or_else(|| layer_id(doc, idx, args));
    let mut conn = Connector::new(id.clone(), from, to, layer);
    apply_connector_args(&mut conn, args);
    doc.pages[idx].connectors.push(conn);
    doc.touch();
    Ok(json!({"ok": true, "id": id, "page": idx}))
}

fn apply_connector_args(conn: &mut Connector, args: &Value) {
    if let Some(v) = s_arg(args, "routing") {
        conn.routing = match v.to_ascii_lowercase().as_str() {
            "elbow" | "orthogonal" => Routing::Elbow,
            "curved" | "curve" => Routing::Curved,
            _ => Routing::Straight,
        };
    }
    if let Some(v) = s_arg(args, "label") {
        conn.label = v;
    }
    if let Some(v) = s_arg(args, "stroke").or_else(|| s_arg(args, "color")) {
        conn.stroke = v;
    }
    if let Some(v) = f_arg(args, "width").or_else(|| f_arg(args, "stroke_width")) {
        conn.stroke_width = v.max(0.2);
    }
    if let Some(v) = s_arg(args, "dash") {
        conn.dash = match v.to_ascii_lowercase().as_str() {
            "dashed" => DashStyle::Dashed,
            "dotted" => DashStyle::Dotted,
            _ => DashStyle::Solid,
        };
    }
    if let Some(v) = s_arg(args, "start_arrow") {
        conn.start_arrow = parse_arrow(&v);
    }
    if let Some(v) = s_arg(args, "end_arrow") {
        conn.end_arrow = parse_arrow(&v);
    }
    if let Some(v) = f_arg(args, "curvature") {
        conn.curvature = v;
    }
}

fn parse_arrow(v: &str) -> Arrow {
    match v.to_ascii_lowercase().as_str() {
        "none" | "false" => Arrow::None,
        "open" => Arrow::Open,
        "diamond" => Arrow::Diamond,
        "circle" => Arrow::Circle,
        _ => Arrow::Triangle,
    }
}

fn update_connector(doc: &mut Document, args: &Value) -> Result<Value, String> {
    let ids = target_ids(args);
    if ids.is_empty() {
        return Err("id is required".into());
    }
    let new_from = get(args, "from").map(|v| parse_endpoint(doc, Some(v), "from_point", args));
    let new_to = get(args, "to").map(|v| parse_endpoint(doc, Some(v), "to_point", args));
    let mut found = Vec::new();
    for page in &mut doc.pages {
        for conn in page.connectors.iter_mut().filter(|c| ids.contains(&c.id)) {
            apply_connector_args(conn, args);
            if let Some(ep) = &new_from {
                conn.from = ep.clone();
            }
            if let Some(ep) = &new_to {
                conn.to = ep.clone();
            }
            found.push(conn.id.clone());
        }
    }
    if found.is_empty() {
        return Err("unknown connector".into());
    }
    doc.touch();
    Ok(json!({"ok": true, "updated": found}))
}

// ---------------------------------------------------------------------------
// Selection helpers used by the GUI
// ---------------------------------------------------------------------------

/// Expand a selection so every object in a group travels with it.
pub fn expand_groups(page: &Page, ids: &[String]) -> Vec<String> {
    let mut groups: Vec<String> = Vec::new();
    for id in ids {
        if let Some(n) = page.node(id) {
            if let Some(g) = &n.group {
                if !groups.contains(g) {
                    groups.push(g.clone());
                }
            }
        }
    }
    let mut out = ids.to_vec();
    for node in &page.nodes {
        if let Some(g) = &node.group {
            if groups.contains(g) && !out.contains(&node.id) {
                out.push(node.id.clone());
            }
        }
    }
    out
}

/// Useful for the inspector: the union bounds of a selection.
pub fn selection_rect(page: &Page, ids: &[String]) -> Option<Rect> {
    geometry::selection_bounds(page, ids)
}

#[cfg(test)]
mod data_command_tests {
    use super::*;

    #[test]
    fn imports_binds_and_generates_an_org_chart() {
        let mut doc = Document::new("Data test");
        let imported = execute(
            &mut doc,
            "data.import_csv",
            &json!({"text":"id,name,reports_to\n1,Ada,\n2,Grace,1\n3,Lin,1","name":"Team"}),
        )
        .expect("import csv");
        assert_eq!(imported["table"]["rows"], 3);
        assert_eq!(doc.data_tables.len(), 1);

        let generated = execute(
            &mut doc,
            "data.org_chart",
            &json!({"table":"Team","id_field":"id","label_field":"name","parent_field":"reports_to"}),
        )
        .expect("generate org chart");
        assert_eq!(generated["nodes"], 3);
        assert_eq!(doc.page_or_first().nodes.len(), 3);
        // Every generated node is bound to its source row.
        assert!(doc.page_or_first().nodes.iter().all(|n| n.data.is_some()));

        execute(
            &mut doc,
            "data.conditional.add",
            &json!({"field":"name","operator":"contains","value":"a","target":"fill","color":"#ff0000"}),
        )
        .expect("add rule");
        let applied = execute(&mut doc, "data.apply", &json!({})).expect("apply rules");
        assert!(applied["formatted"].as_u64().unwrap_or(0) > 0);
        assert!(doc
            .page_or_first()
            .nodes
            .iter()
            .any(|n| n.style.fill.primary().eq_ignore_ascii_case("#ff0000")));
    }

    #[test]
    fn binds_a_node_to_a_row_and_clears_it() {
        let mut doc = Document::new("Binding test");
        execute(
            &mut doc,
            "data.import_json",
            &json!({"text":"[{\"id\":\"r1\",\"name\":\"Ada\"},{\"id\":\"r2\",\"name\":\"Grace\"}]","name":"People"}),
        )
        .expect("import json");
        let shape = execute(&mut doc, "shape.add", &json!({"kind":"rectangle"})).expect("shape");
        let id = shape["id"].as_str().unwrap().to_string();
        execute(
            &mut doc,
            "data.bind",
            &json!({"id":id,"table":"People","row":"r2"}),
        )
        .expect("bind");
        assert_eq!(doc.node(&id).unwrap().data.as_ref().unwrap().row_id, "r2");
        execute(&mut doc, "data.unbind", &json!({"ids":[id]})).expect("unbind");
        assert!(doc.node(&id).unwrap().data.is_none());
    }

    #[test]
    fn adding_an_extreme_actor_keeps_its_proportions() {
        let mut doc = Document::new("Aspect test");
        let added = execute(
            &mut doc,
            "shape.add",
            &json!({"kind":"uml_actor","w":800.0,"h":100.0}),
        )
        .expect("add actor");
        let id = added["id"].as_str().unwrap();
        let node = doc.node(id).expect("actor");
        assert!((node.w / node.h - 80.0 / 130.0).abs() < 1e-9);
        assert!(node.h <= 100.0 && node.w <= 800.0);
    }

    #[test]
    fn resizing_an_actor_derives_the_other_axis() {
        let mut doc = Document::new("Aspect test");
        let added = execute(&mut doc, "shape.add", &json!({"kind":"uml_actor"})).expect("add actor");
        let id = added["id"].as_str().unwrap().to_string();
        execute(&mut doc, "shape.resize", &json!({"id":id,"w":200.0})).expect("resize actor");
        let node = doc.node(&id).expect("actor");
        assert_eq!((node.w, node.h), (200.0, 325.0));
        execute(&mut doc, "shape.update", &json!({"id":id,"h":65.0})).expect("height edit");
        let node = doc.node(&id).expect("actor");
        assert!((node.w - 40.0).abs() < 1e-9 && (node.h - 65.0).abs() < 1e-9);
    }

    #[test]
    fn line_weight_is_independent_of_corner_radius() {
        let mut doc = Document::new("Style test");
        let added = execute(
            &mut doc,
            "shape.add",
            &json!({"kind":"rounded_rectangle","radius":24.0}),
        )
        .expect("add rounded rectangle");
        let id = added["id"].as_str().unwrap().to_string();

        execute(&mut doc, "shape.update", &json!({"id":id,"stroke_width":40.0}))
            .expect("thick line");
        let node = doc.node(&id).expect("shape");
        assert_eq!(node.style.stroke_width, 10.0);
        assert_eq!(node.style.radius, 24.0);

        execute(&mut doc, "shape.update", &json!({"id":id,"stroke_width":0.2}))
            .expect("thin line");
        let node = doc.node(&id).expect("shape");
        assert_eq!(node.style.stroke_width, 0.5);
        assert_eq!(node.style.radius, 24.0);

        execute(&mut doc, "shape.update", &json!({"id":id,"radius":8.0}))
            .expect("corner radius");
        let node = doc.node(&id).expect("shape");
        assert_eq!(node.style.radius, 8.0);
        assert_eq!(node.style.stroke_width, 0.5);
    }

    #[test]
    fn a_fixed_height_control_ignores_a_tall_box() {
        let mut doc = Document::new("Aspect test");
        let added = execute(
            &mut doc,
            "shape.add",
            &json!({"kind":"wire_input","w":300.0,"h":200.0}),
        )
        .expect("add input");
        let id = added["id"].as_str().unwrap();
        let node = doc.node(id).expect("input");
        assert_eq!((node.w, node.h), (300.0, 44.0));
    }
}

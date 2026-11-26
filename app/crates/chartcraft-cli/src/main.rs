//! Headless command-line tools for ChartCraft boards.

mod mcp;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chartcraft_core::commands;
use chartcraft_core::io;
use chartcraft_core::model::Document;
use chartcraft_core::render::{self, ExportOptions};
use serde_json::{json, Value};

const HELP: &str = r##"ChartCraft CLI — diagramming and whiteboards from the terminal

USAGE
  chartcraft-cli new <file> [--title T] [--template ID] [--theme light|dark] [--force]
  chartcraft-cli sample <file>            # write the built-in showcase board
  chartcraft-cli run <script.json> --out <file> [--in <file>]
  chartcraft-cli command <file> <command> [--args JSON] [--key value ...]
  chartcraft-cli add-shape <file> --kind rectangle [--x 80] [--y 80] [--w 160] [--h 90] [--text "..."]
  chartcraft-cli add-sticky <file> --text "..." [--color "#ffd6e8"] [--x 80] [--y 80]
  chartcraft-cli add-text <file> --text "..." [--size 24] [--x 60] [--y 40]
  chartcraft-cli set-text <file> --id n3 --text "New label"
  chartcraft-cli connect <file> --from n2 --to n3 [--label "Yes"] [--routing elbow]
  chartcraft-cli add-page <file> [--name "Roadmap"]
  chartcraft-cli export <file> -o <out.png|out.svg> [--format png|svg] [--page N|ID|NAME] [--scale N] [--padding N] [--transparent]
  chartcraft-cli inspect <file> [--json]
  chartcraft-cli commands [--filter text] [--json]
  chartcraft-cli mcp [--file board.chartcraft]
  chartcraft-cli version

Every board is a plain .chartcraft JSON file. No account, network or telemetry.
"##;

fn main() {
    // A pipe closing early (`inspect board | head`) is normal, not an error.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "help" || args[0] == "--help" || args[0] == "-h" {
        print!("{HELP}");
        return;
    }
    if args[0] == "version" || args[0] == "--version" {
        println!("chartcraft-cli {}", chartcraft_core::VERSION);
        return;
    }
    let result = match args[0].as_str() {
        "new" => cmd_new(&args[1..]),
        "sample" => cmd_sample(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "command" | "cmd" => cmd_command(&args[1..]),
        "add-shape" | "add_shape" => cmd_add_shape(&args[1..]),
        "add-sticky" | "add_sticky" => cmd_add_sticky(&args[1..]),
        "add-text" | "add_text" => cmd_add_text(&args[1..]),
        "set-text" | "set_text" => cmd_set_text(&args[1..]),
        "connect" => cmd_connect(&args[1..]),
        "add-page" | "add_page" => cmd_add_page(&args[1..]),
        "export" => cmd_export(&args[1..]),
        "inspect" => cmd_inspect(&args[1..]),
        "commands" => cmd_commands(&args[1..]),
        "mcp" => {
            if let Err(e) = mcp::run(&args[1..]) {
                eprintln!("mcp error: {e}");
                std::process::exit(1);
            }
            return;
        }
        other => {
            eprintln!("unknown command '{other}'\n\n{HELP}");
            std::process::exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

// ---------------------------------------------------------------------------
// Parsing
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Args {
    positional: Vec<String>,
    flags: BTreeMap<String, String>,
}

fn flag_key(name: &str) -> String {
    // Command arguments use snake_case. Accept the documented `--font-size`
    // spelling as well as `--font_size` by normalising every flag name.
    name.replace('-', "_")
}

impl Args {
    fn parse(raw: &[String]) -> Result<Self, String> {
        let mut out = Args::default();
        let mut i = 0;
        while i < raw.len() {
            let arg = &raw[i];
            if arg == "--" {
                out.positional.extend(raw[i + 1..].iter().cloned());
                break;
            }
            if let Some(rest) = arg.strip_prefix("--") {
                if let Some((k, v)) = rest.split_once('=') {
                    out.flags.insert(flag_key(k), v.into());
                } else {
                    let key = flag_key(rest);
                    if i + 1 < raw.len() && !raw[i + 1].starts_with("--") {
                        out.flags.insert(key, raw[i + 1].clone());
                        i += 1;
                    } else {
                        out.flags.insert(key, "true".into());
                    }
                }
            } else if let Some(rest) = arg.strip_prefix('-') {
                if rest.len() == 1 && i + 1 < raw.len() {
                    out.flags.insert(rest.into(), raw[i + 1].clone());
                    i += 1;
                } else {
                    out.flags.insert(flag_key(rest), "true".into());
                }
            } else {
                out.positional.push(arg.clone());
            }
            i += 1;
        }
        Ok(out)
    }

    fn flag(&self, name: &str) -> Option<&str> {
        self.flags.get(name).map(|s| s.as_str())
    }

    fn has(&self, name: &str) -> bool {
        self.flags.contains_key(name)
    }

    fn file(&self, index: usize) -> Result<&str, String> {
        self.positional
            .get(index)
            .map(|s| s.as_str())
            .ok_or_else(|| "a board file is required".to_string())
    }

    fn json_flags(&self) -> Value {
        let mut map = serde_json::Map::new();
        for (k, v) in &self.flags {
            if matches!(k.as_str(), "args" | "json" | "out" | "o" | "in" | "force" | "quiet" | "json_out" | "dry_run") {
                continue;
            }
            map.insert(k.clone(), auto_value(v));
        }
        Value::Object(map)
    }
}

fn auto_value(s: &str) -> Value {
    if let Ok(v) = serde_json::from_str::<Value>(s) {
        if v.is_array() || v.is_object() {
            return v;
        }
    }
    if let Ok(i) = s.parse::<i64>() {
        return json!(i);
    }
    if let Ok(f) = s.parse::<f64>() {
        return json!(f);
    }
    if s == "true" {
        return json!(true);
    }
    if s == "false" {
        return json!(false);
    }
    json!(s)
}

fn board_path(path: &str) -> PathBuf {
    let p = PathBuf::from(path);
    if p.extension().is_none() {
        p.with_extension("chartcraft")
    } else {
        p
    }
}

fn load(path: &str) -> Result<(Document, PathBuf), String> {
    let p = board_path(path);
    let doc = io::load(&p)?;
    Ok((doc, p))
}

fn resolve_page_arg(doc: &Document, raw: &str) -> Result<usize, String> {
    if doc.pages.is_empty() {
        return Err("the board has no pages".into());
    }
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
        .position(|page| page.id == raw || page.name == raw)
        .ok_or_else(|| format!("unknown page '{raw}' (use an index, id or name)"))
}

fn print_json(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn cmd_new(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let path = board_path(args.file(0)?);
    if path.exists() && !args.has("force") {
        return Err(format!(
            "{} already exists (use --force to overwrite)",
            path.display()
        ));
    }
    let title = args
        .flag("title")
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled board")
                .replace(['-', '_'], " ")
        });
    let mut doc = Document::new(title);
    if let Some(theme) = args.flag("theme") {
        doc.theme = theme.to_string();
    }
    if let Some(template) = args.flag("template").or_else(|| args.flag("t")) {
        chartcraft_core::templates::apply_template(&mut doc, template, false)?;
    }
    io::save(&doc, &path)?;
    println!("Created {}", path.display());
    Ok(())
}

fn cmd_sample(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let path = board_path(args.file(0)?);
    if path.exists() && !args.has("force") {
        return Err(format!("{} already exists (use --force to overwrite)", path.display()));
    }
    let doc = chartcraft_core::templates::sample_document();
    io::save(&doc, &path)?;
    println!("Wrote sample board {}", path.display());
    Ok(())
}

fn cmd_run(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let script_path = board_path(args.file(0)?);
    let text = std::fs::read_to_string(&script_path)
        .map_err(|e| format!("could not read {}: {e}", script_path.display()))?;
    let script: Value = serde_json::from_str(&text)
        .map_err(|e| format!("{} is not valid JSON: {e}", script_path.display()))?;

    let mut doc = if let Some(input) = args.flag("in").or_else(|| args.flag("input")) {
        io::load(&board_path(input))?
    } else {
        let title = script
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Untitled board");
        let mut d = Document::new(title);
        if let Some(theme) = script.get("theme").and_then(|v| v.as_str()) {
            d.theme = theme.to_string();
        }
        if let Some(template) = script.get("template").and_then(|v| v.as_str()) {
            chartcraft_core::templates::apply_template(&mut d, template, false)?;
        }
        d
    };

    let commands = if let Some(list) = script.get("commands").and_then(|v| v.as_array()) {
        list.clone()
    } else if let Some(list) = script.as_array() {
        list.clone()
    } else {
        return Err("script must contain a 'commands' array".into());
    };

    for (i, entry) in commands.iter().enumerate() {
        let (name, cargs) = if let Some(name) = entry.as_str() {
            (name.to_string(), json!({}))
        } else {
            let name = entry
                .get("command")
                .or_else(|| entry.get("name"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("command {i} has no 'command' field"))?
                .to_string();
            (name, entry.get("args").cloned().unwrap_or_else(|| json!({})))
        };
        commands::execute(&mut doc, &name, &cargs)
            .map_err(|e| format!("command {} ({name}) failed: {e}", i + 1))?;
    }

    let out = if let Some(out) = args.flag("out").or_else(|| args.flag("o")) {
        board_path(out)
    } else {
        let stem = script_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("board");
        script_path.with_file_name(format!("{stem}.chartcraft"))
    };
    io::save(&doc, &out)?;
    println!("Ran {} commands", commands.len());
    println!("Saved {}", out.display());
    Ok(())
}

fn cmd_command(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let (mut doc, path) = load(args.file(0)?)?;
    let name = args
        .positional
        .get(1)
        .ok_or_else(|| "a command name is required".to_string())?;
    let mut cargs = args.json_flags();
    if let Some(v) = args.flag("args").or_else(|| args.flag("json")) {
        let parsed: Value = serde_json::from_str(v)
            .map_err(|e| format!("--args is not valid JSON: {e}"))?;
        if let (Some(base), Some(extra)) = (cargs.as_object_mut(), parsed.as_object()) {
            for (k, v) in extra {
                base.insert(k.clone(), v.clone());
            }
        }
    }
    let result = commands::execute(&mut doc, name, &cargs)?;
    if !args.has("dry_run") {
        io::save(&doc, &path)?;
    }
    print_json(&result);
    Ok(())
}

fn cmd_add_shape(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "shape.add")
}
fn cmd_add_sticky(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "sticky.add")
}
fn cmd_add_text(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "text.add")
}
fn cmd_set_text(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "shape.update")
}
fn cmd_connect(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "connector.add")
}
fn cmd_add_page(raw: &[String]) -> Result<(), String> {
    run_simple(raw, "page.add")
}

fn run_simple(raw: &[String], command: &str) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let (mut doc, path) = load(args.file(0)?)?;
    let cargs = args.json_flags();
    let result = commands::execute(&mut doc, command, &cargs)?;
    io::save(&doc, &path)?;
    print_json(&result);
    Ok(())
}

fn cmd_export(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let (doc, _) = load(args.file(0)?)?;
    let out = args
        .flag("o")
        .or_else(|| args.flag("out"))
        .ok_or_else(|| "an output path is required (-o out.png)".to_string())?;
    let format = args
        .flag("format")
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            Path::new(out)
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("png")
                .to_string()
        });
    let page = match args.flag("page") {
        Some(raw) => resolve_page_arg(&doc, raw)?,
        None => doc.active_page,
    };
    if page >= doc.pages.len() {
        return Err(format!(
            "active page {} is out of range (board has {} page{})",
            page,
            doc.pages.len(),
            if doc.pages.len() == 1 { "" } else { "s" }
        ));
    }
    let options = ExportOptions {
        page,
        padding: args
            .flag("padding")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(48.0),
        scale: args
            .flag("scale")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(2.0),
        background: !args.has("transparent"),
    };
    render::export_file(&doc, Path::new(out), &format, &options)?;
    println!("Exported {out} ({format}, page {page})");
    Ok(())
}

fn cmd_inspect(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let (doc, path) = load(args.file(0)?)?;
    if args.has("json") {
        print_json(&serde_json::to_value(&doc).map_err(|e| e.to_string())?);
        return Ok(());
    }
    println!("ChartCraft board: {}", doc.title);
    println!(
        "{}  ·  {} page{}  ·  {} objects  ·  {} connectors",
        path.display(),
        doc.pages.len(),
        if doc.pages.len() == 1 { "" } else { "s" },
        doc.pages.iter().map(|p| p.nodes.len()).sum::<usize>(),
        doc.pages.iter().map(|p| p.connectors.len()).sum::<usize>()
    );
    println!(
        "Format {} v{}  ·  theme {}  ·  active page {}",
        doc.format,
        doc.version,
        doc.theme,
        doc.active_page + 1
    );
    for (i, page) in doc.pages.iter().enumerate() {
        let marker = if i == doc.active_page { "*" } else { " " };
        println!();
        println!(
            "{marker} Page {} \"{}\"  ·  {} objects  ·  {} connectors  ·  {} layers  ·  {} comments",
            i + 1,
            page.name,
            page.nodes.len(),
            page.connectors.len(),
            page.layers.len(),
            page.comments.len()
        );
        for layer in &page.layers {
            let nodes = page.nodes.iter().filter(|n| n.layer == layer.id).count();
            println!(
                "    layer {} \"{}\"  {} object{}  {}{}",
                layer.id,
                layer.name,
                nodes,
                if nodes == 1 { "" } else { "s" },
                if layer.visible { "visible" } else { "hidden" },
                if layer.locked { " · locked" } else { "" }
            );
        }
        for node in page.nodes.iter().take(24) {
            println!(
                "    {}  {:<10}  {:.0},{:.0}  {:.0}×{:.0}  {}",
                node.id,
                node.kind_name(),
                node.x,
                node.y,
                node.w,
                node.h,
                node.describe()
            );
        }
        if page.nodes.len() > 24 {
            println!("    … {} more objects", page.nodes.len() - 24);
        }
        for conn in page.connectors.iter().take(12) {
            let from = conn.from.node().unwrap_or("point");
            let to = conn.to.node().unwrap_or("point");
            println!(
                "    {}  connector  {} → {}  {}  \"{}\"",
                conn.id,
                from,
                to,
                conn.routing.label(),
                conn.label
            );
        }
    }
    Ok(())
}

fn cmd_commands(raw: &[String]) -> Result<(), String> {
    let args = Args::parse(raw)?;
    let filter = args.flag("filter").unwrap_or("").to_ascii_lowercase();
    let specs = commands::command_specs();
    let filtered: Vec<_> = specs
        .iter()
        .filter(|s| {
            filter.is_empty()
                || s.name.to_ascii_lowercase().contains(&filter)
                || s.category.to_ascii_lowercase().contains(&filter)
                || s.summary.to_ascii_lowercase().contains(&filter)
        })
        .collect();
    if args.has("json") {
        let list: Vec<Value> = filtered
            .iter()
            .map(|s| {
                json!({
                    "name": s.name,
                    "category": s.category,
                    "summary": s.summary,
                    "args": s.args.iter().map(|(n,d)| json!({"name":n,"description":d})).collect::<Vec<_>>(),
                    "example": s.example,
                })
            })
            .collect();
        print_json(&json!({"commands": list}));
        return Ok(());
    }
    let shown = filtered.len();
    let mut category = "";
    for spec in filtered {
        if spec.category != category {
            category = spec.category;
            println!("\n{}", category.to_uppercase());
        }
        println!("  {:<20} {}", spec.name, spec.summary);
        if !spec.args.is_empty() {
            let names = spec
                .args
                .iter()
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
                .join(", ");
            println!("  {:<20} args: {names}", "");
        }
    }
    println!(
        "\n{} command{}. Every command accepts JSON args.",
        shown,
        if shown == 1 { "" } else { "s" }
    );
    Ok(())
}

#[allow(dead_code)]
fn unused(_: PathBuf) {}

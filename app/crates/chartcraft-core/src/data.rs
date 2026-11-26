//! Data-linked diagrams: tables, imports, conditional formatting and generated
//! org/process diagrams.
//!
//! This module is deliberately independent of pages and nodes. It parses tabular
//! data into [`DataTable`] values and produces [`GeneratedDiagram`] values that
//! the command layer, GUI or MCP server can map onto a page. Nothing here writes
//! to a [`Document`](crate::model::Document), which keeps imports easy to preview
//! before they are committed.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{LAVENDER, LIME, PINK, SKY, TEAL, YELLOW};

// ---------------------------------------------------------------------------
// Tables
// ---------------------------------------------------------------------------

/// The datatype shown in the data panel. Imports infer this from the values;
/// it is a presentation hint and does not restrict the stored string values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataColumnKind {
    #[default]
    Text,
    Number,
    Date,
    Boolean,
}

impl DataColumnKind {
    pub fn label(self) -> &'static str {
        match self {
            DataColumnKind::Text => "Text",
            DataColumnKind::Number => "Number",
            DataColumnKind::Date => "Date",
            DataColumnKind::Boolean => "Boolean",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataColumn {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub kind: DataColumnKind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub values: BTreeMap<String, String>,
}

impl DataRow {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            values: BTreeMap::new(),
        }
    }

    pub fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|v| v.as_str())
    }

    pub fn set_value(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataTable {
    #[serde(default = "next_table_id")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub columns: Vec<DataColumn>,
    #[serde(default)]
    pub rows: Vec<DataRow>,
}

impl Default for DataTable {
    fn default() -> Self {
        Self::new("Table")
    }
}

impl DataTable {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: next_table_id(),
            name: name.into(),
            columns: Vec::new(),
            rows: Vec::new(),
        }
    }

    pub fn column(&self, key: &str) -> Option<&DataColumn> {
        self.columns.iter().find(|c| c.key == key)
    }

    pub fn column_mut(&mut self, key: &str) -> Option<&mut DataColumn> {
        self.columns.iter_mut().find(|c| c.key == key)
    }

    pub fn row(&self, id: &str) -> Option<&DataRow> {
        self.rows.iter().find(|r| r.id == id)
    }

    pub fn row_mut(&mut self, id: &str) -> Option<&mut DataRow> {
        self.rows.iter_mut().find(|r| r.id == id)
    }

    /// The value of `key` in the row with `row_id`, if both exist.
    pub fn value(&self, row_id: &str, key: &str) -> Option<&str> {
        self.row(row_id)
            .and_then(|row| row.values.get(key))
            .map(|v| v.as_str())
    }

    /// Find a row by a column value, trimming surrounding whitespace.
    ///
    /// Generated diagrams use the id column's value as a node key; this helper
    /// resolves that key back to the row for a [`DataBinding`].
    pub fn row_by_value(&self, key: &str, value: &str) -> Option<&DataRow> {
        let value = value.trim();
        self.rows.iter().find(|row| {
            row.values
                .get(key)
                .map(|candidate| candidate.trim() == value)
                .unwrap_or(false)
        })
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn column_keys(&self) -> Vec<&str> {
        self.columns.iter().map(|c| c.key.as_str()).collect()
    }
}

/// A link from a node to one row of a data table. The main `Node` model can
/// carry this as `#[serde(default)] pub data: Option<DataBinding>`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataBinding {
    #[serde(default)]
    pub table_id: String,
    #[serde(default)]
    pub row_id: String,
}

impl DataBinding {
    pub fn new(table_id: impl Into<String>, row_id: impl Into<String>) -> Self {
        Self {
            table_id: table_id.into(),
            row_id: row_id.into(),
        }
    }
}

static NEXT_TABLE: AtomicU64 = AtomicU64::new(1);

fn next_table_id() -> String {
    format!(
        "t{}",
        NEXT_TABLE.fetch_add(1, AtomicOrdering::Relaxed)
    )
}

fn require_column(table: &DataTable, field: &str) -> Result<(), String> {
    if field.trim().is_empty() {
        return Err("column name is required".into());
    }
    if table.column(field).is_some() {
        Ok(())
    } else {
        Err(format!("unknown column '{field}'"))
    }
}

fn cell<'a>(row: &'a DataRow, field: &str) -> &'a str {
    row.values.get(field).map(|v| v.as_str()).unwrap_or("")
}

// ---------------------------------------------------------------------------
// CSV import
// ---------------------------------------------------------------------------

/// Parse comma-separated text into a table.
///
/// The first non-blank record is the header. Quoted fields may contain commas,
/// newlines and `""` escapes; CRLF and LF are both accepted. Unquoted fields are
/// trimmed. Ragged rows are padded with empty strings (extra fields are ignored)
/// and duplicate or empty header cells get keys such as `Name_2` or `column_3`.
pub fn parse_csv(text: &str) -> Result<DataTable, String> {
    let records = parse_csv_records(text)?;
    if records.is_empty() {
        return Err("CSV is empty".into());
    }

    let header = &records[0];
    let mut used = HashSet::new();
    let mut columns = Vec::with_capacity(header.len());
    for (index, raw) in header.iter().enumerate() {
        let label = raw.trim().to_string();
        let base = if label.is_empty() {
            format!("column_{}", index + 1)
        } else {
            label.clone()
        };
        let key = unique_key(&base, &mut used);
        let display = if label.is_empty() { key.clone() } else { label };
        columns.push(DataColumn {
            key,
            label: display,
            kind: DataColumnKind::Text,
        });
    }

    let mut rows = Vec::new();
    for (index, record) in records.iter().enumerate().skip(1) {
        let mut values = BTreeMap::new();
        for (column_index, column) in columns.iter().enumerate() {
            let value = record.get(column_index).cloned().unwrap_or_default();
            values.insert(column.key.clone(), value);
        }
        rows.push(DataRow {
            id: format!("r{}", index),
            values,
        });
    }

    let mut table = DataTable::new("CSV import");
    table.columns = columns;
    table.rows = rows;
    infer_table_kinds(&mut table);
    Ok(table)
}

/// Split CSV text into records. Blank lines are dropped; quoted newlines are
/// kept inside their field.
fn parse_csv_records(text: &str) -> Result<Vec<Vec<String>>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut in_quotes = false;
    let mut after_quote = false;
    let mut record_started = false;
    let mut quote_start_line = 1usize;
    let mut line = 1usize;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            match ch {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                        after_quote = true;
                    }
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    field.push('\n');
                    line += 1;
                }
                '\n' => {
                    field.push('\n');
                    line += 1;
                }
                other => field.push(other),
            }
            continue;
        }

        match ch {
            '"' if !after_quote && field.trim().is_empty() => {
                field.clear();
                quoted = true;
                in_quotes = true;
                record_started = true;
                quote_start_line = line;
            }
            '"' if after_quote => {
                return Err(format!(
                    "unexpected quote after a quoted field on line {line}"
                ));
            }
            '"' => field.push('"'),
            ',' => {
                record.push(finish_csv_field(&mut field, quoted));
                quoted = false;
                after_quote = false;
                record_started = true;
            }
            ' ' | '\t' if after_quote => {}
            '\r' | '\n' => {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                record.push(finish_csv_field(&mut field, quoted));
                quoted = false;
                after_quote = false;
                if record_started {
                    records.push(std::mem::take(&mut record));
                } else {
                    record.clear();
                }
                record_started = false;
                line += 1;
            }
            other => {
                if after_quote {
                    return Err(format!(
                        "unexpected character '{other}' after a quoted field on line {line}"
                    ));
                }
                if !other.is_whitespace() {
                    record_started = true;
                }
                field.push(other);
            }
        }
    }

    if in_quotes {
        return Err(format!(
            "unterminated quoted field starting on line {quote_start_line}"
        ));
    }

    if record_started {
        record.push(finish_csv_field(&mut field, quoted));
        records.push(record);
    }

    Ok(records)
}

fn finish_csv_field(field: &mut String, quoted: bool) -> String {
    let value = std::mem::take(field);
    if quoted {
        value
    } else {
        value.trim().to_string()
    }
}

fn unique_key(base: &str, used: &mut HashSet<String>) -> String {
    if used.insert(base.to_string()) {
        return base.to_string();
    }
    let mut suffix = 2;
    loop {
        let candidate = format!("{base}_{suffix}");
        if used.insert(candidate.clone()) {
            return candidate;
        }
        suffix += 1;
    }
}

// ---------------------------------------------------------------------------
// JSON import
// ---------------------------------------------------------------------------

/// Parse a JSON array of objects into a table.
///
/// Scalars become strings (`null` becomes an empty string, booleans become
/// `true`/`false`, numbers keep their JSON form) and nested objects or arrays
/// are stored as compact JSON. Columns follow the first time a key is seen
/// across the array.
pub fn parse_json(text: &str) -> Result<DataTable, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|err| format!("invalid JSON: {err}"))?;
    let Value::Array(items) = value else {
        return Err("JSON import expects an array of objects".into());
    };
    if items.is_empty() {
        return Err("JSON array has no rows".into());
    }

    let mut order: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let Value::Object(object) = item else {
            return Err(format!("JSON row {} is not an object", index + 1));
        };
        for key in object.keys() {
            if seen.insert(key.clone()) {
                order.push(key.clone());
            }
        }
    }

    let mut rows = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let Value::Object(object) = item else {
            return Err(format!("JSON row {} is not an object", index + 1));
        };
        let mut values = BTreeMap::new();
        for key in &order {
            let value = object.get(key).map(json_scalar).unwrap_or_default();
            values.insert(key.clone(), value);
        }
        rows.push(DataRow {
            id: format!("r{}", index + 1),
            values,
        });
    }

    let mut table = DataTable::new("JSON import");
    table.columns = order
        .into_iter()
        .map(|key| DataColumn {
            key: key.clone(),
            label: key,
            kind: DataColumnKind::Text,
        })
        .collect();
    table.rows = rows;
    infer_table_kinds(&mut table);
    Ok(table)
}

fn json_scalar(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        other => other.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Column inference
// ---------------------------------------------------------------------------

fn infer_table_kinds(table: &mut DataTable) {
    let kinds: Vec<DataColumnKind> = table
        .columns
        .iter()
        .map(|column| infer_kind(&table.rows, &column.key))
        .collect();
    for (column, kind) in table.columns.iter_mut().zip(kinds) {
        column.kind = kind;
    }
}

fn infer_kind(rows: &[DataRow], key: &str) -> DataColumnKind {
    let mut seen = false;
    let mut all_numbers = true;
    let mut all_booleans = true;
    let mut all_dates = true;

    for value in rows.iter().filter_map(|row| row.values.get(key)) {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        seen = true;
        if value.parse::<f64>().is_err() {
            all_numbers = false;
        }
        if !matches!(
            value.to_ascii_lowercase().as_str(),
            "true" | "false" | "yes" | "no"
        ) {
            all_booleans = false;
        }
        if !is_iso_date(value) {
            all_dates = false;
        }
    }

    if !seen {
        DataColumnKind::Text
    } else if all_numbers {
        DataColumnKind::Number
    } else if all_booleans {
        DataColumnKind::Boolean
    } else if all_dates {
        DataColumnKind::Date
    } else {
        DataColumnKind::Text
    }
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

// ---------------------------------------------------------------------------
// Conditional formatting
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatTarget {
    #[default]
    Fill,
    Stroke,
    Text,
}

impl FormatTarget {
    pub const ALL: &'static [FormatTarget] = &[Self::Fill, Self::Stroke, Self::Text];

    pub fn all() -> &'static [Self] {
        Self::ALL
    }

    pub fn key(self) -> &'static str {
        match self {
            FormatTarget::Fill => "fill",
            FormatTarget::Stroke => "stroke",
            FormatTarget::Text => "text",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FormatTarget::Fill => "Fill",
            FormatTarget::Stroke => "Stroke",
            FormatTarget::Text => "Text",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "background" => Some(FormatTarget::Fill),
            "stroke" | "border" | "line" => Some(FormatTarget::Stroke),
            "text" | "font" | "label" => Some(FormatTarget::Text),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionalOperator {
    #[default]
    Eq,
    Ne,
    Contains,
    StartsWith,
    EndsWith,
    Gt,
    Gte,
    Lt,
    Lte,
    Empty,
    NotEmpty,
}

impl ConditionalOperator {
    pub const ALL: &'static [ConditionalOperator] = &[
        Self::Eq,
        Self::Ne,
        Self::Contains,
        Self::StartsWith,
        Self::EndsWith,
        Self::Gt,
        Self::Gte,
        Self::Lt,
        Self::Lte,
        Self::Empty,
        Self::NotEmpty,
    ];

    pub fn all() -> &'static [Self] {
        Self::ALL
    }

    pub fn key(self) -> &'static str {
        match self {
            ConditionalOperator::Eq => "eq",
            ConditionalOperator::Ne => "ne",
            ConditionalOperator::Contains => "contains",
            ConditionalOperator::StartsWith => "starts_with",
            ConditionalOperator::EndsWith => "ends_with",
            ConditionalOperator::Gt => "gt",
            ConditionalOperator::Gte => "gte",
            ConditionalOperator::Lt => "lt",
            ConditionalOperator::Lte => "lte",
            ConditionalOperator::Empty => "empty",
            ConditionalOperator::NotEmpty => "not_empty",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ConditionalOperator::Eq => "is",
            ConditionalOperator::Ne => "is not",
            ConditionalOperator::Contains => "contains",
            ConditionalOperator::StartsWith => "starts with",
            ConditionalOperator::EndsWith => "ends with",
            ConditionalOperator::Gt => ">",
            ConditionalOperator::Gte => ">=",
            ConditionalOperator::Lt => "<",
            ConditionalOperator::Lte => "<=",
            ConditionalOperator::Empty => "is empty",
            ConditionalOperator::NotEmpty => "is not empty",
        }
    }

    /// Accepts serde keys as well as the short names used by commands and MCP.
    pub fn from_key(key: &str) -> Option<Self> {
        let key = key
            .trim()
            .to_ascii_lowercase()
            .replace('-', "_")
            .replace(' ', "_");
        match key.as_str() {
            "eq" | "=" | "==" | "equals" | "is" => Some(Self::Eq),
            "ne" | "!=" | "<>" | "not_equals" | "is_not" => Some(Self::Ne),
            "contains" => Some(Self::Contains),
            "starts_with" | "startswith" => Some(Self::StartsWith),
            "ends_with" | "endswith" => Some(Self::EndsWith),
            "gt" | ">" => Some(Self::Gt),
            "gte" | ">=" => Some(Self::Gte),
            "lt" | "<" => Some(Self::Lt),
            "lte" | "<=" => Some(Self::Lte),
            "empty" | "is_empty" => Some(Self::Empty),
            "not_empty" | "notempty" | "is_not_empty" => Some(Self::NotEmpty),
            _ => None,
        }
    }
}

static NEXT_RULE: AtomicU64 = AtomicU64::new(1);

fn next_rule_id() -> String {
    format!(
        "cr{}",
        NEXT_RULE.fetch_add(1, AtomicOrdering::Relaxed)
    )
}

/// One conditional-formatting rule. `field` is a column key; `value` is ignored
/// by the `Empty` and `NotEmpty` operators.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionalRule {
    #[serde(default = "next_rule_id")]
    pub id: String,
    #[serde(default)]
    pub field: String,
    #[serde(default)]
    pub operator: ConditionalOperator,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub target: FormatTarget,
    #[serde(default)]
    pub color: String,
}

impl ConditionalRule {
    pub fn new(
        field: impl Into<String>,
        operator: ConditionalOperator,
        value: impl Into<String>,
    ) -> Self {
        Self {
            id: next_rule_id(),
            field: field.into(),
            operator,
            value: value.into(),
            target: FormatTarget::Fill,
            color: YELLOW.to_string(),
        }
    }

    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn with_target(mut self, target: FormatTarget) -> Self {
        self.target = target;
        self
    }

    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = color.into();
        self
    }

    /// Evaluate the rule against one cell value.
    ///
    /// Text comparisons ignore case and surrounding whitespace. Ordering
    /// operators compare numerically when both sides are numbers and otherwise
    /// use a case-insensitive string order, which makes ISO dates work.
    pub fn matches(&self, value: &str) -> bool {
        let actual = value.trim();
        let expected = self.value.trim();
        match self.operator {
            ConditionalOperator::Eq => actual.to_lowercase() == expected.to_lowercase(),
            ConditionalOperator::Ne => actual.to_lowercase() != expected.to_lowercase(),
            ConditionalOperator::Contains => actual
                .to_lowercase()
                .contains(&expected.to_lowercase()),
            ConditionalOperator::StartsWith => actual
                .to_lowercase()
                .starts_with(&expected.to_lowercase()),
            ConditionalOperator::EndsWith => actual
                .to_lowercase()
                .ends_with(&expected.to_lowercase()),
            ConditionalOperator::Gt => {
                ordering_matches(actual, expected, |order| order == Ordering::Greater)
            }
            ConditionalOperator::Gte => ordering_matches(actual, expected, |order| {
                order == Ordering::Greater || order == Ordering::Equal
            }),
            ConditionalOperator::Lt => {
                ordering_matches(actual, expected, |order| order == Ordering::Less)
            }
            ConditionalOperator::Lte => ordering_matches(actual, expected, |order| {
                order == Ordering::Less || order == Ordering::Equal
            }),
            ConditionalOperator::Empty => actual.is_empty(),
            ConditionalOperator::NotEmpty => !actual.is_empty(),
        }
    }

    /// Evaluate the rule against a row. A missing field never matches.
    pub fn matches_row(&self, row: &DataRow) -> bool {
        row.values
            .get(&self.field)
            .map(|value| self.matches(value))
            .unwrap_or(false)
    }
}

fn ordering_matches(actual: &str, expected: &str, test: impl Fn(Ordering) -> bool) -> bool {
    if actual.is_empty() || expected.is_empty() {
        return false;
    }
    compare_values(actual, expected)
        .map(test)
        .unwrap_or(false)
}

fn compare_values(actual: &str, expected: &str) -> Option<Ordering> {
    if let (Ok(left), Ok(right)) = (actual.parse::<f64>(), expected.parse::<f64>()) {
        return left.partial_cmp(&right);
    }
    Some(actual.to_lowercase().cmp(&expected.to_lowercase()))
}

// ---------------------------------------------------------------------------
// Generated diagrams
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneratedNode {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    /// A shape kind such as `org_person`, `process` or `terminator`.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub h: f64,
    /// A solid fill colour ready for `Fill::solid`.
    #[serde(default)]
    pub fill: String,
}

impl GeneratedNode {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        kind: impl Into<String>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            kind: kind.into(),
            x,
            y,
            w,
            h,
            fill: fill.into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeneratedConnector {
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub label: String,
}

impl GeneratedConnector {
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            label: String::new(),
        }
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneratedDiagram {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub nodes: Vec<GeneratedNode>,
    #[serde(default)]
    pub connectors: Vec<GeneratedConnector>,
}

impl GeneratedDiagram {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            nodes: Vec::new(),
            connectors: Vec::new(),
        }
    }

    pub fn node(&self, key: &str) -> Option<&GeneratedNode> {
        self.nodes.iter().find(|node| node.key == key)
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

const ORG_NODE_W: f64 = 180.0;
const ORG_NODE_H: f64 = 90.0;
const ORG_SIBLING_GAP: f64 = 24.0;
const ORG_ROOT_GAP: f64 = 64.0;
const ORG_LEVEL_GAP: f64 = 56.0;

const PROCESS_NODE_W: f64 = 180.0;
const PROCESS_NODE_H: f64 = 76.0;
const PROCESS_GAP_X: f64 = 64.0;
const PROCESS_GAP_Y: f64 = 40.0;

const DEPTH_FILLS: &[&str] = &[LAVENDER, SKY, TEAL, YELLOW, PINK, LIME];

struct Hierarchy {
    order: Vec<String>,
    labels: BTreeMap<String, String>,
    parent_of: BTreeMap<String, String>,
    children: BTreeMap<String, Vec<String>>,
    roots: Vec<String>,
}

fn build_hierarchy(
    table: &DataTable,
    id_field: &str,
    label_field: &str,
    parent_field: &str,
) -> Result<Hierarchy, String> {
    require_column(table, id_field)?;
    require_column(table, label_field)?;
    require_column(table, parent_field)?;
    if table.rows.is_empty() {
        return Err("table has no rows".into());
    }

    let mut order = Vec::with_capacity(table.rows.len());
    let mut labels = BTreeMap::new();
    let mut parent_of = BTreeMap::new();
    let mut known = HashSet::new();

    for row in &table.rows {
        let id = cell(row, id_field).trim().to_string();
        if id.is_empty() {
            return Err(format!("row '{}' has an empty '{}'", row.id, id_field));
        }
        if !known.insert(id.clone()) {
            return Err(format!("duplicate id '{id}' in '{id_field}'"));
        }
        let label = cell(row, label_field).trim();
        let label = if label.is_empty() {
            id.clone()
        } else {
            label.to_string()
        };
        labels.insert(id.clone(), label);

        let parent = cell(row, parent_field).trim().to_string();
        if !parent.is_empty() {
            parent_of.insert(id.clone(), parent);
        }
        order.push(id);
    }

    for (id, parent) in &parent_of {
        if parent == id {
            return Err(format!("cycle in '{parent_field}' involving '{id}'"));
        }
        if !known.contains(parent) {
            return Err(format!("row '{id}' references unknown parent '{parent}'"));
        }
    }

    let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in &order {
        children.entry(id.clone()).or_default();
    }
    let mut roots = Vec::new();
    for id in &order {
        match parent_of.get(id) {
            Some(parent) => {
                if let Some(kids) = children.get_mut(parent) {
                    kids.push(id.clone());
                }
            }
            None => roots.push(id.clone()),
        }
    }
    if roots.is_empty() {
        return Err(format!(
            "cycle in '{parent_field}' involving '{}'",
            order[0]
        ));
    }

    // Every row has at most one parent, so anything unreachable from a root is
    // part of a cycle.
    let mut visited = HashSet::new();
    let mut stack = roots.clone();
    while let Some(id) = stack.pop() {
        if !visited.insert(id.clone()) {
            continue;
        }
        if let Some(kids) = children.get(&id) {
            stack.extend(kids.iter().cloned());
        }
    }
    if visited.len() != order.len() {
        let stuck = order
            .iter()
            .find(|id| !visited.contains(*id))
            .cloned()
            .unwrap_or_default();
        return Err(format!("cycle in '{parent_field}' involving '{stuck}'"));
    }

    Ok(Hierarchy {
        order,
        labels,
        parent_of,
        children,
        roots,
    })
}

/// Lay out a tree hierarchy and return top-left positions keyed by node key.
///
/// This is the same layout used by [`generate_org_chart`], exposed so callers
/// can place nodes drawn with their own styling. The table must have `id_field`
/// and `parent_field` columns; an empty parent cell marks a root.
pub fn auto_layout_tree(
    table: &DataTable,
    id_field: &str,
    parent_field: &str,
) -> Result<BTreeMap<String, (f64, f64)>, String> {
    let hierarchy = build_hierarchy(table, id_field, id_field, parent_field)?;
    Ok(layout_forest(&hierarchy))
}

fn layout_forest(hierarchy: &Hierarchy) -> BTreeMap<String, (f64, f64)> {
    let mut widths = BTreeMap::new();
    for key in &hierarchy.order {
        subtree_width(hierarchy, key, &mut widths);
    }

    let mut positions = BTreeMap::new();
    let mut cursor = 0.0;
    for root in &hierarchy.roots {
        place_subtree(hierarchy, root, cursor, 0, &widths, &mut positions);
        cursor += widths.get(root).copied().unwrap_or(ORG_NODE_W) + ORG_ROOT_GAP;
    }
    positions
}

fn subtree_width(
    hierarchy: &Hierarchy,
    key: &str,
    memo: &mut BTreeMap<String, f64>,
) -> f64 {
    if let Some(width) = memo.get(key) {
        return *width;
    }
    let children = hierarchy
        .children
        .get(key)
        .map(|kids| kids.as_slice())
        .unwrap_or(&[]);
    let width = if children.is_empty() {
        ORG_NODE_W
    } else {
        let mut total = ORG_SIBLING_GAP * (children.len() as f64 - 1.0);
        for child in children {
            total += subtree_width(hierarchy, child, memo);
        }
        total.max(ORG_NODE_W)
    };
    memo.insert(key.to_string(), width);
    width
}

fn place_subtree(
    hierarchy: &Hierarchy,
    key: &str,
    left: f64,
    depth: usize,
    widths: &BTreeMap<String, f64>,
    positions: &mut BTreeMap<String, (f64, f64)>,
) {
    let width = widths.get(key).copied().unwrap_or(ORG_NODE_W);
    let y = depth as f64 * (ORG_NODE_H + ORG_LEVEL_GAP);
    let children = hierarchy
        .children
        .get(key)
        .map(|kids| kids.as_slice())
        .unwrap_or(&[]);

    if children.is_empty() {
        positions.insert(key.to_string(), (left + (width - ORG_NODE_W) / 2.0, y));
        return;
    }

    let children_width: f64 = children
        .iter()
        .map(|child| widths.get(child).copied().unwrap_or(ORG_NODE_W))
        .sum::<f64>()
        + ORG_SIBLING_GAP * (children.len() as f64 - 1.0);
    let mut cursor = left + (width - children_width) / 2.0;
    for child in children {
        place_subtree(hierarchy, child, cursor, depth + 1, widths, positions);
        cursor += widths.get(child).copied().unwrap_or(ORG_NODE_W) + ORG_SIBLING_GAP;
    }

    let first = children.first().and_then(|child| positions.get(child));
    let last = children.last().and_then(|child| positions.get(child));
    let x = match (first, last) {
        (Some((first_x, _)), Some((last_x, _))) => (first_x + last_x) / 2.0,
        _ => left + (width - ORG_NODE_W) / 2.0,
    };
    positions.insert(key.to_string(), (x, y));
}

fn node_depths(hierarchy: &Hierarchy) -> BTreeMap<String, usize> {
    let mut depths = BTreeMap::new();
    let mut stack: Vec<(String, usize)> = hierarchy
        .roots
        .iter()
        .map(|root| (root.clone(), 0))
        .collect();
    while let Some((key, depth)) = stack.pop() {
        if depths.contains_key(&key) {
            continue;
        }
        depths.insert(key.clone(), depth);
        if let Some(children) = hierarchy.children.get(&key) {
            for child in children {
                stack.push((child.clone(), depth + 1));
            }
        }
    }
    depths
}

fn depth_fill(depth: usize) -> &'static str {
    DEPTH_FILLS[depth % DEPTH_FILLS.len()]
}

fn diagram_title(table: &DataTable, fallback: &str) -> String {
    let name = table.name.trim();
    if name.is_empty() {
        fallback.to_string()
    } else {
        name.to_string()
    }
}

/// Generate a top-down org chart from a table.
///
/// `parent_field` points at another row's id; an empty parent marks a root.
/// Multiple roots are laid out side by side. Node keys and connector endpoints
/// are the ids from `id_field`, so the caller can keep [`DataBinding`] links.
pub fn generate_org_chart(
    table: &DataTable,
    id_field: &str,
    label_field: &str,
    parent_field: &str,
) -> Result<GeneratedDiagram, String> {
    let hierarchy = build_hierarchy(table, id_field, label_field, parent_field)?;
    let positions = layout_forest(&hierarchy);
    let depths = node_depths(&hierarchy);

    let mut nodes = Vec::with_capacity(hierarchy.order.len());
    for key in &hierarchy.order {
        let (x, y) = positions.get(key).copied().unwrap_or((0.0, 0.0));
        let depth = depths.get(key).copied().unwrap_or(0);
        nodes.push(GeneratedNode {
            key: key.clone(),
            label: hierarchy
                .labels
                .get(key)
                .cloned()
                .unwrap_or_else(|| key.clone()),
            kind: "org_person".to_string(),
            x,
            y,
            w: ORG_NODE_W,
            h: ORG_NODE_H,
            fill: depth_fill(depth).to_string(),
        });
    }

    let mut connectors = Vec::with_capacity(hierarchy.order.len().saturating_sub(1));
    for key in &hierarchy.order {
        if let Some(parent) = hierarchy.parent_of.get(key) {
            connectors.push(GeneratedConnector {
                from: parent.clone(),
                to: key.clone(),
                label: String::new(),
            });
        }
    }

    Ok(GeneratedDiagram {
        title: diagram_title(table, "Org chart"),
        nodes,
        connectors,
    })
}

/// Generate a left-to-right process chain from a table.
///
/// `next_field` points at the next row's id; an empty value ends a chain.
/// Disconnected chains are stacked vertically and each starts at `x = 0`.
/// The first and last node of a chain use the `terminator` shape, matching the
/// flowchart template.
pub fn generate_process(
    table: &DataTable,
    id_field: &str,
    label_field: &str,
    next_field: &str,
) -> Result<GeneratedDiagram, String> {
    require_column(table, id_field)?;
    require_column(table, label_field)?;
    require_column(table, next_field)?;
    if table.rows.is_empty() {
        return Err("table has no rows".into());
    }

    let mut order = Vec::with_capacity(table.rows.len());
    let mut labels = BTreeMap::new();
    let mut next_of: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut known = HashSet::new();

    for row in &table.rows {
        let id = cell(row, id_field).trim().to_string();
        if id.is_empty() {
            return Err(format!("row '{}' has an empty '{}'", row.id, id_field));
        }
        if !known.insert(id.clone()) {
            return Err(format!("duplicate id '{id}' in '{id_field}'"));
        }
        let label = cell(row, label_field).trim();
        let label = if label.is_empty() {
            id.clone()
        } else {
            label.to_string()
        };
        labels.insert(id.clone(), label);

        let next = cell(row, next_field).trim().to_string();
        next_of.insert(
            id.clone(),
            if next.is_empty() { None } else { Some(next) },
        );
        order.push(id);
    }

    for id in &order {
        if let Some(next) = next_of.get(id).and_then(|next| next.as_ref()) {
            if next == id {
                return Err(format!("cycle in '{next_field}' involving '{id}'"));
            }
            if !known.contains(next) {
                return Err(format!(
                    "row '{id}' references unknown next step '{next}'"
                ));
            }
        }
    }

    let mut incoming: BTreeMap<String, usize> = BTreeMap::new();
    for id in &order {
        if let Some(next) = next_of.get(id).and_then(|next| next.as_ref()) {
            *incoming.entry(next.clone()).or_insert(0) += 1;
        }
    }

    let mut starts = Vec::new();
    for id in &order {
        match incoming.get(id).copied().unwrap_or(0) {
            0 => starts.push(id.clone()),
            count if count > 1 => {
                return Err(format!(
                    "row '{id}' is the next step for more than one row"
                ));
            }
            _ => {}
        }
    }
    if starts.is_empty() {
        return Err(format!(
            "cycle in '{next_field}' involving '{}'",
            order[0]
        ));
    }

    let mut chains: Vec<Vec<String>> = Vec::new();
    let mut visited = HashSet::new();
    for start in &starts {
        let mut chain = Vec::new();
        let mut current = Some(start.clone());
        while let Some(id) = current {
            if !visited.insert(id.clone()) {
                return Err(format!("cycle in '{next_field}' involving '{id}'"));
            }
            chain.push(id.clone());
            current = next_of.get(&id).and_then(|next| next.clone());
        }
        chains.push(chain);
    }
    if visited.len() != order.len() {
        let stuck = order
            .iter()
            .find(|id| !visited.contains(*id))
            .cloned()
            .unwrap_or_default();
        return Err(format!("cycle in '{next_field}' involving '{stuck}'"));
    }

    let mut nodes = Vec::with_capacity(order.len());
    let mut connectors = Vec::with_capacity(order.len().saturating_sub(starts.len()));
    for (chain_index, chain) in chains.iter().enumerate() {
        let y = chain_index as f64 * (PROCESS_NODE_H + PROCESS_GAP_Y);
        let single = chain.len() == 1;
        let mut previous: Option<&String> = None;
        for (index, id) in chain.iter().enumerate() {
            let x = index as f64 * (PROCESS_NODE_W + PROCESS_GAP_X);
            let first = index == 0;
            let last = index + 1 == chain.len();
            let kind = if !single && (first || last) {
                "terminator"
            } else {
                "process"
            };
            let fill = if single {
                "#ffffff"
            } else if first {
                LAVENDER
            } else if last {
                TEAL
            } else {
                "#ffffff"
            };
            nodes.push(GeneratedNode {
                key: id.clone(),
                label: labels.get(id).cloned().unwrap_or_else(|| id.clone()),
                kind: kind.to_string(),
                x,
                y,
                w: PROCESS_NODE_W,
                h: PROCESS_NODE_H,
                fill: fill.to_string(),
            });
            if let Some(from) = previous {
                connectors.push(GeneratedConnector {
                    from: from.clone(),
                    to: id.clone(),
                    label: String::new(),
                });
            }
            previous = Some(id);
        }
    }

    Ok(GeneratedDiagram {
        title: diagram_title(table, "Process"),
        nodes,
        connectors,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_handles_quotes_crlf_and_blank_lines() {
        let csv = "\u{feff}name,role,notes\r\n\"Ada, Lovelace\",\"Engineer\",\"Said \"\"hello\"\"\nsecond line\"\r\n\r\nGrace,Admiral,\r\n";
        let table = parse_csv(csv).unwrap();

        assert_eq!(table.columns.len(), 3);
        assert_eq!(table.columns[0].key, "name");
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.rows[0].id, "r1");
        assert_eq!(table.rows[0].values["name"], "Ada, Lovelace");
        assert_eq!(table.rows[0].values["role"], "Engineer");
        assert_eq!(
            table.rows[0].values["notes"],
            "Said \"hello\"\nsecond line"
        );
        assert_eq!(table.rows[1].values["notes"], "");
    }

    #[test]
    fn csv_pads_ragged_rows_and_dedupes_headers() {
        let table = parse_csv("Name,Name,\nAda, Lovelace ,\nGrace\n").unwrap();

        assert_eq!(
            table.column_keys(),
            vec!["Name", "Name_2", "column_3"]
        );
        assert_eq!(table.columns[0].label, "Name");
        assert_eq!(table.columns[1].label, "Name");
        assert_eq!(table.columns[2].label, "column_3");
        assert_eq!(table.rows[0].values["Name_2"], "Lovelace");
        assert_eq!(table.rows[1].values["Name_2"], "");
        assert_eq!(table.rows[1].values["column_3"], "");
    }

    #[test]
    fn csv_rejects_unterminated_quotes_and_empty_input() {
        assert!(parse_csv("").is_err());
        assert!(parse_csv("\r\n \n\t\n").is_err());

        let error = parse_csv("a,b\n\"oops,2\n").unwrap_err();
        assert!(error.contains("unterminated"), "{error}");
    }

    #[test]
    fn csv_infers_column_kinds() {
        let table = parse_csv(
            "qty,ok,when,note\n1,true,2024-01-02,hello\n2,false,2024-02-03,world\n",
        )
        .unwrap();

        assert_eq!(table.columns[0].kind, DataColumnKind::Number);
        assert_eq!(table.columns[1].kind, DataColumnKind::Boolean);
        assert_eq!(table.columns[2].kind, DataColumnKind::Date);
        assert_eq!(table.columns[3].kind, DataColumnKind::Text);
    }

    #[test]
    fn json_import_stringifies_scalars_and_keeps_column_order() {
        let json = r#"[
            {"age": 36, "name": "Ada", "active": true, "note": null},
            {"age": 85, "name": "Grace", "active": false, "rank": 1.5, "meta": {"team": "eng"}}
        ]"#;
        let table = parse_json(json).unwrap();

        assert_eq!(table.rows.len(), 2);
        assert_eq!(
            table.column_keys(),
            vec!["active", "age", "name", "note", "meta", "rank"]
        );
        assert_eq!(table.rows[0].values["age"], "36");
        assert_eq!(table.rows[0].values["active"], "true");
        assert_eq!(table.rows[0].values["note"], "");
        assert_eq!(table.rows[1].values["rank"], "1.5");
        assert_eq!(table.rows[1].values["meta"], r#"{"team":"eng"}"#);
        assert_eq!(
            table.column("age").unwrap().kind,
            DataColumnKind::Number
        );

        // The same document always produces the same column order.
        let again = parse_json(json).unwrap();
        assert_eq!(table.column_keys(), again.column_keys());
    }

    #[test]
    fn json_import_rejects_non_arrays_and_non_objects() {
        assert!(parse_json("{}").is_err());
        assert!(parse_json("[]").is_err());
        assert!(parse_json("[1, 2]").is_err());
        assert!(parse_json("not json").is_err());
    }

    #[test]
    fn conditional_text_operators() {
        let eq = ConditionalRule::new("status", ConditionalOperator::Eq, "Done");
        assert!(eq.matches("Done"));
        assert!(eq.matches("  done  "));
        assert!(!eq.matches("Doing"));

        assert!(ConditionalRule::new("status", ConditionalOperator::Ne, "Done")
            .matches("Doing"));
        assert!(ConditionalRule::new("name", ConditionalOperator::Contains, "art")
            .matches("Cartography"));
        assert!(ConditionalRule::new("name", ConditionalOperator::StartsWith, "ada")
            .matches("Ada Lovelace"));
        assert!(ConditionalRule::new("name", ConditionalOperator::EndsWith, "lace")
            .matches("Ada Lovelace"));
    }

    #[test]
    fn conditional_numeric_and_date_operators() {
        let gt = ConditionalRule::new("score", ConditionalOperator::Gt, "10");
        assert!(gt.matches("11"));
        assert!(!gt.matches("10"));
        assert!(!gt.matches("9"));

        assert!(ConditionalRule::new("score", ConditionalOperator::Gte, "10")
            .matches("10.0"));
        assert!(ConditionalRule::new("score", ConditionalOperator::Lt, "10")
            .matches("9"));
        assert!(ConditionalRule::new("score", ConditionalOperator::Lte, "10")
            .matches("10"));

        // Dates fall back to lexicographic order because both sides are strings.
        assert!(ConditionalRule::new("due", ConditionalOperator::Lt, "2024-06-01")
            .matches("2024-05-01"));
        assert!(!ConditionalRule::new("due", ConditionalOperator::Gt, "2024-06-01")
            .matches("2024-05-01"));
    }

    #[test]
    fn conditional_empty_operators() {
        let empty = ConditionalRule::new("note", ConditionalOperator::Empty, "");
        assert!(empty.matches(""));
        assert!(empty.matches("   "));
        assert!(!empty.matches("text"));

        let not_empty =
            ConditionalRule::new("note", ConditionalOperator::NotEmpty, "");
        assert!(not_empty.matches("text"));
        assert!(!not_empty.matches("  "));
    }

    #[test]
    fn conditional_rules_serialize_and_match_rows() {
        let rule = ConditionalRule::new("status", ConditionalOperator::Eq, "Blocked")
            .with_id("cr9")
            .with_target(FormatTarget::Text)
            .with_color("#ff8f8f");

        let encoded = serde_json::to_string(&rule).unwrap();
        let decoded: ConditionalRule = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, rule);
        assert_eq!(decoded.target, FormatTarget::Text);

        let mut values = BTreeMap::new();
        values.insert("status".to_string(), "Blocked".to_string());
        let row = DataRow {
            id: "r1".into(),
            values,
        };
        assert!(decoded.matches_row(&row));

        let missing = DataRow::new("r2");
        assert!(!decoded.matches_row(&missing));
    }

    #[test]
    fn conditional_operator_keys_round_trip() {
        for operator in ConditionalOperator::all() {
            assert_eq!(
                ConditionalOperator::from_key(operator.key()),
                Some(*operator)
            );
        }
        assert_eq!(
            ConditionalOperator::from_key("starts-with"),
            Some(ConditionalOperator::StartsWith)
        );
        assert_eq!(
            ConditionalOperator::from_key(">="),
            Some(ConditionalOperator::Gte)
        );
    }

    fn org_table() -> DataTable {
        parse_csv(
            "id,name,manager\nceo,Maya Chen,\ncto,Sofia Lind,ceo\neng,Ravi Patel,cto\npm,Noah Williams,cto\n",
        )
        .unwrap()
    }

    #[test]
    fn org_chart_builds_a_top_down_tree() {
        let table = org_table();
        let diagram = generate_org_chart(&table, "id", "name", "manager").unwrap();

        assert_eq!(diagram.nodes.len(), 4);
        assert_eq!(diagram.connectors.len(), 3);
        assert_eq!(diagram.title, "CSV import");

        let node = |key: &str| diagram.node(key).unwrap();
        assert!(node("cto").y > node("ceo").y);
        assert!(node("eng").y > node("cto").y);
        assert!(node("eng").x < node("pm").x);
        assert_eq!(node("ceo").x, node("cto").x);
        assert_eq!(
            node("cto").x,
            (node("eng").x + node("pm").x) / 2.0
        );
        assert_eq!(node("eng").label, "Ravi Patel");
        assert!(diagram
            .connectors
            .iter()
            .any(|c| c.from == "ceo" && c.to == "cto"));
    }

    #[test]
    fn org_chart_lays_out_multiple_roots_side_by_side() {
        let table =
            parse_csv("id,name,manager\na,A,\nb,B,\nc,C,a\n").unwrap();
        let diagram = generate_org_chart(&table, "id", "name", "manager").unwrap();

        let a = diagram.node("a").unwrap();
        let b = diagram.node("b").unwrap();
        assert!(b.x >= a.x + ORG_NODE_W);
        assert_eq!(diagram.connectors.len(), 1);
    }

    #[test]
    fn org_chart_rejects_bad_hierarchies() {
        let unknown = parse_csv("id,name,manager\na,A,ghost\n").unwrap();
        let error =
            generate_org_chart(&unknown, "id", "name", "manager").unwrap_err();
        assert!(error.contains("unknown parent"), "{error}");

        let cycle =
            parse_csv("id,name,manager\na,A,b\nb,B,a\n").unwrap();
        let error =
            generate_org_chart(&cycle, "id", "name", "manager").unwrap_err();
        assert!(error.contains("cycle"), "{error}");

        assert!(generate_org_chart(&unknown, "id", "name", "missing").is_err());

        let duplicate =
            parse_csv("id,name,manager\na,A,\na,B,\n").unwrap();
        assert!(generate_org_chart(&duplicate, "id", "name", "manager").is_err());
    }

    #[test]
    fn auto_layout_tree_returns_positions() {
        let positions = auto_layout_tree(&org_table(), "id", "manager").unwrap();
        assert_eq!(positions.len(), 4);
        assert!(positions.contains_key("ceo"));
    }

    #[test]
    fn process_generator_builds_a_left_to_right_chain() {
        let table = parse_csv(
            "id,step,next\nstart,Receive order,check\ncheck,Check stock,ship\nship,Ship order,\n",
        )
        .unwrap();
        let diagram = generate_process(&table, "id", "step", "next").unwrap();

        assert_eq!(diagram.nodes.len(), 3);
        assert_eq!(diagram.connectors.len(), 2);
        let node = |key: &str| diagram.node(key).unwrap();
        assert!(node("start").x < node("check").x);
        assert!(node("check").x < node("ship").x);
        assert_eq!(node("start").y, node("ship").y);
        assert_eq!(node("start").kind, "terminator");
        assert_eq!(node("check").kind, "process");
        assert_eq!(node("ship").kind, "terminator");
        assert_eq!(diagram.connectors[0].from, "start");
        assert_eq!(diagram.connectors[0].to, "check");
    }

    #[test]
    fn process_generator_stacks_disconnected_chains() {
        let table =
            parse_csv("id,step,next\na,A,b\nb,B,\nc,C,\n").unwrap();
        let diagram = generate_process(&table, "id", "step", "next").unwrap();

        let a = diagram.node("a").unwrap();
        let c = diagram.node("c").unwrap();
        assert_eq!(a.y, 0.0);
        assert!(c.y > a.y);
        assert_eq!(diagram.connectors.len(), 1);
    }

    #[test]
    fn process_generator_rejects_cycles_fan_in_and_unknown_steps() {
        let cycle =
            parse_csv("id,step,next\na,A,b\nb,B,a\n").unwrap();
        let error =
            generate_process(&cycle, "id", "step", "next").unwrap_err();
        assert!(error.contains("cycle"), "{error}");

        let fan_in =
            parse_csv("id,step,next\na,A,c\nb,B,c\nc,C,\n").unwrap();
        let error =
            generate_process(&fan_in, "id", "step", "next").unwrap_err();
        assert!(error.contains("more than one"), "{error}");

        let unknown =
            parse_csv("id,step,next\na,A,ghost\n").unwrap();
        let error =
            generate_process(&unknown, "id", "step", "next").unwrap_err();
        assert!(error.contains("unknown next step"), "{error}");
    }

    #[test]
    fn table_accessors_and_binding_serialization() {
        let table = org_table();
        assert_eq!(table.column("name").unwrap().label, "name");
        assert_eq!(table.rows[0].id, "r1");
        assert_eq!(table.value("r1", "name"), Some("Maya Chen"));
        assert_eq!(table.value("missing", "name"), None);
        assert_eq!(
            table.row_by_value("id", " cto ").map(|row| row.id.as_str()),
            Some("r2")
        );
        assert!(!table.is_empty());

        let binding = DataBinding::new(table.id.clone(), "r1");
        let encoded = serde_json::to_string(&binding).unwrap();
        let decoded: DataBinding = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, binding);
    }
}

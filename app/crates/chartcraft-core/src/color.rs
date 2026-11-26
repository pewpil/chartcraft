//! Colour helpers shared by the renderer and exporters.
//!
//! Boards store colours as CSS-style hex strings (`#rrggbb` or `#rrggbbaa`) so
//! the JSON format stays readable and easy for scripts to edit.

/// Parse a CSS-ish colour into straight (non-premultiplied) RGBA bytes.
pub fn parse(hex: &str) -> [u8; 4] {
    let s = hex.trim();
    if s.eq_ignore_ascii_case("transparent") {
        return [0, 0, 0, 0];
    }
    let named = match s.to_ascii_lowercase().as_str() {
        "white" => Some([255, 255, 255, 255]),
        "black" => Some([0, 0, 0, 255]),
        "red" => Some([255, 61, 61, 255]),
        "green" => Some([16, 158, 28, 255]),
        "blue" => Some([40, 136, 250, 255]),
        "orange" => Some([235, 90, 0, 255]),
        "yellow" => Some([255, 202, 115, 255]),
        "gray" | "grey" => Some([131, 138, 147, 255]),
        _ => None,
    };
    if let Some(c) = named {
        return c;
    }
    let s = s.strip_prefix('#').unwrap_or(s);
    let (r, g, b, a) = match s.len() {
        3 => {
            let r = u8::from_str_radix(&s[0..1].repeat(2), 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[1..2].repeat(2), 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[2..3].repeat(2), 16).unwrap_or(0);
            (r, g, b, 255)
        }
        4 => {
            let r = u8::from_str_radix(&s[0..1].repeat(2), 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[1..2].repeat(2), 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[2..3].repeat(2), 16).unwrap_or(0);
            let a = u8::from_str_radix(&s[3..4].repeat(2), 16).unwrap_or(255);
            (r, g, b, a)
        }
        6 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            (r, g, b, 255)
        }
        8 => {
            let r = u8::from_str_radix(&s[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&s[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&s[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&s[6..8], 16).unwrap_or(255);
            (r, g, b, a)
        }
        _ => (0, 0, 0, 255),
    };
    [r, g, b, a]
}

pub fn to_hex(c: [u8; 4]) -> String {
    if c[3] == 255 {
        format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])
    }
}

pub fn mix(a: [u8; 4], b: [u8; 4], t: f64) -> [u8; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f64 + (b[0] as f64 - a[0] as f64) * t).round() as u8,
        (a[1] as f64 + (b[1] as f64 - a[1] as f64) * t).round() as u8,
        (a[2] as f64 + (b[2] as f64 - a[2] as f64) * t).round() as u8,
        (a[3] as f64 + (b[3] as f64 - a[3] as f64) * t).round() as u8,
    ]
}

pub fn mix_hex(a: &str, b: &str, t: f64) -> String {
    to_hex(mix(parse(a), parse(b), t))
}

pub fn with_alpha(color: &str, alpha: f64) -> String {
    let mut c = parse(color);
    c[3] = (c[3] as f64 * alpha.clamp(0.0, 1.0)).round() as u8;
    to_hex(c)
}

pub fn darken(hex: &str, amount: f64) -> String {
    let c = parse(hex);
    let f = 1.0 - amount.clamp(0.0, 1.0);
    to_hex([
        (c[0] as f64 * f).round() as u8,
        (c[1] as f64 * f).round() as u8,
        (c[2] as f64 * f).round() as u8,
        c[3],
    ])
}

pub fn lighten(hex: &str, amount: f64) -> String {
    mix_hex(hex, "#ffffff", amount)
}

pub fn luminance(hex: &str) -> f64 {
    let c = parse(hex);
    0.2126 * (c[0] as f64 / 255.0) + 0.7152 * (c[1] as f64 / 255.0) + 0.0722 * (c[2] as f64 / 255.0)
}

pub fn readable_text(hex: &str) -> &'static str {
    if luminance(hex) > 0.62 {
        "#282c33"
    } else {
        "#ffffff"
    }
}

pub const PALETTE: &[&str] = &[
    "#ffffff", "#f2f3f5", "#dfe3e8", "#a9afb8", "#5d646f", "#282c33",
    "#dedeff", "#a7a6ff", "#7c78ff", "#4f4fe0", "#3c41c2", "#2f3296",
    "#cfe4ff", "#6db1ff", "#2888fa", "#1071e5", "#005ed0", "#003d87",
    "#b8f5ed", "#77e5d7", "#00c2a8", "#009985", "#00736a", "#004f49",
    "#b1f57f", "#8af042", "#54c45e", "#109e1c", "#00730a", "#024d02",
    "#fff3d9", "#ffca73", "#fc9432", "#eb5a00", "#ab4200", "#702b00",
    "#ffd6e8", "#f76da7", "#ed4a8e", "#c90c0c", "#a80707", "#610002",
];

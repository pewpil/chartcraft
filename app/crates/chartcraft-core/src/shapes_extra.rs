//! Additional shape-library entries for the ChartCraft core crate.
//!
//! The original [`crate::model::SHAPES`] table covers the everyday flowchart,
//! UML, ER, network and wireframe symbols. This module adds the symbols used by
//! the BPMN, data-flow, enterprise, cloud, journey, swimlane, planning,
//! strategy, UI, UML, sequence/C4 and rack templates.
//!
//! Every kind here is new: none of the strings duplicate an existing entry in
//! [`crate::model::SHAPES`]. Renderers that do not know a kind yet fall back to
//! a plain rectangle, so the library stays forward-compatible.

use crate::model::{shape_def, ShapeDef};

/// Extra shape categories, in the same `(id, label)` form as
/// [`crate::model::SHAPE_CATEGORIES`]. The existing `wireframe` category is
/// reused for the UI component shapes.
pub const EXTRA_SHAPE_CATEGORIES: &[(&str, &str)] = &[
    ("bpmn", "BPMN 2.0"),
    ("dataflow", "Data flow diagrams"),
    ("enterprise", "Enterprise architecture"),
    ("cloud", "Cloud architecture"),
    ("journey", "User journeys"),
    ("swimlane", "Swimlanes"),
    ("planning", "Planning & Gantt"),
    ("strategy", "Strategy"),
    ("sequence", "Sequence diagrams"),
    ("c4", "C4 model"),
    ("rack", "Rack diagrams"),
];

/// Symbols that are missing from [`crate::model::SHAPES`].
pub const EXTRA_SHAPES: &[ShapeDef] = &[
    // ------------------------------------------------------------------
    // BPMN 2.0. Pools and lanes reuse the existing `pool` and `swimlane`
    // shapes; these are the event, task and gateway vocabulary.
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "bpmn_start_event",
        label: "Start event",
        category: "bpmn",
        w: 70.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "bpmn_intermediate_event",
        label: "Intermediate event",
        category: "bpmn",
        w: 70.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "bpmn_end_event",
        label: "End event",
        category: "bpmn",
        w: 70.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "bpmn_task",
        label: "Task",
        category: "bpmn",
        w: 170.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_user_task",
        label: "User task",
        category: "bpmn",
        w: 170.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_service_task",
        label: "Service task",
        category: "bpmn",
        w: 170.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_script_task",
        label: "Script task",
        category: "bpmn",
        w: 170.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_exclusive_gateway",
        label: "Exclusive gateway",
        category: "bpmn",
        w: 90.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_parallel_gateway",
        label: "Parallel gateway",
        category: "bpmn",
        w: 90.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_inclusive_gateway",
        label: "Inclusive gateway",
        category: "bpmn",
        w: 90.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "bpmn_sequence_flow",
        label: "Sequence flow",
        category: "bpmn",
        w: 170.0,
        h: 50.0,
    },
    ShapeDef {
        kind: "bpmn_message_flow",
        label: "Message flow",
        category: "bpmn",
        w: 170.0,
        h: 50.0,
    },
    // ------------------------------------------------------------------
    // Data flow diagrams
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "dfd_external_entity",
        label: "External entity",
        category: "dataflow",
        w: 170.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "dfd_process",
        label: "Process circle",
        category: "dataflow",
        w: 120.0,
        h: 120.0,
    },
    ShapeDef {
        kind: "dfd_data_store",
        label: "Data store",
        category: "dataflow",
        w: 190.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "dfd_data_flow",
        label: "Data flow",
        category: "dataflow",
        w: 160.0,
        h: 60.0,
    },
    // ------------------------------------------------------------------
    // Enterprise architecture
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "ea_capability",
        label: "Capability",
        category: "enterprise",
        w: 180.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "ea_value_stream",
        label: "Value stream",
        category: "enterprise",
        w: 220.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "ea_application",
        label: "Application",
        category: "enterprise",
        w: 180.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "ea_business_service",
        label: "Business service",
        category: "enterprise",
        w: 180.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "ea_data_entity",
        label: "Data entity",
        category: "enterprise",
        w: 170.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "ea_technology",
        label: "Technology node",
        category: "enterprise",
        w: 180.0,
        h: 80.0,
    },
    // ------------------------------------------------------------------
    // Cloud architecture (provider-neutral)
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "cloud_compute",
        label: "Compute",
        category: "cloud",
        w: 160.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "cloud_storage",
        label: "Object storage",
        category: "cloud",
        w: 160.0,
        h: 100.0,
    },
    ShapeDef {
        kind: "cloud_database",
        label: "Managed database",
        category: "cloud",
        w: 150.0,
        h: 100.0,
    },
    ShapeDef {
        kind: "cloud_network",
        label: "Network boundary",
        category: "cloud",
        w: 360.0,
        h: 260.0,
    },
    ShapeDef {
        kind: "cloud_region",
        label: "Region / VPC",
        category: "cloud",
        w: 720.0,
        h: 480.0,
    },
    ShapeDef {
        kind: "cloud_security",
        label: "Security",
        category: "cloud",
        w: 150.0,
        h: 100.0,
    },
    ShapeDef {
        kind: "cloud_container",
        label: "Container",
        category: "cloud",
        w: 150.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "cloud_serverless",
        label: "Serverless",
        category: "cloud",
        w: 160.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "cloud_load_balancer",
        label: "Load balancer",
        category: "cloud",
        w: 170.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "cloud_queue",
        label: "Message queue",
        category: "cloud",
        w: 170.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "cloud_cdn",
        label: "CDN",
        category: "cloud",
        w: 150.0,
        h: 100.0,
    },
    // ------------------------------------------------------------------
    // User journeys
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "journey_persona",
        label: "Persona",
        category: "journey",
        w: 220.0,
        h: 260.0,
    },
    ShapeDef {
        kind: "journey_stage",
        label: "Journey stage",
        category: "journey",
        w: 220.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "journey_touchpoint",
        label: "Touchpoint",
        category: "journey",
        w: 200.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "journey_emotion",
        label: "Emotion",
        category: "journey",
        w: 140.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "journey_pain_point",
        label: "Pain point",
        category: "journey",
        w: 200.0,
        h: 90.0,
    },
    ShapeDef {
        kind: "journey_opportunity",
        label: "Opportunity",
        category: "journey",
        w: 200.0,
        h: 90.0,
    },
    // ------------------------------------------------------------------
    // Swimlanes
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "swimlane_lane",
        label: "Lane",
        category: "swimlane",
        w: 520.0,
        h: 160.0,
    },
    ShapeDef {
        kind: "swimlane_pool",
        label: "Pool",
        category: "swimlane",
        w: 580.0,
        h: 360.0,
    },
    ShapeDef {
        kind: "swimlane_phase",
        label: "Phase",
        category: "swimlane",
        w: 220.0,
        h: 60.0,
    },
    // ------------------------------------------------------------------
    // Gantt and planning
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "gantt_task",
        label: "Task bar",
        category: "planning",
        w: 260.0,
        h: 40.0,
    },
    ShapeDef {
        kind: "gantt_milestone",
        label: "Milestone",
        category: "planning",
        w: 80.0,
        h: 60.0,
    },
    ShapeDef {
        kind: "gantt_dependency",
        label: "Dependency",
        category: "planning",
        w: 140.0,
        h: 50.0,
    },
    // ------------------------------------------------------------------
    // Strategy
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "strategy_bmc_block",
        label: "Canvas block",
        category: "strategy",
        w: 260.0,
        h: 200.0,
    },
    ShapeDef {
        kind: "strategy_decision",
        label: "Decision",
        category: "strategy",
        w: 170.0,
        h: 110.0,
    },
    ShapeDef {
        kind: "strategy_okr",
        label: "OKR",
        category: "strategy",
        w: 240.0,
        h: 120.0,
    },
    ShapeDef {
        kind: "strategy_risk",
        label: "Risk",
        category: "strategy",
        w: 220.0,
        h: 110.0,
    },
    // ------------------------------------------------------------------
    // Wireframe / UI components. The base wire_button, wire_input,
    // wire_card and wire_nav shapes already exist; these are the missing
    // UI-kit pieces plus reusable variants.
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "ui_button",
        label: "Button",
        category: "wireframe",
        w: 140.0,
        h: 44.0,
    },
    ShapeDef {
        kind: "ui_input",
        label: "Input",
        category: "wireframe",
        w: 240.0,
        h: 44.0,
    },
    ShapeDef {
        kind: "ui_card",
        label: "Card",
        category: "wireframe",
        w: 240.0,
        h: 160.0,
    },
    ShapeDef {
        kind: "ui_nav_bar",
        label: "Nav bar",
        category: "wireframe",
        w: 360.0,
        h: 56.0,
    },
    ShapeDef {
        kind: "ui_modal",
        label: "Modal",
        category: "wireframe",
        w: 360.0,
        h: 220.0,
    },
    ShapeDef {
        kind: "ui_table",
        label: "Table",
        category: "wireframe",
        w: 360.0,
        h: 200.0,
    },
    ShapeDef {
        kind: "ui_chart",
        label: "Chart",
        category: "wireframe",
        w: 320.0,
        h: 200.0,
    },
    ShapeDef {
        kind: "ui_search",
        label: "Search field",
        category: "wireframe",
        w: 240.0,
        h: 44.0,
    },
    ShapeDef {
        kind: "ui_tabs",
        label: "Tabs",
        category: "wireframe",
        w: 360.0,
        h: 44.0,
    },
    ShapeDef {
        kind: "ui_breadcrumb",
        label: "Breadcrumb",
        category: "wireframe",
        w: 320.0,
        h: 30.0,
    },
    ShapeDef {
        kind: "ui_avatar",
        label: "Avatar",
        category: "wireframe",
        w: 56.0,
        h: 56.0,
    },
    ShapeDef {
        kind: "ui_toggle",
        label: "Toggle",
        category: "wireframe",
        w: 72.0,
        h: 32.0,
    },
    ShapeDef {
        kind: "ui_progress",
        label: "Progress bar",
        category: "wireframe",
        w: 240.0,
        h: 16.0,
    },
    ShapeDef {
        kind: "ui_toast",
        label: "Toast",
        category: "wireframe",
        w: 300.0,
        h: 60.0,
    },
    ShapeDef {
        kind: "ui_footer",
        label: "Footer",
        category: "wireframe",
        w: 360.0,
        h: 80.0,
    },
    // ------------------------------------------------------------------
    // Floor-plan extras
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "floor_elevator",
        label: "Elevator",
        category: "floorplan",
        w: 80.0,
        h: 100.0,
    },
    ShapeDef {
        kind: "floor_couch",
        label: "Couch",
        category: "floorplan",
        w: 160.0,
        h: 70.0,
    },
    // ------------------------------------------------------------------
    // UML extras. Classes, interfaces, actors, use cases, notes, packages,
    // components and states already exist in the core table.
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "uml_activation",
        label: "Activation",
        category: "uml",
        w: 12.0,
        h: 160.0,
    },
    ShapeDef {
        kind: "uml_initial_node",
        label: "Initial node",
        category: "uml",
        w: 48.0,
        h: 48.0,
    },
    ShapeDef {
        kind: "uml_final_node",
        label: "Final node",
        category: "uml",
        w: 56.0,
        h: 56.0,
    },
    ShapeDef {
        kind: "uml_action",
        label: "Action",
        category: "uml",
        w: 170.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "uml_fork",
        label: "Fork bar",
        category: "uml",
        w: 200.0,
        h: 10.0,
    },
    ShapeDef {
        kind: "uml_join",
        label: "Join bar",
        category: "uml",
        w: 200.0,
        h: 10.0,
    },
    ShapeDef {
        kind: "uml_deployment_node",
        label: "Deployment node",
        category: "uml",
        w: 200.0,
        h: 130.0,
    },
    ShapeDef {
        kind: "uml_artifact",
        label: "Artifact",
        category: "uml",
        w: 170.0,
        h: 100.0,
    },
    ShapeDef {
        kind: "uml_object",
        label: "Object",
        category: "uml",
        w: 200.0,
        h: 110.0,
    },
    // ------------------------------------------------------------------
    // Network topology and rack extras
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "net_load_balancer",
        label: "Load balancer",
        category: "network",
        w: 150.0,
        h: 80.0,
    },
    ShapeDef {
        kind: "net_rack",
        label: "Rack",
        category: "rack",
        w: 220.0,
        h: 420.0,
    },
    ShapeDef {
        kind: "net_patch_panel",
        label: "Patch panel",
        category: "rack",
        w: 160.0,
        h: 40.0,
    },
    ShapeDef {
        kind: "net_pdu",
        label: "PDU",
        category: "rack",
        w: 100.0,
        h: 80.0,
    },
    // ------------------------------------------------------------------
    // Sequence diagrams and C4
    // ------------------------------------------------------------------
    ShapeDef {
        kind: "seq_actor",
        label: "Actor",
        category: "sequence",
        w: 140.0,
        h: 70.0,
    },
    ShapeDef {
        kind: "seq_lifeline",
        label: "Lifeline",
        category: "sequence",
        w: 8.0,
        h: 420.0,
    },
    ShapeDef {
        kind: "seq_message",
        label: "Message",
        category: "sequence",
        w: 180.0,
        h: 34.0,
    },
    ShapeDef {
        kind: "c4_person",
        label: "Person",
        category: "c4",
        w: 180.0,
        h: 110.0,
    },
    ShapeDef {
        kind: "c4_system",
        label: "Software system",
        category: "c4",
        w: 240.0,
        h: 140.0,
    },
    ShapeDef {
        kind: "c4_container",
        label: "Container",
        category: "c4",
        w: 200.0,
        h: 110.0,
    },
    ShapeDef {
        kind: "c4_component",
        label: "Component",
        category: "c4",
        w: 200.0,
        h: 90.0,
    },
];

/// Look up a kind in the extra shape table.

/// Every shape, starter and extra, in gallery order.
pub fn all_shapes() -> Vec<&'static ShapeDef> {
    crate::model::SHAPES.iter().chain(EXTRA_SHAPES.iter()).chain(crate::shapes_more::MORE_SHAPES.iter()).collect()
}

/// Every shape category, starter and extra, with the starter order first.
pub fn all_shape_categories() -> Vec<(&'static str, &'static str)> {
    let mut out: Vec<(&'static str, &'static str)> = crate::model::SHAPE_CATEGORIES.to_vec();
    for (id, label) in EXTRA_SHAPE_CATEGORIES
        .iter()
        .chain(crate::shapes_more::MORE_SHAPE_CATEGORIES.iter())
    {
        if !out.iter().any(|(existing, _)| existing == id) {
            out.push((id, label));
        }
    }
    out
}

pub fn extra_shape_def(kind: &str) -> Option<&'static ShapeDef> {
    EXTRA_SHAPES.iter().find(|s| s.kind == kind)
}

/// All extra shapes in a category.
pub fn extra_shapes_in(category: &str) -> Vec<&'static ShapeDef> {
    EXTRA_SHAPES
        .iter()
        .filter(|s| s.category == category)
        .collect()
}

/// Look up a kind in the core table first, then the extra table.
pub fn shape_def_including_extra(kind: &str) -> Option<&'static ShapeDef> {
    shape_def(kind)
        .or_else(|| extra_shape_def(kind))
        .or_else(|| crate::shapes_more::more_shape_def(kind))
}

/// Core and extra shapes in one category.
pub fn shapes_in_including_extra(category: &str) -> Vec<&'static ShapeDef> {
    let mut out = crate::model::shapes_in(category);
    out.extend(extra_shapes_in(category));
    out.extend(crate::shapes_more::more_shapes_in(category));
    out
}

// ---------------------------------------------------------------------------
// Resize constraints
// ---------------------------------------------------------------------------

/// How a shape may be resized.
///
/// The reference product's custom-shape format exposes the same three
/// constraints through its `locked` list (`aspectRatio`, `horizontalResize`,
/// `verticalResize`). Use them for symbols whose parts are arranged relative to
/// one another, so an unusual width or height cannot turn the drawing inside out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeRule {
    /// The outer outline is parametric and fills whatever rectangle it gets.
    Free,
    /// The whole glyph keeps its designed width:height ratio.
    Aspect,
    /// The height is fixed; the width may change.
    Horizontal,
    /// The width is fixed; the height may change.
    Vertical,
}

/// The designed size of a shape, before placement.
pub fn natural_size(kind: &str) -> Option<(f64, f64)> {
    shape_def_including_extra(kind).map(|d| (d.w.max(1.0), d.h.max(1.0)))
}

/// The designed width:height ratio of a shape.
pub fn natural_aspect(kind: &str) -> Option<f64> {
    natural_size(kind).map(|(w, h)| w / h)
}

/// Which dimensions a shape's drawing can safely absorb.
pub fn resize_rule(kind: &str) -> ResizeRule {
    match kind {
        // Pictorial symbols: the head, body, ports or leaves are laid out
        // relative to each other and must keep their proportions.
        "uml_actor" | "net_user" | "seq_actor" | "c4_person" | "net_server"
        | "net_router" | "net_firewall" | "net_laptop" | "net_switch" | "net_printer"
        | "net_wireless_ap" | "net_vpn" | "net_load_balancer" | "net_pdu"
        | "net_storage" | "floor_plant" | "gantt_milestone" | "check" | "circle"
        | "connector_circle" | "off_page_connector" | "sticky_dot" | "ui_avatar"
        | "ui_toggle" | "wire_toggle" | "wire_phone" | "wire_tablet" | "uml_initial"
        | "uml_final" | "uml_initial_node" | "uml_final_node" | "venn_circle" => {
            ResizeRule::Aspect
        }

        // Bars, strips and connector-like symbols: keep their height while the
        // length/width changes.
        "line" | "arrow" | "double_arrow" | "dashed_line" | "bpmn_sequence_flow"
        | "bpmn_message_flow" | "uml_message" | "uml_fork" | "uml_join"
        | "seq_message" | "gantt_task" | "gantt_dependency" | "net_patch_panel"
        | "wire_button" | "wire_input" | "wire_checkbox" | "wire_radio"
        | "wire_dropdown" | "wire_nav" | "ui_button" | "ui_input" | "ui_search"
        | "ui_tabs" | "ui_breadcrumb" | "ui_progress" | "ui_nav_bar" | "ui_footer"
        | "wire_tabs" | "wire_breadcrumb" | "wire_progress" | "wire_footer"
        | "floor_door" | "floor_window" => ResizeRule::Horizontal,

        // Vertical strips: the width stays put while the height changes.
        "seq_lifeline" | "uml_activation" | "net_rack" => ResizeRule::Vertical,

        // BPMN event and gateway vocabulary is deliberately circular/square.
        _ if kind.starts_with("bpmn_")
            && (kind.ends_with("_event") || kind.ends_with("_gateway")) =>
        {
            ResizeRule::Aspect
        }
        _ => ResizeRule::Free,
    }
}

const MIN_SHAPE_SIDE: f64 = 4.0;

fn with_minimum(w: f64, h: f64) -> (f64, f64) {
    let w = w.max(1.0);
    let h = h.max(1.0);
    let scale = (MIN_SHAPE_SIDE / w).max(MIN_SHAPE_SIDE / h).max(1.0);
    (w * scale, h * scale)
}

/// Fit a requested width and height inside the shape's fixed proportions.
fn fit_aspect_inside(w: f64, h: f64, aspect: f64) -> (f64, f64) {
    let w = w.max(1.0);
    let h = h.max(1.0);
    if w / h > aspect {
        (h * aspect, h)
    } else {
        (w, w / aspect)
    }
}

/// Resolve the size of a newly added shape.
///
/// When both dimensions are explicit, an aspect-locked symbol is contained by
/// the requested box (the smaller dimension wins). When only one dimension is
/// given, that dimension is preserved and the other is derived, which matches
/// how the width/height fields behave.
pub fn fit_added_size(
    kind: &str,
    requested_w: Option<f64>,
    requested_h: Option<f64>,
) -> (f64, f64) {
    let (natural_w, natural_h) = natural_size(kind).unwrap_or((160.0, 90.0));
    let aspect = natural_w / natural_h;
    let (w, h) = match resize_rule(kind) {
        ResizeRule::Free => (
            requested_w.unwrap_or(natural_w),
            requested_h.unwrap_or(natural_h),
        ),
        ResizeRule::Aspect => match (requested_w, requested_h) {
            (Some(w), Some(h)) => fit_aspect_inside(w, h, aspect),
            (Some(w), None) => (w, w / aspect),
            (None, Some(h)) => (h * aspect, h),
            (None, None) => (natural_w, natural_h),
        },
        ResizeRule::Horizontal => (requested_w.unwrap_or(natural_w), natural_h),
        ResizeRule::Vertical => (natural_w, requested_h.unwrap_or(natural_h)),
    };
    with_minimum(w, h)
}

/// Resolve a resize against a shape's current size.
///
/// Only the dimensions present in `requested_w`/`requested_h` are considered.
/// An aspect-locked shape derives the other dimension from the one being
/// edited; a fixed-height or fixed-width symbol ignores the locked axis.
pub fn constrain_resize(
    kind: &str,
    current_w: f64,
    current_h: f64,
    requested_w: Option<f64>,
    requested_h: Option<f64>,
) -> (f64, f64) {
    let Some((natural_w, natural_h)) = natural_size(kind) else {
        return (
            requested_w.unwrap_or(current_w),
            requested_h.unwrap_or(current_h),
        );
    };
    let aspect = natural_w / natural_h;
    let (w, h) = match resize_rule(kind) {
        ResizeRule::Free => (
            requested_w.unwrap_or(current_w),
            requested_h.unwrap_or(current_h),
        ),
        ResizeRule::Aspect => match (requested_w, requested_h) {
            (Some(w), Some(h)) => fit_aspect_inside(w, h, aspect),
            (Some(w), None) => (w, w / aspect),
            (None, Some(h)) => (h * aspect, h),
            (None, None) => (current_w, current_h),
        },
        ResizeRule::Horizontal => (requested_w.unwrap_or(current_w), current_h),
        ResizeRule::Vertical => (current_w, requested_h.unwrap_or(current_h)),
    };
    with_minimum(w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn extra_kinds_are_unique_and_do_not_shadow_core_shapes() {
        let mut seen = HashSet::new();
        for def in EXTRA_SHAPES {
            assert!(
                seen.insert(def.kind),
                "duplicate extra shape kind: {}",
                def.kind
            );
            assert!(
                crate::model::shape_def(def.kind).is_none(),
                "extra shape kind shadows a core shape: {}",
                def.kind
            );
            assert!(def.w > 0.0 && def.h > 0.0, "bad size for {}", def.kind);
        }
    }

    #[test]
    fn every_extra_shape_has_a_declared_category() {
        for def in EXTRA_SHAPES {
            let in_extra = EXTRA_SHAPE_CATEGORIES
                .iter()
                .any(|(id, _)| *id == def.category);
            let in_core = crate::model::SHAPE_CATEGORIES
                .iter()
                .any(|(id, _)| *id == def.category);
            assert!(
                in_extra || in_core,
                "unknown category {} for {}",
                def.category,
                def.kind
            );
        }
    }

    #[test]
    fn lookups_find_every_shape() {
        for def in EXTRA_SHAPES {
            assert_eq!(extra_shape_def(def.kind).map(|d| d.kind), Some(def.kind));
            assert!(shape_def_including_extra(def.kind).is_some());
        }
        assert!(extra_shape_def("not_a_shape").is_none());
    }

    #[test]
    fn categories_return_their_members() {
        for (category, _) in EXTRA_SHAPE_CATEGORIES {
            let members = extra_shapes_in(category);
            assert!(
                !members.is_empty(),
                "extra shape category {category} is empty"
            );
            assert!(members.iter().all(|s| s.category == *category));
        }
    }

    #[test]
    fn resize_rules_follow_shape_semantics() {
        assert_eq!(resize_rule("rectangle"), ResizeRule::Free);
        assert_eq!(resize_rule("uml_actor"), ResizeRule::Aspect);
        assert_eq!(resize_rule("seq_actor"), ResizeRule::Aspect);
        assert_eq!(resize_rule("bpmn_timer_event"), ResizeRule::Aspect);
        assert_eq!(resize_rule("bpmn_inclusive_gateway"), ResizeRule::Aspect);
        assert_eq!(resize_rule("wire_input"), ResizeRule::Horizontal);
        assert_eq!(resize_rule("seq_lifeline"), ResizeRule::Vertical);
    }

    #[test]
    fn an_extreme_actor_box_contains_the_actor_instead_of_stretching_it() {
        let (w, h) = fit_added_size("uml_actor", Some(800.0), Some(100.0));
        assert!((w / h - 80.0 / 130.0).abs() < 1e-9, "{w}x{h}");
        assert!(w <= 800.0 && h <= 100.0, "{w}x{h}");
    }

    #[test]
    fn one_dimension_edits_preserve_an_aspect_locked_symbol() {
        let (w, h) = constrain_resize("uml_actor", 80.0, 130.0, Some(200.0), None);
        assert_eq!((w, h), (200.0, 325.0));
        let (w, h) = constrain_resize("uml_actor", 80.0, 130.0, None, Some(65.0));
        assert!((w - 40.0).abs() < 1e-9 && (h - 65.0).abs() < 1e-9);
    }

    #[test]
    fn strips_ignore_resizing_on_their_locked_axis() {
        let (w, h) = constrain_resize("wire_input", 200.0, 44.0, None, Some(120.0));
        assert_eq!((w, h), (200.0, 44.0));
        let (w, h) = constrain_resize("seq_lifeline", 8.0, 420.0, Some(90.0), None);
        assert_eq!((w, h), (8.0, 420.0));
    }

    #[test]
    fn technical_vocabulary_is_present() {
        for kind in [
            "bpmn_start_event",
            "bpmn_intermediate_event",
            "bpmn_end_event",
            "bpmn_user_task",
            "bpmn_service_task",
            "bpmn_script_task",
            "bpmn_exclusive_gateway",
            "bpmn_parallel_gateway",
            "bpmn_inclusive_gateway",
            "dfd_external_entity",
            "dfd_process",
            "dfd_data_store",
            "dfd_data_flow",
            "uml_activation",
            "uml_initial_node",
            "uml_final_node",
            "uml_action",
            "uml_fork",
            "uml_join",
            "uml_deployment_node",
            "uml_artifact",
            "uml_object",
            "c4_person",
            "c4_system",
            "c4_container",
            "c4_component",
            "net_load_balancer",
            "net_rack",
            "cloud_region",
            "ea_technology",
        ] {
            assert!(extra_shape_def(kind).is_some(), "missing shape {kind}");
        }
    }
}

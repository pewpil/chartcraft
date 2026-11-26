//! Additional shape-library entries that round out the diagram vocabulary.
//!
//! These are ordinary [`ShapeDef`] rows: the GUI, CLI and MCP all discover them
//! through [`crate::shapes_extra::all_shapes`]. The renderer falls back to the
//! family outline in `geometry_extra.rs` when a kind has no dedicated drawing.

use crate::model::ShapeDef;

pub const MORE_SHAPE_CATEGORIES: &[(&str, &str)] = &[
    ("bpmn", "BPMN 2.0"),
    ("uml", "UML"),
    ("enterprise", "Enterprise architecture"),
    ("journey", "User journeys"),
    ("strategy", "Strategy"),
    ("cloud", "Cloud architecture"),
    ("wireframe", "Wireframes"),
    ("network", "Network"),
];

macro_rules! shape {
    ($kind:literal, $label:literal, $category:literal, $w:literal, $h:literal) => {
        ShapeDef {
            kind: $kind,
            label: $label,
            category: $category,
            w: $w,
            h: $h,
        }
    };
}

pub const MORE_SHAPES: &[ShapeDef] = &[
    // Basic and solid glyphs used by examples and status cards.
    shape!("check", "Check", "basic", 28.0, 28.0),

    // BPMN event and artefact vocabulary beyond the first pack.
    shape!("bpmn_timer_event", "Timer event", "bpmn", 70.0, 70.0),
    shape!("bpmn_message_event", "Message event", "bpmn", 70.0, 70.0),
    shape!("bpmn_error_event", "Error event", "bpmn", 70.0, 70.0),
    shape!("bpmn_terminate_event", "Terminate event", "bpmn", 70.0, 70.0),
    shape!("bpmn_call_activity", "Call activity", "bpmn", 170.0, 90.0),
    shape!("bpmn_subprocess", "Subprocess", "bpmn", 200.0, 110.0),
    shape!("bpmn_data_object", "Data object", "bpmn", 110.0, 130.0),
    shape!("bpmn_data_store", "Data store", "bpmn", 150.0, 90.0),
    shape!("bpmn_message", "Message", "bpmn", 140.0, 80.0),
    shape!("bpmn_group", "Group", "bpmn", 300.0, 180.0),
    shape!("bpmn_text_annotation", "Text annotation", "bpmn", 200.0, 90.0),

    // UML lifelines and structural elements beyond class/state.
    shape!("uml_lifeline", "Lifeline", "uml", 120.0, 420.0),
    shape!("uml_message", "Message", "uml", 220.0, 18.0),
    shape!("uml_initial", "Initial state", "uml", 44.0, 44.0),
    shape!("uml_final", "Final state", "uml", 44.0, 44.0),
    shape!("uml_node", "Node", "uml", 190.0, 110.0),
    shape!("uml_device", "Device", "uml", 190.0, 110.0),
    shape!("uml_boundary", "Boundary", "uml", 160.0, 100.0),
    shape!("uml_control", "Control", "uml", 160.0, 100.0),
    shape!("uml_entity", "Entity", "uml", 160.0, 100.0),

    // Enterprise / ArchiMate-style vocabulary.
    shape!("ea_business_actor", "Business actor", "enterprise", 160.0, 90.0),
    shape!("ea_business_role", "Business role", "enterprise", 160.0, 90.0),
    shape!("ea_business_process", "Business process", "enterprise", 190.0, 90.0),
    shape!("ea_business_function", "Business function", "enterprise", 190.0, 90.0),
    shape!("ea_application_component", "Application component", "enterprise", 190.0, 100.0),
    shape!("ea_application_service", "Application service", "enterprise", 190.0, 100.0),
    shape!("ea_technology_node", "Technology node", "enterprise", 190.0, 100.0),
    shape!("ea_data_object", "Data object", "enterprise", 150.0, 110.0),

    // Empathy-map prompts.
    shape!("journey_empathy_says", "Says", "journey", 240.0, 130.0),
    shape!("journey_empathy_thinks", "Thinks", "journey", 240.0, 130.0),
    shape!("journey_empathy_does", "Does", "journey", 240.0, 130.0),
    shape!("journey_empathy_feels", "Feels", "journey", 240.0, 130.0),

    // Strategy helpers.
    shape!("strategy_swot_quadrant", "SWOT quadrant", "strategy", 320.0, 220.0),
    shape!("strategy_value_proposition", "Value proposition", "strategy", 320.0, 200.0),

    // Cloud-architecture vocabulary.
    shape!("cloud_identity", "Identity", "cloud", 150.0, 90.0),
    shape!("cloud_monitoring", "Monitoring", "cloud", 150.0, 90.0),
    shape!("cloud_api_gateway", "API gateway", "cloud", 170.0, 90.0),
    shape!("cloud_vpc", "VPC", "cloud", 300.0, 220.0),
    shape!("cloud_subnet", "Subnet", "cloud", 240.0, 160.0),

    // Wireframe controls beyond the first pack.
    shape!("wire_browser", "Browser window", "wireframe", 360.0, 260.0),
    shape!("wire_tablet", "Tablet", "wireframe", 220.0, 300.0),
    shape!("wire_toggle", "Toggle", "wireframe", 46.0, 24.0),
    shape!("wire_progress", "Progress bar", "wireframe", 220.0, 12.0),
    shape!("wire_tabs", "Tabs", "wireframe", 260.0, 32.0),
    shape!("wire_toast", "Toast", "wireframe", 240.0, 48.0),
    shape!("wire_footer", "Footer", "wireframe", 320.0, 56.0),
    shape!("wire_breadcrumb", "Breadcrumb", "wireframe", 260.0, 24.0),

    // Network vocabulary that the first pack did not include.
    shape!("net_wireless_ap", "Wireless access point", "network", 120.0, 80.0),
    shape!("net_vpn", "VPN gateway", "network", 140.0, 80.0),
    shape!("net_storage", "Storage", "network", 110.0, 120.0),
];

pub fn more_shape_def(kind: &str) -> Option<&'static ShapeDef> {
    MORE_SHAPES.iter().find(|s| s.kind == kind)
}

pub fn more_shapes_in(category: &str) -> Vec<&'static ShapeDef> {
    MORE_SHAPES.iter().filter(|s| s.category == category).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn kinds_are_unique_and_do_not_shadow_existing_shapes() {
        let mut seen = HashSet::new();
        for def in MORE_SHAPES {
            assert!(seen.insert(def.kind), "duplicate extra shape {}", def.kind);
            assert!(
                crate::model::shape_def(def.kind).is_none()
                    && crate::shapes_extra::extra_shape_def(def.kind).is_none(),
                "shape {} already exists",
                def.kind
            );
            assert!(more_shape_def(def.kind).is_some());
        }
    }

    #[test]
    fn categories_return_their_members() {
        for (category, _) in MORE_SHAPE_CATEGORIES {
            assert!(!more_shapes_in(category).is_empty(), "empty category {category}");
        }
    }
}
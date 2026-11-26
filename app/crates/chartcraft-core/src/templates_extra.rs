//! Extra starter boards for the ChartCraft core crate.
//!
//! This module covers the technical diagram families — flowchart and process
//! maps, BPMN, DFD, ERD, UML (class, sequence, activity, use case, state,
//! component, deployment, package, object), C4, network and rack, cloud,
//! enterprise architecture, floor plans and wireframes — plus the
//! planning/strategy boards added alongside them.
//!
//! Every builder returns a real [`Document`] made of editable nodes and
//! connectors. The module is self-contained: it owns a small private builder so
//! it does not depend on the private helpers in `templates.rs`.

use crate::model::*;
use crate::templates::TemplateDef;

/// One row in the diagram-type coverage table. `template_id` points at an
/// entry in [`EXTRA_TEMPLATES`] or the core template gallery.
#[derive(Clone, Copy, Debug)]
pub struct DiagramTypeDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub template_id: &'static str,
}

/// Every technical diagram type available from a populated template.
pub const DIAGRAM_TYPES: &[DiagramTypeDef] = &[
    DiagramTypeDef { id: "flowchart", name: "Flowchart", category: "Flowchart", template_id: "tech_flowchart" },
    DiagramTypeDef { id: "process_map", name: "Process map", category: "Flowchart", template_id: "tech_process_map" },
    DiagramTypeDef { id: "swimlane_process_map", name: "Swimlane process map", category: "Flowchart", template_id: "swimlane_process_map" },
    DiagramTypeDef { id: "bpmn", name: "BPMN 2.0", category: "Engineering", template_id: "bpmn_order" },
    DiagramTypeDef { id: "dfd_level_0", name: "Data flow diagram · level 0", category: "Engineering", template_id: "dfd_level_0" },
    DiagramTypeDef { id: "dfd_level_1", name: "Data flow diagram · level 1", category: "Engineering", template_id: "dfd_level_1" },
    DiagramTypeDef { id: "dfd_level_2", name: "Data flow diagram · level 2", category: "Engineering", template_id: "dfd_level_2" },
    DiagramTypeDef { id: "erd", name: "Entity relationship diagram", category: "Engineering", template_id: "erd_bookstore" },
    DiagramTypeDef { id: "uml_class", name: "UML class diagram", category: "Engineering", template_id: "uml_class_model" },
    DiagramTypeDef { id: "uml_sequence", name: "UML sequence diagram", category: "Engineering", template_id: "sequence_diagram" },
    DiagramTypeDef { id: "uml_activity", name: "UML activity diagram", category: "Engineering", template_id: "uml_activity_approval" },
    DiagramTypeDef { id: "uml_use_case", name: "UML use case diagram", category: "Engineering", template_id: "uml_use_case_library" },
    DiagramTypeDef { id: "uml_state", name: "UML state machine", category: "Engineering", template_id: "uml_state_order" },
    DiagramTypeDef { id: "uml_component", name: "UML component diagram", category: "Engineering", template_id: "uml_component_platform" },
    DiagramTypeDef { id: "uml_deployment", name: "UML deployment diagram", category: "Engineering", template_id: "uml_deployment_prod" },
    DiagramTypeDef { id: "uml_package", name: "UML package diagram", category: "Engineering", template_id: "uml_package_layers" },
    DiagramTypeDef { id: "uml_object", name: "UML object diagram", category: "Engineering", template_id: "uml_object_session" },
    DiagramTypeDef { id: "c4_context", name: "C4 system context", category: "Engineering", template_id: "c4_context" },
    DiagramTypeDef { id: "c4_container", name: "C4 container view", category: "Engineering", template_id: "c4_model" },
    DiagramTypeDef { id: "c4_component", name: "C4 component view", category: "Engineering", template_id: "c4_component" },
    DiagramTypeDef { id: "network_topology", name: "Network topology", category: "Engineering", template_id: "network_topology" },
    DiagramTypeDef { id: "rack_diagram", name: "Rack diagram", category: "Engineering", template_id: "rack_diagram" },
    DiagramTypeDef { id: "cloud_architecture", name: "Cloud architecture", category: "Engineering", template_id: "cloud_architecture" },
    DiagramTypeDef { id: "enterprise_architecture", name: "Enterprise architecture / value stream", category: "Strategy", template_id: "enterprise_value_stream" },
    DiagramTypeDef { id: "floor_plan", name: "Floor plan", category: "Design", template_id: "floor_plan_office" },
    DiagramTypeDef { id: "wireframe", name: "Wireframe / mockup", category: "Design", template_id: "wireframe_dashboard" },
];

/// Look up a diagram type by id.
pub fn diagram_type(id: &str) -> Option<&'static DiagramTypeDef> {
    DIAGRAM_TYPES.iter().find(|t| t.id == id)
}

/// All diagram types in a category.
pub fn diagram_types_in(category: &str) -> Vec<&'static DiagramTypeDef> {
    DIAGRAM_TYPES
        .iter()
        .filter(|t| t.category == category)
        .collect()
}

/// Template metadata for the extra gallery entries. Ids are unique against
/// [`crate::templates::TEMPLATES`].
pub const EXTRA_TEMPLATES: &[TemplateDef] = &[
    TemplateDef { id: "tech_flowchart", name: "Incident triage flow", category: "Flowchart", description: "Start, decisions and branches for a Sev-1 incident.", accent: "#ff8f8f" },
    TemplateDef { id: "tech_process_map", name: "Order-to-cash process", category: "Flowchart", description: "Cross-functional process map from quote to delivery.", accent: "#2888fa" },
    TemplateDef { id: "swimlane_process_map", name: "Hire-to-retire swimlanes", category: "Flowchart", description: "People, hiring manager, IT and finance hand-offs.", accent: "#7c78ff" },
    TemplateDef { id: "bpmn_order", name: "BPMN order fulfilment", category: "Engineering", description: "Events, tasks, gateways, sequence and message flows.", accent: "#1071e5" },
    TemplateDef { id: "dfd_level_0", name: "Order system context (DFD 0)", category: "Engineering", description: "One process, four external entities and labelled flows.", accent: "#00b098" },
    TemplateDef { id: "dfd_level_1", name: "Order system (DFD 1)", category: "Engineering", description: "Processes, data stores and flows inside the order system.", accent: "#1071e5" },
    TemplateDef { id: "dfd_level_2", name: "Validate order (DFD 2)", category: "Engineering", description: "Decompose validation into three sub-processes.", accent: "#2888fa" },
    TemplateDef { id: "erd_bookstore", name: "Bookstore schema (ERD)", category: "Engineering", description: "Entities, relationships and cardinalities for a bookstore.", accent: "#00b098" },
    TemplateDef { id: "uml_class_model", name: "Order domain (UML class)", category: "Engineering", description: "Classes, attributes, operations and associations.", accent: "#4f4fe0" },
    TemplateDef { id: "sequence_diagram", name: "Checkout sequence (UML)", category: "Engineering", description: "Actors, lifelines, activation, sync, async and return messages.", accent: "#2888fa" },
    TemplateDef { id: "uml_activity_approval", name: "Expense approval (UML activity)", category: "Engineering", description: "Initial/final nodes, decision, fork/join and actions.", accent: "#eb5a00" },
    TemplateDef { id: "uml_use_case_library", name: "Library loans (UML use case)", category: "Engineering", description: "Actors and use cases inside a system boundary.", accent: "#00b098" },
    TemplateDef { id: "uml_state_order", name: "Order lifecycle (UML state)", category: "Engineering", description: "States and transitions from draft to delivered.", accent: "#f765d3" },
    TemplateDef { id: "uml_component_platform", name: "Publishing platform (UML component)", category: "Engineering", description: "Components, interfaces and dependencies.", accent: "#4f4fe0" },
    TemplateDef { id: "uml_deployment_prod", name: "Production deployment (UML)", category: "Engineering", description: "Deployment nodes, artifacts and communication paths.", accent: "#5d646f" },
    TemplateDef { id: "uml_package_layers", name: "Clean architecture packages", category: "Engineering", description: "Presentation, application, domain and infrastructure.", accent: "#cc4aff" },
    TemplateDef { id: "uml_object_session", name: "Active session (UML object)", category: "Engineering", description: "Object instances and links for one checkout session.", accent: "#00c2a8" },
    TemplateDef { id: "c4_context", name: "C4 system context", category: "Engineering", description: "People, the software system and external dependencies.", accent: "#eb5a00" },
    TemplateDef { id: "c4_model", name: "C4 container view", category: "Engineering", description: "Containers, components and protocols inside the platform.", accent: "#4f4fe0" },
    TemplateDef { id: "c4_component", name: "C4 API components", category: "Engineering", description: "Components inside the API container with data stores.", accent: "#00b098" },
    TemplateDef { id: "network_topology", name: "Office + cloud network", category: "Engineering", description: "Internet edge, firewall, router, switch and services.", accent: "#1071e5" },
    TemplateDef { id: "rack_diagram", name: "Server room rack", category: "Engineering", description: "Two racks with patch panels, switches, servers and PDUs.", accent: "#5d646f" },
    TemplateDef { id: "cloud_architecture", name: "Cloud architecture (neutral)", category: "Engineering", description: "Provider-neutral region, VPC, compute, data and messaging.", accent: "#4f4fe0" },
    TemplateDef { id: "enterprise_value_stream", name: "Value stream to capability", category: "Strategy", description: "Value streams, capabilities, services, apps, data and technology.", accent: "#00b098" },
    TemplateDef { id: "floor_plan_office", name: "Studio floor plan", category: "Design", description: "Rooms, desks, meeting space and shared amenities.", accent: "#00c2a8" },
    TemplateDef { id: "wireframe_dashboard", name: "Analytics dashboard mockup", category: "Design", description: "Nav, search, KPI cards, chart and table in a browser frame.", accent: "#a9afb8" },
    TemplateDef { id: "user_journey_layers", name: "Journey: current to future", category: "Strategy", description: "Compare today's journey with the future experience, on separate layers.", accent: "#f765d3" },
    TemplateDef { id: "gantt", name: "Quarter plan (Gantt)", category: "Planning", description: "Workstreams, milestones and finish-to-start dependencies.", accent: "#ffca73" },
    TemplateDef { id: "business_model_canvas", name: "Business model canvas", category: "Strategy", description: "Nine blocks from partners to costs and revenue.", accent: "#54c45e" },
    TemplateDef { id: "decision_tree", name: "Build or buy decision tree", category: "Flowchart", description: "Weigh product fit, hiring and the vendor market.", accent: "#ff8f8f" },
    TemplateDef { id: "sprint_planning", name: "Sprint planning", category: "Planning", description: "Goal, capacity, selected stories, risks and done.", accent: "#7c78ff" },
    TemplateDef { id: "sprint_estimation", name: "Sprint estimation", category: "Planning", description: "Planning-poker scale, team votes and consensus.", accent: "#00c2a8" },
    TemplateDef { id: "user_persona", name: "User persona profile", category: "Design", description: "Goals, frustrations, behaviours and success metrics.", accent: "#cc4aff" },
    TemplateDef { id: "big_room_planning", name: "PI big-room planning", category: "Planning", description: "Objectives, team lanes, dependencies and confidence.", accent: "#b1f57f" },
];

/// Look up an extra template definition by id.
pub fn extra_template_def(id: &str) -> Option<&'static TemplateDef> {
    EXTRA_TEMPLATES.iter().find(|t| t.id == id)
}

/// All extra templates in a category. `"All templates"` returns everything,
/// matching [`crate::templates::templates_in`].
pub fn extra_templates_in(category: &str) -> Vec<&'static TemplateDef> {
    if category == "All templates" {
        EXTRA_TEMPLATES.iter().collect()
    } else {
        EXTRA_TEMPLATES
            .iter()
            .filter(|t| t.category == category)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

struct ExtraBuild<'a> {
    doc: &'a mut Document,
    page: usize,
    layer: String,
}

impl<'a> ExtraBuild<'a> {
    fn new(doc: &'a mut Document, page: usize) -> Self {
        let layer = doc
            .pages
            .get(page)
            .map(|p| p.first_layer_id())
            .unwrap_or_else(|| "l1".into());
        Self { doc, page, layer }
    }

    fn current_layer(&self) -> String {
        self.layer.clone()
    }

    fn use_layer(&mut self, id: &str) {
        self.layer = id.to_string();
    }

    fn add_layer(&mut self, name: &str) -> String {
        let id = self.doc.alloc_id("l");
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.layers.push(Layer::new(id.clone(), name));
        }
        self.layer = id.clone();
        id
    }

    fn add(&mut self, mut node: Node) -> String {
        node.layer = self.layer.clone();
        let id = node.id.clone();
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.add_node(node);
        }
        id
    }

    fn shape(
        &mut self,
        kind: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        text: &str,
        fill: &str,
        stroke: &str,
    ) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::shape(id.clone(), kind, x, y, w, h);
        node.text = text.to_string();
        node.style.fill = Fill::solid(fill);
        node.style.stroke = stroke.to_string();
        self.add(node);
        id
    }

    fn styled(
        &mut self,
        kind: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        text: &str,
        fill: &str,
        stroke: &str,
        f: impl FnOnce(&mut Node),
    ) -> String {
        let id = self.shape(kind, x, y, w, h, text, fill, stroke);
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            if let Some(node) = page.node_mut(&id) {
                f(node);
            }
        }
        id
    }

    fn text(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        size: f64,
        color: &str,
    ) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::text(id.clone(), text, x, y, w, h);
        node.style.font_size = size;
        node.style.text_color = color.to_string();
        self.add(node);
        id
    }

    fn label(&mut self, text: &str, x: f64, y: f64, w: f64, size: f64, color: &str) -> String {
        let lines = text.lines().count().max(1) as f64;
        self.text(text, x, y, w, size * 1.45 * lines, size, color)
    }

    fn bold(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        size: f64,
        color: &str,
    ) -> String {
        let id = self.text(text, x, y, w, h, size, color);
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            if let Some(node) = page.node_mut(&id) {
                node.style.bold = true;
            }
        }
        id
    }

    fn italic(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        size: f64,
        color: &str,
    ) -> String {
        let id = self.text(text, x, y, w, h, size, color);
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            if let Some(node) = page.node_mut(&id) {
                node.style.italic = true;
            }
        }
        id
    }

    fn header(&mut self, eyebrow: &str, title: &str, subtitle: &str) {
        self.label(eyebrow, 48.0, 32.0, 520.0, 11.0, MUTED);
        self.bold(title, 48.0, 50.0, 900.0, 36.0, 28.0, INK);
        if !subtitle.is_empty() {
            self.text(subtitle, 48.0, 90.0, 920.0, 22.0, 13.0, MUTED);
        }
    }

    fn sticky(&mut self, text: &str, x: f64, y: f64, w: f64, h: f64, color: &str) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::sticky(id.clone(), text, x, y, w, h, color);
        node.style.text_color = INK.into();
        node.style.font_size = 12.0;
        node.style.align = TextAlign::Left;
        node.style.valign = VAlign::Top;
        self.add(node);
        id
    }

    fn panel(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str, stroke: &str) -> String {
        self.styled("container", x, y, w, h, "", fill, stroke, |n| {
            n.style.radius = 12.0;
            n.style.stroke_width = 1.0;
            n.style.font_size = 13.0;
        })
    }

    fn band(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str) -> String {
        self.styled("rectangle", x, y, w, h, "", fill, "#00000000", |n| {
            n.style.radius = 10.0;
            n.style.stroke_width = 0.0;
        })
    }

    fn section(
        &mut self,
        title: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        stroke: &str,
    ) -> String {
        let id = self.panel(x, y, w, h, fill, stroke);
        self.bold(title, x + 18.0, y + 12.0, w - 36.0, 24.0, 15.0, INK);
        id
    }

    fn uml_box(
        &mut self,
        kind: &str,
        title: &str,
        body: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        stroke: &str,
    ) -> String {
        let text = if body.is_empty() {
            title.to_string()
        } else {
            format!("{title}\n{body}")
        };
        self.styled(kind, x, y, w, h, &text, fill, stroke, |n| {
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.font_size = 11.5;
            n.style.stroke_width = 1.2;
        })
    }

    fn canvas_block(
        &mut self,
        title: &str,
        body: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        stroke: &str,
    ) -> String {
        let id = self.styled(
            "strategy_bmc_block",
            x,
            y,
            w,
            h,
            "",
            fill,
            stroke,
            |n| {
                n.style.radius = 8.0;
                n.style.stroke_width = 1.2;
                n.style.align = TextAlign::Left;
                n.style.valign = VAlign::Top;
            },
        );
        self.bold(title, x + 16.0, y + 14.0, w - 32.0, 24.0, 13.0, INK);
        self.text(body, x + 16.0, y + 44.0, w - 32.0, h - 58.0, 12.0, MUTED);
        id
    }

    fn task_bar(
        &mut self,
        x: f64,
        y: f64,
        w: f64,
        text: &str,
        fill: &str,
        stroke: &str,
    ) -> String {
        self.styled("gantt_task", x, y, w, 36.0, text, fill, stroke, |n| {
            n.style.radius = 6.0;
            n.style.font_size = 11.5;
            n.style.align = TextAlign::Left;
            n.style.stroke_width = 1.0;
        })
    }

    fn connector(&mut self, from: &str, to: &str, routing: Routing, label: &str) -> String {
        self.styled_connector(
            from,
            to,
            routing,
            label,
            TEXT,
            1.5,
            Arrow::None,
            Arrow::Triangle,
        )
    }

    fn dashed_connector(
        &mut self,
        from: &str,
        to: &str,
        routing: Routing,
        label: &str,
    ) -> String {
        self.styled_connector(
            from,
            to,
            routing,
            label,
            "#a9afb8",
            1.2,
            Arrow::None,
            Arrow::None,
        )
    }

    fn styled_connector(
        &mut self,
        from: &str,
        to: &str,
        routing: Routing,
        label: &str,
        color: &str,
        width: f64,
        start_arrow: Arrow,
        end_arrow: Arrow,
    ) -> String {
        let id = self.doc.alloc_id("c");
        let mut c = Connector::new(
            id.clone(),
            Endpoint::Attached {
                node: from.into(),
                side: Anchor::Auto,
            },
            Endpoint::Attached {
                node: to.into(),
                side: Anchor::Auto,
            },
            self.layer.clone(),
        );
        c.routing = routing;
        c.label = label.to_string();
        c.stroke = color.to_string();
        c.stroke_width = width;
        c.start_arrow = start_arrow;
        c.end_arrow = end_arrow;
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.connectors.push(c);
        }
        id
    }

    #[allow(clippy::too_many_arguments)]
    fn point_connector(
        &mut self,
        from: (f64, f64),
        to: (f64, f64),
        label: &str,
        color: &str,
        width: f64,
        dash: DashStyle,
        start_arrow: Arrow,
        end_arrow: Arrow,
    ) -> String {
        let id = self.doc.alloc_id("c");
        let mut c = Connector::new(
            id.clone(),
            Endpoint::Point { x: from.0, y: from.1 },
            Endpoint::Point { x: to.0, y: to.1 },
            self.layer.clone(),
        );
        c.routing = Routing::Straight;
        c.label = label.to_string();
        c.stroke = color.to_string();
        c.stroke_width = width;
        c.dash = dash;
        c.start_arrow = start_arrow;
        c.end_arrow = end_arrow;
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.connectors.push(c);
        }
        id
    }

    fn dot(&mut self, x: f64, y: f64, d: f64, color: &str) -> String {
        self.styled("sticky_dot", x, y, d, d, "", color, "#00000000", |n| {
            n.style.stroke_width = 0.0;
        })
    }
}

// ---------------------------------------------------------------------------
// Public builders
// ---------------------------------------------------------------------------

/// Build a standalone document from one of the extra template ids.
pub fn extra_template_document(id: &str) -> Option<Document> {
    let def = extra_template_def(id)?;
    let mut doc = Document::new(def.name);
    doc.title = def.name.to_string();
    doc.description = def.description.to_string();
    if let Some(page) = doc.pages.first_mut() {
        page.name = def.name.to_string();
    }
    {
        let mut b = ExtraBuild::new(&mut doc, 0);
        if !build_extra(&mut b, id) {
            return None;
        }
    }
    doc.touch();
    Some(doc)
}

/// Populate an existing document with an extra template, mirroring
/// [`crate::templates::apply_template`].
pub fn apply_extra_template(
    doc: &mut Document,
    template: &str,
    new_page: bool,
) -> Result<usize, String> {
    let def = extra_template_def(template)
        .ok_or_else(|| format!("unknown extra template '{template}'"))?;
    if doc.pages.is_empty() {
        doc.add_page("Page 1");
    }
    let page_index = if new_page {
        doc.add_page(def.name);
        doc.pages.len() - 1
    } else {
        let idx = doc.active_page.min(doc.pages.len().saturating_sub(1));
        let lid = doc
            .pages
            .get(idx)
            .and_then(|p| p.layers.first().map(|l| l.id.clone()))
            .unwrap_or_else(|| "l1".into());
        if let Some(page) = doc.pages.get_mut(idx) {
            page.nodes.clear();
            page.connectors.clear();
            page.comments.clear();
            page.layers = vec![Layer::new(lid, "Layer 1")];
            page.name = def.name.to_string();
        }
        idx
    };
    {
        let mut b = ExtraBuild::new(doc, page_index);
        build_extra(&mut b, template);
    }
    doc.active_page = page_index;
    doc.touch();
    Ok(page_index)
}

fn document_for(id: &str) -> Document {
    extra_template_document(id).expect("registered extra template")
}

macro_rules! document_builders {
    ($(($func:ident, $id:literal)),* $(,)?) => {
        $(
            pub fn $func() -> Document {
                document_for($id)
            }
        )*
    };
}

document_builders!(
    (build_tech_flowchart_document, "tech_flowchart"),
    (build_tech_process_map_document, "tech_process_map"),
    (build_swimlane_process_map_document, "swimlane_process_map"),
    (build_bpmn_order_document, "bpmn_order"),
    (build_dfd_level_0_document, "dfd_level_0"),
    (build_dfd_level_1_document, "dfd_level_1"),
    (build_dfd_level_2_document, "dfd_level_2"),
    (build_erd_bookstore_document, "erd_bookstore"),
    (build_uml_class_model_document, "uml_class_model"),
    (build_sequence_diagram_document, "sequence_diagram"),
    (build_uml_activity_approval_document, "uml_activity_approval"),
    (build_uml_use_case_library_document, "uml_use_case_library"),
    (build_uml_state_order_document, "uml_state_order"),
    (build_uml_component_platform_document, "uml_component_platform"),
    (build_uml_deployment_prod_document, "uml_deployment_prod"),
    (build_uml_package_layers_document, "uml_package_layers"),
    (build_uml_object_session_document, "uml_object_session"),
    (build_c4_context_document, "c4_context"),
    (build_c4_model_document, "c4_model"),
    (build_c4_component_document, "c4_component"),
    (build_network_topology_document, "network_topology"),
    (build_rack_diagram_document, "rack_diagram"),
    (build_cloud_architecture_document, "cloud_architecture"),
    (
        build_enterprise_value_stream_document,
        "enterprise_value_stream"
    ),
    (build_floor_plan_office_document, "floor_plan_office"),
    (build_wireframe_dashboard_document, "wireframe_dashboard"),
    (build_user_journey_layers_document, "user_journey_layers"),
    (build_gantt_document, "gantt"),
    (
        build_business_model_canvas_document,
        "business_model_canvas"
    ),
    (build_decision_tree_document, "decision_tree"),
    (build_sprint_planning_document, "sprint_planning"),
    (build_sprint_estimation_document, "sprint_estimation"),
    (build_user_persona_document, "user_persona"),
    (build_big_room_planning_document, "big_room_planning"),
);

// ---------------------------------------------------------------------------
// Dispatcher
// ---------------------------------------------------------------------------

fn build_extra(b: &mut ExtraBuild, id: &str) -> bool {
    match id {
        "tech_flowchart" => build_tech_flowchart(b),
        "tech_process_map" => build_tech_process_map(b),
        "swimlane_process_map" => build_swimlane_process_map(b),
        "bpmn_order" => build_bpmn_order(b),
        "dfd_level_0" => build_dfd_level_0(b),
        "dfd_level_1" => build_dfd_level_1(b),
        "dfd_level_2" => build_dfd_level_2(b),
        "erd_bookstore" => build_erd_bookstore(b),
        "uml_class_model" => build_uml_class_model(b),
        "sequence_diagram" => build_sequence_diagram(b),
        "uml_activity_approval" => build_uml_activity_approval(b),
        "uml_use_case_library" => build_uml_use_case_library(b),
        "uml_state_order" => build_uml_state_order(b),
        "uml_component_platform" => build_uml_component_platform(b),
        "uml_deployment_prod" => build_uml_deployment_prod(b),
        "uml_package_layers" => build_uml_package_layers(b),
        "uml_object_session" => build_uml_object_session(b),
        "c4_context" => build_c4_context(b),
        "c4_model" => build_c4_model(b),
        "c4_component" => build_c4_component(b),
        "network_topology" => build_network_topology(b),
        "rack_diagram" => build_rack_diagram(b),
        "cloud_architecture" => build_cloud_architecture(b),
        "enterprise_value_stream" => build_enterprise_value_stream(b),
        "floor_plan_office" => build_floor_plan_office(b),
        "wireframe_dashboard" => build_wireframe_dashboard(b),
        "user_journey_layers" => build_user_journey_layers(b),
        "gantt" => build_gantt(b),
        "business_model_canvas" => build_business_model_canvas(b),
        "decision_tree" => build_decision_tree(b),
        "sprint_planning" => build_sprint_planning(b),
        "sprint_estimation" => build_sprint_estimation(b),
        "user_persona" => build_user_persona(b),
        "big_room_planning" => build_big_room_planning(b),
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------------------
// Flowchart and process maps
// ---------------------------------------------------------------------------

fn build_tech_flowchart(b: &mut ExtraBuild) {
    b.header(
        "FLOWCHART",
        "Incident triage flow",
        "From alert to resolution, with the two decisions that change who gets paged.",
    );

    let start = b.styled("terminator", 60.0, 300.0, 140.0, 56.0, "Alert fires", LAVENDER, "#4f4fe0", |n| n.style.font_size = 12.5);
    let monitor = b.styled("process", 240.0, 300.0, 160.0, 56.0, "Monitor signal", "#ffffff", "#3a414a", |n| n.style.font_size = 12.5);
    let sev1 = b.styled("decision", 440.0, 286.0, 160.0, 84.0, "SEV 1?", YELLOW, "#ab4200", |n| n.style.font_size = 12.5);
    let page = b.styled("process", 640.0, 180.0, 160.0, 56.0, "Page on-call", PINK, "#bd008d", |n| n.style.font_size = 12.5);
    let triage = b.styled("process", 640.0, 400.0, 160.0, 56.0, "Triage scope", "#ffffff", "#3a414a", |n| n.style.font_size = 12.5);
    let impact = b.styled("decision", 840.0, 286.0, 160.0, 84.0, "Customer\nimpact?", ORANGE, "#ab4200", |n| n.style.font_size = 12.0);
    let update = b.styled("process", 1040.0, 180.0, 160.0, 56.0, "Status update", TEAL, "#00736a", |n| n.style.font_size = 12.5);
    let resolve = b.styled("terminator", 1040.0, 400.0, 160.0, 56.0, "Resolve + review", LIME, "#00730a", |n| n.style.font_size = 12.0);

    b.connector(&start, &monitor, Routing::Straight, "");
    b.connector(&monitor, &sev1, Routing::Straight, "");
    b.connector(&sev1, &page, Routing::Elbow, "Yes");
    b.connector(&sev1, &triage, Routing::Elbow, "No");
    b.connector(&page, &impact, Routing::Elbow, "");
    b.connector(&triage, &impact, Routing::Elbow, "");
    b.connector(&impact, &update, Routing::Elbow, "Yes");
    b.connector(&impact, &resolve, Routing::Elbow, "No");
    b.connector(&update, &resolve, Routing::Elbow, "");

    b.panel(60.0, 540.0, 520.0, 110.0, "#fafbfc", BORDER);
    b.bold("Rule of thumb", 80.0, 554.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "If a customer can feel it, it is SEV 1. Page first, diagnose second, and post one update every 30 minutes.",
        80.0,
        586.0,
        480.0,
        50.0,
        12.0,
        MUTED,
    );
}

fn build_tech_process_map(b: &mut ExtraBuild) {
    b.header(
        "PROCESS MAP",
        "Order-to-cash",
        "One lane per team, with the hand-offs that usually cause the delay.",
    );

    let lanes = [
        ("Sales", 150.0, "#f2f2ff", "#4f4fe0"),
        ("Finance", 270.0, "#ffffff", "#a9afb8"),
        ("Warehouse", 390.0, "#f7fbff", "#005ed0"),
        ("Support", 510.0, "#fff9ed", "#ab4200"),
    ];
    for (title, y, fill, accent) in lanes {
        b.styled("swimlane", 40.0, y, 1060.0, 100.0, title, fill, accent, |n| {
            n.style.font_size = 12.5;
            n.style.bold = true;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.0;
        });
    }

    let quote = b.styled("process", 180.0, 174.0, 160.0, 56.0, "Quote", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let approve = b.styled("decision", 400.0, 164.0, 160.0, 76.0, "Discount\napproved?", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let revise = b.styled("process", 640.0, 174.0, 160.0, 56.0, "Revise quote", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let credit = b.styled("process", 400.0, 294.0, 170.0, 56.0, "Credit check", SKY, "#005ed0", |n| n.style.font_size = 12.0);
    let invoice = b.styled("process", 640.0, 294.0, 160.0, 56.0, "Invoice", TEAL, "#00736a", |n| n.style.font_size = 12.0);
    let pick = b.styled("process", 640.0, 414.0, 160.0, 56.0, "Pick + pack", LIME, "#00730a", |n| n.style.font_size = 12.0);
    let ship = b.styled("process", 860.0, 414.0, 160.0, 56.0, "Ship", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let confirm = b.styled("process", 860.0, 534.0, 160.0, 56.0, "Confirm delivery", YELLOW, "#ab4200", |n| n.style.font_size = 11.5);
    let returns = b.styled("process", 640.0, 534.0, 160.0, 56.0, "Handle return", PINK, "#bd008d", |n| n.style.font_size = 12.0);

    b.connector(&quote, &approve, Routing::Straight, "");
    b.connector(&approve, &revise, Routing::Elbow, "No");
    b.connector(&revise, &approve, Routing::Elbow, "");
    b.connector(&approve, &credit, Routing::Elbow, "Yes");
    b.connector(&credit, &invoice, Routing::Straight, "");
    b.connector(&invoice, &pick, Routing::Elbow, "");
    b.connector(&pick, &ship, Routing::Straight, "");
    b.connector(&ship, &confirm, Routing::Elbow, "");
    b.dashed_connector(&confirm, &returns, Routing::Straight, "issue");
}

fn build_swimlane_process_map(b: &mut ExtraBuild) {
    b.header(
        "SWIMLANE PROCESS MAP",
        "Hire to retire",
        "Owners, stages and hand-offs for the employee lifecycle.",
    );

    let lanes = [
        ("People team", 140.0, "#f2f2ff"),
        ("Hiring manager", 270.0, "#ffffff"),
        ("IT & facilities", 400.0, "#f7fbff"),
        ("Finance", 530.0, "#fff9ed"),
    ];
    for (title, y, fill) in lanes {
        b.styled("swimlane", 40.0, y, 1040.0, 120.0, title, fill, BORDER, |n| {
            n.style.font_size = 12.5;
            n.style.bold = true;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.0;
        });
    }

    let open = b.styled("process", 160.0, 172.0, 160.0, 56.0, "Open role", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let onboarding = b.styled("process", 600.0, 172.0, 160.0, 56.0, "Onboarding plan", "#ffffff", "#3a414a", |n| n.style.font_size = 11.5);
    let check_in = b.styled("process", 820.0, 172.0, 160.0, 56.0, "30-day check-in", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let interview = b.styled("process", 280.0, 302.0, 160.0, 56.0, "Interview loop", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let offer = b.styled("decision", 500.0, 292.0, 160.0, 76.0, "Offer\napproved?", YELLOW, "#ab4200", |n| n.style.font_size = 11.5);
    let goal = b.styled("process", 820.0, 302.0, 160.0, 56.0, "Goal setting", TEAL, "#00736a", |n| n.style.font_size = 12.0);
    let laptop = b.styled("process", 320.0, 432.0, 160.0, 56.0, "Laptop + access", SKY, "#005ed0", |n| n.style.font_size = 11.5);
    let account = b.styled("process", 520.0, 432.0, 160.0, 56.0, "Account setup", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let payroll = b.styled("process", 320.0, 562.0, 160.0, 56.0, "Payroll setup", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let benefits = b.styled("process", 520.0, 562.0, 160.0, 56.0, "Benefits", LIME, "#00730a", |n| n.style.font_size = 12.0);

    b.connector(&open, &interview, Routing::Elbow, "");
    b.connector(&interview, &offer, Routing::Straight, "");
    b.connector(&offer, &laptop, Routing::Elbow, "Yes");
    b.connector(&laptop, &account, Routing::Straight, "");
    b.connector(&account, &onboarding, Routing::Elbow, "");
    b.connector(&onboarding, &check_in, Routing::Straight, "");
    b.connector(&check_in, &goal, Routing::Straight, "");
    b.connector(&account, &payroll, Routing::Elbow, "HRIS");
    b.connector(&payroll, &benefits, Routing::Straight, "");
    b.dashed_connector(&benefits, &onboarding, Routing::Elbow, "enrolment");
}

// ---------------------------------------------------------------------------
// BPMN 2.0
// ---------------------------------------------------------------------------

fn build_bpmn_order(b: &mut ExtraBuild) {
    b.header(
        "BPMN 2.0",
        "Order fulfilment",
        "Events, tasks and gateways on one process pool, with a message flow to the payment provider.",
    );

    b.styled("pool", 40.0, 140.0, 1020.0, 420.0, "Order fulfilment", "#fafbfc", "#a9afb8", |n| {
        n.style.font_size = 13.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.0;
    });
    b.styled("pool", 1080.0, 470.0, 260.0, 190.0, "Payment provider", "#f7fbff", "#005ed0", |n| {
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.0;
    });

    let start = b.styled("bpmn_start_event", 70.0, 282.0, 60.0, 60.0, "", LIME, "#00730a", |n| n.style.radius = 999.0);
    let received = b.styled("bpmn_intermediate_event", 150.0, 282.0, 60.0, 60.0, "", SKY, "#005ed0", |n| n.style.radius = 999.0);
    let receive = b.styled("bpmn_user_task", 240.0, 272.0, 160.0, 80.0, "Receive order", "#ffffff", "#3a414a", |n| { n.style.radius = 8.0; n.style.font_size = 12.0; });
    let stock = b.styled("bpmn_exclusive_gateway", 430.0, 277.0, 70.0, 70.0, "Stock?", YELLOW, "#ab4200", |n| { n.style.radius = 4.0; n.style.font_size = 10.5; });
    let reserve = b.styled("bpmn_service_task", 520.0, 180.0, 160.0, 80.0, "Reserve stock", TEAL, "#00736a", |n| { n.style.radius = 8.0; n.style.font_size = 11.5; });
    let backorder = b.styled("bpmn_script_task", 520.0, 360.0, 160.0, 80.0, "Create backorder", PINK, "#bd008d", |n| { n.style.radius = 8.0; n.style.font_size = 11.5; });
    let split = b.styled("bpmn_parallel_gateway", 710.0, 277.0, 70.0, 70.0, "+", LAVENDER, "#4f4fe0", |n| { n.style.radius = 4.0; n.style.font_size = 18.0; n.style.bold = true; });
    let charge = b.styled("bpmn_service_task", 800.0, 180.0, 160.0, 80.0, "Charge card", SKY, "#005ed0", |n| { n.style.radius = 8.0; n.style.font_size = 11.5; });
    let confirm = b.styled("bpmn_script_task", 800.0, 360.0, 160.0, 80.0, "Send confirmation", ORANGE, "#ab4200", |n| { n.style.radius = 8.0; n.style.font_size = 11.5; });
    let end = b.styled("bpmn_end_event", 995.0, 282.0, 60.0, 60.0, "", INK, "#282c33", |n| { n.style.radius = 999.0; n.style.stroke_width = 3.0; });
    let external = b.styled("bpmn_service_task", 1110.0, 525.0, 200.0, 80.0, "Authorize card", "#ffffff", "#005ed0", |n| { n.style.radius = 8.0; n.style.font_size = 11.5; });

    b.connector(&start, &received, Routing::Straight, "order placed");
    b.connector(&received, &receive, Routing::Straight, "");
    b.connector(&receive, &stock, Routing::Straight, "");
    b.connector(&stock, &reserve, Routing::Elbow, "Yes");
    b.connector(&stock, &backorder, Routing::Elbow, "No");
    b.connector(&reserve, &split, Routing::Elbow, "");
    b.connector(&backorder, &split, Routing::Elbow, "");
    b.connector(&split, &charge, Routing::Elbow, "");
    b.connector(&split, &confirm, Routing::Elbow, "");
    b.connector(&charge, &end, Routing::Straight, "");
    b.connector(&confirm, &end, Routing::Elbow, "");
    b.styled_connector(&charge, &external, Routing::Elbow, "authorize (message)", "#5d646f", 1.2, Arrow::None, Arrow::Open);
}

// ---------------------------------------------------------------------------
// Data flow diagrams
// ---------------------------------------------------------------------------

fn build_dfd_level_0(b: &mut ExtraBuild) {
    b.header(
        "DATA FLOW DIAGRAM · LEVEL 0",
        "Order system context",
        "The whole system as one process, with the external entities that exchange data with it.",
    );

    let system = b.styled("dfd_process", 440.0, 270.0, 200.0, 200.0, "Order\nsystem", LAVENDER, "#4f4fe0", |n| { n.style.radius = 999.0; n.style.font_size = 14.0; n.style.bold = true; n.style.stroke_width = 2.0; });
    let customer = b.styled("dfd_external_entity", 70.0, 180.0, 170.0, 80.0, "Customer", SKY, "#005ed0", |n| n.style.radius = 4.0);
    let warehouse = b.styled("dfd_external_entity", 820.0, 180.0, 170.0, 80.0, "Warehouse", TEAL, "#00736a", |n| n.style.radius = 4.0);
    let payments = b.styled("dfd_external_entity", 70.0, 440.0, 170.0, 80.0, "Payments", YELLOW, "#ab4200", |n| n.style.radius = 4.0);
    let support = b.styled("dfd_external_entity", 820.0, 440.0, 170.0, 80.0, "Support", PINK, "#bd008d", |n| n.style.radius = 4.0);

    b.connector(&customer, &system, Routing::Straight, "order request");
    b.connector(&system, &customer, Routing::Straight, "order status");
    b.connector(&system, &warehouse, Routing::Straight, "pick + ship");
    b.connector(&warehouse, &system, Routing::Straight, "dispatch");
    b.connector(&system, &payments, Routing::Straight, "charge");
    b.connector(&payments, &system, Routing::Straight, "auth result");
    b.dashed_connector(&system, &support, Routing::Straight, "case data");

    b.panel(300.0, 560.0, 520.0, 120.0, "#fafbfc", BORDER);
    b.bold("Level 0 rules", 320.0, 574.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "Show one process, every external entity and the named flows between them. Do not show data stores at this level; decompose them on level 1.",
        320.0,
        606.0,
        480.0,
        60.0,
        12.0,
        MUTED,
    );
}

fn build_dfd_level_1(b: &mut ExtraBuild) {
    b.header(
        "DATA FLOW DIAGRAM · LEVEL 1",
        "Order system",
        "The context process decomposed into validation, payment and fulfilment, with the stores they read and write.",
    );

    let customer = b.styled("dfd_external_entity", 60.0, 265.0, 170.0, 80.0, "Customer", SKY, "#005ed0", |n| n.style.radius = 4.0);
    let validate = b.styled("dfd_process", 300.0, 240.0, 130.0, 130.0, "Validate\norder", LAVENDER, "#4f4fe0", |n| n.style.radius = 999.0);
    let charge = b.styled("dfd_process", 520.0, 240.0, 130.0, 130.0, "Charge\ncard", YELLOW, "#ab4200", |n| n.style.radius = 999.0);
    let payments = b.styled("dfd_data_store", 740.0, 265.0, 190.0, 70.0, "Payments", TEAL, "#00736a", |n| n.style.radius = 2.0);
    let orders = b.styled("dfd_data_store", 300.0, 455.0, 190.0, 70.0, "Orders", SKY, "#005ed0", |n| n.style.radius = 2.0);
    let fulfil = b.styled("dfd_process", 520.0, 415.0, 130.0, 130.0, "Fulfil\norder", LIME, "#00730a", |n| n.style.radius = 999.0);
    let warehouse = b.styled("dfd_external_entity", 740.0, 440.0, 170.0, 80.0, "Warehouse", PINK, "#bd008d", |n| n.style.radius = 4.0);
    let inventory = b.styled("dfd_data_store", 940.0, 445.0, 170.0, 70.0, "Inventory", "#ffffff", BORDER, |n| n.style.radius = 2.0);

    b.connector(&customer, &validate, Routing::Straight, "order request");
    b.connector(&validate, &charge, Routing::Straight, "valid order");
    b.connector(&charge, &payments, Routing::Straight, "payment record");
    b.connector(&validate, &orders, Routing::Elbow, "save order");
    b.dashed_connector(&payments, &fulfil, Routing::Elbow, "payment status");
    b.connector(&charge, &fulfil, Routing::Elbow, "paid order");
    b.connector(&orders, &fulfil, Routing::Elbow, "pick list");
    b.connector(&fulfil, &warehouse, Routing::Straight, "shipment");
    b.connector(&fulfil, &inventory, Routing::Elbow, "stock update");

    b.panel(60.0, 600.0, 620.0, 120.0, "#fff9ed", "#ffca73");
    b.bold("Read it like a map", 80.0, 614.0, 300.0, 22.0, 14.0, INK);
    b.text(
        "Squares are people or systems, circles are processes, open boxes are stores. Name every flow with the data it carries.",
        80.0,
        642.0,
        580.0,
        64.0,
        12.0,
        MUTED,
    );
}

fn build_dfd_level_2(b: &mut ExtraBuild) {
    b.header(
        "DATA FLOW DIAGRAM · LEVEL 2",
        "Validate order",
        "The validation process decomposed into customer, stock and order-creation sub-processes.",
    );

    let customer = b.styled("dfd_external_entity", 60.0, 300.0, 170.0, 80.0, "Customer", SKY, "#005ed0", |n| n.style.radius = 4.0);
    let check_customer = b.styled("dfd_process", 280.0, 170.0, 130.0, 130.0, "Check\ncustomer", LAVENDER, "#4f4fe0", |n| n.style.radius = 999.0);
    let check_stock = b.styled("dfd_process", 280.0, 400.0, 130.0, 130.0, "Check\nstock", TEAL, "#00736a", |n| n.style.radius = 999.0);
    let customers = b.styled("dfd_data_store", 500.0, 200.0, 190.0, 70.0, "Customers", "#ffffff", BORDER, |n| n.style.radius = 2.0);
    let inventory = b.styled("dfd_data_store", 500.0, 430.0, 190.0, 70.0, "Inventory", "#ffffff", BORDER, |n| n.style.radius = 2.0);
    let create = b.styled("dfd_process", 760.0, 300.0, 130.0, 130.0, "Create\norder", YELLOW, "#ab4200", |n| n.style.radius = 999.0);
    let orders = b.styled("dfd_data_store", 960.0, 330.0, 190.0, 70.0, "Orders", LIME, "#00730a", |n| n.style.radius = 2.0);

    b.connector(&customer, &check_customer, Routing::Elbow, "customer id");
    b.connector(&customer, &check_stock, Routing::Elbow, "sku + qty");
    b.connector(&check_customer, &customers, Routing::Straight, "lookup");
    b.connector(&check_stock, &inventory, Routing::Straight, "stock level");
    b.connector(&check_customer, &create, Routing::Elbow, "valid");
    b.connector(&check_stock, &create, Routing::Elbow, "available");
    b.connector(&create, &orders, Routing::Straight, "new order");
}

// ---------------------------------------------------------------------------
// Entity relationship diagram
// ---------------------------------------------------------------------------

fn build_erd_bookstore(b: &mut ExtraBuild) {
    b.header(
        "ENTITY RELATIONSHIP DIAGRAM",
        "Bookstore schema",
        "Entities, primary keys and cardinalities for a small bookstore.",
    );

    let customer = b.uml_box("er_entity", "Customer", "id  ·  email\nname  ·  joined_at", 40.0, 160.0, 210.0, 120.0, "#ffffff", "#3a414a");
    let order = b.uml_box("er_entity", "Order", "id  ·  customer_id\nplaced_at  ·  total\nstatus", 400.0, 160.0, 210.0, 130.0, LAVENDER, "#4f4fe0");
    let line = b.uml_box("er_entity", "OrderLine", "id  ·  order_id\nbook_id  ·  qty\nprice", 700.0, 160.0, 210.0, 130.0, TEAL, "#00736a");
    let book = b.uml_box("er_entity", "Book", "isbn  ·  title\nprice  ·  author_id", 700.0, 400.0, 210.0, 130.0, YELLOW, "#ab4200");
    let author = b.uml_box("er_entity", "Author", "id  ·  name\nbio  ·  country", 400.0, 400.0, 210.0, 120.0, "#ffffff", "#3a414a");
    let places = b.uml_box("er_relationship", "places", "", 255.0, 180.0, 130.0, 90.0, "#fafbfc", "#a9afb8");

    b.styled_connector(&customer, &places, Routing::Straight, "1", "#5d646f", 1.2, Arrow::None, Arrow::None);
    b.styled_connector(&places, &order, Routing::Straight, "N", "#5d646f", 1.2, Arrow::None, Arrow::None);
    b.styled_connector(&order, &line, Routing::Straight, "1..*", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.styled_connector(&line, &book, Routing::Straight, "N..1", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.styled_connector(&book, &author, Routing::Straight, "N..1", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.sticky("Reviews are a separate aggregate.", 960.0, 210.0, 160.0, 100.0, PINK);
}

// ---------------------------------------------------------------------------
// UML class
// ---------------------------------------------------------------------------

fn build_uml_class_model(b: &mut ExtraBuild) {
    b.header(
        "UML CLASS DIAGRAM",
        "Order domain",
        "Classes, attributes, operations and the associations that hold the checkout model together.",
    );

    let customer = b.uml_box("uml_class", "Customer", "+ id: UUID\n+ email: String\n+ placeOrder()", 60.0, 150.0, 230.0, 140.0, "#ffffff", "#3a414a");
    let order = b.uml_box("uml_class", "Order", "+ id: UUID\n+ total: Money\n+ submit()\n+ cancel()", 390.0, 150.0, 230.0, 140.0, LAVENDER, "#4f4fe0");
    let line = b.uml_box("uml_class", "OrderLine", "+ sku: String\n+ qty: Int\n+ price: Money", 720.0, 150.0, 220.0, 140.0, TEAL, "#00736a");
    let payment = b.uml_box("uml_class", "Payment", "+ method: Method\n+ status: Status\n+ capture()", 390.0, 390.0, 230.0, 130.0, YELLOW, "#ab4200");
    let product = b.uml_box("uml_class", "Product", "+ sku: String\n+ title: String\n+ price: Money", 720.0, 390.0, 220.0, 130.0, "#ffffff", "#3a414a");
    let payable = b.uml_box("uml_interface", "Payable", "+ capture(): Receipt", 60.0, 390.0, 220.0, 110.0, SKY, "#005ed0");

    b.styled_connector(&customer, &order, Routing::Straight, "places 1..*", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.styled_connector(&order, &line, Routing::Straight, "contains 1..*", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.styled_connector(&order, &payment, Routing::Elbow, "paid by", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.styled_connector(&line, &product, Routing::Straight, "refers to", "#5d646f", 1.2, Arrow::None, Arrow::Open);
    b.dashed_connector(&payment, &payable, Routing::Elbow, "implements");
    b.sticky("Do we need a Guest customer type?", 70.0, 540.0, 170.0, 100.0, PINK);
}

// ---------------------------------------------------------------------------
// UML sequence
// ---------------------------------------------------------------------------

fn build_sequence_diagram(b: &mut ExtraBuild) {
    b.header(
        "UML SEQUENCE DIAGRAM",
        "Checkout sequence",
        "Actors, lifelines and activation bars. Solid arrows are calls; dashed arrows are returns.",
    );

    let actors = [
        ("Customer", SKY, "#005ed0"),
        ("Web app", LAVENDER, "#4f4fe0"),
        ("Orders API", TEAL, "#00736a"),
        ("Payments", YELLOW, "#ab4200"),
    ];
    let mut centers = Vec::new();
    for (i, (name, fill, stroke)) in actors.iter().enumerate() {
        let x = 60.0 + i as f64 * 220.0;
        b.styled("seq_actor", x, 140.0, 160.0, 64.0, name, fill, stroke, |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 12.5;
            n.style.stroke_width = 1.3;
        });
        centers.push(x + 80.0);
    }
    for center in &centers {
        b.styled("seq_lifeline", center - 4.0, 220.0, 8.0, 420.0, "", "#dfe3e8", "#00000000", |n| n.style.stroke_width = 0.0);
    }
    b.styled("uml_activation", centers[1] - 6.0, 300.0, 12.0, 150.0, "", LAVENDER, "#4f4fe0", |n| n.style.stroke_width = 1.0);
    b.styled("uml_activation", centers[2] - 6.0, 360.0, 12.0, 180.0, "", TEAL, "#00736a", |n| n.style.stroke_width = 1.0);

    let messages = [
        (0usize, 1usize, 270.0, "browse menu", false, false),
        (1, 2, 310.0, "create order", false, false),
        (2, 3, 350.0, "authorize (async)", false, true),
        (3, 2, 390.0, "approved (return)", true, true),
        (2, 1, 430.0, "order confirmed (return)", true, true),
        (1, 0, 470.0, "confirmation (return)", true, true),
        (0, 1, 510.0, "track order", false, false),
    ];
    for (from, to, y, label, is_return, is_async) in messages {
        b.point_connector(
            (centers[from], y),
            (centers[to], y),
            label,
            "#5d646f",
            1.4,
            if is_return { DashStyle::Dashed } else { DashStyle::Solid },
            Arrow::None,
            if is_async { Arrow::Open } else { Arrow::Triangle },
        );
    }

    b.label("time ↓", 940.0, 240.0, 80.0, 11.0, MUTED);
    b.panel(40.0, 680.0, 520.0, 110.0, "#fafbfc", BORDER);
    b.bold("Reading the sequence", 60.0, 694.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "Time runs down the page. Activation bars show when a participant owns the flow; asynchronous calls use an open arrowhead.",
        60.0,
        726.0,
        480.0,
        50.0,
        12.0,
        MUTED,
    );
    b.sticky("Alt: card declined.\nReturn to checkout with a clear message.", 600.0, 680.0, 190.0, 120.0, PINK);
}

// ---------------------------------------------------------------------------
// UML activity
// ---------------------------------------------------------------------------

fn build_uml_activity_approval(b: &mut ExtraBuild) {
    b.header(
        "UML ACTIVITY DIAGRAM",
        "Expense approval",
        "Two swimlanes, a decision, and a fork/join pair for the checks that run in parallel.",
    );

    b.styled("swimlane", 40.0, 240.0, 1040.0, 140.0, "Employee", "#fafbfc", BORDER, |n| {
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.0;
    });
    b.styled("swimlane", 40.0, 400.0, 1040.0, 250.0, "Finance", "#f7fbff", BORDER, |n| {
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.0;
    });

    let initial = b.styled("uml_initial_node", 60.0, 290.0, 48.0, 48.0, "", INK, "#282c33", |n| n.style.radius = 999.0);
    let submit = b.styled("uml_action", 140.0, 278.0, 160.0, 64.0, "Submit expense", "#ffffff", "#3a414a", |n| n.style.radius = 10.0);
    let decision = b.styled("decision", 340.0, 270.0, 80.0, 80.0, "Under\n$500?", YELLOW, "#ab4200", |n| n.style.font_size = 11.0);
    let auto = b.styled("uml_action", 480.0, 278.0, 170.0, 64.0, "Auto-approve", LIME, "#00730a", |n| n.style.radius = 10.0);
    let fork = b.styled("uml_fork", 480.0, 430.0, 240.0, 10.0, "", INK, "#282c33", |n| { n.style.radius = 4.0; n.style.fill = Fill::solid(INK); });
    let receipt = b.styled("uml_action", 480.0, 470.0, 180.0, 60.0, "Check receipt", SKY, "#005ed0", |n| n.style.radius = 10.0);
    let policy = b.styled("uml_action", 700.0, 470.0, 180.0, 60.0, "Check policy", TEAL, "#00736a", |n| n.style.radius = 10.0);
    let join = b.styled("uml_join", 700.0, 570.0, 240.0, 10.0, "", INK, "#282c33", |n| { n.style.radius = 4.0; n.style.fill = Fill::solid(INK); });
    let final_node = b.styled("uml_final_node", 860.0, 530.0, 56.0, 56.0, "", "#ffffff", "#282c33", |n| { n.style.radius = 999.0; n.style.stroke_width = 2.0; });

    b.connector(&initial, &submit, Routing::Straight, "");
    b.connector(&submit, &decision, Routing::Straight, "");
    b.connector(&decision, &auto, Routing::Elbow, "Yes");
    b.connector(&auto, &final_node, Routing::Elbow, "");
    b.connector(&decision, &fork, Routing::Elbow, "No");
    b.connector(&fork, &receipt, Routing::Elbow, "");
    b.connector(&fork, &policy, Routing::Elbow, "");
    b.connector(&receipt, &join, Routing::Elbow, "");
    b.connector(&policy, &join, Routing::Elbow, "");
    b.connector(&join, &final_node, Routing::Straight, "");

    b.panel(60.0, 670.0, 420.0, 90.0, "#fafbfc", BORDER);
    b.bold("Parallel checks", 80.0, 682.0, 300.0, 22.0, 14.0, INK);
    b.text(
        "Receipt and policy checks run at the same time; the join waits for both.",
        80.0,
        712.0,
        380.0,
        36.0,
        12.0,
        MUTED,
    );
}

// ---------------------------------------------------------------------------
// UML use case
// ---------------------------------------------------------------------------

fn build_uml_use_case_library(b: &mut ExtraBuild) {
    b.header(
        "UML USE CASE DIAGRAM",
        "Library loans",
        "Two actors outside the system boundary and the use cases they can reach.",
    );

    b.styled("container", 200.0, 140.0, 780.0, 520.0, "", "#fafbfc", "#a9afb8", |n| {
        n.style.radius = 16.0;
        n.style.stroke_width = 1.2;
        n.style.stroke_dash = DashStyle::Dashed;
    });
    b.bold("Library system", 220.0, 154.0, 300.0, 22.0, 13.0, MUTED);

    let member = b.styled("uml_actor", 60.0, 200.0, 80.0, 130.0, "Member", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let librarian = b.styled("uml_actor", 60.0, 450.0, 80.0, 130.0, "Librarian", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);

    let search = b.styled("uml_use_case", 320.0, 190.0, 220.0, 70.0, "Search catalogue", SKY, "#005ed0", |n| n.style.font_size = 12.0);
    let borrow = b.styled("uml_use_case", 320.0, 290.0, 220.0, 70.0, "Borrow book", LAVENDER, "#4f4fe0", |n| n.style.font_size = 12.0);
    let return_book = b.styled("uml_use_case", 320.0, 390.0, 220.0, 70.0, "Return book", TEAL, "#00736a", |n| n.style.font_size = 12.0);
    let fine = b.styled("uml_use_case", 320.0, 490.0, 220.0, 70.0, "Pay fine", YELLOW, "#ab4200", |n| n.style.font_size = 12.0);
    let manage = b.styled("uml_use_case", 620.0, 290.0, 220.0, 70.0, "Manage inventory", PINK, "#bd008d", |n| n.style.font_size = 11.5);

    b.connector(&member, &search, Routing::Straight, "");
    b.connector(&member, &borrow, Routing::Straight, "");
    b.connector(&member, &return_book, Routing::Straight, "");
    b.connector(&member, &fine, Routing::Elbow, "");
    b.connector(&librarian, &manage, Routing::Elbow, "");
    b.connector(&librarian, &return_book, Routing::Elbow, "override");
}

// ---------------------------------------------------------------------------
// UML state machine
// ---------------------------------------------------------------------------

fn build_uml_state_order(b: &mut ExtraBuild) {
    b.header(
        "UML STATE MACHINE",
        "Order lifecycle",
        "States, events and guards from draft to delivered, including the cancellation paths.",
    );

    let initial = b.styled("uml_initial_node", 60.0, 300.0, 48.0, 48.0, "", INK, "#282c33", |n| n.style.radius = 999.0);
    let draft = b.styled("uml_state", 150.0, 270.0, 160.0, 80.0, "Draft", "#ffffff", "#3a414a", |n| n.style.radius = 12.0);
    let submitted = b.styled("uml_state", 370.0, 270.0, 160.0, 80.0, "Submitted", LAVENDER, "#4f4fe0", |n| n.style.radius = 12.0);
    let paid = b.styled("uml_state", 590.0, 160.0, 160.0, 80.0, "Paid", TEAL, "#00736a", |n| n.style.radius = 12.0);
    let shipped = b.styled("uml_state", 810.0, 270.0, 160.0, 80.0, "Shipped", SKY, "#005ed0", |n| n.style.radius = 12.0);
    let cancelled = b.styled("uml_state", 590.0, 400.0, 160.0, 80.0, "Cancelled", PINK, "#bd008d", |n| n.style.radius = 12.0);
    let final_node = b.styled("uml_final_node", 1030.0, 282.0, 56.0, 56.0, "", "#ffffff", "#282c33", |n| { n.style.radius = 999.0; n.style.stroke_width = 2.0; });

    b.connector(&initial, &draft, Routing::Straight, "");
    b.connector(&draft, &submitted, Routing::Straight, "submit");
    b.connector(&submitted, &paid, Routing::Elbow, "payment captured");
    b.connector(&paid, &shipped, Routing::Elbow, "ship");
    b.connector(&submitted, &cancelled, Routing::Elbow, "cancel");
    b.connector(&paid, &cancelled, Routing::Straight, "refund");
    b.connector(&shipped, &final_node, Routing::Straight, "delivered");
    b.dashed_connector(&cancelled, &final_node, Routing::Elbow, "closed");

    b.sticky("Guard: cancellation after shipping needs a return.", 590.0, 540.0, 220.0, 100.0, YELLOW);
}

// ---------------------------------------------------------------------------
// UML component
// ---------------------------------------------------------------------------

fn build_uml_component_platform(b: &mut ExtraBuild) {
    b.header(
        "UML COMPONENT DIAGRAM",
        "Publishing platform",
        "Components, the interface they expose and the dependencies behind the API gateway.",
    );

    let interface = b.styled("uml_interface", 300.0, 120.0, 180.0, 90.0, "Content API\n<<interface>>", SKY, "#005ed0", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 11.0;
    });
    let web = b.styled("uml_component", 60.0, 260.0, 180.0, 80.0, "Web UI", "#ffffff", "#3a414a", |n| n.style.font_size = 12.0);
    let gateway = b.styled("uml_component", 300.0, 260.0, 180.0, 80.0, "API Gateway", LAVENDER, "#4f4fe0", |n| n.style.font_size = 12.0);
    let article = b.styled("uml_component", 540.0, 140.0, 190.0, 80.0, "Article Service", TEAL, "#00736a", |n| n.style.font_size = 12.0);
    let media = b.styled("uml_component", 540.0, 260.0, 190.0, 80.0, "Media Service", YELLOW, "#ab4200", |n| n.style.font_size = 12.0);
    let search = b.styled("uml_component", 540.0, 380.0, 190.0, 80.0, "Search Service", LIME, "#00730a", |n| n.style.font_size = 12.0);
    let bus = b.styled("uml_component", 800.0, 260.0, 180.0, 80.0, "Message Bus", ORANGE, "#ab4200", |n| n.style.font_size = 12.0);
    let db = b.styled("uml_component", 800.0, 420.0, 180.0, 80.0, "Content DB", PINK, "#bd008d", |n| n.style.font_size = 12.0);

    b.connector(&web, &gateway, Routing::Straight, "HTTPS");
    b.connector(&gateway, &article, Routing::Elbow, "");
    b.connector(&gateway, &media, Routing::Straight, "");
    b.connector(&gateway, &search, Routing::Elbow, "");
    b.connector(&article, &bus, Routing::Elbow, "publish");
    b.connector(&media, &bus, Routing::Elbow, "publish");
    b.connector(&search, &db, Routing::Straight, "index");
    b.dashed_connector(&gateway, &interface, Routing::Straight, "realizes");
}

// ---------------------------------------------------------------------------
// UML deployment
// ---------------------------------------------------------------------------

fn build_uml_deployment_prod(b: &mut ExtraBuild) {
    b.header(
        "UML DEPLOYMENT DIAGRAM",
        "Production deployment",
        "Edge, load balancer, two application nodes and the data services they talk to.",
    );

    let cdn = b.styled("cloud", 60.0, 300.0, 150.0, 90.0, "Edge CDN", SKY, "#005ed0", |n| n.style.radius = 10.0);
    let lb = b.styled("uml_deployment_node", 260.0, 290.0, 180.0, 110.0, "Load balancer\nnginx", "#ffffff", "#3a414a", |n| n.style.font_size = 11.5);
    let app1 = b.styled("uml_deployment_node", 500.0, 160.0, 210.0, 150.0, "app-01\n4 vCPU · 8 GB", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let app2 = b.styled("uml_deployment_node", 500.0, 360.0, 210.0, 150.0, "app-02\n4 vCPU · 8 GB", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let db = b.styled("uml_deployment_node", 780.0, 260.0, 210.0, 140.0, "db-primary\nPostgres 16", TEAL, "#00736a", |n| n.style.font_size = 11.5);
    let storage = b.styled("uml_deployment_node", 780.0, 450.0, 210.0, 120.0, "Object storage\nS3-compatible", YELLOW, "#ab4200", |n| n.style.font_size = 11.5);
    b.styled("uml_artifact", 530.0, 210.0, 150.0, 50.0, "api.jar", "#ffffff", "#4f4fe0", |n| n.style.font_size = 10.5);
    b.styled("uml_artifact", 530.0, 410.0, 150.0, 50.0, "api.jar", "#ffffff", "#4f4fe0", |n| n.style.font_size = 10.5);

    b.connector(&cdn, &lb, Routing::Straight, "HTTPS");
    b.connector(&lb, &app1, Routing::Elbow, "");
    b.connector(&lb, &app2, Routing::Elbow, "");
    b.connector(&app1, &db, Routing::Elbow, "5432");
    b.connector(&app2, &db, Routing::Elbow, "5432");
    b.connector(&app1, &storage, Routing::Elbow, "files");
    b.connector(&app2, &storage, Routing::Elbow, "files");
}

// ---------------------------------------------------------------------------
// UML package
// ---------------------------------------------------------------------------

fn build_uml_package_layers(b: &mut ExtraBuild) {
    b.header(
        "UML PACKAGE DIAGRAM",
        "Clean architecture packages",
        "Dependencies point inward: presentation and infrastructure depend on the domain, not the other way round.",
    );

    let presentation = b.uml_box("uml_package", "presentation", "controllers\nview models", 60.0, 180.0, 200.0, 120.0, SKY, "#005ed0");
    let application = b.uml_box("uml_package", "application", "use cases\nports", 320.0, 180.0, 200.0, 120.0, LAVENDER, "#4f4fe0");
    let domain = b.uml_box("uml_package", "domain", "entities\nvalue objects", 580.0, 180.0, 200.0, 120.0, TEAL, "#00736a");
    let infrastructure = b.uml_box("uml_package", "infrastructure", "repositories\nadapters", 320.0, 390.0, 200.0, 120.0, YELLOW, "#ab4200");
    let shared = b.uml_box("uml_package", "shared", "errors\nresult types", 580.0, 390.0, 200.0, 120.0, "#ffffff", "#a9afb8");

    b.dashed_connector(&presentation, &application, Routing::Straight, "calls");
    b.dashed_connector(&application, &domain, Routing::Straight, "uses");
    b.dashed_connector(&infrastructure, &domain, Routing::Straight, "implements ports");
    b.dashed_connector(&application, &infrastructure, Routing::Elbow, "through ports");
    b.dashed_connector(&domain, &shared, Routing::Elbow, "uses");
    b.sticky("A package cycle is a design smell.", 820.0, 300.0, 170.0, 100.0, PINK);
}

// ---------------------------------------------------------------------------
// UML object
// ---------------------------------------------------------------------------

fn build_uml_object_session(b: &mut ExtraBuild) {
    b.header(
        "UML OBJECT DIAGRAM",
        "Active checkout session",
        "Instances at one moment in time, with the links that connect them.",
    );

    let user = b.uml_box("uml_object", "maya : User", "id = u-1042\nrole = admin", 60.0, 180.0, 210.0, 110.0, SKY, "#005ed0");
    let session = b.uml_box("uml_object", "session : Session", "token = a8f2\ncreated = 09:42", 330.0, 180.0, 210.0, 110.0, LAVENDER, "#4f4fe0");
    let cart = b.uml_box("uml_object", "cart : Cart", "items = 3\ntotal = 84.00", 600.0, 180.0, 210.0, 110.0, TEAL, "#00736a");
    let order = b.uml_box("uml_object", "order : Order", "status = submitted\ntotal = 84.00", 600.0, 390.0, 210.0, 110.0, YELLOW, "#ab4200");
    let payment = b.uml_box("uml_object", "payment : Payment", "method = card\nstatus = approved", 330.0, 390.0, 210.0, 110.0, PINK, "#bd008d");

    b.connector(&user, &session, Routing::Straight, "owns");
    b.connector(&session, &cart, Routing::Straight, "has");
    b.connector(&cart, &order, Routing::Straight, "becomes");
    b.connector(&order, &payment, Routing::Straight, "paid by");
    b.connector(&session, &payment, Routing::Elbow, "authorised");
    b.sticky("Snapshot at 10:04; cart and order coexist during checkout.", 850.0, 300.0, 190.0, 100.0, YELLOW);
}

// ---------------------------------------------------------------------------
// C4 model
// ---------------------------------------------------------------------------

fn build_c4_context(b: &mut ExtraBuild) {
    b.header(
        "C4 MODEL · SYSTEM CONTEXT",
        "ChartCraft",
        "The people who use the product and the external systems it depends on.",
    );

    let customer = b.styled("c4_person", 60.0, 250.0, 180.0, 110.0, "Maya\nProduct lead", ORANGE, "#ab4200", |n| { n.style.radius = 12.0; n.style.font_size = 12.0; n.style.bold = true; });
    let admin = b.styled("c4_person", 60.0, 430.0, 180.0, 110.0, "Sam\nWorkspace admin", SKY, "#005ed0", |n| { n.style.radius = 12.0; n.style.font_size = 12.0; n.style.bold = true; });
    let system = b.styled("c4_system", 360.0, 280.0, 260.0, 150.0, "ChartCraft\nCollaborative diagramming", LAVENDER, "#4f4fe0", |n| { n.style.radius = 14.0; n.style.font_size = 13.0; n.style.bold = true; });

    let identity = b.styled("c4_system", 760.0, 160.0, 220.0, 120.0, "Identity provider\nOIDC / SSO", "#fafbfc", "#5d646f", |n| n.style.radius = 12.0);
    let payments = b.styled("c4_system", 760.0, 320.0, 220.0, 120.0, "Payments\nStripe", "#fafbfc", "#5d646f", |n| n.style.radius = 12.0);
    let email = b.styled("c4_system", 760.0, 480.0, 220.0, 120.0, "Email\nPostmark", "#fafbfc", "#5d646f", |n| n.style.radius = 12.0);

    b.connector(&customer, &system, Routing::Straight, "uses");
    b.connector(&admin, &system, Routing::Straight, "administers");
    b.connector(&system, &identity, Routing::Elbow, "OIDC");
    b.connector(&system, &payments, Routing::Straight, "billing");
    b.connector(&system, &email, Routing::Elbow, "notifications");

    b.panel(60.0, 610.0, 560.0, 110.0, "#fafbfc", BORDER);
    b.bold("Context view", 80.0, 624.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "One box for the system, one box per person and external dependency. Protocols belong on the relationship, not in a separate diagram.",
        80.0,
        656.0,
        520.0,
        50.0,
        12.0,
        MUTED,
    );
}

fn build_c4_model(b: &mut ExtraBuild) {
    b.header(
        "C4 MODEL · CONTAINER VIEW",
        "ChartCraft platform",
        "People, deployable containers, key components and the external systems they depend on.",
    );

    b.styled("container", 280.0, 150.0, 780.0, 540.0, "", "#f7fbff", "#3a414a", |n| {
        n.style.radius = 16.0;
        n.style.stroke_width = 1.2;
        n.style.stroke_dash = DashStyle::Dashed;
    });
    b.bold("ChartCraft platform · system boundary", 300.0, 164.0, 420.0, 22.0, 13.0, MUTED);

    let person = b.styled("c4_person", 60.0, 300.0, 170.0, 110.0, "Maya\nOps lead", ORANGE, "#ab4200", |n| { n.style.radius = 12.0; n.style.font_size = 12.0; n.style.bold = true; });
    let web = b.styled("c4_container", 320.0, 230.0, 190.0, 100.0, "Web app\nReact SPA", LAVENDER, "#4f4fe0", |n| n.style.radius = 8.0);
    let api = b.styled("c4_container", 560.0, 230.0, 190.0, 100.0, "API\nRust service", TEAL, "#00736a", |n| n.style.radius = 8.0);
    let worker = b.styled("c4_container", 800.0, 230.0, 190.0, 100.0, "Worker\nAsync jobs", LIME, "#00730a", |n| n.style.radius = 8.0);
    let db = b.styled("c4_container", 560.0, 420.0, 190.0, 100.0, "Database\nPostgres", YELLOW, "#ab4200", |n| n.style.radius = 8.0);
    let storage = b.styled("c4_container", 320.0, 420.0, 190.0, 100.0, "Object storage\nBoard files", SKY, "#005ed0", |n| n.style.radius = 8.0);
    let cache = b.styled("c4_container", 800.0, 420.0, 190.0, 100.0, "Cache\nRedis", PINK, "#bd008d", |n| n.style.radius = 8.0);
    let identity = b.styled("c4_system", 1120.0, 210.0, 200.0, 120.0, "Identity\nprovider", "#fafbfc", "#5d646f", |n| n.style.radius = 12.0);
    let payments = b.styled("c4_system", 1120.0, 400.0, 200.0, 120.0, "Payments\nStripe", "#fafbfc", "#5d646f", |n| n.style.radius = 12.0);

    b.connector(&person, &web, Routing::Straight, "HTTPS");
    b.connector(&web, &api, Routing::Straight, "JSON/HTTPS");
    b.connector(&api, &db, Routing::Straight, "SQL");
    b.connector(&api, &worker, Routing::Elbow, "queue");
    b.connector(&api, &cache, Routing::Elbow, "cache reads");
    b.connector(&worker, &storage, Routing::Elbow, "files");
    b.connector(&api, &identity, Routing::Elbow, "OIDC");
    b.connector(&worker, &payments, Routing::Elbow, "charge");

    b.panel(40.0, 740.0, 520.0, 100.0, "#fafbfc", BORDER);
    b.bold("Container view", 60.0, 754.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "Containers are separately deployable units. Show the protocol on every arrow so the runtime story is unambiguous.",
        60.0,
        786.0,
        480.0,
        40.0,
        12.0,
        MUTED,
    );
}

fn build_c4_component(b: &mut ExtraBuild) {
    b.header(
        "C4 MODEL · COMPONENT VIEW",
        "API container",
        "The components inside the API, their responsibilities and the stores they own.",
    );

    b.styled("container", 220.0, 150.0, 720.0, 500.0, "", "#f7fbff", "#3a414a", |n| {
        n.style.radius = 16.0;
        n.style.stroke_width = 1.2;
        n.style.stroke_dash = DashStyle::Dashed;
    });
    b.bold("API container", 240.0, 164.0, 300.0, 22.0, 13.0, MUTED);

    let router = b.styled("c4_component", 260.0, 220.0, 180.0, 80.0, "Router\nHTTP + auth", LAVENDER, "#4f4fe0", |n| n.style.radius = 8.0);
    let auth = b.styled("c4_component", 260.0, 340.0, 180.0, 80.0, "Auth\nsessions + SSO", SKY, "#005ed0", |n| n.style.radius = 8.0);
    let orders = b.styled("c4_component", 500.0, 220.0, 180.0, 80.0, "Orders\ncommand handler", TEAL, "#00736a", |n| n.style.radius = 8.0);
    let billing = b.styled("c4_component", 500.0, 340.0, 180.0, 80.0, "Billing\ninvoices", YELLOW, "#ab4200", |n| n.style.radius = 8.0);
    let events = b.styled("c4_component", 740.0, 220.0, 180.0, 80.0, "Events\npublisher", LIME, "#00730a", |n| n.style.radius = 8.0);
    let search = b.styled("c4_component", 740.0, 340.0, 180.0, 80.0, "Search\nquery service", PINK, "#bd008d", |n| n.style.radius = 8.0);
    let db = b.styled("c4_container", 300.0, 480.0, 180.0, 90.0, "Orders DB\nPostgres", "#ffffff", "#4f4fe0", |n| n.style.radius = 8.0);
    let queue = b.styled("c4_container", 520.0, 480.0, 180.0, 90.0, "Event bus\nNATS", "#ffffff", "#00730a", |n| n.style.radius = 8.0);
    let index = b.styled("c4_container", 740.0, 480.0, 180.0, 90.0, "Search index\nOpenSearch", "#ffffff", "#bd008d", |n| n.style.radius = 8.0);

    b.connector(&router, &auth, Routing::Straight, "verify");
    b.connector(&router, &orders, Routing::Straight, "");
    b.connector(&router, &billing, Routing::Elbow, "");
    b.connector(&orders, &db, Routing::Straight, "SQL");
    b.connector(&orders, &events, Routing::Straight, "emit");
    b.connector(&billing, &queue, Routing::Straight, "publish");
    b.connector(&events, &queue, Routing::Elbow, "");
    b.connector(&search, &index, Routing::Straight, "query");
}

// ---------------------------------------------------------------------------
// Network topology and rack
// ---------------------------------------------------------------------------

fn build_network_topology(b: &mut ExtraBuild) {
    b.header(
        "NETWORK TOPOLOGY",
        "Office + cloud",
        "Internet edge, office LAN and the small set of services the team depends on.",
    );

    let internet = b.styled("cloud", 60.0, 280.0, 150.0, 90.0, "Internet", SKY, "#005ed0", |n| n.style.radius = 10.0);
    let firewall = b.styled("net_firewall", 260.0, 280.0, 150.0, 100.0, "Firewall", YELLOW, "#ab4200", |n| n.style.stroke_width = 1.4);
    let router = b.styled("net_router", 460.0, 290.0, 140.0, 80.0, "Core router", "#ffffff", "#3a414a", |n| n.style.stroke_width = 1.4);
    let switch = b.styled("net_switch", 650.0, 290.0, 150.0, 70.0, "LAN switch", TEAL, "#00736a", |n| n.style.stroke_width = 1.4);
    let server = b.styled("net_server", 860.0, 180.0, 110.0, 140.0, "App server", LAVENDER, "#4f4fe0", |n| n.style.stroke_width = 1.4);
    let db = b.styled("net_database", 860.0, 380.0, 110.0, 120.0, "Database", PINK, "#bd008d", |n| n.style.stroke_width = 1.4);
    let lb = b.styled("net_load_balancer", 650.0, 430.0, 160.0, 80.0, "Load balancer", ORANGE, "#ab4200", |n| n.style.stroke_width = 1.4);
    let user = b.styled("net_user", 1060.0, 290.0, 100.0, 120.0, "Office user", "#ffffff", "#3a414a", |n| n.style.stroke_width = 1.4);

    b.connector(&internet, &firewall, Routing::Straight, "WAN");
    b.connector(&firewall, &router, Routing::Straight, "filtered");
    b.connector(&router, &switch, Routing::Straight, "LAN");
    b.connector(&switch, &server, Routing::Elbow, "1 Gb");
    b.connector(&switch, &db, Routing::Elbow, "1 Gb");
    b.connector(&switch, &lb, Routing::Elbow, "");
    b.connector(&switch, &user, Routing::Straight, "access");
}

fn build_rack_diagram(b: &mut ExtraBuild) {
    b.header(
        "RACK DIAGRAM",
        "Server room · Rack A and B",
        "Physical layout for two 42U racks, from patch panel to compute and power.",
    );

    b.styled("net_rack", 100.0, 150.0, 300.0, 600.0, "Rack A · network", "#fafbfc", "#3a414a", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.5;
    });
    b.styled("net_rack", 460.0, 150.0, 300.0, 600.0, "Rack B · compute", "#fafbfc", "#3a414a", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.5;
    });

    let patch_a = b.styled("net_patch_panel", 140.0, 210.0, 220.0, 40.0, "Patch panel · 24 port", "#ffffff", "#a9afb8", |n| n.style.font_size = 10.5);
    let switch_a = b.styled("net_switch", 140.0, 270.0, 220.0, 50.0, "Switch · 48 port", SKY, "#005ed0", |n| n.style.font_size = 11.0);
    let server_a1 = b.styled("net_server", 140.0, 340.0, 220.0, 90.0, "app-01", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let server_a2 = b.styled("net_server", 140.0, 450.0, 220.0, 90.0, "app-02", LAVENDER, "#4f4fe0", |n| n.style.font_size = 11.5);
    let pdu_a = b.styled("net_pdu", 140.0, 560.0, 220.0, 70.0, "PDU · 30A", YELLOW, "#ab4200", |n| n.style.font_size = 11.0);

    let patch_b = b.styled("net_patch_panel", 500.0, 210.0, 220.0, 40.0, "Patch panel · 24 port", "#ffffff", "#a9afb8", |n| n.style.font_size = 10.5);
    let switch_b = b.styled("net_switch", 500.0, 270.0, 220.0, 50.0, "Switch · 24 port", TEAL, "#00736a", |n| n.style.font_size = 11.0);
    let firewall_b = b.styled("net_firewall", 500.0, 340.0, 220.0, 90.0, "Edge firewall", PINK, "#bd008d", |n| n.style.font_size = 11.5);
    let server_b = b.styled("net_server", 500.0, 450.0, 220.0, 90.0, "db-primary", ORANGE, "#ab4200", |n| n.style.font_size = 11.5);
    let pdu_b = b.styled("net_pdu", 500.0, 560.0, 220.0, 70.0, "PDU · 30A", YELLOW, "#ab4200", |n| n.style.font_size = 11.0);

    b.connector(&patch_a, &switch_a, Routing::Straight, "");
    b.connector(&switch_a, &server_a1, Routing::Straight, "");
    b.connector(&server_a1, &server_a2, Routing::Straight, "");
    b.connector(&switch_a, &switch_b, Routing::Elbow, "trunk");
    b.connector(&patch_b, &switch_b, Routing::Straight, "");
    b.connector(&switch_b, &firewall_b, Routing::Straight, "");
    b.connector(&firewall_b, &server_b, Routing::Straight, "");
    b.connector(&pdu_a, &pdu_b, Routing::Elbow, "power");
}

// ---------------------------------------------------------------------------
// Cloud architecture
// ---------------------------------------------------------------------------

fn build_cloud_architecture(b: &mut ExtraBuild) {
    b.header(
        "CLOUD ARCHITECTURE",
        "Provider-neutral reference",
        "A public edge, a private region and VPC, and managed data services. Swap icons without changing the topology.",
    );

    let users = b.styled("net_user", 60.0, 300.0, 90.0, 110.0, "Customers", "#ffffff", "#3a414a", |n| n.style.stroke_width = 1.5);
    let cdn = b.styled("cloud_cdn", 190.0, 290.0, 140.0, 100.0, "Global\nCDN", SKY, "#005ed0", |n| n.style.radius = 10.0);
    let waf = b.styled("cloud_security", 360.0, 290.0, 140.0, 100.0, "WAF + IAM", PINK, "#bd008d", |n| n.style.radius = 10.0);

    b.styled("cloud_region", 520.0, 150.0, 740.0, 560.0, "Region · eu-west-1", "#f7fbff", "#3a414a", |n| {
        n.style.radius = 18.0;
        n.style.stroke_width = 1.2;
        n.style.stroke_dash = DashStyle::Dashed;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.font_size = 12.0;
        n.style.bold = true;
        n.style.text_color = MUTED.into();
    });
    b.styled("cloud_network", 550.0, 210.0, 680.0, 470.0, "VPC · 10.0.0.0/16", "#ffffff", "#005ed0", |n| {
        n.style.radius = 14.0;
        n.style.stroke_width = 1.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.font_size = 11.5;
        n.style.text_color = MUTED.into();
    });

    let lb = b.styled("cloud_load_balancer", 580.0, 280.0, 160.0, 90.0, "Load\nbalancer", LAVENDER, "#4f4fe0", |n| n.style.radius = 8.0);
    let api = b.styled("cloud_compute", 800.0, 230.0, 160.0, 90.0, "API service\n2 replicas", "#ffffff", "#4f4fe0", |n| n.style.radius = 8.0);
    let worker = b.styled("cloud_container", 800.0, 350.0, 160.0, 90.0, "Worker\ncontainer", LIME, "#00730a", |n| n.style.radius = 8.0);
    let serverless = b.styled("cloud_serverless", 800.0, 470.0, 160.0, 90.0, "Image resize\nserverless", YELLOW, "#ab4200", |n| n.style.radius = 8.0);
    let queue = b.styled("cloud_queue", 1030.0, 350.0, 150.0, 80.0, "Events\nqueue", ORANGE, "#ab4200", |n| n.style.radius = 8.0);
    let db = b.styled("cloud_database", 1030.0, 470.0, 150.0, 100.0, "Orders\ndatabase", TEAL, "#00736a", |n| n.style.radius = 8.0);
    let storage = b.styled("cloud_storage", 580.0, 470.0, 160.0, 100.0, "Object\nstorage", SKY, "#005ed0", |n| n.style.radius = 8.0);

    b.connector(&users, &cdn, Routing::Straight, "HTTPS");
    b.connector(&cdn, &waf, Routing::Straight, "TLS");
    b.connector(&waf, &lb, Routing::Straight, "filtered");
    b.connector(&lb, &api, Routing::Straight, "HTTP");
    b.connector(&api, &queue, Routing::Elbow, "events");
    b.connector(&queue, &worker, Routing::Elbow, "jobs");
    b.connector(&queue, &serverless, Routing::Elbow, "thumbnails");
    b.connector(&api, &db, Routing::Elbow, "SQL");
    b.connector(&worker, &storage, Routing::Elbow, "objects");
    b.connector(&serverless, &storage, Routing::Straight, "put");

    b.panel(60.0, 640.0, 380.0, 120.0, "#fafbfc", BORDER);
    b.bold("Assumptions", 80.0, 654.0, 300.0, 24.0, 14.0, INK);
    b.text(
        "One region, three availability zones. The queue decouples writes from the API so traffic spikes do not block checkout.",
        80.0,
        686.0,
        340.0,
        50.0,
        12.0,
        MUTED,
    );
}

// ---------------------------------------------------------------------------
// Enterprise architecture / value stream
// ---------------------------------------------------------------------------

fn build_enterprise_value_stream(b: &mut ExtraBuild) {
    b.header(
        "ENTERPRISE ARCHITECTURE",
        "Value stream to capability",
        "Trace each value stream through capabilities, services, applications, data and the technology that runs it.",
    );

    for (y, h, fill) in [
        (150.0, 110.0, "#fafbfc"),
        (280.0, 110.0, "#f7fbff"),
        (410.0, 110.0, "#fafbfc"),
        (540.0, 100.0, "#f7fbff"),
        (670.0, 100.0, "#fafbfc"),
        (800.0, 110.0, "#f7fbff"),
    ] {
        b.band(40.0, y, 1240.0, h, fill);
    }

    for (label, y) in [
        ("VALUE STREAM", 166.0),
        ("CAPABILITIES", 296.0),
        ("SERVICES", 426.0),
        ("APPLICATIONS", 556.0),
        ("DATA", 686.0),
        ("TECHNOLOGY", 816.0),
    ] {
        b.label(label, 56.0, y, 130.0, 10.0, MUTED);
    }

    let mut streams = Vec::new();
    for (text, x, fill, stroke) in [
        ("Discover", 200.0, LAVENDER, "#4f4fe0"),
        ("Design", 470.0, TEAL, "#00736a"),
        ("Build", 740.0, YELLOW, "#ab4200"),
        ("Operate", 1010.0, PINK, "#bd008d"),
    ] {
        streams.push(b.styled("ea_value_stream", x, 175.0, 220.0, 60.0, text, fill, stroke, |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 14.0;
            n.style.stroke_width = 1.2;
        }));
    }

    let mut capabilities = Vec::new();
    for (text, x) in [
        ("Product strategy", 200.0),
        ("Experience design", 412.0),
        ("Platform engineering", 624.0),
        ("Reliability", 836.0),
        ("Security & governance", 1048.0),
    ] {
        capabilities.push(b.styled("ea_capability", x, 300.0, 190.0, 70.0, text, "#ffffff", "#005ed0", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 12.5;
            n.style.stroke_width = 1.2;
        }));
    }

    let mut services = Vec::new();
    for (text, x) in [
        ("Customer onboarding", 200.0),
        ("Order management", 520.0),
        ("Support operations", 840.0),
    ] {
        services.push(b.styled("ea_business_service", x, 430.0, 280.0, 60.0, text, "#ffffff", "#00736a", |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 12.5;
            n.style.stroke_width = 1.2;
        }));
    }

    let mut applications = Vec::new();
    for (text, x) in [
        ("CRM", 200.0),
        ("Design system", 460.0),
        ("API platform", 720.0),
        ("Observability", 980.0),
    ] {
        applications.push(b.styled("ea_application", x, 560.0, 220.0, 55.0, text, "#ffffff", "#4f4fe0", |n| {
            n.style.radius = 6.0;
            n.style.font_size = 12.0;
            n.style.stroke_width = 1.1;
        }));
    }

    let mut entities = Vec::new();
    for (text, x) in [
        ("Customer", 200.0),
        ("Order", 460.0),
        ("Product", 720.0),
        ("Incident", 980.0),
    ] {
        entities.push(b.styled("ea_data_entity", x, 690.0, 220.0, 55.0, text, "#ffffff", "#ab4200", |n| {
            n.style.radius = 6.0;
            n.style.font_size = 12.0;
            n.style.stroke_width = 1.1;
        }));
    }

    let mut technologies = Vec::new();
    for (text, x) in [
        ("Kubernetes", 200.0),
        ("Postgres", 460.0),
        ("Event bus", 720.0),
        ("Object storage", 980.0),
    ] {
        technologies.push(b.styled("ea_technology", x, 822.0, 220.0, 55.0, text, "#ffffff", "#5d646f", |n| {
            n.style.radius = 6.0;
            n.style.font_size = 12.0;
            n.style.stroke_width = 1.1;
        }));
    }

    for pair in streams.windows(2) {
        b.styled_connector(&pair[0], &pair[1], Routing::Straight, "", "#a9afb8", 1.3, Arrow::None, Arrow::Triangle);
    }
    b.dashed_connector(&capabilities[0], &services[0], Routing::Elbow, "enables");
    b.dashed_connector(&capabilities[2], &services[1], Routing::Elbow, "enables");
    b.dashed_connector(&capabilities[4], &services[2], Routing::Elbow, "enables");
    b.dashed_connector(&services[0], &applications[0], Routing::Elbow, "runs on");
    b.dashed_connector(&services[1], &applications[2], Routing::Elbow, "runs on");
    b.dashed_connector(&services[2], &applications[3], Routing::Elbow, "runs on");
    b.dashed_connector(&applications[0], &entities[0], Routing::Elbow, "owns");
    b.dashed_connector(&applications[2], &entities[1], Routing::Elbow, "owns");
    b.dashed_connector(&applications[2], &entities[2], Routing::Elbow, "owns");
    b.dashed_connector(&applications[3], &entities[3], Routing::Elbow, "owns");
    b.dashed_connector(&entities[0], &technologies[1], Routing::Elbow, "stored in");
    b.dashed_connector(&entities[1], &technologies[1], Routing::Elbow, "stored in");
    b.dashed_connector(&applications[2], &technologies[0], Routing::Elbow, "deployed on");
    b.dashed_connector(&technologies[2], &technologies[3], Routing::Straight, "delivers");
}

// ---------------------------------------------------------------------------
// Floor plan
// ---------------------------------------------------------------------------

fn build_floor_plan_office(b: &mut ExtraBuild) {
    b.header(
        "FLOOR PLAN",
        "Studio office",
        "Rooms, desks and shared space at a readable scale. Drag walls and furniture to fit a real lease.",
    );

    let reception = b.styled("floor_room", 50.0, 130.0, 240.0, 180.0, "Reception", "#fff9ed", "#3a414a", |n| n.style.stroke_width = 2.0);
    let studio = b.styled("floor_room", 50.0, 330.0, 520.0, 380.0, "Open studio", "#ffffff", "#3a414a", |n| n.style.stroke_width = 2.0);
    let meeting = b.styled("floor_room", 590.0, 130.0, 300.0, 190.0, "Meeting room", "#fafbfc", "#3a414a", |n| n.style.stroke_width = 2.0);
    let kitchen = b.styled("floor_room", 590.0, 340.0, 300.0, 190.0, "Kitchen", "#fff9ed", "#3a414a", |n| n.style.stroke_width = 2.0);
    b.styled("floor_room", 910.0, 130.0, 200.0, 160.0, "Bathroom", "#f7fbff", "#3a414a", |n| n.style.stroke_width = 2.0);
    b.styled("floor_room", 910.0, 310.0, 200.0, 160.0, "Storage", "#fafbfc", "#3a414a", |n| n.style.stroke_width = 2.0);

    b.styled("floor_couch", 80.0, 220.0, 160.0, 60.0, "Lounge", TEAL, "#00736a", |n| n.style.stroke_width = 1.2);
    b.styled("floor_door", 280.0, 300.0, 40.0, 12.0, "", "#3a414a", "#3a414a", |n| n.style.stroke_width = 2.0);
    b.styled("floor_door", 570.0, 400.0, 12.0, 40.0, "", "#3a414a", "#3a414a", |n| n.style.stroke_width = 2.0);

    for i in 0..4 {
        b.styled(
            "floor_desk",
            90.0 + (i % 2) as f64 * 210.0,
            390.0 + (i / 2) as f64 * 120.0,
            160.0,
            60.0,
            "Desk",
            "#ffffff",
            "#a9afb8",
            |n| n.style.stroke_width = 1.2,
        );
    }
    b.styled("floor_table", 660.0, 190.0, 120.0, 80.0, "6 seats", "#ffffff", "#a9afb8", |n| n.style.stroke_width = 1.4);
    b.styled("floor_elevator", 980.0, 520.0, 80.0, 100.0, "Lift", LAVENDER, "#4f4fe0", |n| n.style.stroke_width = 1.4);
    b.styled("floor_plant", 500.0, 640.0, 42.0, 42.0, "", LIME, "#00730a", |n| n.style.stroke_width = 1.2);
    b.styled("floor_plant", 680.0, 380.0, 42.0, 42.0, "", LIME, "#00730a", |n| n.style.stroke_width = 1.2);

    b.dashed_connector(&reception, &studio, Routing::Straight, "entry");
    b.dashed_connector(&studio, &meeting, Routing::Elbow, "walk");
    b.dashed_connector(&studio, &kitchen, Routing::Elbow, "walk");

    b.label("12 desks  ·  1 meeting room  ·  kitchen  ·  lift", 590.0, 590.0, 400.0, 11.0, MUTED);
    b.sticky("Add a quiet booth near the studio.", 610.0, 630.0, 160.0, 110.0, TEAL);
}

// ---------------------------------------------------------------------------
// Wireframe / mockup
// ---------------------------------------------------------------------------

fn build_wireframe_dashboard(b: &mut ExtraBuild) {
    b.header(
        "WIREFRAME / MOCKUP",
        "Analytics dashboard",
        "A browser-frame mockup with navigation, KPIs, a chart and a table.",
    );

    b.styled("wire_window", 80.0, 150.0, 900.0, 600.0, "", "#ffffff", "#5d646f", |n| n.style.stroke_width = 2.0);
    b.styled("ui_nav_bar", 100.0, 170.0, 860.0, 50.0, "  Acme Analytics       Overview   Reports   Settings", "#f2f3f5", "#ced4db", |n| {
        n.style.radius = 8.0;
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
    });
    b.styled("ui_search", 600.0, 178.0, 220.0, 34.0, "Search reports", "#ffffff", "#a9afb8", |n| {
        n.style.radius = 8.0;
        n.style.font_size = 11.0;
        n.style.align = TextAlign::Left;
    });
    b.styled("ui_avatar", 910.0, 174.0, 40.0, 40.0, "MC", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 999.0;
        n.style.bold = true;
        n.style.font_size = 12.0;
    });
    b.styled("ui_tabs", 100.0, 242.0, 500.0, 40.0, "Summary    Funnels    Cohorts", "#ffffff", "#ced4db", |n| {
        n.style.radius = 6.0;
        n.style.font_size = 11.5;
        n.style.align = TextAlign::Left;
    });

    b.styled("ui_card", 100.0, 310.0, 260.0, 110.0, "Active teams\n1,284", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 13.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
    });
    b.styled("ui_card", 380.0, 310.0, 260.0, 110.0, "Activation\n42.8%", TEAL, "#00736a", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 13.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
    });
    let kpi3 = b.styled("ui_card", 660.0, 310.0, 260.0, 110.0, "Time to first board\n4m 12s", SKY, "#005ed0", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 13.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
    });

    b.styled("ui_chart", 100.0, 460.0, 480.0, 220.0, "Weekly active teams", "#ffffff", "#ced4db", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
    });
    b.styled("ui_table", 620.0, 460.0, 340.0, 220.0, "Top workspaces", "#ffffff", "#ced4db", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
    });
    b.styled("ui_progress", 100.0, 700.0, 380.0, 16.0, "", "#dfe3e8", "#00000000", |n| {
        n.style.radius = 8.0;
        n.style.stroke_width = 0.0;
    });
    b.styled("ui_footer", 100.0, 720.0, 860.0, 20.0, "Updated 2 minutes ago", "#f2f3f5", "#ced4db", |n| {
        n.style.font_size = 10.0;
        n.style.align = TextAlign::Left;
    });

    let note = b.sticky("Primary action: open a workspace, not a report.", 1010.0, 310.0, 190.0, 120.0, YELLOW);
    b.dashed_connector(&note, &kpi3, Routing::Straight, "focus");
}

// ---------------------------------------------------------------------------
// User journey layers
// ---------------------------------------------------------------------------

fn build_user_journey_layers(b: &mut ExtraBuild) {
    b.header(
        "USER JOURNEY",
        "From first touch to renewal",
        "The current experience and the future one live on separate layers, so the team can compare them without losing either story.",
    );

    let base = b.current_layer();
    let stage_xs = [260.0, 470.0, 680.0, 890.0, 1100.0];
    let stage_names = ["Discover", "Evaluate", "Adopt", "Expand", "Renew"];
    let stage_fills = [LAVENDER, TEAL, YELLOW, PINK, LIME];
    let stage_strokes = ["#4f4fe0", "#00736a", "#ab4200", "#bd008d", "#00730a"];
    let mut stages = Vec::new();
    for i in 0..stage_xs.len() {
        stages.push(b.styled("journey_stage", stage_xs[i], 150.0, 170.0, 64.0, stage_names[i], stage_fills[i], stage_strokes[i], |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 13.0;
            n.style.stroke_width = 1.2;
        }));
    }

    b.panel(40.0, 240.0, 1240.0, 290.0, "#fff9ed", "#ffca73");
    b.bold("CURRENT STATE  ·  today", 56.0, 254.0, 420.0, 22.0, 13.0, "#ab4200");
    b.panel(40.0, 560.0, 1240.0, 290.0, "#e5fffc", "#00b098");
    b.bold("FUTURE STATE  ·  with improvements", 56.0, 574.0, 520.0, 22.0, 13.0, "#00736a");

    let current_layer = b.add_layer("Current state");
    let current_persona = b.styled("journey_persona", 60.0, 310.0, 160.0, 150.0, "Maya Chen\nOps lead", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 12.0;
        n.style.bold = true;
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.2;
    });
    let current_touch = ["Search results", "Trial signup", "First board", "Team invite", "Renewal email"];
    let current_pains = ["Hard to compare", "Setup fatigue", "Blank canvas", "Invites get lost", "No success plan"];
    let current_emotions = ["Anxious", "Unsure", "Curious", "Hopeful", "Neutral"];
    let mut current_touch_ids = Vec::new();
    for i in 0..stage_xs.len() {
        let x = stage_xs[i] + 10.0;
        current_touch_ids.push(b.styled("journey_touchpoint", x, 300.0, 150.0, 60.0, current_touch[i], "#ffffff", "#a9afb8", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.5;
            n.style.stroke_width = 1.0;
        }));
        b.styled("journey_pain_point", x, 380.0, 150.0, 70.0, current_pains[i], PINK, "#bd008d", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.0;
            n.style.stroke_width = 1.0;
        });
        b.styled("journey_emotion", x + 25.0, 470.0, 100.0, 38.0, current_emotions[i], "#ffffff", stage_strokes[i], |n| {
            n.style.radius = 999.0;
            n.style.font_size = 10.5;
            n.style.stroke_width = 1.1;
        });
    }

    let future_layer = b.add_layer("Future state");
    let future_persona = b.styled("journey_persona", 60.0, 620.0, 160.0, 150.0, "Maya Chen\nSix weeks later", TEAL, "#00736a", |n| {
        n.style.radius = 12.0;
        n.style.bold = true;
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.2;
    });
    let future_touch = ["Guided comparison", "Template onboarding", "Starter board", "One-click invite", "Quarterly review"];
    let future_opportunities = ["Curated shortlist", "Smart setup", "Ready-made board", "Shared team link", "Success check-in"];
    let future_emotions = ["Confident", "Supported", "Inspired", "Connected", "Valued"];
    let mut future_touch_ids = Vec::new();
    for i in 0..stage_xs.len() {
        let x = stage_xs[i] + 10.0;
        future_touch_ids.push(b.styled("journey_touchpoint", x, 610.0, 150.0, 60.0, future_touch[i], "#ffffff", "#00b098", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.5;
            n.style.stroke_width = 1.0;
        }));
        b.styled("journey_opportunity", x, 690.0, 150.0, 70.0, future_opportunities[i], LIME, "#00730a", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.0;
            n.style.stroke_width = 1.0;
        });
        b.styled("journey_emotion", x + 25.0, 780.0, 100.0, 38.0, future_emotions[i], "#ffffff", stage_strokes[i], |n| {
            n.style.radius = 999.0;
            n.style.font_size = 10.5;
            n.style.stroke_width = 1.1;
        });
    }

    b.use_layer(&base);
    for pair in stages.windows(2) {
        b.styled_connector(&pair[0], &pair[1], Routing::Straight, "", "#a9afb8", 1.2, Arrow::None, Arrow::Triangle);
    }
    b.use_layer(&current_layer);
    b.dashed_connector(&current_persona, &current_touch_ids[0], Routing::Straight, "today");
    b.use_layer(&future_layer);
    b.dashed_connector(&future_persona, &future_touch_ids[0], Routing::Straight, "future");
}

// ---------------------------------------------------------------------------
// Gantt
// ---------------------------------------------------------------------------

fn build_gantt(b: &mut ExtraBuild) {
    b.header(
        "GANTT / PLANNING",
        "Quarter plan",
        "Eight weeks from discovery to public launch, with milestones and finish-to-start dependencies.",
    );

    let chart_x = 300.0;
    let week_w = 120.0;
    let chart_top = 170.0;
    let chart_bottom = 690.0;
    for i in 0..8 {
        b.label(&format!("Week {}", i + 1), chart_x + i as f64 * week_w, 138.0, week_w, 11.0, MUTED);
    }
    b.styled("rectangle", 40.0, 165.0, 1240.0, 2.0, "", "#ced4db", "#00000000", |n| n.style.stroke_width = 0.0);
    for i in 0..=8 {
        b.styled("rectangle", chart_x + i as f64 * week_w, chart_top, 1.0, chart_bottom - chart_top, "", "#eef0f3", "#00000000", |n| n.style.stroke_width = 0.0);
    }

    let row_y = [200.0, 250.0, 300.0, 350.0, 400.0, 450.0, 500.0, 550.0];
    for (i, y) in row_y.iter().enumerate() {
        if i % 2 == 0 {
            b.styled("rectangle", 40.0, y - 5.0, 1240.0, 46.0, "", "#fafbfc", "#00000000", |n| n.style.stroke_width = 0.0);
        }
        b.styled("rectangle", 40.0, y + 41.0, 1240.0, 1.0, "", "#eef0f3", "#00000000", |n| n.style.stroke_width = 0.0);
    }

    for (i, name) in ["Discovery", "Design", "API build", "UI build", "Integration", "QA", "Marketing", "Launch readiness"].iter().enumerate() {
        b.bold(name, 40.0, row_y[i] + 4.0, 240.0, 24.0, 12.5, INK);
    }

    let discovery = b.task_bar(300.0, 200.0, 180.0, "Research + interviews", LAVENDER, "#4f4fe0");
    let design = b.task_bar(420.0, 250.0, 180.0, "Flows + prototype", TEAL, "#00736a");
    let api = b.task_bar(540.0, 300.0, 300.0, "API + data model", SKY, "#005ed0");
    let ui = b.task_bar(600.0, 350.0, 240.0, "UI implementation", LIME, "#00730a");
    let integration = b.task_bar(780.0, 400.0, 180.0, "Integration pass", YELLOW, "#ab4200");
    let qa = b.task_bar(900.0, 450.0, 180.0, "QA + hardening", PINK, "#bd008d");
    let marketing = b.task_bar(660.0, 500.0, 180.0, "Launch campaign", ORANGE, "#ab4200");
    let launch_ready = b.task_bar(1020.0, 550.0, 180.0, "Runbook + support", "#ffffff", "#4f4fe0");

    b.label("Milestones", 40.0, 625.0, 200.0, 12.0, INK);
    b.styled("gantt_milestone", 600.0, 612.0, 44.0, 44.0, "", ORANGE, "#ab4200", |n| {
        n.rotation = 45.0;
        n.style.radius = 2.0;
        n.style.stroke_width = 1.3;
    });
    b.label("Beta", 580.0, 664.0, 100.0, 11.0, MUTED);
    let launch = b.styled("gantt_milestone", 1160.0, 612.0, 44.0, 44.0, "", TEAL, "#00736a", |n| {
        n.rotation = 45.0;
        n.style.radius = 2.0;
        n.style.stroke_width = 1.3;
    });
    b.bold("Public launch", 1110.0, 664.0, 140.0, 22.0, 12.0, INK);

    for (from, to) in [
        (&discovery, &design),
        (&design, &api),
        (&design, &ui),
        (&api, &integration),
        (&ui, &qa),
        (&integration, &qa),
        (&qa, &launch_ready),
        (&marketing, &launch_ready),
        (&qa, &launch),
        (&marketing, &launch),
    ] {
        b.styled_connector(from, to, Routing::Elbow, "", "#a9afb8", 1.2, Arrow::None, Arrow::Triangle);
    }

    b.panel(40.0, 720.0, 500.0, 110.0, "#fafbfc", BORDER);
    b.bold("Legend", 60.0, 734.0, 200.0, 22.0, 14.0, INK);
    b.styled("gantt_task", 60.0, 766.0, 140.0, 32.0, "Task", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 6.0;
        n.style.font_size = 10.5;
    });
    b.styled("gantt_milestone", 230.0, 758.0, 40.0, 40.0, "", ORANGE, "#ab4200", |n| {
        n.rotation = 45.0;
        n.style.radius = 2.0;
    });
    b.label("Milestone", 278.0, 768.0, 100.0, 11.0, MUTED);
    b.styled("gantt_dependency", 390.0, 766.0, 120.0, 30.0, "Dependency", "#ffffff", "#a9afb8", |n| {
        n.style.radius = 6.0;
        n.style.font_size = 10.5;
    });
    b.sticky("Critical path: API → integration → QA.", 580.0, 730.0, 220.0, 100.0, PINK);
}

// ---------------------------------------------------------------------------
// Business model canvas
// ---------------------------------------------------------------------------

fn build_business_model_canvas(b: &mut ExtraBuild) {
    b.header(
        "BUSINESS MODEL CANVAS",
        "How the business creates and captures value",
        "Nine blocks, one page. Start with the customer and work backwards to partners, costs and revenue.",
    );

    let partners = b.canvas_block("Key partners", "· Cloud infrastructure\n· Design agency\n· Payments provider\n· Channel partners", 40.0, 150.0, 240.0, 430.0, "#fafbfc", "#a9afb8");
    let activities = b.canvas_block("Key activities", "· Ship onboarding\n· Run support\n· Publish templates", 310.0, 150.0, 240.0, 205.0, "#f2f2ff", "#4f4fe0");
    let resources = b.canvas_block("Key resources", "· Product team\n· Design system\n· Brand + content", 310.0, 375.0, 240.0, 205.0, "#fff9ed", "#ab4200");
    let value = b.canvas_block("Value propositions", "For growing teams that need clarity: one shared board from idea to launch.\n\n· Fast setup\n· Real-time editing\n· Templates that fit", 580.0, 150.0, 260.0, 430.0, "#e5fffc", "#00b098");
    let relationships = b.canvas_block("Customer relationships", "· Self-serve\n· Weekly office hours\n· Customer council", 870.0, 150.0, 230.0, 205.0, "#fff7fb", "#bd008d");
    let channels = b.canvas_block("Channels", "· Product-led signup\n· Partner referrals\n· Content + SEO", 870.0, 375.0, 230.0, 205.0, "#f7fbff", "#005ed0");
    let segments = b.canvas_block("Customer segments", "· Product teams\n· Ops leads\n· Agencies\n· 10–500 seats", 1130.0, 150.0, 230.0, 430.0, "#f7f4e4", "#eb5a00");
    let costs = b.canvas_block("Cost structure", "· People\n· Cloud + tooling\n· Support\n· Acquisition", 40.0, 600.0, 640.0, 190.0, "#fff7fb", "#bd008d");
    let revenue = b.canvas_block("Revenue streams", "· Per-seat subscription\n· Team plan\n· Enterprise contracts", 700.0, 600.0, 620.0, 190.0, "#e5fffc", "#00b098");

    b.dashed_connector(&partners, &activities, Routing::Straight, "");
    b.dashed_connector(&activities, &value, Routing::Straight, "");
    b.dashed_connector(&value, &relationships, Routing::Straight, "");
    b.dashed_connector(&relationships, &segments, Routing::Straight, "");
    b.dashed_connector(&partners, &costs, Routing::Straight, "cost drivers");
    b.dashed_connector(&segments, &revenue, Routing::Straight, "willingness to pay");
    b.dashed_connector(&value, &revenue, Routing::Straight, "value captured");
    b.dashed_connector(&resources, &channels, Routing::Straight, "");
    b.label("Test the riskiest assumption first: will teams pay for clarity before they feel the pain of another tool?", 40.0, 812.0, 900.0, 11.0, MUTED);
}

// ---------------------------------------------------------------------------
// Decision tree
// ---------------------------------------------------------------------------

fn build_decision_tree(b: &mut ExtraBuild) {
    b.header(
        "DECISION TREE",
        "Build or buy?",
        "Three questions narrow the choice to four paths. Record the rule behind each branch in the notes block.",
    );

    let root = b.styled("strategy_decision", 440.0, 150.0, 220.0, 110.0, "Core to\nour product?", YELLOW, "#ab4200", |n| { n.style.radius = 4.0; n.style.bold = true; n.style.font_size = 13.0; n.style.stroke_width = 1.4; });
    let hire = b.styled("strategy_decision", 160.0, 330.0, 210.0, 110.0, "Can we hire\nin 6 weeks?", SKY, "#005ed0", |n| { n.style.radius = 4.0; n.style.bold = true; n.style.font_size = 12.5; n.style.stroke_width = 1.4; });
    let market = b.styled("strategy_decision", 720.0, 330.0, 210.0, 110.0, "Mature vendor\nmarket?", LAVENDER, "#4f4fe0", |n| { n.style.radius = 4.0; n.style.bold = true; n.style.font_size = 12.5; n.style.stroke_width = 1.4; });

    let hire_build = b.styled("terminator", 40.0, 510.0, 180.0, 70.0, "Hire + build", LIME, "#00730a", |n| { n.style.font_size = 12.5; n.style.bold = true; });
    let narrow = b.styled("terminator", 250.0, 510.0, 190.0, 70.0, "Narrow scope\n+ build", TEAL, "#00736a", |n| { n.style.font_size = 12.0; n.style.bold = true; });
    let buy = b.styled("terminator", 650.0, 510.0, 150.0, 70.0, "Buy", PINK, "#bd008d", |n| { n.style.font_size = 12.5; n.style.bold = true; });
    let partner = b.styled("terminator", 830.0, 510.0, 160.0, 70.0, "Partner", ORANGE, "#ab4200", |n| { n.style.font_size = 12.5; n.style.bold = true; });

    let scorecard = b.styled("rounded_rectangle", 40.0, 650.0, 180.0, 70.0, "Write role\nscorecard", "#ffffff", "#a9afb8", |n| n.style.font_size = 11.5);
    let scope = b.styled("rounded_rectangle", 250.0, 650.0, 190.0, 70.0, "Cut v1 scope\nto one workflow", "#ffffff", "#a9afb8", |n| n.style.font_size = 11.5);
    let pilot = b.styled("rounded_rectangle", 650.0, 650.0, 150.0, 70.0, "Run vendor\npilot", "#ffffff", "#a9afb8", |n| n.style.font_size = 11.5);
    let brief = b.styled("rounded_rectangle", 830.0, 650.0, 160.0, 70.0, "Draft partner\nbrief", "#ffffff", "#a9afb8", |n| n.style.font_size = 11.5);

    b.connector(&root, &hire, Routing::Elbow, "Yes");
    b.connector(&root, &market, Routing::Elbow, "No");
    b.connector(&hire, &hire_build, Routing::Elbow, "Yes");
    b.connector(&hire, &narrow, Routing::Elbow, "No");
    b.connector(&market, &buy, Routing::Elbow, "Yes");
    b.connector(&market, &partner, Routing::Elbow, "No");
    b.dashed_connector(&hire_build, &scorecard, Routing::Straight, "next");
    b.dashed_connector(&narrow, &scope, Routing::Straight, "next");
    b.dashed_connector(&buy, &pilot, Routing::Straight, "next");
    b.dashed_connector(&partner, &brief, Routing::Straight, "next");

    b.panel(1050.0, 330.0, 220.0, 300.0, "#fafbfc", BORDER);
    b.bold("Decision rules", 1070.0, 346.0, 180.0, 24.0, 14.0, INK);
    b.text(
        "1. Core work stays in-house.\n2. Buy for commodity capabilities.\n3. Partner when speed beats control.\n4. Revisit after two quarters.",
        1070.0,
        380.0,
        180.0,
        200.0,
        12.0,
        MUTED,
    );
    b.sticky("Revisit at the next planning cycle.", 1060.0, 660.0, 200.0, 110.0, YELLOW);
}

// ---------------------------------------------------------------------------
// Sprint planning
// ---------------------------------------------------------------------------

fn build_sprint_planning(b: &mut ExtraBuild) {
    b.header(
        "SPRINT PLANNING",
        "Sprint 16 · make onboarding obvious",
        "A goal, the capacity to meet it, the stories we commit to, and the risks we are watching.",
    );

    b.panel(40.0, 140.0, 340.0, 180.0, "#f2f2ff", "#4f4fe0");
    b.bold("Sprint goal", 60.0, 154.0, 280.0, 24.0, 15.0, INK);
    let goal = b.styled("strategy_okr", 60.0, 195.0, 300.0, 105.0, "Ship guided onboarding\nto 50% of new workspaces.", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 10.0;
        n.style.bold = true;
        n.style.font_size = 12.5;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.1;
    });

    b.panel(40.0, 350.0, 340.0, 300.0, "#fafbfc", BORDER);
    b.bold("Team capacity", 60.0, 364.0, 280.0, 24.0, 15.0, INK);
    for (i, (text, fill)) in [
        ("Maya · 6 days", LAVENDER),
        ("Ravi · 8 days", TEAL),
        ("Sofia · 7 days", SKY),
        ("Noah · 4 days · vacation", YELLOW),
    ].iter().enumerate() {
        b.styled("rounded_rectangle", 60.0, 405.0 + i as f64 * 56.0, 300.0, 44.0, text, fill, "#a9afb8", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 12.0;
            n.style.align = TextAlign::Left;
            n.style.stroke_width = 1.0;
        });
    }
    b.label("Total: 25 available days", 60.0, 625.0, 280.0, 11.0, MUTED);

    b.panel(420.0, 140.0, 520.0, 560.0, "#ffffff", BORDER);
    b.bold("Sprint backlog · 15 pts", 440.0, 154.0, 460.0, 24.0, 15.0, INK);
    let stories = [
        ("Guided onboarding", "5 pts · Maya", LAVENDER),
        ("Email verification", "3 pts · Sofia", SKY),
        ("Team invitations", "3 pts · Ravi", TEAL),
        ("Billing copy", "2 pts · Noah", YELLOW),
        ("Empty states", "2 pts · Ava", PINK),
    ];
    let mut story_ids = Vec::new();
    for (i, (title, meta, fill)) in stories.iter().enumerate() {
        let text = format!("{title}\n{meta}");
        story_ids.push(b.styled("card", 440.0, 205.0 + i as f64 * 96.0, 480.0, 78.0, &text, fill, "#a9afb8", |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 12.5;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.0;
        }));
    }

    b.panel(980.0, 140.0, 340.0, 250.0, "#fff7fb", "#bd008d");
    b.bold("Risks & dependencies", 1000.0, 154.0, 300.0, 24.0, 15.0, INK);
    let risk1 = b.sticky("Design review lands mid-sprint.", 1000.0, 200.0, 140.0, 120.0, PINK);
    let risk2 = b.sticky("Needs API key from platform team.", 1150.0, 200.0, 140.0, 120.0, YELLOW);

    b.panel(980.0, 420.0, 340.0, 280.0, "#fafbfc", BORDER);
    b.bold("Definition of done", 1000.0, 434.0, 300.0, 24.0, 15.0, INK);
    for (i, text) in ["Code reviewed by one peer", "Tests green on CI", "Copy reviewed by design", "Demo recorded for Friday"].iter().enumerate() {
        b.styled("wire_checkbox", 1000.0, 475.0 + i as f64 * 44.0, 300.0, 28.0, text, "#ffffff", "#00000000", |n| {
            n.style.font_size = 12.0;
            n.style.align = TextAlign::Left;
        });
    }

    b.panel(40.0, 700.0, 1280.0, 130.0, "#fafbfc", BORDER);
    b.bold("Sprint calendar", 60.0, 714.0, 300.0, 24.0, 15.0, INK);
    for (i, (text, fill)) in [
        ("Mon · planning", LAVENDER),
        ("Tue", "#ffffff"),
        ("Wed · design review", SKY),
        ("Thu", "#ffffff"),
        ("Fri · demo", TEAL),
    ].iter().enumerate() {
        b.styled("rounded_rectangle", 60.0 + i as f64 * 240.0, 760.0, 220.0, 42.0, text, fill, "#a9afb8", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.5;
            n.style.stroke_width = 1.0;
        });
    }

    b.connector(&goal, &story_ids[0], Routing::Straight, "focus");
    b.dashed_connector(&risk1, &story_ids[2], Routing::Straight, "blocks");
    b.dashed_connector(&risk2, &story_ids[3], Routing::Straight, "needs API");
}

// ---------------------------------------------------------------------------
// Sprint estimation
// ---------------------------------------------------------------------------

fn build_sprint_estimation(b: &mut ExtraBuild) {
    b.header(
        "SPRINT ESTIMATION",
        "Planning poker · guided onboarding",
        "Estimate the whole story, then talk about the spread. Consensus is a conversation, not an average.",
    );

    b.panel(40.0, 140.0, 400.0, 300.0, "#fafbfc", BORDER);
    b.bold("Story to estimate", 60.0, 154.0, 360.0, 24.0, 15.0, INK);
    b.styled("ui_card", 60.0, 200.0, 360.0, 160.0, "As a new user, I want a guided setup so I can invite my team on day one.", "#ffffff", "#a9afb8", |n| {
        n.style.radius = 10.0;
        n.style.font_size = 13.0;
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Top;
        n.style.stroke_width = 1.1;
    });
    b.text("Acceptance: board created, two invites sent, checklist shown.", 60.0, 375.0, 360.0, 50.0, 11.0, MUTED);

    b.panel(480.0, 140.0, 800.0, 300.0, "#ffffff", BORDER);
    b.bold("Team votes", 500.0, 154.0, 300.0, 24.0, 15.0, INK);
    let mut vote_ids = Vec::new();
    for (i, (text, fill)) in [
        ("Maya\n5", LAVENDER),
        ("Ravi\n5", TEAL),
        ("Sofia\n8", SKY),
        ("Noah\n5", YELLOW),
        ("Ava\n13", PINK),
    ].iter().enumerate() {
        vote_ids.push(b.styled("rounded_rectangle", 500.0 + i as f64 * 140.0, 205.0, 110.0, 150.0, text, fill, "#a9afb8", |n| {
            n.style.radius = 10.0;
            n.style.bold = true;
            n.style.font_size = 15.0;
            n.style.stroke_width = 1.1;
        }));
    }
    let outlier = b.sticky("Split the story", 1060.0, 365.0, 110.0, 60.0, YELLOW);

    b.panel(40.0, 470.0, 1240.0, 190.0, "#fafbfc", BORDER);
    b.bold("Estimate with planning poker", 60.0, 484.0, 500.0, 24.0, 15.0, INK);
    let mut five = String::new();
    for (i, value) in ["1", "2", "3", "5", "8", "13", "?"].iter().enumerate() {
        let x = 80.0 + i as f64 * 170.0;
        let selected = *value == "5";
        let id = b.styled("rounded_rectangle", x, 520.0, 120.0, 100.0, value, if selected { INDIGO } else { "#ffffff" }, if selected { INDIGO } else { "#a9afb8" }, |n| {
            n.style.radius = 10.0;
            n.style.bold = true;
            n.style.font_size = 22.0;
            n.style.stroke_width = 1.2;
            if selected {
                n.style.text_color = "#ffffff".into();
            }
        });
        if selected {
            five = id;
        }
    }

    let consensus = b.panel(40.0, 690.0, 560.0, 150.0, "#e5fffc", "#00b098");
    b.bold("Consensus", 60.0, 704.0, 300.0, 24.0, 15.0, INK);
    b.text("5 points · confidence 4/5\nOne outlier (13): split the story before pulling it into the sprint.", 60.0, 736.0, 520.0, 86.0, 12.0, MUTED);
    b.panel(640.0, 690.0, 640.0, 150.0, "#fafbfc", BORDER);
    b.bold("Rules", 660.0, 704.0, 300.0, 24.0, 15.0, INK);
    b.text("Estimate the whole story, not the person.\nTalk for two minutes, then re-vote.\nIf the spread is wide, split the story.", 660.0, 736.0, 600.0, 86.0, 12.0, MUTED);

    b.connector(&five, &consensus, Routing::Straight, "chosen");
    b.dashed_connector(&vote_ids[4], &outlier, Routing::Straight, "discuss");
}

// ---------------------------------------------------------------------------
// User persona
// ---------------------------------------------------------------------------

fn build_user_persona(b: &mut ExtraBuild) {
    b.header(
        "USER PERSONA",
        "Maya Chen · operations lead",
        "A primary persona built from interviews, support tickets and product analytics.",
    );

    let profile = b.styled("journey_persona", 40.0, 140.0, 340.0, 640.0, "", "#f2f2ff", "#4f4fe0", |n| {
        n.style.radius = 14.0;
        n.style.stroke_width = 1.2;
    });
    b.styled("rounded_rectangle", 64.0, 164.0, 180.0, 26.0, "PRIMARY PERSONA", LAVENDER, "#4f4fe0", |n| {
        n.style.radius = 6.0;
        n.style.bold = true;
        n.style.font_size = 10.0;
        n.style.stroke_width = 1.0;
    });
    b.styled("circle", 80.0, 210.0, 120.0, 120.0, "MC", "#ffffff", "#4f4fe0", |n| {
        n.style.radius = 999.0;
        n.style.bold = true;
        n.style.font_size = 30.0;
        n.style.text_color = INDIGO.into();
        n.style.stroke_width = 2.0;
    });
    b.bold("Maya Chen", 70.0, 350.0, 280.0, 32.0, 22.0, INK);
    b.text("Operations lead · 38\nChicago · 120-person team", 70.0, 386.0, 280.0, 44.0, 12.0, MUTED);
    b.italic("\"I need everyone to see the same plan, without another status meeting.\"", 70.0, 450.0, 280.0, 110.0, 15.0, INK);
    b.label("Favourite tools", 70.0, 575.0, 200.0, 10.0, MUTED);
    for (i, (text, fill)) in [("Power user", TEAL), ("Mobile", SKY), ("Admin", YELLOW)].iter().enumerate() {
        b.styled("rounded_rectangle", 70.0 + i as f64 * 105.0, 600.0, 95.0, 30.0, text, fill, "#a9afb8", |n| {
            n.style.radius = 6.0;
            n.style.font_size = 10.0;
            n.style.stroke_width = 1.0;
        });
    }
    b.label("Job to be done", 70.0, 660.0, 200.0, 10.0, MUTED);
    b.text("Replace weekly status decks with one live board the whole team trusts.", 70.0, 685.0, 280.0, 80.0, 12.0, INK);

    let goals = b.section("Goals", 440.0, 150.0, 800.0, 100.0, "#fafbfc", BORDER);
    b.text("· Launch a board new teammates can use without training.\n· Cut weekly status meetings from three to one.", 458.0, 190.0, 760.0, 52.0, 12.5, MUTED);
    let frustrations = b.section("Frustrations", 440.0, 265.0, 800.0, 100.0, "#fff7fb", "#bd008d");
    b.text("· Setup takes a week and needs IT.\n· Decisions get lost in chat threads.\n· Invites expire before people join.", 458.0, 305.0, 760.0, 52.0, 12.5, MUTED);
    let behaviours = b.section("Behaviours", 440.0, 380.0, 800.0, 100.0, "#f2f2ff", "#4f4fe0");
    b.text("· Opens the board first thing Monday.\n· Starts from a template, then edits.\n· Shares links in Slack, not email.", 458.0, 420.0, 760.0, 52.0, 12.5, MUTED);
    let needs = b.section("Needs", 440.0, 495.0, 800.0, 100.0, "#e5fffc", "#00b098");
    b.text("· A clear next action on every screen.\n· One source of truth for the plan.\n· Fast mobile check-ins.", 458.0, 535.0, 760.0, 52.0, 12.5, MUTED);
    let channels = b.section("Channels", 440.0, 610.0, 800.0, 100.0, "#fff9ed", "#ab4200");
    b.text("· Product-led trial\n· Slack community\n· Ops newsletter\n· Peer referrals", 458.0, 650.0, 760.0, 52.0, 12.5, MUTED);
    let success = b.section("Success metrics", 440.0, 725.0, 800.0, 100.0, "#f7fbff", "#005ed0");
    b.text("· Time to first board < 5 minutes\n· 3+ collaborators in week one\n· Weekly active teams", 458.0, 765.0, 760.0, 52.0, 12.5, MUTED);

    for section in [&goals, &frustrations, &behaviours, &needs, &channels, &success] {
        b.dashed_connector(&profile, section, Routing::Straight, "");
    }
}

// ---------------------------------------------------------------------------
// Big-room planning
// ---------------------------------------------------------------------------

fn build_big_room_planning(b: &mut ExtraBuild) {
    b.header(
        "BIG-ROOM PLANNING",
        "PI 24.1 · program board",
        "Objectives, team lanes, cross-team dependencies and the confidence vote that closes the session.",
    );

    b.panel(40.0, 140.0, 300.0, 470.0, "#f2f2ff", "#4f4fe0");
    b.bold("PI objectives", 60.0, 154.0, 260.0, 24.0, 15.0, INK);
    let mut objective_ids = Vec::new();
    for (text, y) in [
        ("Cut onboarding to 5 minutes\nKR: 80% of new teams", 200.0),
        ("Lift trial activation to 40%\nKR: +12 points", 320.0),
        ("Ship SSO for admins\nKR: 10 enterprise accounts", 440.0),
    ] {
        objective_ids.push(b.styled("strategy_okr", 60.0, y, 260.0, 100.0, text, "#ffffff", "#4f4fe0", |n| {
            n.style.radius = 8.0;
            n.style.font_size = 11.5;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.1;
        }));
    }

    b.styled("swimlane_pool", 380.0, 140.0, 760.0, 470.0, "", "#fafbfc", "#a9afb8", |n| {
        n.style.radius = 12.0;
        n.style.stroke_width = 1.2;
    });
    b.bold("Program board · PI 24.1", 400.0, 154.0, 400.0, 24.0, 15.0, INK);
    for (i, name) in ["Team Aurora", "Team Beacon", "Team Cobalt"].iter().enumerate() {
        b.styled("swimlane_lane", 400.0, 200.0 + i as f64 * 130.0, 720.0, 125.0, name, if i % 2 == 0 { "#f7fbff" } else { "#ffffff" }, BORDER, |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 12.0;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.0;
        });
    }

    let mut feature_ids = Vec::new();
    for (text, x, y, fill, stroke) in [
        ("Search filters", 560.0, 225.0, LAVENDER, "#4f4fe0"),
        ("Saved views", 840.0, 225.0, TEAL, "#00736a"),
        ("API v2", 560.0, 355.0, SKY, "#005ed0"),
        ("Webhooks", 840.0, 355.0, YELLOW, "#ab4200"),
        ("Billing portal", 560.0, 485.0, LIME, "#00730a"),
        ("Usage alerts", 840.0, 485.0, PINK, "#bd008d"),
    ] {
        feature_ids.push(b.styled("card", x, y, 260.0, 70.0, text, fill, stroke, |n| {
            n.style.radius = 8.0;
            n.style.bold = true;
            n.style.font_size = 12.5;
            n.style.stroke_width = 1.1;
        }));
    }

    b.panel(1180.0, 140.0, 260.0, 250.0, "#fff7fb", "#bd008d");
    b.bold("Risks & dependencies", 1200.0, 154.0, 220.0, 24.0, 15.0, INK);
    b.sticky("Search depends on API v2 schema.", 1200.0, 195.0, 105.0, 105.0, PINK);
    b.sticky("Stripe sandbox is flaky.", 1320.0, 195.0, 105.0, 105.0, YELLOW);

    let confidence = b.panel(1180.0, 420.0, 260.0, 190.0, "#e5fffc", "#00b098");
    b.bold("Confidence vote", 1200.0, 434.0, 220.0, 24.0, 15.0, INK);
    b.label("3.8 / 5 across the room", 1200.0, 470.0, 220.0, 12.0, MUTED);
    for i in 0..5 {
        b.dot(1200.0 + i as f64 * 26.0, 500.0, 22.0, if i < 4 { INDIGO } else { "#dfe3e8" });
    }
    b.label("Raise a dependency before the vote.", 1200.0, 540.0, 220.0, 10.0, MUTED);

    let review = b.panel(40.0, 650.0, 1400.0, 150.0, "#fafbfc", BORDER);
    b.bold("Plan review", 60.0, 664.0, 300.0, 24.0, 15.0, INK);
    for (i, text) in ["Every objective has an owner", "Dependencies have a receiving team", "Risks have a mitigation", "Confidence is 3.5 or higher"].iter().enumerate() {
        let x = 60.0 + (i % 2) as f64 * 660.0;
        let y = 710.0 + (i / 2) as f64 * 40.0;
        b.styled("wire_checkbox", x, y, 620.0, 28.0, text, "#ffffff", "#00000000", |n| {
            n.style.font_size = 12.0;
            n.style.align = TextAlign::Left;
        });
    }

    b.dashed_connector(&objective_ids[0], &feature_ids[0], Routing::Straight, "supports");
    b.dashed_connector(&objective_ids[1], &feature_ids[1], Routing::Elbow, "supports");
    b.dashed_connector(&objective_ids[2], &feature_ids[4], Routing::Straight, "funds");
    b.dashed_connector(&feature_ids[0], &feature_ids[2], Routing::Straight, "needs schema");
    b.dashed_connector(&feature_ids[3], &feature_ids[5], Routing::Straight, "events");
    b.dashed_connector(&confidence, &review, Routing::Straight, "confidence gate");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Endpoint;
    use std::collections::HashSet;

    fn node_count(doc: &Document) -> usize {
        doc.pages.iter().map(|p| p.nodes.len()).sum()
    }

    fn connector_count(doc: &Document) -> usize {
        doc.pages.iter().map(|p| p.connectors.len()).sum()
    }

    #[test]
    fn every_builder_returns_a_populated_document() {
        let builders: [(&str, fn() -> Document); 34] = [
            ("tech_flowchart", build_tech_flowchart_document),
            ("tech_process_map", build_tech_process_map_document),
            ("swimlane_process_map", build_swimlane_process_map_document),
            ("bpmn_order", build_bpmn_order_document),
            ("dfd_level_0", build_dfd_level_0_document),
            ("dfd_level_1", build_dfd_level_1_document),
            ("dfd_level_2", build_dfd_level_2_document),
            ("erd_bookstore", build_erd_bookstore_document),
            ("uml_class_model", build_uml_class_model_document),
            ("sequence_diagram", build_sequence_diagram_document),
            ("uml_activity_approval", build_uml_activity_approval_document),
            ("uml_use_case_library", build_uml_use_case_library_document),
            ("uml_state_order", build_uml_state_order_document),
            ("uml_component_platform", build_uml_component_platform_document),
            ("uml_deployment_prod", build_uml_deployment_prod_document),
            ("uml_package_layers", build_uml_package_layers_document),
            ("uml_object_session", build_uml_object_session_document),
            ("c4_context", build_c4_context_document),
            ("c4_model", build_c4_model_document),
            ("c4_component", build_c4_component_document),
            ("network_topology", build_network_topology_document),
            ("rack_diagram", build_rack_diagram_document),
            ("cloud_architecture", build_cloud_architecture_document),
            (
                "enterprise_value_stream",
                build_enterprise_value_stream_document,
            ),
            ("floor_plan_office", build_floor_plan_office_document),
            ("wireframe_dashboard", build_wireframe_dashboard_document),
            ("user_journey_layers", build_user_journey_layers_document),
            ("gantt", build_gantt_document),
            (
                "business_model_canvas",
                build_business_model_canvas_document,
            ),
            ("decision_tree", build_decision_tree_document),
            ("sprint_planning", build_sprint_planning_document),
            ("sprint_estimation", build_sprint_estimation_document),
            ("user_persona", build_user_persona_document),
            ("big_room_planning", build_big_room_planning_document),
        ];
        for (id, build) in builders {
            let doc = build();
            assert!(
                node_count(&doc) >= 3,
                "{id} should have at least 3 nodes, got {}",
                node_count(&doc)
            );
            assert!(
                connector_count(&doc) >= 1,
                "{id} should have at least one connector"
            );
            assert_eq!(
                doc.title,
                extra_template_def(id).expect("metadata").name,
                "{id} title should match its metadata"
            );
        }
    }

    #[test]
    fn every_diagram_type_points_at_a_real_template() {
        let mut ids = HashSet::new();
        for def in DIAGRAM_TYPES {
            assert!(ids.insert(def.id), "duplicate diagram type id {}", def.id);
            let known = extra_template_def(def.template_id).is_some()
                || crate::templates::template_def(def.template_id).is_some();
            assert!(
                known,
                "diagram type {} points at unknown template {}",
                def.id, def.template_id
            );
        }
        for required in [
            "flowchart",
            "process_map",
            "swimlane_process_map",
            "bpmn",
            "dfd_level_0",
            "dfd_level_1",
            "dfd_level_2",
            "erd",
            "uml_class",
            "uml_sequence",
            "uml_activity",
            "uml_use_case",
            "uml_state",
            "uml_component",
            "uml_deployment",
            "uml_package",
            "uml_object",
            "c4_context",
            "c4_container",
            "c4_component",
            "network_topology",
            "rack_diagram",
            "cloud_architecture",
            "enterprise_architecture",
            "floor_plan",
            "wireframe",
        ] {
            assert!(
                DIAGRAM_TYPES.iter().any(|d| d.id == required),
                "missing diagram type {required}"
            );
        }
    }

    #[test]
    fn extra_template_ids_are_unique_and_do_not_shadow_core() {
        let mut ids = HashSet::new();
        for def in EXTRA_TEMPLATES {
            assert!(ids.insert(def.id), "duplicate extra template id {}", def.id);
            assert!(
                !crate::templates::TEMPLATES.iter().any(|t| t.id == def.id),
                "extra template id shadows a core template: {}",
                def.id
            );
            assert!(extra_template_document(def.id).is_some());
        }
        assert!(extra_template_document("not_a_template").is_none());
    }

    #[test]
    fn attached_connector_endpoints_resolve() {
        for def in EXTRA_TEMPLATES {
            let doc = extra_template_document(def.id).expect("template document");
            for page in &doc.pages {
                for connector in &page.connectors {
                    for endpoint in [&connector.from, &connector.to] {
                        match endpoint {
                            Endpoint::Attached { node, .. } => {
                                assert!(
                                    page.nodes.iter().any(|n| &n.id == node),
                                    "{} has a dangling endpoint to {}",
                                    def.id,
                                    node
                                );
                            }
                            Endpoint::Point { x, y } => {
                                assert!(
                                    x.is_finite() && y.is_finite(),
                                    "{} has a non-finite point endpoint",
                                    def.id
                                );
                            }
                            Endpoint::None => {
                                panic!("{} has an unset connector endpoint", def.id);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn journey_template_uses_current_and_future_layers() {
        let doc = build_user_journey_layers_document();
        let layers: Vec<&str> = doc.pages[0]
            .layers
            .iter()
            .map(|l| l.name.as_str())
            .collect();
        assert!(layers.contains(&"Current state"));
        assert!(layers.contains(&"Future state"));
    }

    #[test]
    fn apply_extra_template_populates_the_active_page() {
        let mut doc = Document::new("Integration check");
        let page = apply_extra_template(&mut doc, "decision_tree", false).expect("apply");
        assert_eq!(page, 0);
        assert!(doc.pages[0].nodes.len() >= 3);
        assert_eq!(doc.pages[0].name, "Build or buy decision tree");
    }

    #[test]
    fn technical_templates_use_their_distinctive_vocabulary() {
        let bpmn = build_bpmn_order_document();
        let bpmn_kinds: Vec<&str> = bpmn.pages[0]
            .nodes
            .iter()
            .filter_map(|n| n.shape_kind())
            .collect();
        assert!(bpmn_kinds.iter().any(|k| k.starts_with("bpmn_")));

        let activity = build_uml_activity_approval_document();
        let activity_kinds: Vec<&str> = activity.pages[0]
            .nodes
            .iter()
            .filter_map(|n| n.shape_kind())
            .collect();
        assert!(activity_kinds.contains(&"uml_fork"));
        assert!(activity_kinds.contains(&"uml_join"));

        let sequence = build_sequence_diagram_document();
        let sequence_kinds: Vec<&str> = sequence.pages[0]
            .nodes
            .iter()
            .filter_map(|n| n.shape_kind())
            .collect();
        assert!(sequence_kinds.contains(&"seq_lifeline"));
        assert!(sequence_kinds.contains(&"uml_activation"));

        let rack = build_rack_diagram_document();
        let rack_kinds: Vec<&str> = rack.pages[0]
            .nodes
            .iter()
            .filter_map(|n| n.shape_kind())
            .collect();
        assert!(rack_kinds.contains(&"net_rack"));
    }
}





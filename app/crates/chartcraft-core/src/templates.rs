//! Starter boards and the template gallery.
//!
//! Every template is generated from real ChartCraft shapes and connectors, so
//! opening one produces a fully editable board rather than a picture.

use crate::model::*;

#[derive(Clone, Copy, Debug)]
pub struct TemplateDef {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub accent: &'static str,
}

pub const TEMPLATE_CATEGORIES: &[&str] = &[
    "All templates",
    "Flowchart",
    "Whiteboard",
    "Strategy",
    "Planning",
    "Engineering",
    "Design",
];

pub const TEMPLATES: &[TemplateDef] = &[
    TemplateDef { id: "blank", name: "Blank board", category: "Flowchart", description: "Start with an empty infinite canvas.", accent: "#dfe3e8" },
    TemplateDef { id: "flowchart", name: "Customer onboarding", category: "Flowchart", description: "Map a sign-up flow with decisions and hand-offs.", accent: "#7c78ff" },
    TemplateDef { id: "process_map", name: "Hire to retire", category: "Flowchart", description: "Swimlane process map with owners and stages.", accent: "#2888fa" },
    TemplateDef { id: "mind_map", name: "Product discovery", category: "Whiteboard", description: "Branch out from a central idea and capture themes.", accent: "#00c2a8" },
    TemplateDef { id: "org_chart", name: "Team structure", category: "Planning", description: "Org chart with reporting lines and open roles.", accent: "#ffca73" },
    TemplateDef { id: "wireframe", name: "Mobile checkout", category: "Design", description: "Low-fidelity wireframe for a checkout screen.", accent: "#a9afb8" },
    TemplateDef { id: "retro", name: "Sprint retrospective", category: "Whiteboard", description: "Went well, to improve, and actions in three columns.", accent: "#f76da7" },
    TemplateDef { id: "kanban", name: "Sprint board", category: "Planning", description: "To do, in progress and done, ready for stand-up.", accent: "#54c45e" },
    TemplateDef { id: "swot", name: "SWOT analysis", category: "Strategy", description: "Strengths, weaknesses, opportunities and threats.", accent: "#eb5a00" },
    TemplateDef { id: "timeline", name: "Launch timeline", category: "Planning", description: "Milestones across the quarter with owners.", accent: "#4f4fe0" },
    TemplateDef { id: "venn", name: "Value proposition", category: "Strategy", description: "Find the overlap between three ideas.", accent: "#cc4aff" },
    TemplateDef { id: "network", name: "Cloud architecture", category: "Engineering", description: "Services, data stores and network boundaries.", accent: "#1071e5" },
    TemplateDef { id: "floor_plan", name: "Studio floor plan", category: "Design", description: "Rooms, desks and shared spaces to scale.", accent: "#00c2a8" },
    TemplateDef { id: "uml", name: "Order system (UML)", category: "Engineering", description: "Class diagram with inheritance and associations.", accent: "#4f4fe0" },
    TemplateDef { id: "er", name: "Bookstore (ER)", category: "Engineering", description: "Entities, keys and relationships for a schema.", accent: "#00b098" },
    TemplateDef { id: "journey", name: "Customer journey", category: "Strategy", description: "Stages, touchpoints and moments that matter.", accent: "#f765d3" },
    TemplateDef { id: "meeting", name: "Meeting notes", category: "Whiteboard", description: "Agenda, decisions and next steps on one canvas.", accent: "#ffb050" },
    TemplateDef { id: "brainstorm", name: "Big ideas", category: "Whiteboard", description: "A loose cluster of sticky notes to think with.", accent: "#b1f57f" },
];

/// Every template: the starter gallery plus the technical and business packs.
pub fn all_templates() -> Vec<&'static TemplateDef> {
    TEMPLATES
        .iter()
        .chain(crate::templates_extra::EXTRA_TEMPLATES.iter())
        .chain(crate::templates_business::BUSINESS_TEMPLATES.iter())
        .collect()
}

/// Gallery categories, including those introduced by the extra packs.
pub fn template_categories() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = TEMPLATE_CATEGORIES.to_vec();
    for category in crate::templates_extra::DIAGRAM_TYPES
        .iter()
        .map(|d| d.category)
        .chain(crate::templates_business::BUSINESS_TEMPLATE_CATEGORIES.iter().copied())
    {
        if !out.contains(&category) {
            out.push(category);
        }
    }
    out
}

pub fn template_def(id: &str) -> Option<&'static TemplateDef> {
    all_templates().into_iter().find(|t| t.id == id)
}

pub fn templates_in(category: &str) -> Vec<&'static TemplateDef> {
    if category == "All templates" {
        all_templates()
    } else {
        all_templates()
            .into_iter()
            .filter(|t| t.category == category)
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

struct Build<'a> {
    doc: &'a mut Document,
    page: usize,
    layer: String,
}

impl<'a> Build<'a> {
    fn new(doc: &'a mut Document, page: usize) -> Self {
        let layer = doc
            .pages
            .get(page)
            .map(|p| p.first_layer_id())
            .unwrap_or_else(|| "l1".into());
        Self { doc, page, layer }
    }

    fn add(&mut self, mut node: Node) -> String {
        node.layer = self.layer.clone();
        let id = node.id.clone();
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.nodes.push(node);
        }
        id
    }

    fn shape(&mut self, kind: &str, x: f64, y: f64, w: f64, h: f64, text: &str, fill: &str, stroke: &str) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::shape(id.clone(), kind, x, y, w, h);
        node.text = text.to_string();
        node.style.fill = Fill::solid(fill);
        node.style.stroke = stroke.to_string();
        if matches!(kind, "terminator" | "start_end") {
            node.style.font_size = 13.0;
        }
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
        if let Some(node) = self.doc.pages[self.page].node_mut(&id) {
            f(node);
        }
        id
    }

    fn text(&mut self, text: &str, x: f64, y: f64, w: f64, h: f64, size: f64, color: &str) -> String {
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

    fn bold(&mut self, text: &str, x: f64, y: f64, w: f64, h: f64, size: f64, color: &str) -> String {
        let id = self.text(text, x, y, w, h, size, color);
        if let Some(node) = self.doc.pages[self.page].node_mut(&id) {
            node.style.bold = true;
        }
        id
    }

    fn sticky(&mut self, text: &str, x: f64, y: f64, size: f64, color: &str) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::sticky(id.clone(), text, x, y, size, size, color);
        node.style.text_color = INK.into();
        self.add(node);
        id
    }

    fn frame(&mut self, text: &str, x: f64, y: f64, w: f64, h: f64) -> String {
        let id = self.doc.alloc_id("n");
        let node = Node::frame(id.clone(), text, x, y, w, h);
        self.add(node);
        id
    }

    fn container(&mut self, _text: &str, x: f64, y: f64, w: f64, h: f64, fill: &str, stroke: &str) -> String {
        // Containers are drawn without an inner label; templates place a
        // heading text object so it can be styled and edited independently.
        self.styled("container", x, y, w, h, "", fill, stroke, |n| {
            n.style.radius = 12.0;
            n.style.font_size = 13.0;
            n.style.bold = true;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.stroke_width = 1.0;
        })
    }

    fn connector(&mut self, from: &str, to: &str, routing: Routing, label: &str) -> String {
        self.styled_connector(from, to, routing, label, TEXT, 1.5, Arrow::None, Arrow::Triangle)
    }

    fn dashed_connector(&mut self, from: &str, to: &str, routing: Routing, label: &str) -> String {
        self.styled_connector(from, to, routing, label, "#a9afb8", 1.2, Arrow::None, Arrow::None)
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
            Endpoint::Attached { node: from.into(), side: Anchor::Auto },
            Endpoint::Attached { node: to.into(), side: Anchor::Auto },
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

    fn dot(&mut self, x: f64, y: f64, d: f64, color: &str) -> String {
        self.styled("sticky_dot", x, y, d, d, "", color, "#00000000", |n| {
            n.style.stroke_width = 0.0;
        })
    }
}

// ---------------------------------------------------------------------------
// Templates
// ---------------------------------------------------------------------------

/// Populate the current page with a template. With `new_page` a fresh page is
/// added; otherwise the current page is cleared first.
pub fn apply_template(doc: &mut Document, template: &str, new_page: bool) -> Result<usize, String> {
    if crate::templates_extra::extra_template_def(template).is_some() {
        return crate::templates_extra::apply_extra_template(doc, template, new_page);
    }
    if crate::templates_business::business_template_def(template).is_some() {
        return crate::templates_business::apply_business_template(doc, template, new_page);
    }
    let def = template_def(template)
        .ok_or_else(|| format!("unknown template '{template}'"))?;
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
    if template != "blank" {
        let mut b = Build::new(doc, page_index);
        match template {
            "flowchart" => build_flowchart(&mut b),
            "process_map" => build_process_map(&mut b),
            "mind_map" => build_mind_map(&mut b),
            "org_chart" => build_org_chart(&mut b),
            "wireframe" => build_wireframe(&mut b),
            "retro" => build_retro(&mut b),
            "kanban" => build_kanban(&mut b),
            "swot" => build_swot(&mut b),
            "timeline" => build_timeline(&mut b),
            "venn" => build_venn(&mut b),
            "network" => build_network(&mut b),
            "floor_plan" => build_floor_plan(&mut b),
            "uml" => build_uml(&mut b),
            "er" => build_er(&mut b),
            "journey" => build_journey(&mut b),
            "meeting" => build_meeting(&mut b),
            "brainstorm" => build_brainstorm(&mut b),
            _ => {}
        }
    }
    doc.active_page = page_index;
    doc.touch();
    Ok(page_index)
}

/// Build a standalone document from a template (used for gallery previews).
pub fn template_document(template: &str) -> Document {
    if let Some(doc) = crate::templates_extra::extra_template_document(template) {
        return doc;
    }
    if crate::templates_business::business_template_def(template).is_some() {
        return crate::templates_business::business_template_document(template);
    }
    let name = template_def(template)
        .map(|t| t.name)
        .unwrap_or("Untitled board");
    let mut doc = Document::new(name);
    let _ = apply_template(&mut doc, template, false);
    doc.title = name.to_string();
    doc
}

fn build_flowchart(b: &mut Build) {
    b.frame("Customer onboarding", 36.0, 28.0, 980.0, 600.0);
    b.label("CUSTOMER ONBOARDING", 64.0, 58.0, 320.0, 12.0, "#5d646f");
    b.bold("Sign-up to first value", 64.0, 78.0, 440.0, 40.0, 26.0, INK);
    b.label("A clear, three-step path from new account to an active workspace.", 64.0, 118.0, 560.0, 13.0, MUTED);

    let start = b.shape("terminator", 80.0, 190.0, 140.0, 56.0, "New sign-up", LAVENDER, INK);
    let verify = b.shape("process", 270.0, 190.0, 160.0, 56.0, "Verify email", "#ffffff", INK);
    let profile = b.shape("decision", 480.0, 176.0, 170.0, 84.0, "Profile complete?", YELLOW, INK);
    let invite = b.shape("process", 480.0, 330.0, 170.0, 56.0, "Invite team", LAVENDER, INK);
    let setup = b.shape("process", 270.0, 330.0, 160.0, 56.0, "Set up workspace", "#ffffff", INK);
    let ready = b.shape("terminator", 80.0, 330.0, 140.0, 56.0, "Workspace ready", TEAL, INK);
    b.connector(&start, &verify, Routing::Straight, "");
    b.connector(&verify, &profile, Routing::Straight, "");
    b.connector(&profile, &invite, Routing::Elbow, "Yes");
    b.connector(&profile, &setup, Routing::Elbow, "No");
    b.connector(&setup, &ready, Routing::Straight, "");
    b.connector(&invite, &ready, Routing::Elbow, "");

    b.label("3 steps  ·  about 2 minutes", 80.0, 430.0, 380.0, 12.0, MUTED);
    b.container("Tips", 720.0, 160.0, 260.0, 170.0, "#fafbfc", BORDER);
    b.bold("Make it obvious", 740.0, 184.0, 220.0, 24.0, 15.0, INK);
    b.label("Keep the first run to one clear action. Ask for team details after the first win.", 740.0, 212.0, 220.0, 13.0, MUTED);
    b.sticky("Every extra field costs a sign-up.", 760.0, 380.0, 160.0, PINK);
}

fn build_process_map(b: &mut Build) {
    b.label("PROCESS MAP", 48.0, 36.0, 320.0, 12.0, "#5d646f");
    b.bold("Hire to retire", 48.0, 54.0, 480.0, 40.0, 28.0, INK);
    b.label("Owners, stages and hand-offs for the employee lifecycle.", 48.0, 98.0, 620.0, 13.0, MUTED);

    let lanes = [
        ("People team", 140.0, "#f2f2ff"),
        ("Hiring manager", 280.0, "#ffffff"),
        ("IT & facilities", 420.0, "#f7fbff"),
        ("Finance", 560.0, "#fff9ed"),
    ];
    for (title, y, fill) in lanes {
        b.styled("swimlane", 36.0, y, 960.0, 130.0, title, fill, BORDER, |n| {
            n.style.font_size = 13.0;
            n.style.bold = true;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
        });
    }
    let a = b.shape("process", 200.0, 172.0, 140.0, 56.0, "Open role", "#ffffff", INK);
    let c = b.shape("process", 400.0, 172.0, 140.0, 56.0, "Interview loop", LAVENDER, INK);
    let d = b.shape("decision", 600.0, 160.0, 150.0, 76.0, "Offer approved?", YELLOW, INK);
    let e = b.shape("process", 810.0, 172.0, 140.0, 56.0, "Sign contract", TEAL, INK);
    b.connector(&a, &c, Routing::Straight, "");
    b.connector(&c, &d, Routing::Straight, "");
    b.connector(&d, &e, Routing::Elbow, "Yes");
    let f = b.shape("process", 200.0, 312.0, 140.0, 56.0, "Onboarding plan", "#ffffff", INK);
    let g = b.shape("process", 400.0, 312.0, 140.0, 56.0, "First week", "#ffffff", INK);
    let h = b.shape("process", 600.0, 312.0, 140.0, 56.0, "30-day check-in", LAVENDER, INK);
    let i = b.shape("process", 810.0, 312.0, 140.0, 56.0, "Goal setting", "#ffffff", INK);
    b.connector(&e, &f, Routing::Elbow, "");
    b.connector(&f, &g, Routing::Straight, "");
    b.connector(&g, &h, Routing::Straight, "");
    b.connector(&h, &i, Routing::Straight, "");
    let j = b.shape("process", 200.0, 452.0, 140.0, 56.0, "Laptop + access", "#ffffff", INK);
    let k = b.shape("process", 400.0, 452.0, 140.0, 56.0, "Payroll setup", "#ffffff", INK);
    let l = b.shape("process", 600.0, 452.0, 140.0, 56.0, "Benefits", LAVENDER, INK);
    let m = b.shape("process", 810.0, 452.0, 140.0, 56.0, "Equipment return", TEAL, INK);
    b.dashed_connector(&j, &k, Routing::Straight, "");
    b.dashed_connector(&k, &l, Routing::Straight, "");
    b.dashed_connector(&l, &m, Routing::Straight, "");
    b.label("Hand-off  ·  keep one owner per step", 48.0, 616.0, 420.0, 12.0, MUTED);
}

fn build_mind_map(b: &mut Build) {
    b.label("MIND MAP", 46.0, 34.0, 280.0, 12.0, "#5d646f");
    b.bold("Product discovery", 46.0, 52.0, 500.0, 40.0, 28.0, INK);
    let root = b.styled("mind_root", 380.0, 300.0, 240.0, 90.0, "New product idea", INDIGO, INDIGO, |n| {
        n.style.text_color = "#ffffff".into();
        n.style.bold = true;
        n.style.font_size = 17.0;
    });
    let branches = [
        ("Who is it for?", 60.0, 150.0, "#dedeff", "#4f4fe0"),
        ("What hurts?", 60.0, 330.0, "#ffd6e8", "#bd008d"),
        ("Why now?", 60.0, 510.0, "#fff3d9", "#ab4200"),
        ("How it works", 760.0, 150.0, "#b8f5ed", "#00736a"),
        ("What it costs", 760.0, 330.0, "#cfe4ff", "#005ed0"),
        ("How we win", 760.0, 510.0, "#b1f57f", "#00730a"),
    ];
    let mut ids = Vec::new();
    for (text, x, y, fill, stroke) in branches {
        ids.push(b.shape("mind_branch", x, y, 180.0, 64.0, text, fill, stroke));
    }
    for id in &ids {
        b.styled_connector(id, &root, Routing::Curved, "", "#a9afb8", 1.4, Arrow::None, Arrow::None);
    }
    b.sticky("Talk to five customers before writing a line of code.", 360.0, 500.0, 170.0, PINK);
    b.sticky("The best wedge is a workflow people already do badly.", 400.0, 120.0, 170.0, YELLOW);
}

fn build_org_chart(b: &mut Build) {
    b.label("ORG CHART", 46.0, 34.0, 280.0, 12.0, "#5d646f");
    b.bold("Team structure", 46.0, 52.0, 500.0, 40.0, 28.0, INK);
    b.label("Product & engineering  ·  12 people  ·  2 open roles", 46.0, 94.0, 560.0, 13.0, MUTED);
    let ceo = b.styled("org_person", 370.0, 140.0, 200.0, 80.0, "Maya Chen\nVP Product", "#ffffff", "#a9afb8", |n| {
        n.style.bold = true;
        n.style.align = TextAlign::Left;
    });
    let roles = [
        ("Design", 60.0, 300.0, "Ravi Patel\nDesign lead", LAVENDER),
        ("Engineering", 300.0, 300.0, "Sofia Lind\nEng manager", SKY),
        ("Research", 540.0, 300.0, "Noah Williams\nResearch lead", TEAL),
        ("Data", 780.0, 300.0, "Ava Brooks\nData lead", YELLOW),
    ];
    let mut ids = Vec::new();
    for (_, x, y, text, fill) in roles {
        ids.push(b.styled("org_person", x, y, 190.0, 76.0, text, fill, "#a9afb8", |n| {
            n.style.align = TextAlign::Left;
        }));
    }
    for id in &ids {
        b.styled_connector(&ceo, id, Routing::Elbow, "", "#a9afb8", 1.4, Arrow::None, Arrow::None);
    }
    let leaves = [
        ("Frontend", 210.0, 450.0, "#ffffff"),
        ("Platform", 400.0, 450.0, "#ffffff"),
        ("Product design", 60.0, 450.0, "#ffffff"),
        ("Open role", 590.0, 450.0, "#f2f3f5"),
    ];
    let mut leaf_ids = Vec::new();
    for (text, x, y, fill) in leaves {
        leaf_ids.push(b.style_like("org_role", x, y, 170.0, 60.0, text, fill));
    }
    b.styled_connector(&ids[0], &leaf_ids[2], Routing::Elbow, "", "#a9afb8", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&ids[1], &leaf_ids[0], Routing::Elbow, "", "#a9afb8", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&ids[1], &leaf_ids[1], Routing::Elbow, "", "#a9afb8", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&ids[2], &leaf_ids[3], Routing::Elbow, "", "#a9afb8", 1.3, Arrow::None, Arrow::None);
    b.sticky("Open role: platform engineer. Referrals welcome!", 840.0, 480.0, 160.0, LIME);
}

impl<'a> Build<'a> {
    fn style_like(&mut self, kind: &str, x: f64, y: f64, w: f64, h: f64, text: &str, fill: &str) -> String {
        self.styled(kind, x, y, w, h, text, fill, "#a9afb8", |n| {
            n.style.font_size = 13.0;
        })
    }
}

fn build_wireframe(b: &mut Build) {
    b.label("WIREFRAME", 46.0, 34.0, 280.0, 12.0, "#5d646f");
    b.bold("Mobile checkout", 46.0, 52.0, 500.0, 40.0, 28.0, INK);
    let phone = b.styled("wire_phone", 390.0, 120.0, 300.0, 560.0, "", "#ffffff", "#5d646f", |n| {
        n.style.stroke_width = 2.0;
    });
    let _ = phone;
    b.styled("wire_nav", 414.0, 168.0, 252.0, 44.0, "←  Checkout", "#f2f3f5", "#ced4db", |n| {
        n.style.align = TextAlign::Left;
        n.style.font_size = 12.0;
    });
    b.styled("wire_card", 414.0, 228.0, 252.0, 120.0, "Order summary\n3 items  ·  $84.00", "#ffffff", "#ced4db", |n| {
        n.style.align = TextAlign::Left;
        n.style.valign = VAlign::Bottom;
        n.style.font_size = 12.0;
    });
    b.styled("wire_input", 414.0, 368.0, 252.0, 44.0, "Email address", "#ffffff", "#a9afb8", |n| {
        n.style.align = TextAlign::Left;
        n.style.font_size = 12.0;
    });
    b.styled("wire_input", 414.0, 420.0, 252.0, 44.0, "Card number", "#ffffff", "#a9afb8", |n| {
        n.style.align = TextAlign::Left;
        n.style.font_size = 12.0;
    });
    b.styled("wire_checkbox", 414.0, 480.0, 252.0, 28.0, "Billing same as shipping", "#ffffff", "#00000000", |n| {
        n.style.font_size = 12.0;
    });
    b.styled("wire_button", 414.0, 520.0, 252.0, 48.0, "Pay $84.00", "#4f4fe0", "#4f4fe0", |n| {
        n.style.text_color = "#ffffff".into();
        n.style.bold = true;
        n.style.font_size = 14.0;
    });
    b.label("Add a saved card", 414.0, 580.0, 252.0, 12.0, "#5d646f");
    b.container("Notes", 760.0, 160.0, 250.0, 210.0, "#fafbfc", BORDER);
    b.bold("One decision per screen", 780.0, 182.0, 210.0, 24.0, 15.0, INK);
    b.label("Keep the primary action above the fold. Show the total before the card fields.", 780.0, 210.0, 210.0, 13.0, MUTED);
    b.sticky("Can we offer Apple Pay first?", 780.0, 420.0, 150.0, TEAL);
}

fn build_retro(b: &mut Build) {
    b.label("RETROSPECTIVE", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Sprint 14 retrospective", 48.0, 52.0, 640.0, 40.0, 28.0, INK);
    b.label("What went well, what to improve, and what we'll try next.", 48.0, 94.0, 620.0, 13.0, MUTED);
    let cols = [
        ("Went well", 40.0, "#fff7fb", "#f76da7"),
        ("To improve", 380.0, "#f2f2ff", "#7c78ff"),
        ("Actions", 720.0, "#e5fffc", "#00b098"),
    ];
    for (title, x, fill, accent) in cols {
        b.container(title, x, 136.0, 320.0, 470.0, fill, accent);
        b.bold(title, x + 20.0, 158.0, 260.0, 28.0, 17.0, INK);
    }
    let notes_left = [
        ("Pairing on the checkout bug saved a day.", PINK, 150.0),
        ("Demo feedback was specific and kind.", YELLOW, 330.0),
        ("New stand-up format kept it to 12 min.", LIME, 500.0),
    ];
    for (text, color, y) in notes_left {
        b.sticky(text, 64.0, y, 130.0, color);
    }
    let notes_mid = [
        ("Too many hand-offs in the release checklist.", SKY, 150.0),
        ("Design review happens after build.", PINK, 330.0),
        ("Staging data is out of date.", YELLOW, 500.0),
    ];
    for (text, color, y) in notes_mid {
        b.sticky(text, 410.0, y, 130.0, color);
    }
    let notes_right = [
        ("One owner per release step.", LAVENDER, 150.0),
        ("Review designs before sprint planning.", TEAL, 330.0),
        ("Refresh staging data every Monday.", LIME, 500.0),
    ];
    for (text, color, y) in notes_right {
        b.sticky(text, 750.0, y, 130.0, color);
    }
    b.styled("sticky_dot", 174.0, 262.0, 22.0, 22.0, "", INDIGO, "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.styled("sticky_dot", 196.0, 262.0, 22.0, 22.0, "", INDIGO, "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.styled("sticky_dot", 520.0, 442.0, 22.0, 22.0, "", "#bd008d", "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.label("Dot vote your top priority before we leave.", 48.0, 630.0, 500.0, 12.0, MUTED);
    let c1 = Comment {
        id: "m-comment-1".into(), text: "Can we timebox this to 45 minutes?".into(),
        author: "Maya".into(), x: 64.0, y: 620.0, node: None, resolved: false, created_at: now_ts(),
    };
    let page = &mut b.doc.pages[b.page];
    page.comments.push(c1);
}

fn build_kanban(b: &mut Build) {
    b.label("SPRINT BOARD", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Sprint 15", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    b.label("Two weeks  ·  5 people  ·  ends Friday", 48.0, 94.0, 520.0, 13.0, MUTED);
    let cols = [("To do", 40.0, "#fafbfc", "#a9afb8"), ("In progress", 380.0, "#f2f2ff", "#7c78ff"), ("Done", 720.0, "#e5fffc", "#00b098")];
    for (title, x, fill, accent) in cols {
        b.container(title, x, 140.0, 320.0, 470.0, fill, accent);
        b.bold(title, x + 20.0, 162.0, 220.0, 28.0, 16.0, INK);
    }
    let cards = [
        ("Add SSO to admin", 64.0, 206.0, "#ffffff", "#dfe3e8"),
        ("Audit empty states", 64.0, 330.0, "#ffffff", "#dfe3e8"),
        ("Mobile nav polish", 64.0, 454.0, "#ffffff", "#dfe3e8"),
        ("Checkout redesign", 404.0, 206.0, LAVENDER, "#a7a6ff"),
        ("Billing emails", 404.0, 330.0, SKY, "#6db1ff"),
        ("Team permissions", 744.0, 206.0, TEAL, "#77e5d7"),
        ("Improve onboarding copy", 744.0, 330.0, LIME, "#8af042"),
    ];
    for (text, x, y, fill, stroke) in cards {
        b.styled("card", x, y, 272.0, 88.0, text, fill, stroke, |n| {
            n.style.font_size = 14.0;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.bold = true;
        });
    }
    b.sticky("Blocked: waiting on legal review.", 744.0, 470.0, 140.0, PINK);
}

fn build_swot(b: &mut Build) {
    b.label("STRATEGY", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("SWOT analysis", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    let quads = [
        ("Strengths", 40.0, 130.0, "#e5fffc", "#00b098", TEAL),
        ("Weaknesses", 530.0, 130.0, "#fff7fb", "#bd008d", PINK),
        ("Opportunities", 40.0, 400.0, "#f2f2ff", "#4f4fe0", LAVENDER),
        ("Threats", 530.0, 400.0, "#fff9ed", "#eb5a00", YELLOW),
    ];
    for (title, x, y, fill, accent, sticky) in quads {
        b.container(title, x, y, 470.0, 240.0, fill, accent);
        b.bold(title, x + 20.0, y + 18.0, 300.0, 28.0, 17.0, INK);
        b.sticky("Add a signal here", x + 30.0, y + 80.0, 120.0, sticky);
    }
    b.sticky("Loved by power users", 80.0, 218.0, 100.0, LIME);
    b.sticky("Setup takes a week", 570.0, 218.0, 100.0, PINK);
    b.sticky("Teams want templates", 80.0, 488.0, 100.0, LAVENDER);
    b.sticky("Free tools are 'good enough'", 570.0, 488.0, 100.0, YELLOW);
}

fn build_timeline(b: &mut Build) {
    b.label("PLANNING", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Launch timeline", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    b.label("Q4 launch  ·  marketing, product and support", 48.0, 94.0, 620.0, 13.0, MUTED);
    let line = b.styled("rectangle", 80.0, 300.0, 960.0, 2.0, "", "#a9afb8", "#00000000", |n| {
        n.style.stroke_width = 0.0;
    });
    let _ = line;
    let points = [
        ("Nov 4", "Beta invites", 100.0, LAVENDER, "#4f4fe0"),
        ("Nov 18", "Docs + pricing", 300.0, TEAL, "#00736a"),
        ("Dec 2", "Public launch", 500.0, ORANGE, "#ab4200"),
        ("Dec 10", "Customer webinar", 700.0, PINK, "#bd008d"),
        ("Jan 8", "Retro + roadmap", 900.0, LIME, "#00730a"),
    ];
    for (date, title, x, fill, stroke) in points {
        b.label(date, x - 20.0, 236.0, 120.0, 12.0, MUTED);
        b.styled("circle", x, 276.0, 50.0, 50.0, "", fill, stroke, |n| {
            n.style.stroke_width = 2.0;
        });
        b.bold(title, x - 40.0, 350.0, 160.0, 44.0, 14.0, INK);
        b.label("Owner: product", x - 30.0, 394.0, 120.0, 11.0, MUTED);
    }
    b.container("", 80.0, 480.0, 460.0, 170.0, "#fafbfc", BORDER);
    b.bold("Milestone checklist", 100.0, 500.0, 300.0, 26.0, 15.0, INK);
    b.label("Before public launch\n·  Security review signed off\n·  Support macros updated\n·  Status page live", 100.0, 530.0, 400.0, 12.0, MUTED);
    b.sticky("Launch is a moment, not a day.", 700.0, 470.0, 160.0, YELLOW);
}

fn build_venn(b: &mut Build) {
    b.label("STRATEGY", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Value proposition", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    b.styled("venn_three", 180.0, 150.0, 640.0, 470.0, "", "#7c78ff", "#4f4fe0", |n| {
        n.style.fill = Fill::Solid { color: "#7c78ff".into() };
        n.style.stroke_width = 2.0;
    });
    b.bold("What we do best", 250.0, 190.0, 220.0, 40.0, 15.0, INK);
    b.bold("What customers need", 250.0, 500.0, 240.0, 40.0, 15.0, INK);
    b.bold("What competitors miss", 540.0, 500.0, 260.0, 40.0, 15.0, INK);
    b.styled("rounded_rectangle", 400.0, 340.0, 220.0, 70.0, "Fast setup, no admin", "#ffffff", "#4f4fe0", |n| {
        n.style.shadow = true;
        n.style.bold = true;
    });
    b.sticky("Test this with five buyers.", 900.0, 220.0, 140.0, YELLOW);
    b.sticky("The overlap is the pitch.", 900.0, 400.0, 140.0, PINK);
}

fn build_network(b: &mut Build) {
    b.label("ARCHITECTURE", 48.0, 34.0, 320.0, 12.0, "#5d646f");
    b.bold("Cloud architecture", 48.0, 52.0, 540.0, 40.0, 28.0, INK);
    b.label("Public edge, private services and a managed data layer.", 48.0, 94.0, 640.0, 13.0, MUTED);
    let user = b.styled("net_user", 60.0, 290.0, 80.0, 120.0, "Customer", "#ffffff", "#3a414a", |n| {
        n.style.stroke_width = 1.6;
    });
    let cloud = b.styled("cloud", 220.0, 260.0, 200.0, 120.0, "CDN + WAF", SKY, "#005ed0", |n| {
        n.style.stroke_width = 1.6;
    });
    let fw = b.styled("net_firewall", 500.0, 260.0, 150.0, 110.0, "", "#fff3d9", "#eb5a00", |n| {
        n.style.stroke_width = 1.6;
    });
    let lb = b.styled("net_switch", 720.0, 270.0, 160.0, 80.0, "Load balancer", "#ffffff", "#3a414a", |n| {
        n.style.stroke_width = 1.6;
    });
    b.styled_connector(&user, &cloud, Routing::Straight, "HTTPS", "#5d646f", 1.4, Arrow::None, Arrow::Triangle);
    b.styled_connector(&cloud, &fw, Routing::Straight, "", "#5d646f", 1.4, Arrow::None, Arrow::Triangle);
    b.styled_connector(&fw, &lb, Routing::Straight, "TLS", "#5d646f", 1.4, Arrow::None, Arrow::Triangle);
    let api = b.styled("net_server", 680.0, 430.0, 110.0, 140.0, "API", LAVENDER, "#4f4fe0", |n| {
        n.style.stroke_width = 1.6;
    });
    let db = b.styled("net_database", 860.0, 430.0, 110.0, 140.0, "Postgres", TEAL, "#00736a", |n| {
        n.style.stroke_width = 1.6;
    });
    b.styled_connector(&lb, &api, Routing::Elbow, "", "#5d646f", 1.4, Arrow::None, Arrow::Triangle);
    b.styled_connector(&api, &db, Routing::Straight, "SQL", "#5d646f", 1.4, Arrow::None, Arrow::Triangle);
    b.container("", 60.0, 470.0, 380.0, 130.0, "#fafbfc", BORDER);
    b.bold("Observability", 80.0, 490.0, 300.0, 26.0, 15.0, INK);
    b.label("Logs, metrics and traces\nEverything tagged by service and team.", 80.0, 522.0, 340.0, 12.0, MUTED);
    b.sticky("Start with one region; earn the second.", 300.0, 120.0, 170.0, YELLOW);
}

fn build_floor_plan(b: &mut Build) {
    b.label("FLOOR PLAN", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Studio office", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    b.styled("floor_room", 50.0, 130.0, 560.0, 420.0, "Studio", "#ffffff", "#3a414a", |n| {
        n.style.stroke_width = 2.0;
    });
    b.styled("floor_room", 620.0, 130.0, 300.0, 200.0, "Meeting room", "#fafbfc", "#3a414a", |n| {
        n.style.stroke_width = 2.0;
    });
    b.styled("floor_room", 620.0, 340.0, 300.0, 210.0, "Kitchen", "#fff9ed", "#3a414a", |n| {
        n.style.stroke_width = 2.0;
    });
    b.styled("floor_door", 580.0, 300.0, 40.0, 12.0, "", "#3a414a", "#3a414a", |n| {
        n.style.stroke_width = 2.0;
    });
    let _ = b.styled("floor_table", 420.0, 200.0, 120.0, 80.0, "4 seats", "#ffffff", "#a9afb8", |n| {
        n.style.stroke_width = 1.4;
    });
    for i in 0..4 {
        b.styled("floor_desk", 90.0 + (i % 2) as f64 * 190.0, 200.0 + (i / 2) as f64 * 140.0, 130.0, 60.0, "Desk", "#ffffff", "#a9afb8", |n| {
            n.style.stroke_width = 1.2;
        });
    }
    for (x, y) in [(90.0, 480.0), (160.0, 480.0), (670.0, 300.0), (800.0, 500.0)] {
        b.styled("floor_plant", x, y, 42.0, 42.0, "", "#b1f57f", "#00730a", |n| {
            n.style.stroke_width = 1.2;
        });
    }
    b.label("12 desks  ·  2 meeting rooms  ·  1 kitchen", 640.0, 570.0, 300.0, 12.0, MUTED);
    b.sticky("Add a quiet booth here.", 630.0, 178.0, 110.0, TEAL);
}

fn build_uml(b: &mut Build) {
    b.label("UML CLASS DIAGRAM", 48.0, 34.0, 320.0, 12.0, "#5d646f");
    b.bold("Order system", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    let customer = b.styled("uml_class", 60.0, 160.0, 230.0, 150.0, "Customer\n+ id: UUID\n+ email: String", "#ffffff", "#3a414a", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let order = b.styled("uml_class", 380.0, 160.0, 230.0, 150.0, "Order\n+ id: UUID\n+ total: Money\n+ placedAt: Date", LAVENDER, "#4f4fe0", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let line = b.styled("uml_class", 700.0, 160.0, 230.0, 150.0, "OrderLine\n+ sku: String\n+ qty: Int\n+ price: Money", TEAL, "#00736a", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let payment = b.styled("uml_class", 380.0, 410.0, 230.0, 140.0, "Payment\n+ method: String\n+ status: Status", YELLOW, "#ab4200", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let base = b.styled("uml_class", 700.0, 410.0, 230.0, 140.0, "Discount\n+ code: String\n+ percent: Float", "#ffffff", "#3a414a", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    b.styled_connector(&customer, &order, Routing::Straight, "places 1..*", "#5d646f", 1.3, Arrow::None, Arrow::Open);
    b.styled_connector(&order, &line, Routing::Straight, "contains 1..*", "#5d646f", 1.3, Arrow::None, Arrow::Open);
    b.styled_connector(&order, &payment, Routing::Elbow, "paid by", "#5d646f", 1.3, Arrow::None, Arrow::Open);
    b.styled_connector(&payment, &base, Routing::Elbow, "applies", "#a9afb8", 1.2, Arrow::None, Arrow::Triangle);
    b.sticky("Do we need a Guest customer type?", 80.0, 420.0, 150.0, PINK);
}

fn build_er(b: &mut Build) {
    b.label("ER DIAGRAM", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Bookstore schema", 48.0, 52.0, 500.0, 40.0, 28.0, INK);
    let author = b.styled("er_entity", 60.0, 150.0, 200.0, 130.0, "Author\nid  ·  name  ·  bio", "#ffffff", "#3a414a", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let book = b.styled("er_entity", 400.0, 150.0, 220.0, 130.0, "Book\nid  ·  title  ·  isbn\nprice  ·  author_id", LAVENDER, "#4f4fe0", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let review = b.styled("er_entity", 740.0, 150.0, 200.0, 130.0, "Review\nid  ·  rating  ·  body", "#ffffff", "#3a414a", |n| {
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.font_size = 12.0;
    });
    let writes = b.styled("er_relationship", 250.0, 380.0, 200.0, 110.0, "writes", TEAL, "#00736a", |n| {
        n.style.font_size = 13.0;
    });
    let has = b.styled("er_relationship", 590.0, 380.0, 200.0, 110.0, "has", YELLOW, "#ab4200", |n| {
        n.style.font_size = 13.0;
    });
    b.styled_connector(&author, &writes, Routing::Elbow, "1", "#5d646f", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&writes, &book, Routing::Elbow, "N", "#5d646f", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&book, &has, Routing::Elbow, "1", "#5d646f", 1.3, Arrow::None, Arrow::None);
    b.styled_connector(&has, &review, Routing::Elbow, "N", "#5d646f", 1.3, Arrow::None, Arrow::None);
    b.sticky("Reviews need a moderation state.", 760.0, 360.0, 150.0, PINK);
}

fn build_journey(b: &mut Build) {
    b.label("CUSTOMER JOURNEY", 48.0, 34.0, 320.0, 12.0, "#5d646f");
    b.bold("From first touch to renewal", 48.0, 52.0, 620.0, 40.0, 28.0, INK);
    b.label("Stage, touchpoint and the moment that decides the next step.", 48.0, 94.0, 640.0, 13.0, MUTED);
    let stages = [
        ("Discover", 40.0, "#f2f2ff", "#4f4fe0", "Blog + community"),
        ("Evaluate", 280.0, "#e5fffc", "#00736a", "Trial + demo"),
        ("Adopt", 520.0, "#fff9ed", "#ab4200", "Onboarding"),
        ("Expand", 760.0, "#fff7fb", "#bd008d", "Team rollout"),
    ];
    for (title, x, fill, accent, touch) in stages {
        b.container(title, x, 140.0, 210.0, 420.0, fill, accent);
        b.bold(title, x + 16.0, 160.0, 180.0, 30.0, 18.0, INK);
        b.label(touch, x + 16.0, 194.0, 180.0, 12.0, MUTED);
        b.sticky("Add a customer quote", x + 20.0, 240.0, 120.0, "#ffffff");
        b.styled("sticky_dot", x + 160.0, 250.0, 18.0, 18.0, "", accent, "#00000000", |n| { n.style.stroke_width = 0.0; });
    }
    b.label("Moment that matters", 40.0, 590.0, 240.0, 12.0, MUTED);
    b.bold("The first shared board is the aha moment.", 220.0, 584.0, 620.0, 28.0, 14.0, INK);
}

fn build_meeting(b: &mut Build) {
    b.label("MEETING NOTES", 48.0, 34.0, 320.0, 12.0, "#5d646f");
    b.bold("Weekly product sync", 48.0, 52.0, 520.0, 40.0, 28.0, INK);
    b.label("Tuesday  ·  30 minutes  ·  owner: Maya", 48.0, 94.0, 500.0, 13.0, MUTED);
    b.container("Agenda", 40.0, 140.0, 330.0, 400.0, "#fafbfc", BORDER);
    b.bold("Agenda", 60.0, 162.0, 250.0, 28.0, 16.0, INK);
    b.label("1. Launch readiness\n2. Open design questions\n3. Customer signal\n4. Decisions", 60.0, 200.0, 280.0, 14.0, MUTED);
    b.container("Decisions", 400.0, 140.0, 330.0, 400.0, "#f2f2ff", "#4f4fe0");
    b.bold("Decisions", 420.0, 162.0, 250.0, 28.0, 16.0, INK);
    b.sticky("Ship onboarding without SSO.", 426.0, 210.0, 130.0, LAVENDER);
    b.sticky("Move pricing page to next sprint.", 568.0, 280.0, 130.0, TEAL);
    b.container("Next steps", 760.0, 140.0, 330.0, 400.0, "#fff9ed", "#ab4200");
    b.bold("Next steps", 780.0, 162.0, 250.0, 28.0, 16.0, INK);
    b.styled("wire_checkbox", 780.0, 210.0, 270.0, 30.0, "Send launch checklist", "#ffffff", "#00000000", |n| { n.style.font_size = 13.0; });
    b.styled("wire_checkbox", 780.0, 254.0, 270.0, 30.0, "Book five customer calls", "#ffffff", "#00000000", |n| { n.style.font_size = 13.0; });
    b.styled("wire_checkbox", 780.0, 298.0, 270.0, 30.0, "Update the pricing draft", "#ffffff", "#00000000", |n| { n.style.font_size = 13.0; });
    b.label("Parking lot: analytics migration, admin roles, Q1 hiring.", 60.0, 590.0, 720.0, 12.0, MUTED);
}

fn build_brainstorm(b: &mut Build) {
    b.label("BRAINSTORM", 48.0, 34.0, 300.0, 12.0, "#5d646f");
    b.bold("Big ideas for next quarter", 48.0, 52.0, 640.0, 40.0, 28.0, INK);
    b.label("No bad ideas. Dot vote at the end.", 48.0, 94.0, 500.0, 13.0, MUTED);
    let notes = [
        ("What if onboarding was a shared board?", PINK, 60.0, 150.0),
        ("Templates for the first five minutes.", YELLOW, 280.0, 190.0),
        ("A weekly ritual customers look forward to.", TEAL, 500.0, 160.0),
        ("Make the empty canvas feel inviting.", LAVENDER, 720.0, 200.0),
        ("Let one person invite the whole team.", LIME, 100.0, 360.0),
        ("Show progress, not settings.", SKY, 330.0, 400.0),
        ("A gallery of real customer boards.", ORANGE, 560.0, 380.0),
        ("Ship the smallest delightful thing.", PINK, 800.0, 420.0),
    ];
    for (text, color, x, y) in notes {
        b.sticky(text, x, y, 150.0, color);
    }
    b.styled("sticky_dot", 190.0, 292.0, 22.0, 22.0, "", INDIGO, "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.styled("sticky_dot", 214.0, 292.0, 22.0, 22.0, "", INDIGO, "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.styled("sticky_dot", 630.0, 320.0, 22.0, 22.0, "", INDIGO, "#00000000", |n| { n.style.stroke_width = 0.0; });
    b.label("Vote with dots  ·  three votes each", 60.0, 600.0, 420.0, 12.0, MUTED);
}

// ---------------------------------------------------------------------------
// Sample document
// ---------------------------------------------------------------------------

pub fn sample_document() -> Document {
    let mut doc = Document::new("ChartCraft sample board");
    doc.description = "A sample workspace showing flowcharts, whiteboard sticky notes and a launch plan.".into();
    doc.title = "ChartCraft sample board".into();
    {
        let mut b = Build::new(&mut doc, 0);
        build_sample_launch(&mut b);
    }
    doc.add_page("Sprint retro");
    {
        let mut b = Build::new(&mut doc, 1);
        build_retro(&mut b);
    }
    doc.active_page = 0;
    doc.touch();
    doc
}

fn build_sample_launch(b: &mut Build) {
    b.frame("Launch workspace", 36.0, 24.0, 1160.0, 700.0);
    b.label("PRODUCT LAUNCH  ·  Q4", 64.0, 52.0, 360.0, 12.0, "#5d646f");
    b.bold("Make the first week count", 64.0, 72.0, 720.0, 44.0, 30.0, INK);
    b.label("Onboarding flow, launch checklist and the milestones that keep us honest.", 64.0, 116.0, 760.0, 14.0, MUTED);
    b.styled("rounded_rectangle", 880.0, 58.0, 120.0, 30.0, "In progress", TEAL, "#00736a", |n| {
        n.style.font_size = 11.0; n.style.bold = true; n.style.stroke_width = 1.0;
    });
    b.styled("sticky", 1030.0, 42.0, 140.0, 120.0, "Ship the story, not just the feature.", "#fff3d9", "#00000000", |n| {
        n.rotation = 2.0;
        n.style.font_size = 13.0;
    });

    // Flow panel
    b.styled("container", 60.0, 160.0, 520.0, 310.0, "Customer onboarding", "#fafbfc", BORDER, |n| {
        n.style.radius = 12.0; n.style.font_size = 13.0; n.style.bold = true;
        n.style.align = TextAlign::Left; n.style.valign = VAlign::Top; n.style.stroke_width = 1.0;
    });
    let start = b.shape("terminator", 84.0, 226.0, 120.0, 48.0, "Sign up", LAVENDER, "#4f4fe0");
    let verify = b.shape("process", 236.0, 226.0, 130.0, 48.0, "Verify email", "#ffffff", INK);
    let decision = b.shape("decision", 400.0, 214.0, 130.0, 72.0, "Profile complete?", YELLOW, "#ab4200");
    let invite = b.shape("process", 400.0, 340.0, 130.0, 48.0, "Invite team", LAVENDER, "#4f4fe0");
    let setup = b.shape("process", 236.0, 340.0, 130.0, 48.0, "Set up workspace", "#ffffff", INK);
    let ready = b.shape("terminator", 84.0, 340.0, 120.0, 48.0, "Ready", TEAL, "#00736a");
    b.connector(&start, &verify, Routing::Straight, "");
    b.connector(&verify, &decision, Routing::Straight, "");
    b.connector(&decision, &invite, Routing::Elbow, "Yes");
    b.connector(&decision, &setup, Routing::Elbow, "No");
    b.connector(&setup, &ready, Routing::Straight, "");
    b.connector(&invite, &ready, Routing::Elbow, "");
    b.label("3 steps  ·  about 2 minutes", 84.0, 428.0, 300.0, 12.0, MUTED);

    // Checklist panel
    b.styled("container", 606.0, 160.0, 566.0, 310.0, "", "#ffffff", BORDER, |n| {
        n.style.radius = 12.0; n.style.stroke_width = 1.0;
    });
    b.bold("Launch checklist", 630.0, 180.0, 300.0, 26.0, 16.0, INK);
    b.label("6 of 10 complete", 1000.0, 184.0, 140.0, 12.0, MUTED);
    b.styled("rounded_rectangle", 630.0, 214.0, 500.0, 8.0, "", "#f2f3f5", "#00000000", |n| {
        n.style.stroke_width = 0.0; n.style.radius = 4.0;
    });
    b.styled("rounded_rectangle", 630.0, 214.0, 300.0, 8.0, "", "#00c2a8", "#00000000", |n| {
        n.style.stroke_width = 0.0; n.style.radius = 4.0;
    });
    let tasks = [
        ("Finalise messaging", true, 252.0),
        ("Publish docs and pricing", true, 292.0),
        ("Brief the support team", true, 332.0),
        ("Line up launch webinar", false, 372.0),
    ];
    for (text, done, y) in tasks {
        b.styled("circle", 632.0, y, 18.0, 18.0, "", if done { "#00c2a8" } else { "#ffffff" }, if done { "#009985" } else { "#a9afb8" }, |n| {
            n.style.stroke_width = 1.4;
        });
        if done {
            b.styled("check", 632.0, y, 18.0, 18.0, "", "#ffffff", "#ffffff", |n| {
                n.style.stroke_width = 2.0;
            });
        }
        b.text(text, 660.0, y - 2.0, 320.0, 24.0, 13.0, if done { MUTED } else { INK });
        b.label(if done { "Done" } else { "This week" }, 1040.0, y + 1.0, 80.0, 11.0, MUTED);
    }
    b.label("Owner  ·  Product marketing", 630.0, 430.0, 400.0, 11.0, MUTED);

    // Timeline panel
    b.styled("container", 60.0, 500.0, 1112.0, 200.0, "", "#fafbfc", BORDER, |n| {
        n.style.radius = 12.0; n.style.stroke_width = 1.0;
    });
    b.bold("Launch timeline", 84.0, 520.0, 320.0, 26.0, 16.0, INK);
    b.styled("rounded_rectangle", 110.0, 598.0, 1024.0, 2.0, "", "#ced4db", "#00000000", |n| {
        n.style.stroke_width = 0.0;
    });
    let milestones = [
        ("Nov", "Beta invites", 156.0, LAVENDER, "#4f4fe0"),
        ("Dec", "Docs + pricing", 366.0, SKY, "#005ed0"),
        ("Jan", "Public launch", 576.0, ORANGE, "#ab4200"),
        ("Feb", "Webinar", 786.0, PINK, "#bd008d"),
        ("Mar", "Retro", 996.0, LIME, "#00730a"),
    ];
    for (date, title, x, fill, stroke) in milestones {
        b.label(date, x - 12.0, 548.0, 80.0, 12.0, MUTED);
        b.styled("circle", x, 580.0, 38.0, 38.0, "", fill, stroke, |n| {
            n.style.stroke_width = 2.0;
        });
        b.bold(title, x - 36.0, 638.0, 150.0, 26.0, 13.0, INK);
    }
    b.label("Owners: product, marketing, support", 84.0, 670.0, 400.0, 11.0, MUTED);
}

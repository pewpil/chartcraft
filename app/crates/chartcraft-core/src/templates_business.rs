//! Business, strategy, UX and education templates.
//!
//! Additional diagram types beyond the starter boards in [`crate::templates`]:
//! mind and concept maps, journey and empathy maps, the Business Model Canvas,
//! SWOT, OKRs, decision trees, fishbones, SIPOC, RACI, storyboards, Gantt and
//! PERT plans, sitemaps, family trees, Kanban and sprint rituals, quarterly
//! planning, workshops and classroom activities.
//!
//! Everything is built from ordinary nodes and connectors so every board stays
//! fully editable. The metadata mirrors [`crate::templates::TemplateDef`], so
//! the gallery can merge [`BUSINESS_TEMPLATES`] with the starter templates.

use crate::model::*;
use crate::templates::TemplateDef;

// ---------------------------------------------------------------------------
// Metadata
// ---------------------------------------------------------------------------

/// A business-template entry for coverage reporting and gallery filtering.
///
/// `id` is the stable diagram-type id, while `template_id` is the id of the
/// concrete [`TemplateDef`] in [`BUSINESS_TEMPLATES`]. Keeping them separate
/// lets callers talk about "a fishbone" without hard-coding the builder name.
#[derive(Clone, Copy, Debug)]
pub struct BusinessDiagramType {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub template_id: &'static str,
}

/// Categories used by the business templates. These reuse the existing gallery
/// categories so the templates can be merged without new filter chrome.
pub const BUSINESS_TEMPLATE_CATEGORIES: &[&str] =
    &["Whiteboard", "Strategy", "Planning", "Design"];

/// Every business/strategy/UX/education diagram type in this module.
pub const BUSINESS_DIAGRAM_TYPES: &[BusinessDiagramType] = &[
    BusinessDiagramType { id: "mind_map", name: "Mind map", category: "Whiteboard", template_id: "biz_mind_map" },
    BusinessDiagramType { id: "concept_map", name: "Concept map", category: "Whiteboard", template_id: "biz_concept_map" },
    BusinessDiagramType { id: "user_journey", name: "User journey map", category: "Design", template_id: "biz_user_journey" },
    BusinessDiagramType { id: "empathy_map", name: "Empathy map", category: "Design", template_id: "biz_empathy_map" },
    BusinessDiagramType { id: "business_model_canvas", name: "Business Model Canvas", category: "Strategy", template_id: "biz_business_model_canvas" },
    BusinessDiagramType { id: "swot", name: "SWOT analysis", category: "Strategy", template_id: "biz_swot" },
    BusinessDiagramType { id: "okr", name: "OKR planning", category: "Strategy", template_id: "biz_okr" },
    BusinessDiagramType { id: "decision_tree", name: "Decision tree", category: "Strategy", template_id: "biz_decision_tree" },
    BusinessDiagramType { id: "fishbone", name: "Fishbone diagram", category: "Strategy", template_id: "biz_fishbone" },
    BusinessDiagramType { id: "sipoc", name: "SIPOC process map", category: "Planning", template_id: "biz_sipoc" },
    BusinessDiagramType { id: "raci", name: "RACI matrix", category: "Planning", template_id: "biz_raci" },
    BusinessDiagramType { id: "storyboard", name: "Storyboard", category: "Design", template_id: "biz_storyboard" },
    BusinessDiagramType { id: "gantt", name: "Gantt timeline", category: "Planning", template_id: "biz_gantt" },
    BusinessDiagramType { id: "pert", name: "PERT network", category: "Planning", template_id: "biz_pert" },
    BusinessDiagramType { id: "sitemap", name: "Sitemap", category: "Design", template_id: "biz_sitemap" },
    BusinessDiagramType { id: "family_tree", name: "Family tree", category: "Whiteboard", template_id: "biz_family_tree" },
    BusinessDiagramType { id: "kanban", name: "Kanban board", category: "Planning", template_id: "biz_kanban" },
    BusinessDiagramType { id: "sprint_retrospective", name: "Sprint retrospective", category: "Whiteboard", template_id: "biz_sprint_retro" },
    BusinessDiagramType { id: "sprint_planning", name: "Sprint planning", category: "Planning", template_id: "biz_sprint_planning" },
    BusinessDiagramType { id: "sprint_estimation", name: "Sprint estimation", category: "Planning", template_id: "biz_sprint_estimation" },
    BusinessDiagramType { id: "quarterly_planning", name: "Quarterly planning", category: "Strategy", template_id: "biz_quarterly_planning" },
    BusinessDiagramType { id: "workshop_agenda", name: "Workshop agenda", category: "Whiteboard", template_id: "biz_workshop_agenda" },
    BusinessDiagramType { id: "class_activity", name: "Class activity", category: "Whiteboard", template_id: "biz_class_activity" },
];

/// Gallery-ready definitions. Names, categories and ids match
/// [`BUSINESS_DIAGRAM_TYPES`] one-for-one.
pub const BUSINESS_TEMPLATES: &[TemplateDef] = &[
    TemplateDef { id: "biz_mind_map", name: "Mind map", category: "Whiteboard", description: "Branch a central idea into themes, evidence and next steps.", accent: "#00c2a8" },
    TemplateDef { id: "biz_concept_map", name: "Concept map", category: "Whiteboard", description: "Connect concepts with labelled propositions to explain a system.", accent: "#4f4fe0" },
    TemplateDef { id: "biz_user_journey", name: "User journey map", category: "Design", description: "Stages, touchpoints, emotions and pain points across current and future states.", accent: "#f765d3" },
    TemplateDef { id: "biz_empathy_map", name: "Empathy map", category: "Design", description: "What a customer says, thinks, does and feels, around one persona.", accent: "#ffca73" },
    TemplateDef { id: "biz_business_model_canvas", name: "Business Model Canvas", category: "Strategy", description: "Nine blocks that describe how a business creates and captures value.", accent: "#eb5a00" },
    TemplateDef { id: "biz_swot", name: "SWOT analysis", category: "Strategy", description: "Strengths, weaknesses, opportunities and threats with strategy prompts.", accent: "#eb5a00" },
    TemplateDef { id: "biz_okr", name: "OKR planning", category: "Strategy", description: "One objective, three measurable key results and the initiatives behind them.", accent: "#4f4fe0" },
    TemplateDef { id: "biz_decision_tree", name: "Decision tree", category: "Strategy", description: "A branching tree of choices, criteria and outcomes.", accent: "#7c78ff" },
    TemplateDef { id: "biz_fishbone", name: "Fishbone diagram", category: "Strategy", description: "Six cause categories around one effect, for root-cause analysis.", accent: "#bd008d" },
    TemplateDef { id: "biz_sipoc", name: "SIPOC process map", category: "Planning", description: "Suppliers, inputs, process, outputs and customers on one page.", accent: "#00b098" },
    TemplateDef { id: "biz_raci", name: "RACI matrix", category: "Planning", description: "Roles and responsibilities for every task, with a clear legend.", accent: "#2888fa" },
    TemplateDef { id: "biz_storyboard", name: "Storyboard", category: "Design", description: "Six frames from problem to outcome for product and service stories.", accent: "#a9afb8" },
    TemplateDef { id: "biz_gantt", name: "Gantt timeline", category: "Planning", description: "Tasks, dependencies and milestones across an eight-week plan.", accent: "#4f4fe0" },
    TemplateDef { id: "biz_pert", name: "PERT network", category: "Planning", description: "A dependency network with durations, floats and the critical path.", accent: "#00c2a8" },
    TemplateDef { id: "biz_sitemap", name: "Sitemap", category: "Design", description: "Site sections and child pages for information architecture reviews.", accent: "#005ed0" },
    TemplateDef { id: "biz_family_tree", name: "Family tree", category: "Whiteboard", description: "Generations, partners and children with clear relationship lines.", accent: "#ffb050" },
    TemplateDef { id: "biz_kanban", name: "Kanban board", category: "Planning", description: "Backlog, to do, in progress and done, with WIP limits and owners.", accent: "#54c45e" },
    TemplateDef { id: "biz_sprint_retro", name: "Sprint retrospective", category: "Whiteboard", description: "Liked, learned, lacked and longed for, with dot votes and actions.", accent: "#f76da7" },
    TemplateDef { id: "biz_sprint_planning", name: "Sprint planning", category: "Planning", description: "Sprint goal, committed backlog, capacity and definition of done.", accent: "#7c78ff" },
    TemplateDef { id: "biz_sprint_estimation", name: "Sprint estimation", category: "Planning", description: "Planning poker scale, assumptions and a split-or-commit decision.", accent: "#ffca73" },
    TemplateDef { id: "biz_quarterly_planning", name: "Quarterly planning", category: "Strategy", description: "Now, next and later bets with owners, dependencies and big-room rules.", accent: "#eb5a00" },
    TemplateDef { id: "biz_workshop_agenda", name: "Workshop agenda", category: "Whiteboard", description: "Timed agenda, roles, decisions and actions for a working session.", accent: "#ffb050" },
    TemplateDef { id: "biz_class_activity", name: "Class activity", category: "Whiteboard", description: "Lesson flow, objectives, group roles and an exit ticket.", accent: "#54c45e" },
];

pub fn business_template_def(template_id: &str) -> Option<&'static TemplateDef> {
    BUSINESS_TEMPLATES.iter().find(|t| t.id == template_id)
}

pub fn business_diagram_type(id: &str) -> Option<&'static BusinessDiagramType> {
    BUSINESS_DIAGRAM_TYPES.iter().find(|t| t.id == id)
}

pub fn business_templates_in(category: &str) -> Vec<&'static TemplateDef> {
    if category == "All templates" {
        BUSINESS_TEMPLATES.iter().collect()
    } else {
        BUSINESS_TEMPLATES
            .iter()
            .filter(|t| t.category == category)
            .collect()
    }
}

pub fn business_diagram_types_in(category: &str) -> Vec<&'static BusinessDiagramType> {
    BUSINESS_DIAGRAM_TYPES
        .iter()
        .filter(|t| category == "All templates" || t.category == category)
        .collect()
}

// ---------------------------------------------------------------------------
// Apply / document helpers
// ---------------------------------------------------------------------------

/// Populate a page with a business template. With `new_page` a fresh page is
/// added; otherwise the current page is cleared first, matching
/// [`crate::templates::apply_template`].
pub fn apply_business_template(
    doc: &mut Document,
    template: &str,
    new_page: bool,
) -> Result<usize, String> {
    let def = business_template_def(template)
        .ok_or_else(|| format!("unknown business template '{template}'"))?;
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
        let mut b = Builder::new(doc, page_index);
        build_template(&mut b, template);
    }
    doc.active_page = page_index;
    doc.touch();
    Ok(page_index)
}

/// Build a standalone document from a business template, used by gallery
/// previews and tests.
pub fn business_template_document(template: &str) -> Document {
    let name = business_template_def(template)
        .map(|t| t.name)
        .unwrap_or("Untitled board");
    let mut doc = Document::new(name);
    let _ = apply_business_template(&mut doc, template, false);
    doc.title = name.to_string();
    doc
}

fn build_template(b: &mut Builder, template: &str) {
    match template {
        "biz_mind_map" => build_mind_map(b),
        "biz_concept_map" => build_concept_map(b),
        "biz_user_journey" => build_user_journey(b),
        "biz_empathy_map" => build_empathy_map(b),
        "biz_business_model_canvas" => build_business_model_canvas(b),
        "biz_swot" => build_swot(b),
        "biz_okr" => build_okr(b),
        "biz_decision_tree" => build_decision_tree(b),
        "biz_fishbone" => build_fishbone(b),
        "biz_sipoc" => build_sipoc(b),
        "biz_raci" => build_raci(b),
        "biz_storyboard" => build_storyboard(b),
        "biz_gantt" => build_gantt(b),
        "biz_pert" => build_pert(b),
        "biz_sitemap" => build_sitemap(b),
        "biz_family_tree" => build_family_tree(b),
        "biz_kanban" => build_kanban(b),
        "biz_sprint_retro" => build_sprint_retro(b),
        "biz_sprint_planning" => build_sprint_planning(b),
        "biz_sprint_estimation" => build_sprint_estimation(b),
        "biz_quarterly_planning" => build_quarterly_planning(b),
        "biz_workshop_agenda" => build_workshop_agenda(b),
        "biz_class_activity" => build_class_activity(b),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Reusable builder
// ---------------------------------------------------------------------------

struct Builder<'a> {
    doc: &'a mut Document,
    page: usize,
    layer: String,
}

impl<'a> Builder<'a> {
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
        if let Some(node) = self.doc.pages[self.page].node_mut(&id) {
            f(node);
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
        if let Some(node) = self.doc.pages[self.page].node_mut(&id) {
            node.style.bold = true;
        }
        id
    }

    fn header(&mut self, eyebrow: &str, title: &str, subtitle: &str) {
        self.label(eyebrow, 48.0, 30.0, 420.0, 11.0, MUTED);
        self.bold(title, 48.0, 48.0, 900.0, 40.0, 28.0, INK);
        if !subtitle.is_empty() {
            self.label(subtitle, 48.0, 90.0, 920.0, 13.0, MUTED);
        }
    }

    fn panel(
        &mut self,
        title: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        accent: &str,
    ) -> String {
        let id = self.styled("container", x, y, w, h, "", fill, accent, |n| {
            n.style.radius = 12.0;
            n.style.stroke_width = 1.2;
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
        });
        if !title.is_empty() {
            self.bold(title, x + 18.0, y + 14.0, (w - 36.0).max(80.0), 24.0, 15.0, INK);
        }
        id
    }

    fn card(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        stroke: &str,
    ) -> String {
        self.styled("card", x, y, w, h, text, fill, stroke, |n| {
            n.style.align = TextAlign::Left;
            n.style.valign = VAlign::Top;
            n.style.font_size = 13.0;
            n.style.bold = true;
            n.style.radius = 10.0;
            n.style.shadow = true;
        })
    }

    fn sticky_box(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: &str,
    ) -> String {
        let id = self.doc.alloc_id("n");
        let mut node = Node::sticky(id.clone(), text, x, y, w, h, color);
        node.style.text_color = INK.into();
        node.style.font_size = 13.0;
        self.add(node)
    }

    fn dot(&mut self, x: f64, y: f64, d: f64, color: &str) -> String {
        self.styled("sticky_dot", x, y, d, d, "", color, "#00000000", |n| {
            n.style.stroke_width = 0.0;
        })
    }

    fn pill(
        &mut self,
        text: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        stroke: &str,
    ) -> String {
        self.styled("rounded_rectangle", x, y, w, h, text, fill, stroke, |n| {
            n.style.font_size = 11.0;
            n.style.bold = true;
            n.style.radius = 999.0;
            n.style.stroke_width = 1.0;
            n.style.align = TextAlign::Center;
        })
    }

    fn rule(&mut self, x: f64, y: f64, w: f64, color: &str) -> String {
        self.styled("rectangle", x, y, w, 2.0, "", color, "#00000000", |n| {
            n.style.stroke_width = 0.0;
            n.style.radius = 0.0;
        })
    }

    fn progress(&mut self, x: f64, y: f64, w: f64, pct: f64, color: &str) {
        let _ = self.rule(x, y, w, "#e8ebef");
        let filled = (w * pct).max(4.0);
        self.styled("rounded_rectangle", x, y, filled, 8.0, "", color, "#00000000", |n| {
            n.style.stroke_width = 0.0;
            n.style.radius = 4.0;
        });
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

    fn point_connector(
        &mut self,
        from: (f64, f64),
        to: (f64, f64),
        color: &str,
        width: f64,
        dashed: bool,
        end_arrow: Arrow,
    ) -> String {
        let id = self.doc.alloc_id("c");
        let mut c = Connector::new(
            id.clone(),
            Endpoint::Point { x: from.0, y: from.1 },
            Endpoint::Point { x: to.0, y: to.1 },
            self.layer.clone(),
        );
        c.stroke = color.to_string();
        c.stroke_width = width;
        c.end_arrow = end_arrow;
        if dashed {
            c.dash = DashStyle::Dashed;
        }
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.connectors.push(c);
        }
        id
    }

    fn rename_first_layer(&mut self, name: &str) {
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            if let Some(layer) = page.layers.first_mut() {
                layer.name = name.to_string();
            }
        }
    }

    fn push_layer(&mut self, name: &str) -> String {
        let id = self.doc.alloc_id("l");
        if let Some(page) = self.doc.pages.get_mut(self.page) {
            page.layers.push(Layer::new(id.clone(), name));
        }
        id
    }

    fn bmc_block(
        &mut self,
        title: &str,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: &str,
        accent: &str,
        note_color: &str,
        notes: &[&str],
    ) {
        self.panel(title, x, y, w, h, fill, accent);
        let note_h = 56.0;
        for (i, note) in notes.iter().enumerate() {
            let ny = y + 52.0 + i as f64 * (note_h + 8.0);
            if ny + note_h > y + h - 12.0 {
                break;
            }
            self.sticky_box(note, x + 18.0, ny, w - 36.0, note_h, note_color);
        }
    }

    fn journey_band(&mut self, y: f64, stages: &[JourneyStage], fill: &str, accent: &str) {
        self.panel("", 30.0, y, 1120.0, 380.0, fill, accent);
        let labels = [
            ("Stage", 16.0),
            ("Touchpoint", 90.0),
            ("Emotion", 164.0),
            ("Pain point", 238.0),
            ("Opportunity", 312.0),
        ];
        for (text, dy) in labels {
            self.label(text, 48.0, y + dy + 12.0, 120.0, 11.0, MUTED);
        }
        for (i, stage) in stages.iter().enumerate() {
            let x = 190.0 + i as f64 * 240.0;
            self.styled(
                "journey_stage",
                x,
                y + 16.0,
                210.0,
                56.0,
                stage.stage,
                accent,
                accent,
                |n| {
                    n.style.text_color = "#ffffff".into();
                    n.style.bold = true;
                    n.style.font_size = 14.0;
                    n.style.radius = 10.0;
                },
            );
            self.styled(
                "journey_touchpoint",
                x,
                y + 88.0,
                210.0,
                54.0,
                stage.touch,
                "#ffffff",
                BORDER,
                |n| {
                    n.style.font_size = 12.0;
                    n.style.radius = 10.0;
                },
            );
            self.styled(
                "journey_emotion",
                x,
                y + 162.0,
                210.0,
                48.0,
                stage.emotion,
                YELLOW,
                "#ab4200",
                |n| {
                    n.style.font_size = 12.0;
                    n.style.radius = 10.0;
                },
            );
            self.styled(
                "journey_pain_point",
                x,
                y + 232.0,
                210.0,
                54.0,
                stage.pain,
                PINK,
                "#bd008d",
                |n| {
                    n.style.font_size = 12.0;
                    n.style.radius = 10.0;
                },
            );
            self.styled(
                "journey_opportunity",
                x,
                y + 306.0,
                210.0,
                54.0,
                stage.opportunity,
                TEAL,
                "#00736a",
                |n| {
                    n.style.font_size = 12.0;
                    n.style.radius = 10.0;
                },
            );
        }
    }

    fn raci_cell(&mut self, letter: &str, cx: f64, cy: f64) {
        let (fill, stroke) = match letter {
            "R" => (TEAL, "#00736a"),
            "A" => (ORANGE, "#ab4200"),
            "C" => (LAVENDER, INDIGO),
            "I" => (SKY, "#005ed0"),
            _ => ("#fafbfc", BORDER),
        };
        self.styled(
            "rounded_rectangle",
            cx - 27.0,
            cy - 18.0,
            54.0,
            36.0,
            letter,
            fill,
            stroke,
            |n| {
                n.style.bold = true;
                n.style.font_size = 13.0;
                n.style.stroke_width = 1.0;
                n.style.radius = 8.0;
            },
        );
    }
}

struct JourneyStage<'a> {
    stage: &'a str,
    touch: &'a str,
    emotion: &'a str,
    pain: &'a str,
    opportunity: &'a str,
}

// ---------------------------------------------------------------------------
// Builders
// ---------------------------------------------------------------------------

fn build_mind_map(b: &mut Builder) {
    b.header(
        "MIND MAP",
        "Customer experience strategy",
        "Explore the whole experience, then cluster the ideas worth testing.",
    );
    let root = b.styled(
        "mind_root",
        470.0,
        330.0,
        260.0,
        100.0,
        "Customer experience",
        INDIGO,
        INDIGO,
        |n| {
            n.style.text_color = "#ffffff".into();
            n.style.bold = true;
            n.style.font_size = 18.0;
        },
    );
    let branches = [
        ("People & culture", 90.0, 150.0, PINK, "#bd008d"),
        ("Product moments", 90.0, 330.0, LAVENDER, INDIGO),
        ("Service & support", 90.0, 510.0, TEAL, "#00736a"),
        ("Brand & story", 800.0, 150.0, YELLOW, "#ab4200"),
        ("Channels", 800.0, 330.0, SKY, "#005ed0"),
        ("Metrics", 800.0, 510.0, LIME, "#00730a"),
    ];
    let mut ids = Vec::new();
    for (text, x, y, fill, stroke) in branches {
        ids.push(b.shape("mind_branch", x, y, 210.0, 70.0, text, fill, stroke));
    }
    for id in &ids {
        b.styled_connector(id, &root, Routing::Curved, "", "#a9afb8", 1.6, Arrow::None, Arrow::None);
    }
    let listen = b.shape("mind_leaf", 390.0, 500.0, 170.0, 46.0, "Listen weekly", "#ffffff", "#a9afb8");
    let measure = b.shape("mind_leaf", 640.0, 500.0, 170.0, 46.0, "Measure what matters", "#ffffff", "#a9afb8");
    b.styled_connector(&root, &listen, Routing::Curved, "", "#a9afb8", 1.4, Arrow::None, Arrow::None);
    b.styled_connector(&root, &measure, Routing::Curved, "", "#a9afb8", 1.4, Arrow::None, Arrow::None);
    b.sticky_box(
        "The best branch is the one a customer would name first.",
        380.0,
        610.0,
        270.0,
        80.0,
        YELLOW,
    );
    b.sticky_box(
        "Ask: what would make this feel effortless?",
        870.0,
        620.0,
        240.0,
        80.0,
        PINK,
    );
    b.label("Explore → cluster → name the single bet", 50.0, 730.0, 420.0, 12.0, MUTED);
}

fn build_concept_map(b: &mut Builder) {
    b.header(
        "CONCEPT MAP",
        "Why customers stay",
        "Every arrow is a proposition: concept → verb → concept. Label the reasoning.",
    );
    let retention = b.styled(
        "rounded_rectangle",
        430.0,
        330.0,
        280.0,
        90.0,
        "Customer retention",
        LAVENDER,
        INDIGO,
        |n| {
            n.style.bold = true;
            n.style.font_size = 18.0;
        },
    );
    let activation = b.shape("rounded_rectangle", 90.0, 170.0, 210.0, 80.0, "Activation", TEAL, "#00736a");
    let habit = b.shape("rounded_rectangle", 90.0, 480.0, 210.0, 80.0, "Habit", SKY, "#005ed0");
    let trust = b.shape("rounded_rectangle", 230.0, 330.0, 170.0, 80.0, "Trust", "#ffffff", BORDER);
    let value = b.shape("rounded_rectangle", 840.0, 170.0, 210.0, 80.0, "Perceived value", YELLOW, "#ab4200");
    let support = b.shape("rounded_rectangle", 840.0, 480.0, 210.0, 80.0, "Support quality", PINK, "#bd008d");
    let expansion = b.shape("rounded_rectangle", 430.0, 560.0, 280.0, 80.0, "Expansion", LIME, "#00730a");

    b.connector(&activation, &retention, Routing::Curved, "leads to");
    b.connector(&habit, &retention, Routing::Curved, "sustains");
    b.connector(&trust, &retention, Routing::Curved, "earns");
    b.connector(&retention, &value, Routing::Curved, "creates");
    b.connector(&support, &value, Routing::Curved, "shapes");
    b.connector(&retention, &expansion, Routing::Curved, "unlocks");
    b.dashed_connector(&activation, &habit, Routing::Curved, "precedes");

    b.sticky_box(
        "Read every arrow as a sentence: A → verb → B.",
        50.0,
        650.0,
        270.0,
        90.0,
        YELLOW,
    );
    b.sticky_box(
        "Where two arrows meet, write down the assumption to test.",
        850.0,
        650.0,
        260.0,
        90.0,
        PINK,
    );
    b.label("Concept map · add evidence under each proposition", 50.0, 770.0, 460.0, 12.0, MUTED);
}

fn build_user_journey(b: &mut Builder) {
    b.header(
        "USER JOURNEY MAP",
        "From first touch to trusted habit",
        "Current pain points on one layer, the future experience on another.",
    );
    let base = b.layer.clone();
    b.rename_first_layer("Current state");
    let future = b.push_layer("Future state");

    let current = [
        JourneyStage {
            stage: "Discover",
            touch: "Blog, community, search",
            emotion: "Curious, skeptical",
            pain: "Too many options",
            opportunity: "Clear comparison page",
        },
        JourneyStage {
            stage: "Evaluate",
            touch: "Trial, demo, docs",
            emotion: "Hopeful, rushed",
            pain: "Setup feels heavy",
            opportunity: "Guided first board",
        },
        JourneyStage {
            stage: "Adopt",
            touch: "Onboarding, templates",
            emotion: "Focused, unsure",
            pain: "Blank-canvas freeze",
            opportunity: "Template suggestions",
        },
        JourneyStage {
            stage: "Expand",
            touch: "Team invite, billing",
            emotion: "Confident, proud",
            pain: "Admin friction",
            opportunity: "One-click team rollout",
        },
    ];
    b.journey_band(130.0, &current, "#fff7fb", "#bd008d");

    b.layer = future.clone();
    let next = [
        JourneyStage {
            stage: "Discover",
            touch: "Peer stories, comparison",
            emotion: "Curious, reassured",
            pain: "Hard to verify claims",
            opportunity: "Customer proof wall",
        },
        JourneyStage {
            stage: "Evaluate",
            touch: "Personal sandbox",
            emotion: "Confident, impatient",
            pain: "Waiting for access",
            opportunity: "Instant sandbox",
        },
        JourneyStage {
            stage: "Adopt",
            touch: "In-product checklist",
            emotion: "Capable, motivated",
            pain: "Unclear next step",
            opportunity: "Next best action",
        },
        JourneyStage {
            stage: "Expand",
            touch: "Shared workspace",
            emotion: "Proud, loyal",
            pain: "Seat management",
            opportunity: "Self-serve admin",
        },
    ];
    b.journey_band(570.0, &next, "#f2fffd", "#00b098");

    b.layer = base;
    b.label("CURRENT STATE", 50.0, 112.0, 300.0, 11.0, "#bd008d");
    b.label("FUTURE STATE", 50.0, 552.0, 300.0, 11.0, "#00b098");
    b.label(
        "Current state layer  ·  Future state layer  ·  toggle layers in the inspector",
        50.0,
        980.0,
        720.0,
        12.0,
        MUTED,
    );
}

fn build_empathy_map(b: &mut Builder) {
    b.header(
        "EMPATHY MAP",
        "One customer, four views",
        "Fill the quadrants from interviews and observation, not from assumptions.",
    );
    b.card(
        "Alex · Operations lead\nOwns the weekly planning ritual for 14 people",
        430.0,
        128.0,
        360.0,
        84.0,
        "#f2f2ff",
        INDIGO,
    );
    b.label(
        "One user, four views · quote the evidence in each note.",
        350.0,
        218.0,
        540.0,
        12.0,
        MUTED,
    );

    let quads = [
        ("Says", 30.0, 250.0, "#fff7fb", "#bd008d", TEAL, "\"I need one place for the plan.\"", "\"Can we just make it simple?\""),
        ("Thinks", 620.0, 250.0, "#f2f2ff", INDIGO, LAVENDER, "Will this be another tool to maintain?", "My team will resist another change."),
        ("Does", 30.0, 500.0, "#f7fbff", "#005ed0", SKY, "Copies updates into three documents.", "Checks chat before opening the board."),
        ("Feels", 620.0, 500.0, "#fff9ed", "#ab4200", YELLOW, "Overwhelmed at kickoff.", "Relieved when everyone can see the plan."),
    ];
    for (title, x, y, fill, accent, note_color, first, second) in quads {
        b.panel(title, x, y, 550.0, 230.0, fill, accent);
        b.sticky_box(first, x + 22.0, y + 62.0, 238.0, 96.0, note_color);
        b.sticky_box(second, x + 282.0, y + 62.0, 238.0, 96.0, note_color);
    }
    b.label(
        "Pain point: the plan lives in four places before lunch.",
        60.0,
        760.0,
        760.0,
        12.0,
        MUTED,
    );
}

fn build_business_model_canvas(b: &mut Builder) {
    b.header(
        "BUSINESS MODEL CANVAS",
        "How the business creates and captures value",
        "Nine blocks · start with the customer, then make the economics explicit.",
    );
    b.bmc_block(
        "Key Partners",
        30.0,
        150.0,
        230.0,
        510.0,
        "#fff7fb",
        "#bd008d",
        PINK,
        &["Cloud hosting partner", "Design agency", "Integration vendors", "Education resellers"],
    );
    b.bmc_block(
        "Key Activities",
        270.0,
        150.0,
        220.0,
        250.0,
        "#f2f2ff",
        INDIGO,
        LAVENDER,
        &["Product development", "Customer research", "Lifecycle marketing"],
    );
    b.bmc_block(
        "Key Resources",
        270.0,
        410.0,
        220.0,
        250.0,
        "#f7fbff",
        "#005ed0",
        SKY,
        &["Engineering team", "Brand + templates", "Customer data"],
    );
    b.bmc_block(
        "Value Propositions",
        500.0,
        150.0,
        230.0,
        510.0,
        "#fff9ed",
        "#ab4200",
        YELLOW,
        &["Fast visual collaboration", "Templates for every team", "Local-first, no setup", "Simple pricing"],
    );
    b.bmc_block(
        "Customer Relationships",
        740.0,
        150.0,
        220.0,
        250.0,
        "#e5fffc",
        "#00b098",
        TEAL,
        &["Self-serve onboarding", "Community + support"],
    );
    b.bmc_block(
        "Channels",
        740.0,
        410.0,
        220.0,
        250.0,
        "#fff7fb",
        "#bd008d",
        PINK,
        &["Product-led sign-up", "Partner referrals", "Template gallery"],
    );
    b.bmc_block(
        "Customer Segments",
        970.0,
        150.0,
        200.0,
        510.0,
        "#f2f2ff",
        INDIGO,
        LAVENDER,
        &["Product teams", "Agencies", "Educators", "Enterprise IT"],
    );
    b.bmc_block(
        "Cost Structure",
        30.0,
        680.0,
        560.0,
        180.0,
        "#fafbfc",
        BORDER,
        "#ffffff",
        &["Engineering + design", "Hosting + tooling"],
    );
    b.bmc_block(
        "Revenue Streams",
        610.0,
        680.0,
        560.0,
        180.0,
        "#e5fffc",
        "#00b098",
        LIME,
        &["Team subscription", "Annual plans", "Education licences"],
    );
    b.label("Test the riskiest assumption in each block before writing the plan.", 30.0, 880.0, 760.0, 12.0, MUTED);
}

fn build_swot(b: &mut Builder) {
    b.header(
        "SWOT ANALYSIS",
        "Where we stand this quarter",
        "Capture signals first, then turn the grid into two strategic moves.",
    );
    let quads = [
        ("Strengths", 30.0, 140.0, "#e5fffc", "#00b098", LIME,
         ["Loved by power users", "Fast onboarding", "Strong template library"]),
        ("Weaknesses", 590.0, 140.0, "#fff7fb", "#bd008d", PINK,
         ["Setup takes a week for admins", "Limited reporting", "Mobile is read-only"]),
        ("Opportunities", 30.0, 400.0, "#f2f2ff", INDIGO, LAVENDER,
         ["Teams want templates", "Education market", "AI-assisted diagrams"]),
        ("Threats", 590.0, 400.0, "#fff9ed", "#ab4200", YELLOW,
         ["Free tools are 'good enough'", "Platform bundling", "Enterprise security reviews"]),
    ];
    for (title, x, y, fill, accent, note_color, notes) in quads {
        b.panel(title, x, y, 550.0, 240.0, fill, accent);
        for (i, note) in notes.iter().enumerate() {
            b.sticky_box(note, x + 20.0 + i as f64 * 174.0, y + 66.0, 158.0, 118.0, note_color);
        }
    }
    b.card(
        "SO move · Package templates by role and lead with time-to-first-board.",
        60.0,
        680.0,
        520.0,
        86.0,
        TEAL,
        "#00736a",
    );
    b.card(
        "WT move · Ship the admin setup checklist before enterprise season.",
        610.0,
        680.0,
        520.0,
        86.0,
        YELLOW,
        "#ab4200",
    );
    b.label("Review monthly · one owner per signal", 60.0, 790.0, 420.0, 12.0, MUTED);
}

fn build_okr(b: &mut Builder) {
    b.header(
        "OKR PLANNING",
        "One objective, three honest measures",
        "Outcomes over output · confidence and evidence in every check-in.",
    );
    b.panel("Objective · Q4", 30.0, 140.0, 1120.0, 110.0, "#f2f2ff", INDIGO);
    b.bold(
        "Make the first week feel effortless for every new team.",
        60.0,
        180.0,
        920.0,
        34.0,
        20.0,
        INK,
    );
    b.label("Owner: Maya · confidence 7/10 · reviewed every Friday", 60.0, 218.0, 600.0, 12.0, MUTED);

    let krs = [
        ("KR1 · Activation", "Activation rate 45% → 65%", "Now 52% · weekly cohort", 0.35, "#00b098", "#e5fffc"),
        ("KR2 · Time to value", "First board in under 3 minutes", "Now 4.5 min · median", 0.75, INDIGO, "#f2f2ff"),
        ("KR3 · Retention", "Week-1 retention 38% → 50%", "Now 41% · rolling 4 weeks", 0.25, "#ab4200", "#fff9ed"),
    ];
    for (title, metric, detail, pct, accent, fill) in krs {
        let x = 30.0 + match title {
            "KR1 · Activation" => 0.0,
            "KR2 · Time to value" => 380.0,
            _ => 760.0,
        };
        b.panel(title, x, 280.0, 360.0, 230.0, fill, accent);
        b.bold(metric, x + 18.0, 330.0, 324.0, 52.0, 18.0, INK);
        b.label(detail, x + 18.0, 398.0, 324.0, 12.0, MUTED);
        b.progress(x + 18.0, 446.0, 324.0, pct, accent);
        b.label("Check-in: owner + evidence, not a status colour.", x + 18.0, 464.0, 324.0, 11.0, MUTED);
    }

    b.panel("Initiatives this quarter", 30.0, 540.0, 720.0, 260.0, "#fafbfc", BORDER);
    let initiatives = [
        "Ship the template picker on the empty canvas.",
        "Rewrite the first-run checklist around one real task.",
        "Instrument time-to-first-board in the product.",
    ];
    for (i, item) in initiatives.iter().enumerate() {
        b.styled(
            "wire_checkbox",
            50.0,
            604.0 + i as f64 * 48.0,
            660.0,
            34.0,
            item,
            "#ffffff",
            "#00000000",
            |n| {
                n.style.font_size = 13.0;
                n.style.align = TextAlign::Left;
                n.style.stroke_width = 1.2;
            },
        );
    }
    b.panel("Risks & confidence", 770.0, 540.0, 380.0, 260.0, "#fff7fb", "#bd008d");
    b.sticky_box("Template quality is uneven across teams.", 790.0, 604.0, 340.0, 76.0, PINK);
    b.sticky_box("Activation metric excludes invited teammates.", 790.0, 690.0, 340.0, 76.0, YELLOW);
}

fn build_decision_tree(b: &mut Builder) {
    b.header(
        "DECISION TREE",
        "Launch now or learn first?",
        "Write the criteria before the branches, and the reversal condition before the call.",
    );
    let root = b.styled(
        "diamond",
        450.0,
        150.0,
        240.0,
        120.0,
        "Launch now?",
        YELLOW,
        "#ab4200",
        |n| {
            n.style.bold = true;
            n.style.font_size = 16.0;
        },
    );
    let pilot = b.shape("process", 180.0, 350.0, 220.0, 80.0, "Pilot with 5 teams", LAVENDER, INDIGO);
    let delay = b.shape("process", 690.0, 350.0, 220.0, 80.0, "Delay one quarter", SKY, "#005ed0");
    let ship = b.styled(
        "diamond",
        150.0,
        520.0,
        220.0,
        110.0,
        "Ship to all?",
        YELLOW,
        "#ab4200",
        |n| n.style.bold = true,
    );
    let beta = b.shape("terminator", 40.0, 700.0, 180.0, 60.0, "Private beta", TEAL, "#00736a");
    let launch = b.shape("terminator", 280.0, 700.0, 180.0, 60.0, "Public launch", LIME, "#00730a");
    let rescore = b.shape("terminator", 660.0, 700.0, 200.0, 60.0, "Revisit scope", PINK, "#bd008d");
    let learn = b.shape("process", 900.0, 520.0, 220.0, 90.0, "Run discovery", "#ffffff", BORDER);

    b.connector(&root, &pilot, Routing::Elbow, "Yes · 70% confident");
    b.connector(&root, &delay, Routing::Elbow, "No · evidence thin");
    b.connector(&pilot, &ship, Routing::Straight, "");
    b.connector(&ship, &launch, Routing::Elbow, "Yes");
    b.connector(&ship, &beta, Routing::Elbow, "No");
    b.connector(&delay, &rescore, Routing::Elbow, "");
    b.dashed_connector(&delay, &learn, Routing::Elbow, "Learn first");

    b.panel("Decision criteria", 910.0, 150.0, 250.0, 260.0, "#fafbfc", BORDER);
    b.label(
        "• 5 teams ready to pilot\n• support load covered\n• security review signed\n• rollback plan tested",
        930.0,
        200.0,
        210.0,
        13.0,
        MUTED,
    );
    b.sticky_box(
        "Reversal condition: if two pilot teams stall in week one, pause the rollout.",
        890.0,
        650.0,
        260.0,
        90.0,
        PINK,
    );
    b.label("A clear tree names the evidence, not just the answer.", 50.0, 780.0, 520.0, 12.0, MUTED);
}

fn build_fishbone(b: &mut Builder) {
    b.header(
        "FISHBONE / ISHIKAWA",
        "Why releases keep slipping",
        "One effect, six cause families, and the evidence behind each bone.",
    );
    b.label("Cause", 70.0, 245.0, 120.0, 12.0, MUTED);
    b.label("Effect", 960.0, 350.0, 120.0, 12.0, MUTED);
    b.point_connector((60.0, 430.0), (925.0, 430.0), TEXT, 2.4, false, Arrow::Triangle);
    let effect = b.styled(
        "rounded_rectangle",
        930.0,
        375.0,
        230.0,
        110.0,
        "Late releases",
        PINK,
        "#bd008d",
        |n| {
            n.style.bold = true;
            n.style.font_size = 18.0;
            n.style.radius = 14.0;
        },
    );
    let _ = effect;

    let bones = [
        ("People", 90.0, 170.0, 300.0, PINK, "#bd008d", "Ownership gaps\nHiring delays"),
        ("Process", 360.0, 170.0, 520.0, LAVENDER, INDIGO, "Hand-offs pile up\nNo release owner"),
        ("Technology", 630.0, 170.0, 740.0, SKY, "#005ed0", "Flaky staging\nSlow CI"),
        ("Materials", 90.0, 600.0, 300.0, YELLOW, "#ab4200", "Outdated docs\nMissing specs"),
        ("Measurement", 360.0, 600.0, 520.0, TEAL, "#00736a", "No lead-time metric\nLate QA signal"),
        ("Environment", 630.0, 600.0, 740.0, LIME, "#00730a", "Vendor outages\nHoliday freeze"),
    ];
    for (name, x, y, spine_x, fill, accent, causes) in bones {
        b.styled("rounded_rectangle", x, y, 180.0, 60.0, name, fill, accent, |n| {
            n.style.bold = true;
            n.style.font_size = 14.0;
            n.style.radius = 10.0;
        });
        let above = y < 430.0;
        if above {
            b.label(causes, x + 10.0, y + 68.0, 180.0, 12.0, MUTED);
            let _ = b.point_connector(
                (x + 90.0, y + 60.0),
                (spine_x, 430.0),
                "#a9afb8",
                1.6,
                false,
                Arrow::None,
            );
        } else {
            b.label(causes, x + 10.0, y - 52.0, 180.0, 12.0, MUTED);
            let _ = b.point_connector(
                (x + 90.0, y),
                (spine_x, 430.0),
                "#a9afb8",
                1.6,
                false,
                Arrow::None,
            );
        }
    }
    b.sticky_box("Ask 'why?' five times per bone.", 900.0, 600.0, 260.0, 80.0, YELLOW);
    b.label("Fix the system, not the symptom.", 70.0, 760.0, 360.0, 12.0, MUTED);
}

fn build_sipoc(b: &mut Builder) {
    b.header(
        "SIPOC",
        "Publish a customer help article",
        "A one-page process view: suppliers, inputs, process, outputs, customers.",
    );
    let cols = [
        ("Suppliers", 30.0, "#fff7fb", "#bd008d"),
        ("Inputs", 240.0, "#f2f2ff", INDIGO),
        ("Process", 450.0, "#fff9ed", "#ab4200"),
        ("Outputs", 770.0, "#f7fbff", "#005ed0"),
        ("Customers", 980.0, "#e5fffc", "#00b098"),
    ];
    for (title, x, fill, accent) in cols {
        b.panel(title, x, 200.0, if title == "Process" { 300.0 } else { 190.0 }, 460.0, fill, accent);
    }
    b.label("• LMS vendor\n• Content team\n• IT support", 48.0, 260.0, 154.0, 12.0, MUTED);
    b.label("• Support tickets\n• Product notes\n• Style guide", 258.0, 260.0, 154.0, 12.0, MUTED);
    b.label("• Finished article\n• Search tags\n• Review sign-off", 788.0, 260.0, 154.0, 12.0, MUTED);
    b.label("• New customers\n• Support agents\n• Success team", 998.0, 260.0, 154.0, 12.0, MUTED);

    let steps = [
        ("1  Request", 260.0),
        ("2  Triage", 334.0),
        ("3  Draft", 408.0),
        ("4  Review", 482.0),
        ("5  Publish", 556.0),
    ];
    for (text, y) in steps {
        b.styled(
            "rounded_rectangle",
            474.0,
            y,
            252.0,
            52.0,
            text,
            "#ffffff",
            "#ab4200",
            |n| {
                n.style.bold = true;
                n.style.font_size = 13.0;
                n.style.radius = 10.0;
                n.style.align = TextAlign::Left;
            },
        );
    }
    let gaps = [(220.0, 240.0), (430.0, 450.0), (750.0, 770.0), (960.0, 980.0)];
    for (from, to) in gaps {
        let _ = b.point_connector((from, 430.0), (to, 430.0), "#a9afb8", 1.6, false, Arrow::Triangle);
    }
    b.label("Cycle time: 6 days · owner: operations · SLA reviewed monthly", 30.0, 690.0, 760.0, 12.0, MUTED);
    b.sticky_box("Where does the process wait the longest?", 920.0, 690.0, 250.0, 76.0, YELLOW);
}

fn build_raci(b: &mut Builder) {
    b.header(
        "RACI MATRIX",
        "Who does what on launch",
        "R = responsible · A = accountable · C = consulted · I = informed.",
    );
    let roles = [
        ("Task", 30.0, 300.0),
        ("PM", 340.0, 160.0),
        ("Design", 510.0, 160.0),
        ("Engineering", 680.0, 160.0),
        ("QA", 850.0, 160.0),
        ("Sponsor", 1020.0, 150.0),
    ];
    for (role, x, w) in roles {
        b.styled("rounded_rectangle", x, 150.0, w, 50.0, role, INK, INK, |n| {
            n.style.text_color = "#ffffff".into();
            n.style.bold = true;
            n.style.font_size = 13.0;
            n.style.radius = 8.0;
        });
    }
    let tasks = [
        ("Launch checklist", ["A", "C", "R", "I", "I"]),
        ("Pricing page", ["A", "R", "C", "", "I"]),
        ("Onboarding email", ["A", "R", "", "C", "I"]),
        ("Beta invites", ["A", "C", "R", "I", "I"]),
        ("Support macros", ["I", "", "C", "R", "A"]),
    ];
    for (row, (task, cells)) in tasks.iter().enumerate() {
        let y = 210.0 + row as f64 * 70.0;
        b.styled("rectangle", 30.0, y, 300.0, 54.0, task, "#ffffff", BORDER, |n| {
            n.style.align = TextAlign::Left;
            n.style.font_size = 13.0;
            n.style.radius = 8.0;
        });
        for (col, letter) in cells.iter().enumerate() {
            let cx = 340.0 + col as f64 * 170.0 + 80.0;
            b.raci_cell(letter, cx, y + 27.0);
        }
    }
    let legend = [
        ("R", "Responsible · does the work", 50.0),
        ("A", "Accountable · owns the outcome", 310.0),
        ("C", "Consulted · gives input", 610.0),
        ("I", "Informed · kept up to date", 880.0),
    ];
    for (letter, text, x) in legend {
        b.raci_cell(letter, x + 27.0, 600.0);
        b.label(text, x + 64.0, 590.0, 240.0, 12.0, MUTED);
    }
    b.sticky_box("Every task needs exactly one A.", 50.0, 650.0, 240.0, 76.0, YELLOW);
    b.label("Review at kickoff and before launch · delete empty cells", 320.0, 670.0, 540.0, 12.0, MUTED);
}

fn build_storyboard(b: &mut Builder) {
    b.header(
        "STORYBOARD",
        "The first successful week",
        "Six frames from problem to outcome · sketch the moment, not the feature.",
    );
    let scenes = [
        ("Problem", "Five tabs, no shared plan", "Ops lead juggles five tabs before stand-up.", PINK),
        ("Trigger", "Monday planning starts", "The team starts from a blank page every week.", YELLOW),
        ("First try", "Opens the gallery", "Picks a sprint board in under a minute.", LAVENDER),
        ("Aha", "Shares the board", "Everyone edits the same canvas, live.", TEAL),
        ("Habit", "Runs the ritual", "Stand-up starts on the board, not in chat.", SKY),
        ("Outcome", "Reviews progress", "Decisions are visible and owned.", LIME),
    ];
    for (i, (title, visual, caption, color)) in scenes.iter().enumerate() {
        let x = 30.0 + (i % 3) as f64 * 370.0;
        let y = 150.0 + (i / 3) as f64 * 280.0;
        b.panel(&format!("Scene {} · {}", i + 1, title), x, y, 340.0, 250.0, "#fafbfc", BORDER);
        b.styled(
            "rectangle",
            x + 18.0,
            y + 52.0,
            304.0,
            110.0,
            visual,
            "#ffffff",
            "#ced4db",
            |n| {
                n.style.font_size = 12.0;
                n.style.radius = 8.0;
                n.style.stroke_width = 1.0;
                n.style.align = TextAlign::Center;
            },
        );
        b.sticky_box(caption, x + 18.0, y + 174.0, 304.0, 58.0, color);
        if i % 3 < 2 {
            let _ = b.point_connector(
                (x + 340.0, y + 125.0),
                (x + 370.0, y + 125.0),
                "#a9afb8",
                1.4,
                true,
                Arrow::Triangle,
            );
        }
    }
    b.label("Storyboard rule: one decision per frame, no UI polish yet.", 30.0, 710.0, 560.0, 12.0, MUTED);
}

fn build_gantt(b: &mut Builder) {
    b.header(
        "GANTT TIMELINE",
        "Eight-week launch plan",
        "Bars are work, diamonds are milestones, dashed lines are dependencies.",
    );
    for i in 0..8 {
        b.label(&format!("W{}", i + 1), 300.0 + i as f64 * 105.0, 160.0, 70.0, 11.0, MUTED);
    }
    let _ = b.rule(300.0, 200.0, 840.0, "#ced4db");
    let task_rows = [
        ("Discovery", "Maya · product", 225.0),
        ("Design", "Ravi · design", 303.0),
        ("Build", "Sofia · engineering", 381.0),
        ("Test", "Noah · QA", 459.0),
        ("Launch", "Maya · product", 537.0),
        ("Measure", "Ava · data", 615.0),
    ];
    for (task, owner, y) in task_rows {
        b.bold(task, 30.0, y + 8.0, 230.0, 24.0, 13.0, INK);
        b.label(owner, 30.0, y + 30.0, 230.0, 11.0, MUTED);
    }
    let discovery = b.styled("gantt_task", 290.0, 233.0, 210.0, 34.0, "Discovery", LAVENDER, INDIGO, |n| {
        n.style.font_size = 11.0;
        n.style.radius = 16.0;
    });
    let design = b.styled("gantt_task", 395.0, 311.0, 315.0, 34.0, "Design", SKY, "#005ed0", |n| {
        n.style.font_size = 11.0;
        n.style.radius = 16.0;
    });
    let build = b.styled("gantt_task", 605.0, 389.0, 420.0, 34.0, "Build", TEAL, "#00736a", |n| {
        n.style.font_size = 11.0;
        n.style.radius = 16.0;
    });
    let test = b.styled("gantt_task", 920.0, 467.0, 210.0, 34.0, "Test", YELLOW, "#ab4200", |n| {
        n.style.font_size = 11.0;
        n.style.radius = 16.0;
    });
    let launch = b.styled("diamond", 1080.0, 545.0, 40.0, 40.0, "", ORANGE, "#ab4200", |n| {
        n.style.stroke_width = 2.0;
    });
    let measure = b.styled("gantt_task", 980.0, 623.0, 160.0, 34.0, "Measure", LIME, "#00730a", |n| {
        n.style.font_size = 11.0;
        n.style.radius = 16.0;
    });
    b.dashed_connector(&discovery, &design, Routing::Elbow, "");
    b.dashed_connector(&design, &build, Routing::Elbow, "");
    b.dashed_connector(&build, &test, Routing::Elbow, "");
    b.dashed_connector(&test, &launch, Routing::Elbow, "");
    b.dashed_connector(&build, &measure, Routing::Elbow, "");
    let _ = b.point_connector((760.0, 215.0), (760.0, 680.0), "#bd008d", 1.4, true, Arrow::None);
    b.label("Today", 730.0, 690.0, 80.0, 11.0, "#bd008d");
    b.label("Milestone: public launch · owner: Maya · rehearsal booked W7", 30.0, 700.0, 620.0, 12.0, MUTED);
}

fn build_pert(b: &mut Builder) {
    b.header(
        "PERT NETWORK",
        "Launch dependency network",
        "Durations in days · arrows show finish-to-start dependencies · orange is critical path.",
    );
    let start = b.shape("terminator", 30.0, 300.0, 120.0, 60.0, "Start", LAVENDER, INDIGO);
    let a = b.shape("ellipse", 190.0, 160.0, 160.0, 80.0, "A · Brief\n2d", TEAL, "#00736a");
    let bb = b.shape("ellipse", 190.0, 420.0, 160.0, 80.0, "B · Research\n4d", SKY, "#005ed0");
    let c = b.shape("ellipse", 400.0, 160.0, 160.0, 80.0, "C · Design\n5d", LAVENDER, INDIGO);
    let d = b.shape("ellipse", 400.0, 420.0, 160.0, 80.0, "D · Prototype\n3d", YELLOW, "#ab4200");
    let e = b.shape("ellipse", 610.0, 290.0, 160.0, 80.0, "E · Build\n8d", TEAL, "#00736a");
    let h = b.shape("ellipse", 610.0, 470.0, 160.0, 80.0, "H · Docs\n2d", PINK, "#bd008d");
    let f = b.shape("ellipse", 820.0, 290.0, 160.0, 80.0, "F · Test\n3d", LAVENDER, INDIGO);
    let finish = b.shape("terminator", 1020.0, 300.0, 140.0, 60.0, "Launch", LIME, "#00730a");

    b.connector(&start, &a, Routing::Straight, "");
    b.connector(&start, &bb, Routing::Elbow, "");
    b.styled_connector(&a, &c, Routing::Straight, "FS 0", "#eb5a00", 2.2, Arrow::None, Arrow::Triangle);
    b.connector(&bb, &d, Routing::Straight, "FS 0");
    b.styled_connector(&c, &e, Routing::Elbow, "FS 0", "#eb5a00", 2.2, Arrow::None, Arrow::Triangle);
    b.connector(&d, &e, Routing::Elbow, "FS 2");
    b.connector(&c, &h, Routing::Elbow, "");
    b.connector(&h, &f, Routing::Elbow, "FS 1");
    b.styled_connector(&e, &f, Routing::Straight, "FS 0", "#eb5a00", 2.2, Arrow::None, Arrow::Triangle);
    b.styled_connector(&f, &finish, Routing::Straight, "FS 0", "#eb5a00", 2.2, Arrow::None, Arrow::Triangle);

    let floats = [
        (190.0, 246.0, "ES 0 · EF 2 · float 0"),
        (190.0, 506.0, "ES 0 · EF 4 · float 3"),
        (400.0, 246.0, "ES 2 · EF 7 · float 0"),
        (400.0, 506.0, "ES 4 · EF 7 · float 2"),
        (610.0, 376.0, "ES 7 · EF 15 · float 0"),
        (610.0, 556.0, "ES 7 · EF 9 · float 6"),
        (820.0, 376.0, "ES 15 · EF 18 · float 0"),
    ];
    for (x, y, text) in floats {
        b.label(text, x, y, 180.0, 11.0, MUTED);
    }
    b.panel("Legend", 820.0, 120.0, 340.0, 120.0, "#fafbfc", BORDER);
    b.label("Orange = critical path\nDashed = see the plan review note\nFloat = slack before the launch date", 840.0, 160.0, 300.0, 12.0, MUTED);
    b.sticky_box("Protect A → C → E → F. Move the review, not the build.", 820.0, 600.0, 280.0, 86.0, YELLOW);
    b.label("Critical path: 18 working days", 50.0, 680.0, 380.0, 12.0, MUTED);
}

fn build_sitemap(b: &mut Builder) {
    b.header(
        "SITEMAP / INFORMATION ARCHITECTURE",
        "Marketing site structure",
        "Sections, child pages and the navigation decisions behind them.",
    );
    let home = b.styled("rounded_rectangle", 460.0, 140.0, 260.0, 70.0, "Home", INDIGO, INDIGO, |n| {
        n.style.text_color = "#ffffff".into();
        n.style.bold = true;
        n.style.font_size = 18.0;
        n.style.radius = 12.0;
    });
    let sections = [
        ("Product", 30.0, LAVENDER, INDIGO),
        ("Solutions", 260.0, TEAL, "#00736a"),
        ("Pricing", 490.0, YELLOW, "#ab4200"),
        ("Resources", 720.0, SKY, "#005ed0"),
        ("Company", 950.0, PINK, "#bd008d"),
    ];
    let mut ids = Vec::new();
    for (name, x, fill, accent) in sections {
        let id = b.styled("rounded_rectangle", x, 290.0, 190.0, 60.0, name, fill, accent, |n| {
            n.style.bold = true;
            n.style.font_size = 15.0;
            n.style.radius = 10.0;
        });
        b.styled_connector(&home, &id, Routing::Elbow, "", "#a9afb8", 1.5, Arrow::None, Arrow::None);
        ids.push(id);
    }
    let product = [
        ("Overview", 20.0, 460.0),
        ("Features", 200.0, 460.0),
        ("Integrations", 380.0, 460.0),
    ];
    let solutions = [
        ("By team", 560.0, 460.0),
        ("By industry", 740.0, 460.0),
        ("Security", 920.0, 460.0),
    ];
    let resources = [
        ("Blog", 20.0, 560.0),
        ("Help center", 200.0, 560.0),
        ("Templates", 380.0, 560.0),
    ];
    let company = [
        ("About", 560.0, 560.0),
        ("Careers", 740.0, 560.0),
        ("Contact", 920.0, 560.0),
    ];
    for (section, pages) in [
        (0usize, product.as_slice()),
        (1, solutions.as_slice()),
        (3, resources.as_slice()),
        (4, company.as_slice()),
    ] {
        for (name, x, y) in pages {
            let leaf = b.styled("rounded_rectangle", *x, *y, 160.0, 46.0, name, "#ffffff", BORDER, |n| {
                n.style.font_size = 12.0;
                n.style.radius = 8.0;
            });
            b.dashed_connector(&ids[section], &leaf, Routing::Elbow, "");
        }
    }
    let pricing_note = b.sticky_box("Plans · Compare · FAQ", 740.0, 660.0, 190.0, 80.0, YELLOW);
    b.styled_connector(&ids[2], &pricing_note, Routing::Elbow, "", "#a9afb8", 1.2, Arrow::None, Arrow::None);
    b.label("Rule: every page earns its place in the nav or moves to the footer.", 30.0, 770.0, 700.0, 12.0, MUTED);
}

fn build_family_tree(b: &mut Builder) {
    b.header(
        "FAMILY TREE",
        "The Alvarez family",
        "Partners share one node, children hang from the couple, generations read top to bottom.",
    );
    b.label("Grandparents", 30.0, 140.0, 120.0, 11.0, MUTED);
    b.label("Parents & aunts", 30.0, 340.0, 150.0, 11.0, MUTED);
    b.label("Children", 30.0, 530.0, 120.0, 11.0, MUTED);

    let robert = b.styled("rounded_rectangle", 170.0, 140.0, 220.0, 70.0, "Robert & Mary\nm. 1978", LAVENDER, INDIGO, |n| {
        n.style.font_size = 13.0;
        n.style.radius = 10.0;
    });
    let chen = b.styled("rounded_rectangle", 780.0, 140.0, 220.0, 70.0, "Chen & Li\nm. 1980", SKY, "#005ed0", |n| {
        n.style.font_size = 13.0;
        n.style.radius = 10.0;
    });
    let ben = b.styled("rounded_rectangle", 30.0, 340.0, 190.0, 65.0, "Ben\nAlex's brother", "#ffffff", BORDER, |n| {
        n.style.font_size = 13.0;
        n.style.radius = 10.0;
    });
    let alex = b.styled("rounded_rectangle", 470.0, 330.0, 260.0, 75.0, "Alex & Mei\nm. 2008", TEAL, "#00736a", |n| {
        n.style.font_size = 14.0;
        n.style.bold = true;
        n.style.radius = 10.0;
    });
    let sofia = b.styled("rounded_rectangle", 980.0, 340.0, 180.0, 65.0, "Sofia\nMei's sister", "#ffffff", BORDER, |n| {
        n.style.font_size = 13.0;
        n.style.radius = 10.0;
    });
    let sam = b.shape("rounded_rectangle", 250.0, 520.0, 170.0, 60.0, "Sam", LIME, "#00730a");
    let ivy = b.shape("rounded_rectangle", 480.0, 520.0, 170.0, 60.0, "Ivy", YELLOW, "#ab4200");
    let leo = b.shape("rounded_rectangle", 710.0, 520.0, 170.0, 60.0, "Leo", PINK, "#bd008d");

    b.styled_connector(&robert, &ben, Routing::Elbow, "", "#a9afb8", 1.5, Arrow::None, Arrow::None);
    b.styled_connector(&robert, &alex, Routing::Elbow, "child", "#a9afb8", 1.5, Arrow::None, Arrow::None);
    b.styled_connector(&chen, &alex, Routing::Elbow, "child", "#a9afb8", 1.5, Arrow::None, Arrow::None);
    b.styled_connector(&chen, &sofia, Routing::Elbow, "", "#a9afb8", 1.5, Arrow::None, Arrow::None);
    for child in [&sam, &ivy, &leo] {
        b.styled_connector(&alex, child, Routing::Elbow, "", "#a9afb8", 1.5, Arrow::None, Arrow::None);
    }
    b.sticky_box("Add partners as one node; add children below the couple.", 870.0, 650.0, 280.0, 86.0, YELLOW);
    b.label("Keep names, dates and places consistent across the tree.", 30.0, 700.0, 600.0, 12.0, MUTED);
}

fn build_kanban(b: &mut Builder) {
    b.header(
        "KANBAN BOARD",
        "Sprint 24 delivery board",
        "Pull work, respect WIP limits, and update the board before stand-up.",
    );
    let columns = [
        ("Backlog · 12", 30.0, "#fafbfc", BORDER, ["Saved views", "Slack digest", "Bulk export"]),
        ("To do · 5", 310.0, "#fff9ed", "#ab4200", ["SSO for admins", "Empty states", "Mobile nav"]),
        ("In progress · 3/3", 590.0, "#f2f2ff", INDIGO, ["Checkout redesign", "Billing emails", "Audit log"]),
        ("Done · this sprint", 870.0, "#e5fffc", "#00b098", ["Onboarding copy", "Template gallery", "Team permissions"]),
    ];
    let note_colors = [[LAVENDER, SKY, PINK], [YELLOW, ORANGE, "#ffffff"], [LAVENDER, SKY, TEAL], [TEAL, LIME, LAVENDER]];
    for (ci, &(title, x, fill, accent, cards)) in columns.iter().enumerate() {
        b.panel(title, x, 150.0, 260.0, 600.0, fill, accent);
        for (i, text) in cards.iter().enumerate() {
            let card_fill = note_colors[ci][i];
            b.card(text, x + 18.0, 220.0 + i as f64 * 105.0, 224.0, 86.0, card_fill, accent);
        }
    }
    b.sticky_box("Blocked: legal review on SSO.", 608.0, 600.0, 224.0, 76.0, PINK);
    b.label("WIP limit: no more than three cards in progress.", 30.0, 770.0, 500.0, 12.0, MUTED);
}

fn build_sprint_retro(b: &mut Builder) {
    b.header(
        "SPRINT RETROSPECTIVE",
        "Sprint 14 · the 4Ls",
        "Liked, learned, lacked and longed for · dot vote, then leave with one owner per action.",
    );
    let columns = [
        ("Liked", 30.0, "#fff7fb", "#f76da7", PINK, ["Pairing on the checkout bug saved a day.", "Demo feedback was specific and kind."]),
        ("Learned", 305.0, "#f2f2ff", INDIGO, LAVENDER, ["Small releases made rollback boring.", "Design review works better before build."]),
        ("Lacked", 580.0, "#fff9ed", "#ab4200", YELLOW, ["Staging data is always out of date.", "Too many hand-offs in release."]),
        ("Longed for", 855.0, "#e5fffc", "#00b098", TEAL, ["One owner per release step.", "A weekly customer signal review."]),
    ];
    for (title, x, fill, accent, note_color, notes) in columns {
        b.panel(title, x, 150.0, 255.0, 430.0, fill, accent);
        for (i, note) in notes.iter().enumerate() {
            b.sticky_box(note, x + 20.0, 214.0 + i as f64 * 104.0, 215.0, 88.0, note_color);
        }
        b.label("Votes", x + 20.0, 420.0, 60.0, 11.0, MUTED);
        for i in 0..3 {
            b.dot(x + 72.0 + i as f64 * 26.0, 422.0, 20.0, accent);
        }
    }
    b.panel("Actions · owner + date", 30.0, 610.0, 1120.0, 180.0, "#fafbfc", BORDER);
    b.card("One owner per release step\n@Sofia · Friday", 50.0, 670.0, 320.0, 80.0, TEAL, "#00736a");
    b.card("Review designs before sprint planning\n@Ravi · next Tuesday", 400.0, 670.0, 320.0, 80.0, LAVENDER, INDIGO);
    b.card("Refresh staging data every Monday\n@Noah · Monday", 750.0, 670.0, 320.0, 80.0, YELLOW, "#ab4200");
    b.label("Prime directive: assume good intent and speak from experience.", 50.0, 805.0, 620.0, 12.0, MUTED);
}

fn build_sprint_planning(b: &mut Builder) {
    b.header(
        "SPRINT PLANNING",
        "Sprint 15 · one clear goal",
        "Goal, committed backlog, honest capacity, and the definition of done.",
    );
    b.panel("Sprint goal", 30.0, 140.0, 600.0, 140.0, "#f2f2ff", INDIGO);
    b.bold("New teams reach their first shared board in under three minutes.", 50.0, 185.0, 560.0, 44.0, 18.0, INK);
    b.label("Success signal: 60% of trials create or join a board on day one.", 50.0, 234.0, 560.0, 12.0, MUTED);

    b.panel("Committed backlog · 34 pts", 30.0, 300.0, 600.0, 430.0, "#fafbfc", BORDER);
    let stories = [
        ("Template picker on empty canvas\n8 pts · Ravi · design + build", LAVENDER),
        ("First-run checklist\n5 pts · Sofia · frontend", SKY),
        ("Team invite from the board\n8 pts · Noah · full stack", TEAL),
        ("Time-to-first-board event\n5 pts · Ava · instrumentation", YELLOW),
    ];
    for (i, (story, color)) in stories.iter().enumerate() {
        b.card(story, 50.0, 360.0 + i as f64 * 88.0, 560.0, 76.0, *color, BORDER);
    }

    b.panel("Capacity", 660.0, 140.0, 240.0, 250.0, "#e5fffc", "#00b098");
    b.label(
        "Maya · 8 days\nRavi · 7 days\nSofia · 6 days\nNoah · 5 days\n\nTotal: 26 days",
        680.0,
        195.0,
        200.0,
        13.0,
        MUTED,
    );
    b.panel("Risks & dependencies", 660.0, 410.0, 240.0, 320.0, "#fff7fb", "#bd008d");
    b.sticky_box("SSO depends on the legal review.", 680.0, 470.0, 200.0, 86.0, PINK);
    b.sticky_box("Design has no slack after Wednesday.", 680.0, 570.0, 200.0, 86.0, YELLOW);

    b.panel("Definition of done", 920.0, 140.0, 230.0, 590.0, "#fff9ed", "#ab4200");
    let checks = [
        "Acceptance criteria met",
        "Tests and analytics pass",
        "Docs updated",
        "Design reviewed",
        "Rollback considered",
        "Demoed to the team",
    ];
    for (i, item) in checks.iter().enumerate() {
        b.styled(
            "wire_checkbox",
            940.0,
            196.0 + i as f64 * 44.0,
            190.0,
            30.0,
            item,
            "#ffffff",
            "#00000000",
            |n| {
                n.style.font_size = 12.0;
                n.style.align = TextAlign::Left;
                n.style.stroke_width = 1.2;
            },
        );
    }
    b.label("No story ships without a demo.", 940.0, 680.0, 190.0, 12.0, MUTED);
}

fn build_sprint_estimation(b: &mut Builder) {
    b.header(
        "SPRINT ESTIMATION",
        "Planning poker · three candidates",
        "Estimate the smallest slice, surface assumptions, then split or commit.",
    );
    b.panel("Story queue", 30.0, 140.0, 330.0, 480.0, "#fafbfc", BORDER);
    let stories = [
        ("Saved views\nFilters + share\nOwner: Ravi", LAVENDER),
        ("Slack digest\nDaily summary in channel\nOwner: Sofia", SKY),
        ("Bulk export\nCSV + PDF, async job\nOwner: Noah", TEAL),
    ];
    for (i, (story, color)) in stories.iter().enumerate() {
        b.card(story, 50.0, 200.0 + i as f64 * 120.0, 290.0, 100.0, *color, BORDER);
    }

    b.panel("Now estimating · Saved views", 390.0, 140.0, 760.0, 170.0, "#f2f2ff", INDIGO);
    b.bold("Smallest slice: filter a board by owner and save the view.", 410.0, 180.0, 720.0, 34.0, 17.0, INK);
    b.label(
        "Acceptance: shared view, stable link, empty state, one analytics event.",
        410.0,
        226.0,
        700.0,
        12.0,
        MUTED,
    );
    b.label("Votes: 3 · 5 · 5 · 8 · 5  ·  team median 5", 410.0, 272.0, 600.0, 12.0, MUTED);

    b.label("Planning poker scale", 390.0, 330.0, 300.0, 12.0, MUTED);
    let scale = ["1", "2", "3", "5", "8", "13", "?"];
    for (i, face) in scale.iter().enumerate() {
        let selected = *face == "5";
        let x = 390.0 + i as f64 * 100.0;
        b.styled("card", x, 355.0, 84.0, 70.0, face, if selected { INDIGO } else { "#ffffff" },
            if selected { INDIGO } else { BORDER }, |n| {
                n.style.bold = true;
                n.style.font_size = if selected { 24.0 } else { 18.0 };
                if selected {
                    n.style.text_color = "#ffffff".into();
                }
            });
    }

    b.panel("Assumptions to test", 390.0, 470.0, 370.0, 320.0, "#e5fffc", "#00b098");
    b.label(
        "• 30 saved views per workspace\n• filters reuse the existing query model\n• no new API needed\n• empty state can ship in the same slice",
        410.0,
        530.0,
        330.0,
        13.0,
        MUTED,
    );
    b.panel("Split or commit?", 780.0, 470.0, 370.0, 320.0, "#fff9ed", "#ab4200");
    b.sticky_box("Split: saved filters first, sharing second.", 800.0, 530.0, 330.0, 82.0, YELLOW);
    b.sticky_box("Commit only if the analytics event is in the slice.", 800.0, 626.0, 330.0, 82.0, PINK);
    b.label("Fibonacci, not false precision.", 800.0, 736.0, 300.0, 12.0, MUTED);
}

fn build_quarterly_planning(b: &mut Builder) {
    b.header(
        "QUARTERLY PLANNING",
        "Q3 big-room plan",
        "Now, next and later · one owner per bet · dependencies visible on the wall.",
    );
    b.styled(
        "rounded_rectangle",
        30.0,
        135.0,
        1120.0,
        80.0,
        "Q3 theme: fewer, sharper bets",
        INDIGO,
        INDIGO,
        |n| {
            n.style.text_color = "#ffffff".into();
            n.style.bold = true;
            n.style.font_size = 22.0;
            n.style.radius = 14.0;
        },
    );
    let columns = [
        ("Now · committed", 30.0, "#e5fffc", "#00b098", [
            ("Template picker relaunch", "Maya · activation"),
            ("Admin setup checklist", "Sofia · enterprise readiness"),
            ("First-run analytics", "Ava · learning loop"),
        ]),
        ("Next · planned", 400.0, "#f2f2ff", INDIGO, [
            ("Shared views", "Ravi · retention"),
            ("Mobile editing", "Noah · expansion"),
            ("Education templates", "Maya · new segment"),
        ]),
        ("Later · exploring", 770.0, "#fff9ed", "#ab4200", [
            ("AI diagram assist", "Research · differentiation"),
            ("Team analytics", "Ava · upsell"),
            ("Partner marketplace", "Maya · distribution"),
        ]),
    ];
    for (title, x, fill, accent, cards) in columns {
        b.panel(title, x, 240.0, 350.0, 400.0, fill, accent);
        for (i, (initiative, owner)) in cards.iter().enumerate() {
            let _ = b.card(
                &format!("{initiative}\n{owner}"),
                x + 20.0,
                300.0 + i as f64 * 108.0,
                310.0,
                90.0,
                "#ffffff",
                accent,
            );
        }
    }
    b.panel("Dependencies & decisions", 30.0, 670.0, 720.0, 170.0, "#fff7fb", "#bd008d");
    b.label(
        "• Mobile editing waits for the shared view model.\n• AI assist needs a content licence decision by week 4.\n• Education templates need one pilot school.",
        50.0,
        720.0,
        680.0,
        13.0,
        MUTED,
    );
    b.panel("Big-room rules", 770.0, 670.0, 380.0, 170.0, "#fafbfc", BORDER);
    b.label(
        "1. One owner per bet.\n2. No more than three now-items.\n3. Name the dependency before the date.",
        790.0,
        720.0,
        340.0,
        13.0,
        MUTED,
    );
}

fn build_workshop_agenda(b: &mut Builder) {
    b.header(
        "WORKSHOP AGENDA",
        "Design the first successful week",
        "Two hours, one decision, every voice in the room.",
    );
    b.panel("Agenda · 2 hours", 30.0, 140.0, 540.0, 560.0, "#fafbfc", BORDER);
    let agenda = [
        ("09:00", "Welcome & context", "Why this, why now, and the decision we need."),
        ("09:10", "Silent brainstorm", "Write first, talk second. One idea per note."),
        ("09:25", "Cluster & vote", "Find themes, then dot vote the top three."),
        ("09:50", "Break", "Ten minutes away from the wall."),
        ("10:00", "Decide & assign", "Pick one direction, name owner and date."),
        ("10:40", "Close & retro", "What worked, what to change next time."),
    ];
    for (i, (time, title, detail)) in agenda.iter().enumerate() {
        let y = 196.0 + i as f64 * 82.0;
        b.pill(time, 50.0, y, 100.0, 30.0, "#ffffff", BORDER);
        b.bold(title, 168.0, y + 2.0, 360.0, 24.0, 14.0, INK);
        b.label(detail, 168.0, y + 28.0, 380.0, 11.0, MUTED);
    }

    b.panel("Who's in the room", 590.0, 140.0, 560.0, 150.0, "#f2f2ff", INDIGO);
    for (i, role) in ["Facilitator", "Scribe", "Timekeeper", "Decider"].iter().enumerate() {
        b.pill(role, 610.0 + i as f64 * 130.0, 210.0, 120.0, 34.0, LAVENDER, INDIGO);
    }
    b.panel("Decisions we need", 590.0, 310.0, 560.0, 210.0, "#fff9ed", "#ab4200");
    b.label(
        "• Which first-week moment do we fix?\n• What do we stop doing to make room?\n• Who owns the follow-through?",
        610.0,
        365.0,
        520.0,
        13.0,
        MUTED,
    );
    b.panel("Actions", 590.0, 540.0, 560.0, 160.0, "#e5fffc", "#00b098");
    b.styled("wire_checkbox", 610.0, 600.0, 500.0, 32.0, "Send notes and decision to the team", "#ffffff", "#00000000", |n| {
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
    });
    b.styled("wire_checkbox", 610.0, 642.0, 500.0, 32.0, "Book the follow-up review", "#ffffff", "#00000000", |n| {
        n.style.font_size = 12.0;
        n.style.align = TextAlign::Left;
    });
    b.sticky_box("Parking lot: pricing, hiring, analytics migration.", 30.0, 730.0, 340.0, 70.0, YELLOW);
    b.label("Timeboxes are promises.", 400.0, 750.0, 280.0, 12.0, MUTED);
}

fn build_class_activity(b: &mut Builder) {
    b.header(
        "CLASS ACTIVITY",
        "Design a better morning routine",
        "Grade 6 · 50 minutes · pairs · one clear exit ticket.",
    );
    b.panel("Lesson flow · 50 minutes", 30.0, 140.0, 720.0, 620.0, "#fafbfc", BORDER);
    let steps = [
        ("1 · Warm-up · 5 min", "Ask: what makes a morning feel calm? Capture three answers on the board.", PINK),
        ("2 · Mini-lesson · 10 min", "Name the parts of a routine: cue, action, reward, time.", SKY),
        ("3 · Group activity · 25 min", "Pairs design a better morning routine for one persona. Each pair labels the cue and the reward.", TEAL),
        ("4 · Share-out · 10 min", "Two pairs present. The class adds one idea to each routine.", LIME),
    ];
    for (i, (title, detail, color)) in steps.iter().enumerate() {
        b.card(
            &format!("{title}\n{detail}"),
            50.0,
            200.0 + i as f64 * 130.0,
            680.0,
            110.0,
            *color,
            "#a9afb8",
        );
    }

    b.panel("Learning objectives", 770.0, 140.0, 380.0, 220.0, "#f2f2ff", INDIGO);
    let objectives = [
        "Name the parts of a routine.",
        "Explain why a cue matters.",
        "Design and test one routine.",
    ];
    for (i, objective) in objectives.iter().enumerate() {
        b.styled(
            "wire_checkbox",
            790.0,
            200.0 + i as f64 * 44.0,
            340.0,
            30.0,
            objective,
            "#ffffff",
            "#00000000",
            |n| {
                n.style.font_size = 12.0;
                n.style.align = TextAlign::Left;
            },
        );
    }
    b.panel("Groups & roles", 770.0, 380.0, 380.0, 180.0, "#e5fffc", "#00b098");
    b.label(
        "Groups of 2 · 25 minutes\nFacilitator · Timekeeper · Scribe · Presenter\n\nSwap roles halfway through.",
        790.0,
        435.0,
        340.0,
        12.0,
        MUTED,
    );
    b.panel("Exit ticket", 770.0, 580.0, 380.0, 180.0, "#fff9ed", "#ab4200");
    b.sticky_box("One thing you will try tomorrow.", 790.0, 640.0, 340.0, 76.0, YELLOW);
    b.label("Criteria: clear, kind, doable.", 790.0, 728.0, 300.0, 12.0, MUTED);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn metadata_matches_template_defs() {
        assert_eq!(BUSINESS_DIAGRAM_TYPES.len(), 23);
        assert_eq!(BUSINESS_TEMPLATES.len(), BUSINESS_DIAGRAM_TYPES.len());
        for diagram in BUSINESS_DIAGRAM_TYPES {
            let def = business_template_def(diagram.template_id)
                .unwrap_or_else(|| panic!("missing template def for {}", diagram.id));
            assert_eq!(def.name, diagram.name);
            assert_eq!(def.category, diagram.category);
            assert!(diagram.template_id.starts_with("biz_"));
            assert!(
                BUSINESS_TEMPLATE_CATEGORIES
                    .iter()
                    .any(|category| *category == diagram.category),
                "unknown category {} for {}",
                diagram.category,
                diagram.id
            );
            assert!(!def.description.is_empty());
            assert!(!def.accent.is_empty());
        }
    }

    #[test]
    fn ids_and_names_are_unique() {
        let mut type_ids = HashSet::new();
        let mut template_ids = HashSet::new();
        let mut names = HashSet::new();
        for diagram in BUSINESS_DIAGRAM_TYPES {
            assert!(type_ids.insert(diagram.id), "duplicate type id {}", diagram.id);
            assert!(
                template_ids.insert(diagram.template_id),
                "duplicate template id {}",
                diagram.template_id
            );
            assert!(names.insert(diagram.name), "duplicate name {}", diagram.name);
            assert!(business_diagram_type(diagram.id).is_some());
        }
        for def in BUSINESS_TEMPLATES {
            assert!(template_ids.contains(def.id));
        }
    }

    #[test]
    fn every_builder_returns_a_populated_document() {
        for def in BUSINESS_TEMPLATES {
            let doc = business_template_document(def.id);
            assert_eq!(doc.pages.len(), 1, "{} should build one page", def.id);
            assert!(!doc.title.is_empty(), "{} should have a title", def.id);
            let page = doc.page_or_first();
            assert!(
                page.nodes.len() >= 3,
                "{} only produced {} nodes",
                def.id,
                page.nodes.len()
            );
            assert!(!page.name.is_empty());
        }
    }

    #[test]
    fn every_template_has_valid_ids_layers_and_endpoints() {
        for def in BUSINESS_TEMPLATES {
            let doc = business_template_document(def.id);
            let page = doc.page_or_first();
            let mut node_ids = HashSet::new();
            for node in &page.nodes {
                assert!(node_ids.insert(node.id.as_str()), "{} duplicate node {}", def.id, node.id);
                assert!(
                    page.layers.iter().any(|l| l.id == node.layer),
                    "{} node {} has an unknown layer",
                    def.id,
                    node.id
                );
            }
            for connector in &page.connectors {
                if let Endpoint::Attached { node, .. } = &connector.from {
                    assert!(
                        node_ids.contains(node.as_str()),
                        "{} connector {} starts at missing node {}",
                        def.id,
                        connector.id,
                        node
                    );
                }
                if let Endpoint::Attached { node, .. } = &connector.to {
                    assert!(
                        node_ids.contains(node.as_str()),
                        "{} connector {} ends at missing node {}",
                        def.id,
                        connector.id,
                        node
                    );
                }
            }
        }
    }

    #[test]
    fn journey_template_has_current_and_future_layers() {
        let doc = business_template_document("biz_user_journey");
        let page = doc.page_or_first();
        assert!(page.layers.iter().any(|l| l.name == "Current state"));
        assert!(page.layers.iter().any(|l| l.name == "Future state"));
        let future = page
            .layers
            .iter()
            .find(|l| l.name == "Future state")
            .unwrap();
        assert!(page.nodes.iter().any(|n| n.layer == future.id));
    }

    #[test]
    fn apply_can_use_a_fresh_page_or_the_active_page() {
        let mut doc = Document::new("Work");
        let idx = apply_business_template(&mut doc, "biz_swot", true).unwrap();
        assert_eq!(idx, 1);
        assert_eq!(doc.pages.len(), 2);
        assert_eq!(doc.active_page, 1);
        assert!(doc.pages[1].nodes.len() >= 3);

        let mut doc = Document::new("Work");
        apply_business_template(&mut doc, "biz_kanban", false).unwrap();
        assert_eq!(doc.pages.len(), 1);
        assert!(doc.pages[0].nodes.len() >= 3);
        assert_eq!(doc.pages[0].name, "Kanban board");
    }

    #[test]
    fn unknown_template_is_rejected() {
        let mut doc = Document::new("Work");
        assert!(apply_business_template(&mut doc, "not_a_template", false).is_err());
        assert!(business_template_def("not_a_template").is_none());
    }

    #[test]
    fn category_filter_returns_members() {
        for category in BUSINESS_TEMPLATE_CATEGORIES {
            let members = business_templates_in(category);
            assert!(!members.is_empty(), "category {category} is empty");
            assert!(members.iter().all(|t| t.category == *category));
        }
        assert_eq!(
            business_templates_in("All templates").len(),
            BUSINESS_TEMPLATES.len()
        );
    }
}

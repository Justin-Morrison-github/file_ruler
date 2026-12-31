use eframe::egui::{Align, Button, Color32, Frame, Image, Layout, Response, RichText, Sense, Separator, Stroke, Ui, Widget, include_image, vec2};
use organizer_core::rules::Rule;

use crate::{FilePicker, style::{H2, H3, Style}, tag::TagEditor};

pub const RULE_WIDGET_HEIGHT: f32 = 120.0;

pub struct AddRuleWidget <'a> {
    style: &'a Style
}

impl <'a> AddRuleWidget <'a>{
    pub fn new(style: &'a Style) -> Self {
        Self { style }
    }
}

impl Widget for AddRuleWidget <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            ui.set_min_height(RULE_WIDGET_HEIGHT);
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add(Separator::default().spacing(1.0));

            let widgets = &mut ui.visuals_mut().widgets;

            // Default
            widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;

            // Hovered
            widgets.hovered.weak_bg_fill = Color32::from_gray(40);
            widgets.hovered.expansion = 0.0;

            // Pressed
            widgets.active.weak_bg_fill = self.style.main_color;
            widgets.active.expansion = 0.0;

            let r = ui.add_sized(
                vec2(ui.available_width(), RULE_WIDGET_HEIGHT),
                Button::new(
                    RichText::new("+").size(24.0).color(Color32::WHITE),
                )
                .corner_radius(0)
                .stroke(Stroke::NONE)
            );

            ui.add(Separator::default().spacing(1.0));

            r
        }).inner
    }
}


struct RuleInfoWidget <'a> {
    rule: &'a Rule,
    style: &'a Style,
}

impl <'a> RuleInfoWidget <'a> {
    pub fn new(rule: &'a Rule, style: &'a Style) -> Self {
        RuleInfoWidget {
            rule,
            style
        }
    }
}

impl Widget for RuleInfoWidget <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.label("RuleInfoWidget")
    }
}


pub const FOLDER_ICON_SIZE: f32 = 18.0;

struct FolderRow <'a> {
    text: &'a str,
    indent: usize
}

impl <'a> FolderRow <'a> {
    pub fn new(text: &'a str, indent: usize) -> Self {
        FolderRow {
            text,
            indent
        }
    }

    fn tree_connector(ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(
            vec2(20.0, 20.0),
            Sense::hover(),
        );

        let stroke = Stroke::new(1.0, Color32::from_gray(80));

        let start = rect.left_top() + vec2(9.0, -4.0);
        let corner = rect.left_center() + vec2(9.0, 0.0);
        let end = rect.right_center();

        ui.painter().line_segment([start, corner], stroke);
        ui.painter().line_segment([corner, end], stroke);

        response
    }
}

impl Widget for FolderRow <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            ui.add(
            Image::new(include_image!("assets/folder-closed.svg"))
                .fit_to_exact_size(vec2(FOLDER_ICON_SIZE, FOLDER_ICON_SIZE))
                .tint(Color32::LIGHT_GRAY)
             );
    
            ui.add(H3::new(&self.text))
        }).inner
    }
}

struct RuleFolderPreviewWidget <'a> {
    rule: &'a Rule,
    style: &'a Style,
}

impl <'a> RuleFolderPreviewWidget <'a> {
    pub fn new(rule: &'a Rule, style: &'a Style) -> Self {

        RuleFolderPreviewWidget {
            rule,
            style
        }
    }
}

impl Widget for RuleFolderPreviewWidget <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(FolderRow::new("~/UNI", 0));

        ui.indent("a", |ui| {
            ui.add(FolderRow::new("01", 1));

            ui.indent("b", |ui| {
                ui.add(FolderRow::new("Calculus", 2))
            }).inner
        }).inner

    }
}

pub struct RuleWidget<'a> {
    pub rule: &'a mut Rule,
    pub file_picker: &'a mut FilePicker,
    pub style: &'a Style,
    pub rule_index: usize,
    pub tag_editor: &'a mut Option<TagEditor>,
}


impl Widget for RuleWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            Frame::NONE.stroke(Stroke::new(1.0, Color32::GRAY)).corner_radius(self.style.corner_radius).inner_margin(8.0).show(ui, |ui| {
                ui.set_min_height(RULE_WIDGET_HEIGHT);

                // let widgets = &mut ui.visuals_mut().widgets;
    
                // // Default
                // widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    
                // // Hovered
                // widgets.hovered.weak_bg_fill = Color32::from_gray(40);
                // widgets.hovered.expansion = 0.0;
    
                // // Pressed
                // widgets.active.weak_bg_fill = self.style.main_color;
                // widgets.active.expansion = 0.0;
                ui.allocate_ui_with_layout(vec2(ui.available_width(), RULE_WIDGET_HEIGHT), Layout::top_down(Align::LEFT), |ui| {
                    let dirty = ui.horizontal(|ui| {
                        ui.add(H2::new(&self.rule.name));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.checkbox(&mut self.rule.enabled, "Enabled")
                        }).inner
                    }).inner;
                    ui.separator();

                    ui.columns(2, |columns| {
                        columns[0].add(RuleInfoWidget::new(self.rule, self.style));
                        columns[1].add(RuleFolderPreviewWidget::new(self.rule, self.style));
                    });
            
                    // ui.allocate_ui_with_layout(vec2(ui.available_width(), 46.0), Layout::left_to_right(Align::Center), |ui| {
                    //     ui.add(H2::new("Tags"));
            
                    //     for tag in &self.rule.tags {
                    //         if tag.enabled() {
                    //             ui.add(TagWidget::new(tag));
                    //         }
                    //     }
                    //     if self.rule.tags.len() < 3 && ui.add(IconButton::new("+", self.style)).clicked() {
                    //         *self.tag_editor = Some(TagEditor::new(self.rule_index));
                    //     }
                    // });
                    // ui.add_space(4.0);
            
                    // ui.horizontal(|ui| {
                    //     ui.label(RichText::new("Destination").heading().size(16.0).strong());
            
                    //     self.file_picker.dialog.update(ui);
            
                    //     if let Some(file) = self.file_picker.dialog.take_picked() {
                    //         self.rule.to = Some(file);
                    //     }
            
                    //     let button = ui.button(self.rule.format_to());
                    //     if button.clicked() {
                    //         self.file_picker.dialog.pick_directory();
                    //     }
            
                    // });
            
                    dirty
                }).inner
            }).inner
        }).inner
    }
}
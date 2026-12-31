use eframe::egui::{Align, Button, Color32, Frame, Layout, Response, RichText, Separator, Stroke, Ui, Widget, vec2};
use organizer_core::rules::Rule;

use crate::{FilePicker, style::{FolderRow, H2, Style}, tag::TagEditor};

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
        ui.vertical(|ui| {
            for (depth, folder) in ["~/UNI", "01", "Calculus"].into_iter().enumerate() {
                ui.add(FolderRow::new(folder, depth));
            }
        }).response
    }
}

pub struct RuleWidget<'a> {
    pub rule: &'a mut Rule,
    pub file_picker: &'a mut FilePicker,
    pub style: &'a Style,
    pub rule_index: usize,
    pub tag_editor: &'a mut Option<TagEditor>,
}

impl <'a> RuleWidget <'a> {
    pub fn new(rule: &'a mut Rule, file_picker: &'a mut FilePicker, style: &'a Style, rule_index: usize, tag_editor: &'a mut Option<TagEditor>) -> Self {
        RuleWidget { 
            rule, 
            file_picker, 
            style, 
            rule_index, 
            tag_editor 
        }
    }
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
use eframe::egui::{Align, CornerRadius, CursorIcon, Direction, Frame, Layout, Response, Sense, Separator, Ui, UiBuilder, Widget, vec2};
use organizer_core::rules::Rule;

use crate::{FilePicker, style::{CollapseWidget, CollapseDirection, FolderRow, H2, Style}, tag::TagEditor};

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
        ui.set_min_height(RULE_WIDGET_HEIGHT);

        let result = ui.scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            ui.style_mut().interaction.selectable_labels = false;

            let response = ui.response();

            let background = if response.is_pointer_button_down_on() {
                self.style.main_color
            } else if response.hovered() {
                self.style.hover_color
            } else {
                self.style.rule_background
            };

            self.style.rule_frame(background).show(ui, |ui| {
                ui.allocate_ui_with_layout(vec2(ui.available_width(), RULE_WIDGET_HEIGHT), Layout::centered_and_justified(Direction::TopDown), |ui| {
                    ui.label("Add Rule")
                })
            })
        });

        result.response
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
        let result = ui.scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            ui.style_mut().interaction.selectable_labels = false;

            let background = if ui.response().hovered() {
                self.style.hover_color
            } else {
                self.style.rule_background
            };
            
            let min_height = if self.rule.collapsed {
                0.0
            } else {
                RULE_WIDGET_HEIGHT
            };

            let radius = self.style.corner_radius;
            self.style.rule_frame(background).show(ui, |ui| {
                ui.set_min_height(min_height);                

                ui.allocate_ui_with_layout(vec2(ui.available_width(), min_height), Layout::top_down(Align::LEFT), |ui| {
                    let spacing = ui.spacing().item_spacing.y;
                    ui.spacing_mut().item_spacing.y = 0.0;

                    let header = ui.scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
                        let background = if ui.response().hovered() {
                            self.style.hover_color
                        } else {
                            self.style.rule_background
                        };

                        let header_frame = Frame::NONE
                            .fill(background)
                            .inner_margin(8)
                            .corner_radius(CornerRadius {
                                nw: radius.nw.saturating_sub(1),
                                ne: radius.ne.saturating_sub(1),
                                sw: if self.rule.collapsed {
                                    radius.sw.saturating_sub(1)
                                } else {
                                    0
                                },
                                se: if self.rule.collapsed {
                                    radius.se.saturating_sub(1)
                                } else {
                                    0
                                },
                            });

                        header_frame.show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add(H2::new(&self.rule.name));

                                let direction = if self.rule.collapsed {
                                    CollapseDirection::Down
                                } else {
                                    CollapseDirection::Up
                                };
                                ui.add(CollapseWidget::new(direction));

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.checkbox(&mut self.rule.enabled, "Enabled")
                                }).inner
                            }).inner
                        }).inner
                    });

                    if !self.rule.collapsed {
                        ui.add(Separator::default().spacing(1.0));
                        ui.spacing_mut().item_spacing.y = spacing;
    
                        Frame::NONE.inner_margin(8).show(ui, |ui| {
                            ui.columns(2, |columns| {
                                columns[0].add(RuleInfoWidget::new(self.rule, self.style));
                                columns[1].add(RuleFolderPreviewWidget::new(self.rule, self.style));
                            });
                        });
                    }

                    // ui.allocate_ui_with_layout(vec2(ui.available_width(), 46.0), Layout::left_to_right(Align::Center), |ui| {
                    //     ui.add(H2::new("Tags"));
            
                    //     for tag in &self.rule.tags {
                    //         if tag.enabled() {
                    //             ui.add(TagWidget::new(tag, self.style));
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
                    if header.response.clicked() {
                        self.rule.collapsed = !self.rule.collapsed;
                    }

                    header.response.on_hover_cursor(CursorIcon::PointingHand);

                    let dirty = header.inner;
                    dirty
                }).inner
            }).inner
        });

        let mut response = result.response;

        if result.inner.changed() {
            response.mark_changed();
        }

        response.on_hover_cursor(CursorIcon::PointingHand)

    }
}
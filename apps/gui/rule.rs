use eframe::egui::{Align, Color32, CornerRadius, CursorIcon, Direction, FontId, Frame, Grid, Id, Layout, Margin, Modal, ModalResponse, Response, RichText, Sense, Separator, Stroke, TextEdit, Ui, UiBuilder, Widget, vec2};
use egui_file_dialog::FileDialog;
use organizer_core::rules::{Rule, RuleAction};

use crate::{style::{CollapseDirection, CollapseWidget, DeleteButton, FolderRow, H1, H2, H3, SimpleButton, Style, TextInput}, tag::TagEditor};

pub const RULE_WIDGET_HEIGHT: f32 = 120.0;

#[derive(Debug, PartialEq)]
pub enum RuleEditorMode {
    Create,
    Edit(usize) 
}

pub struct RuleEditor {
    pub draft: Rule,
    pub mode: RuleEditorMode,
    pub error: Option<String>
}

impl RuleEditor {
    pub fn new(draft: Rule, mode: RuleEditorMode) -> Self {
        RuleEditor { 
            draft, 
            mode, 
            error: None }
    }

    pub fn editing(&self) -> bool {
        matches!(self.mode, RuleEditorMode::Edit(_))
    }

    pub fn creating(&self) -> bool {
        matches!(self.mode, RuleEditorMode::Create)
    }
}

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

    fn tag(&self, ui: &mut Ui, text: &str) -> Response {
        Frame::NONE
            .fill(self.style.main_color)
            .corner_radius(6)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(text)
                        .monospace()
                        .color(self.style.button_text_color)
                        .size(16.0)
                );
            }).response
    }
}

impl Widget for RuleInfoWidget <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            ui.horizontal( |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                
                if let Some(anchor) = &self.rule.anchor {
                    ui.vertical(|ui| {
                        ui.add(H2::new("Anchor"));
                        if !anchor.alias.is_empty() {
                            self.tag(ui, &anchor.alias);
                        } else {
                            self.tag(ui, &anchor.path.to_str().expect("Path error"));
                        }
                    });
                }
                
                if let Some(sub_tag_1) = &self.rule.get_sub_tag(0) {
                    ui.vertical(|ui| {
                        ui.add(H2::new("Tag"));
                        self.tag(ui, &sub_tag_1.alias);
                    });
                }
                  if let Some(sub_tag_2) = &self.rule.get_sub_tag(1) {
                    ui.vertical(|ui| {
                        ui.add(H2::new("Tag"));
                        self.tag(ui, &sub_tag_2.alias);
                    });

                }
            }).response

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
        ui.vertical(|ui| {
            if let Some(anchor) = &self.rule.anchor {
                ui.add(FolderRow::new(&anchor.string(), 0));
            }

            let mut depth: usize = 1;
            for subtag in &self.rule.sub_tags {
                ui.add(FolderRow::new(&subtag.real, depth));
                depth +=1;
            }
        }).response
    }
}

pub struct RuleWidget<'a> {
    pub rule: &'a mut Rule,
    pub file_dialog: &'a mut FileDialog,
    pub style: &'a Style,
    pub rule_index: usize,
    // pub tag_editor: &'a mut Option<TagEditor>,
    pub editing: bool,
    pub action: &'a mut Option<RuleAction>
}

impl <'a> RuleWidget <'a> {
    pub fn new(rule: &'a mut Rule, file_dialog: &'a mut FileDialog, style: &'a Style, rule_index: usize, 
    // tag_editor: &'a mut Option<TagEditor>, 
    editing: bool, action: &'a mut Option<RuleAction>) -> Self {
        RuleWidget { 
            rule, 
            file_dialog, 
            style, 
            rule_index, 
            // tag_editor,
            editing,
            action
        }
    }
}


impl Widget for RuleWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let collapsed = !self.editing && self.rule.collapsed;
        let sense = if self.editing { Sense::hover() } else { Sense::click() };
        let result = ui.scope_builder(UiBuilder::new().sense(sense), |ui| {
            ui.style_mut().interaction.selectable_labels = false;

            let background = if !self.editing && ui.response().hovered() {
                self.style.hover_color
            } else {
                self.style.rule_background
            };
            
            let min_height = if collapsed {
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

                    let header = ui.scope_builder(UiBuilder::new().sense(sense), |ui| {
                        let background = if !self.editing && ui.response().hovered() {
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
                                sw: if collapsed {
                                    radius.sw.saturating_sub(1)
                                } else {
                                    0
                                },
                                se: if collapsed {
                                    radius.se.saturating_sub(1)
                                } else {
                                    0
                                },
                            });

                        header_frame.show(ui, |ui| {
                            ui.horizontal(|ui| {

                                if self.editing {
                                    let frame = Frame::NONE
                                        .fill(Color32::from_gray(25))
                                        .stroke(Stroke::new(1.0, self.style.stroke_color))
                                        .corner_radius(self.style.corner_radius)
                                        .inner_margin(Margin::symmetric(10, 6));


                                    ui.add(
                                        TextEdit::singleline(&mut self.rule.name)
                                            .hint_text("Enter rule name...")
                                            .desired_width(250.0)
                                            .font(FontId::proportional(18.0))
                                            .text_color(Color32::WHITE)
                                            .frame(frame)
                                    );
                                } else {
                                    ui.add(H2::new(&self.rule.name));
                                }

                                if !self.editing {
                                    let direction = if collapsed {
                                        CollapseDirection::Down
                                    } else {
                                        CollapseDirection::Up
                                    };
                                    ui.add(CollapseWidget::new(direction));
                                }

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let x = ui.checkbox(&mut self.rule.enabled, "Enabled");
                                    if x.changed() {
                                        *self.action = Some(RuleAction::EnableChanged);
                                    }

                                    if self.editing {
                                        let enabled = !self.rule.name.is_empty();

                                        let save = ui.add_enabled(enabled, SimpleButton::new("Save", &self.style));
                                        if save.clicked() {
                                            *self.action = Some(RuleAction::Save);
                                        }

                                        let cancel = ui.add(SimpleButton::new("Cancel", &self.style));
                                        if cancel.clicked() {
                                            *self.action = Some(RuleAction::Cancel);
                                        }

                                        let delete = ui.add(DeleteButton::new("Delete", &self.style));
                                        if delete.clicked() {
                                            *self.action = Some(RuleAction::Delete);
                                        }
                                    } else {
                                        let edit = ui.add(SimpleButton::new("Edit", &self.style));
                                        if edit.clicked() {
                                            *self.action = Some(RuleAction::Edit);
                                        }
                                    }
                                    x
                                }).inner
                            }).inner
                        }).inner
                    });

                    if !collapsed {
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
            
                    //     self.file_dialog.dialog.update(ui);
            
                    //     if let Some(file) = self.file_dialog.dialog.take_picked() {
                    //         self.rule.to = Some(file);
                    //     }
            
                    //     let button = ui.button(self.rule.format_to());
                    //     if button.clicked() {
                    //         self.file_dialog.dialog.pick_directory();
                    //     }
            
                    // });
                    if !self.editing {
                        if header.response.clicked() {
                            self.rule.collapsed = !collapsed;
                        }
                        header.response.on_hover_cursor(CursorIcon::PointingHand);
                    }

                    header.inner
                }).inner
            }).inner
        });

        let mut response = result.response;

        if result.inner.changed() {
            response.mark_changed();
        }

        if self.editing {
            response
        } else {
            response.on_hover_cursor(CursorIcon::PointingHand)
        }
    }
}
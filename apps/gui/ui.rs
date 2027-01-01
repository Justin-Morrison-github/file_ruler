use std::fmt;
use std::path::PathBuf;

use eframe::egui::{self, Align, Button, CentralPanel, Layout, Margin, Panel, Response, RichText, Stroke, Ui, Widget, vec2};
use eframe::{App as EframeApp, Frame, Result as EframeResult, run_native};

use organizer_core::rules::{Rule, RuleAction, RuleHandler};
use organizer_core::history::{History, HistoryItem};
use organizer_core::settings::{Settings};
use anyhow::{Result};
use egui_file_dialog::FileDialog;
use egui_extras::{Column, TableBuilder};

use crate::rule::{AddRuleWidget, RuleEditor, RuleEditorMode, RuleWidget};
use crate::style::{H1, H2, SimpleButton, Style};
use crate::tag::TagEditor;

mod style;
mod rule;
mod tag;

#[derive(Default, PartialEq, Clone, Copy)]
enum Page {
    #[default]
    Rules,
    History,
    Settings
}

impl fmt::Display for Page {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Page::Rules => write!(f, "Rules"),
            Page::History => write!(f, "History"),
            Page::Settings => write!(f, "Settings"),
        }
    }
}


impl Page {
    const ALL: [Page; 3] = [Page::Rules, Page::History, Page::Settings];
}

struct App {
    rule_handler: RuleHandler,
    tag_editor: Option<TagEditor>,
    rule_editor: Option<RuleEditor>,
    active_page: Page,
    file_dialog: FileDialog,
    settings: Settings,
    style: Style,
    nav_bar_collapsed: bool,
    history: History,
}

impl App {
    fn new() -> Result<Self> {
        let settings = Settings::default();
        let rule_handler = RuleHandler::new(&settings)?;
        Ok(Self {
            rule_handler,
            tag_editor: None,
            rule_editor: None,
            active_page: Page::Rules,
            file_dialog: FileDialog::new(),
            history: History::new(&settings),
            settings,
            style: Style::default(),
            nav_bar_collapsed: false,
        })
    }
}

impl App {
    // fn header(ui: &mut Ui) {
    //     Panel::top("header").show(ui, |ui| {
    //         ui.horizontal(|ui| {
    //             ui.heading("Test");
    //             ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
    //                 ui.label("Label");
    //             })
    //         })
    //     });
    // }

    fn nav_siderbar(&mut self, ui: &mut Ui) {
        let sidebar_frame = egui::Frame::side_top_panel(ui.style())
            .inner_margin(Margin::ZERO)
            .outer_margin(Margin::ZERO)
            .stroke(Stroke::NONE);

        let sidebar_size = if self.nav_bar_collapsed {0.0} else {160.0};
        let sidebar = Panel::left("sidebar").exact_size(sidebar_size).frame(sidebar_frame).show_separator_line(false).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(if self.nav_bar_collapsed {"Nav"} else {"Navigation"});
                    let collapse_text: &str = if self.nav_bar_collapsed {">>"} else {"<<"};
                    let collapse = ui.button(collapse_text);
                    if collapse.clicked() {
                        self.nav_bar_collapsed = !self.nav_bar_collapsed;
                    }
                });

                ui.separator();
                ui.spacing_mut().item_spacing.y = 0.0;

                for page in Page::ALL {
                    let selected = self.active_page == page;
                    let mut button = Button::selectable(selected, page.to_string()).corner_radius(0).min_size(egui::vec2(ui.available_width(), 36.0));

                    if selected {
                        button = button.fill(self.style.main_color);
                    }

                    if ui.add(button).clicked() {
                        self.active_page = page;
                    }
                }
            })
        });

        let border = Stroke::new(2.0, self.style.main_color);
        let rect = sidebar.response.rect;
        let x = rect.right() - border.width / 2.0;

        ui.painter().vline(x, rect.y_range(), border);
    }

    // fn handle_rule_editor_action(&self, action: Option<RuleAction>, rule: &mut Rule, rule_index: usize, editing: bool) -> bool {
    //     let mut dirty = false;
        
    //     if action.is_some() {
    //         println!("{:?}", action);
    //     }

    //     match action {
    //         Some(RuleAction::Edit) => {
    //             if self.rule_editor.is_none() {
    //                 self.rule_editor = Some(RuleEditor::new(
    //                     rule.clone(),
    //                     RuleEditorMode::Edit(rule_index),
    //                 ));
    //             }
    //         },
    //         Some(RuleAction::Save) => {
    //             if let Some(editor) = self.rule_editor.take() {
    //                 *rule = editor.draft;
    //                 dirty = true;
    //             }
                
    //         },
    //         Some(RuleAction::EnableChanged) => {
    //             if !editing {
    //                 dirty = true;
    //             }
                
    //         },
    //         Some(RuleAction::Cancel) => {
    //             self.rule_editor = None;
    //         },
    //         None => {},
    //     }

    //     dirty
    // }

    fn rules_page(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| { 
            ui.horizontal(|ui| {
                if self.nav_bar_collapsed {
                    if ui.button(">>").clicked() {
                        self.nav_bar_collapsed = !self.nav_bar_collapsed;
                    }
                }
    
                ui.add(H1::new("Rules"));
            });
            
            let mut dirty = false;

            for (rule_index, rule) in self.rule_handler.rules.iter_mut().enumerate() {
                let mut action: Option<RuleAction> = None;

                let editing = match &self.rule_editor {
                    Some(editor) => editor.mode == RuleEditorMode::Edit(rule_index),
                    None => false,
                };

                ui.add(RuleWidget::new(
                    rule,
                    &mut self.file_dialog,
                    &self.style,
                    rule_index,
                    &mut self.tag_editor,
                    editing,
                    &mut action
                ));

                if action.is_some() {
                    println!("{:?}", action);
                }

                match action {
                    Some(RuleAction::Edit) => {
                        if self.rule_editor.is_none() {
                            self.rule_editor = Some(RuleEditor::new(
                                rule.clone(),
                                RuleEditorMode::Edit(rule_index),
                            ));
                        }
                    },
                    Some(RuleAction::Save) => {
                        if let Some(editor) = self.rule_editor.take() {
                            *rule = editor.draft;
                            dirty = true;
                        }
                        
                    },
                    Some(RuleAction::EnableChanged) => {
                        if !editing {
                            dirty = true;
                        }
                        
                    },
                    Some(RuleAction::Cancel) => {
                        self.rule_editor = None;
                    },
                    Some(RuleAction::Delete) => {
                        if let Some(editor) = self.rule_editor.take() {
                            println!("Delete");
                            // self.rule_handler.rules.remove(rule_index);
                            dirty = true;
                        }
                    },
                    None => {},
                }
            }

            // Render a new rule separately at the bottom
            if let Some(editor) = &mut self.rule_editor && editor.creating() {
                let mut action: Option<RuleAction> = None;
                // Render editor.draft with editing = true
                ui.add(RuleWidget::new(
                    &mut editor.draft,
                    &mut self.file_dialog,
                    &self.style,
                    0,
                    &mut self.tag_editor,
                    true,
                    &mut action
                ));

                if action.is_some() {
                    println!("{:?}", action);
                }

                match action {
                    Some(RuleAction::Save) => {
                        if let Some(editor) = self.rule_editor.take() {
                            self.rule_handler.rules.push(editor.draft);
                            dirty = true;
                        }
                        
                    },
                    Some(RuleAction::Cancel) => {
                        self.rule_editor = None;
                    },
                    _ => {},
                }
            }

            if self.rule_editor.is_none() {
                if ui.add(AddRuleWidget::new(&self.style)).clicked() {
                    self.rule_editor = Some(RuleEditor::new(Rule::new(String::new(), true), RuleEditorMode::Create));
                }
            }

            if dirty {
                println!("Saving changes");
                if let Err(err) = self.rule_handler.save() {
                    eprintln!("Could not save rules: {err:#}");
                }
            }

            ui.add_space(16.0);

            let text = match self.rule_handler.to_string() {
                Ok(text) => text,
                Err(err) => format!("Could not save rules: {err:#}"),
            };
            ui.label(text); 
        });
    }

    fn history_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if self.nav_bar_collapsed {
                if ui.button(">>").clicked() {
                    self.nav_bar_collapsed = !self.nav_bar_collapsed;
                }
            }
             
            ui.vertical(|ui| {
                ui.add(H1::new("History"));
               
                let undo = ui.add_visible(self.history.num_items_selected > 0,  SimpleButton::new("Undo", &self.style));
                if undo.clicked() {
                    self.history.items.retain_mut(|item| {
                        if !item.selected {
                            return true;
                        }

                        match item.undo() {
                            Ok(()) => false,
                            Err(err) => {
                                eprintln!("Could not undo {}: {err:#}", item.id);
                                true
                            }
                        }
                    });
                    match self.history.write() {
                        Ok(()) => (),
                        Err(err) => eprintln!("Could not save history: {err:#}")
                    }
                    self.history.num_items_selected = self.history.items.iter().filter(|x| x.selected).count();
                }

                TableBuilder::new(ui)
                    .id_salt("my_table")
                    .sense(egui::Sense::click())
                    .column(Column::initial(50.0).clip(true))
                    .column(Column::initial(100.0).clip(true))
                    .column(Column::initial(130.0).clip(true))
                    .column(Column::initial(130.0).clip(true))
                    .column(Column::remainder())
                    .header(24.0, |mut header| {
                        header.col(|ui| { ui.heading(""); });
                        header.col(|ui| { ui.heading("Time"); });
                        header.col(|ui| { ui.heading("Date"); });
                        header.col(|ui| { ui.heading("ID"); });
                        header.col(|ui| { ui.heading("Run Hash"); });
                    })
                    .body(|body| {
                        body.rows(24.0, self.history.items.len(), |mut row| {
                            let item: &mut HistoryItem = &mut self.history.items[row.index()];
                            let was_selected = item.selected;
                            row.set_selected(item.selected);

                            
                            if row.index() == 0 {
                                row.set_overline(true);
                            }

                            row.col(|ui| { 
                                ui.checkbox(&mut item.selected, "");
                            });
                            row.col(|ui| { ui.label(&item.format_time()); });
                            row.col(|ui| { ui.label(&item.format_date()); });
                            row.col(|ui| { ui.label(&item.id); });
                            row.col(|ui| { ui.label(&item.run_hash); });

                            if row.response().clicked() {
                                item.selected = !item.selected;
                            }

                            if item.selected != was_selected {
                                if item.selected {
                                    self.history.num_items_selected = self.history.num_items_selected.saturating_add(1);
                                } else {
                                    self.history.num_items_selected = self.history.num_items_selected.saturating_sub(1);
                                }
                            }
                    });
                });
            })
        });
    }

    fn settings_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if self.nav_bar_collapsed {
                if ui.button(">>").clicked() {
                    self.nav_bar_collapsed = !self.nav_bar_collapsed;
                }
            }

            ui.add(H1::new("Settings"));
        });

        ui.horizontal(|ui: &mut Ui| {
            ui.label("Version");
            ui.label(self.settings.version.to_string());
        });

        ui.add_space(16.0);
        ui.add(H2::new("Style"));
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Main Color");

            if ui.color_edit_button_srgba(&mut self.style.main_color).changed()
            {
                // React to color changes here
                println!("Changed main_color to {:?}", self.style.main_color);
            }
        });

       
    }

    fn page_content(&mut self, ui: &mut Ui) {
        CentralPanel::default().show(ui, |ui| {
            match self.active_page {
                Page::Rules => self.rules_page(ui),
                Page::History => self.history_page(ui),
                Page::Settings => self.settings_page(ui),
            };
        });
    }
}

impl EframeApp for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        // Self::header(ui);
        self.nav_siderbar(ui);
        self.page_content(ui);
    }
}

fn main() -> Result<EframeResult> {

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 600.0]),
        ..Default::default()
    };

    Ok(run_native(
        "File Organizer",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(App::new()?))
        }),
    ))
}

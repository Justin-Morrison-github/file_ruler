use std::fmt;
use std::path::PathBuf;

use eframe::egui::{self, Align, Button, CentralPanel, Layout, Margin, Panel, Response, RichText, Stroke, Ui, Widget};
use eframe::{App as EframeApp, Frame, Result as EframeResult, run_native};

use organizer_core::rules::{Rule, RuleHandler, FileNamingTemplate};
use organizer_core::history::{History, HistoryItem};
use organizer_core::settings::{Settings};
use anyhow::{Result};
use egui_file_dialog::FileDialog;
use egui_extras::{Column, TableBuilder};

use crate::style::{H1, H2, SimpleButton, Style};

mod style;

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

struct FilePicker {
    dialog: FileDialog,
}

impl FilePicker {
    fn new() -> Self {
        Self {
            dialog: FileDialog::new(),
        }
    }
}


struct App {
    rule_handler: RuleHandler,
    rule_templates: Vec<FileNamingTemplate>,
    active_page: Page,
    file_picker: FilePicker,
    settings: Settings,
    style: Style,
    nav_bar_collapsed: bool,
    history: History,
}

impl App {
    fn new() -> Result<Self> {
        let settings = Settings::default();
        let rule_handler = RuleHandler::new(&settings)?;
        let rule_templates = rule_handler
            .rules
            .iter()
            .map(|_| FileNamingTemplate::new())
            .collect();

        let settings = Settings::default();
        Ok(Self {
            rule_handler,
            rule_templates,
            active_page: Page::Rules,
            file_picker: FilePicker::new(),
            history: History::new(&settings),
            settings,
            style: Style::default(),
            nav_bar_collapsed: false,
        })
    }
}

struct RuleEnableWidget<'a> {
    rule: &'a mut Rule,
}

impl<'a> RuleEnableWidget<'a> {
    fn new(rule: &'a mut Rule) -> Self {
        Self { rule }
    }
}

impl Widget for RuleEnableWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            ui.label("Rule name");
            
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.checkbox(&mut self.rule.enabled, "")
            }).inner
        })
        .inner
    }
}

struct RuleTemplateWidget<'a> {
    rule: &'a mut Rule,
    file_picker: &'a mut FilePicker,
    template: &'a mut FileNamingTemplate,
}

impl<'a> RuleTemplateWidget<'a> {
    fn new(
        rule: &'a mut Rule,
        file_picker: &'a mut FilePicker,
        template: &'a mut FileNamingTemplate,
    ) -> Self {
        Self {
            rule,
            file_picker,
            template,
        }
    }
}

impl Widget for RuleTemplateWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut selected = Page::Rules;

        ui.vertical(|ui| {
            let edit_label = if self.template.edit { "Done" } else { "Edit" };
            if ui.button(edit_label).clicked() {
                self.template.toggle_editing();
            }

            let a = ui.horizontal(|ui| {
                if self.template.edit {
                    ui.label(RichText::new("Pattern").heading().size(16.0).strong());
                    let mut text = String::new();
                    let r1 = ui.text_edit_singleline(&mut text);

                    ui.label("Tag");
                    egui::ComboBox::from_id_salt("Tag").selected_text(selected.to_string()).show_ui(ui, |ui| {
                        for page in Page::ALL {
                            ui.selectable_value(&mut selected, page, page.to_string());
                        }
                    });

                    ui.label("Sub Tag");
                    egui::ComboBox::from_id_salt("Sub Tag").selected_text(selected.to_string()).show_ui(ui, |ui| {
                        for page in Page::ALL {
                            ui.selectable_value(&mut selected, page, page.to_string());
                        }
                    });

                    ui.label("Sub (x2) Tag");
                    egui::ComboBox::from_id_salt("Sub (x2) Tag").selected_text(selected.to_string()).show_ui(ui, |ui| {
                        for page in Page::ALL {
                            ui.selectable_value(&mut selected, page, page.to_string());
                        }
                    });
                    r1 
                } else {
                    let r = ui.label(RichText::new("From: ").heading().size(16.0).strong());
                    let text = self.template.to_string();
                    ui.label(text);
                    r
                }
            }).inner;

            ui.horizontal(|ui| {
                ui.label(RichText::new("Destination").heading().size(16.0).strong());

                self.file_picker.dialog.update(ui);

                if let Some(file) = self.file_picker.dialog.take_picked() {
                    self.rule.to = Some(file);
                }

                let button = ui.button(self.rule.format_to());
                if button.clicked() {
                    self.file_picker.dialog.pick_directory();
                }

            });

            a

        }).inner

        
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
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Rule");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label("Enabled");
                })
            });

            let mut dirty: bool = false;
            
            ui.separator();
            for (rule, template) in self.rule_handler.rules.iter_mut().zip(&mut self.rule_templates) {
                dirty |= ui.add(RuleEnableWidget::new(rule)).changed();
                let response = ui.add(RuleTemplateWidget::new(rule, &mut self.file_picker, template));
                ui.separator();
                if response.changed() {
                    println!("Changed");
                }
            }

            let text = match self.rule_handler.to_string() {
                Ok(text) => text,
                Err(err) => format!("Could not save rules: {err:#}"),
            };
            ui.label(text);

            if dirty {
                if let Err(err) = self.rule_handler.save() {
                    eprintln!("Could not save rules: {err:#}");
                }
            }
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
        Box::new(|_cc| Ok(Box::new(App::new()?))),
    ))
}

use std::fmt;

use eframe::egui::{self, Align, CentralPanel, Layout, Panel, Response, Ui, Widget};
use eframe::{App as EframeApp, Frame, NativeOptions, Result as EframeResult, run_native};

use organizer_core::rules::{Rule, RuleHandler};
use anyhow::{Context, Result};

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
    active_page: Page
}

impl App {
    fn new() -> Result<Self> {
        let rule_handler = RuleHandler::new()?;
        Ok(Self {
            rule_handler,
            active_page: Page::Rules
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
}

impl<'a> RuleTemplateWidget<'a> {
    fn new(rule: &'a mut Rule) -> Self {
        Self { rule }
    }
}

impl Widget for RuleTemplateWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut selected = Page::Rules;

        ui.horizontal(|ui| {
            let mut text = String::new();
            let r1 = ui.text_edit_singleline(&mut text);

            let mut text2 = String::new();
            let combo_box = egui::ComboBox::from_label("Test").selected_text(selected.to_string()).show_ui(ui, |ui| {
                  for page in Page::ALL {
                    ui.selectable_value(&mut selected, page, page.to_string());
                }
            });
            r1 
        })
        .inner
    }
}

impl App {
    fn header(ui: &mut Ui) {
        Panel::top("header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Test");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label("Label");
                })
            })
        });
    }

    fn nav_siderbar(&mut self, ui: &mut Ui) {
        Panel::left("sidebar").default_size(160.0).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.heading("Navigation");
                ui.separator();

                for page in Page::ALL {
                    ui.selectable_value(&mut self.active_page, page, page.to_string());
                }
                
            })
        });
    }

    fn rules_page(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| { 
            ui.heading("Organization Rules");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Rule");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label("Enabled");
                })
            });

            let mut dirty: bool = false;
            
            ui.separator();
            for rule in self.rule_handler.rules.iter_mut() {
                dirty |= ui.add(RuleEnableWidget::new(rule)).changed();
                let response =  ui.add(RuleTemplateWidget::new(rule));
                ui.separator();
                if response.changed() {
                    println!("Changed");
                }
            }
            
            if dirty {
                if let Err(err) = self.rule_handler.save() {
                    eprintln!("Could not save rules: {err:#}");
                }
            }
        });
    }

    fn history_page(&mut self, ui: &mut Ui) {
        ui.heading("History"); 
    }

    fn settings_page(&mut self, ui: &mut Ui) {
        ui.heading("Settings"); 
        let text = match self.rule_handler.to_string() {
            Ok(text) => text,
            Err(err) => format!("Could not save rules: {err:#}"),
        };
        ui.label(text);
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
        Self::header(ui);
        self.nav_siderbar(ui);
        self.page_content(ui);
    }
}

fn main() -> Result<EframeResult> {
    Ok(run_native(
        "File Organizer",
        NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(App::new()?))),
    ))
}

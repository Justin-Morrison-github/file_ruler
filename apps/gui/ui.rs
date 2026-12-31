use std::fmt;
use std::path::PathBuf;

use eframe::egui::{self, Align, Button, CentralPanel, Color32, Layout, Margin, Panel, Response, RichText, Stroke, Ui, Widget, vec2};
use eframe::{App as EframeApp, Frame, Result as EframeResult, run_native};

use organizer_core::rules::{Rule, RuleHandler};
use organizer_core::history::{History, HistoryItem};
use organizer_core::settings::{Settings};
use anyhow::{Result};
use egui_file_dialog::FileDialog;
use egui_extras::{Column, TableBuilder};
use organizer_core::tag::{Tag, TagType};

use crate::style::{H1, H2, IconButton, SimpleButton, Style};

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
    tag_editor: Option<TagEditor>,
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
        Ok(Self {
            rule_handler,
            tag_editor: None,
            active_page: Page::Rules,
            file_picker: FilePicker::new(),
            history: History::new(&settings),
            settings,
            style: Style::default(),
            nav_bar_collapsed: false,
        })
    }
}

struct TagWidget<'a> {
    tag: &'a Tag,
}

impl<'a> TagWidget<'a> {
    fn new(tag: &'a Tag) -> Self {
        Self { tag }
    }
}

impl Widget for TagWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        egui::Frame::NONE
            .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(H2::new(&self.tag.text));
                });
        }).response
    }
}

struct TagEditor {
    rule_index: usize,
    tag_type: TagType,
    tag_text: String,
    selected_index: usize,
}

impl TagEditor {
    fn new(rule_index: usize) -> Self {
        Self {
            rule_index,
            tag_type: TagType::New,
            tag_text: String::new(),
            selected_index: 0,
        }
    }

    fn show(&mut self, ui: &Ui, style: &Style, rules: &[Rule]) -> egui::ModalResponse<Option<Tag>> {
        egui::Modal::new(egui::Id::unique("add_tag")).show(ui.ctx(), |ui| {
            ui.vertical_centered(|ui| {
                ui.add(H1::new("Add Tag"));
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.tag_type, TagType::New, "New");
                ui.radio_value(&mut self.tag_type, TagType::Existing, "Existing");
            });

            let tag = match self.tag_type {
                TagType::New => {
                    ui.text_edit_singleline(&mut self.tag_text);
                    let text = self.tag_text.trim();
                    (!text.is_empty()).then(|| Tag::new(text, PathBuf::new()))
                }
                TagType::Existing => {
                    let tags: Vec<_> = rules
                        .iter()
                        .flat_map(|rule| &rule.tags)
                        .filter(|tag| tag.enabled())
                        .collect();
                    if tags.is_empty() {
                        ui.label("No existing tags yet.");
                        None
                    } else {
                        egui::ComboBox::from_label("Select").show_index(
                            ui,
                            &mut self.selected_index,
                            tags.len(),
                            |i| &tags[i].text,
                        );
                        Some(tags[self.selected_index].clone())
                    }
                }
            };

            ui.horizontal(|ui| {
                if ui
                    .add_enabled(tag.is_some(), SimpleButton::new("Add", style))
                    .clicked()
                {
                    ui.close();
                    return tag;
                }
                if ui.add(SimpleButton::new("Cancel", style)).clicked() {
                    ui.close();
                }
                None
            })
            .inner
        })
    }
}

struct AddRuleWidget <'a> {
    style: &'a Style
}

impl <'a> AddRuleWidget <'a>{
    pub fn new(style: &'a Style) -> Self {
        Self { style }
    }
}

pub const RULE_WIDGET_HEIGHT: f32 = 110.0;
impl Widget for AddRuleWidget <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            ui.set_min_height(RULE_WIDGET_HEIGHT);

            let widgets = &mut ui.visuals_mut().widgets;

            // Default
            widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;

            // Hovered
            widgets.hovered.weak_bg_fill = Color32::from_gray(40);
            widgets.hovered.expansion = 0.0;

            // Pressed
            widgets.active.weak_bg_fill = self.style.main_color;
            widgets.active.expansion = 0.0;

            ui.add_sized(
                vec2(ui.available_width(), RULE_WIDGET_HEIGHT),
                Button::new(
                    RichText::new("+").size(24.0).color(Color32::WHITE),
                )
                .corner_radius(0)
                .stroke(Stroke::NONE)
            )
        }).inner
    }
}

struct RuleWidget<'a> {
    rule: &'a mut Rule,
    file_picker: &'a mut FilePicker,
    style: &'a Style,
    rule_index: usize,
    tag_editor: &'a mut Option<TagEditor>,
}

impl Widget for RuleWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.set_min_height(RULE_WIDGET_HEIGHT);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), RULE_WIDGET_HEIGHT), Layout::top_down(Align::LEFT), |ui| {

            let dirty = ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut self.rule.enabled, "")
                }).inner
            }).inner;
    
            ui.allocate_ui_with_layout(vec2(ui.available_width(), 46.0), Layout::left_to_right(Align::Center), |ui| {
                ui.add(H2::new("Tags"));
    
                for tag in &self.rule.tags {
                    if tag.enabled() {
                        ui.add(TagWidget::new(tag));
                    }
                }
                if self.rule.tags.len() < 3 && ui.add(IconButton::new("+", self.style)).clicked() {
                    *self.tag_editor = Some(TagEditor::new(self.rule_index));
                }
            });
            ui.add_space(4.0);
    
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
    
            dirty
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
            
            ui.separator();

            let mut dirty = false;

            for (rule_index, rule) in self.rule_handler.rules.iter_mut().enumerate() {
                dirty |= ui.add(RuleWidget {
                    rule,
                    file_picker: &mut self.file_picker,
                    style: &self.style,
                    rule_index,
                    tag_editor: &mut self.tag_editor,
                }).changed();
            }

            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.add(egui::Separator::default().spacing(1.0));
                ui.add(AddRuleWidget::new(&self.style));
                ui.add(egui::Separator::default().spacing(1.0));
            });

            if let Some(editor) = &mut self.tag_editor {
                let modal = editor.show(ui, &self.style, &self.rule_handler.rules);
                let closed = modal.should_close();
                if let Some(tag) = modal.inner {
                    self.rule_handler.rules[editor.rule_index].add_tag(tag);
                    dirty = true;
                }
                if closed {
                    self.tag_editor = None;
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
        Box::new(|_cc| Ok(Box::new(App::new()?))),
    ))
}

use std::path::PathBuf;

use eframe::egui::{self, Align, Button, ComboBox, CornerRadius, Frame, Id, Layout, Margin, Modal, ModalResponse, Response, RichText, Stroke, Ui, Widget, vec2};
use organizer_core::{rules::Rule, tag::{Tag, TagType}};

use crate::{style::{H1, H2, SimpleButton, Style}};

pub struct TagWidget<'a> {
    tag: &'a Tag,
    style: &'a Style,
}

impl<'a> TagWidget<'a> {
    pub fn new(tag: &'a Tag, style: &'a Style) -> Self {
        Self { tag, style }
    }
}

impl Widget for TagWidget<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        Frame::NONE
            .stroke(Stroke::new(self.style.stroke_width, self.style.tag_stroke_color))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(H2::new(&self.tag.string()));
                });
        }).response
    }
}

pub struct TagEditor {
//     pub rule_index: usize,
//     tag_type: TagType,
//     tag_text: String,
//     selected_index: usize,
}

// impl TagEditor {
//     fn new(rule_index: usize) -> Self {
//         Self {
//             rule_index,
//             tag_type: TagType::New,
//             tag_text: String::new(),
//             selected_index: 0,
//         }
//     }

//     pub fn show(&mut self, ui: &Ui, style: &Style, rules: &[Rule]) -> ModalResponse<Option<Tag>> {
//         Modal::new(Id::unique("add_tag")).show(ui.ctx(), |ui| {
//             ui.vertical_centered(|ui| {
//                 ui.add(H1::new("Add Tag"));
//             });
//             ui.add_space(10.0);
//             ui.horizontal(|ui| {
//                 ui.radio_value(&mut self.tag_type, TagType::New, "New");
//                 ui.radio_value(&mut self.tag_type, TagType::Existing, "Existing");
//             });

//             let tag = match self.tag_type {
//                 TagType::New => {
//                     ui.text_edit_singleline(&mut self.tag_text);
//                     let text = self.tag_text.trim();
//                     (!text.is_empty()).then(|| Tag::new(text, PathBuf::new()))
//                 }
//                 TagType::Existing => {
//                     let tags: Vec<_> = rules
//                         .iter()
//                         .flat_map(|rule| &rule.sub)
//                         .filter(|tag| tag.enabled())
//                         .collect();
//                     if tags.is_empty() {
//                         ui.label("No existing tags yet.");
//                         None
//                     } else {
//                         ComboBox::from_label("Select").show_index(
//                             ui,
//                             &mut self.selected_index,
//                             tags.len(),
//                             |i| &tags[i].text,
//                         );
//                         Some(tags[self.selected_index].clone())
//                     }
//                 }
//             };

//             ui.horizontal(|ui| {
//                 if ui
//                     .add_enabled(tag.is_some(), SimpleButton::new("Add", style))
//                     .clicked()
//                 {
//                     ui.close();
//                     return tag;
//                 }
//                 if ui.add(SimpleButton::new("Cancel", style)).clicked() {
//                     ui.close();
//                 }
//                 None
//             })
//             .inner
//         })
//     }
// }

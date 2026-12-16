use eframe::egui::{self, Color32, Frame, Margin, Response, RichText, Ui, Widget};

pub struct Style {
    pub main_color: Color32
}

const MAIN_GREEN: &str = "#007866";


impl Default for Style {
    fn default() -> Self {
        Self { main_color : Color32::from_hex(MAIN_GREEN).unwrap() }
    }
}

pub struct Heading {
    text: String
}

impl Heading {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned() }
    }
}

impl Widget for Heading {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.label(RichText::new(&self.text).heading().size(16.0).strong())
    }   
}

pub struct H1 {
    text: String
}

impl H1 {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned() }
    }
}

impl Widget for H1 {
    fn ui(self, ui: &mut Ui) -> Response {
        Frame::NONE.inner_margin(Margin::ZERO).outer_margin(Margin {bottom: 8, ..Margin::ZERO}).show(ui, |ui| { 
            ui.label(RichText::new(&self.text).heading().size(22.0).strong())
        }).inner
    }   
}

pub struct H2 {
    text: String
}

impl H2 {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned() }
    }
}

impl Widget for H2 {
   fn ui(self, ui: &mut Ui) -> Response {
        Frame::NONE.inner_margin(Margin::ZERO).outer_margin(Margin {bottom: 4, ..Margin::ZERO}).show(ui, |ui| { 
            ui.label(RichText::new(&self.text).heading().size(18.0))
        }).inner
    }     
}


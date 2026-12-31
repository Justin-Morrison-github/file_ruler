use eframe::egui::{Button, Color32, CornerRadius, Frame, Margin, Response, RichText, Ui, Widget, vec2};

pub struct Style {
    pub main_color: Color32,
    pub corner_radius: CornerRadius
}

const MAIN_GREEN: &str = "#007866";


impl Default for Style {
    fn default() -> Self {
        Self { 
            main_color : Color32::from_hex(MAIN_GREEN).unwrap(),
            corner_radius: CornerRadius { nw: 8, ne: 8, sw: 8, se: 8 }
        }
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
        Frame::NONE.inner_margin(Margin::ZERO).outer_margin(Margin {bottom: 4, ..Margin::ZERO}).show(ui, |ui| { 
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

pub struct H3 {
    text: String
}

impl H3 {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_owned() }
    }
}

impl Widget for H3 {
   fn ui(self, ui: &mut Ui) -> Response {
        Frame::NONE.inner_margin(Margin::ZERO).outer_margin(Margin {bottom: 2, ..Margin::ZERO}).show(ui, |ui| { 
            ui.label(RichText::new(&self.text).heading().size(15.0))
        }).inner
    }     
}




pub struct SimpleButton<'a> {
    text: String,
    style: &'a Style
}

impl <'a> SimpleButton <'a>  {
    pub fn new(text: &str, style: &'a Style) -> Self {
        Self { text: text.to_owned(), style }
    }
}

impl Widget for SimpleButton <'_>{
   fn ui(self, ui: &mut Ui) -> Response {
        ui.style_mut().spacing.button_padding = vec2(6.0, 6.0);
        let btn = Button::new(
            RichText::new(&self.text).size(16.0).color(Color32::WHITE),
        )
        .fill(self.style.main_color)
        .corner_radius(self.style.corner_radius);

        ui.add(btn)
    }     
}

pub struct IconButton<'a> {
    icon: String,
    style: &'a Style
}

impl <'a> IconButton <'a>  {
    pub fn new(icon: &str, style: &'a Style) -> Self {
        Self { icon: icon.to_owned(), style }
    }
}

pub const ICON_BUTTON_SIZE: f32 = 32.0;

impl Widget for IconButton <'_>{
   fn ui(self, ui: &mut Ui) -> Response {
            ui.style_mut().spacing.button_padding = vec2(6.0, 6.0);
            let btn = Button::new(
                RichText::new(&self.icon).size(20.0).color(Color32::WHITE),
            )
            .fill(self.style.main_color)
            .corner_radius(self.style.corner_radius);

            ui.add_sized([ICON_BUTTON_SIZE, ICON_BUTTON_SIZE], btn)
    }     
}



use eframe::egui::{Button, Color32, CornerRadius, FontId, Frame, Image, Key::F, Margin, Rect, Response, RichText, Stroke, TextEdit, Ui, Vec2, Widget, include_image, pos2, vec2};

const MAIN_GREEN: &str = "#007866";
const HOVER_GRAY: &str = "#282828";
const RULE_BACKGROUND: &str = "#00000000"; // Transparent
const RULE_STROKE: &str = "#FFFFFF4B";
const TAG_STROKE: &str = "#A0A0A0";
const BUTTON_TEXT: &str = "#FFFFFF";
const DELETE_RED: &str = "#ff0000";

pub struct Style {
    pub main_color: Color32,
    pub hover_color: Color32,
    pub rule_background: Color32,
    pub stroke_color: Color32,
    pub tag_stroke_color: Color32,
    pub button_text_color: Color32,
    pub delete_color: Color32,
    pub stroke_width: f32,
    pub corner_radius: CornerRadius,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            main_color: Color32::from_hex(MAIN_GREEN).unwrap(),
            hover_color: Color32::from_hex(HOVER_GRAY).unwrap(),
            rule_background: Color32::from_hex(RULE_BACKGROUND).unwrap(),
            stroke_color: Color32::from_hex(RULE_STROKE).unwrap(),
            tag_stroke_color: Color32::from_hex(TAG_STROKE).unwrap(),
            button_text_color: Color32::from_hex(BUTTON_TEXT).unwrap(),
            delete_color: Color32::from_hex(DELETE_RED).unwrap(),
            stroke_width: 1.0,
            corner_radius: CornerRadius::same(8),
        }
    }
}

impl Style {
    pub fn rule_frame(&self, background: Color32) -> Frame {
        Frame::NONE
            .fill(background)
            .stroke(Stroke::new(self.stroke_width, self.stroke_color))
            .corner_radius(self.corner_radius)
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

pub const BUTTON_PADDING: Vec2 = vec2(6.0, 6.0);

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
        ui.style_mut().spacing.button_padding = BUTTON_PADDING;
        let btn = Button::new(
            RichText::new(&self.text).size(16.0).color(self.style.button_text_color),
        )
        .fill(self.style.main_color)
        .corner_radius(self.style.corner_radius);

        ui.add(btn)
    }     
}

pub struct DeleteButton<'a> {
    text: String,
    style: &'a Style
}

impl <'a> DeleteButton <'a>  {
    pub fn new(text: &str, style: &'a Style) -> Self {
        Self {
            text: text.to_owned(), 
            style 
        }
    }
}

impl Widget for DeleteButton <'_>{
   fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            ui.style_mut().spacing.button_padding = BUTTON_PADDING;

            let image = Image::new(include_image!("assets/trash.svg")).fit_to_exact_size(vec2(16.0, 16.0));

            let text = RichText::new(self.text).size(16.0).color(self.style.button_text_color);

            let btn = Button::image_and_text(image, text)
                .fill(self.style.delete_color)
                .corner_radius(self.style.corner_radius);
    
            ui.add(btn)
        }).inner
    }       
}


/// One folder in a path. Depth zero is the root, with no connector.
pub struct FolderRow<'a> {
    text: &'a str,
    depth: usize,
}

impl<'a> FolderRow<'a> {
    const ICON_SIZE: f32 = 18.0;
    const INDENT: f32 = 24.0;

    pub fn new(text: &'a str, depth: usize) -> Self {
        Self { text, depth }
    }

    fn tree_connector(ui: &Ui, icon: Rect) {
        let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
        let parent_x = icon.center().x - Self::INDENT;
        let start = pos2(parent_x, icon.top() - ui.spacing().item_spacing.y);
        let corner = pos2(parent_x, icon.center().y);
        let end = pos2(icon.left() - 3.0, corner.y);

        ui.painter().line_segment([start, corner], stroke);
        ui.painter().line_segment([corner, end], stroke);
    }
}

impl Widget for FolderRow<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            ui.add_space(Self::INDENT * self.depth as f32);
            let icon = ui.add(
                Image::new(include_image!("assets/folder-closed.svg"))
                    .fit_to_exact_size(vec2(Self::ICON_SIZE, Self::ICON_SIZE))
                    .tint(ui.visuals().text_color()),
            );
            if self.depth > 0 {
                Self::tree_connector(ui, icon.rect);
            }
            ui.add(H3::new(self.text));
        })
        .response
    }
}


#[derive(Debug)]
pub enum CollapseDirection {
    Up,
    Down,
    Left,
    Right
}

pub struct CollapseWidget {
    direction: CollapseDirection,   
}

impl CollapseWidget {
    pub fn new(direction: CollapseDirection) -> Self {
        CollapseWidget {
            direction,
        }
    }
}

impl Widget for CollapseWidget {
    fn ui(self, ui: &mut Ui) -> Response {
        let image = match self.direction {
            CollapseDirection::Up => Image::new(include_image!("assets/chevron-up.svg")),
            CollapseDirection::Down => Image::new(include_image!("assets/chevron-down.svg")),
            CollapseDirection::Left => Image::new(include_image!("assets/chevron-left.svg")),
            CollapseDirection::Right => Image::new(include_image!("assets/chevron-right.svg")),
        }.fit_to_exact_size(vec2(18.0, 18.0)).tint(ui.visuals().text_color());

        ui.add(image)
    }
}


pub struct TextInput <'a> {
    text: &'a mut String,
    style: &'a Style
}

impl <'a> TextInput <'a> {
    pub fn new(text: &'a mut String, style: &'a Style) -> Self {
        TextInput {
            text,
            style
        }
    }

    pub fn text(&self) -> String {
        self.text.to_owned()
    }
}

impl Widget for TextInput <'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {

            let frame = Frame::NONE
                .fill(Color32::from_gray(25))
                .stroke(Stroke::new(1.0, self.style.stroke_color))
                .corner_radius(self.style.corner_radius)
                .inner_margin(Margin::symmetric(10, 6));

            ui.add(
                TextEdit::singleline(self.text)
                    .hint_text("Enter Rule Name")
                    .desired_width(200.0)
                    .font(FontId::monospace(18.0))
                    .frame(frame)
            )
        }).inner
    }
}
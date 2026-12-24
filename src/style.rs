use eframe::egui::*;
use std::sync::Arc;
pub const INK: Color32 = Color32::from_rgb(26, 34, 55);
pub const SUB: Color32 = Color32::from_rgb(91, 104, 130);
pub const LINE: Color32 = Color32::from_rgb(222, 227, 238);
pub const BG: Color32 = Color32::from_rgb(245, 247, 252);
pub const ACC: Color32 = Color32::from_rgb(83, 73, 211);
pub const TINT: Color32 = Color32::from_rgb(236, 234, 255);
pub const MINT: Color32 = Color32::from_rgb(15, 119, 105);
pub const DARK: Color32 = Color32::from_rgb(21, 27, 49);
pub const WHITE: Color32 = Color32::WHITE;
pub const WARN: Color32 = Color32::from_rgb(167, 71, 31);
pub fn setup(ctx: &Context) {
    let mut f = FontDefinitions::default();
    let fonts =
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:/Windows".into()))
            .join("Fonts");
    let font = |names: &[&str]| {
        names
            .iter()
            .find_map(|name| std::fs::read(fonts.join(name)).ok())
    };
    if let Some(data) = font(&["msyh.ttc", "simhei.ttf", "simsun.ttc"]) {
        f.font_data
            .insert("cn".into(), Arc::new(FontData::from_owned(data)));
        for k in [FontFamily::Proportional, FontFamily::Monospace] {
            f.families.get_mut(&k).unwrap().insert(0, "cn".into());
        }
    }
    for (name, options) in [
        ("strong", vec!["msyhbd.ttc", "simhei.ttf"]),
        ("icons", vec!["SegoeIcons.ttf", "segmdl2.ttf"]),
    ] {
        let mut faces = f.families[&FontFamily::Proportional].clone();
        if let Some(data) = font(&options) {
            f.font_data
                .insert(name.into(), Arc::new(FontData::from_owned(data)));
            faces.insert(0, name.into())
        }
        f.families.insert(FontFamily::Name(name.into()), faces);
    }
    ctx.set_fonts(f);
    let mut s = (*ctx.style()).clone();
    s.visuals = Visuals::light();
    s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, LINE);
    s.visuals.panel_fill = BG;
    s.visuals.window_fill = WHITE;
    s.visuals.extreme_bg_color = WHITE;
    s.visuals.override_text_color = Some(INK);
    s.visuals.selection.bg_fill = TINT;
    s.visuals.selection.stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, LINE);
    s.visuals.widgets.inactive.weak_bg_fill = BG;
    s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACC);
    s.visuals.hyperlink_color = ACC;
    for (k, size) in [
        (TextStyle::Body, 14.),
        (TextStyle::Button, 14.),
        (TextStyle::Small, 12.),
        (TextStyle::Heading, 22.),
    ] {
        s.text_styles.insert(k, FontId::proportional(size));
    }
    s.spacing.item_spacing = vec2(9., 9.);
    s.spacing.button_padding = vec2(12., 7.);
    s.spacing.interact_size = vec2(34., 32.);
    s.spacing.icon_width = 18.;
    ctx.set_style(s);
}
pub fn bold(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("strong".into()))
}
pub fn sym(n: f32) -> FontId {
    FontId::new(n, FontFamily::Name("icons".into()))
}
pub fn title(t: impl Into<String>, n: f32) -> RichText {
    RichText::new(t).font(bold(n)).color(INK)
}
pub fn sub(t: impl Into<String>) -> RichText {
    RichText::new(t).size(13.).color(SUB)
}
pub fn card() -> Frame {
    Frame::new()
        .fill(WHITE)
        .inner_margin(18)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(14)
}
pub fn btn(ui: &mut Ui, t: impl Into<String>, primary: bool) -> bool {
    let (bg, fg, stroke) = if primary {
        (ACC, WHITE, ACC)
    } else {
        (WHITE, INK, LINE)
    };
    ui.add(
        Button::new(RichText::new(t).color(fg).size(14.))
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, stroke))
            .min_size(vec2(0., 36.))
            .corner_radius(8),
    )
    .clicked()
}
pub fn chip(ui: &mut Ui, t: impl Into<String>, selected: bool) -> bool {
    ui.add(
        Button::new(
            RichText::new(t)
                .size(13.)
                .color(if selected { ACC } else { SUB }),
        )
        .fill(if selected { TINT } else { BG })
        .min_size(vec2(0., 30.))
        .corner_radius(7)
        .stroke(Stroke::NONE),
    )
    .clicked()
}
pub fn tag(ui: &mut Ui, t: impl Into<String>, color: Color32) {
    Frame::new()
        .inner_margin(Margin::symmetric(8, 4))
        .fill(color.gamma_multiply(0.09))
        .corner_radius(6)
        .show(ui, |ui| {
            ui.label(RichText::new(t).size(12.).color(color));
        });
}
pub fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter().rect_filled(r, 0, LINE);
}
pub fn field(ui: &mut Ui, s: &mut String, hint: &str, w: f32) -> Response {
    ui.add(
        TextEdit::singleline(s)
            .desired_width(w)
            .margin(Margin::symmetric(10, 8))
            .hint_text(hint),
    )
}
pub fn icon(ui: &mut Ui, s: &str, color: Color32, n: f32) {
    ui.label(RichText::new(s).font(sym(n)).color(color));
}
pub fn illustration(ui: &Ui, r: Rect) {
    let p = ui.painter_at(r);
    let w = r.width();
    let h = r.height();
    for i in 0..65 {
        let u = i as f32 / 64.;
        let points = (0..=110)
            .map(|x| {
                let x = x as f32 / 110.;
                r.min
                    + vec2(
                        w * x,
                        h * (0.53 + u * 0.31 + (x * 6.7 + u * 2.1).sin() * (0.09 + 0.30 * x)
                            - 0.21 * x),
                    )
            })
            .collect();
        p.add(Shape::line(
            points,
            Stroke::new(
                0.85_f32,
                Color32::from_rgba_unmultiplied(157, 169, 255, (64. + u * 112.) as u8),
            ),
        ));
    }
    let mut fade = Mesh::default();
    for (i, (x, alpha)) in [(0., 255), (w * 0.22, 0), (w * 0.78, 0), (w, 255)]
        .into_iter()
        .enumerate()
    {
        let color = Color32::from_rgba_unmultiplied(39, 43, 87, alpha);
        fade.colored_vertex(r.min + vec2(x, 0.), color);
        fade.colored_vertex(r.min + vec2(x, h), color);
        if i > 0 {
            let j = (i * 2) as u32;
            fade.add_triangle(j - 2, j - 1, j);
            fade.add_triangle(j, j - 1, j + 1);
        }
    }
    p.add(Shape::mesh(fade));
    for (x, y, s) in [
        (0.62, 0.16, 4.),
        (0.86, 0.32, 2.),
        (0.37, 0.29, 2.2),
        (0.51, 0.44, 2.),
        (0.74, 0.58, 3.8),
        (0.21, 0.65, 2.6),
    ] {
        let c = r.min + vec2(w * x, h * y);
        p.circle_filled(c, s + 4., Color32::from_white_alpha(32));
        p.circle_filled(c, s, WHITE);
    }
}

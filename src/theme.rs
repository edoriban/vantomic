use eframe::egui;

pub const CRT_BG: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
pub const CRT_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 255, 0);
pub const CRT_DIM_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 180, 0);
pub const CRT_DARK_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 60, 0);
pub const CRT_PANEL_BG: egui::Color32 = egui::Color32::from_rgb(15, 15, 15);

pub fn apply_crt_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.override_text_style = Some(egui::TextStyle::Monospace);

    style.visuals.window_fill = CRT_PANEL_BG;
    style.visuals.panel_fill = CRT_BG;
    style.visuals.extreme_bg_color = CRT_BG;

    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, CRT_GREEN);
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, CRT_DIM_GREEN);
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, CRT_GREEN);
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0, CRT_GREEN);

    style.visuals.widgets.noninteractive.bg_fill = CRT_PANEL_BG;
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(20, 20, 20);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 40, 0);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 60, 0);

    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, CRT_DARK_GREEN);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, CRT_DARK_GREEN);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, CRT_DIM_GREEN);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5, CRT_GREEN);

    style.visuals.selection.bg_fill = egui::Color32::from_rgb(0, 80, 0);
    style.visuals.selection.stroke = egui::Stroke::new(1.0, CRT_GREEN);

    ctx.set_style(style);
}

pub fn draw_scanlines(painter: &egui::Painter, rect: egui::Rect) {
    let line_spacing = 3.0;
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(0, 0, 0, 25)),
        );
        y += line_spacing;
    }
}

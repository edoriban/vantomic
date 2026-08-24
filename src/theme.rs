use eframe::egui;

pub const CRT_BG: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
pub const CRT_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 255, 0);
pub const CRT_DIM_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 180, 0);
pub const CRT_DARK_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 60, 0);
pub const CRT_PANEL_BG: egui::Color32 = egui::Color32::from_rgb(15, 15, 15);
pub const CRT_WARN_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 120, 0);

pub fn apply_crt_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    style.override_text_style = Some(egui::TextStyle::Monospace);

    style.visuals.window_fill = CRT_PANEL_BG;
    style.visuals.panel_fill = CRT_BG;
    style.visuals.extreme_bg_color = CRT_BG;

    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, CRT_GREEN);
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, CRT_DIM_GREEN);
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5_f32, CRT_GREEN);
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(2.0_f32, CRT_GREEN);

    style.visuals.widgets.noninteractive.bg_fill = CRT_PANEL_BG;
    style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(20, 20, 20);
    style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 40, 0);
    style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 60, 0);

    style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, CRT_DARK_GREEN);
    style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, CRT_DARK_GREEN);
    style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, CRT_DIM_GREEN);
    style.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.5_f32, CRT_GREEN);

    style.visuals.selection.bg_fill = egui::Color32::from_rgb(0, 80, 0);
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, CRT_GREEN);

    // Sharp corners — CRT monitors don't have rounded UI
    let sharp = egui::CornerRadius::same(1);
    style.visuals.widgets.noninteractive.corner_radius = sharp;
    style.visuals.widgets.inactive.corner_radius = sharp;
    style.visuals.widgets.hovered.corner_radius = sharp;
    style.visuals.widgets.active.corner_radius = sharp;
    style.visuals.window_corner_radius = egui::CornerRadius::ZERO;
    style.visuals.menu_corner_radius = egui::CornerRadius::ZERO;

    ctx.set_style(style);
}

/// Per-viewport CRT overlay: scanlines + vignette over THIS context's own
/// screen rect, painted on a Foreground layer (pure painting — cannot
/// intercept input). Called once per surface: root update() AND every note
/// viewport body.
pub fn paint_crt_overlay(ctx: &egui::Context) {
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("crt_overlay"),
    ));
    draw_scanlines(&painter, ctx.screen_rect());
    draw_vignette(&painter, ctx.screen_rect());
}

pub fn draw_scanlines(painter: &egui::Painter, rect: egui::Rect) {
    let line_spacing = 2.0;
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_premultiplied(0, 0, 0, 45)),
        );
        y += line_spacing;
    }
}

/// Simulate CRT vignette — darken edges and corners with layered rects.
pub fn draw_vignette(painter: &egui::Painter, rect: egui::Rect) {
    let layers = 6;
    let max_inset = rect.width().min(rect.height()) * 0.15;

    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let inset = max_inset * (1.0 - t);
        let alpha = (40.0 * (1.0 - t)) as u8;
        let band = rect.shrink(inset);
        // Draw only the outer ring (full rect minus inner)
        // Top band
        painter.rect_filled(
            egui::Rect::from_min_max(rect.left_top(), egui::pos2(rect.right(), band.top())),
            0.0,
            egui::Color32::from_rgba_premultiplied(0, 0, 0, alpha),
        );
        // Bottom band
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(rect.left(), band.bottom()), rect.right_bottom()),
            0.0,
            egui::Color32::from_rgba_premultiplied(0, 0, 0, alpha),
        );
        // Left band
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), band.top()),
                egui::pos2(band.left(), band.bottom()),
            ),
            0.0,
            egui::Color32::from_rgba_premultiplied(0, 0, 0, alpha),
        );
        // Right band
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(band.right(), band.top()),
                egui::pos2(rect.right(), band.bottom()),
            ),
            0.0,
            egui::Color32::from_rgba_premultiplied(0, 0, 0, alpha),
        );
    }
}

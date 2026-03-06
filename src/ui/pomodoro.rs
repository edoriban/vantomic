use eframe::egui;

use crate::models::pomodoro::Pomodoro;
use crate::theme::{CRT_DARK_GREEN, CRT_DIM_GREEN, CRT_GREEN};

pub fn render_pomodoro(pomodoro: &mut Pomodoro, completed_today: u32, ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(10.0);

        // Phase label
        ui.label(
            egui::RichText::new(pomodoro.phase_label())
                .size(24.0)
                .color(CRT_DIM_GREEN),
        );

        ui.add_space(10.0);

        // Circular progress ring with timer inside
        let ring_size = 180.0;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ring_size, ring_size), egui::Sense::hover());
        let painter = ui.painter();
        let center = rect.center();
        let radius = ring_size / 2.0 - 10.0;

        // Track (background circle)
        painter.circle_stroke(center, radius, egui::Stroke::new(4.0, CRT_DARK_GREEN));

        // Glow arc (semi-transparent phosphor effect)
        let progress = pomodoro.progress();
        if progress > 0.0 {
            let glow_color = egui::Color32::from_rgba_unmultiplied(0, 255, 0, 40);
            draw_arc(painter, center, radius, progress, egui::Stroke::new(8.0, glow_color));
        }

        // Progress arc
        if progress > 0.0 {
            draw_arc(painter, center, radius, progress, egui::Stroke::new(4.0, CRT_GREEN));
        }

        // Timer text centered in the ring
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            pomodoro.formatted_time(),
            egui::FontId::monospace(48.0),
            CRT_GREEN,
        );

        ui.add_space(15.0);

        // Buttons
        ui.horizontal(|ui| {
            ui.add_space(ui.available_width() / 2.0 - 100.0);

            let start_label = if pomodoro.running {
                "[ PAUSE ]"
            } else {
                "[ START ]"
            };
            if ui
                .button(egui::RichText::new(start_label).size(18.0).color(CRT_GREEN))
                .clicked()
            {
                pomodoro.start_pause();
            }

            ui.add_space(10.0);

            if ui
                .button(
                    egui::RichText::new("[ RESET ]")
                        .size(18.0)
                        .color(CRT_DIM_GREEN),
                )
                .clicked()
            {
                pomodoro.reset();
            }
        });

        ui.add_space(10.0);

        // Horizontal progress bar (secondary indicator)
        let bar_width = ui.available_width() * 0.8;
        let (bar_rect, _) =
            ui.allocate_exact_size(egui::vec2(bar_width, 8.0), egui::Sense::hover());
        let bar_painter = ui.painter();
        bar_painter.rect_filled(bar_rect, 2.0, CRT_DARK_GREEN);
        let mut filled = bar_rect;
        filled.set_width(bar_rect.width() * progress);
        bar_painter.rect_filled(filled, 2.0, CRT_GREEN);

        ui.add_space(10.0);

        // Session counter
        ui.label(
            egui::RichText::new(format!("COMPLETED: {completed_today}"))
                .size(16.0)
                .color(CRT_DIM_GREEN),
        );
    });
}

fn draw_arc(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    progress: f32,
    stroke: egui::Stroke,
) {
    let segments = 64;
    let start_angle = -std::f32::consts::FRAC_PI_2; // 12 o'clock (top)
    let sweep = progress * std::f32::consts::TAU;
    let points: Vec<egui::Pos2> = (0..=segments)
        .map(|i| {
            let t = i as f32 / segments as f32;
            let angle = start_angle + t * sweep;
            egui::pos2(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect();

    if points.len() >= 2 {
        let shape = egui::epaint::PathShape::line(points, stroke);
        painter.add(shape);
    }
}

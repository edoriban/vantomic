use eframe::egui;

use crate::models::pomodoro::{Pomodoro, SESSIONS_PER_CYCLE};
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

        ui.add_space(12.0);

        // Session cycle dots: filled for completed, hollow for remaining
        let dots_count = SESSIONS_PER_CYCLE;
        let dot_radius = 5.0;
        let dot_spacing = 18.0;
        let total_width = dots_count as f32 * dot_spacing - (dot_spacing - dot_radius * 2.0);
        let (dots_rect, _) = ui.allocate_exact_size(
            egui::vec2(total_width, dot_radius * 2.0 + 4.0),
            egui::Sense::hover(),
        );
        let dots_painter = ui.painter();
        let dots_y = dots_rect.center().y;
        let dots_start_x = dots_rect.center().x - (dots_count as f32 - 1.0) * dot_spacing / 2.0;

        for d in 0..dots_count {
            let cx = dots_start_x + d as f32 * dot_spacing;
            let pos = egui::pos2(cx, dots_y);
            if d < pomodoro.session_in_cycle {
                dots_painter.circle_filled(pos, dot_radius, CRT_GREEN);
            } else {
                dots_painter.circle_stroke(
                    pos,
                    dot_radius,
                    egui::Stroke::new(1.5, CRT_DARK_GREEN),
                );
            }
        }

        ui.add_space(8.0);

        // Session counter
        ui.label(
            egui::RichText::new(format!(
                "SESSIONS: {}/{} | TODAY: {}",
                pomodoro.session_in_cycle, SESSIONS_PER_CYCLE, completed_today
            ))
            .size(13.0)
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

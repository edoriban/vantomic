use eframe::egui;

use crate::app::SharedPomodoro;
use crate::models::pomodoro::{Pomodoro, SESSIONS_PER_CYCLE};
use crate::theme::{self, CRT_BG, CRT_DARK_GREEN, CRT_DIM_GREEN, CRT_GREEN, CRT_WARN_GREEN};
use crate::ui::atoms::{crt_button, crt_button_dim, crt_heading};

const HEADER_H: f32 = 24.0;
const CLOSE_BTN_W: f32 = 32.0;

/// Renders the pomodoro timer as an independent OS-level deferred viewport
/// (same pattern as sticky notes): borderless, always-on-top, manual anchored
/// header-strip drag, per-viewport CRT overlay.
pub fn render_pomodoro_viewport(
    ctx: &egui::Context,
    class: egui::ViewportClass,
    shared: &SharedPomodoro,
) {
    theme::apply_crt_style(ctx);

    match class {
        // Graceful fallback on backends without viewport support: identical
        // body wrapped in an in-app resizable window.
        egui::ViewportClass::Embedded
        | egui::ViewportClass::Root
        | egui::ViewportClass::Immediate => {
            egui::Window::new(egui::RichText::new("pomodoro").monospace())
                .resizable(true)
                .show(ctx, |ui| render_pomodoro_surface(ui, ctx, shared, false));
        }
        egui::ViewportClass::Deferred => {
            let frame = egui::Frame::default()
                .fill(CRT_BG)
                .inner_margin(egui::Margin::same(0))
                .outer_margin(egui::Margin::same(0));
            egui::CentralPanel::default()
                .frame(frame)
                .show(ctx, |ui| render_pomodoro_surface(ui, ctx, shared, true));
        }
    }

    theme::paint_crt_overlay(ctx);
}

fn render_pomodoro_surface(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    shared: &SharedPomodoro,
    deferred: bool,
) {
    let mut ps = shared.lock().unwrap();

    // ---- Header strip: drag area + [x] close ----
    let available = ui.available_rect_before_wrap();
    let header_rect =
        egui::Rect::from_min_size(available.min, egui::vec2(available.width(), HEADER_H));
    let btn_rect = egui::Rect::from_min_size(
        egui::pos2(header_rect.right() - CLOSE_BTN_W, header_rect.top()),
        egui::vec2(CLOSE_BTN_W, HEADER_H),
    );
    let drag_rect = egui::Rect::from_min_max(
        header_rect.min,
        egui::pos2(btn_rect.left(), header_rect.bottom()),
    );

    ui.painter().rect_filled(header_rect, 0.0, CRT_DARK_GREEN);
    ui.painter().text(
        egui::pos2(drag_rect.left() + 8.0, header_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "POMODORO",
        egui::FontId::monospace(12.0),
        CRT_GREEN,
    );

    let resp = ui.interact(
        drag_rect,
        egui::Id::new("pomodoro_drag"),
        egui::Sense::click_and_drag(),
    );

    // Manual anchored drag (header strip ONLY). NEVER ViewportCommand::StartDrag
    // — on X11 it is gated on window focus and misusing it steals input.
    if deferred {
        let vp_rect = ctx
            .input(|i| i.viewport().outer_rect)
            .unwrap_or(egui::Rect::NOTHING);
        if resp.drag_started() {
            ps.drag_origin = Some([vp_rect.left(), vp_rect.top()]);
        }

        let target: Option<[f32; 2]> = if resp.dragged() || resp.drag_stopped() {
            match ps.drag_origin {
                Some(origin) => ctx.input(|i| {
                    match (i.pointer.press_origin(), i.pointer.latest_pos()) {
                        (Some(down), Some(cur)) => {
                            Some(crate::ui::notes::drag_target(origin, down, cur))
                        }
                        _ => None,
                    }
                }),
                None => None,
            }
        } else {
            None
        };

        if resp.dragged() {
            if let Some([x, y]) = target {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(x, y)));
            }
        }
        if resp.drag_stopped() {
            ps.drag_origin = None;
        }
    }

    // [x]: record a close request; the ROOT consumes it (hides the OS window).
    // Viewports never mutate visibility themselves.
    let close_btn = egui::Button::new(
        egui::RichText::new("[x]").size(12.0).color(CRT_WARN_GREEN),
    );
    if ui.put(btn_rect, close_btn).clicked() {
        ps.close_requested = true;
    }

    // ---- Body dispatch: full ring + controls ----
    let completed_today = ps.completed_today;
    render_pomodoro(&mut ps.pomo, completed_today, ui);
}

pub fn render_pomodoro(pomodoro: &mut Pomodoro, completed_today: u32, ui: &mut egui::Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(6.0);

        // Phase label
        crt_heading(ui, pomodoro.phase_label(), 16.0, CRT_DIM_GREEN);

        ui.add_space(6.0);

        // Circular progress ring with timer inside
        let ring_size = 140.0;
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ring_size, ring_size), egui::Sense::hover());
        let painter = ui.painter();
        let center = rect.center();
        let radius = ring_size / 2.0 - 8.0;

        // Track (background circle)
        painter.circle_stroke(center, radius, egui::Stroke::new(4.0_f32, CRT_DARK_GREEN));

        // Glow arc (semi-transparent phosphor effect)
        let progress = pomodoro.progress();
        if progress > 0.0 {
            let glow_color = egui::Color32::from_rgba_unmultiplied(0, 255, 0, 40);
            draw_arc(painter, center, radius, progress, egui::Stroke::new(8.0_f32, glow_color));
        }

        // Progress arc
        if progress > 0.0 {
            draw_arc(painter, center, radius, progress, egui::Stroke::new(4.0_f32, CRT_GREEN));
        }

        // Timer text centered in the ring
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            pomodoro.formatted_time(),
            egui::FontId::monospace(36.0),
            CRT_GREEN,
        );

        ui.add_space(10.0);

        // Buttons
        ui.horizontal(|ui| {
            ui.add_space(ui.available_width() / 2.0 - 80.0);

            let start_label = if pomodoro.running {
                "[ PAUSE ]"
            } else {
                "[ START ]"
            };
            if crt_button(ui, start_label, 14.0).clicked() {
                pomodoro.start_pause();
            }

            ui.add_space(8.0);

            if crt_button_dim(ui, "[ RESET ]", 14.0).clicked() {
                pomodoro.reset();
            }
        });

        ui.add_space(8.0);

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
                    egui::Stroke::new(1.5_f32, CRT_DARK_GREEN),
                );
            }
        }

        ui.add_space(6.0);

        // Session counter
        let session_text = format!(
            "SESSIONS: {}/{} | TODAY: {}",
            pomodoro.session_in_cycle, SESSIONS_PER_CYCLE, completed_today
        );
        crt_heading(ui, &session_text, 11.0, CRT_DIM_GREEN);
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

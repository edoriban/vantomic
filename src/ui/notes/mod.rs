mod bullets;
mod checklist;
mod header;
mod text_note;

use eframe::egui;
use std::time::Instant;

use crate::app::{geometry_differs, SharedNotes};
use crate::models::note::NoteKind;
use crate::theme::{self, CRT_DARK_GREEN, CRT_GREEN};
use crate::ui::atoms::crt_text_input_small;

const HEADER_H: f32 = 24.0;
const CLOSE_BTN_W: f32 = 32.0;

pub use header::render_note_toolbar;

/// Anchored drag math (pure): target window position = drag-start origin +
/// total pointer displacement since press. NO per-frame delta accumulation and
/// NO live-rect reads during drag, so WM command latency cannot cause jitter.
pub(crate) fn drag_target(origin: [f32; 2], down_pos: egui::Pos2, cur_pos: egui::Pos2) -> [f32; 2] {
    [
        origin[0] + (cur_pos.x - down_pos.x),
        origin[1] + (cur_pos.y - down_pos.y),
    ]
}

/// Renders one sticky note as an independent OS-level deferred viewport.
///
/// Early-returns when the note vanished (deleted mid-frame race); registration
/// stops next root frame and the Close command tears the OS window down.
pub fn render_note_viewport(
    ctx: &egui::Context,
    class: egui::ViewportClass,
    shared: &SharedNotes,
    id: u64,
) {
    // Deleted-mid-frame guard: nothing below may panic on a missing id.
    {
        let sh = shared.lock().unwrap();
        if !sh.data.notes.iter().any(|n| n.id == id) {
            return;
        }
    }

    // Styles are per-pass; re-applying inside each viewport is idempotent.
    theme::apply_crt_style(ctx);

    match class {
        // Graceful fallback on backends without viewport support: identical
        // body wrapped in an in-app resizable window.
        egui::ViewportClass::Embedded
        | egui::ViewportClass::Root
        | egui::ViewportClass::Immediate => {
            egui::Window::new(egui::RichText::new(format!("note {id}")).monospace())
                .resizable(true)
                .show(ctx, |ui| render_note_surface(ui, ctx, shared, false, id));
        }
        egui::ViewportClass::Deferred => {
            let frame = egui::Frame::default()
                .fill(theme::CRT_BG)
                .inner_margin(egui::Margin::same(0))
                .outer_margin(egui::Margin::same(0));
            egui::CentralPanel::default()
                .frame(frame)
                .show(ctx, |ui| render_note_surface(ui, ctx, shared, true, id));
        }
    }

    theme::paint_crt_overlay(ctx);
}

fn render_note_surface(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    shared: &SharedNotes,
    deferred: bool,
    id: u64,
) {
    let mut sh = shared.lock().unwrap();
    let Some(idx) = sh.data.notes.iter().position(|n| n.id == id) else {
        return;
    };

    // ---- Header strip: drag area + editable title + [X] close ----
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

    let display_title = sh.data.notes[idx]
        .title
        .clone()
        .unwrap_or_else(|| format!("#{} {}", id, sh.data.notes[idx].kind.label()));
    let editing_key = egui::Id::new(("editing_title", id));
    let mut editing = ui.data(|d| d.get_temp::<bool>(editing_key)).unwrap_or(false);

    let resp = ui.interact(
        drag_rect,
        egui::Id::new(("note_drag", id)),
        egui::Sense::click_and_drag(),
    );

    // Manual anchored drag (header strip ONLY). NEVER ViewportCommand::StartDrag
    // — on X11 it is gated on window focus and misusing it steals input.
    if deferred && !editing {
        let vp_rect = ctx
            .input(|i| i.viewport().outer_rect)
            .unwrap_or(egui::Rect::NOTHING);
        if resp.drag_started() {
            sh.drag_origins.insert(id, [vp_rect.left(), vp_rect.top()]);
            // Arm debounce exactly once per drag (geometry will change).
            sh.debounce.arm_if_changed(true, Instant::now());
        }

        let target: Option<[f32; 2]> = if resp.dragged() || resp.drag_stopped() {
            match sh.drag_origins.get(&id).copied() {
                Some(origin) => ctx.input(|i| {
                    match (i.pointer.press_origin(), i.pointer.latest_pos()) {
                        (Some(down), Some(cur)) => Some(drag_target(origin, down, cur)),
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
            // Zero-displacement drags land back on the origin: geometry_differs
            // keeps them from dirtying persistence.
            if let Some([x, y]) = target {
                let size = sh.data.notes[idx].size.unwrap_or([240.0, 150.0]);
                let final_rect = egui::Rect::from_min_size(
                    egui::pos2(x, y),
                    egui::vec2(size[0], size[1]),
                );
                let changed = geometry_differs(sh.data.notes[idx].pos, sh.data.notes[idx].size, final_rect);
                if changed {
                    sh.data.notes[idx].pos = Some([x, y]);
                    sh.debounce.arm_if_changed(true, Instant::now());
                }
            }
            sh.drag_origins.remove(&id);
            sh.drag_stopped_seen = true;
        }
    }

    // Title: non-interactive label (drags pass through to the strip);
    // double-click switches to an inline editor (apply-phase polish affordance).
    if !editing {
        ui.painter().text(
            egui::pos2(drag_rect.left() + 8.0, header_rect.center().y),
            egui::Align2::LEFT_CENTER,
            &display_title,
            egui::FontId::monospace(12.0),
            CRT_GREEN,
        );
        if resp.double_clicked() {
            if sh.data.notes[idx].title.is_none() {
                sh.data.notes[idx].title = Some(display_title.clone());
                sh.content_dirty = true;
            }
            ui.data_mut(|d| d.insert_temp(editing_key, true));
            editing = true;
        }
    }

    // [X]: record a close request; the ROOT consumes it (deletes the note and
    // closes the OS window). Viewports never persist anything themselves.
    let close_btn = egui::Button::new(
        egui::RichText::new("[x]")
            .size(12.0)
            .color(crate::theme::CRT_WARN_GREEN),
    );
    if ui.put(btn_rect, close_btn).clicked() {
        sh.close_requests.push(id);
    }

    // Inline title editor replaces the strip's title area while active.
    if editing {
        let mut title_buf = sh.data.notes[idx].title.clone().unwrap_or_default();
        let editor = crt_text_input_small(&mut title_buf, (drag_rect.width() - 8.0).max(40.0));
        let edit_resp = ui.put(drag_rect.shrink(2.0), editor);
        if edit_resp.changed() {
            sh.data.notes[idx].title = Some(title_buf);
            sh.content_dirty = true;
        }
        if edit_resp.lost_focus() {
            ui.data_mut(|d| d.insert_temp(editing_key, false));
        }
    }

    // ---- Body dispatch: existing kind renderers, signatures unchanged ----
    let content_changed = {
        let note = &mut sh.data.notes[idx];
        note.kind.sort_checklist();
        match &mut note.kind {
            NoteKind::Text { content } => text_note::render_text_note(content, ui),
            NoteKind::Checklist { items } => checklist::render_checklist(items, note.id, ui),
            NoteKind::Bullets { items } => bullets::render_bullets(items, note.id, ui),
        }
    };
    if content_changed {
        sh.content_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::NotesShared;
    use crate::models::note::{NoteKind, NotesData};

    #[test]
    fn drag_target_applies_basic_displacement() {
        let t = drag_target([100.0, 50.0], egui::pos2(20.0, 10.0), egui::pos2(60.0, 35.0));
        assert_eq!(t, [140.0, 75.0]);
    }

    #[test]
    fn zero_displacement_drag_returns_origin() {
        let p = egui::pos2(33.0, 44.0);
        assert_eq!(drag_target([100.0, 50.0], p, p), [100.0, 50.0]);
    }

    #[test]
    fn negative_direction_drag_moves_backwards() {
        let t = drag_target([100.0, 50.0], egui::pos2(80.0, 80.0), egui::pos2(30.0, 60.0));
        assert_eq!(t, [50.0, 30.0]);
    }

    #[test]
    fn missing_id_returns_without_panicking() {
        let ctx = egui::Context::default();
        let shared: SharedNotes = std::sync::Arc::new(std::sync::Mutex::new(NotesShared::new(
            NotesData {
                notes: Vec::new(),
                next_id: 1,
            },
        )));
        // Deleted-mid-frame integration guard: must be a silent no-op.
        render_note_viewport(&ctx, egui::ViewportClass::Deferred, &shared, 42);
    }

    #[allow(dead_code)]
    fn kind_label_smoke(n: &NoteKind) -> &str {
        n.label()
    }
}

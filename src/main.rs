#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::time::Instant;

// ── Pomodoro ────────────────────────────────────────────────

const WORK_SECS: u32 = 25 * 60;
const BREAK_SECS: u32 = 5 * 60;

#[derive(PartialEq, Clone, Copy)]
enum PomodoroPhase {
    Work,
    Break,
}

struct Pomodoro {
    remaining_secs: u32,
    phase: PomodoroPhase,
    running: bool,
    last_tick: Option<Instant>,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            remaining_secs: WORK_SECS,
            phase: PomodoroPhase::Work,
            running: false,
            last_tick: None,
        }
    }
}

impl Pomodoro {
    fn tick(&mut self) {
        if !self.running {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.last_tick {
            let elapsed = now.duration_since(last).as_secs() as u32;
            if elapsed >= 1 {
                self.remaining_secs = self.remaining_secs.saturating_sub(elapsed);
                self.last_tick = Some(now);
                if self.remaining_secs == 0 {
                    self.toggle_phase();
                }
            }
        } else {
            self.last_tick = Some(now);
        }
    }

    fn toggle_phase(&mut self) {
        match self.phase {
            PomodoroPhase::Work => {
                self.phase = PomodoroPhase::Break;
                self.remaining_secs = BREAK_SECS;
            }
            PomodoroPhase::Break => {
                self.phase = PomodoroPhase::Work;
                self.remaining_secs = WORK_SECS;
            }
        }
        self.running = false;
        self.last_tick = None;
    }

    fn start_pause(&mut self) {
        self.running = !self.running;
        if !self.running {
            self.last_tick = None;
        }
    }

    fn reset(&mut self) {
        self.remaining_secs = match self.phase {
            PomodoroPhase::Work => WORK_SECS,
            PomodoroPhase::Break => BREAK_SECS,
        };
        self.running = false;
        self.last_tick = None;
    }

    fn formatted_time(&self) -> String {
        let m = self.remaining_secs / 60;
        let s = self.remaining_secs % 60;
        format!("{m:02}:{s:02}")
    }

    fn phase_label(&self) -> &str {
        match self.phase {
            PomodoroPhase::Work => "WORK",
            PomodoroPhase::Break => "BREAK",
        }
    }
}

// ── Sticky Notes ────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone)]
struct StickyNote {
    text: String,
}

#[derive(Serialize, Deserialize)]
struct NotesData {
    notes: Vec<StickyNote>,
}

impl Default for NotesData {
    fn default() -> Self {
        Self {
            notes: vec![StickyNote {
                text: String::from("Welcome to vantomic!"),
            }],
        }
    }
}

fn notes_path() -> std::path::PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    base.join("vantomic_notes.json")
}

fn load_notes() -> NotesData {
    let path = notes_path();
    std::fs::read_to_string(&path)
        .ok()
        .and_then(|data| serde_json::from_str(&data).ok())
        .unwrap_or_default()
}

fn save_notes(data: &NotesData) {
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = std::fs::write(notes_path(), json);
    }
}

// ── CRT Colors ──────────────────────────────────────────────

const CRT_BG: egui::Color32 = egui::Color32::from_rgb(10, 10, 10);
const CRT_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 255, 0);
const CRT_DIM_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 180, 0);
const CRT_DARK_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 60, 0);
const CRT_PANEL_BG: egui::Color32 = egui::Color32::from_rgb(15, 15, 15);

// ── App ─────────────────────────────────────────────────────

struct VantomicApp {
    pomodoro: Pomodoro,
    notes: NotesData,
    note_to_delete: Option<usize>,
}

impl Default for VantomicApp {
    fn default() -> Self {
        Self {
            pomodoro: Pomodoro::default(),
            notes: load_notes(),
            note_to_delete: None,
        }
    }
}

impl VantomicApp {
    fn apply_crt_style(ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();

        style.override_text_style = Some(egui::TextStyle::Monospace);

        style.visuals.window_fill = CRT_PANEL_BG;
        style.visuals.panel_fill = CRT_BG;
        style.visuals.extreme_bg_color = CRT_BG;

        style.visuals.widgets.noninteractive.fg_stroke =
            egui::Stroke::new(1.0, CRT_GREEN);
        style.visuals.widgets.inactive.fg_stroke =
            egui::Stroke::new(1.0, CRT_DIM_GREEN);
        style.visuals.widgets.hovered.fg_stroke =
            egui::Stroke::new(1.5, CRT_GREEN);
        style.visuals.widgets.active.fg_stroke =
            egui::Stroke::new(2.0, CRT_GREEN);

        style.visuals.widgets.noninteractive.bg_fill = CRT_PANEL_BG;
        style.visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(20, 20, 20);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(0, 40, 0);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 60, 0);

        style.visuals.widgets.noninteractive.bg_stroke =
            egui::Stroke::new(1.0, CRT_DARK_GREEN);
        style.visuals.widgets.inactive.bg_stroke =
            egui::Stroke::new(1.0, CRT_DARK_GREEN);
        style.visuals.widgets.hovered.bg_stroke =
            egui::Stroke::new(1.0, CRT_DIM_GREEN);
        style.visuals.widgets.active.bg_stroke =
            egui::Stroke::new(1.5, CRT_GREEN);

        style.visuals.selection.bg_fill = egui::Color32::from_rgb(0, 80, 0);
        style.visuals.selection.stroke = egui::Stroke::new(1.0, CRT_GREEN);

        ctx.set_style(style);
    }

    fn draw_scanlines(painter: &egui::Painter, rect: egui::Rect) {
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

    fn render_pomodoro(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);

            ui.label(
                egui::RichText::new(self.pomodoro.phase_label())
                    .size(24.0)
                    .color(CRT_DIM_GREEN),
            );

            ui.add_space(10.0);

            ui.label(
                egui::RichText::new(self.pomodoro.formatted_time())
                    .size(72.0)
                    .color(CRT_GREEN),
            );

            ui.add_space(20.0);

            ui.horizontal(|ui| {
                ui.add_space(ui.available_width() / 2.0 - 100.0);

                let start_label = if self.pomodoro.running {
                    "[ PAUSE ]"
                } else {
                    "[ START ]"
                };
                if ui
                    .button(egui::RichText::new(start_label).size(18.0).color(CRT_GREEN))
                    .clicked()
                {
                    self.pomodoro.start_pause();
                }

                ui.add_space(10.0);

                if ui
                    .button(egui::RichText::new("[ RESET ]").size(18.0).color(CRT_DIM_GREEN))
                    .clicked()
                {
                    self.pomodoro.reset();
                }
            });

            ui.add_space(10.0);

            let total = match self.pomodoro.phase {
                PomodoroPhase::Work => WORK_SECS,
                PomodoroPhase::Break => BREAK_SECS,
            };
            let progress = 1.0 - (self.pomodoro.remaining_secs as f32 / total as f32);
            let bar_width = ui.available_width() * 0.8;
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(bar_width, 8.0),
                egui::Sense::hover(),
            );
            let painter = ui.painter();
            painter.rect_filled(rect, 2.0, CRT_DARK_GREEN);
            let mut filled = rect;
            filled.set_width(rect.width() * progress);
            painter.rect_filled(filled, 2.0, CRT_GREEN);
        });
    }

    fn render_notes(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("── STICKY NOTES ──")
                    .size(16.0)
                    .color(CRT_DIM_GREEN),
            );

            ui.add_space(8.0);

            if ui
                .button(egui::RichText::new("[ + NEW NOTE ]").color(CRT_GREEN))
                .clicked()
            {
                self.notes.notes.push(StickyNote {
                    text: String::new(),
                });
                save_notes(&self.notes);
            }

            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    let mut save_needed = false;

                    for (i, note) in self.notes.notes.iter_mut().enumerate() {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!("#{}", i + 1))
                                        .size(12.0)
                                        .color(CRT_DARK_GREEN),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .button(
                                                egui::RichText::new("[x]")
                                                    .size(12.0)
                                                    .color(egui::Color32::from_rgb(180, 0, 0)),
                                            )
                                            .clicked()
                                        {
                                            self.note_to_delete = Some(i);
                                        }
                                    },
                                );
                            });

                            let response = ui.add(
                                egui::TextEdit::multiline(&mut note.text)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(3)
                                    .text_color(CRT_GREEN),
                            );
                            if response.changed() {
                                save_needed = true;
                            }
                        });
                        ui.add_space(4.0);
                    }

                    if save_needed {
                        save_notes(&self.notes);
                    }
                });
        });
    }
}

impl eframe::App for VantomicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        Self::apply_crt_style(ctx);

        self.pomodoro.tick();

        if self.pomodoro.running {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let panel_rect = ui.max_rect();

            ui.columns(2, |columns| {
                columns[0].vertical(|ui| {
                    self.render_pomodoro(ui);
                });

                columns[1].vertical(|ui| {
                    self.render_notes(ui);
                });
            });

            let painter = ui.painter();
            Self::draw_scanlines(painter, panel_rect);
        });

        if let Some(idx) = self.note_to_delete.take() {
            if idx < self.notes.notes.len() {
                self.notes.notes.remove(idx);
                save_notes(&self.notes);
            }
        }
    }
}

// ── Main ────────────────────────────────────────────────────

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 500.0])
            .with_min_inner_size([600.0, 400.0])
            .with_title("vantomic"),
        ..Default::default()
    };

    eframe::run_native(
        "vantomic",
        options,
        Box::new(|_cc| Ok(Box::new(VantomicApp::default()))),
    )
}

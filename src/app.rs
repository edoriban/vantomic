use eframe::egui;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::models::note::NotesData;
use crate::models::pomodoro::{Pomodoro, TickResult};
use crate::notifications;
use crate::persistence::notes::save_notes;
use crate::persistence::stats::{self, DailyStats};
use crate::theme;
use crate::ui;

const POSITION_DEBOUNCE: Duration = Duration::from_millis(500);

/// Pure debounce state machine for position persistence (design Decision 8):
/// arms only on actual geometry change, flushes on pointer release OR after a
/// 500ms cap. Injected timestamps keep it unit-testable.
pub(crate) struct DebounceState {
    pub(crate) armed_at: Option<Instant>,
}

impl DebounceState {
    pub(crate) fn new() -> Self {
        Self { armed_at: None }
    }

    /// Arms the debounce timer once when geometry actually changed.
    /// Identical rects never touch the timestamp, so idleness cannot
    /// perpetually re-arm it.
    pub(crate) fn arm_if_changed(&mut self, changed: bool, now: Instant) {
        if changed && self.armed_at.is_none() {
            self.armed_at = Some(now);
        }
    }

    pub(crate) fn should_flush(&self, released: bool, now: Instant) -> bool {
        match self.armed_at {
            Some(armed_at) => released || now.duration_since(armed_at) >= POSITION_DEBOUNCE,
            None => false,
        }
    }

    pub(crate) fn is_dirty(&self) -> bool {
        self.armed_at.is_some()
    }

    pub(crate) fn clear(&mut self) {
        self.armed_at = None;
    }
}

/// Change gate: true when the live window rect differs from the held pos/size.
pub(crate) fn geometry_differs(
    pos: Option<[f32; 2]>,
    size: Option<[f32; 2]>,
    r: egui::Rect,
) -> bool {
    Some([r.left(), r.top()]) != pos || Some([r.width(), r.height()]) != size
}

/// Everything notes-related that deferred viewport closures must reach.
///
/// Lock discipline: guards are held only for one UI block; never nested; no IO
/// under the lock (the root flush path clones data out and saves AFTER dropping
/// the guard). Execution stays single-threaded — deferred closures run on the
/// main event loop — so `.unwrap()` on `lock()` cannot contend in practice.
pub struct NotesShared {
    pub data: NotesData,
    pub debounce: DebounceState,
    /// Any body edit (text/checklist/bullets/title); flushed by the root next frame.
    pub content_dirty: bool,
    /// Note-side [X] buttons; consumed (and cleared) only by the root.
    pub close_requests: Vec<u64>,
    /// Set when a note header drag ends; consumed by the root's debounce check.
    pub drag_stopped_seen: bool,
    /// Drag-start window-position anchor per note (anchored drag math).
    pub drag_origins: BTreeMap<u64, [f32; 2]>,
}

impl NotesShared {
    pub(crate) fn new(data: NotesData) -> Self {
        Self {
            data,
            debounce: DebounceState::new(),
            content_dirty: false,
            close_requests: Vec::new(),
            drag_stopped_seen: false,
            drag_origins: BTreeMap::new(),
        }
    }
}

pub type SharedNotes = Arc<Mutex<NotesShared>>;

/// Everything the pomodoro widget's deferred viewport closure must reach.
/// Same lock discipline as NotesShared: one short guard per UI block, no IO
/// under the lock. The timer itself is ticked by the ROOT unconditionally —
/// the widget only reads/mutates through this shared handle.
#[derive(Default)]
pub struct PomodoroShared {
    pub pomo: Pomodoro,
    /// Today's completed count, mirrored from the root each frame so the
    /// widget can show it without touching stats persistence.
    pub completed_today: u32,
    /// Drag-start window-position anchor (anchored drag math).
    pub drag_origin: Option<[f32; 2]>,
    /// Widget-side [x] button; consumed (and cleared) only by the root.
    pub close_requested: bool,
}

pub type SharedPomodoro = Arc<Mutex<PomodoroShared>>;

/// Removes every existing id in `ids` from shared data; returns the ids
/// actually removed (unknown ids are ignored). Pure helper so the drain path
/// is unit-testable without a running UI.
pub(crate) fn remove_notes_by_ids(sh: &mut NotesShared, ids: &[u64]) -> Vec<u64> {
    let mut removed = Vec::new();
    for &id in ids {
        let before = sh.data.notes.len();
        sh.data.notes.retain(|n| n.id != id);
        if sh.data.notes.len() < before {
            removed.push(id);
        }
    }
    removed
}

/// Per-frame registration snapshot for one note (taken under one short lock).
struct NoteSnapshot {
    id: u64,
    pos: Option<[f32; 2]>,
    size: Option<[f32; 2]>,
    title: Option<String>,
    visible: bool,
}

pub struct VantomicApp {
    stats: DailyStats,
    shared: SharedNotes,
    shared_pomo: SharedPomodoro,
    /// On-demand visibility of the pomodoro widget (default: hidden).
    pomo_visible: bool,
    /// Root-only edge-trigger cache for the pomodoro `Visible` command.
    pomo_synced_visible: Option<bool>,
    /// Root-only edge-trigger cache for `Visible` commands (Decision 3):
    /// a command is sent only when a note's `visible` differs from this cache.
    synced_visibility: BTreeMap<u64, bool>,
}

/// Deterministic viewport identity for a note (registration + cmd targeting).
fn note_viewport_id(id: u64) -> egui::ViewportId {
    egui::ViewportId(egui::Id::new(("vantomic_note", id)))
}

/// Fixed viewport identity for the pomodoro timer widget.
pub(crate) fn pomodoro_viewport_id() -> egui::ViewportId {
    egui::ViewportId(egui::Id::new("vantomic_pomodoro"))
}

/// Cascade spawn slot for pos-less notes (same grid as before).
fn cascade_pos(id: u64) -> egui::Pos2 {
    let [x, y] =
        crate::models::note::cascade_grid_pos((id % 4) as usize, (id / 4 % 6) as usize);
    egui::pos2(x, y)
}

impl Default for VantomicApp {
    fn default() -> Self {
        let stats = stats::load_stats();
        Self {
            shared_pomo: Arc::new(Mutex::new(PomodoroShared {
                completed_today: stats.completed,
                ..PomodoroShared::default()
            })),
            stats,
            shared: Arc::new(Mutex::new(NotesShared::new(
                crate::persistence::notes::load_notes(),
            ))),
            pomo_visible: false,
            pomo_synced_visible: None,
            synced_visibility: BTreeMap::new(),
        }
    }
}

impl VantomicApp {
    /// Registers every note as an OS-level deferred viewport (EVERY frame,
    /// including hidden ones — non-registration destroys the OS window),
    /// then edge-trigger-syncs `Visible` commands against the cache.
    fn register_note_viewports(&mut self, ctx: &egui::Context) {
        // One short lock: snapshot everything the builders need.
        let snapshot: Vec<NoteSnapshot> = {
            let sh = self.shared.lock().unwrap();
            sh.data
                .notes
                .iter()
                .map(|n| NoteSnapshot {
                    id: n.id,
                    pos: n.pos,
                    size: n.size,
                    title: n.title.clone(),
                    visible: n.visible,
                })
                .collect()
        };

        for note in &snapshot {
            let builder = egui::ViewportBuilder::default()
                .with_title(
                    note.title
                        .clone()
                        .unwrap_or_else(|| format!("note {}", note.id)),
                )
                .with_decorations(false)
                .with_always_on_top()
                .with_active(false)
                .with_inner_size(note.size.unwrap_or([240.0, 150.0]))
                .with_position(
                    note.pos
                        .map(|p| egui::pos2(p[0], p[1]))
                        .unwrap_or_else(|| cascade_pos(note.id)),
                )
                .with_min_inner_size([180.0, 120.0]);
            let shared_handle = Arc::clone(&self.shared);
            let id = note.id;
            ctx.show_viewport_deferred(
                note_viewport_id(id),
                builder,
                move |ctx, class| {
                    crate::ui::notes::render_note_viewport(ctx, class, &shared_handle, id);
                },
            );
        }

        // Edge-triggered visibility sync (root-only): send Visible exactly when
        // the cached value differs or no entry exists yet.
        for note in &snapshot {
            if self.synced_visibility.get(&note.id) != Some(&note.visible) {
                ctx.send_viewport_cmd_to(
                    note_viewport_id(note.id),
                    egui::ViewportCommand::Visible(note.visible),
                );
                self.synced_visibility.insert(note.id, note.visible);
            }
        }
        self.synced_visibility
            .retain(|id, _| snapshot.iter().any(|n| &n.id == id));
    }

    /// Registers the pomodoro timer as a fixed deferred OS viewport (EVERY
    /// frame — same rule as notes), then edge-trigger-syncs its `Visible`
    /// command against the cache. Default state is hidden on launch.
    fn register_pomodoro_viewport(&mut self, ctx: &egui::Context) {
        let builder = egui::ViewportBuilder::default()
            .with_title("pomodoro")
            .with_decorations(false)
            .with_always_on_top()
            .with_active(false)
            .with_inner_size([240.0, 330.0])
            .with_min_inner_size([230.0, 310.0])
            .with_position(egui::pos2(480.0, 80.0));
        let shared_handle = Arc::clone(&self.shared_pomo);
        ctx.show_viewport_deferred(
            pomodoro_viewport_id(),
            builder,
            move |ctx, class| {
                crate::ui::pomodoro::render_pomodoro_viewport(ctx, class, &shared_handle);
            },
        );

        if self.pomo_synced_visible != Some(self.pomo_visible) {
            ctx.send_viewport_cmd_to(
                pomodoro_viewport_id(),
                egui::ViewportCommand::Visible(self.pomo_visible),
            );
            self.pomo_synced_visible = Some(self.pomo_visible);
        }
    }

    /// Consumes the widget-side [x] close request (root is the only writer of
    /// `pomo_visible`); the visibility sync hides the OS window next frame.
    fn flush_pomodoro(&mut self) {
        let mut ps = self.shared_pomo.lock().unwrap();
        if ps.close_requested {
            ps.close_requested = false;
            self.pomo_visible = false;
        }
    }

    /// Single-writer flush: content-dirty immediate save, debounced geometry
    /// flush, close-request teardown. Saves happen OUTSIDE the lock.
    fn flush_shared(&mut self, ctx: &egui::Context) {
        let mut pending_save: Option<NotesData> = None;
        let mut closed_ids: Vec<u64> = Vec::new();
        {
            let mut sh = self.shared.lock().unwrap();

            if sh.content_dirty {
                sh.content_dirty = false;
                pending_save = Some(sh.data.clone());
            }

            if sh.debounce.should_flush(sh.drag_stopped_seen, Instant::now()) {
                sh.debounce.clear();
                sh.drag_stopped_seen = false;
                pending_save = Some(sh.data.clone());
            }

            if !sh.close_requests.is_empty() {
                let requests = std::mem::take(&mut sh.close_requests);
                let removed = remove_notes_by_ids(&mut sh, &requests);
                for id in &removed {
                    self.synced_visibility.remove(id);
                    ctx.send_viewport_cmd_to(note_viewport_id(*id), egui::ViewportCommand::Close);
                }
                closed_ids = removed;
                pending_save = Some(sh.data.clone());
            }
        }

        if !closed_ids.is_empty() || pending_save.is_some() {
            if let Some(data) = pending_save {
                save_notes(&data);
            }
        }
    }
}

impl eframe::App for VantomicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        theme::apply_crt_style(ctx);

        // Unconditional tick — runs BEFORE any rendering so the timer keeps
        // ticking and transitions fire even while the pomodoro viewport is
        // hidden or closed. Tiny lock: only the tick itself.
        let tick_result = self.shared_pomo.lock().unwrap().pomo.tick();
        match tick_result {
            TickResult::WorkCompleted => {
                let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                if self.stats.date != today {
                    self.stats.date = today;
                    self.stats.completed = 0;
                }
                self.stats.completed += 1;
                stats::save_stats(&self.stats);
                notifications::notify_work_complete();
            }
            TickResult::BreakCompleted => {
                notifications::notify_break_complete();
            }
            _ => {}
        }

        // Mirror today's count for the widget readout (one short lock).
        self.shared_pomo.lock().unwrap().completed_today = self.stats.completed;

        let running = self.shared_pomo.lock().unwrap().pomo.running;
        if running {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

        // Update window title with timer (works regardless of widget visibility)
        let title = if running {
            let formatted = self.shared_pomo.lock().unwrap().pomo.formatted_time();
            format!("{formatted} — vantomic")
        } else {
            "vantomic".to_string()
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        // Space to start/pause — only when no text widget has focus anywhere
        // (focused-widget memory spans viewports on the shared Context)
        let nothing_focused = ctx.memory(|mem| mem.focused()).is_none();
        if nothing_focused && ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.shared_pomo.lock().unwrap().pomo.start_pause();
        }

        // Toolbar: on-demand pomodoro widget toggle + relocated add-note toolbar
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.pomo_visible, "[ POMODORO ]").clicked() {
                    self.pomo_visible = !self.pomo_visible;
                }

                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui::notes::render_note_toolbar(&self.shared, ui);
                    },
                );
            });
        });

        // Notes management bar: bulk show/hide + one row-button per note
        let shared_handle = Arc::clone(&self.shared);
        egui::TopBottomPanel::top("notes_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui::atoms::crt_button(ui, "[SHOW ALL]", 12.0).clicked() {
                    shared_handle
                        .lock()
                        .unwrap()
                        .data
                        .notes
                        .iter_mut()
                        .for_each(|n| n.visible = true);
                }
                if ui::atoms::crt_button(ui, "[HIDE ALL]", 12.0).clicked() {
                    shared_handle
                        .lock()
                        .unwrap()
                        .data
                        .notes
                        .iter_mut()
                        .for_each(|n| n.visible = false);
                }

                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let rows: Vec<(u64, String, bool)> = {
                            let sh = shared_handle.lock().unwrap();
                            sh.data
                                .notes
                                .iter()
                                .map(|n| {
                                    (
                                        n.id,
                                        n.title
                                            .clone()
                                            .unwrap_or_else(|| format!("note {}", n.id)),
                                        n.visible,
                                    )
                                })
                                .collect()
                        };
                        let mut toggle_id: Option<u64> = None;
                        let mut delete_id: Option<u64> = None;
                        for (id, label, visible) in rows {
                            let mark = if visible { "▣" } else { "◻" };
                            if ui
                                ::atoms::crt_button_dim(ui, &format!("[{label} {mark}]"), 11.0)
                                .clicked()
                            {
                                toggle_id = Some(id);
                            }
                            if ui::atoms::crt_delete_button(ui, 10.0).clicked() {
                                delete_id = Some(id);
                            }
                        }
                        let mut sh = shared_handle.lock().unwrap();
                        if let Some(id) = toggle_id {
                            if let Some(note) = sh.data.notes.iter_mut().find(|n| n.id == id) {
                                note.visible = !note.visible;
                            }
                        }
                        if let Some(id) = delete_id {
                            sh.close_requests.push(id);
                        }
                    });
                });
            });
        });

        // Central content: stats readout with compact timer transport (the
        // full ring + controls live in the pomodoro widget viewport)
        egui::CentralPanel::default().show(ctx, |ui| {
            ui::stats::render_stats(self.stats.completed, ui);
            ui.add_space(16.0);
            ui::stats::render_transport(&self.shared_pomo, ui);
        });

        // Per-note OS windows: register + visibility sync
        self.register_note_viewports(ctx);

        // Pomodoro widget OS window: register + visibility sync
        self.register_pomodoro_viewport(ctx);

        // Widget-side [x] toggles pomo_visible off; sync sends Visible(false)
        self.flush_pomodoro();

        // Root is the single persistence writer
        self.flush_shared(ctx);

        // CRT overlay on a Foreground painter layer over THIS surface only;
        // each note viewport paints its own via theme::paint_crt_overlay.
        theme::paint_crt_overlay(ctx);
    }

    // eframe calls App::on_exit during clean teardown (after the final frame),
    // so pending drag geometry gets persisted here. Deferred closures cannot
    // run afterwards (event loop is over), so locking here is safe.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let sh = self.shared.lock().unwrap();
        if sh.debounce.is_dirty() || sh.content_dirty || !sh.close_requests.is_empty() {
            save_notes(&sh.data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::note::{NoteKind, StickyNote};

    #[test]
    fn identical_rect_never_arms_debounce() {
        let mut d = DebounceState::new();
        d.arm_if_changed(false, Instant::now());
        assert!(!d.should_flush(true, Instant::now()));
        assert!(!d.is_dirty());
    }

    #[test]
    fn differing_rect_arms_once_and_release_triggers_flush() {
        let mut d = DebounceState::new();
        let t0 = Instant::now();
        d.arm_if_changed(true, t0);
        assert!(d.is_dirty());

        // Still armed but no release yet and under the cap -> no flush
        assert!(!d.should_flush(false, t0 + Duration::from_millis(100)));

        // Release triggers immediate flush
        assert!(d.should_flush(true, t0 + Duration::from_millis(100)));
        d.clear();
        assert!(!d.is_dirty());
    }

    #[test]
    fn five_hundred_ms_cap_triggers_flush_without_release() {
        let mut d = DebounceState::new();
        let t0 = Instant::now();
        d.arm_if_changed(true, t0);
        assert!(!d.should_flush(false, t0 + Duration::from_millis(499)));
        assert!(d.should_flush(false, t0 + Duration::from_millis(500)));
    }

    #[test]
    fn arming_twice_keeps_original_timestamp() {
        let mut d = DebounceState::new();
        let t0 = Instant::now();
        d.arm_if_changed(true, t0);
        d.arm_if_changed(true, t0 + Duration::from_millis(400));
        // Flush must be based on first arm time, not the later re-arm
        assert!(d.should_flush(false, t0 + Duration::from_millis(500)));
    }

    #[test]
    fn clear_resets_state() {
        let mut d = DebounceState::new();
        d.arm_if_changed(true, Instant::now());
        d.clear();
        assert!(!d.should_flush(true, Instant::now()));
        assert!(!d.is_dirty());
    }

    #[test]
    fn geometry_differs_detects_position_and_size_changes_only() {
        use egui::{pos2, vec2};
        let r = egui::Rect::from_min_size(pos2(10.0, 20.0), vec2(240.0, 150.0));
        assert!(!geometry_differs(Some([10.0, 20.0]), Some([240.0, 150.0]), r));
        assert!(geometry_differs(None, None, r));
        assert!(geometry_differs(Some([11.0, 20.0]), Some([240.0, 150.0]), r));
        assert!(geometry_differs(Some([10.0, 20.0]), Some([241.0, 150.0]), r));
    }

    fn plain_note(id: u64) -> StickyNote {
        StickyNote {
            kind: NoteKind::Text {
                content: String::new(),
            },
            title: None,
            id,
            pos: None,
            size: None,
            visible: true,
        }
    }

    #[test]
    fn close_request_drain_removes_exactly_requested_ids() {
        let mut sh = NotesShared::new(NotesData {
            notes: vec![plain_note(1), plain_note(2), plain_note(3)],
            next_id: 4,
        });
        sh.close_requests = vec![1, 3];

        let drained = std::mem::take(&mut sh.close_requests);
        let removed = remove_notes_by_ids(&mut sh, &drained);

        assert_eq!(removed, vec![1, 3]);
        assert_eq!(sh.data.notes.iter().map(|n| n.id).collect::<Vec<_>>(), vec![2]);
        assert!(sh.close_requests.is_empty(), "drain must empty the queue");
    }

    #[test]
    fn close_request_drain_tolerates_unknown_ids() {
        let mut sh = NotesShared::new(NotesData {
            notes: vec![plain_note(5)],
            next_id: 6,
        });

        let removed = remove_notes_by_ids(&mut sh, &[99]);

        assert!(removed.is_empty());
        assert_eq!(sh.data.notes.len(), 1);
    }
}

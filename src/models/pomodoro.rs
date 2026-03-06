use std::time::Instant;

pub const WORK_SECS: u32 = 25 * 60;
pub const BREAK_SECS: u32 = 5 * 60;
pub const LONG_BREAK_SECS: u32 = 15 * 60;
pub const SESSIONS_PER_CYCLE: u32 = 4;

#[derive(PartialEq, Clone, Copy)]
pub enum PomodoroPhase {
    Work,
    Break,
    LongBreak,
}

#[derive(PartialEq, Clone, Copy)]
pub enum TickResult {
    Running,
    WorkCompleted,
    BreakCompleted,
    Idle,
}

pub struct Pomodoro {
    pub remaining_secs: u32,
    pub phase: PomodoroPhase,
    pub running: bool,
    pub session_in_cycle: u32,
    last_tick: Option<Instant>,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            remaining_secs: WORK_SECS,
            phase: PomodoroPhase::Work,
            running: false,
            session_in_cycle: 0,
            last_tick: None,
        }
    }
}

impl Pomodoro {
    pub fn tick(&mut self) -> TickResult {
        if !self.running {
            return TickResult::Idle;
        }
        let now = Instant::now();
        if let Some(last) = self.last_tick {
            let elapsed = now.duration_since(last).as_secs() as u32;
            if elapsed >= 1 {
                self.remaining_secs = self.remaining_secs.saturating_sub(elapsed);
                self.last_tick = Some(now);
                if self.remaining_secs == 0 {
                    let result = match self.phase {
                        PomodoroPhase::Work => TickResult::WorkCompleted,
                        PomodoroPhase::Break | PomodoroPhase::LongBreak => {
                            TickResult::BreakCompleted
                        }
                    };
                    self.toggle_phase();
                    return result;
                }
            }
        } else {
            self.last_tick = Some(now);
        }
        TickResult::Running
    }

    fn toggle_phase(&mut self) {
        match self.phase {
            PomodoroPhase::Work => {
                self.session_in_cycle += 1;
                if self.session_in_cycle >= SESSIONS_PER_CYCLE {
                    self.phase = PomodoroPhase::LongBreak;
                    self.remaining_secs = LONG_BREAK_SECS;
                    self.session_in_cycle = 0;
                } else {
                    self.phase = PomodoroPhase::Break;
                    self.remaining_secs = BREAK_SECS;
                }
            }
            PomodoroPhase::Break | PomodoroPhase::LongBreak => {
                self.phase = PomodoroPhase::Work;
                self.remaining_secs = WORK_SECS;
            }
        }
        self.running = false;
        self.last_tick = None;
    }

    pub fn start_pause(&mut self) {
        self.running = !self.running;
        if !self.running {
            self.last_tick = None;
        }
    }

    pub fn reset(&mut self) {
        self.remaining_secs = self.total_secs();
        self.running = false;
        self.last_tick = None;
    }

    pub fn formatted_time(&self) -> String {
        let m = self.remaining_secs / 60;
        let s = self.remaining_secs % 60;
        format!("{m:02}:{s:02}")
    }

    pub fn phase_label(&self) -> &str {
        match self.phase {
            PomodoroPhase::Work => "WORK",
            PomodoroPhase::Break => "BREAK",
            PomodoroPhase::LongBreak => "LONG BREAK",
        }
    }

    pub fn total_secs(&self) -> u32 {
        match self.phase {
            PomodoroPhase::Work => WORK_SECS,
            PomodoroPhase::Break => BREAK_SECS,
            PomodoroPhase::LongBreak => LONG_BREAK_SECS,
        }
    }

    pub fn progress(&self) -> f32 {
        1.0 - (self.remaining_secs as f32 / self.total_secs() as f32)
    }
}

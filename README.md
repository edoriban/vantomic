# vantomic

Pomodoro timer & sticky notes with a CRT/retro phosphor green aesthetic. Built in Rust with [egui](https://github.com/emilk/egui).

![vantomic screenshot](https://raw.githubusercontent.com/edoriban/vantomic/master/assets/screenshot.png)

## Features

- **Pomodoro Timer** with circular progress ring and phosphor glow effect
- **Long Break** every 4 sessions (25 min work / 5 min break / 15 min long break)
- **Session Tracking** with visual cycle dots and daily completed counter
- **OS Notifications** when work or break phases complete
- **Sticky Notes** — text, checklist, and bullet list types
- **Checklist UX** — strikethrough on completed items, auto-sort pending first, Enter to add new items
- **Editable Titles** — double-click any note header to rename it
- **Persistence** — notes and daily stats saved to JSON automatically
- **CRT Aesthetic** — scanlines, vignette, sharp corners, monochrome green palette
- **Window Title Timer** — remaining time shown in the taskbar while running

## Keybindings

| Key | Action |
|-----|--------|
| `Space` | Start / Pause timer |
| `Enter` | Add new item (in checklist or bullets) |
| `Double-click` | Edit note title |

## Build from source

Requires [Rust](https://rustup.rs/) 1.75+.

```bash
git clone https://github.com/edoriban/vantomic.git
cd vantomic
cargo run --release
```

## Download

Pre-built Windows binary available on the [Releases](https://github.com/edoriban/vantomic/releases) page.

## License

[PolyForm Noncommercial 1.0](LICENSE) — free to use, view, and modify. Commercial redistribution by third parties is not permitted.

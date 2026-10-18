> Obsidian reading copy; the `.txt` file remains the source of truth. [Open `way.txt`](way.txt).

# Wayland Clipboard Daemon — Learning Path

## 1. Understand the Protocol Model (1–2 days)

- **The Wayland Book** (Drew DeVault) — https://wayland-book.com/
  - Read chapters 1–3: registry, binding, object model, events.
- **Gaultier — Learn Wayland by writing a GUI from scratch**
  - https://gaultier.github.io/blog/wayland_from_scratch.html
  - Shows the raw wire format (socket, TLV encoding, object IDs).
- **The Hello Wayland Tutorial**
  - https://hdante.wordpress.com/2014/07/08/the-hello-wayland-tutorial/
  - Walks through IPC → protocol → compositor. Older but conceptually clear.

## 2. Read the Protocol Spec (1 hour)

- **ext-data-control-v1.xml** (the IDL, ~200 lines — treat as API doc)
  - https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-data-control/ext-data-control-v1.xml
- **Core protocol (rendered)**
  - https://wayland.app/protocols/wayland

## 3. Read a Working Implementation (1–2 days)

| Repo | Language | Focus |
|------|----------|-------|
| [wl-clip-persist](https://github.com/Linus789/wl-clip-persist) | Rust | **Start here.** One-slot clipboard via data-control. Read `src/data_control/` top to bottom. |
| [wl-clipboard](https://gitlab.freedesktop.org/wlclipboard/wl-clipboard) | C | Reference C. `src/wl-paste.c` = watch loop. `src/wl-copy.c` = write-back. |
| [swayclip](https://github.com/64-bitman/swayclip) | C | Full history manager. Multiple entries + `send` callback handling. |

**Reading order for wl-clip-persist:**
`main.rs` → `data_control/mod.rs` → `data_control/offer.rs` → `data_control/source.rs`

## 4. Video

- **Wayland tutorial for beginners in pure C** (YouTube, ~30 min)
  - https://www.youtube.com/watch?v=9OfcqNACohw

## 5. Reference / Lookup (keep open while coding)

- **Awesome Wayland** — https://github.com/natpen/awesome-wayland
- **`WAYLAND_DEBUG=1 ./your_app`** — prints every protocol message. Your primary debugger.
- **`wayland-info`** (from wl-clipboard) — lists available globals; confirms `ext_data_control_manager_v1` is exposed.

## Data Structures You'll Use

1. **Ring buffer** — `char slots[N][MAX_LEN]`, `int head`, `int count`
2. **Small array of MIME type strings** — per offer, rarely > 3–4 entries
3. **POSIX pipe fd** — one-shot byte transfer from compositor to you

## Suggested 5-Day Plan

| Day | Task |
|-----|------|
| 1 | Wayland Book ch.1–3 + Gaultier's post |
| 2 | Read ext-data-control-v1.xml + wl-clip-persist source |
| 3 | Fork wl-clip-persist, add a second slot, run it |
| 4 | Add keybinding to cycle slots, handle dedup |
| 5 | Polish, add image/png support |

## Scope Reminder

For a clipboard daemon you only need: **registry → bind → listen for events → pipe fd I/O**.
That's ~15% of the Wayland surface area. No rendering, no surfaces, no xdg-shell.  




## Shared (both languages)

| Resource | URL |
|----------|-----|
| ext-data-control-v1.xml (the spec, ~200 lines) | https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-data-control/ext-data-control-v1.xml |
| Core protocol reference | https://wayland.app/protocols/wayland |
| WAYLAND_DEBUG=1 (your debugger) | Just set the env var before running |
| Awesome Wayland | https://github.com/natpen/awesome-wayland |
| Video: Wayland tutorial in C (~30 min) | https://www.youtube.com/watch?v=9OfcqNACohw |

> Obsidian reading copy; the `.txt` file remains the source of truth. [Open `wayc.txt`](wayc.txt).

# Wayland Clipboard Daemon — Language-Specific Learning Paths

---

## C Path

### 1. Learn the C client model (2–3 days)

| Resource | URL | What you get |
|----------|-----|--------------|
| **Writing Wayland Clients** (Bugaev, free book) | https://bugaevc.gitbooks.io/writing-wayland-clients/ | The definitive C tutorial. Covers `wl_display_connect`, registry, listeners, event loop, `wayland-scanner` codegen. Read chapters "The Wayland Client Library" and "The Black Square" (full example). |
| **The Wayland Book** (ch. 1–4) | https://wayland-book.com/ | C examples throughout. Focus on "Creating a display", "The registry", "xdg-shell basics" (skip the rendering parts). |
| **FOSDEM 2018 — Wayland Client Basics** (Philipp Kerling, slides) | https://archive.fosdem.org/2018/schedule/event/wayland_client/attachments/slides/2061/export/events/attachments/wayland_client/slides/2061/wayland_client_basics_fosdem2018.pdf | 30-min slide deck. Good overview of `libwayland-client` + `wayland-scanner` workflow. |
| **Gaultier — Wayland from scratch** | https://gaultier.github.io/blog/wayland_from_scratch.html | Raw wire format (socket, TLV). Makes the C API make sense instead of feeling magical. |

### 2. Build system & codegen (1 hour)

```bash
# Install deps (Debian/Ubuntu)
sudo apt install libwayland-dev wayland-protocols

# Generate C code for ext-data-control-v1
wayland-scanner private-code ext-data-control-v1.xml > ext-data-control-protocol.c
wayland-scanner client-header ext-data-control-v1.xml > ext-data-control-client-protocol.h

# Compile
gcc main.c ext-data-control-protocol.c -o clipd -lwayland-client  
```

### 3. Read C reference implementations (2 days)

| Repo | What to read | Why |
|------|--------------|-----|
| wl-clipboard | src/wl-paste.c (watch loop) + src/wl-copy.c (write-back) | The canonical C pattern: bind → listen → receive() → pipe fd → set_selection(). |
| swayclip | src/clipboard.c + src/history.c | Full multi-entry history in C. Shows how to store N entries and service send callbacks. |
| wl-clip-persist (C version doesn't exist — it's Rust, but the logic maps 1:1) | — | Skip for C path. |

### 4. C-specific gotchas to watch for

- Listener structs must be static or long-lived. The void *data pointer is stored and called later.
- wl_display_roundtrip() is your only blocking primitive. Use it once at startup to flush registry events.
- Pipe fd is transient. The compositor closes its end after writing. You must read before the next event or you lose data.
- No free() on protocol strings. const char * from events is owned by the library.
- Link order matters: gcc main.c -lwayland-client (source before libs).

### 5. C 5-day plan

| Day | Task |
|-----|------|
| 1 | Read "Writing Wayland Clients" ch. 1–3. Compile the "Black Square" example. |
| 2 | Read wl-paste.c line by line. Run WAYLAND_DEBUG=1 wl-paste --watch and trace the messages. |
| 3 | Write your own main.c: connect, bind registry, bind ext_data_control_manager_v1, print on selection event. |
| 4 | Add receive("text/plain", fd) + store in a 2-slot ring buffer. |
| 5 | Add write-back: ext_data_control_source_v1 + set_selection. Test with a keybinding. |

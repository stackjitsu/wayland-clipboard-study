# Wayland Clipboard Study Guide — Agent Notes

Pre-code study-notes repo (C + Rust). No build, test, lint, CI, or git yet.
Source of truth = 4 `.txt` files; there is no executable code to trust over prose.

## Layout

- `way.txt` — shared path, spec links, data structures, 5-day plan
- `wayc.txt` — C track (`libwayland-client` + `wayland-scanner`)
- `wayrs.txt` — Rust track (`wayrs-client` + `tokio`, mirrors `wl-clip-persist`)
- `wayland.txt` — one-paragraph summary + Wayland Book chapter list
- `metrics/` — study metrics: `schema.json` (canonical tasks), `c.json`/`rust.json` (source of truth), `c.md`/`rust.md` (human view)

Scope: `registry → bind → listen → pipe fd I/O` only (~15% of Wayland).
No surfaces, rendering, or `xdg-shell`.

## Key references (don't re-derive)

- Spec is the API doc: `ext-data-control-v1.xml` (~200 lines) + https://wayland.app/protocols/wayland
- Primary impls: `wl-clip-persist` (`main.rs → data_control/{mod,offer,source}.rs`), `wl-clipboard` (`wl-paste.c` watch / `wl-copy.c` write-back), `swayclip` (C history)
- Debug: `WAYLAND_DEBUG=1 ./app`, `wayland-info` (confirm `ext_data_control_manager_v1`), Rust: `RUST_LOG=debug`

## C track (from `wayc.txt`, unverified — verify before running)

- Deps: `libwayland-dev wayland-protocols`
- Codegen: `wayland-scanner private-code ext-data-control-v1.xml > ext-data-control-protocol.c` and `wayland-scanner client-header ext-data-control-v1.xml > ext-data-control-client-protocol.h`
- Build: `gcc main.c ext-data-control-protocol.c -o clipd -lwayland-client` (source before libs)
- Gotchas: listeners must be `static`/long-lived; one `wl_display_roundtrip()` at startup; pipe fd is transient — read promptly; never `free()` protocol strings.

## Rust track (from `wayrs.txt`, unverified)

- Stack: `wayrs-client 1.3 [tokio]` + `wayrs-protocols 0.14 [ext-data-control-v1, wlr-data-control-unstable-v1]` + `tokio[rt-multi-thread,macros,io-util,signal]`; MSRV 1.85+
- Gotchas: `register_event` (wayrs) vs `Dispatch` (smithay) — don't mix; `#[tokio::main]` required for event loop; pipe fd → `AsyncFd`; `zeroize` on eviction.

## Metrics

- Per task: `done/date/minutes/runs/debug_sessions/confidence(1-5)`; plus per-concept confidence for `registry, bind, listen-events, pipe-fd, roundtrip-loop, mime, writeback`.
- JSON is truth, MD is view — update JSON first, then sync MD totals.
- Tracks are separate: C (`c1..c5`) and Rust (`r1..r5`) from `schema.json`.

## Conventions

- Keep both language tracks side-by-side; don't collapse to one.
- Preserve existing `.txt` notes; don't rewrite or reformat them unasked.
- Data model when code starts: ring `slots[N]` + `head/count`, per-offer MIME array (≤3–4), one-shot pipe fd, dedup, `text/plain` first then `image/png`.
- Don't invent build/test commands: if no manifest exists, stop and ask instead of guessing.

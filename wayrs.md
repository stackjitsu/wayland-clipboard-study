> Obsidian reading copy; the `.txt` file remains the source of truth. [Open `wayrs.txt`](wayrs.txt).

# Rust Path

### 1. Learn the Rust client model (1–2 days)

| Resource | URL | What you get |
|----------|-----|--------------|
| wayland-client crate docs — Getting Started example | https://yalter.github.io/wl-clipboard-rs/wayland_client/ | Shows Connection::connect_to_env(), Dispatch trait, event queue, roundtrip.  This is the "hello world" for the smithay stack. |
| wayrs-client docs (used by wl-clip-persist) | https://docs.rs/wayrs-client | Newer, simpler API. No event queues — just Connection::connect() + register_event. |
| The Wayland Book (ch. 1–2) | https://wayland-book.com/ | Read for conceptual understanding. The C examples translate 1:1 to Rust trait impls. |

### 2. Pick your crate (15 min)

| Crate | API style | Best for |
|-------|-----------|----------|
| wayrs-client + wayrs-protocols | Async (tokio), simple callbacks | Recommended. What wl-clip-persist uses. Feature flags: ext-data-control-v1.  |
| wl-clipboard-rs | Sync, high-level (get_contents(), copy()) | Fastest to prototype. Less control over the event loop. |
| lamco-data-control | Sync, minimal, no deps | Smallest API surface. DataControl::connect() → read() / set_selection(). |
| wayland-client (smithay) | Dispatch trait, event queues | Most "idiomatic Rust Wayland" but most boilerplate.  |

For a double-buffer daemon, use wayrs-client + wayrs-protocols. It matches wl-clip-persist exactly, so you can crib directly.

### 3. Read Rust reference implementations (1–2 days)

| Repo | What to read | Why |
|------|--------------|-----|
| wl-clip-persist | src/main.rs → src/data_control/mod.rs → src/data_control/offer.rs → src/data_control/source.rs | Your primary reference. One-slot persist. Uses wayrs-client + tokio.  ~500 lines total. |
| wl-clipboard-rs | src/paste.rs (watch) + src/copy.rs (write-back) | High-level API. Good for understanding the "what" before the "how". |
| lamco-data-control | Entire src/ (~200 lines) | Minimal. Shows the absolute minimum: connect → read → set. |

### 4. Cargo.toml for your project

```toml
[dependencies]
tokio = { version = "1", features = ["rt-multi-thread", "macros", "io-util", "signal"] }
wayrs-client = { version = "1.3", features = ["tokio"] }
wayrs-protocols = { version = "0.14", features = ["ext-data-control-v1", "wlr-data-control-unstable-v1"] }
futures-util = { version = "0.3", default-features = false, features = ["alloc"] }
log = "0.4"
env_logger = "0.11"
```

### 5. Rust-specific gotchas

- Dispatch trait (smithay) vs register_event (wayrs). Pick one stack. Don't mix.
- Tokio is required by wayrs-client. You need #[tokio::main] even though you're not doing "async I/O" in the traditional sense — it's just the event loop.
- Pipe fd → AsyncFd or tokio::io::unix::AsyncFd. The compositor hands you a raw fd; wrap it to avoid blocking the runtime.
- zeroize for clearing slots. If you're storing passwords/credentials, use the zeroize crate to wipe on eviction (same as wl-clip-persist does).
- MSRV: wl-clip-persist v0.5 requires Rust 1.85+. 

### 6. Rust 5-day plan

| Day | Task |
|-----|------|
| 1 | Read wayrs-client docs. Write a main.rs that connects, lists globals, binds ext_data_control_manager_v1. |
| 2 | Read wl-clip-persist source top to bottom. Run it with RUST_LOG=debug. |
| 3 | Fork it. Change SLOTS = 1 → SLOTS = 2. Add a VecDeque<String> as your ring. |
| 4 | Add a CLI arg or IPC socket to "select slot N" and trigger write-back. |
| 5 | Add dedup (skip if same as last), add image/png MIME type, polish error handling. |


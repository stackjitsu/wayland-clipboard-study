> Obsidian reading copy; the `.txt` file remains the source of truth. [Open `spec.txt`](spec.txt).

# Clipboard Daemon Spec

## 1. Core structure (both languages, mirrors wl-clip-persist / wl-clipboard)

Your daemon only does 4 jobs — structure follows that:

1. connect + bind — wl_display → wl_registry → ext_data_control_manager_v1 + ext_data_control_device_v1
2. listen — data_offer(mime) / selection(offer) events
3. read — receive("text/plain", fd) → one-shot pipe → store
4. write-back — ext_data_control_source_v1 + set_selection on trigger

State shared by all: ring slots[N] + head/count, per-offer MIME array (≤3–4), dedup, text/plain first / image/png later.

Trigger is not keyboard capture — it's a CLI/IPC entry (clipd select-next) that your compositor keybinding execs.

## 2. Folder option A — Rust (wayrs-client, recommended)

```text
clipd-rs/
  Cargo.toml          # wayrs-client 1.3[tokio] + wayrs-protocols 0.14[ext-data-control-v1]
                      # + tokio[rt-multi-thread,macros,io-util,signal]
  src/main.rs         # connect(), bind manager, #[tokio::main] event loop, signal handling
  src/data_control/
    mod.rs            # manager/device, slots VecDeque<String>, dedup logic
    offer.rs          # mime list, receive() fd → AsyncFd read
    source.rs         # create source, offer mime, set_selection write-back
  src/ipc.rs          # Unix socket / CLI arg: "select N / next" → triggers source.rs
```

Maps 1:1 to wl-clip-persist: main.rs → data_control/{mod,offer,source}.rs, so you can crib directly.
Gotchas: register_event only (no Dispatch mix), pipe fd → AsyncFd, zeroize on evict, MSRV 1.85+.

## 3. Folder option B — C (libwayland-client)

```text
clipd-c/
  main.c              # wl_display_connect, registry bind, one roundtrip, dispatch loop
  clipboard.[ch]      # ring slots[N]/head/count, dedup
  offer.[ch]          # mime array, receive fd + read promptly (fd is transient)
  source.[ch]         # create source, set_selection write-back
  ipc.[ch]            # arg/socket handling for select-next
  build/ (gitignored) # wayland-scanner output:
                      #  private-code → ext-data-control-protocol.c
                      #  client-header → ext-data-control-client-protocol.h

Build: gcc main.c clipboard.c offer.c source.c ipc.c build/ext-data-control-protocol.c -o clipd -lwayland-client (source before libs).
Gotchas: listeners static, never free() protocol strings.

## 4. Proposed execution order

1. Pick one language to scaffold first (other stays as study notes).
2. Scaffold folders + empty modules with the 4 jobs stubbed.
3. Fill connect/bind/listen → verify with WAYLAND_DEBUG=1 + wayland-info.
4. Fill receive/ring → then source/set_selection → then ipc trigger.
5. Update AGENTS.md Layout + metrics/c.json|rust.json when a stage lands.

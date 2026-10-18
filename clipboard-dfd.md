# Wayland clipboard: capture and write-back

```mermaid
flowchart LR
    App[Source app]
    KWin[KWin / Wayland compositor]
    Manager[Clipboard manager]
    History[(In-memory history)]
    Target[Paste target]
    CapturePipe[[Capture pipe / fd]]
    PastePipe[[Write-back pipe / fd]]

    App -. "selection + offered MIME types · protocol/control" .-> KWin
    KWin -. "selection/offer events + MIME metadata · protocol/control" .-> Manager
    Manager -. "receive(MIME, fd) request" .-> KWin
    KWin -. "forward request + fd (SCM_RIGHTS)" .-> App
    App -->|clipboard payload bytes| CapturePipe
    CapturePipe -->|manager reads fd| Manager
    Manager -->|store bytes + MIME label| History

    History -->|chosen item| Manager
    Manager -. "create source + offer MIME types + set selection · protocol/control" .-> KWin
    KWin -. "selection/offer + MIME metadata · protocol/control" .-> Target
    Target -. "receive(MIME, fd) request" .-> KWin
    KWin -. "send(MIME, fd) event + fd (SCM_RIGHTS)" .-> Manager
    Manager -->|clipboard payload bytes| PastePipe
    PastePipe -->|target reads fd| Target

```

**How to read it:** dashed arrows are Wayland protocol/control messages and MIME metadata; solid arrows are clipboard payload bytes carried through a one-shot pipe/fd. KWin mediates app/manager protocol traffic and passes the file descriptors, but payload bytes flow through the pipe between the sending and receiving processes—not through KWin.

## Scope and milestones

- Study only **registry → bind → listen → pipe fd I/O**; no rendering, surfaces, or `xdg-shell`.
- The manager-side clipboard protocol is **`ext-data-control-v1`**.
- First milestone: capture and write back `text/plain`; later add `image/png`.
- In the [`wayinfo.txt`](wayinfo.md) snapshot, line 33 advertises `ext_data_control_manager_v1` version 1; line 32 lists `wl_data_device_manager` v3; line 35 lists `zwp_primary_selection_device_manager_v1` v1. These are observed interface versions, not stable IDs: the global name/id (e.g. `name: 16`) is ephemeral and must be discovered from the registry, never hardcoded.

## Study notes

- [Shared path and protocol references](way.md)
- [C track](wayc.md)
- [Rust track](wayrs.md)

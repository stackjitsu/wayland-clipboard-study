# Clipboard Protocol — Study Quiz and Coding Challenges

## Instructions

Use this as a closed-book study note: answer the conceptual questions and first pass of the API drills from memory, and explain your reasoning. From memory, redraw [`clipboard-flow.canvas`](clipboard-flow.canvas), clearly distinguishing control messages and MIME metadata from clipboard payload bytes. Check your notes only after finishing those attempts. The explicitly marked API lookup challenge is the exception: complete it with references open. Coding challenges are implementation prompts, not answer keys.

Score each section independently using its own rubric; do not combine everything into one aggregate score.

## Conceptual questions (closed book)

1. During registry discovery, what do the global `name`, interface, and version each tell you? Which can change between runs, and what do you use to decide what to bind?

2. After finding the data-control manager, what does `get_data_device` create, and why does it need a `wl_seat`?

3. Describe clipboard capture in order: what do the `data_offer`, `selection`, and per-MIME `offer` events tell you, and what does `receive` do?

4. Why does a clipboard offer list MIME types? What could go wrong if a manager ignores the offered types or labels stored bytes with the wrong MIME type?

5. In a capture transfer, what makes the pipe fd one-shot, and why should the manager read promptly after requesting data?

6. In the capture and paste paths, what does KWin mediate, and where do the payload bytes actually travel? Make sure your redraw shows the distinction.

7. Explain write-back in order: how do `create_data_source`, source `offer`, and `set_selection` publish a history item, and what should the manager do when it receives `send(mime_type, fd)`?

8. The [`wayinfo.md`](wayinfo.md) snapshot lists `ext_data_control_manager_v1` at version 1 with global name 16. What does this confirm, and why must an app discover the name at runtime instead of hardcoding it?

9. How would you investigate (a) a missing `ext_data_control_manager_v1` global and (b) a paste request for a MIME type the manager does not support?

10. For C, what does `wayland-scanner` take as input and generate for `private-code` versus `client-header`? What important application logic does generated code not provide?

### Conceptual score

Each question is worth **2 points**. Score **0** if you can't answer, **1** if your answer is partial or needed a hint, and **2** if you answered correctly and independently. Add up this section out of 20. At **16/20 or below**, revisit the topics you scored lowest on, then try again later.

| Question | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | Total |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Points (0–2) |  |  |  |  |  |  |  |  |  |  | /20 |

## API drills (closed-book first pass)

For every row, identify the owning interface/object, whether it is a request or event, the sender and receiver, and the role in the clipboard flow. Write every argument in order, including its type/meaning and whether it carries a MIME type or file descriptor (or neither). Mark non-applicable fields `n/a`; do not infer an API from its name alone. After the closed-book pass, verify exact spelling and signatures against `clipboard-apis.md`, the protocol XML, and—where relevant—the generated C header or Rust docs.

| API symbol to classify | Interface/object | Request or event? | Direction (sender → receiver) | Ordered arguments / created object (types, meaning, MIME/fd details) | Role in flow |
|---|---|---|---|---|---|
| `wl_display.get_registry` |  |  |  |  |  |
| `wl_registry.global` |  |  |  |  |  |
| `wl_registry.bind` |  |  |  |  |  |
| `ext_data_control_manager_v1.get_data_device` |  |  |  |  |  |
| `ext_data_control_device_v1.data_offer` |  |  |  |  |  |
| `ext_data_control_device_v1.selection` |  |  |  |  |  |
| `ext_data_control_offer_v1.offer` |  |  |  |  |  |
| `ext_data_control_offer_v1.receive` |  |  |  |  |  |
| `ext_data_control_manager_v1.create_data_source` |  |  |  |  |  |
| `ext_data_control_source_v1.offer` |  |  |  |  |  |
| `ext_data_control_device_v1.set_selection` |  |  |  |  |  |
| `ext_data_control_source_v1.send` |  |  |  |  |  |

### API drill scoring

Score each mapping row **0–2**: **0** = missing or substantially incorrect; **1** = partly correct or needed a hint; **2** = correct, including direction and relevant argument semantics, independently. Record the mapping score out of 24 and the lookup score out of 4 separately; do not combine them with each other or with the conceptual score.

| API mapping | Points (0–2) | API mapping | Points (0–2) |
|---|---:|---|---:|
| `wl_display.get_registry` |  | `wl_registry.global` |  |
| `wl_registry.bind` |  | `get_data_device` |  |
| `data_offer` |  | `selection` |  |
| offer event |  | `receive` |  |
| `create_data_source` |  | source `offer` request |  |
| `set_selection` |  | source `send` event |  |
| **Mapping total** | **/24** |  |  |

### API lookup challenge (open reference)

Consult [`clipboard-apis.md`](clipboard-apis.md) and the [`ext-data-control-v1.xml` protocol definition](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-data-control/ext-data-control-v1.xml). Choose one registry or data-control API entry and trace it to the source definition. Identify its interface, exact request/event name, ordered arguments and types, direction, and protocol version (`since`/availability as applicable). Then explain each argument in your own words and note where you verified the information; do not copy a signature without being able to describe it.

- Chosen interface and API entry:
- Request or event, and direction:
- Arguments in order (name, type, meaning):
- Version / `since` evidence:
- Source location checked and explanation in my own words:

Score this challenge **0–4**, independently: **0** = not attempted; **1** = source or identification is incomplete; **2** = identifies the entry but has significant signature/direction/version gaps; **3** = accurate with a minor gap; **4** = exact, source-traced, version-checked, and explained without copying blindly.

## Hands-on coding challenges

### Choose and keep one stack per implementation

- **C track:** C + `libwayland-client` + `wayland-scanner` generated client header/protocol code for `ext-data-control-v1`.
- **Rust track:** Rust + `wayrs-client` + `wayrs-protocols` (`ext-data-control-v1`) + Tokio, following wayrs event-registration style.
- Do not mix the wayrs `register_event` model with smithay `wayland-client`'s `Dispatch` model. Choose one stack for each implementation and keep its event and fd ownership conventions consistent.
- Verify exact API spelling and signatures against the generated C header, the chosen Rust crate documentation, and/or the protocol XML before relying on them. The prompts below are requirements, not code or build instructions; no build commands are prescribed here.

### C challenges — `libwayland-client` + `wayland-scanner`

#### C1. Discover and bind at runtime

Implement registry discovery and binding for the clipboard manager path. Add long-lived registry callbacks, inspect advertised interfaces and versions, locate the needed globals, and bind using runtime registry information rather than a hardcoded numeric registry name/global ID. Include the seat and the data-device setup needed to begin listening.

**Checklist:**

- [ ] Registry events are collected and used to choose globals by interface.
- [ ] No compositor-specific global IDs are hardcoded; the advertised version is considered when choosing a bind version.
- [ ] Listener and callback data lifetimes remain valid while events can arrive.
- [ ] The manager can begin receiving data-control device events after setup.
- [ ] I verified the generated C API spellings/signatures against the header and XML.

#### C2. Capture the current `text/plain` selection

Track offered objects and MIME types from the data-control device events. When the current selection advertises `text/plain`, request that representation and read it through a pipe into a history entry.

**Checklist:**

- [ ] The current selection is distinguished from a candidate offer; null/replaced offers do not leave stale state.
- [ ] The request uses an advertised MIME type and a one-shot pipe transfer.
- [ ] Document which process owns each pipe end, which fd is transferred, and when each local fd is closed.
- [ ] Read until EOF; handle partial reads, interrupted reads, and real read errors distinctly.
- [ ] The event loop is not left blocked indefinitely waiting for transfer data; failure paths close owned fds and discard incomplete entries.
- [ ] Stored bytes retain the MIME label that was actually requested.

#### C3. Publish a history entry and serve paste requests

Create a data source for a chosen history entry, advertise the representation(s) it can serve, publish it as the selection, and implement the source send callback for paste requests.

**Checklist:**

- [ ] The source advertises only MIME types for which the selected entry has matching data.
- [ ] The selection update uses the source associated with that entry.
- [ ] The send callback handles the requested MIME type and writes the corresponding payload to the provided fd.
- [ ] Partial writes, interrupted writes, unsupported MIME requests, write errors, and fd closure are handled deliberately.

### Rust challenges — `wayrs-client` + `wayrs-protocols` + Tokio

#### R1. Register events and discover/bind globals

Using the wayrs style, connect and register the needed registry and data-control event handling. Discover globals at runtime, choose a compatible version, bind the manager and seat, and set up the data device. Keep this implementation on wayrs; do not implement these callbacks with smithay `Dispatch`.

**Checklist:**

- [ ] Event registration and callback handling use the selected wayrs API consistently.
- [ ] Binding uses runtime-discovered global information, not a hardcoded global ID.
- [ ] Version choice and required seat/data-device setup are accounted for.
- [ ] I verified exact types, methods, and signatures against the wayrs docs/generated protocol API and XML.

#### R2. Capture `text/plain` with async fd reading

Track offer and selection events, select `text/plain` only when advertised, request it, and read the resulting fd asynchronously using Tokio `AsyncFd` (or the verified wayrs/Tokio fd integration for the crate version in use). Make fd ownership, transfer, and cleanup explicit.

**Checklist:**

- [ ] Event registration distinguishes offer creation, MIME announcements, and current-selection changes.
- [ ] The transfer uses the selected MIME type and does not block the async event loop.
- [ ] The raw fd is wrapped/owned using the verified API for this stack; it is not accidentally closed twice or leaked.
- [ ] Reads continue through EOF and distinguish EOF from errors; partial reads and interrupted/error paths are considered.
- [ ] Failed or superseded transfers do not become valid history entries.

#### R3. Publish a history entry and serve paste requests

Create a wayrs data source for one history entry, advertise its available representation(s), set it as the selection, and handle source send events by serving the matching bytes.

**Checklist:**

- [ ] Source event handling stays within the wayrs registration model.
- [ ] Advertised MIME types match the bytes available for the selected entry.
- [ ] Each send request is matched to the requested MIME type and written to its fd.
- [ ] Fd ownership/closure, partial writes, unsupported MIME types, and write errors are handled deliberately.

### Coding challenge scoring

Score every challenge independently from **0–4**: **0** = not attempted; **1** = substantial parts missing; **2** = main path exists but has major API, lifecycle, or I/O gaps; **3** = correct main path with a minor checklist gap; **4** = checklist satisfied and you can explain the API, ownership, and failure behavior. Record per-challenge scores; do not combine the C and Rust scores or add them to another section.

| Challenge | Score (0–4) | Challenge | Score (0–4) |
|---|---:|---|---:|
| C1 — runtime discovery/bind |  | C2 — capture/fd reading |  |
| C3 — write-back/send |  | R1 — wayrs event registration/bind |  |
| R2 — async capture/fd reading |  | R3 — write-back/send |  |

## Related notes

- [Shared learning path](way.md)
- [C learning path](wayc.md)
- [Rust learning path](wayrs.md)
- [Clipboard flow](clipboard-dfd.md)
- [Clipboard APIs](clipboard-apis.md)
- [Wayland globals snapshot](wayinfo.md)

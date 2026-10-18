# Clipboard manager API details

This note expands the clickable API cards in [[clipboard-flow.canvas]]. The manager uses the `ext_data_control_manager_v1` protocol to observe and replace the clipboard selection.

## KWin / Wayland compositor — API

### Discover and bind the protocol global

1. Call `wl_display.get_registry` to obtain a `wl_registry`.
2. Listen for `wl_registry.global`. Each event reports a global `name`, interface, and supported version.
3. Find `ext_data_control_manager_v1` and bind it with `wl_registry.bind`, choosing a supported version. Do not hardcode the global name: it is an ephemeral registry identifier.
4. Obtain the relevant `wl_seat`, then call `ext_data_control_manager_v1.get_data_device(seat)` to create the manager's `ext_data_control_device_v1`.

The compositor mediates protocol requests and delivers file descriptors between clients. It does **not** relay clipboard payload bytes through its own userspace buffer; those bytes travel between the sending and receiving applications through the pipe endpoints.

### Observed globals in this environment

The [`wayinfo.txt` snapshot](wayinfo.md) shows `wl_data_device_manager` version 3 at line 32, `ext_data_control_manager_v1` version 1 at line 33, and `zwp_primary_selection_device_manager_v1` version 1 at line 35. The listed global `name` values/IDs are ephemeral and must be discovered from `wl_registry` at runtime, not hardcoded.

## Clipboard manager capture — API

### `ext_data_control_device_v1.data_offer` and `selection`

When the compositor announces a candidate offer, it sends `ext_data_control_device_v1.data_offer` with a new `ext_data_control_offer_v1` object. The offer object then emits `ext_data_control_offer_v1.offer(mime_type)` for each available MIME type. `ext_data_control_device_v1.selection(offer)` identifies the current clipboard selection; a null offer means there is no current selection. Keep the offer and its MIME list until it is replaced or invalidated.

### `ext_data_control_offer_v1.offer` and `receive`

Choose a MIME type advertised by `ext_data_control_offer_v1.offer`, then call `ext_data_control_offer_v1.receive(mime_type, fd)` with a pipe's write end. This is a one-shot transfer: the compositor forwards the request and that fd to the source application, which writes the representation into the pipe. The manager reads from the complementary read end promptly and stores the bytes with the MIME label. The payload does not pass through the compositor.

## Clipboard manager write-back — API

### `create_data_source`, source `offer`, and `set_selection`

To publish a history entry, call `ext_data_control_manager_v1.create_data_source()` to create an `ext_data_control_source_v1`, then call `ext_data_control_source_v1.offer(mime_type)` for each representation the manager can provide. Make that source the clipboard selection with `ext_data_control_device_v1.set_selection(source)`; pass a null source to clear the selection. These requests publish the source and MIME metadata, not the payload bytes.

### `ext_data_control_source_v1.send`

When a paste target requests a representation, the compositor notifies the manager's source with `ext_data_control_source_v1.send(mime_type, fd)`. Write the selected payload to that fd and close it. The compositor delivered the fd, but the payload flows directly from the manager through the one-shot pipe to the paste target; the target reads the other endpoint.

## Transfer model and references

- **Capture:** source app → pipe/fd → clipboard manager.
- **Paste:** clipboard manager → pipe/fd → paste target.
- **Control plane:** selection changes, MIME metadata, receive requests, and send notifications pass through the compositor. File descriptors are passed between clients; clipboard payload bytes are not proxied by the compositor.

Sources: [core Wayland protocol reference](https://wayland.app/protocols/wayland) · [`ext-data-control-v1.xml`](https://gitlab.freedesktop.org/wayland/wayland-protocols/-/blob/main/staging/ext-data-control/ext-data-control-v1.xml) · [repository protocol references](way.md) · [clipboard daemon spec](spec.md).

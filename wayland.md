> Obsidian reading copy; the `.txt` file remains the source of truth. [Open `wayland.txt`](wayland.txt).

# Wayland reading path

Start with The Wayland Book (chapters 1–3) for the registry, binding, and event-loop model, then read Gaultier's "Learn Wayland by writing a GUI from scratch" blog post to see the raw socket/TLV wire format.

Next, read the ext-data-control-v1.xml spec (~200 lines, it's your API doc) on the wayland-protocols GitLab repo.

Then read wl-clip-persist source code top to bottom — it's the smallest working implementation of exactly your feature (one-slot clipboard via data-control). If you prefer C, read wl-clipboard's wl-paste.c (watch loop) and wl-copy.c (write-back).

Watch the "Wayland tutorial for beginners in pure C" YouTube video (~30 min) if you want a visual walkthrough of the C event loop. Keep WAYLAND_DEBUG=1 open while coding — it prints every protocol message on the wire and is your primary debugging tool. Keep the Awesome Wayland GitHub list open for library lookups. You don't need to learn rendering, surfaces, or xdg-shell — for a clipboard daemon you only need registry → bind → listen → pipe fd I/O, which is roughly 15% of the Wayland surface area.

## Wayland Book chapter list

- Introduction: High-level design, goals, and package contents.
- Protocol Design: Wire protocol basics, interfaces, requests, events, and design patterns.
- libwayland in Depth: Utilities, scanner, proxies, resources, and listeners.
- The Wayland Display: Creating displays and incorporating event loops.
- Globals & Registry: Binding to and registering globals.
- Buffers & Surfaces: Using wl_compositor, shared memory, Linux dmabuf, and surface roles.
- XDG Shell Basics: XDG surfaces, application windows, and example code.
- Surfaces in Depth: Lifecycle, frame callbacks, damaging, regions, subsurfaces, and HiDPI.
- Seats: Handling Input: Pointer, XKB, keyboard, and touch input.
- XDG Shell in Depth: Configuration, popups, interactive move/resize, and positioners.
- Clipboard Access: Data offers and drag & drop.
- Protocol Extensions: Timing, pointer constraints, extended clipboard, desktop shell, and writing extensions.
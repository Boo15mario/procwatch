# Procwatch - Accessible GTK 4 System Monitor

## Build & Run

```bash
cargo build --release          # Release build
cargo build                    # Debug build (schemas auto-compiled via build.rs)
cargo run                      # Run in dev mode
./target/release/procwatch     # Run release binary
```

CLI flags: `-s` system, `-p` processes, `-r` resources, `-f` filesystems (select initial tab)

## Install

```bash
sudo make install              # Installs binary, desktop file, icon, GSettings schema
sudo make uninstall
```

GSettings schema must be compiled before running outside of `cargo build`:
```bash
sudo glib-compile-schemas /usr/local/share/glib-2.0/schemas
```

## Architecture

**Stack:** gtk4-rs 0.10 (v4_14) + libadwaita 0.8 (v1_5) + procfs 0.18 + nix 0.31

**Threading model:** Background collector thread (`src/collector/mod.rs`) reads `/proc` and sends `SystemSnapshot` via `std::sync::mpsc`. UI polls the channel every 100ms via `glib::timeout_add_local` and applies updates on the main thread.

**GObject subclassing:** All model types and the main window/application use the `mod imp {}` + `#[glib::object_subclass]` + `glib::wrapper!` pattern. Properties defined in `ObjectImpl::properties()`, read via `ObjectImpl::property()`.

**ColumnView model chain:** `ListStore` → `FilterListModel` → `SortListModel` → `MultiSelection` → `ColumnView`. Cell updates use `SignalListItemFactory` with `connect_bind`/`connect_unbind` that listen for `notify::name` on each `ProcessItem`.

**Config:** Thread-local `Config` accessed via `config::with_config(|c| ...)`. Backed by GSettings. Schema in `data/com.github.harley.procwatch.gschema.xml`.

## Key Source Layout

```
src/
├── main.rs                    # Entry point, CLI arg parsing
├── application.rs             # adw::Application subclass
├── window.rs                  # adw::ApplicationWindow, tab setup, actions, collector wiring
├── config.rs                  # GSettings wrapper (thread-local)
├── shortcuts.rs               # Keyboard shortcuts (Alt+1-4, Ctrl+Q, etc.)
├── accessibility.rs           # announce() helper for screen reader notifications
├── collector/
│   ├── mod.rs                 # Background thread, SystemSnapshot, channel
│   ├── process.rs             # /proc/[pid]/* reading, CPU% calculation
│   ├── cpu.rs                 # /proc/stat parsing
│   ├── memory.rs              # /proc/meminfo
│   ├── network.rs             # /proc/net/dev
│   ├── disk.rs                # /proc/diskstats
│   ├── filesystem.rs          # /proc/mounts + statvfs
│   └── system_info.rs         # Static: OS, kernel, CPU model, GPU
├── model/
│   ├── process_item.rs        # GObject with 27 properties, notify::name sentinel
│   ├── filesystem_item.rs     # GObject for filesystem entries
│   └── *_history.rs           # Ring buffers for graph data
├── ui/
│   ├── system_tab.rs          # AdwActionRow-based system info
│   ├── process_tab/
│   │   ├── mod.rs             # ColumnView, toolbar, search, filter, sort
│   │   ├── column_setup.rs    # 27 column definitions, factories, sorters
│   │   ├── process_actions.rs # Signal sending, context menu
│   │   └── dialogs/           # Memory maps, open files, properties, search
│   ├── resources_tab/
│   │   ├── mod.rs             # Container for CPU/memory/network graphs
│   │   ├── graph_widget.rs    # Cairo DrawingArea with a11y labels
│   │   └── *_graph.rs         # Per-graph update logic
│   ├── filesystem_tab.rs      # ColumnView with ProgressBar cells
│   └── preferences.rs         # AdwPreferencesWindow
└── util/
    ├── format.rs              # IEC byte formatting, status formatting, time
    ├── users.rs               # UID→username cache
    ├── signal_send.rs         # kill() with pkexec fallback
    └── process_tree.rs        # PPID→children map
```

## Important Patterns & Gotchas

### ProcessItem updates
`ProcessItem::update()` calls `self.notify("name")` as a sentinel signal. All column cell factories listen for `notify::name` to refresh their text. The sorter also needs explicit `sorter.changed(SorterChange::Different)` after batch updates (done in `update_processes()`).

### CPU% calculation
Process CPU% uses a **separate** `prev_cpu_for_procs` tracker from the resource CPU tracker. They were split because both could fire in the same collector loop iteration, causing zero deltas. CPU% is scaled by `num_cpus` so one full core = 100%.

### Status display
`format_status_with_cpu()` in `util/format.rs` maps kernel states to user-friendly labels. Processes in state 'S' (sleeping) with CPU% > 0 display as "Running" since the kernel state is misleading for UI purposes.

### GSettings in dev mode
`build.rs` compiles schemas to `OUT_DIR` and sets `GSETTINGS_SCHEMA_DIR` env var so `cargo run` works without system-wide schema installation.

### SignalListItemFactory bind/unbind
`connect_bind` stores a `SignalHandlerId` on the `ListItem` via `unsafe set_data`. `connect_unbind` retrieves it via `steal_data` and disconnects to prevent handler leaks.

### gtk4-rs API notes
- `SortListModel::new()` takes `None::<gtk::Sorter>` not `gtk::Sorter::NONE`
- `Bitset::nth()` returns `u32` (returns `u32::MAX` when not found, not a tuple)
- `ColorButton` is deprecated in GTK 4.10+ (use `ColorDialog` for new code, but `AdwPreferencesWindow` color rows still need it)
- `update_property` takes `&[gtk::accessible::Property::Label(...)]` for accessible labels

## Accessibility

Every interactive widget has an accessible label. Dynamic changes are announced via `accessibility::announce()`. Graphs use `AccessibleRole::Img` with textual summaries. Process ColumnView uses `TreeGrid` role. All actions are keyboard-reachable.

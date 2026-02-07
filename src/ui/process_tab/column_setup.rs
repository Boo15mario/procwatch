use gtk4 as gtk;
use gtk4::glib;
use gtk4::prelude::*;

use crate::model::process_item::ProcessItem;
use crate::util::format;

/// Column definition with metadata.
pub struct ColumnDef {
    pub id: &'static str,
    pub title: &'static str,
    pub min_width: i32,
    pub expand: bool,
}

/// All 27 column definitions.
pub fn all_columns() -> Vec<ColumnDef> {
    vec![
        ColumnDef { id: "name", title: "Process Name", min_width: 200, expand: true },
        ColumnDef { id: "user", title: "User", min_width: 80, expand: false },
        ColumnDef { id: "status", title: "Status", min_width: 80, expand: false },
        ColumnDef { id: "virtual-memory", title: "Virtual Memory", min_width: 90, expand: false },
        ColumnDef { id: "resident-memory", title: "Resident Memory", min_width: 90, expand: false },
        ColumnDef { id: "writable-memory", title: "Writable Memory", min_width: 90, expand: false },
        ColumnDef { id: "shared-memory", title: "Shared Memory", min_width: 90, expand: false },
        ColumnDef { id: "cpu", title: "%CPU", min_width: 60, expand: false },
        ColumnDef { id: "cpu-time", title: "CPU Time", min_width: 80, expand: false },
        ColumnDef { id: "start-time", title: "Started", min_width: 80, expand: false },
        ColumnDef { id: "nice", title: "Nice", min_width: 50, expand: false },
        ColumnDef { id: "pid", title: "PID", min_width: 60, expand: false },
        ColumnDef { id: "security-context", title: "Security Context", min_width: 120, expand: false },
        ColumnDef { id: "command-line", title: "Command Line", min_width: 200, expand: true },
        ColumnDef { id: "memory", title: "Memory", min_width: 80, expand: false },
        ColumnDef { id: "wchan", title: "Waiting Channel", min_width: 100, expand: false },
        ColumnDef { id: "cgroup", title: "Control Group", min_width: 150, expand: false },
        ColumnDef { id: "unit", title: "Unit", min_width: 120, expand: false },
        ColumnDef { id: "session", title: "Session", min_width: 60, expand: false },
        ColumnDef { id: "seat", title: "Seat", min_width: 60, expand: false },
        ColumnDef { id: "owner", title: "Owner", min_width: 80, expand: false },
        ColumnDef { id: "disk-read-total", title: "Disk Read Total", min_width: 90, expand: false },
        ColumnDef { id: "disk-write-total", title: "Disk Write Total", min_width: 90, expand: false },
        ColumnDef { id: "disk-read-rate", title: "Disk Read Rate", min_width: 90, expand: false },
        ColumnDef { id: "disk-write-rate", title: "Disk Write Rate", min_width: 90, expand: false },
        ColumnDef { id: "priority", title: "Priority", min_width: 60, expand: false },
        ColumnDef { id: "ppid", title: "PPID", min_width: 60, expand: false },
    ]
}

/// Create a ColumnViewColumn with factory and sorter for a given column ID.
pub fn create_column(col: &ColumnDef) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    let col_id = col.id;

    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::builder()
            .halign(gtk::Align::Start)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .single_line_mode(true)
            .build();
        list_item.set_child(Some(&label));
    });

    let id_for_bind = col_id.to_string();
    factory.connect_bind(move |_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let item = list_item.item().and_downcast::<ProcessItem>();
        let label = list_item.child().and_downcast::<gtk::Label>();

        if let (Some(item), Some(ref label)) = (item, label) {
            // Set initial text
            let text = get_cell_text(&item, &id_for_bind);
            label.set_label(&text);
            label.set_tooltip_text(Some(&text));

            // Listen for updates — ProcessItem emits notify::name on every update()
            let label_clone = label.clone();
            let col_id_clone = id_for_bind.clone();
            let handler = item.connect_notify_local(Some("name"), move |item, _| {
                let text = get_cell_text(item, &col_id_clone);
                label_clone.set_label(&text);
            });

            // Store handler ID on the list item for cleanup in unbind
            unsafe { list_item.set_data("notify-handler", handler); }
        }
    });

    factory.connect_unbind(move |_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let handler: Option<glib::SignalHandlerId> =
            unsafe { list_item.steal_data("notify-handler") };
        if let (Some(handler), Some(item)) = (handler, list_item.item()) {
            item.disconnect(handler);
        }
    });

    let column = gtk::ColumnViewColumn::builder()
        .title(col.title)
        .factory(&factory)
        .resizable(true)
        .build();

    if col.expand {
        column.set_expand(true);
    }
    column.set_fixed_width(col.min_width);

    // Set up sorter
    let sorter = create_sorter(col_id);
    column.set_sorter(Some(&sorter));

    column
}

fn get_cell_text(item: &ProcessItem, col_id: &str) -> String {
    match col_id {
        "name" => item.property::<String>("name"),
        "user" => item.property::<String>("user"),
        "status" => item.property::<String>("status"),
        "virtual-memory" => format::format_bytes_iec(item.property::<u64>("virtual-memory")),
        "resident-memory" => format::format_bytes_iec(item.property::<u64>("resident-memory")),
        "writable-memory" => format::format_bytes_iec(item.property::<u64>("writable-memory")),
        "shared-memory" => format::format_bytes_iec(item.property::<u64>("shared-memory")),
        "cpu" => format::format_percent(item.property::<f64>("cpu-percent")),
        "cpu-time" => format::format_cpu_time(item.property::<u64>("cpu-time")),
        "start-time" => item.property::<u64>("start-time").to_string(),
        "nice" => format::format_nice(item.property::<i64>("nice")),
        "pid" => item.property::<i32>("pid").to_string(),
        "security-context" => item.property::<String>("security-context"),
        "command-line" => item.property::<String>("command-line"),
        "memory" => format::format_bytes_iec(item.property::<u64>("memory-bytes")),
        "wchan" => item.property::<String>("wchan"),
        "cgroup" => item.property::<String>("cgroup"),
        "unit" => item.property::<String>("unit-name"),
        "session" => item.property::<i32>("session-id").to_string(),
        "seat" => item.property::<String>("seat"),
        "owner" => item.property::<String>("owner-name"),
        "disk-read-total" => format::format_bytes_iec(item.property::<u64>("disk-read-total")),
        "disk-write-total" => format::format_bytes_iec(item.property::<u64>("disk-write-total")),
        "disk-read-rate" => format::format_bytes_rate(item.property::<f64>("disk-read-rate")),
        "disk-write-rate" => format::format_bytes_rate(item.property::<f64>("disk-write-rate")),
        "priority" => item.property::<i64>("priority").to_string(),
        "ppid" => item.property::<i32>("ppid").to_string(),
        _ => String::new(),
    }
}

fn create_sorter(col_id: &str) -> gtk::CustomSorter {
    let id = col_id.to_string();
    gtk::CustomSorter::new(move |a, b| {
        let a = a.downcast_ref::<ProcessItem>().unwrap();
        let b = b.downcast_ref::<ProcessItem>().unwrap();
        compare_by_column(a, b, &id)
    })
}

fn compare_by_column(a: &ProcessItem, b: &ProcessItem, col_id: &str) -> gtk::Ordering {
    let ord = match col_id {
        "name" => a.property::<String>("name").to_lowercase().cmp(&b.property::<String>("name").to_lowercase()),
        "user" => a.property::<String>("user").cmp(&b.property::<String>("user")),
        "status" => a.property::<String>("status").cmp(&b.property::<String>("status")),
        "cpu" => a.property::<f64>("cpu-percent").partial_cmp(&b.property::<f64>("cpu-percent")).unwrap_or(std::cmp::Ordering::Equal),
        "pid" => a.property::<i32>("pid").cmp(&b.property::<i32>("pid")),
        "ppid" => a.property::<i32>("ppid").cmp(&b.property::<i32>("ppid")),
        "memory" | "resident-memory" => a.property::<u64>("memory-bytes").cmp(&b.property::<u64>("memory-bytes")),
        "virtual-memory" => a.property::<u64>("virtual-memory").cmp(&b.property::<u64>("virtual-memory")),
        "writable-memory" => a.property::<u64>("writable-memory").cmp(&b.property::<u64>("writable-memory")),
        "shared-memory" => a.property::<u64>("shared-memory").cmp(&b.property::<u64>("shared-memory")),
        "nice" => a.property::<i64>("nice").cmp(&b.property::<i64>("nice")),
        "priority" => a.property::<i64>("priority").cmp(&b.property::<i64>("priority")),
        "cpu-time" => a.property::<u64>("cpu-time").cmp(&b.property::<u64>("cpu-time")),
        "start-time" => a.property::<u64>("start-time").cmp(&b.property::<u64>("start-time")),
        "session" => a.property::<i32>("session-id").cmp(&b.property::<i32>("session-id")),
        "disk-read-total" => a.property::<u64>("disk-read-total").cmp(&b.property::<u64>("disk-read-total")),
        "disk-write-total" => a.property::<u64>("disk-write-total").cmp(&b.property::<u64>("disk-write-total")),
        "disk-read-rate" => a.property::<f64>("disk-read-rate").partial_cmp(&b.property::<f64>("disk-read-rate")).unwrap_or(std::cmp::Ordering::Equal),
        "disk-write-rate" => a.property::<f64>("disk-write-rate").partial_cmp(&b.property::<f64>("disk-write-rate")).unwrap_or(std::cmp::Ordering::Equal),
        _ => a.property::<String>(col_id).cmp(&b.property::<String>(col_id)),
    };

    match ord {
        std::cmp::Ordering::Less => gtk::Ordering::Smaller,
        std::cmp::Ordering::Equal => gtk::Ordering::Equal,
        std::cmp::Ordering::Greater => gtk::Ordering::Larger,
    }
}

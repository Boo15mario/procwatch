use gtk4 as gtk;
use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::model::process_item::ProcessItem;
use crate::util::format;

/// Show process properties dialog.
pub fn show(window: &adw::ApplicationWindow, item: &ProcessItem) {
    let dialog = adw::Dialog::builder()
        .title(&format!("Properties - {} (PID {})", item.name(), item.pid()))
        .content_width(500)
        .content_height(400)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    // Ensure Escape closes the dialog
    let key_controller = gtk::EventControllerKey::new();
    let dialog_for_esc = dialog.clone();
    key_controller.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gdk::Key::Escape {
            dialog_for_esc.close();
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    dialog.add_controller(key_controller);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();

    let clamp = adw::Clamp::builder()
        .maximum_size(500)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .build();

    // Identity group
    let id_group = adw::PreferencesGroup::builder()
        .title("Identity")
        .build();
    add_row(&id_group, "Process Name", &item.property::<String>("name"));
    add_row(&id_group, "PID", &item.property::<i32>("pid").to_string());
    add_row(&id_group, "PPID", &item.property::<i32>("ppid").to_string());
    add_row(&id_group, "User", &item.property::<String>("user"));
    add_row(&id_group, "Status", &item.property::<String>("status"));
    add_row(&id_group, "Command Line", &item.property::<String>("command-line"));
    vbox.append(&id_group);

    // Scheduling group
    let sched_group = adw::PreferencesGroup::builder()
        .title("Scheduling")
        .build();
    add_row(&sched_group, "Nice", &format::format_nice(item.property::<i64>("nice")));
    add_row(&sched_group, "Priority", &item.property::<i64>("priority").to_string());
    add_row(&sched_group, "CPU Usage", &format::format_percent(item.property::<f64>("cpu-percent")));
    add_row(&sched_group, "CPU Time", &format::format_cpu_time(item.property::<u64>("cpu-time")));
    vbox.append(&sched_group);

    // Memory group
    let mem_group = adw::PreferencesGroup::builder()
        .title("Memory")
        .build();
    add_row(&mem_group, "Virtual Memory", &format::format_bytes_iec(item.property::<u64>("virtual-memory")));
    add_row(&mem_group, "Resident Memory", &format::format_bytes_iec(item.property::<u64>("resident-memory")));
    add_row(&mem_group, "Writable Memory", &format::format_bytes_iec(item.property::<u64>("writable-memory")));
    add_row(&mem_group, "Shared Memory", &format::format_bytes_iec(item.property::<u64>("shared-memory")));
    vbox.append(&mem_group);

    // I/O group
    let io_group = adw::PreferencesGroup::builder()
        .title("I/O")
        .build();
    add_row(&io_group, "Disk Read Total", &format::format_bytes_iec(item.property::<u64>("disk-read-total")));
    add_row(&io_group, "Disk Write Total", &format::format_bytes_iec(item.property::<u64>("disk-write-total")));
    add_row(&io_group, "Disk Read Rate", &format::format_bytes_rate(item.property::<f64>("disk-read-rate")));
    add_row(&io_group, "Disk Write Rate", &format::format_bytes_rate(item.property::<f64>("disk-write-rate")));
    vbox.append(&io_group);

    // System group
    let sys_group = adw::PreferencesGroup::builder()
        .title("System")
        .build();
    add_row(&sys_group, "Waiting Channel", &item.property::<String>("wchan"));
    add_row(&sys_group, "Control Group", &item.property::<String>("cgroup"));
    add_row(&sys_group, "Unit", &item.property::<String>("unit-name"));
    add_row(&sys_group, "Security Context", &item.property::<String>("security-context"));
    vbox.append(&sys_group);

    clamp.set_child(Some(&vbox));
    scrolled.set_child(Some(&clamp));
    toolbar_view.set_content(Some(&scrolled));
    dialog.set_child(Some(&toolbar_view));

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
}

fn add_row(group: &adw::PreferencesGroup, title: &str, value: &str) {
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(value)
        .subtitle_selectable(true)
        .build();
    group.add(&row);
}

use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::collector::system_info::SystemInfo;
use crate::util::format;

/// Build the System information tab.
pub fn build_system_tab() -> gtk::ScrolledWindow {
    let info = SystemInfo::collect();

    let clamp = adw::Clamp::builder()
        .maximum_size(800)
        .margin_top(24)
        .margin_bottom(24)
        .margin_start(12)
        .margin_end(12)
        .build();

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(24)
        .build();

    // Hostname heading
    let hostname_label = gtk::Label::builder()
        .label(&info.hostname)
        .css_classes(["title-1"])
        .halign(gtk::Align::Start)
        .build();
    hostname_label.set_accessible_role(gtk::AccessibleRole::Heading);
    vbox.append(&hostname_label);

    // System info group
    let system_group = adw::PreferencesGroup::builder()
        .title("System")
        .build();

    add_row(&system_group, "Operating System", &format!("{} {}", info.os_name, info.os_version));
    add_row(&system_group, "Kernel Version", &info.kernel_version);
    vbox.append(&system_group);

    // Hardware group
    let hw_group = adw::PreferencesGroup::builder()
        .title("Hardware")
        .build();

    add_row(
        &hw_group,
        "Processor",
        &format!("{} ({} cores)", info.cpu_model, info.cpu_cores),
    );
    add_row(&hw_group, "Memory", &format::format_bytes_iec(info.total_ram));

    for (i, gpu) in info.gpu_info.iter().enumerate() {
        let label = if info.gpu_info.len() > 1 {
            format!("GPU {}", i)
        } else {
            "Graphics".to_string()
        };
        add_row(&hw_group, &label, gpu);
    }

    vbox.append(&hw_group);

    // Disk group (will be populated later when filesystem data arrives)
    let disk_group = adw::PreferencesGroup::builder()
        .title("Storage")
        .build();
    let disk_row = adw::ActionRow::builder()
        .title("Total Disk Space")
        .subtitle("Calculating...")
        .build();
    disk_group.add(&disk_row);
    vbox.append(&disk_group);

    clamp.set_child(Some(&vbox));

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    scrolled.set_child(Some(&clamp));

    // Store the disk row for later update
    unsafe {
        scrolled.set_data("disk-row", disk_row);
    }

    scrolled
}

/// Update the disk space display when filesystem data is available.
pub fn update_disk_space(tab: &gtk::ScrolledWindow, filesystems: &[crate::collector::filesystem::FilesystemInfo]) {
    let disk_row: Option<adw::ActionRow> = unsafe { tab.data::<adw::ActionRow>("disk-row").map(|p| p.as_ref().clone()) };
    if let Some(row) = disk_row {
        let total: u64 = filesystems.iter().map(|f| f.total).sum();
        let used: u64 = filesystems.iter().map(|f| f.used).sum();
        let avail: u64 = filesystems.iter().map(|f| f.available).sum();
        row.set_subtitle(&format!(
            "{} total, {} used, {} available",
            format::format_bytes_iec(total),
            format::format_bytes_iec(used),
            format::format_bytes_iec(avail),
        ));
    }
}

fn add_row(group: &adw::PreferencesGroup, title: &str, value: &str) {
    let row = adw::ActionRow::builder()
        .title(title)
        .subtitle(value)
        .subtitle_selectable(true)
        .build();
    group.add(&row);
}

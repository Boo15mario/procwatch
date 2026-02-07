use gtk4 as gtk;
use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::fs;

use crate::accessibility;

/// Show the search open files dialog (searches across all processes).
pub fn show(window: &adw::ApplicationWindow) {
    let dialog = adw::Dialog::builder()
        .title("Search Open Files")
        .content_width(700)
        .content_height(500)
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

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .margin_start(12)
        .margin_end(12)
        .margin_top(8)
        .build();

    // Search entry
    let search_entry = gtk::SearchEntry::builder()
        .placeholder_text("File path pattern (regex)")
        .build();
    search_entry.update_property(&[gtk::accessible::Property::Label("Search file path pattern")]);
    vbox.append(&search_entry);

    // Results
    let result_label = gtk::Label::builder()
        .label("Enter a pattern and press Enter to search")
        .halign(gtk::Align::Start)
        .build();
    vbox.append(&result_label);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .build();

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    scrolled.set_child(Some(&list_box));
    vbox.append(&scrolled);

    let list_box_clone = list_box.clone();
    let result_label_clone = result_label.clone();
    let dialog_ref = dialog.clone();
    search_entry.connect_activate(move |entry| {
        let pattern = entry.text().to_string();
        if pattern.is_empty() {
            return;
        }

        // Clear previous results
        while let Some(child) = list_box_clone.first_child() {
            list_box_clone.remove(&child);
        }

        let re = match regex::Regex::new(&pattern) {
            Ok(r) => r,
            Err(e) => {
                result_label_clone.set_label(&format!("Invalid regex: {}", e));
                return;
            }
        };

        let results = search_open_files(&re);
        let count = results.len();
        result_label_clone.set_label(&format!("{} matches found", count));
        accessibility::announce(
            dialog_ref.upcast_ref::<gtk::Widget>(),
            &format!("{} matches found", count),
        );

        for (pid, name, fd, target) in &results {
            let row = adw::ActionRow::builder()
                .title(&format!("{} (PID {}), fd {}", name, pid, fd))
                .subtitle(target)
                .subtitle_selectable(true)
                .build();
            list_box_clone.append(&row);
        }
    });

    toolbar_view.set_content(Some(&vbox));
    dialog.set_child(Some(&toolbar_view));

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
    search_entry.grab_focus();
}

fn search_open_files(pattern: &regex::Regex) -> Vec<(i32, String, String, String)> {
    let mut results = Vec::new();

    let proc_dir = match fs::read_dir("/proc") {
        Ok(d) => d,
        Err(_) => return results,
    };

    for entry in proc_dir.flatten() {
        let name = entry.file_name();
        let pid_str = name.to_string_lossy().to_string();
        let pid: i32 = match pid_str.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };

        // Get process name
        let comm = fs::read_to_string(format!("/proc/{}/comm", pid))
            .unwrap_or_default()
            .trim()
            .to_string();

        let fd_dir = format!("/proc/{}/fd", pid);
        if let Ok(fds) = fs::read_dir(&fd_dir) {
            for fd_entry in fds.flatten() {
                let fd_name = fd_entry.file_name().to_string_lossy().to_string();
                if let Ok(target) = fs::read_link(fd_entry.path()) {
                    let target_str = target.to_string_lossy().to_string();
                    if pattern.is_match(&target_str) {
                        results.push((pid, comm.clone(), fd_name, target_str));
                    }
                }
            }
        }
    }

    results.sort_by_key(|(pid, _, _, _)| *pid);
    results
}

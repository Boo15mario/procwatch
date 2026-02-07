use gtk4 as gtk;
use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::fs;

/// Show open files for a process.
pub fn show(window: &adw::ApplicationWindow, pid: i32) {
    let dialog = adw::Dialog::builder()
        .title(&format!("Open Files - PID {}", pid))
        .content_width(600)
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
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();

    let list_box = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["boxed-list"])
        .build();
    list_box.update_property(&[gtk::accessible::Property::Label("Open file descriptors")]);

    let files = read_open_files(pid);
    if files.is_empty() {
        let row = adw::ActionRow::builder()
            .title("No open files found or permission denied")
            .build();
        list_box.append(&row);
    } else {
        for (fd, target) in &files {
            let row = adw::ActionRow::builder()
                .title(&format!("fd {}", fd))
                .subtitle(target)
                .subtitle_selectable(true)
                .build();
            list_box.append(&row);
        }
    }

    scrolled.set_child(Some(&list_box));
    toolbar_view.set_content(Some(&scrolled));
    dialog.set_child(Some(&toolbar_view));

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
}

fn read_open_files(pid: i32) -> Vec<(String, String)> {
    let fd_dir = format!("/proc/{}/fd", pid);
    let mut files = Vec::new();

    if let Ok(entries) = fs::read_dir(&fd_dir) {
        for entry in entries.flatten() {
            let fd_name = entry.file_name().to_string_lossy().to_string();
            let target = fs::read_link(entry.path())
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| "???".to_string());
            files.push((fd_name, target));
        }
    }

    files.sort_by(|a, b| {
        a.0.parse::<u32>()
            .unwrap_or(0)
            .cmp(&b.0.parse::<u32>().unwrap_or(0))
    });
    files
}

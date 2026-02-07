use gtk4 as gtk;
use gtk4::gdk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::fs;

/// Show memory maps for a process.
pub fn show(window: &adw::ApplicationWindow, pid: i32) {
    let dialog = adw::Dialog::builder()
        .title(&format!("Memory Maps - PID {}", pid))
        .content_width(700)
        .content_height(500)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    toolbar_view.add_top_bar(&header);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();

    let text = read_memory_maps(pid);
    let buffer = gtk::TextBuffer::builder().text(&text).build();
    let text_view = gtk::TextView::builder()
        .buffer(&buffer)
        .editable(false)
        .monospace(true)
        .top_margin(8)
        .bottom_margin(8)
        .left_margin(8)
        .right_margin(8)
        .build();
    text_view.update_property(&[gtk::accessible::Property::Label("Memory maps")]);

    scrolled.set_child(Some(&text_view));
    toolbar_view.set_content(Some(&scrolled));
    dialog.set_child(Some(&toolbar_view));

    // Ensure Escape closes the dialog even if a child widget captures it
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

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
}

fn read_memory_maps(pid: i32) -> String {
    match fs::read_to_string(format!("/proc/{}/maps", pid)) {
        Ok(content) => {
            if content.is_empty() {
                "No memory maps available.".to_string()
            } else {
                content
            }
        }
        Err(e) => format!("Could not read memory maps: {}", e),
    }
}

use gtk4 as gtk;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use nix::sys::signal::Signal;

use crate::accessibility;
use crate::model::process_item::ProcessItem;
use crate::util::signal_send;

/// A selected process, identified by PID + start time so a reused
/// PID is never acted on by mistake (Hermes #12). The start time is
/// captured at selection time and revalidated immediately before
/// any signal/renice is sent (see util::signal_send).
#[derive(Clone, Copy)]
struct ProcessTarget {
    pid: i32,
    start_time: u64,
}

/// Send a signal to the selected process(es).
pub fn send_signal_to_selected(
    window: &adw::ApplicationWindow,
    selection: &gtk::MultiSelection,
    signal: Signal,
    confirm: bool,
    signal_name: &str,
) {
    let targets = get_selected_targets(selection);
    if targets.is_empty() {
        accessibility::announce(window.upcast_ref::<gtk::Widget>(), "No process selected");
        return;
    }

    if confirm {
        show_confirm_dialog(window, &targets, signal, signal_name);
    } else {
        do_send_signals(window, &targets, signal, signal_name);
    }
}

fn get_selected_targets(selection: &gtk::MultiSelection) -> Vec<ProcessTarget> {
    let bitset = selection.selection();
    let mut targets = Vec::new();
    let size = bitset.size();
    for i in 0..size {
        let val = bitset.nth(i as u32);
        if val == u32::MAX {
            break;
        }
        if let Some(item) = selection.model().and_then(|m| m.item(val)) {
            if let Some(proc_item) = item.downcast_ref::<ProcessItem>() {
                targets.push(ProcessTarget {
                    pid: proc_item.pid(),
                    start_time: proc_item.start_time(),
                });
            }
        }
    }
    targets
}

fn show_confirm_dialog(
    window: &adw::ApplicationWindow,
    targets: &[ProcessTarget],
    signal: Signal,
    signal_name: &str,
) {
    let msg = if targets.len() == 1 {
        format!("{} process {}?", signal_name, targets[0].pid)
    } else {
        format!("{} {} processes?", signal_name, targets.len())
    };

    let dialog = adw::AlertDialog::builder()
        .heading(&format!("{} Process", signal_name))
        .body(&msg)
        .build();

    dialog.add_response("cancel", "Cancel");
    dialog.add_response("confirm", signal_name);
    dialog.set_response_appearance("confirm", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");

    let targets = targets.to_vec();
    let sig_name = signal_name.to_string();
    let win = window.clone();
    dialog.connect_response(None, move |_, response| {
        if response == "confirm" {
            do_send_signals(&win, &targets, signal, &sig_name);
        }
    });

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
}

fn do_send_signals(
    window: &adw::ApplicationWindow,
    targets: &[ProcessTarget],
    signal: Signal,
    signal_name: &str,
) {
    let mut success = 0;
    let mut errors = Vec::new();

    for target in targets {
        let pid = target.pid;
        match signal_send::send_signal(pid, target.start_time, signal) {
            signal_send::SignalResult::Ok => success += 1,
            signal_send::SignalResult::PermissionDenied(p) => {
                errors.push(format!("Permission denied for PID {}", p));
            }
            signal_send::SignalResult::ProcessNotFound => {
                errors.push(format!("PID {} not found", pid));
            }
            signal_send::SignalResult::IdentityChanged(p) => {
                errors.push(format!(
                    "PID {} is now a different process (the selected one exited); skipped",
                    p
                ));
            }
            signal_send::SignalResult::Error(e) => {
                errors.push(format!("PID {}: {}", pid, e));
            }
        }
    }

    let msg = if errors.is_empty() {
        format!("{} sent to {} process(es)", signal_name, success)
    } else {
        format!("{} sent to {}; errors: {}", signal_name, success, errors.join(", "))
    };
    accessibility::announce(window.upcast_ref::<gtk::Widget>(), &msg);
}

/// Show the change priority dialog.
pub fn show_priority_dialog(
    window: &adw::ApplicationWindow,
    selection: &gtk::MultiSelection,
) {
    let targets = get_selected_targets(selection);
    if targets.is_empty() {
        accessibility::announce(window.upcast_ref::<gtk::Widget>(), "No process selected");
        return;
    }

    let dialog = adw::AlertDialog::builder()
        .heading("Change Priority")
        .body(&format!("Set nice value for {} process(es)", targets.len()))
        .build();

    let spin = gtk::SpinButton::with_range(-20.0, 19.0, 1.0);
    spin.set_value(0.0);
    spin.set_accessible_role(gtk::AccessibleRole::SpinButton);
    spin.update_property(&[gtk::accessible::Property::Label("Nice value")]);

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .margin_start(12)
        .margin_end(12)
        .build();

    let label = gtk::Label::builder()
        .label("Nice value (-20 = highest priority, 19 = lowest):")
        .halign(gtk::Align::Start)
        .build();
    label.set_mnemonic_widget(Some(&spin));

    vbox.append(&label);
    vbox.append(&spin);

    // Preset buttons
    let presets = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .halign(gtk::Align::Center)
        .build();

    for (label_text, val) in [("Very High", -20), ("High", -5), ("Normal", 0), ("Low", 5), ("Very Low", 19)] {
        let btn = gtk::Button::with_label(label_text);
        let spin_clone = spin.clone();
        btn.connect_clicked(move |_| {
            spin_clone.set_value(val as f64);
        });
        presets.append(&btn);
    }
    vbox.append(&presets);

    dialog.set_extra_child(Some(&vbox));

    dialog.add_response("cancel", "Cancel");
    dialog.add_response("apply", "Apply");
    dialog.set_response_appearance("apply", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("apply"));
    dialog.set_close_response("cancel");

    let win = window.clone();
    dialog.connect_response(None, move |_, response| {
        if response == "apply" {
            let nice = spin.value() as i32;
            let mut ok = 0;
            let mut skipped = 0;
            for target in &targets {
                match signal_send::set_priority(target.pid, target.start_time, nice) {
                    signal_send::SignalResult::Ok => ok += 1,
                    signal_send::SignalResult::IdentityChanged(_)
                    | signal_send::SignalResult::ProcessNotFound => skipped += 1,
                    _ => {}
                }
            }
            let msg = if skipped > 0 {
                format!(
                    "Priority changed for {} process(es); {} skipped because the selected process had exited or its PID was reused",
                    ok, skipped
                )
            } else {
                format!("Priority changed for {} process(es)", ok)
            };
            accessibility::announce(win.upcast_ref::<gtk::Widget>(), &msg);
        }
    });

    AdwDialogExt::present(&dialog, Some(window.upcast_ref::<gtk::Widget>()));
}

/// Build a context menu for process actions.
pub fn build_context_menu() -> gtk::gio::Menu {
    let menu = gtk::gio::Menu::new();

    let signal_section = gtk::gio::Menu::new();
    signal_section.append(Some("_Stop"), Some("win.stop-process"));
    signal_section.append(Some("_Continue"), Some("win.continue-process"));
    signal_section.append(Some("_End"), Some("win.end-process"));
    signal_section.append(Some("_Kill"), Some("win.kill-process"));
    menu.append_section(None, &signal_section);

    let info_section = gtk::gio::Menu::new();
    info_section.append(Some("_Memory Maps"), Some("win.memory-maps"));
    info_section.append(Some("Open _Files"), Some("win.open-files"));
    info_section.append(Some("P_roperties"), Some("win.process-properties"));
    menu.append_section(None, &info_section);

    let prio_section = gtk::gio::Menu::new();
    prio_section.append(Some("Change _Priority..."), Some("win.change-priority"));
    menu.append_section(None, &prio_section);

    menu
}

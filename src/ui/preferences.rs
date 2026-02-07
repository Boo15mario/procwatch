use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::glib;
use libadwaita as adw;
use libadwaita::prelude::*;

use crate::config;
use crate::ui::process_tab::column_setup;

/// Show the preferences window.
pub fn show(window: &adw::ApplicationWindow) {
    let prefs = adw::PreferencesWindow::builder()
        .title("Preferences")
        .transient_for(window)
        .modal(true)
        .build();

    // Update intervals page
    let intervals_page = adw::PreferencesPage::builder()
        .title("General")
        .icon_name("preferences-system-symbolic")
        .build();

    let interval_group = adw::PreferencesGroup::builder()
        .title("Update Intervals")
        .description("How frequently data is refreshed (in milliseconds)")
        .build();

    let process_spin = create_spin_row("Process List", 500, 10000,
        config::with_config(|c| c.process_update_interval()) as f64);
    interval_group.add(&process_spin);

    let resource_spin = create_spin_row("Resource Graphs", 250, 5000,
        config::with_config(|c| c.resource_update_interval()) as f64);
    interval_group.add(&resource_spin);

    let fs_spin = create_spin_row("File Systems", 5000, 60000,
        config::with_config(|c| c.filesystem_update_interval()) as f64);
    interval_group.add(&fs_spin);

    intervals_page.add(&interval_group);

    // Behavior group
    let behavior_group = adw::PreferencesGroup::builder()
        .title("Behavior")
        .build();

    let confirm_end = adw::SwitchRow::builder()
        .title("Confirm before ending a process")
        .active(config::with_config(|c| c.confirm_end_process()))
        .build();
    behavior_group.add(&confirm_end);

    let confirm_kill = adw::SwitchRow::builder()
        .title("Confirm before killing a process")
        .active(config::with_config(|c| c.confirm_kill_process()))
        .build();
    behavior_group.add(&confirm_kill);

    let net_bits = adw::SwitchRow::builder()
        .title("Show network speed in bits per second")
        .active(config::with_config(|c| c.network_in_bits()))
        .build();
    behavior_group.add(&net_bits);

    let show_pseudo = adw::SwitchRow::builder()
        .title("Show pseudo-filesystems")
        .active(config::with_config(|c| c.show_pseudo_filesystems()))
        .build();
    behavior_group.add(&show_pseudo);

    intervals_page.add(&behavior_group);
    prefs.add(&intervals_page);

    // Columns page
    let columns_page = adw::PreferencesPage::builder()
        .title("Columns")
        .icon_name("view-column-symbolic")
        .build();

    let col_group = adw::PreferencesGroup::builder()
        .title("Visible Process Columns")
        .description("Select which columns to show in the process list")
        .build();

    let visible = config::with_config(|c| c.visible_columns());
    let all_cols = column_setup::all_columns();
    let column_switches: Vec<(String, adw::SwitchRow)> = all_cols
        .iter()
        .map(|col| {
            let switch = adw::SwitchRow::builder()
                .title(col.title)
                .active(visible.contains(&col.id.to_string()))
                .build();
            col_group.add(&switch);
            (col.id.to_string(), switch)
        })
        .collect();

    columns_page.add(&col_group);
    prefs.add(&columns_page);

    // Graph colors page
    let colors_page = adw::PreferencesPage::builder()
        .title("Colors")
        .icon_name("preferences-color-symbolic")
        .build();

    let color_group = adw::PreferencesGroup::builder()
        .title("Graph Colors")
        .build();

    let cpu_color_row = create_color_row("CPU", &config::with_config(|c| c.cpu_color()));
    color_group.add(&cpu_color_row.row);

    let mem_color_row = create_color_row("Memory", &config::with_config(|c| c.memory_color()));
    color_group.add(&mem_color_row.row);

    let swap_color_row = create_color_row("Swap", &config::with_config(|c| c.swap_color()));
    color_group.add(&swap_color_row.row);

    let rx_color_row = create_color_row("Network Receive", &config::with_config(|c| c.network_rx_color()));
    color_group.add(&rx_color_row.row);

    let tx_color_row = create_color_row("Network Send", &config::with_config(|c| c.network_tx_color()));
    color_group.add(&tx_color_row.row);

    colors_page.add(&color_group);
    prefs.add(&colors_page);

    // Save on close
    let column_switches_clone = column_switches;
    prefs.connect_close_request(move |_| {
        config::with_config(|c| {
            let _ = c.settings().set_int("process-update-interval", process_spin.value() as i32);
            let _ = c.settings().set_int("resource-update-interval", resource_spin.value() as i32);
            let _ = c.settings().set_int("filesystem-update-interval", fs_spin.value() as i32);
            let _ = c.settings().set_boolean("confirm-end-process", confirm_end.is_active());
            let _ = c.settings().set_boolean("confirm-kill-process", confirm_kill.is_active());
            let _ = c.settings().set_boolean("network-in-bits", net_bits.is_active());
            let _ = c.settings().set_boolean("show-pseudo-filesystems", show_pseudo.is_active());

            // Save visible columns
            let visible: Vec<&str> = column_switches_clone
                .iter()
                .filter(|(_, sw)| sw.is_active())
                .map(|(id, _)| id.as_str())
                .collect();
            c.set_visible_columns(&visible);

            // Save colors
            let _ = c.settings().set_string("cpu-color", &get_color_hex(&cpu_color_row.button));
            let _ = c.settings().set_string("memory-color", &get_color_hex(&mem_color_row.button));
            let _ = c.settings().set_string("swap-color", &get_color_hex(&swap_color_row.button));
            let _ = c.settings().set_string("network-rx-color", &get_color_hex(&rx_color_row.button));
            let _ = c.settings().set_string("network-tx-color", &get_color_hex(&tx_color_row.button));
        });
        glib::Propagation::Proceed
    });

    prefs.present();
}

fn create_spin_row(title: &str, min: i32, max: i32, value: f64) -> adw::SpinRow {
    let adj = gtk::Adjustment::new(value, min as f64, max as f64, 100.0, 1000.0, 0.0);
    adw::SpinRow::builder()
        .title(title)
        .adjustment(&adj)
        .build()
}

#[allow(deprecated)]
struct ColorRow {
    row: adw::ActionRow,
    button: gtk::ColorButton,
}

#[allow(deprecated)]
fn create_color_row(title: &str, hex: &str) -> ColorRow {
    let rgba = parse_hex_to_rgba(hex);
    let button = gtk::ColorButton::builder()
        .rgba(&rgba)
        .title(title)
        .build();

    let row = adw::ActionRow::builder()
        .title(title)
        .build();
    row.add_suffix(&button);
    row.set_activatable_widget(Some(&button));

    ColorRow { row, button }
}

fn parse_hex_to_rgba(hex: &str) -> gtk::gdk::RGBA {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 {
        return gtk::gdk::RGBA::new(0.5, 0.5, 0.5, 1.0);
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(128) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(128) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(128) as f32 / 255.0;
    gtk::gdk::RGBA::new(r, g, b, 1.0)
}

#[allow(deprecated)]
fn get_color_hex(button: &gtk::ColorButton) -> String {
    let rgba = button.rgba();
    format!(
        "#{:02x}{:02x}{:02x}",
        (rgba.red() * 255.0) as u8,
        (rgba.green() * 255.0) as u8,
        (rgba.blue() * 255.0) as u8,
    )
}

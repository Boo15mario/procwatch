pub mod graph_widget;
pub mod cpu_graph;
pub mod memory_graph;
pub mod network_graph;

use gtk4 as gtk;
use gtk4::prelude::*;

use std::cell::RefCell;
use std::rc::Rc;

use crate::collector::SystemSnapshot;
use crate::collector::system_info::SystemInfo;
use crate::config;
use crate::model::cpu_history::CpuHistory;
use crate::model::memory_history::MemoryHistory;
use crate::model::network_history::NetworkHistory;

const HISTORY_CAPACITY: usize = 60;

/// State for the resources tab.
pub struct ResourcesTabState {
    pub cpu_area: gtk::DrawingArea,
    pub mem_area: gtk::DrawingArea,
    pub net_area: gtk::DrawingArea,
    pub cpu_label: gtk::Label,
    pub mem_label: gtk::Label,
    pub net_label: gtk::Label,
    pub cpu_history: Rc<RefCell<CpuHistory>>,
    pub mem_history: Rc<RefCell<MemoryHistory>>,
    pub net_history: Rc<RefCell<NetworkHistory>>,
}

/// Build the resources tab.
pub fn build_resources_tab() -> (gtk::ScrolledWindow, ResourcesTabState) {
    let system_info = SystemInfo::collect();
    let num_cores = system_info.cpu_cores;

    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .margin_start(12)
        .margin_end(12)
        .margin_top(12)
        .margin_bottom(12)
        .build();

    // CPU graph
    let cpu_area = gtk::DrawingArea::builder()
        .height_request(200)
        .focusable(true)
        .accessible_role(gtk::AccessibleRole::Img)
        .build();
    cpu_area.update_property(&[gtk::accessible::Property::Label("CPU usage graph: waiting for data")]);

    let cpu_label = gtk::Label::builder()
        .label("CPU: waiting for data")
        .halign(gtk::Align::Start)
        .wrap(true)
        .selectable(true)
        .css_classes(["caption"])
        .margin_start(6)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    let cpu_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    cpu_box.append(&cpu_area);
    cpu_box.append(&cpu_label);

    let cpu_frame = gtk::Frame::builder()
        .label("CPU History")
        .child(&cpu_box)
        .build();
    vbox.append(&cpu_frame);

    // Memory graph
    let mem_area = gtk::DrawingArea::builder()
        .height_request(200)
        .focusable(true)
        .accessible_role(gtk::AccessibleRole::Img)
        .build();
    mem_area.update_property(&[gtk::accessible::Property::Label("Memory usage graph: waiting for data")]);

    let mem_label = gtk::Label::builder()
        .label("Memory: waiting for data")
        .halign(gtk::Align::Start)
        .wrap(true)
        .selectable(true)
        .css_classes(["caption"])
        .margin_start(6)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    let mem_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    mem_box.append(&mem_area);
    mem_box.append(&mem_label);

    let mem_frame = gtk::Frame::builder()
        .label("Memory and Swap History")
        .child(&mem_box)
        .build();
    vbox.append(&mem_frame);

    // Network graph
    let net_area = gtk::DrawingArea::builder()
        .height_request(200)
        .focusable(true)
        .accessible_role(gtk::AccessibleRole::Img)
        .build();
    net_area.update_property(&[gtk::accessible::Property::Label("Network usage graph: waiting for data")]);

    let net_label = gtk::Label::builder()
        .label("Network: waiting for data")
        .halign(gtk::Align::Start)
        .wrap(true)
        .selectable(true)
        .css_classes(["caption"])
        .margin_start(6)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    let net_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    net_box.append(&net_area);
    net_box.append(&net_label);

    let net_frame = gtk::Frame::builder()
        .label("Network History")
        .child(&net_box)
        .build();
    vbox.append(&net_frame);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .build();
    scrolled.set_child(Some(&vbox));

    let state = ResourcesTabState {
        cpu_area,
        mem_area,
        net_area,
        cpu_label,
        mem_label,
        net_label,
        cpu_history: Rc::new(RefCell::new(CpuHistory::new(HISTORY_CAPACITY, num_cores))),
        mem_history: Rc::new(RefCell::new(MemoryHistory::new(HISTORY_CAPACITY))),
        net_history: Rc::new(RefCell::new(NetworkHistory::new(HISTORY_CAPACITY))),
    };

    (scrolled, state)
}

/// Update all resource graphs with new data.
pub fn update_resources(state: &ResourcesTabState, snapshot: &SystemSnapshot) {
    // Update CPU history
    {
        let mut hist = state.cpu_history.borrow_mut();
        hist.push(snapshot.cpu_usage.total, &snapshot.cpu_usage.per_core);
        cpu_graph::update(&state.cpu_area, &hist);

        let mut parts = vec![format!(
            "CPU Total: {}",
            crate::util::format::format_percent(hist.latest_total())
        )];
        for (i, core_data) in hist.per_core.iter().enumerate() {
            let latest = core_data.last().copied().unwrap_or(0.0);
            parts.push(format!(
                "Core {}: {}",
                i,
                crate::util::format::format_percent(latest)
            ));
        }
        state.cpu_label.set_label(&parts.join(", "));
    }

    // Update memory history
    {
        let mut hist = state.mem_history.borrow_mut();
        hist.push(
            snapshot.memory.used_percent(),
            snapshot.memory.swap_percent(),
        );
        let mem_color = graph_widget::parse_color(&config::with_config(|c| c.memory_color()));
        let swap_color = graph_widget::parse_color(&config::with_config(|c| c.swap_color()));
        memory_graph::update(&state.mem_area, &hist, &snapshot.memory, mem_color, swap_color);

        let mut text = format!(
            "Memory: {} used of {} ({})",
            crate::util::format::format_bytes_iec(snapshot.memory.used),
            crate::util::format::format_bytes_iec(snapshot.memory.total),
            crate::util::format::format_percent(snapshot.memory.used_percent()),
        );
        if snapshot.memory.swap_total > 0 {
            text.push_str(&format!(
                ", Swap: {} used of {} ({})",
                crate::util::format::format_bytes_iec(snapshot.memory.swap_used),
                crate::util::format::format_bytes_iec(snapshot.memory.swap_total),
                crate::util::format::format_percent(snapshot.memory.swap_percent()),
            ));
        }
        state.mem_label.set_label(&text);
    }

    // Update network history
    {
        let mut hist = state.net_history.borrow_mut();
        hist.push(
            snapshot.network_rate.rx_bytes_per_sec,
            snapshot.network_rate.tx_bytes_per_sec,
        );
        let rx_color = graph_widget::parse_color(&config::with_config(|c| c.network_rx_color()));
        let tx_color = graph_widget::parse_color(&config::with_config(|c| c.network_tx_color()));
        let in_bits = config::with_config(|c| c.network_in_bits());
        network_graph::update(
            &state.net_area,
            &hist,
            &snapshot.network_rate,
            rx_color,
            tx_color,
            in_bits,
        );

        let (rx_text, tx_text) = if in_bits {
            (
                crate::util::format::format_bits_rate(snapshot.network_rate.rx_bytes_per_sec * 8.0),
                crate::util::format::format_bits_rate(snapshot.network_rate.tx_bytes_per_sec * 8.0),
            )
        } else {
            (
                crate::util::format::format_bytes_rate(snapshot.network_rate.rx_bytes_per_sec),
                crate::util::format::format_bytes_rate(snapshot.network_rate.tx_bytes_per_sec),
            )
        };
        state.net_label.set_label(&format!(
            "Receiving: {}, Sending: {}, Total received: {}, Total sent: {}",
            rx_text,
            tx_text,
            crate::util::format::format_bytes_iec(snapshot.network_rate.total_rx),
            crate::util::format::format_bytes_iec(snapshot.network_rate.total_tx),
        ));
    }
}

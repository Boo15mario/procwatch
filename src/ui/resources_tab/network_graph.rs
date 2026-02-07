use gtk4 as gtk;
use gtk4::prelude::*;

use super::graph_widget::{self, GraphConfig, Series};
use crate::collector::network::NetworkRate;
use crate::model::network_history::NetworkHistory;
use crate::util::format;

/// Update the network graph drawing area.
pub fn update(
    area: &gtk::DrawingArea,
    history: &NetworkHistory,
    current: &NetworkRate,
    rx_color: (f64, f64, f64),
    tx_color: (f64, f64, f64),
    in_bits: bool,
) {
    let (rx_label, tx_label) = if in_bits {
        (
            format!(
                "Receiving: {}",
                format::format_bits_rate(current.rx_bytes_per_sec * 8.0)
            ),
            format!(
                "Sending: {}",
                format::format_bits_rate(current.tx_bytes_per_sec * 8.0)
            ),
        )
    } else {
        (
            format!(
                "Receiving: {}",
                format::format_bytes_rate(current.rx_bytes_per_sec)
            ),
            format!(
                "Sending: {}",
                format::format_bytes_rate(current.tx_bytes_per_sec)
            ),
        )
    };

    let series = vec![
        Series {
            label: rx_label.clone(),
            color: rx_color,
            data: history.rx_rates.clone(),
        },
        Series {
            label: tx_label.clone(),
            color: tx_color,
            data: history.tx_rates.clone(),
        },
    ];

    let accessible_text = format!(
        "Network: {}. {}. Total received: {}. Total sent: {}.",
        rx_label,
        tx_label,
        format::format_bytes_iec(current.total_rx),
        format::format_bytes_iec(current.total_tx),
    );

    let max_val = history.peak_rate.max(1024.0);

    let config = GraphConfig {
        title: "Network Usage".to_string(),
        max_value: max_val,
        show_grid: true,
        series,
        accessible_text,
    };

    graph_widget::draw_graph(area, &config);
    area.queue_draw();
}

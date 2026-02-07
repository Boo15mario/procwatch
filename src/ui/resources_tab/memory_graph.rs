use gtk4 as gtk;
use gtk4::prelude::*;

use super::graph_widget::{self, GraphConfig, Series};
use crate::collector::memory::MemoryInfo;
use crate::model::memory_history::MemoryHistory;
use crate::util::format;

/// Update the memory graph drawing area.
pub fn update(
    area: &gtk::DrawingArea,
    history: &MemoryHistory,
    current: &MemoryInfo,
    mem_color: (f64, f64, f64),
    swap_color: (f64, f64, f64),
) {
    let mut series = Vec::new();

    let used_pct = current.used_percent();
    let swap_pct = current.swap_percent();

    series.push(Series {
        label: format!(
            "RAM: {} / {} ({})",
            format::format_bytes_iec(current.used),
            format::format_bytes_iec(current.total),
            format::format_percent(used_pct),
        ),
        color: mem_color,
        data: history.used_percent.clone(),
    });

    if current.swap_total > 0 {
        series.push(Series {
            label: format!(
                "Swap: {} / {} ({})",
                format::format_bytes_iec(current.swap_used),
                format::format_bytes_iec(current.swap_total),
                format::format_percent(swap_pct),
            ),
            color: swap_color,
            data: history.swap_percent.clone(),
        });
    }

    let accessible_text = format!(
        "Memory: {} used of {} ({}).{}",
        format::format_bytes_iec(current.used),
        format::format_bytes_iec(current.total),
        format::format_percent(used_pct),
        if current.swap_total > 0 {
            format!(
                " Swap: {} used of {} ({}).",
                format::format_bytes_iec(current.swap_used),
                format::format_bytes_iec(current.swap_total),
                format::format_percent(swap_pct),
            )
        } else {
            String::new()
        }
    );

    let config = GraphConfig {
        title: "Memory and Swap Usage".to_string(),
        max_value: 100.0,
        show_grid: true,
        series,
        accessible_text,
    };

    graph_widget::draw_graph(area, &config);
    area.queue_draw();
}

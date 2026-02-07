use gtk4 as gtk;
use gtk4::prelude::*;

use super::graph_widget::{self, GraphConfig, Series};
use crate::model::cpu_history::CpuHistory;
use crate::util::format;

/// Distinct colors for up to 32 CPU cores.
const CORE_COLORS: &[(f64, f64, f64)] = &[
    (0.29, 0.56, 0.85), // Blue
    (0.20, 0.82, 0.20), // Green
    (0.96, 0.47, 0.00), // Orange
    (0.80, 0.00, 0.00), // Red
    (0.58, 0.40, 0.74), // Purple
    (0.00, 0.74, 0.74), // Cyan
    (0.90, 0.90, 0.00), // Yellow
    (0.85, 0.44, 0.84), // Pink
    (0.55, 0.34, 0.16), // Brown
    (0.40, 0.70, 0.40), // Lime
    (0.70, 0.70, 0.90), // Lavender
    (0.90, 0.65, 0.40), // Peach
    (0.40, 0.80, 0.70), // Teal
    (0.90, 0.40, 0.50), // Coral
    (0.60, 0.80, 0.20), // Chartreuse
    (0.50, 0.50, 0.80), // Slate blue
];

/// Update the CPU graph drawing area.
pub fn update(area: &gtk::DrawingArea, history: &CpuHistory) {
    let mut series = Vec::new();

    // Total CPU line
    series.push(Series {
        label: format!(
            "Total: {}",
            format::format_percent(history.latest_total())
        ),
        color: (1.0, 1.0, 1.0),
        data: history.total.clone(),
    });

    // Per-core lines
    for (i, core_data) in history.per_core.iter().enumerate() {
        let color = CORE_COLORS[i % CORE_COLORS.len()];
        let latest = core_data.last().copied().unwrap_or(0.0);
        series.push(Series {
            label: format!("Core {}: {}", i, format::format_percent(latest)),
            color,
            data: core_data.clone(),
        });
    }

    // Build accessible text
    let mut accessible_parts = vec![format!(
        "CPU Total: {}",
        format::format_percent(history.latest_total())
    )];
    for (i, core_data) in history.per_core.iter().enumerate() {
        let latest = core_data.last().copied().unwrap_or(0.0);
        accessible_parts.push(format!("Core {}: {}", i, format::format_percent(latest)));
    }

    let config = GraphConfig {
        title: "CPU Usage".to_string(),
        max_value: 100.0,
        show_grid: true,
        series,
        accessible_text: accessible_parts.join(". "),
    };

    graph_widget::draw_graph(area, &config);
    area.queue_draw();

    // Announce if CPU > 90%
    if history.latest_total() > 90.0 {
        crate::accessibility::announce(
            area,
            &format!("Warning: CPU usage at {}", format::format_percent(history.latest_total())),
        );
    }
}

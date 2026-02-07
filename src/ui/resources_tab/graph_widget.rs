use gtk4 as gtk;
use gtk4::prelude::*;

use crate::accessibility;

/// Configuration for a data series in the graph.
#[derive(Clone)]
pub struct Series {
    pub label: String,
    pub color: (f64, f64, f64),
    pub data: Vec<f64>,
}

/// Configuration for the graph widget.
pub struct GraphConfig {
    pub title: String,
    pub max_value: f64,
    pub show_grid: bool,
    pub series: Vec<Series>,
    pub accessible_text: String,
}

/// Draw a graph onto a DrawingArea.
pub fn draw_graph(area: &gtk::DrawingArea, config: &GraphConfig) {
    let title = config.title.clone();
    let max_val = config.max_value;
    let show_grid = config.show_grid;
    let series = config.series.clone();

    area.set_draw_func(move |_, cr, width, height| {
        let w = width as f64;
        let h = height as f64;
        let padding_top = 30.0;
        let padding_bottom = 25.0;
        let padding_left = 50.0;
        let padding_right = 15.0;

        let graph_w = w - padding_left - padding_right;
        let graph_h = h - padding_top - padding_bottom;

        if graph_w <= 0.0 || graph_h <= 0.0 {
            return;
        }

        // Background
        cr.set_source_rgb(0.15, 0.15, 0.18);
        let _ = cr.paint();

        // Graph area background
        cr.set_source_rgb(0.1, 0.1, 0.13);
        cr.rectangle(padding_left, padding_top, graph_w, graph_h);
        let _ = cr.fill();

        // Title
        cr.set_source_rgb(0.9, 0.9, 0.9);
        cr.set_font_size(13.0);
        cr.move_to(padding_left, 18.0);
        let _ = cr.show_text(&title);

        // Grid lines
        if show_grid {
            cr.set_source_rgba(0.3, 0.3, 0.35, 0.5);
            cr.set_line_width(0.5);
            for i in 1..4 {
                let y = padding_top + graph_h * (i as f64 / 4.0);
                cr.move_to(padding_left, y);
                cr.line_to(padding_left + graph_w, y);
                let _ = cr.stroke();
            }
        }

        // Y-axis labels
        cr.set_source_rgb(0.7, 0.7, 0.7);
        cr.set_font_size(10.0);
        for i in 0..=4 {
            let val = max_val * (1.0 - i as f64 / 4.0);
            let y = padding_top + graph_h * (i as f64 / 4.0);
            let label = if max_val <= 100.0 {
                format!("{:.0}%", val)
            } else {
                crate::util::format::format_bytes_iec(val as u64)
            };
            cr.move_to(5.0, y + 4.0);
            let _ = cr.show_text(&label);
        }

        // Draw each series
        for series in &series {
            if series.data.is_empty() {
                continue;
            }

            let (r, g, b) = series.color;
            cr.set_source_rgb(r, g, b);
            cr.set_line_width(1.5);

            let n = series.data.len();
            let step = if n > 1 { graph_w / (n - 1) as f64 } else { graph_w };

            let points: Vec<(f64, f64)> = series
                .data
                .iter()
                .enumerate()
                .map(|(i, &val)| {
                    let x = padding_left + i as f64 * step;
                    let normalized = (val / max_val).clamp(0.0, 1.0);
                    let y = padding_top + graph_h * (1.0 - normalized);
                    (x, y)
                })
                .collect();

            if let Some(&(x0, y0)) = points.first() {
                cr.move_to(x0, y0);

                for i in 1..points.len() {
                    let (x1, y1) = points[i];
                    if i + 1 < points.len() {
                        let (x_prev, _) = points[i - 1];
                        let cp1x = x_prev + (x1 - x_prev) * 0.5;
                        let cp2x = x1 - (x1 - x_prev) * 0.5;
                        cr.curve_to(cp1x, points[i - 1].1, cp2x, y1, x1, y1);
                    } else {
                        cr.line_to(x1, y1);
                    }
                }
                let _ = cr.stroke();
            }

            // Fill under curve with transparency
            if points.len() >= 2 {
                cr.set_source_rgba(r, g, b, 0.15);
                let (x0, y0) = points[0];
                cr.move_to(x0, y0);

                for i in 1..points.len() {
                    let (x1, y1) = points[i];
                    cr.line_to(x1, y1);
                }

                let last_x = points.last().unwrap().0;
                cr.line_to(last_x, padding_top + graph_h);
                cr.line_to(x0, padding_top + graph_h);
                cr.close_path();
                let _ = cr.fill();
            }
        }

        // Legend
        cr.set_font_size(10.0);
        let mut legend_x = padding_left + 5.0;
        let legend_y = h - 8.0;
        for series in &series {
            let (r, g, b) = series.color;
            cr.set_source_rgb(r, g, b);
            cr.rectangle(legend_x, legend_y - 8.0, 12.0, 8.0);
            let _ = cr.fill();
            legend_x += 16.0;

            cr.set_source_rgb(0.8, 0.8, 0.8);
            cr.move_to(legend_x, legend_y);
            let _ = cr.show_text(&series.label);

            let extents = cr.text_extents(&series.label).ok();
            legend_x += extents.map(|e| e.x_advance()).unwrap_or(50.0) + 15.0;
        }

        // Border
        cr.set_source_rgb(0.3, 0.3, 0.35);
        cr.set_line_width(1.0);
        cr.rectangle(padding_left, padding_top, graph_w, graph_h);
        let _ = cr.stroke();
    });

    // Update accessible label
    accessibility::set_label(area, &config.accessible_text);
}

/// Parse a hex color string "#RRGGBB" to (r, g, b) in 0.0-1.0 range.
pub fn parse_color(hex: &str) -> (f64, f64, f64) {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 {
        return (0.5, 0.5, 0.5);
    }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(128) as f64 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(128) as f64 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(128) as f64 / 255.0;
    (r, g, b)
}

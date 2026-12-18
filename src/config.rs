use gtk4 as gtk;
use gtk::gio;
use gtk::gio::prelude::*;

const SCHEMA_ID: &str = "com.github.harley.procwatch";

pub struct Config {
    settings: gio::Settings,
}

impl Config {
    pub fn new() -> Self {
        // In development, use compiled schemas from the build dir — but
        // only when that directory is still there. The baked-in path
        // points at the build machine's OUT_DIR, which does not exist
        // once the binary is installed on another system; in that case
        // fall back to the default (system) schema source.
        let settings = option_env!("GSETTINGS_SCHEMA_DIR")
            .filter(|dir| {
                std::path::Path::new(dir)
                    .join("gschemas.compiled")
                    .is_file()
            })
            .and_then(|dir| {
                let schema_source = gio::SettingsSchemaSource::from_directory(
                    dir,
                    gio::SettingsSchemaSource::default().as_ref(),
                    false,
                )
                .ok()?;
                let schema = schema_source.lookup(SCHEMA_ID, false)?;
                Some(gio::Settings::new_full(
                    &schema,
                    None::<&gio::SettingsBackend>,
                    None,
                ))
            })
            .unwrap_or_else(|| gio::Settings::new(SCHEMA_ID));

        Self { settings }
    }

    pub fn settings(&self) -> &gio::Settings {
        &self.settings
    }

    pub fn window_width(&self) -> i32 {
        self.settings.int("window-width")
    }

    pub fn set_window_width(&self, val: i32) {
        let _ = self.settings.set_int("window-width", val);
    }

    pub fn window_height(&self) -> i32 {
        self.settings.int("window-height")
    }

    pub fn set_window_height(&self, val: i32) {
        let _ = self.settings.set_int("window-height", val);
    }

    pub fn window_maximized(&self) -> bool {
        self.settings.boolean("window-maximized")
    }

    pub fn set_window_maximized(&self, val: bool) {
        let _ = self.settings.set_boolean("window-maximized", val);
    }

    pub fn active_tab(&self) -> i32 {
        self.settings.int("active-tab")
    }

    pub fn set_active_tab(&self, val: i32) {
        let _ = self.settings.set_int("active-tab", val);
    }

    pub fn process_update_interval(&self) -> i32 {
        self.settings.int("process-update-interval")
    }

    pub fn resource_update_interval(&self) -> i32 {
        self.settings.int("resource-update-interval")
    }

    pub fn filesystem_update_interval(&self) -> i32 {
        self.settings.int("filesystem-update-interval")
    }

    pub fn process_view_mode(&self) -> String {
        self.settings.string("process-view-mode").to_string()
    }

    pub fn set_process_view_mode(&self, val: &str) {
        let _ = self.settings.set_string("process-view-mode", val);
    }

    pub fn process_tree_view(&self) -> bool {
        self.settings.boolean("process-tree-view")
    }

    pub fn set_process_tree_view(&self, val: bool) {
        let _ = self.settings.set_boolean("process-tree-view", val);
    }

    pub fn visible_columns(&self) -> Vec<String> {
        self.settings
            .strv("visible-columns")
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    pub fn set_visible_columns(&self, cols: &[&str]) {
        let _ = self.settings.set_strv("visible-columns", cols);
    }

    pub fn cpu_color(&self) -> String {
        self.settings.string("cpu-color").to_string()
    }

    pub fn memory_color(&self) -> String {
        self.settings.string("memory-color").to_string()
    }

    pub fn swap_color(&self) -> String {
        self.settings.string("swap-color").to_string()
    }

    pub fn network_rx_color(&self) -> String {
        self.settings.string("network-rx-color").to_string()
    }

    pub fn network_tx_color(&self) -> String {
        self.settings.string("network-tx-color").to_string()
    }

    pub fn network_in_bits(&self) -> bool {
        self.settings.boolean("network-in-bits")
    }

    pub fn show_pseudo_filesystems(&self) -> bool {
        self.settings.boolean("show-pseudo-filesystems")
    }

    pub fn confirm_end_process(&self) -> bool {
        self.settings.boolean("confirm-end-process")
    }

    pub fn confirm_kill_process(&self) -> bool {
        self.settings.boolean("confirm-kill-process")
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

/// Thread-safe wrapper using glib::ObjectExt-style approach
/// Config is not Send/Sync but we only use it on the main thread
pub fn with_config<F, R>(f: F) -> R
where
    F: FnOnce(&Config) -> R,
{
    thread_local! {
        static CONFIG: Config = Config::new();
    }
    CONFIG.with(f)
}

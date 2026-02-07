use gtk4 as gtk;
use gtk::prelude::*;

/// Install all keyboard shortcuts on the application.
pub fn install_shortcuts(app: &gtk::Application) {
    // Tab switching: Alt+1-4
    app.set_accels_for_action("win.switch-tab(0)", &["<Alt>1"]);
    app.set_accels_for_action("win.switch-tab(1)", &["<Alt>2"]);
    app.set_accels_for_action("win.switch-tab(2)", &["<Alt>3"]);
    app.set_accels_for_action("win.switch-tab(3)", &["<Alt>4"]);

    // Process actions
    app.set_accels_for_action("win.stop-process", &["<Ctrl>s"]);
    app.set_accels_for_action("win.continue-process", &["<Ctrl>g"]);
    app.set_accels_for_action("win.end-process", &["<Ctrl>e"]);
    app.set_accels_for_action("win.kill-process", &["<Ctrl>k"]);

    // Process views
    app.set_accels_for_action("win.toggle-tree", &["<Ctrl>d"]);
    app.set_accels_for_action("win.memory-maps", &["<Ctrl>m"]);
    app.set_accels_for_action("win.open-files", &["<Ctrl>o"]);
    app.set_accels_for_action("win.search-open-files", &["<Ctrl>f"]);

    // General
    app.set_accels_for_action("win.refresh", &["<Ctrl>r"]);
    app.set_accels_for_action("app.quit", &["<Ctrl>q"]);
    app.set_accels_for_action("win.about", &["F1"]);
    app.set_accels_for_action("win.preferences", &["<Ctrl>comma"]);
    app.set_accels_for_action("win.search", &["<Ctrl>slash"]);
}

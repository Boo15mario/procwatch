use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::glib;
use libadwaita as adw;
use libadwaita::prelude::*;
use libadwaita::subclass::prelude::*;
use nix::sys::signal::Signal;

use std::cell::RefCell;

use crate::accessibility;
use crate::collector;
use crate::config;
use crate::ui;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ProcwatchWindow {
        pub tab_view: RefCell<Option<adw::TabView>>,
        pub process_state: RefCell<Option<ui::process_tab::ProcessTabState>>,
        pub resources_state: RefCell<Option<ui::resources_tab::ResourcesTabState>>,
        pub filesystem_state: RefCell<Option<ui::filesystem_tab::FilesystemTabState>>,
        pub system_tab_widget: RefCell<Option<gtk::ScrolledWindow>>,
        pub collector_handle: RefCell<Option<collector::CollectorHandle>>,
    }

    impl std::fmt::Debug for ProcwatchWindow {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("ProcwatchWindow").finish_non_exhaustive()
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ProcwatchWindow {
        const NAME: &'static str = "ProcwatchWindow";
        type Type = super::ProcwatchWindow;
        type ParentType = adw::ApplicationWindow;
    }

    impl ObjectImpl for ProcwatchWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let window = self.obj();
            window.setup_ui();
            window.setup_actions();
            window.start_collector();
            window.restore_state();
        }
    }

    impl WidgetImpl for ProcwatchWindow {}

    impl WindowImpl for ProcwatchWindow {
        fn close_request(&self) -> glib::Propagation {
            let window = self.obj();
            window.save_state();

            // Stop collector
            if let Some(handle) = self.collector_handle.borrow().as_ref() {
                handle.stop();
            }

            glib::Propagation::Proceed
        }
    }

    impl ApplicationWindowImpl for ProcwatchWindow {}
    impl AdwApplicationWindowImpl for ProcwatchWindow {}
}

glib::wrapper! {
    pub struct ProcwatchWindow(ObjectSubclass<imp::ProcwatchWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gtk::gio::ActionGroup, gtk::gio::ActionMap, gtk::Accessible,
                    gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root,
                    gtk::ShortcutManager;
}

impl ProcwatchWindow {
    pub fn new(app: &crate::application::ProcwatchApplication) -> Self {
        glib::Object::builder()
            .property("application", app)
            .property("title", "Procwatch")
            .property("default-width", config::with_config(|c| c.window_width()))
            .property("default-height", config::with_config(|c| c.window_height()))
            .build()
    }

    fn setup_ui(&self) {
        let tab_view = adw::TabView::new();

        // System tab
        let system_tab = ui::system_tab::build_system_tab();
        let system_page = tab_view.append(&system_tab);
        system_page.set_title("System");
        system_page.set_icon(Some(&gtk::gio::ThemedIcon::new("computer-symbolic")));

        // Process tab
        let (process_widget, process_state) = ui::process_tab::build_process_tab();
        let process_page = tab_view.append(&process_widget);
        process_page.set_title("Processes");
        process_page.set_icon(Some(&gtk::gio::ThemedIcon::new("system-run-symbolic")));

        // Resources tab
        let (resources_widget, resources_state) = ui::resources_tab::build_resources_tab();
        let resources_page = tab_view.append(&resources_widget);
        resources_page.set_title("Resources");
        resources_page.set_icon(Some(&gtk::gio::ThemedIcon::new("utilities-system-monitor-symbolic")));

        // Filesystem tab
        let (filesystem_widget, filesystem_state) = ui::filesystem_tab::build_filesystem_tab();
        let filesystem_page = tab_view.append(&filesystem_widget);
        filesystem_page.set_title("File Systems");
        filesystem_page.set_icon(Some(&gtk::gio::ThemedIcon::new("drive-harddisk-symbolic")));

        // Tab bar
        let tab_bar = adw::TabBar::builder()
            .view(&tab_view)
            .build();

        // Main layout
        let toolbar_view = adw::ToolbarView::new();
        let header = adw::HeaderBar::new();

        // Menu button
        let menu_button = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .tooltip_text("Main menu")
            .build();
        let menu = gtk::gio::Menu::new();
        menu.append(Some("_Preferences"), Some("win.preferences"));
        menu.append(Some("_About Procwatch"), Some("win.about"));
        menu.append(Some("_Quit"), Some("app.quit"));
        menu_button.set_menu_model(Some(&menu));
        header.pack_end(&menu_button);

        // Search toggle button
        let search_button = gtk::ToggleButton::builder()
            .icon_name("system-search-symbolic")
            .tooltip_text("Search processes")
            .build();
        header.pack_end(&search_button);

        toolbar_view.add_top_bar(&header);
        toolbar_view.add_top_bar(&tab_bar);
        toolbar_view.set_content(Some(&tab_view));

        self.set_content(Some(&toolbar_view));

        // Announce tab changes
        let window_for_tab = self.clone();
        tab_view.connect_selected_page_notify(move |tv| {
            if let Some(page) = tv.selected_page() {
                let title = page.title();
                accessibility::announce(
                    window_for_tab.upcast_ref::<gtk::Widget>(),
                    &format!("{} tab", title),
                );
            }
        });

        // Store state
        let imp = self.imp();
        imp.tab_view.replace(Some(tab_view));
        imp.process_state.replace(Some(process_state));
        imp.resources_state.replace(Some(resources_state));
        imp.filesystem_state.replace(Some(filesystem_state));
        imp.system_tab_widget.replace(Some(system_tab));

        // Bind search toggle to search bar
        if let Some(ref ps) = *imp.process_state.borrow() {
            search_button
                .bind_property("active", &ps.search_bar, "search-mode-enabled")
                .bidirectional()
                .sync_create()
                .build();
        }
    }

    fn setup_actions(&self) {
        // Switch tab action
        let switch_tab = gtk::gio::ActionEntry::builder("switch-tab")
            .parameter_type(Some(&i32::static_variant_type()))
            .activate(|win: &Self, _, param| {
                if let Some(idx) = param.and_then(|p| p.get::<i32>()) {
                    win.switch_to_tab(idx as u32);
                }
            })
            .build();

        // Process signal actions
        let stop_process = gtk::gio::ActionEntry::builder("stop-process")
            .activate(|win: &Self, _, _| {
                win.send_process_signal(Signal::SIGSTOP, "Stop", false);
            })
            .build();

        let continue_process = gtk::gio::ActionEntry::builder("continue-process")
            .activate(|win: &Self, _, _| {
                win.send_process_signal(Signal::SIGCONT, "Continue", false);
            })
            .build();

        let end_process = gtk::gio::ActionEntry::builder("end-process")
            .activate(|win: &Self, _, _| {
                let confirm = config::with_config(|c| c.confirm_end_process());
                win.send_process_signal(Signal::SIGTERM, "End", confirm);
            })
            .build();

        let kill_process = gtk::gio::ActionEntry::builder("kill-process")
            .activate(|win: &Self, _, _| {
                let confirm = config::with_config(|c| c.confirm_kill_process());
                win.send_process_signal(Signal::SIGKILL, "Kill", confirm);
            })
            .build();

        let toggle_tree = gtk::gio::ActionEntry::builder("toggle-tree")
            .activate(|win: &Self, _, _| {
                let imp = win.imp();
                if let Some(ref state) = *imp.process_state.borrow() {
                    let mut tv = state.tree_view.borrow_mut();
                    *tv = !*tv;
                    config::with_config(|c| c.set_process_tree_view(*tv));
                    let msg = if *tv { "Tree view enabled" } else { "Tree view disabled" };
                    accessibility::announce(win.upcast_ref::<gtk::Widget>(), msg);
                }
            })
            .build();

        let memory_maps = gtk::gio::ActionEntry::builder("memory-maps")
            .activate(|win: &Self, _, _| {
                if let Some(pid) = win.get_selected_pid() {
                    ui::process_tab::dialogs::memory_maps::show(
                        win.upcast_ref::<adw::ApplicationWindow>(),
                        pid,
                    );
                } else {
                    accessibility::announce(win.upcast_ref::<gtk::Widget>(), "No process selected");
                }
            })
            .build();

        let open_files = gtk::gio::ActionEntry::builder("open-files")
            .activate(|win: &Self, _, _| {
                if let Some(pid) = win.get_selected_pid() {
                    ui::process_tab::dialogs::open_files::show(
                        win.upcast_ref::<adw::ApplicationWindow>(),
                        pid,
                    );
                } else {
                    accessibility::announce(win.upcast_ref::<gtk::Widget>(), "No process selected");
                }
            })
            .build();

        let search_open_files = gtk::gio::ActionEntry::builder("search-open-files")
            .activate(|win: &Self, _, _| {
                ui::process_tab::dialogs::search_files::show(
                    win.upcast_ref::<adw::ApplicationWindow>(),
                );
            })
            .build();

        let process_properties = gtk::gio::ActionEntry::builder("process-properties")
            .activate(|win: &Self, _, _| {
                let imp = win.imp();
                if let Some(ref state) = *imp.process_state.borrow() {
                    if let Some(item) = ui::process_tab::get_selected_process(state) {
                        ui::process_tab::dialogs::properties::show(
                            win.upcast_ref::<adw::ApplicationWindow>(),
                            &item,
                        );
                    } else {
                        accessibility::announce(win.upcast_ref::<gtk::Widget>(), "No process selected");
                    }
                }
            })
            .build();

        let change_priority = gtk::gio::ActionEntry::builder("change-priority")
            .activate(|win: &Self, _, _| {
                let imp = win.imp();
                if let Some(ref state) = *imp.process_state.borrow() {
                    if ui::process_tab::get_selected_process(state).is_some() {
                        ui::process_tab::process_actions::show_priority_dialog(
                            win.upcast_ref::<adw::ApplicationWindow>(),
                            &state.selection,
                        );
                    } else {
                        accessibility::announce(win.upcast_ref::<gtk::Widget>(), "No process selected");
                    }
                }
            })
            .build();

        let refresh = gtk::gio::ActionEntry::builder("refresh")
            .activate(|win: &Self, _, _| {
                accessibility::announce(win.upcast_ref::<gtk::Widget>(), "Refreshing...");
            })
            .build();

        let preferences = gtk::gio::ActionEntry::builder("preferences")
            .activate(|win: &Self, _, _| {
                ui::preferences::show(win.upcast_ref::<adw::ApplicationWindow>());
            })
            .build();

        let about = gtk::gio::ActionEntry::builder("about")
            .activate(|win: &Self, _, _| {
                win.show_about();
            })
            .build();

        let search = gtk::gio::ActionEntry::builder("search")
            .activate(|win: &Self, _, _| {
                let imp = win.imp();
                if let Some(ref state) = *imp.process_state.borrow() {
                    let active = state.search_bar.is_search_mode();
                    state.search_bar.set_search_mode(!active);
                    if !active {
                        state.search_entry.grab_focus();
                    }
                }
            })
            .build();

        self.add_action_entries([
            switch_tab,
            stop_process,
            continue_process,
            end_process,
            kill_process,
            toggle_tree,
            memory_maps,
            open_files,
            search_open_files,
            process_properties,
            change_priority,
            refresh,
            preferences,
            about,
            search,
        ]);
    }

    fn start_collector(&self) {
        let process_interval = config::with_config(|c| c.process_update_interval()) as u64;
        let resource_interval = config::with_config(|c| c.resource_update_interval()) as u64;
        let fs_interval = config::with_config(|c| c.filesystem_update_interval()) as u64;
        let show_pseudo = config::with_config(|c| c.show_pseudo_filesystems());

        let (handle, receiver) = collector::start_collector(
            process_interval,
            resource_interval,
            fs_interval,
            show_pseudo,
        );

        let window = self.clone();
        receiver.attach(None, move |snapshot| {
            window.on_snapshot(snapshot);
            glib::ControlFlow::Continue
        });

        self.imp().collector_handle.replace(Some(handle));
    }

    fn on_snapshot(&self, snapshot: collector::SystemSnapshot) {
        let imp = self.imp();

        // Update processes
        if let Some(ref state) = *imp.process_state.borrow() {
            ui::process_tab::update_processes(state, &snapshot.processes);
        }

        // Update resources
        if let Some(ref state) = *imp.resources_state.borrow() {
            ui::resources_tab::update_resources(state, &snapshot);
        }

        // Update filesystems
        if let Some(ref state) = *imp.filesystem_state.borrow() {
            ui::filesystem_tab::update_filesystems(state, &snapshot.filesystems);
        }

        // Update system tab disk info
        if let Some(ref tab) = *imp.system_tab_widget.borrow() {
            ui::system_tab::update_disk_space(tab, &snapshot.filesystems);
        }
    }

    pub fn switch_to_tab(&self, idx: u32) {
        let imp = self.imp();
        if let Some(ref tab_view) = *imp.tab_view.borrow() {
            let n_pages = tab_view.n_pages();
            if (idx as i32) < n_pages {
                let page = tab_view.nth_page(idx as i32);
                tab_view.set_selected_page(&page);
            }
        }
    }

    fn send_process_signal(&self, signal: Signal, name: &str, confirm: bool) {
        let imp = self.imp();
        if let Some(ref state) = *imp.process_state.borrow() {
            ui::process_tab::process_actions::send_signal_to_selected(
                self.upcast_ref::<adw::ApplicationWindow>(),
                &state.selection,
                signal,
                confirm,
                name,
            );
        }
    }

    fn get_selected_pid(&self) -> Option<i32> {
        let imp = self.imp();
        if let Some(ref state) = *imp.process_state.borrow() {
            ui::process_tab::get_selected_process(state).map(|p| p.pid())
        } else {
            None
        }
    }

    fn save_state(&self) {
        let (width, height) = self.default_size();
        config::with_config(|c| {
            c.set_window_width(width);
            c.set_window_height(height);
            c.set_window_maximized(self.is_maximized());
        });

        let imp = self.imp();
        if let Some(ref tab_view) = *imp.tab_view.borrow() {
            if let Some(page) = tab_view.selected_page() {
                let idx = tab_view.page_position(&page);
                config::with_config(|c| c.set_active_tab(idx));
            }
        }
    }

    fn restore_state(&self) {
        let maximized = config::with_config(|c| c.window_maximized());
        if maximized {
            self.maximize();
        }

        let tab = config::with_config(|c| c.active_tab());
        if tab > 0 {
            self.switch_to_tab(tab as u32);
        }
    }

    fn show_about(&self) {
        let about = adw::AboutWindow::builder()
            .application_name("Procwatch")
            .application_icon("com.github.harley.procwatch")
            .version("0.1.0")
            .developer_name("harley")
            .license_type(gtk::License::MitX11)
            .comments("An accessible GTK 4 system monitor for Linux")
            .website("https://github.com/harley/procwatch")
            .transient_for(self)
            .modal(true)
            .build();
        about.present();
    }
}

use gtk4 as gtk;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::glib;
use libadwaita as adw;
use libadwaita::subclass::prelude::*;

use std::cell::Cell;

use crate::shortcuts;
use crate::window::ProcwatchWindow;

mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct ProcwatchApplication {
        pub initial_tab: Cell<Option<u32>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ProcwatchApplication {
        const NAME: &'static str = "ProcwatchApplication";
        type Type = super::ProcwatchApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for ProcwatchApplication {}

    impl ApplicationImpl for ProcwatchApplication {
        fn activate(&self) {
            let app = self.obj();
            let window = ProcwatchWindow::new(&app);

            if let Some(tab) = self.initial_tab.get() {
                window.switch_to_tab(tab);
            }

            window.present();
        }

        fn startup(&self) {
            self.parent_startup();
            let app = self.obj();

            // Install keyboard shortcuts
            shortcuts::install_shortcuts(app.upcast_ref());

            // Set up quit action
            let quit_action = gtk::gio::ActionEntry::builder("quit")
                .activate(|app: &super::ProcwatchApplication, _, _| {
                    app.quit();
                })
                .build();
            app.add_action_entries([quit_action]);
        }
    }

    impl GtkApplicationImpl for ProcwatchApplication {}
    impl AdwApplicationImpl for ProcwatchApplication {}
}

glib::wrapper! {
    pub struct ProcwatchApplication(ObjectSubclass<imp::ProcwatchApplication>)
        @extends adw::Application, gtk::Application, gtk::gio::Application,
        @implements gtk::gio::ActionGroup, gtk::gio::ActionMap;
}

impl ProcwatchApplication {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", "com.github.harley.procwatch")
            .property("flags", gtk::gio::ApplicationFlags::HANDLES_COMMAND_LINE)
            .build()
    }

    pub fn set_initial_tab(&self, tab: u32) {
        self.imp().initial_tab.set(Some(tab));
    }

    pub fn run_with_args_filtered(&self, args: &[String]) -> glib::ExitCode {
        // Filter out our custom args before passing to GTK
        let gtk_args: Vec<String> = args
            .iter()
            .filter(|a| !matches!(a.as_str(), "-s" | "--system" | "-p" | "--processes" | "-r" | "--resources" | "-f" | "--filesystems"))
            .cloned()
            .collect();

        // Connect command-line handler to avoid GApplication complaints
        self.connect_command_line(|app, _| {
            app.activate();
            glib::ExitCode::SUCCESS
        });

        ApplicationExtManual::run_with_args(self, &gtk_args)
    }
}

use gtk4 as gtk;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::collector::filesystem::FilesystemInfo;
use crate::model::filesystem_item::FilesystemItem;
use crate::util::format;

/// State for the filesystem tab.
pub struct FilesystemTabState {
    pub store: gtk::gio::ListStore,
    pub show_pseudo: Rc<RefCell<bool>>,
    pub filter: gtk::CustomFilter,
}

/// Build the filesystem tab.
pub fn build_filesystem_tab() -> (gtk::Box, FilesystemTabState) {
    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();

    let show_pseudo = Rc::new(RefCell::new(
        crate::config::with_config(|c| c.show_pseudo_filesystems()),
    ));

    // Toolbar
    let toolbar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .margin_start(8)
        .margin_end(8)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    let pseudo_check = gtk::CheckButton::builder()
        .label("Show _pseudo-filesystems")
        .use_underline(true)
        .active(*show_pseudo.borrow())
        .build();

    let show_pseudo_for_toggle = show_pseudo.clone();
    let filter_ref: Rc<RefCell<Option<gtk::CustomFilter>>> = Rc::new(RefCell::new(None));
    let filter_ref_for_toggle = filter_ref.clone();
    pseudo_check.connect_toggled(move |btn| {
        *show_pseudo_for_toggle.borrow_mut() = btn.is_active();
        crate::config::with_config(|c| {
            let _ = c.settings().set_boolean("show-pseudo-filesystems", btn.is_active());
        });
        if let Some(f) = filter_ref_for_toggle.borrow().as_ref() {
            f.changed(gtk::FilterChange::Different);
        }
    });
    toolbar.append(&pseudo_check);

    vbox.append(&toolbar);

    // Store and filter
    let store = gtk::gio::ListStore::new::<FilesystemItem>();

    let show_pseudo_for_filter = show_pseudo.clone();
    let filter = gtk::CustomFilter::new(move |obj| {
        if *show_pseudo_for_filter.borrow() {
            return true;
        }
        let item = obj.downcast_ref::<FilesystemItem>().unwrap();
        let fs_type: String = item.property("fs-type");
        !crate::collector::filesystem::is_pseudo_fs(&fs_type)
    });
    *filter_ref.borrow_mut() = Some(filter.clone());

    let filter_model = gtk::FilterListModel::new(Some(store.clone()), Some(filter.clone()));
    let selection = gtk::SingleSelection::new(Some(filter_model));

    // Column view
    let column_view = gtk::ColumnView::builder()
        .model(&selection)
        .show_column_separators(true)
        .show_row_separators(true)
        .build();
    column_view.update_property(&[gtk::accessible::Property::Label("Filesystem list")]);

    // Add columns
    add_text_column(&column_view, "Device", "device", 150);
    add_text_column(&column_view, "Directory", "mount-point", 200);
    add_text_column(&column_view, "Type", "fs-type", 80);
    add_text_column(&column_view, "SubVolume", "subvolume", 100);
    add_bytes_column(&column_view, "Total", "total", 90);
    add_bytes_column(&column_view, "Free", "free", 90);
    add_bytes_column(&column_view, "Available", "available", 90);
    add_progress_column(&column_view, "Used", 120);

    // Open mount point on double-click
    let selection_for_activate = selection.clone();
    column_view.connect_activate(move |_, pos| {
        if let Some(item) = selection_for_activate.item(pos).and_downcast::<FilesystemItem>() {
            let mount_point = item.mount_point();
            let _ = gtk::gio::AppInfo::launch_default_for_uri(
                &format!("file://{}", mount_point),
                gtk::gio::AppLaunchContext::NONE,
            );
        }
    });

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .build();
    scrolled.set_child(Some(&column_view));
    vbox.append(&scrolled);

    let state = FilesystemTabState {
        store,
        show_pseudo,
        filter,
    };

    (vbox, state)
}

/// Update the filesystem list.
pub fn update_filesystems(state: &FilesystemTabState, filesystems: &[FilesystemInfo]) {
    let store = &state.store;
    store.remove_all();
    for fs in filesystems {
        store.append(&FilesystemItem::new(fs));
    }
}

fn add_text_column(cv: &gtk::ColumnView, title: &str, property: &str, width: i32) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::builder()
            .halign(gtk::Align::Start)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        list_item.set_child(Some(&label));
    });

    let prop = property.to_string();
    factory.connect_bind(move |_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        if let (Some(item), Some(label)) = (
            list_item.item().and_downcast::<FilesystemItem>(),
            list_item.child().and_downcast::<gtk::Label>(),
        ) {
            let val: String = item.property(&prop);
            label.set_label(&val);
            label.set_tooltip_text(Some(&val));
        }
    });

    let col = gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .resizable(true)
        .fixed_width(width)
        .build();
    cv.append_column(&col);
}

fn add_bytes_column(cv: &gtk::ColumnView, title: &str, property: &str, width: i32) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::builder()
            .halign(gtk::Align::End)
            .build();
        list_item.set_child(Some(&label));
    });

    let prop = property.to_string();
    factory.connect_bind(move |_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        if let (Some(item), Some(label)) = (
            list_item.item().and_downcast::<FilesystemItem>(),
            list_item.child().and_downcast::<gtk::Label>(),
        ) {
            let val: u64 = item.property(&prop);
            label.set_label(&format::format_bytes_iec(val));
        }
    });

    let col = gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .resizable(true)
        .fixed_width(width)
        .build();
    cv.append_column(&col);
}

fn add_progress_column(cv: &gtk::ColumnView, title: &str, width: i32) {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let progress = gtk::ProgressBar::builder()
            .valign(gtk::Align::Center)
            .show_text(true)
            .build();
        list_item.set_child(Some(&progress));
    });

    factory.connect_bind(move |_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        if let (Some(item), Some(progress)) = (
            list_item.item().and_downcast::<FilesystemItem>(),
            list_item.child().and_downcast::<gtk::ProgressBar>(),
        ) {
            let pct = item.used_percent();
            progress.set_fraction(pct / 100.0);
            progress.set_text(Some(&format!("{:.1}%", pct)));

            // Accessible value
            progress.update_property(&[
                gtk::accessible::Property::ValueNow(pct),
                gtk::accessible::Property::ValueMin(0.0),
                gtk::accessible::Property::ValueMax(100.0),
            ]);
            let used: u64 = item.property("used");
            let total: u64 = item.property("total");
            progress.update_property(&[gtk::accessible::Property::Label(
                &format!(
                    "{:.1}% used ({} of {})",
                    pct,
                    format::format_bytes_iec(used),
                    format::format_bytes_iec(total)
                ),
            )]);
        }
    });

    let col = gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .resizable(true)
        .fixed_width(width)
        .build();
    cv.append_column(&col);
}

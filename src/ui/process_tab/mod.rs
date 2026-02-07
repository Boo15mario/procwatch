pub mod column_setup;
pub mod dialogs;
pub mod process_actions;

use gtk4 as gtk;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::accessibility;
use crate::collector::process::ProcessInfo;
use crate::config;
use crate::model::process_item::ProcessItem;

/// State for the process tab.
pub struct ProcessTabState {
    pub store: gtk::gio::ListStore,
    pub selection: gtk::MultiSelection,
    pub column_view: gtk::ColumnView,
    pub search_bar: gtk::SearchBar,
    pub search_entry: gtk::SearchEntry,
    pub filter: gtk::CustomFilter,
    pub view_mode: Rc<RefCell<String>>,
    pub tree_view: Rc<RefCell<bool>>,
    pub process_map: Rc<RefCell<HashMap<i32, u32>>>, // pid -> index in store
}

/// Build the process tab.
pub fn build_process_tab() -> (gtk::Box, ProcessTabState) {
    let vbox = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();

    // Toolbar
    let toolbar = build_toolbar();
    vbox.append(&toolbar.container);

    // Store and filter
    let store = gtk::gio::ListStore::new::<ProcessItem>();

    let search_text: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let view_mode = Rc::new(RefCell::new(
        config::with_config(|c| c.process_view_mode()),
    ));
    let tree_view = Rc::new(RefCell::new(
        config::with_config(|c| c.process_tree_view()),
    ));

    let search_clone = search_text.clone();
    let mode_clone = view_mode.clone();
    let filter = gtk::CustomFilter::new(move |obj| {
        let item = obj.downcast_ref::<ProcessItem>().unwrap();
        let mode = mode_clone.borrow();

        // Filter by view mode
        let mode_ok = match mode.as_str() {
            "active" => {
                let status = item.status_char();
                status != 'Z' && status != 'X' && status != 'x'
            }
            "my" => {
                item.uid() == nix::unistd::getuid().as_raw()
            }
            _ => true, // "all"
        };

        if !mode_ok {
            return false;
        }

        // Filter by search text
        let search = search_clone.borrow();
        if search.is_empty() {
            return true;
        }
        let search_lower = search.to_lowercase();
        item.name().to_lowercase().contains(&search_lower)
            || item.property::<String>("command-line").to_lowercase().contains(&search_lower)
            || item.pid().to_string().contains(&*search)
            || item.property::<String>("user").to_lowercase().contains(&search_lower)
    });

    let filter_model = gtk::FilterListModel::new(Some(store.clone()), Some(filter.clone()));

    // Sorting
    let sort_model = gtk::SortListModel::new(Some(filter_model.clone()), None::<gtk::Sorter>);

    // Selection
    let selection = gtk::MultiSelection::new(Some(sort_model.clone()));

    // ColumnView
    let column_view = gtk::ColumnView::builder()
        .model(&selection)
        .reorderable(true)
        .show_column_separators(true)
        .show_row_separators(true)
        .build();

    column_view.set_accessible_role(gtk::AccessibleRole::TreeGrid);
    column_view.update_property(&[gtk::accessible::Property::Label("Process list")]);

    // Connect sorting
    sort_model.set_sorter(column_view.sorter().as_ref());

    // Add visible columns
    let visible_cols = config::with_config(|c| c.visible_columns());
    let all_cols = column_setup::all_columns();

    for col_def in &all_cols {
        let column = column_setup::create_column(col_def);
        if !visible_cols.contains(&col_def.id.to_string()) {
            column.set_visible(false);
        }
        column_view.append_column(&column);
    }

    // Search bar
    let search_bar = gtk::SearchBar::builder()
        .show_close_button(true)
        .build();
    let search_entry = gtk::SearchEntry::builder()
        .placeholder_text("Search processes...")
        .hexpand(true)
        .build();
    search_entry.update_property(&[gtk::accessible::Property::Label("Search processes")]);
    search_bar.set_child(Some(&search_entry));
    search_bar.connect_entry(&search_entry);

    // Connect search to filter
    let search_text_for_changed = search_text.clone();
    let filter_for_changed = filter.clone();
    let column_view_for_announce = column_view.clone();
    let filter_model_for_count = filter_model.clone();
    search_entry.connect_search_changed(move |entry| {
        search_text_for_changed.replace(entry.text().to_string());
        filter_for_changed.changed(gtk::FilterChange::Different);

        let count = filter_model_for_count.n_items();
        accessibility::announce(
            &column_view_for_announce,
            &format!("{} processes shown", count),
        );
    });

    vbox.append(&search_bar);

    // Scrolled window for column view
    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .vexpand(true)
        .build();
    scrolled.set_child(Some(&column_view));
    vbox.append(&scrolled);

    // Connect view mode dropdown
    let filter_for_mode = filter.clone();
    let mode_for_dropdown = view_mode.clone();
    toolbar
        .view_mode_dropdown
        .connect_selected_notify(move |dropdown| {
            let mode = match dropdown.selected() {
                0 => "active",
                1 => "all",
                2 => "my",
                _ => "active",
            };
            mode_for_dropdown.replace(mode.to_string());
            config::with_config(|c| c.set_process_view_mode(mode));
            filter_for_mode.changed(gtk::FilterChange::Different);
        });

    // Set initial dropdown selection
    let current_mode = view_mode.borrow().clone();
    toolbar.view_mode_dropdown.set_selected(match current_mode.as_str() {
        "active" => 0,
        "all" => 1,
        "my" => 2,
        _ => 0,
    });

    // Sort dropdown: programmatically sort by the matching column header
    let cv_for_sort = column_view.clone();
    let order_btn = toolbar.sort_order_button.clone();
    let sort_dd = toolbar.sort_dropdown.clone();

    let apply_sort = {
        let cv = cv_for_sort.clone();
        let order = order_btn.clone();
        Rc::new(move || {
            let selected = sort_dd.selected() as usize;
            if selected >= SORT_COLUMN_IDS.len() {
                return;
            }
            let descending = order.is_active();
            let target_label = SORT_LABELS[selected];

            let columns = cv.columns();
            for i in 0..columns.n_items() {
                if let Some(col) = columns.item(i).and_downcast::<gtk::ColumnViewColumn>() {
                    let col_title = col.title().map(|t| t.to_string()).unwrap_or_default();
                    if col_title == target_label && col.sorter().is_some() {
                        let sort_type = if descending {
                            gtk::SortType::Descending
                        } else {
                            gtk::SortType::Ascending
                        };
                        cv.sort_by_column(Some(&col), sort_type);

                        let order_text = if descending { "descending" } else { "ascending" };
                        accessibility::announce(
                            &cv,
                            &format!("Sorted by {}, {}", target_label, order_text),
                        );
                        break;
                    }
                }
            }
        })
    };

    // Connect sort dropdown change
    let apply_sort_dd = apply_sort.clone();
    toolbar.sort_dropdown.connect_selected_notify(move |_| {
        apply_sort_dd();
    });

    // Connect sort order toggle
    let apply_sort_order = apply_sort.clone();
    toolbar.sort_order_button.connect_toggled(move |btn| {
        let descending = btn.is_active();
        if descending {
            btn.set_icon_name("view-sort-descending-symbolic");
            btn.set_tooltip_text(Some("Sort order: descending (click to toggle)"));
            btn.update_property(&[gtk::accessible::Property::Label("Sort order, currently descending")]);
        } else {
            btn.set_icon_name("view-sort-ascending-symbolic");
            btn.set_tooltip_text(Some("Sort order: ascending (click to toggle)"));
            btn.update_property(&[gtk::accessible::Property::Label("Sort order, currently ascending")]);
        }
        apply_sort_order();
    });

    // Apply initial sort (%CPU descending is index 1)
    toolbar.sort_dropdown.set_selected(1);

    // Context menu
    let menu_model = process_actions::build_context_menu();
    let popover = gtk::PopoverMenu::from_model(Some(&menu_model));
    popover.set_parent(&column_view);
    popover.set_has_arrow(false);

    let gesture = gtk::GestureClick::new();
    gesture.set_button(3); // Right click
    let popover_clone = popover.clone();
    gesture.connect_released(move |_, _, x, y| {
        popover_clone.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        popover_clone.popup();
    });
    column_view.add_controller(gesture);

    let state = ProcessTabState {
        store,
        selection,
        column_view,
        search_bar,
        search_entry,
        filter,
        view_mode,
        tree_view,
        process_map: Rc::new(RefCell::new(HashMap::new())),
    };

    (vbox, state)
}

struct ToolbarWidgets {
    container: gtk::Box,
    view_mode_dropdown: gtk::DropDown,
    sort_dropdown: gtk::DropDown,
    sort_order_button: gtk::ToggleButton,
}

/// Labels for the sort dropdown, in the same order as SORT_COLUMN_IDS.
const SORT_LABELS: &[&str] = &[
    "Process Name",
    "%CPU",
    "Resident Memory",
    "PID",
    "User",
    "CPU Time",
    "Disk Read Rate",
    "Disk Write Rate",
    "Nice",
    "Priority",
    "Status",
    "Virtual Memory",
    "Shared Memory",
    "Started",
];

/// Column IDs matching SORT_LABELS order.
const SORT_COLUMN_IDS: &[&str] = &[
    "name",
    "cpu",
    "resident-memory",
    "pid",
    "user",
    "cpu-time",
    "disk-read-rate",
    "disk-write-rate",
    "nice",
    "priority",
    "status",
    "virtual-memory",
    "shared-memory",
    "start-time",
];

fn build_toolbar() -> ToolbarWidgets {
    let toolbar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(8)
        .margin_start(8)
        .margin_end(8)
        .margin_top(4)
        .margin_bottom(4)
        .build();

    // View mode label + dropdown
    let mode_label = gtk::Label::builder()
        .label("_View:")
        .use_underline(true)
        .build();

    let modes = gtk::StringList::new(&["Active Processes", "All Processes", "My Processes"]);
    let view_dropdown = gtk::DropDown::builder()
        .model(&modes)
        .build();
    view_dropdown.update_property(&[gtk::accessible::Property::Label("Process view mode")]);
    mode_label.set_mnemonic_widget(Some(&view_dropdown));

    toolbar.append(&mode_label);
    toolbar.append(&view_dropdown);

    // Sort label + dropdown
    let sort_label = gtk::Label::builder()
        .label("_Sort by:")
        .use_underline(true)
        .build();

    let sort_items = gtk::StringList::new(SORT_LABELS);
    let sort_dropdown = gtk::DropDown::builder()
        .model(&sort_items)
        .build();
    sort_dropdown.update_property(&[gtk::accessible::Property::Label("Sort processes by")]);
    sort_label.set_mnemonic_widget(Some(&sort_dropdown));

    toolbar.append(&sort_label);
    toolbar.append(&sort_dropdown);

    // Ascending/Descending toggle
    let sort_order_button = gtk::ToggleButton::builder()
        .icon_name("view-sort-descending-symbolic")
        .tooltip_text("Sort order: descending (click to toggle)")
        .active(true) // default to descending (highest first for CPU/memory)
        .build();
    sort_order_button.update_property(&[gtk::accessible::Property::Label("Sort order, currently descending")]);
    toolbar.append(&sort_order_button);

    // Spacer
    let spacer = gtk::Box::builder().hexpand(true).build();
    toolbar.append(&spacer);

    // End process button
    let end_btn = gtk::Button::builder()
        .label("_End Process")
        .use_underline(true)
        .action_name("win.end-process")
        .css_classes(["destructive-action"])
        .build();
    toolbar.append(&end_btn);

    ToolbarWidgets {
        container: toolbar,
        view_mode_dropdown: view_dropdown,
        sort_dropdown,
        sort_order_button,
    }
}

/// Update the process list from a new snapshot.
pub fn update_processes(state: &ProcessTabState, processes: &[ProcessInfo]) {
    let store = &state.store;
    let mut process_map = state.process_map.borrow_mut();

    // Build a set of current PIDs
    let new_pids: HashMap<i32, &ProcessInfo> = processes.iter().map(|p| (p.pid, p)).collect();

    // Remove processes that no longer exist
    let mut i = 0u32;
    while i < store.n_items() {
        if let Some(item) = store.item(i).and_downcast::<ProcessItem>() {
            if !new_pids.contains_key(&item.pid()) {
                store.remove(i);
                continue;
            }
        }
        i += 1;
    }

    // Update existing and add new
    process_map.clear();
    let existing: HashMap<i32, (u32, ProcessItem)> = (0..store.n_items())
        .filter_map(|idx| {
            store
                .item(idx)
                .and_downcast::<ProcessItem>()
                .map(|item| (item.pid(), (idx, item)))
        })
        .collect();

    for proc_info in processes {
        if let Some((_idx, item)) = existing.get(&proc_info.pid) {
            item.update(proc_info);
        } else {
            let item = ProcessItem::new(proc_info);
            store.append(&item);
        }
    }

    // Rebuild index
    for idx in 0..store.n_items() {
        if let Some(item) = store.item(idx).and_downcast::<ProcessItem>() {
            process_map.insert(item.pid(), idx);
        }
    }

    // Notify filter that data changed
    state.filter.changed(gtk::FilterChange::Different);

    // Notify sorter that items may need re-sorting (e.g. CPU% values changed)
    if let Some(sorter) = state.column_view.sorter() {
        sorter.changed(gtk::SorterChange::Different);
    }
}

/// Get the first selected ProcessItem.
pub fn get_selected_process(state: &ProcessTabState) -> Option<ProcessItem> {
    let bitset = state.selection.selection();
    let val = bitset.nth(0);
    if val == u32::MAX {
        return None;
    }
    state
        .selection
        .model()
        .and_then(|m| m.item(val))
        .and_downcast::<ProcessItem>()
}

use gtk4 as gtk;
use gtk4::prelude::*;

/// Announce a message to screen readers via the widget's accessible announcement.
pub fn announce(widget: &impl IsA<gtk::Accessible>, message: &str) {
    widget.announce(message, gtk::AccessibleAnnouncementPriority::Medium);
}

/// Announce with high priority (for important state changes).
pub fn announce_assertive(widget: &impl IsA<gtk::Accessible>, message: &str) {
    widget.announce(message, gtk::AccessibleAnnouncementPriority::High);
}

/// Set an accessible label on a widget.
pub fn set_label(widget: &impl IsA<gtk::Accessible>, label: &str) {
    widget.update_property(&[gtk::accessible::Property::Label(label)]);
}

/// Set an accessible description on a widget.
pub fn set_description(widget: &impl IsA<gtk::Accessible>, description: &str) {
    widget.update_property(&[gtk::accessible::Property::Description(description)]);
}

/// Create a labeled section heading.
pub fn heading_label(text: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .css_classes(["title-1"])
        .halign(gtk::Align::Start)
        .build();
    label.set_accessible_role(gtk::AccessibleRole::Heading);
    label
}

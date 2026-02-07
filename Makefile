PREFIX ?= /usr/local
SCHEMA_DIR = $(PREFIX)/share/glib-2.0/schemas
DESKTOP_DIR = $(PREFIX)/share/applications
ICON_DIR = $(PREFIX)/share/icons/hicolor/scalable/apps
BIN_DIR = $(PREFIX)/bin

.PHONY: build install uninstall install-schemas

build:
	cargo build --release

install: build install-schemas
	install -Dm755 target/release/procwatch $(DESTDIR)$(BIN_DIR)/procwatch
	install -Dm644 data/com.github.harley.procwatch.desktop $(DESTDIR)$(DESKTOP_DIR)/com.github.harley.procwatch.desktop
	install -Dm644 data/icons/hicolor/scalable/apps/com.github.harley.procwatch.svg $(DESTDIR)$(ICON_DIR)/com.github.harley.procwatch.svg

install-schemas:
	install -Dm644 data/com.github.harley.procwatch.gschema.xml $(DESTDIR)$(SCHEMA_DIR)/com.github.harley.procwatch.gschema.xml
	glib-compile-schemas $(DESTDIR)$(SCHEMA_DIR)

uninstall:
	rm -f $(DESTDIR)$(BIN_DIR)/procwatch
	rm -f $(DESTDIR)$(DESKTOP_DIR)/com.github.harley.procwatch.desktop
	rm -f $(DESTDIR)$(ICON_DIR)/com.github.harley.procwatch.svg
	rm -f $(DESTDIR)$(SCHEMA_DIR)/com.github.harley.procwatch.gschema.xml
	glib-compile-schemas $(DESTDIR)$(SCHEMA_DIR)

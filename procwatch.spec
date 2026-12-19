Name:           procwatch
Version:        0.1.0
Release:        3%{?dist}
Summary:        Accessible GTK4 system monitor

License:        MIT
URL:            https://github.com/Boo15mario/procwatch
Source0:        %{name}-%{version}.tar.gz
# cargo vendor output (crates.io dependency closure). The COPR
# builders have no network access, so the build runs fully offline
# against this vendor tree; see the .cargo config written in %%prep.
Source1:        %{name}-%{version}-vendor.tar.xz

ExclusiveArch:  %{rust_arches}

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  pkg-config
BuildRequires:  glib2-devel
BuildRequires:  pkgconfig(gtk4)
BuildRequires:  pkgconfig(libadwaita-1)

%description
Procwatch is an accessible GTK4 system monitor for Linux: process
list with search and actions, CPU / memory / network history
graphs, disk and filesystem views, and system information, all
fully usable with a screen reader. It is the system monitor of the
Access OS WM edition's component set.

The package installs the procwatch binary, its desktop entry and
icon, and its GSettings schema (compiled on the target system by
the glib2 file trigger, as is standard on Fedora).

This package is built for Access OS, a Fedora Remix. It is not
provided or supported by the Fedora Project.

%prep
%autosetup -n %{name}-%{version}
# Vendored crates for the offline COPR build.
mkdir -p .cargo
tar -xJf %{SOURCE1} -C .cargo --strip-components=1 || tar -xJf %{SOURCE1}
cat > .cargo/config.toml <<'EOF'
[source.crates-io]
replace-with = "vendored-sources"
[source.vendored-sources]
directory = ".cargo/vendor"
EOF

%build
export CARGO_HOME=$PWD/.cargo-home
cargo build --release --locked --offline

%install
install -d %{buildroot}%{_bindir}
install -p -m 0755 target/release/procwatch %{buildroot}%{_bindir}/procwatch
install -d %{buildroot}%{_datadir}/applications
install -p -m 0644 data/com.github.harley.procwatch.desktop \
    %{buildroot}%{_datadir}/applications/
install -d %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
install -p -m 0644 data/icons/hicolor/scalable/apps/com.github.harley.procwatch.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/
install -d %{buildroot}%{_datadir}/glib-2.0/schemas
install -p -m 0644 data/com.github.harley.procwatch.gschema.xml \
    %{buildroot}%{_datadir}/glib-2.0/schemas/

%files
%license LICENSE
%doc README.md
%{_bindir}/procwatch
%{_datadir}/applications/com.github.harley.procwatch.desktop
%{_datadir}/icons/hicolor/scalable/apps/com.github.harley.procwatch.svg
%{_datadir}/glib-2.0/schemas/com.github.harley.procwatch.gschema.xml

%changelog
* Fri Dec 18 2026 Alek Don Balaberda <alek@boo15mario.com> - 0.1.0-3
- Fix PID-reuse hazard in process actions (Hermes review finding
  #12): signals and priority changes now capture the process
  start time at selection time and revalidate PID + start time
  immediately before acting (and again before any pkexec
  elevation), aborting with a user-visible message when the PID
  has been reused.
- Fix network/disk rates using the wrong elapsed interval when
  update periods differ (finding #21): rates now divide by the
  time since the previous resource update.

* Fri Dec 18 2026 Alek Don Balaberda <alek@boo15mario.com> - 0.1.0-2
- Fix startup panic on installed systems: config.rs used the
  build-time GSETTINGS_SCHEMA_DIR (the build machine's OUT_DIR)
  unconditionally, so the packaged binary died with "Failed to
  create schema source" once the build tree was gone. The dev
  schema dir is now used only when it still contains
  gschemas.compiled; otherwise procwatch falls back to the
  default (system) schema source. build.rs also only emits the
  rustc-env when the compiled schema file was actually produced.
  Fix pushed upstream to Boo15mario/procwatch.

* Fri Dec 18 2026 Alek Don Balaberda <alek@boo15mario.com> - 0.1.0-1
- Initial package of procwatch 0.1.0 for the Access OS COPR:
  binary, desktop entry, icon and GSettings schema, following the
  upstream Makefile's install layout with PREFIX=/usr. Crates.io
  dependencies are vendored (Source1) because the COPR builders
  have no network access.

%global debug_package %{nil}
%global app_id io.github.driverannual.attacksharkx3linuxsoftware

Name:           attack-shark-x3
Version:        %{pkg_version}
Release:        1%{?dist}
Summary:        Linux configuration app, CLI, and HID driver for the Attack Shark X3 mouse

License:        GPL-3.0-or-later
URL:            https://github.com/driverannual/attacksharkx3linuxsoftware
Requires:       gtk4
Requires:       libadwaita
Requires:       systemd-libs

%description
Native Linux configuration app (GTK4 + libadwaita), scriptable CLI, and USB HID
driver for the Attack Shark X3 gaming mouse over Wired USB-C and 2.4 GHz
wireless receiver. Includes DPI stages, polling rate, PAW3395 sensor controls,
button remapping, visual timeline macros, system tray battery telemetry, and
JSON backup import/export.

%install
install -Dm755 "%{src_dir}/target/release/attack-shark-x3-gui" "%{buildroot}%{_bindir}/attack-shark-x3-gui"
install -Dm755 "%{src_dir}/target/release/attack-shark-x3-cli" "%{buildroot}%{_bindir}/attack-shark-x3-cli"

install -Dm644 "%{src_dir}/assets/%{app_id}.desktop" \
    "%{buildroot}%{_datadir}/applications/%{app_id}.desktop"
install -Dm644 "%{src_dir}/assets/%{app_id}.metainfo.xml" \
    "%{buildroot}%{_datadir}/metainfo/%{app_id}.metainfo.xml"
install -Dm644 "%{src_dir}/assets/70-attack-shark-x3.rules" \
    "%{buildroot}/usr/lib/udev/rules.d/70-attack-shark-x3.rules"

install -Dm644 "%{src_dir}/assets/icons/hicolor/scalable/apps/%{app_id}.svg" \
    "%{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg"
install -Dm644 "%{src_dir}/assets/icons/hicolor/scalable/apps/%{app_id}-light.svg" \
    "%{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{app_id}-light.svg"
install -Dm644 "%{src_dir}/assets/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg" \
    "%{buildroot}%{_datadir}/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg"

for sz in 16 24 32 48 64 128 256 512; do
    install -Dm644 "%{src_dir}/assets/icons/hicolor/${sz}x${sz}/apps/%{app_id}.png" \
        "%{buildroot}%{_datadir}/icons/hicolor/${sz}x${sz}/apps/%{app_id}.png"
    install -Dm644 "%{src_dir}/assets/icons/hicolor/${sz}x${sz}/apps/%{app_id}-light.png" \
        "%{buildroot}%{_datadir}/icons/hicolor/${sz}x${sz}/apps/%{app_id}-light.png"
done

install -Dm644 "%{src_dir}/LICENSE" "%{buildroot}%{_licensedir}/%{name}/LICENSE"
install -Dm644 "%{src_dir}/README.md" "%{buildroot}%{_docdir}/%{name}/README.md"

%post
if command -v udevadm >/dev/null 2>&1; then
    udevadm control --reload-rules >/dev/null 2>&1 || true
    udevadm trigger --subsystem-match=hidraw --subsystem-match=usb >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t %{_datadir}/icons/hicolor >/dev/null 2>&1 || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q %{_datadir}/applications >/dev/null 2>&1 || true
fi

%files
%license %{_licensedir}/%{name}/LICENSE
%doc %{_docdir}/%{name}/README.md
%{_bindir}/attack-shark-x3-gui
%{_bindir}/attack-shark-x3-cli
%{_datadir}/applications/%{app_id}.desktop
%{_datadir}/metainfo/%{app_id}.metainfo.xml
/usr/lib/udev/rules.d/70-attack-shark-x3.rules
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}-light.svg
%{_datadir}/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg
%{_datadir}/icons/hicolor/*/apps/%{app_id}.png
%{_datadir}/icons/hicolor/*/apps/%{app_id}-light.png

%changelog
* Tue Dec 29 2026 driverannual <driverannual@users.noreply.github.com> - 0.2.1-1
- Rename udev rule to 70-attack-shark-x3.rules so uaccess ACL runs before systemd 73-seat-late.rules
- Trigger both hidraw and usb subsystems in post-install hook

* Wed Dec 23 2026 driverannual <driverannual@users.noreply.github.com> - 0.2.0-1
- Add multi-profile management in Macros & Profiles tab and tray right-click switcher
- Add theme-adaptive mouse SVG illustration on Buttons tab and discrete Hz slider
- Split zero-GTK resident tray daemon for minimal RAM and Wayland foreground activation
- Overhaul non-technical UX copy across EN, PT, ES, and FR and auto-apply restored backups

* Fri Dec 18 2026 driverannual <driverannual@users.noreply.github.com> - 0.1.2-1
- Add Start on Login option (launches hidden in the system tray)
* Fri Dec 18 2026 driverannual <driverannual@users.noreply.github.com> - 0.1.1-1
- Fix tray icon registration, live battery tooltip, and auto-reconnect
- Separate Active DPI Stage card from the 8 DPI stage rows

* Fri Dec 18 2026 driverannual <driverannual@users.noreply.github.com> - 0.1.0-1
- Initial RPM release for Fedora / DNF

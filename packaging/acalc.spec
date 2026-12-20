Name: acalc
Version: %{acalc_version}
Release: 1
Summary: Native desktop calculator
License: GPL-3.0-only
BuildArch: x86_64
Requires: glibc >= 2.27, libX11, libxcb, libxkbcommon, libxkbcommon-x11, libwayland-client, libwayland-cursor

# The portable binary has already been stripped and checked for compatibility.
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none

%description
Desktop calculator with scientific, statistics and programmer modes.

%install
mkdir -p %{buildroot}
cp -a %{_topdir}/payload/usr %{buildroot}/

%files
/usr/bin/acalc
/usr/share/applications/acalc.desktop
/usr/share/icons/hicolor/256x256/apps/acalc.png

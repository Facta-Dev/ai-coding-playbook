# rpm/app.spec — the RPM package definition.
#
# The tokens are substituted by the release job:
#   __APP__        the product token
#   __VERSION__    the workspace version
#   __RELEASE__    the RPM release counter
#   __SCOPE__      the org scope

Name:           __APP__
Version:        __VERSION__
Release:        __RELEASE__%{?dist}
Summary:        A GPUI-accelerated desktop client

License:        MIT
URL:            https://example.invalid/__APP__
Source0:        %{name}-%{version}.tar.gz

BuildArch:      x86_64
Requires:       glibc, libX11, libxkbcommon, libxkbcommon-x11, wayland, fontconfig, freetype

%description
A GPUI-accelerated desktop client.

The bundle id, the URL scheme and the .desktop file all carry the same
product token, so the deep link the packaging registers is the deep link
the application parses.

%prep
%setup -q -n %{name}-%{version}

%build

%install
mkdir -p %{buildroot}%{_bindir}
install -m 0755 %{name} %{buildroot}%{_bindir}/%{name}

mkdir -p %{buildroot}%{_datadir}/applications
install -m 0644 %{name}.desktop %{buildroot}%{_datadir}/applications/%{name}.desktop

mkdir -p %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
install -m 0644 %{name}.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/%{name}.svg

mkdir -p %{buildroot}%{_sysconfdir}/%{name}
install -m 0644 policy.json %{buildroot}%{_sysconfdir}/%{name}/policy.json

%files
%{_bindir}/%{name}
%{_datadir}/applications/%{name}.desktop
%{_datadir}/icons/hicolor/scalable/apps/%{name}.svg
%config(noreplace) %{_sysconfdir}/%{name}/policy.json

%post
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q %{_datadir}/applications || :
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -f -t %{_datadir}/icons/hicolor || :
fi

%preun
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q %{_datadir}/applications || :
fi

%changelog
* Thu Jan 01 1970 __SCOPE__ <noreply@__SCOPE__.invalid> - __VERSION__-1
- Template build.

# Flatpak packaging

The Flatpak bundle repackages the release DEB instead of rebuilding MangoDisk, so
it ships the same binary that was tested and published for the release. The
manifest uses the GNOME runtime, which provides WebKitGTK 4.1, and builds
`libayatana-appindicator` for the tray icon because the runtime does not include it.

| File                                 | Purpose                                                 |
| ------------------------------------ | ------------------------------------------------------- |
| `app.mangodisk.desktop.yml`          | flatpak-builder manifest                                |
| `app.mangodisk.desktop.metainfo.xml` | AppStream metadata, including the release entry         |
| `shared-modules/`                    | Unmodified copy of the `libayatana-appindicator` recipe |

`shared-modules/` comes from [flathub/shared-modules](https://github.com/flathub/shared-modules)
at commit `34add58f536223b780a3c9f077980cdaa51fc81f`. Update it by copying the
`libayatana-appindicator` and `intltool` directories from a newer commit.

## Build locally

Install `flatpak-builder` and the GNOME runtime and SDK that `runtime-version` in
the manifest names, then place the release DEB for your architecture next to the
manifest as `flatpak/mangodisk.deb`:

```sh
flatpak install --user flathub org.gnome.Platform//51 org.gnome.Sdk//51
gh release download v3.0.1 --pattern '*linux-x64.deb' --output flatpak/mangodisk.deb
flatpak-builder --user --install --force-clean flatpak-build flatpak/app.mangodisk.desktop.yml
flatpak run app.mangodisk.desktop
```

Without a local `flatpak-builder`, run `flatpak run org.flatpak.Builder` with the
same arguments. Add `--repo=<directory>` to export a repository, then
`flatpak build-bundle <directory> MangoDisk.flatpak app.mangodisk.desktop` to create a
single-file bundle.

Validate the metadata before publishing:

```sh
flatpak run --command=appstreamcli org.flatpak.Builder validate --no-net flatpak/app.mangodisk.desktop.metainfo.xml
```

The metainfo release entry must match the version in `src-tauri/tauri.conf.json`.
Update it together with the version, because the Flatpak workflow builds the
manifest from the release tag.

## Release workflow

`.github/workflows/flatpak.yml` runs when a release is published, or manually with
a tag. It downloads the release's `MangoDisk-<version>-linux-x64.deb` and
`MangoDisk-<version>-linux-arm64.deb`, builds one bundle per architecture, and
uploads `MangoDisk-<version>-linux-x64.flatpak` and
`MangoDisk-<version>-linux-arm64.flatpak` to the same release.

Update the `gnome-<version>` container image in the workflow whenever
`runtime-version` changes.

## Install from a release

```sh
flatpak install --user ./MangoDisk-<version>-linux-x64.flatpak
```

A bundle does not update itself. Install the newer bundle over it to upgrade.

## Sandbox limits

- **Files:** The manifest grants `--filesystem=host` because a disk analyzer needs
  to read and clean arbitrary locations. Paths inside the runtime, such as `/usr`,
  belong to the runtime rather than the host; the host's `/usr` is under `/run/host`.
- **Application inventory and uninstall:** MangoDisk reads the application list
  through the host's package manager, which the sandbox cannot run. The Flatpak
  version cannot list or uninstall host-installed packages.
- **Startup items and system maintenance:** The sandbox has its own configuration
  directory, so XDG autostart entries and similar settings it reads or changes are
  not the host's. Operations that need administrator access on the host are
  unavailable.
- **Updates:** The in-app updater is disabled when MangoDisk detects the Flatpak
  sandbox (`/.flatpak-info`), because it would try to install a DEB. Updating the
  application is up to the user.
- **Installation identity:** MangoDisk logs `installation ancestor owner mismatch`
  for its installation lock and continues without an installation identity.
  Inside the sandbox `/home` is owned by `nobody`, not by the current user.

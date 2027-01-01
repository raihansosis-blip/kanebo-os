<p align="center">
  <img src="assets/kanebo-logo.svg" alt="Kanebo OS" width="320">
</p>

# Kanebo OS

**Kanebo OS** is a lightweight, fast, and easy-to-install **Arch Linux**-based live distribution. It is made for people who want a ready-to-use Arch system without the usual manual installation dance.

This repository is the official home of Kanebo OS: the source, the documentation, and the releases. The ISO files live on the [Releases](../../releases) page.

## About

Kanebo OS sits on top of Arch Linux and follows the same rolling release model: packages come straight from the official Arch repositories, and `yay` is preinstalled with `[multilib]` enabled. The live ISO boots on both **BIOS Legacy (Syslinux)** and **UEFI (GRUB)** machines, and the interactive `kanebo-install` CLI installer takes care of the rest. Installs are kept lean on purpose, but `base-devel` and `git` are installed in the target system so `yay` is ready to build AUR packages; the live ISO itself stays minimal without the toolchain.

## Desktop options

`kanebo-install` already runs as root in the live environment, so no `sudo` is needed. It lets you pick one of these:

| Option | Desktop | What you get |
| --- | --- | --- |
| **1** | **LXQt** | The classic, lightweight choice: LXQt + Openbox + SDDM + the usual daily utilities. |
| **2** | **TTY Only** | No desktop at all, just the terminal. Great for servers, or if you want to build your own desktop later. |
| **3** | **Hyprland + MacShell** | The **Hyprland** Wayland compositor, dressed up like macOS Tahoe with **[MacShell](https://github.com/0-ss/MacShell)** (Quickshell): menu bar, a Dock with the *Liquid Glass* effect, Spotlight, Control Center, desktop widgets, and the MacLock lock screen. Installed and enabled for you. |
| **4** | **KDE Plasma (Material You)** | KDE Plasma with **[KDE Material You Colors](https://github.com/luisbocanegra/kde-material-you-colors)**: the color scheme is generated from your wallpaper automatically, with the **[Katerial](https://github.com/jmawet/katerial)** Material style, Breeze Dark icons and the Material You widget included, plus SDDM. |
| **5** | **MangoWM + Noctalia** | The **MangoWM** Wayland compositor (dwl-based, smooth animations) with the **Noctalia** desktop shell, plus SDDM. MangoWM is bundled in the ISO, so no AUR build is needed. |
| **6** | **DWM** | The classic **dwm** dynamic window manager for X11, with kitty, dmenu, Firefox and the Xorg stack. Starts automatically on TTY1 after you log in - no display manager. |
| **7** | **DWL** | **dwl** (dwm for Wayland) with XWayland support, kitty, fuzzel, Firefox and xdg-desktop-portal-wlr. Starts automatically on TTY1 after you log in - no display manager. |

Whichever option you choose, the installer asks which GPU driver to install (Intel, AMD, NVIDIA Turing or newer, NVIDIA older, virtual graphics, or none). The Wayland desktops (Hyprland, MangoWM, DWL) include **xorg-xwayland** so older X11 applications and Steam work out of the box.

## Features

- **CLI installer** `kanebo-install` with **Single Boot (wipe disk)** and **Dualboot** modes (it only uses free space and leaves other systems alone), plus automatic UEFI/BIOS detection and a GPU driver menu.
- **Hyprland + MacShell** ready to use: the `hyprland.lua` config is prepared, MacShell is installed from the copy bundled in the ISO (no internet needed) and starts automatically at login.
- **Bibata Modern Ice cursor**: the default cursor for Hyprland + MacShell uses Bibata Modern Ice (24 px / Medium), matched in GTK apps as well.
- **Styled terminal**: kitty comes with a transparent, blurred macOS-style look.
- **SDDM** is set up for LXQt, Hyprland + MacShell, KDE Plasma and MangoWM; for the Hyprland option it defaults to the plain Hyprland session (`uwsm` is installed as well) and the Kanebo wallpaper is applied at login. **DWM** and **DWL** skip the display manager: after you type your username and password on TTY1, `~/.bash_profile` launches `startx` (dwm) or `dbus-run-session -- dwl` automatically.
- **XWayland** (`xorg-xwayland`) is included on every Wayland desktop option, so X11 apps and Steam work without extra setup.
- **AUR-ready**: `[multilib]` is enabled, `base-devel` + `git` are installed and **yay** is preinstalled, so the AUR works right after install without building anything first.
- **Lean by default**: no guest/cloud tooling or developer toolchain in the live ISO (the toolchain is installed into the target system only), slim desktop package sets, and the installer cleans the pacman cache and temporary files after installation.
- **NetworkManager** (`nmcli` / `nmtui`) for network connections.
- **PipeWire** + WirePlumber for audio (all desktop options; skipped for TTY Only).
- **`kanebo-fetch`** - Kanebo's signature system info display (also available as `fastfetch`).
- **Kanebo branding**: wallpaper, logo/icon, `os-release`, motd, and installer configuration.
- **Rolling release** with the official Arch Linux repositories.

## Rust helpers

The Kanebo-owned scripts and MacShell's Python helpers are implemented in Rust. Prebuilt binaries are committed under `kanebo-profile/airootfs`, so building the ISO does not require a Rust toolchain. See [`rust/README.md`](rust/README.md) for the component list; rebuild and install them with:

```bash
cd rust
cargo test --release
./build.sh
```

The QML interface, GLSL shaders, and archiso shell hooks remain in their native formats.

## Hyprland + MacShell

If you pick option **3**, the installer will:

1. Install Hyprland, Quickshell, Qt6, the Wayland portals, and MacShell's dependencies from the official Arch repositories.
2. Create a basic `~/.config/hypr/hyprland.lua` configuration and a styled kitty terminal config.
3. Install **[MacShell](https://github.com/0-ss/MacShell)** for the created user from the copy bundled in the ISO (it falls back to a GitHub download if that copy is missing), together with MacLock.
4. Set SDDM's default session to Hyprland and apply the Kanebo wallpaper at login.

A few default shortcuts once you are in Hyprland:

| Shortcut | Function |
| --- | --- |
| `Super + Space` | Spotlight (application search) |
| `Super + Z` | MacShell settings |
| `Super + V` | Clipboard history |
| `Alt + Tab` | Window switcher |
| `Ctrl + Alt + W` | Wallpaper picker |
| `Print` | Screenshot |
| `Super + L` | Lock screen (MacLock) |
| `Super + Return` | Terminal (kitty) |
| `Super + Q` | Close window |
| `Super + 1..0` | Switch workspace |

## DWM & DWL (options 6 & 7)

Both suckless desktops use the upstream defaults (Modkey = **Alt**), with kitty as
the terminal and a few Kanebo defaults:

| Shortcut | Function |
| --- | --- |
| `Alt + Shift + Return` | Terminal (kitty) |
| `Alt + P` | Launcher (`dmenu_run` on dwm, `fuzzel` on dwl) |
| `Alt + J` / `Alt + K` | Next / previous window |
| `Alt + Return` | Move focused window to master |
| `Alt + 1..9` | Switch tag |
| `Alt + Shift + 1..9` | Move window to tag |
| `Alt + Shift + C` | Close window |
| `Alt + Shift + Q` | Quit desktop |

Their prebuilt packages live in `kanebo-profile/airootfs/usr/share/kanebo/packages/`
and are rebuilt from `suckless/` with `./build.sh` (see [`suckless/README.md`](suckless/README.md)).

## Downloads

Grab the latest ISO from the **[Releases](../../releases)** page.

You can verify it with:

```bash
sha256sum kanebo-linux-x86-64.iso
```

## Installation

1. Write the ISO to a USB drive with `dd` or balenaEtcher, then boot from it.
2. Run the installer - you are already root in the live environment:
   ```bash
   kanebo-install
   ```
3. Follow the wizard: choose the disk, the installation mode, hostname, user and password, timezone/locale, and the desktop you want.
4. Reboot when it finishes.
5. On the first boot (and regularly after that), update the rolling system:
   ```bash
   sudo pacman -Syu
   ```

## License

Kanebo OS is released under the **[MIT License](LICENSE)**.
MacShell is a separate project by [0-ss](https://github.com/0-ss/MacShell), also licensed under MIT.

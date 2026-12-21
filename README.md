<p align="center">
  <img src="assets/kanebo-title.jpg" alt="Kanebo OS" width="640">
</p>

# Kanebo OS

**Kanebo OS** is a lightweight, fast, and easy-to-install **Arch Linux**-based live distribution. It is made for people who want a ready-to-use Arch system without the usual manual installation dance.

This repository is the official home of Kanebo OS: the source, the documentation, and the releases. The ISO files live on the [Releases](../../releases) page.

## About

Kanebo OS sits on top of Arch Linux and follows the same rolling release model: packages come straight from the official Arch repositories, and the AUR is ready to use out of the box (`[multilib]` is enabled, `base-devel` + `git` are installed, and `yay` comes preinstalled). The live ISO boots on both **BIOS Legacy (Syslinux)** and **UEFI (GRUB)** machines, and the interactive `kanebo-install` CLI installer takes care of the rest.

## Desktop options

`kanebo-install` already runs as root in the live environment, so no `sudo` is needed. It lets you pick one of these:

| Option | Desktop | What you get |
| --- | --- | --- |
| **1** | **LXQt** | The classic, lightweight choice: LXQt + Openbox + SDDM + the usual daily utilities. |
| **2** | **TTY Only** | No desktop at all, just the terminal. Great for servers, or if you want to build your own desktop later. |
| **3** | **Hyprland + MacShell** | The **Hyprland** Wayland compositor, dressed up like macOS Tahoe with **[MacShell](https://github.com/0-ss/MacShell)** (Quickshell): menu bar, a Dock with the *Liquid Glass* effect, Spotlight, Control Center, desktop widgets, and the MacLock lock screen. Installed and enabled for you. |
| **4** | **KDE Plasma (Material You)** | KDE Plasma with **[KDE Material You Colors](https://github.com/luisbocanegra/kde-material-you-colors)**: the color scheme is generated from your wallpaper automatically, with the **[Katerial](https://github.com/jmawet/katerial)** Material style, Papirus icons and the Material You widget included, plus SDDM. |
| **5** | **MangoWM + Noctalia** | The **MangoWM** Wayland compositor (dwl-based, smooth animations) with the **Noctalia** desktop shell, plus SDDM. MangoWM is bundled in the ISO, so no AUR build is needed. |

Whichever option you choose, the installer asks which GPU driver to install (Intel, AMD, NVIDIA Turing or newer, NVIDIA older, virtual graphics, or none).

## Features

- **CLI installer** `kanebo-install` with **Single Boot (wipe disk)** and **Dualboot** modes (it only uses free space and leaves other systems alone), plus automatic UEFI/BIOS detection and a GPU driver menu.
- **Hyprland + MacShell** ready to use: the `hyprland.lua` config is prepared, MacShell is installed from the copy bundled in the ISO (no internet needed) and starts automatically at login.
- **Bibata Modern Ice cursor**: the default cursor for Hyprland + MacShell uses Bibata Modern Ice (24 px / Medium), matched in GTK apps as well.
- **Styled terminal**: kitty comes with a transparent, blurred macOS-style look.
- **SDDM** is set up for every desktop option; for the Hyprland option it defaults to the plain Hyprland session (`uwsm` is installed as well) and the Kanebo wallpaper is applied at login.
- **AUR-ready**: `[multilib]` is enabled, `base-devel` + `git` are installed and **yay** is preinstalled, so the AUR works right after install without building anything.
- **NetworkManager** (`nmcli` / `nmtui`) for network connections.
- **PipeWire** + WirePlumber for audio.
- **`kanebo-fetch`** - Kanebo's signature system info display (also available as `fastfetch`).
- **Kanebo branding**: wallpaper, `os-release`, motd, and installer configuration.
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

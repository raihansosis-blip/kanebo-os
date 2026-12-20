# Kanebo OS

**Kanebo OS** is a lightweight, fast, and easy-to-install **Arch Linux**-based *live* Linux distribution — made for users who want a ready-to-use Arch system without the hassle of manual installation.

This repo is the official information and release page for Kanebo OS. ISO files are available on the [Releases](../../releases) page.

## About

Kanebo OS is built on Arch Linux with a *rolling release* approach: packages are always updated from the official Arch repositories, without long AUR compilations. The live ISO can boot in **BIOS Legacy (Syslinux)** and **UEFI (GRUB)**, then be installed to disk via the interactive `kanebo-install` CLI installer.

## Desktop Options

When running `sudo kanebo-install`, you can choose:

| Option | Desktop | Description |
| --- | --- | --- |
| **1** | **LXQt** | Lightweight and classic: LXQt + Openbox + SDDM + Firefox + daily utilities. |
| **2** | **TTY Only** | No desktop — terminal only, suitable for servers or if you want to build your own desktop. |
| **3** | **Hyprland + MacShell** | **Hyprland** Wayland compositor with a macOS Tahoe-style look from **[MacShell](https://github.com/0-ss/MacShell)** (Quickshell): menu bar, Dock with *Liquid Glass* effect, Spotlight, Control Center, desktop widgets, and MacLock lock screen. Installed automatically and enabled by default. |

All options still install automatically detected GPU drivers (Intel, AMD, NVIDIA, or virtual graphics).

## Features

- **CLI installer** `kanebo-install`: **Single Boot (wipe disk)** and **Dualboot** modes (uses free space without touching another OS), automatic UEFI/BIOS boot mode and GPU detection.
- **Hyprland + MacShell** ready to use: the `hyprland.lua` config is prepared, MacShell is installed for the user from a copy bundled in the ISO (no internet needed) and started automatically at login.
- **Styled terminal**: kitty ships with a transparent, blurred macOS-style look.
- **SDDM** defaults to the plain Hyprland session (`uwsm` is installed too), and the Kanebo wallpaper is applied at login.
- **NetworkManager** (`nmcli` / `nmtui`) for network connections.
- **PipeWire** + WirePlumber for audio.
- **`kanebo-fetch`** — Kanebo's signature system info display (also available as `fastfetch`).
- **Kanebo branding**: wallpaper, `os-release`, motd, and installer configuration.
- **Rolling release** with the official Arch Linux repositories.

## Hyprland + MacShell

If you choose option **3**, the installer will:

1. Install Hyprland, Quickshell, Qt6, Wayland portals, and MacShell dependencies from the official Arch repositories.
2. Create a basic `~/.config/hypr/hyprland.lua` configuration and a styled kitty terminal config.
3. Install **[MacShell](https://github.com/0-ss/MacShell)** for the created user from the copy bundled in the ISO (falling back to a GitHub download if the copy is missing), along with MacLock.
4. Set SDDM's default session to Hyprland and apply the Kanebo wallpaper at login.

Some default shortcuts after logging into Hyprland:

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

Download the latest ISO from the **[Releases](../../releases)** page.

Example checksum verification:

```bash
sha256sum kanebo-linux-x86-64.iso
```

## Installation

1. Write the ISO to a USB drive with `dd` or balenaEtcher, then boot from that USB drive.
2. Run the installer:
   ```bash
   sudo kanebo-install
   ```
3. Follow the wizard: choose the disk, installation mode, hostname, user & password, timezone/locale, then the desired desktop.
4. Reboot when finished.
5. After the first boot (and regularly), update the rolling system:
   ```bash
   sudo pacman -Syu
   ```

## License

Kanebo OS is released under the **[MIT License](LICENSE)**.
MacShell is a separate project by [0-ss](https://github.com/0-ss/MacShell) licensed under MIT.

# Kanebo OS

Archiso profile and build script for **Kanebo OS**, an Arch Linux-based live Linux distribution with the LXQt + Openbox desktop.

## Repository contents

- `kanebo-profile/` — archiso profile (packages, pacman configuration, GRUB/Syslinux/EFI bootloader, `airootfs`).
- `build.sh` — script to build the ISO with `mkarchiso`.

## Build requirements

Run on Arch Linux (or a system with `archiso` installed):

```bash
sudo pacman -S archiso
```

## How to build

```bash
./build.sh
```

The resulting ISO is saved in the `out/` folder. The work directory (`work/`) and the build output are not committed.

Environment variables you can set: `WORKDIR` and `OUTDIR`.

## Installation

Boot from the ISO, then run the installer from the **Kanebo Install** icon on the desktop or with the command:

```bash
sudo kanebo-install
```

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

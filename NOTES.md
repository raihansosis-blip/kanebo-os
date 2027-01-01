# Kanebo OS - Catatan Project

Catatan ini untuk melanjutkan project nanti (atau saat menemukan isu): di mana semuanya disimpan,
cara build, cara rilis, dan cara update.

## Status

- Rilis terakhir: **v1.22**; kandidat **v1.23** sudah diuji lokal (belum di-push). Lihat halaman [Releases](https://github.com/raihansosis-blip/kanebo-os/releases).
- Yang sudah diuji (di QEMU/OVMF): boot BIOS + UEFI, instalasi bersih untuk opsi KDE,
  MangoWM + Noctalia, dan TTY; instalasi dualboot Windows (GRUB mendeteksi dan me-chainload Windows).
- Sudah diuji di **hardware asli** (ThinkPad X280, Intel i7-8650U, 21 Des 2026): semua 5 opsi
  desktop berhasil di-install dengan dualboot (Hyprland, KDE, MangoWM, TTY, LXQt).
- Belum diuji: driver NVIDIA asli, suspend/resume, dan Windows yang benar-benar boot setelah dualboot.

### Temuan uji hardware (21 Des 2026)

| # | Temuan | Status perbaikan |
| - | --- | --- |
| 1 | Wi-Fi live tidak bisa dipakai: NetworkManager tidak jalan, `iwctl` konek tapi sistem dianggap offline | Diperbaiki: NetworkManager aktif di live, `wpa_supplicant` ditambahkan, `iwd` dihapus, pesan diganti arahan `nmtui` |
| 2 | Border biru di window Hyprland (kitty) | Diperbaiki: `border_size = 0`, warna border transparan |
| 3 | Bar KDE MacTahoe terlihat biru dan jam terpotong | Diperbaiki: wallpaper MacTahoe gelap dipasang, tinggi panel minimal 40 px, font jam 10 pt |
| 4 | Boot live ke-4 gagal: `rootfs`/`/dev/disk/by-label/KANEBO` tidak ditemukan | Bukan ISO: log menunjukkan error USB (`device descriptor read/64, error -71`) - flashdisk/port USB. Coba port lain atau flashdisk lain |
| 5 | MangoWM tanpa keybinds yang dikenal | Diperbaiki: `~/.config/mango/cfg/keybinds.conf` (Super-based) + autostart.conf |
| 6-7 | TTY Only dan LXQt | Berjalan normal |
| 8 | Mirror pacman lambat | Diperbaiki: mirrorlist Indonesia/Singapore/global yang sudah dikurasi dibundel di ISO; reflector/python tidak lagi dibundel agar ISO & target kecil |
| 9 | Minta pilihan GPU manual dan power management dihapus | Diperbaiki: menu pilihan GPU di installer, `power-profiles-daemon` dihapus |

### Perbaikan manajemen RAM (22 Des 2026)

Laporan: MacShell memakai ~2 GB RAM begitu login (ThinkPad T490, 24 GB), LXQt idle terasa tinggi.

| Perubahan | Di mana |
| --- | --- |
| Live window capture dan live dock glass MacShell dimatikan default (`windowCapture`, `glassLive` di `macdock/settings.json`) - Liquid Glass tetap sama karena memakai snapshot | `kanebo-install`, opsi 3 |
| Indexer file KDE Baloo dimatikan (`baloofilerc` → `Indexing-Enabled=false`) | `kanebo-install`, opsi 4 |
| Tunable kernel untuk zram (`swappiness=180`, `page-cluster=0`, watermark) | `kanebo-install`, semua opsi |
| `python-numpy` dihapus dari opsi Hyprland (helper MacShell sudah Rust) | `kanebo-install`, opsi 3 |

Catatan: `rust/crates/` sudah terintegrasi di upstream (binary Rust ada di `airootfs`, bukan script bash/Python lagi).
LXQt sendiri sudah ramping (Xorg + panel + pcmanfm); sisa pemakaian RAM besar biasanya Firefox atau kernel/driver GPU.

### Desktop DWM & DWL (29 Des 2026)

| Perubahan | Di mana |
| --- | --- |
| Opsi 6 **DWM** (X11) dan opsi 7 **DWL** (Wayland) ditambahkan ke installer | `kanebo-install` |
| `xorg-xwayland` ditambahkan ke semua opsi Wayland (Hyprland, KDE, MangoWM, DWL) untuk aplikasi X11 lama dan Steam | `kanebo-install` |
| DWM/DWL tanpa display manager: login di TTY1 lalu `~/.bash_profile` menjalankan `startx` / `dbus-run-session -- dwl` | `kanebo-install` |
| Paket `dwm` dan `dwl` (XWayland aktif) di-bundle di ISO; sumber + config di `suckless/` | `suckless/`, `airootfs/usr/share/kanebo/packages/` |

Cara rebuild paket suckless: `cd suckless && ./build.sh` (butuh `wlroots0.20`, `wayland-protocols`, `libxcb`, `xcb-util-wm`).

### Logo baru (2 Jan 2027)

| Perubahan | Di mana |
| --- | --- |
| Banner README diganti logo Kanebo baru (SVG/PNG/ikon, termasuk versi transparan) | `assets/`, `README.md` |
| Logo di-bundle di ISO dan disalin ke sistem hasil instalasi | `kanebo-profile/airootfs/usr/share/kanebo/branding/` |
| Ikon Kanebo dipasang di tema ikon hicolor (`kanebo-icon`, `kanebo-logo`) supaya About MacShell menampilkannya | `airootfs/usr/share/icons/hicolor/`, `airootfs/etc/os-release` (`LOGO=kanebo-icon`) |

### Optimasi ukuran ISO & sistem (2 Jan 2027)

| Perubahan | Di mana |
| --- | --- |
| Live ISO hanya berisi paket inti: installer, kernel + firmware yang dipakai, NetworkManager, alat partisi/filesystem, mirrorlist statis. `base-devel`, `git`, `cloud-init`, guest tools (QEMU/VMware/VirtualBox/Hyper-V), `man-db`, `vim`, `htop`, `pv`, `openssh`, `squashfs-tools`, `mesa`, PipeWire, udisks2/polkit, `reflector`/Python, grub/efibootmgr dihapus dari live (`syslinux` tetap untuk validasi boot mode BIOS) | `kanebo-profile/packages.x86_64`, symlink service guest/cloud-init di `airootfs/etc/systemd/system/` |
| Desktop lebih ramping: `noto-fonts` (106 MB) dan `papirus-icon-theme` (111 MB) tidak lagi dipilih untuk desktop, diganti `adwaita-icon-theme` / Breeze Dark (KDE masih menarik `noto-fonts` lewat `plasma-integration`); `vim`, `man-db`, `bash-completion`, `htop`, `fastfetch`, `gvfs`, ikon oxygen/breeze tidak lagi di-install; opsi KDE memakai `plasma-desktop` + komponen inti (bukan `plasma-meta`); Bluetooth Hyprland hanya dipasang jika dipilih; TTY tanpa PipeWire; MangoWM eksplisit memasang `wlroots0.20 scenefx` | `kanebo-install` |
| Target tetap memasang `base-devel` + `linux-firmware-nvidia`; `base-devel` tidak dibundel di live ISO. Firmware target memakai daftar split eksplisit yang lengkap (semua yang ditarik meta `linux-firmware`, termasuk NVIDIA) | `kanebo-install` (`BASE_PKGS`) |
| `reflector` dan Python dihapus dari live ISO; `reflector` juga tidak lagi masuk target dan `reflector.timer` tidak diaktifkan. Mirrorlist statis ISO dipakai `pacstrap`; tweak VirtualBox MacShell memakai `jq` (bukan `python3`). (Di target, Python hanya ikut jika dibutuhkan `kitty` atau KDE Material You Colors) | `packages.x86_64`, `kanebo-install` |
| Installer hanya menyalin aset desktop yang dipakai (MacShell/wallpaper/Bibata untuk Hyprland, Katerial untuk KDE) dan memperbaiki penyalinan fonts/Katerial | `kanebo-install` |
| Setelah instalasi: cache pacman, `/tmp`, orphan package, sumber sementara `/usr/share/kanebo/*` (kecuali `branding`), dan log installer dihapus | `kanebo-install` (blok cleanup di chroot) |
| README menjelaskan `base-devel` disediakan di target (AUR-ready) sedangkan live ISO tetap tanpa toolchain | `README.md` |

Hasil validasi lokal v1.23 (2 Jan 2027): ISO **748 MB** (164 paket live, sebelumnya 1.1 GB);
boot live BIOS + UEFI berhasil; instalasi bersih KDE Plasma di QEMU berhasil (SDDM + Plasma
Wayland login normal; diuji sebelum penambahan kembali `base-devel` + `linux-firmware-nvidia`),
cache pacman, `/tmp`, orphan, sumber sementara `/usr/share/kanebo/*`, dan `reflector.timer`
terverifikasi bersih di target. Dependensi paket untuk ketujuh opsi desktop (termasuk
`base-devel` + `linux-firmware-nvidia`) sudah diselesaikan tanpa error.


## Struktur

- `kanebo-profile/` - sumber ISO (profil mkarchiso). Ini yang diubah untuk kebanyakan fitur.
  - `airootfs/usr/local/bin/kanebo-install` - installer CLI utama.
  - `packages.x86_64` - paket live ISO.
  - `grub/`, `syslinux/` - config boot.
- `prebuilt/` - ISO hasil build + `SHA256SUMS` (ISO tidak di-commit, terlalu besar).
- `assets/` - logo dan gambar README.

Repositori ada dua (keduanya milik `raihansosis-blip`):

1. `kanebo-os` (public) - root project ini, sudah termasuk `kanebo-profile/`.
2. `kanebo-linux` (private) - isi `kanebo-profile/` itu sendiri.

Setiap perubahan di `kanebo-profile/` biasanya di-commit dan di-push ke **kedua** repo.

## Suckless helpers

`dwm` and `dwl` are built from `suckless/` (custom `config.h`, `dwl` compiled with
XWayland support). Rebuild the packages with `cd suckless && ./build.sh`; the
resulting `.pkg.tar.zst` files are copied into `kanebo-profile/airootfs/usr/share/kanebo/packages/`.

## Rust helpers

`kanebo-fetch`, `kanebo-boot-mode`, `genius-lyrics`, `spotify-canvas`,
`macshell-make-sounds`, and `fixfont` are built from the Cargo workspace in
`rust/`. The release binaries are committed into `kanebo-profile/airootfs`, so
`mkarchiso` does not need a Rust toolchain.

After changing Rust sources:

```bash
cd rust
cargo test --release
./build.sh   # builds, copies binaries into airootfs, refreshes scripts.zip
```

## Build ISO

```bash
# Work dir HARUS dihapus dulu, kalau tidak mkarchiso melewati semua tahap:
sudo rm -rf ~/kanebo-work ~/kanebo-out/*.iso
sudo mkarchiso -v -w ~/kanebo-work -o ~/kanebo-out ~/kanebo-linux/kanebo-profile
```

Hasil: `~/kanebo-out/kanebo-linux-YYYY.MM.DD-x86_64.iso`.

## Rilis

```bash
cp ~/kanebo-out/kanebo-linux-*.iso ~/kanebo-linux/prebuilt/
cd ~/kanebo-linux/prebuilt && sha256sum kanebo-linux-*.iso | tee SHA256SUMS
gh release create vX.Y "<iso>" -R raihansosis-blip/kanebo-os --title "Kanebo OS vX.Y" --notes "..."
# commit SHA256SUMS, lalu hapus release lama:
gh release delete vX.Z -R raihansosis-blip/kanebo-os --yes --cleanup-tag
```

## Update sistem yang sudah terpasang

```bash
sudo pacman -Syu        # paket resmi Arch
yay -Syu               # paket AUR (yay sudah terpasang)
```

Installer dan ISO tidak ikut ter-update otomatis: kalau ingin installer terbaru, build ISO baru
dari repo ini lalu boot ISO itu.

## Uji di VM (contoh QEMU)

```bash
qemu-img create -f qcow2 /tmp/opencode/uji.qcow2 30G
qemu-system-x86_64 -enable-kvm -cpu host -smp 4 -m 3072 -machine q35 \
  -drive file=/tmp/opencode/uji.qcow2,if=virtio,format=qcow2 \
  -drive file=<iso>,media=cdrom,readonly=on -boot d
```

Untuk UEFI tambahkan dua `-drive if=pflash`: `OVMF_CODE.4m.fd` (readonly) dan salinan `OVMF_VARS.4m.fd`.

## Isu yang diketahui / langkah berikutnya

- Belum ada opsi enkripsi disk (LUKS) dan firewall default di sistem hasil instalasi.
- Rilis belum di-sign (hanya SHA256).
- Installer masih berbasis teks CLI (belum ada GUI).
- Boot live dari USB kadang gagal karena masalah USB fisik (`error -71`); bukan dari ISO.
- KDE MacTahoe: sebagian tampilan masih mengikuti theme upstream (wallpaper sekarang sudah Kanebo).
- MangoWM: keybinds tambahan ada di `cfg/keybinds.conf`; paket `mangowm-git` adalah snapshot, update manual dengan `yay -S mangowm-git`.

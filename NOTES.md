# Kanebo OS - Catatan Project

Catatan ini untuk melanjutkan project nanti (atau saat menemukan isu): di mana semuanya disimpan,
cara build, cara rilis, dan cara update.

## Status

- Rilis terakhir: **v1.16** (lihat halaman [Releases](https://github.com/raihansosis-blip/kanebo-os/releases)).
- Yang sudah diuji (di QEMU/OVMF): boot BIOS + UEFI, instalasi bersih untuk opsi KDE,
  MangoWM + Noctalia, dan TTY; instalasi dualboot Windows (GRUB mendeteksi dan me-chainload Windows).
- Belum diuji: hardware asli (driver NVIDIA, Wi-Fi, suspend), opsi Hyprland dengan ISO terbaru,
  dan Windows yang benar-benar boot setelah dualboot.

## Struktur

- `kanebo-profile/` - sumber ISO (profil mkarchiso). Ini yang diubah untuk kebanyakan fitur.
  - `airootfs/usr/local/bin/kanebo-install` - installer CLI utama.
  - `packages.x86_64` - paket live ISO.
  - `grub/`, `syslinux/` - config boot.
- `prebuilt/` - ISO hasil build + `SHA256SUMS` (ISO tidak di-commit, terlalu besar).
- `assets/` - gambar README.

Repositori ada dua (keduanya milik `raihansosis-blip`):

1. `kanebo-os` (public) - root project ini, sudah termasuk `kanebo-profile/`.
2. `kanebo-linux` (private) - isi `kanebo-profile/` itu sendiri.

Setiap perubahan di `kanebo-profile/` biasanya di-commit dan di-push ke **kedua** repo.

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
- Opsi LXQt dan Hyprland + MacShell perlu diuji ulang dengan ISO terbaru.

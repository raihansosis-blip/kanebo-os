#!/usr/bin/env bash
# shellcheck disable=SC2034

iso_name="kanebo-linux"
iso_label="KANEBO"
iso_publisher="Kanebo OS <https://github.com/raihansosis-blip/kanebo-os>"
iso_application="Kanebo OS Live Installer"
iso_version="$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y.%m.%d)"
install_dir="arch"
bootmodes=('bios.syslinux.mbr' 'bios.syslinux.eltorito' 'uefi-x64.grub.esp' 'uefi-x64.grub.eltorito')
pacman_conf="pacman.conf"
airootfs_image_type="erofs"
airootfs_image_tool_options=('-zlzma,109' -E 'ztailpacking')
bootstrap_tarball_compression=(xz -9e)
file_permissions=(
  ["/usr/local/bin/kanebo-install"]="0:0:755"
  ["/usr/local/bin/kanebo-boot-mode"]="0:0:755"
  ["/usr/local/bin/kanebo-fetch"]="0:0:755"
  ["/usr/share/kanebo/MacShell/MacShell/genius-lyrics"]="0:0:755"
  ["/usr/share/kanebo/MacShell/MacShell/fixfont"]="0:0:755"
  ["/usr/share/kanebo/MacShell/MacLock/genius-lyrics"]="0:0:755"
  ["/usr/share/kanebo/MacShell/MacLock/spotify-canvas"]="0:0:755"
  ["/usr/share/kanebo/MacShell/MacLock/enable-sleep-lock"]="0:0:755"
  ["/usr/share/kanebo/MacShell/hypr-macshell/scripts/macshell-make-sounds"]="0:0:755"
  ["/etc/sudoers.d/10-wheel"]="0:0:440"
  ["/etc/shadow"]="0:0:400"
)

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
  ["/usr/local/bin/kanebo-install-gui.sh"]="0:0:755"
  ["/usr/local/bin/kanebo-boot-mode.sh"]="0:0:755"
  ["/usr/local/bin/kanebo-lxqt-session.sh"]="0:0:755"
  ["/usr/local/bin/kanebo-pipewire-init.sh"]="0:0:755"
  ["/usr/local/bin/kanebo-fetch"]="0:0:755"
  ["/root/Desktop/kanebo-install.desktop"]="0:0:755"
  ["/etc/sudoers.d/10-wheel"]="0:0:440"
  ["/etc/shadow"]="0:0:400"
)

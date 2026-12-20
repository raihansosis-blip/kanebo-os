# Prebuilt

Compiled Kanebo OS images (the `mkarchiso` output) are placed in this folder:

- `kanebo-linux-<version>-x86_64.iso` - the live ISO
- `SHA256SUMS` - checksums of the images kept here

The ISO files are **not** committed to git (GitHub rejects files over 100 MB and
`*.iso` is ignored). The published images live in the
[Releases](https://github.com/raihansosis-blip/kanebo-os/releases) page; this folder
keeps the local build output together with its checksum.

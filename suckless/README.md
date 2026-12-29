# Suckless helpers (dwm & dwl)

Kanebo OS ships **dwm** (X11) and **dwl** (Wayland) as installer options 6 and 7.
Neither is in the official Arch repositories, so prebuilt packages live in
`kanebo-profile/airootfs/usr/share/kanebo/packages/`.

The configs here are small changes from upstream defaults:

- `dwm/config.h`: kitty as the terminal, `dmenu_run` as the launcher, Firefox on tag 9.
- `dwl/config.h`: kitty as the terminal, fuzzel as the launcher, volume wheel binds
  using `wpctl`. The PKGBUILD enables XWayland support (`-DXWAYLAND`).

Rebuild after editing a config (needs `base-devel`, `wlroots0.20`,
`wayland-protocols`, `libxcb` and `xcb-util-wm`):

```bash
cd suckless
./build.sh
```

The packages are installed by `kanebo-install` for the matching desktop option.
Both desktops start automatically on TTY1 after login (no display manager);
see the `~/.bash_profile` setup in `kanebo-install`.

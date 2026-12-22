# Kanebo OS Rust helpers

The Kanebo OS scripts and MacShell Python helpers are implemented as a small
Rust workspace. Compiled binaries are checked into `kanebo-profile/airootfs`
so the archiso build does not need a Rust toolchain.

## Crates

| Binary | Source | Replaces |
| --- | --- | --- |
| `kanebo-fetch` | `crates/kanebo-fetch` | `/usr/local/bin/kanebo-fetch` |
| `kanebo-boot-mode` | `crates/kanebo-boot-mode` | `/usr/local/bin/kanebo-boot-mode.sh` |
| `genius-lyrics` | `crates/genius-lyrics` | `MacShell/genius-lyrics.py`, `MacLock/genius-lyrics.py` |
| `spotify-canvas` | `crates/spotify-canvas` | `MacLock/spotify-canvas.py` |
| `macshell-make-sounds` | `crates/macshell-make-sounds` | `hypr-macshell/scripts/macshell-make-sounds.py` |
| `enable-sleep-lock` | `crates/enable-sleep-lock` | `MacLock/enable-sleep-lock.sh` |
| `fixfont` | `crates/fixfont` | `MacShell/fixfont.py` |

The QML, shell hooks, and archiso profile files that cannot be replaced by a
binary (for example `profiledef.sh` and `customize_airootfs.sh`) stay in their
native language.

## Build

```bash
cargo test --release
./build.sh
```

`build.sh` runs `cargo build --release --locked`, installs the binaries into
their destinations under `kanebo-profile/airootfs`, and refreshes
`hypr-macshell/scripts.zip`. Commit the rebuilt binaries together with the
source change.

The release binary is dynamically linked against the system glibc, matching
the Arch Linux packages in the ISO.

## Usage notes

- `fixfont` is a development helper: run it from the MacShell config directory
  (`fixfont [--dry]`) to patch `font.family: Fonts.forWeight(font.weight, ...)`
  binding loops.
- The MacShell helpers are invoked directly from QML and installer scripts and
  no longer require `python3` or `numpy`.

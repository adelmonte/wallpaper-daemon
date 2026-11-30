# wallpaper-daemon

Efficient animated wallpaper daemon for Wayland, controlled at runtime.

This is a renamed and maintained fork of [awww](https://codeberg.org/LGFae/awww)
(formerly swww) by Leonardo Gibrowski Faé. It keeps awww's protocol, features and
command-line interface; only the names changed:

| awww | wallpaper-daemon |
| --- | --- |
| `awww-daemon` | `wallpaper-daemon` |
| `awww` | `wallpaper` |
| `AWWW_TRANSITION*` | `WALLPAPER_TRANSITION*` |
| `~/.cache/awww` | `~/.cache/wallpaper-daemon` |
| `$WAYLAND_DISPLAY-awww-daemon.sock` | `$WAYLAND_DISPLAY-wallpaper-daemon.sock` |
| layer namespace `awww-daemon` | layer namespace `wallpaper-daemon` |

## Requirements

- a compositor that implements `wlr-layer-shell` (it will not run on GNOME)
- [lz4](https://github.com/lz4/lz4)
- [dav1d](https://code.videolan.org/videolan/dav1d), only when built with AVIF support

## Install

Arch Linux:

```
cd packaging && makepkg -si
```

From source (Rust 1.89 or newer, `wayland`/`wayland-protocols` for the build,
`scdoc` for the man pages):

```
cargo build --release --all-features
./doc/gen.sh
```

Put both `target/release/wallpaper` and `target/release/wallpaper-daemon` in your
`PATH`. Shell completions are generated into `completions/`, man pages into
`doc/generated/`.

## Usage

```
wallpaper-daemon &
wallpaper img path/to/image.png
wallpaper img -o DP-1 path/to/image.gif --transition-type wipe --transition-angle 30
wallpaper clear 1e1e2e
wallpaper query
wallpaper kill
```

Transitions: `none`, `simple`, `fade`, `left`, `right`, `top`, `bottom`, `wipe`,
`wave`, `grow`, `center`, `any`, `outer`, `random`. Their defaults can be set with
the `WALLPAPER_TRANSITION`, `WALLPAPER_TRANSITION_STEP`,
`WALLPAPER_TRANSITION_DURATION`, `WALLPAPER_TRANSITION_FPS`,
`WALLPAPER_TRANSITION_ANGLE`, `WALLPAPER_TRANSITION_POS`,
`WALLPAPER_TRANSITION_BEZIER` and `WALLPAPER_TRANSITION_WAVE` environment
variables. See `wallpaper --help`, `wallpaper img --help` and the man pages for
everything else, and [example_scripts](./example_scripts) for scripting ideas.
A systemd user unit is in `contrib/systemd/`.

The daemon restores the last image per output on startup from its cache;
pass `--no-cache` to start blank.

## Image formats

BMP, DDS, OpenEXR, Farbfeld, GIF (animated), Radiance HDR, ICO, JPEG, PNG
(animated), PNM, QOI, SVG, TGA, TIFF and WebP (animated) are always built in.
AVIF (`--features avif`, needs dav1d) and JPEG XL (`--features jxl`) are optional;
`--all-features` enables both.

## License

GPL-3.0, like upstream awww. See [LICENSE](./LICENSE).

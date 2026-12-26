[![Stand With Ukraine](https://raw.githubusercontent.com/vshymanskyy/StandWithUkraine/main/banner2-direct.svg)](https://stand-with-ukraine.pp.ua)

# Hyprland Per-Window Keyboard Layout Manager

![](https://img.shields.io/crates/d/hyprland-per-window-layout)
![](https://img.shields.io/github/issues-raw/coffebar/hyprland-per-window-layout)
![](https://img.shields.io/github/stars/coffebar/hyprland-per-window-layout)
![](https://img.shields.io/aur/version/hyprland-per-window-layout)
![](https://img.shields.io/crates/v/hyprland-per-window-layout)

Automatic keyboard layout switching for Hyprland - each window remembers its own keyboard layout.

## Features

- 🚀 **Zero configuration** - works out of the box
- 🧠 **Per-window memory** - each window maintains its layout
- ⚡ **Lightweight** - minimal resource usage (Rust)
- 🔧 **Optional configuration** - set default layouts per application

## Use Cases

- **Developers**: Code in English, chat in native language
- **Multilingual users**: Seamless switching between languages
- **Power users**: Consistent layouts across applications

**Requirements**: At least 2 keyboard layouts in hyprland.conf

## Installation

### From [AUR](https://aur.archlinux.org/packages/hyprland-per-window-layout) (Arch Linux)

```bash 
# e.g.
yay -Sy && yay -S hyprland-per-window-layout
```

Add to hyprland.conf:
```
exec-once = /usr/bin/hyprland-per-window-layout
```

### From Cargo

```bash
cargo install hyprland-per-window-layout
```

Add to hyprland.conf:
```
exec-once = ~/.cargo/bin/hyprland-per-window-layout
```

### Gentoo

Activate wayland overlay as described in [README](https://github.com/bsd-ac/wayland-desktop#activate-overlay-via-eselect-repository), allow **~amd64** keyword and then install it:

```bash
# emerge --ask gui-apps/hyprland-per-window-layout
```

### From Source

```bash
git clone https://github.com/coffebar/hyprland-per-window-layout.git
cd hyprland-per-window-layout
cargo build --release
mkdir -p ~/.local/bin/
cp target/release/hyprland-per-window-layout ~/.local/bin/
```

Add to hyprland.conf:
```
exec-once = ~/.local/bin/hyprland-per-window-layout
```

## Configuration

Optional. See [configuration.md](configuration.md) for setting default layouts per application.

## Contributing

Bug reports and PRs are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

Tested on Hyprland v0.50.

## Optional kitty quick access terminal support

With on-demand keyboard focus, the dropdown can remain visible while
another window receives input. To give it a separate layout, copy
[the watcher](examples/kitty_focus.py) to a persistent location and add
the following line **only** to kitty's `quick-access-terminal.conf`,
replacing the path with the absolute path to your copy:

```conf
kitty_override watcher /absolute/path/to/kitty_focus.py
```

Restart the quick access terminal process. Hiding it is insufficient.
Leave the dropdown open, change its layout and click back and forth
between it and a regular window. Each should restore its own layout.

The watcher uses kitty's embedded Python and calls Hyprland's Lua
event dispatcher via `hyprctl` on OS focus changes. All dropdowns share
one layout. If the daemon starts while the dropdown already has focus,
leave and re-enter it once. Removing the line and restarting the dropdown
disables the watcher. The prototype was tested on Hyprland 0.57.2 and
kitty 0.51.1. Older dispatch syntax is not supported by this example.

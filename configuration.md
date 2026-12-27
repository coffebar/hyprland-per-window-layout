# Configuration

## Reason to have configuration

This program can be used without a configuration file. But you may want to have a configuration file to:

- Set up a keyboard layout for a specific window classes

## Configuration file

Create a file
~/.config/hyprland-per-window-layout/options.toml

Example configuration file:

```toml
# list of keyboards to operate on
# use `hyprctl devices -j` to list all keyboards
keyboards = [
  "lenovo-keyboard",
]

# layout_index => window classes list
# use `hyprctl clients` to get class names
[[default_layouts]]
1 = [
    "org.telegram.desktop",
]
```

This example will set your second layout for the Telegram by default.

1 - is a layout index. In case of this input configuration:
```
input {
  kb_layout = us,es,de
  ...
```
*us* index is 0, *es* index is 1, *de* index is 2.

Note, *keyboards* section is required for default_layouts feature.

Here is more complex example if you have 3 layouts and 2 keyboards:

```toml
# list of keyboards to operate on
# use `hyprctl devices -j` to list all keyboards
keyboards = [
  "apple-magic-keyboard",
  "lenovo-keyboard",
]

# layout_index => window classes list
# use `hyprctl clients` to get class names
[[default_layouts]]
1 = [
    "org.telegram.desktop",
    "discord",
]
2 = [
    "firefox",
]
```

## Kitty quick access terminal

**This example requires Hyprland’s Lua configuration** and a version of
`hyprctl` that accepts `hl.dsp.event(...)`. The legacy `hyprland.conf`
dispatcher syntax in the installation examples will not work here.

Run one instance of this daemon. Copy [kitty_focus.py](examples/kitty_focus.py)
to a permanent location. In `~/.config/kitty/quick-access-terminal.conf`
only, set the following options, replacing the watcher path with your
absolute path. Keep a single copy of each setting.

```conf
# Let other windows receive input while the dropdown stays visible.
focus_policy on-demand
grab_keyboard no
hide_on_focus_loss no
# Match the watcher's context so closing the layer releases focus.
app_id kitty-quick-access
kitty_override watcher /absolute/path/to/kitty_focus.py
```

Save your work and exit all dropdown sessions. Hiding the terminal does
not reload the watcher. Start it again with `kitten quick-access-terminal`.
Switch layouts and click between the visible dropdown and a regular window.
Each should restore its own layout. If you restart the daemon while the
dropdown has focus, leave and re-enter it once. Remove the watcher line
and fully restart the dropdown to disable the integration.

### Named focus events

The watcher runs in kitty’s embedded Python. Other clients can send the
same custom events with their own nonempty, stable name, for example:

```sh
# Send on keyboard focus gain and loss respectively, not on visibility changes.
hyprctl dispatch 'hl.dsp.event("hpwl:focus:kitty-quick-access")'
hyprctl dispatch 'hl.dsp.event("hpwl:blur:kitty-quick-access")'
```

Each name has a separate in-memory layout until the daemon exits. Clients
sharing a name share a layout. Only the focused name can release focus via
`hpwl:blur:<name>` or a matching `closelayer` namespace. Release restores
the latest regular window if available and keeps the named layout.

# Roof

Roof is the shell of [Luft](https://luft.computer): the wallpaper, the taskbar and everything else around your windows. Each part is its own [Adler](https://github.com/Lantharos/Adler) layer-shell surface, and Roof talks to the compositor only through Wayland.

| Crate | What it is |
| --- | --- |
| `roof` | Starts every part of the shell, and IBus for input methods such as Mozc |
| `roof-wallpaper` | The wallpaper picked in Settings, for light and dark style |
| `roof-taskbar` | Pinned, starting and open apps, which hop when they start and open files dropped on them, Start, whose apps drag out to other apps as their desktop entries, the keyboard layout, tray apps, quick settings, notifications, the calendar, window title bars, whose menu can enlarge X11 apps that never learned to scale, and the shortcuts that open them, written in TSX |
| `roof-keyboard` | The on-screen keyboard, shown when a text field is focused on a touchscreen or when it is turned on in Settings, with layouts, emoji and accented letters, written in TSX |
| `roof-lock` | The lock screen on every display, with the clock, the unlock prompt, fingerprint unlocking, notifications, media controls and what the keys change, the battery, the glass picked in Settings and the keyboard layout, power and accessibility menus |
| `roof-guard` | Dims the screen after the idle time picked in Settings and locks it once dark, telling the brightness keys through `com.lantharos.Roof.Idle`, locks before sleeping and when asked through `org.gnome.ScreenSaver`, and restarts the lock screen if it stops. Asks before an app takes every shortcut, hands activation tokens to processes the app in front started through `com.lantharos.Roof.Activation`, and opens the screen picker, the colour picker and permission dialogs for luft-portal through `com.lantharos.Roof.Capture` and `com.lantharos.Roof.Access` |
| `roof-osd` | The media, brightness, power, accessibility, launcher and custom keys picked in Settings, and the pop-up that shows what they changed, over the lock screen too |
| `roof-switcher` | The keyboard layout switcher, which lists the layouts and input methods picked in Settings, most recently used first, while the switch shortcut is held |
| `roof-windows` | The window switcher on Alt+Tab, with a live picture of each window, most recently used first, and Alt+Above Tab for the windows of the app in front |
| `roof-dim` | The fade to black before the session locks itself |
| `roof-session` | The dialog that confirms signing out, restarting or powering off |
| `roof-prompt` | The dialogs that ask the person to allow something or pick a display or window to share or control, and the colour picker with its loupe over every display |
| `roof-settings` | Reads the settings the shell follows, such as the light or dark style |
| `roof-status` | Follows system state several parts show, such as the battery |

## Try it

Roof builds against Adler checked out beside it, and its TSX parts need Bun.

```sh
git clone https://github.com/Lantharos/Adler ../adler
bun install && cargo build
```

Run it inside [Kestrel](https://github.com/Lantharos/Kestrel), together with an app:

```sh
PATH=$PWD/target/debug:$PATH kestrel sh -c "roof & gtk3-widget-factory"
```

## License

MIT or Apache 2.0, at your choice.

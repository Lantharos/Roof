# Roof

Roof is the shell of [Luft](https://luft.computer): the wallpaper, the taskbar, the lock screen and everything else around your windows. Each part is its own [Adler](https://github.com/Lantharos/Adler) program, and Roof talks to the compositor, [Kestrel](https://github.com/Lantharos/Kestrel) through Wayland. The extension service uses a private socket for graphics, panel placement and typing. It supplies input sounds to Kestrel and file actions to Rover over the session bus.

## Try it

Roof builds against Adler checked out beside it, and its TSX parts need Bun.

```sh
git clone https://github.com/Lantharos/Adler ../adler
bun install && cargo build
kestrel sh -c "target/debug/roof & gtk3-widget-factory"
```

[The Vulkan compositor](https://docs.luft.computer/inside/desktop/vulkan-compositor/#roof) lists what each part does.

## Layout

| Path | Holds |
| --- | --- |
| `crates/roof` | `roof`, which starts every part, or the login screen with `--greeter` |
| `crates/desktop` | The shell, the wallpaper and the on-screen keyboard |
| `crates/security` | The lock and login screen, the guard, the prompts and signing in, each in a process of its own |
| `crates/system` | The settings, system state and translations every part shares, the feeds only the interface parts use, the notices about the system and the night light |
| `app` | TSX the parts share |

`roof` starts the parts it finds beside it, so a system install puts them all in `/usr/libexec/roof` and links `/usr/bin/roof` to the one there.

## License

Roof is licensed under the GNU General Public License, version 3 or later ([`LICENSE`](LICENSE)).

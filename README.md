# Roof

Roof is the shell of [Luft](https://luft.computer): the wallpaper, the taskbar and everything else around your windows. Each part is its own [Adler](https://github.com/Lantharos/Adler) layer-shell surface, and Roof talks to the compositor only through Wayland.

| Crate | What it is |
| --- | --- |
| `roof` | Starts every part of the shell |
| `roof-wallpaper` | The wallpaper picked in Settings, for light and dark style |
| `roof-taskbar` | Open windows, written in TSX |

## Try it

Roof builds against Adler checked out beside it, and the taskbar needs Bun.

```sh
git clone https://github.com/Lantharos/Adler ../adler
bun install && cargo build
```

Run it inside [Kestrel](https://github.com/Lantharos/Kestrel), together with an app:

```sh
kestrel sh -c "target/debug/roof & gtk3-widget-factory"
```

## License

MIT or Apache 2.0, at your choice.

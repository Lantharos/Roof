# Roof

Roof is the shell of [Luft](https://luft.computer): the wallpaper, the taskbar, the lock screen and everything else around your windows. Each part is its own [Adler](https://github.com/Lantharos/Adler) program, and Roof talks to the compositor, [Kestrel](https://github.com/Lantharos/Kestrel), only through Wayland.

## Try it

Roof builds against Adler checked out beside it, and its TSX parts need Bun.

```sh
git clone https://github.com/Lantharos/Adler ../adler
bun install && cargo build
PATH=$PWD/target/debug:$PATH kestrel sh -c "roof & gtk3-widget-factory"
```

[The Vulkan compositor](https://docs.luft.computer/inside/desktop/vulkan-compositor/#roof) lists what each part does.

## Layout

Each part of the shell is a crate in `crates`, named `roof-<part>`, with its TSX interface in `app`. Code the parts share is in `app` at the top.

## License

Roof is licensed under the GNU General Public License, version 3 or later ([`LICENSE`](LICENSE)).

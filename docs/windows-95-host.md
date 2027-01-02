# The window host for Windows 95

`crates/uui-platform-win9x` opens windows that are all ours, frame and all, from Windows 95 to 11, with the same program. It has no
standard library and needs only functions that Windows 95 has. `uui-platform-win32` stays for a tree inside a window of somebody else, with
accessibility and popups of their own.

## A program

`demo/` is a mail program made only of components of the library, with six themes in its menu: `demo/src/mail.rs` is the app, which knows nothing of
Windows, `demo/src/main.rs` gives it a window, and `demo/build.sh` makes `mail.exe` (1.3 MB).

```rust
let window = Window::open(&Options { title: "Mail", size: (960, 680), ..Options::default() }, ui, Some(frame), Box::new(|ui, event| { /* … */ }));
run();
```

`frame` is the `WindowFrame` in the tree: the window moves and changes its size by it, and its buttons work by themselves.

`Options::outside` puts menus, lists and tooltips in windows of their own, which may go out of the first. `Options::bar` is a bar of the desktop: over the
other windows, not in the taskbar, and with the keyboard only while a menu of it is open; then the program that was in use has it back.
`run_every` calls the program now and then. The Universal Shell (`D:\Projects\universal-shell`) is made with the three.

**The line around a window of round corners** (2027-01-01): the systems that have such windows draw it translucent, outside of what the window paints. Drawn over the window in a colour of its own it is a light line
that none of them has. With `Window::set_translucent_line` the pixels right outside the window are read from the screen, and the line and the softened corners are made of them. They are read when the window moves or comes to
the front; what changes behind it without that is only seen at the next `Window::look_around`, which the app calls now and then.

**Shadows and round corners of menus, lists and tooltips** (2027-01-01): the window of one that has them is larger than it, by the reach of its shadow, and is painted over a picture of what it covers, read from the
screen when it opens. What is ours around it (the window it is of, and the menus before it) is painted again each time, so that only what belongs to other programs may become old while it is open. A press on the shadow is one
outside of the menu, and closes it. On a display of 256 colours there is no shadow, and the window is cut to the shape, as before. To read the screen costs time on some displays: not measured on the real machine yet.

**Glass** (2027-01-01): `Window::set_glass` makes some colours of a window and of its menus let through what is behind, blurred or clear; how is in `docs/x11-host.md`. The window of the emulator shows all of it. How long it takes on a real
machine of that time is not measured.

## On a real machine

A thin client with a Geode at 200 MHz (limited by its BIOS), 512 MB, Windows 95 OSR2, 1024 x 768 in 16 bits with a VESA driver; window of 960 x 680,
2026-12-30. From the input to the pixels, in ms, median / worst:

| | Material | Windows 95 |
|---|---|---|
| from nothing to the first picture | 175 | 170 |
| all painted again | 98 / 109 | 73 / 74 |
| the pointer over another mail | 7.1 / 8.0 | nothing changes |
| another mail opened | 54 / 60 | 29 / 31 |
| the list scrolled by a notch | 22 / 39 | it all fits |
| another theme, going through the six | 98 / 121 | 86 / 92 |

`mail times theme:N` measures it and writes `MAIL.TXT` in the folder where it was started. With the program of the first proof of concept, of its own engine, all of the
window took 137 ms to draw without the copy to the screen.

## What it does not have yet

- Accessibility, and scales other than the one that the app gives to the tree.
- Shadows of the windows themselves: they move, and what is behind them would have to be read again at each step.
- A theme that follows the colours of the system.

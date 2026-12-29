# Right to left

Right-to-left (RTL) support in the engine, the components, the themes and the hosts, as it is built since 2026-12-24, when Eric asked for it. What
is marked **[P]** changes what an app sees and waits for his word. The limits of cost that were missed are in §8, with their numbers, and where the
code left the first design is in §9.

Words: **physical** is what is on the screen, x growing to the right. **Logical** is what the components see, x growing from the *start* edge.
Left to right (LTR), both are the same.

## 1. The model: one mirror at the door of `Ui`

Components, themes, layout, hit test, damage and motion stay as they are, in one space where the start is at small x. `Ui` is the only
door between that space and the host, and turns x over there. With `W` the width of the window (`Ui::size`, never `Target::bounds`,
which is that of the popup under an `Offset`):

| what | mirrored |
|---|---|
| edge | `W - x` |
| rectangle | `[W - r2, r1, W - r0, r3]` |
| pointer, or any index of a pixel | `W - 1 - x` |
| sixteenths of a shape | `16 W - x` |
| horizontal distance (slide, offset of a popup) | `-dx` |

All are exact integers and undo themselves, so damage and partial repaint stay exact.

**Why not start and end in every container:** layout, hit test and nearly every painter use `r[0]` and `r[2]`, in some 20 crates. All would change, LTR would
pay for it, and each new component could get it wrong. With the mirror nearly all of the places needed no edit, and LTR pays one branch for each paint and each event.

**What the mirror does not solve**, and sections 3 to 5 do: text, the arrow keys inside text, and drawings that keep their side.

**A subtree of another direction:** there is none. One `Ui`, one direction, the window frame included. What covers most of the need:

- text has its own direction, line by line (§3), so code, paths, numbers and Latin fields are right in an RTL window;
- a drawing keeps its side with `upright` (§2);
- a host may put a second `Ui` beside the first.

Every rectangle kept is of the window, so an island would have to turn over at each crossing (paint, hit, events, damage, slides,
accessibility). Media controls and number pads that must stay LTR are out of this round (§10).

## 2. The interface

```rust
pub enum Direction { #[default] Auto, Ltr, Rtl }   // uui-bidi, re-exported by uui-core

ui.set_direction(Direction::Rtl);      // what the app says; Auto follows the host
ui.set_host_direction(true);           // what the host says; false until it does (in bindings/web, `Look.rtl`)
ui.is_rtl();  env.is_rtl();            // what holds now

TextField::new(..).direction(Direction::Ltr);        // of the text, not of the control
TextArea::new(..).direction(Direction::Ltr);         // of every paragraph
env.draw_text(t, role, Run::from(s).direction(Direction::Ltr), r, align, color);
```

It is the model of `set_motion` and `set_system_motion`. A change does what `set_scale` does: light layers close, movements are forgotten, all is laid out again.

- **The host tells only what the program or the page declares**, never the language of the system: an English app on an Arabic Windows stays LTR.
  Microsoft documents the same for its own apps: the direction is not taken from the display language [MS-RTL]. `uui-platform-win32` offers
  `system_right_to_left()` for an app that wants to ask.
- **Direction of a text (`Auto`):**
  1. without any character of an RTL script (nor a control that sets a direction), it is LTR and *nothing else runs*;
  2. otherwise the first strong character decides (UAX #9, P2 and P3); U+200E, U+200F and U+061C are strong;
  3. without any strong character it is drawn **in the order it was written**, LTR, whatever its digits, and UAX #9 does not run;
  4. with a control that embeds, overrides or isolates, and no strong character that P2 counts: that of the `Ui`, and UAX #9 runs.

  Rules 1 and 3 are ours **[P]**. They keep `-5`, `50%`, `+972 3 555` and `Ctrl+Shift+S`, and as much `-۵`, `۵۰٪`, `+۹۸ ۲۱ ۱۲۳` and `+٩٨ ٢١ ١٢٣`, as written in an RTL window, with no code in the number, date
  and menu components. UAX #9 would reverse the groups of a phone or card number divided by spaces, and Apple asks never to reverse one [HIG]. A paragraph forced to LTR would not be enough: between Arabic-Indic digits
  (class AN) a space takes the direction of the digits (N1), and the groups still change places. The cost: `10:00 - 12:00` alone reads LTR, in any digits, and a minus stays at the left; an app that wants the other
  order gives `Direction::Rtl` (UAX #9 then runs) or puts one of the marks of rule 2 in the text. `Direction::Ltr` does not turn rule 3 off. A number inside a sentence follows UAX #9, as in any other program.
- **Alignment follows the `Ui`, not the text:** `Align::Start` is the right side in RTL, for labels, cells and fields alike. Apple asks for it in lists and in
  texts of one or two lines [HIG]. For three lines or more it asks for the side of the language: that is §10.
- **Names [P]:** `left`, `right`, `pl`, `mr`, `rounded_l`, `Side`, `Corners::tl`, `Anchor::LeftEdge` and the like mean start and end. `uui-view` has the
  names of Tailwind (`ps`, `pe`, `ms`, `me`, `start`, `end`, `text_start`, `text_end`), the same functions; `rounded_*` and `border_*` have no such names. There is no way to ask for a physical left.
- **A menu at the pointer:** `Anchor::At` is a pixel and not an edge, so its corner is on the pixel of the pointer in both directions.
- **What keeps its side:** one function in `uui-scene`, used by the engine for text, by `draw_icon`, by the ticks of the themes and by apps:

```rust
/// Paints with `paint` what must not be turned over: it goes to the mirrored place of `r`, as it is drawn.
pub fn upright(t: &mut dyn Target, r: Rect, paint: impl FnOnce(&mut dyn Target));
```

It asks `Target::mirrored()` (false by default). When false it calls `paint(t)`; otherwise it puts a second `Mirror`, about the axis of `r`, in between: two
turns are a move. Images are upright by default [HIG]: `Mirror::image` moves the place and leaves the pixels. In a mirrored window of Windows, bitmaps and icons turn over by default, and Microsoft advises against it only for
those with text, a logo or a clock [MS-WIN]: for the Windows themes, upright is a choice of ours, and `ORIGEM.md` says so.

**Coordinates of the public functions are physical**, so hosts and tests need no arithmetic. They turn over in or out: `pointer_move`, `pointer_down`, `pointer_up`, `wheel`, `take_damage`,
`take_damage_in`, `take_slides`, `popups`, `set_layer_room`, `open_layer` (its anchor), `rect`, `visible_part`, `access`, `access_text`, `cursor` (`SizeDown` and `SizeUp` change places). Each
becomes a thin public function over an internal one in logical space; **the inside never calls a public one that turns over**, or it would turn twice. What a `Widget` sees (`cx.rect`, events, `Paint`, `Scaffold::layout`) is logical.

`WindowFrame` follows the same rule. A private `hit` works in logical space, and `event` uses it. The public `hit_test` takes and gives physical
values: it turns x about the rectangle it is given, calls `hit`, and changes the sign of `Resize(h, _)`. A host does not turn them again.

`resize` keeps the room as the host gave it, and moves the kept pointer by the change of width. After a change of direction, or of width in an RTL window, the component
under a pointer that stands still is told, because it may be another.

### `Mirror` in `uui-scene`

- It goes nearest to the host target, under `Scaled`, which notes patterns by their origin. `paint` reads `t.clip()` after it is in place.
- Shapes are turned over whole: `shape.mirrored(sum).draw(self.target); true`. Never pass on the shape as it came. `Arc` and `Sweep`: `from' = -(from + sweep)`.
  A horizontal gradient swaps its colours, but for one a single column wide, which always shows the first; a pattern turns its bits and its origin, corners swap.
- `Mirror::pattern` notes by itself that a pattern was drawn when its origin is `(0, 0)`: under `upright` the origin reaches `Scaled` changed already, and a slide would move a pattern that has to stay.
- **Glyphs are not copied.** `Target` has `mask_back(x, y, mask, color)`: the mask with each row read from the right. `Mirror::mask` moves the place and calls `mask_back` of its target; `Mirror::mask_back` moves the place and calls
  `mask`. Text goes through two mirrors, so its glyphs reach the renderer by the usual `mask`, with the same bytes. Only the rows of coverage of the rare shapes end in `mask_back` of a renderer, and there the default serves:
  it reads the bits, `A8` or `A1`, into pieces of 128 bytes on the stack, one row high, and calls `self.mask`.
- A wrapper that only moves or clips (`Scaled`, `Offset`, `Cut`, `Thin`, `Still`, `Counter`) forwards `mask_back`; one that forgets draws the same, slower. One that changes the coverage (the veils of iOS and WinUI)
  keeps the default, or it would lose its opacity.
- Every wrapper forwards `mirrored()`, as it does `scale()`, the veils too. Here forgetting is an error, and a test looks for it in the source of every crate.

## 3. Text

### Where it is

The crate `uui-bidi` (`no_std`, `alloc`, no `unsafe`, integers only, no dependency) has the levels, the order, the mirrored characters and the Arabic forms. **`Env` calls it, never a `TextEngine`**: the UniversalBox
personalities use the engines directly and decide order and shape for their guests. The engines receive the text in visual order and draw it from left to right, as any other.

### The way without RTL text

`uui_bidi::plain(text)` looks at the bytes only: eight at a time while they are ASCII, and then one comparison for each below `0xD6`, the first of U+0590 in UTF-8. From it on, only these stop it:

| first bytes | what |
|---|---|
| `D6 90` on, `D7`..`DF`, `E0 A0`..`E0 A3` | U+0590 to U+08FF; Armenian, before it, passes |
| `E2 80 8F`, `E2 80 AA`..`AE`, `E2 81 A6`..`A9` | RLM, embeddings, overrides, isolates |
| `EF AC`..`EF B7`, `EF B9`..`EF BB` | presentation forms (a little more than needed) |
| `F0 90 A0`..`BF`, `F0 9E A0`..`BF` | RTL scripts of plane 1 |

CJK, `…` and emoji of other blocks pass. A plain text with `Auto` or `Ltr` gives the text engine exactly the calls it had before there was RTL, with no table and no memory.

### The way with it

1. **Paragraph:** UAX #9 of Unicode 18.0.0 (revision 52): P, X with isolates, W, N with bracket pairs, I. Always of the whole paragraph, never of a line or a slice. Levels are one byte for each character.
2. **Arabic forms**, by the joining types and the ligatures of lam and alef, over the paragraph and inside one level run (UAX #9 §3.5). A line broken inside a word **keeps the forms of the unbroken word**, as
   CSS Text 3 asks. So the width of a piece is always the sum of its advances, and neither `wrap` nor the ellipsis measures again. A lam-alef is never broken.
3. **Line:** L1 and L2 on its range, then L4 (mirrored characters). Controls are dropped: some fonts draw them (measured: 38 pixels for an RLI in Segoe UI). They still part the line while it is
   put in order, or two isolates side by side would change places. A base stays before its marks.
4. Result: the visual text, and for each glyph its bytes, its place there, its level and its caret clusters.

**Two units**, both in `uui-bidi`:

- **Caret cluster:** what an arrow crosses. A base of a Hebrew or Arabic block (U+0590 to U+08FF and the presentation forms) takes the combining marks, the ZWNJ and the ZWJ after it. A control of direction goes with the cluster before it,
  whatever its base; at the start of the text, or after a line break, it is a cluster of no width. Everything else is one character, as before RTL, so `e` + U+0301 is still two.
- **Glyph:** what is drawn as one. It is one caret cluster, but for lam and alef, which are two in one glyph. Its string is the ligature, then the marks of the lam, then those of the alef. The advance is divided in equal parts among its caret
  clusters, the first one at the right; `x_of`, `byte_at`, `cell` and `spans` go by these parts, and a selection of half of it is cut by the clip.

`wrap` and the ellipsis never divide a glyph.

`Env` keeps the last **8** resolved paragraphs: a copy of each text, to compare, and its glyphs. They serve the lines of one paragraph, the calls that follow each other for one text, and the texts of a row, which a layout measures more than
once. They do not serve a label from layout to paint: the whole tree is laid out first, so a label is resolved in each. `Env` also keeps the lines of the last text of several paragraphs that was wrapped, because a text area wraps its whole text at
each event and paint. Both are empty while no RTL text was seen. `Env::resolves` counts, and `uui-bench time arabic` tells: with one paragraph kept, a layout and paint of 500 components resolved 1,775 texts, and now 431; a turn of the wheel in an Arabic text of
25,000 letters took 14 ms, and now 0.12.

`Run` carries the whole paragraph, the range of the line, whether the line was broken there, and the direction. It converts from `&str`, `&String`, `&Box<str>` and `&Cow<str>`, so a call
with a text is as it always was. `Run::line` finds the paragraph and whether the line was broken by itself. What paints many lines (a text area, `uui_controls::draw_lines` for labels and dialogs) looks up a `ParagraphSpan` once for each paragraph:
it has where the paragraph is and whether it is plain. With it a line of a plain paragraph costs only itself, and `Run::line`, which looks for the paragraph each time, is for who has one line. The generic functions are thin shells over one that takes a `Run`, or the module would grow.

### Tables

Made by `crates/uui-bidi/tables.py` (`python -I`, reads the files of Unicode 18.0.0 from a folder it is given) and versioned as Rust:

| table | format | entries | bytes |
|---|---|---|---|
| class, all planes, defaults of unassigned characters included | `u32`: first character `<< 8` + class; each holds up to the next | 1,272, and 128 bytes for ASCII | 5.2 K |
| mirrored characters, and which of them open a bracket | `(u16, u16)` pairs, and a list | 438, 65 | 1.9 K |
| Arabic forms | from U+0621: first form (as an offset) and joining type | 76 letters, 242 forms | 0.4 K |

The marks have no table: they are the characters of class NSM.

ASCII, Hebrew and Arabic are found without a search. The Unicode data has a permissive licence (Unicode License V3) that asks for its notice wherever the data goes:

- the first line of the generated tables is `// SPDX-License-Identifier: MPL-2.0 AND Unicode-3.0`, with the copyright line below; `sample.txt`, which is copied data, starts with the same as comments;
- `ORIGEM.md` of the crate has the whole licence in a block with its "Copyright" line, which `docs/site/build.mjs` looks for;
- in `build.mjs`, `uui-bidi` is in `PORTED`, and the expression that finds ported files has `Unicode`, or a crate without an entry would pass in silence;
- `bindings/winforms/THIRD-PARTY-NOTICES.txt`, the file that travels with `uui.dll`, has the licence.

### Arabic letters: presentation forms, on every host

Forms U+FB50 to U+FDFF and U+FE70 to U+FEFC, one glyph each. **No Uniscribe**, not even where it exists: one path for all, and the glyph cache stays. Measured on Windows 11 on 2026-12-24:

- five faces of GDI draw each form with the pixels and the advance of the joined letter;
- Chrome gives the same widths to runs and to summed forms;
- a form with its vowel marks has the advance of the joined letter with them in five faces, **but GDI puts the marks elsewhere**: with weight 400 a shadda with a tanween falls in one blob in Tahoma, Arial and Microsoft Sans Serif, and with 700 every mark of
  Segoe UI is far from its letter, too high and to the left.

So for a form with marks `uui-text-gdi` draws the letter itself with its marks, between U+200D on the sides where it is joined (`uui_bidi::to_shape`), which GDI shapes and marks well. It keeps the form where the two widths differ by more than a pixel (or 1/16 of
the height), as on a system that does not shape. The marks of a lam with an alef are written after the ligature, so from a tanween of fatha on they are taken as of the alef, and the others as of the lam. The page keeps the forms: Chrome puts the marks right over
them, at 400 and 700, and drops the U+200D at the end of a text, so an initial letter would come out alone.

| case | what happens |
|---|---|
| a face lacks a form | the engine looks in the next face, as for any character |
| no face has it | it draws the base letter (`uui_bidi::base_of`): unjoined, readable. On the page a form is missing when its box is that of U+FFFF: Firefox writes the number of the character inside |
| no face has the letter: a western Windows 95 | the box of the font, as for any script without a font. Which faces of 95 have the forms is to be measured on `poc/w95` |
| a bitmap face of Windows that is neither of Hebrew nor of Arabic (MS Sans Serif in the 9x theme) | the next faces are asked first: GDI puts letters of another font in it, thin at 13 pixels bold, with a he that reads as a het |
| a letter without forms (some of Pashto, Kurdish, Uyghur), Syriac, N'Ko | right order, unjoined |

**Marks:** both engines take a base of the Hebrew and Arabic blocks and the marks after it as one glyph, with its short text as the key; the test is one of `uui-bidi`. A lone mark would have a width of its own (19 pixels for a fatha). With `dx`, the advance of
the glyph is the sum over its units. Any other base goes one character at a time: only a character from U+0590 on makes an engine look at the next one, so ASCII pays nothing and LTR drawing does not change. In a line from right to left a mark over any other
character is drawn after it all the same (UAX #9, L3), and the line is not broken between them; a mark over nothing has a U+00A0 of its own. Without this it would land on the next letter. Latin letters with loose
accents are §10. On the page this has a second host call, `cluster(font, ptr, len, …)`, beside `glyph` and with the same body; the canvas is pinned to `textAlign = 'left'` and `direction = 'ltr'`, again after each change of size. In `uui-text-gdi`,
U+0590 to U+06FF and the forms have direct tables, made at the first use, as ASCII has: the search was 18 % of a frame on a slow machine (`windows-95.md`).

**Digits** are drawn as given. Turning `5` into `٥` is the work of who formats the number.

### Ellipsis and wrap

The text is cut in logical order, by whole glyphs, and `…` takes the direction of the text: it is at its left end when it is RTL. `wrap` stays logical, at spaces, with the advances of the joined forms, and never inside a glyph.

**The spaces where a line was broken hang.** `wrap` leaves them at the end of the line, and a line drawn whole would be pushed by them when its direction is not that of the `Ui`: English in an RTL window, or Hebrew in an LTR one, would lose
the pixels of its first letter. So in a text area, for a line whose direction is not that of the `Ui`:

- the line is aligned by its width without the hanging spaces. On a line that was broken, all of its last spaces hang. On another, only what does not fit in the area: a space typed at the end of a full last line must not push it either;
- the hanging spaces are not drawn. `LineMap` puts them past the visual end of the line, in its own direction, and holds the caret there to the edge of the area;
- paint, caret, press, selection and `AccessLine` take their origin from this one map.

A line of the direction of the `Ui` has its spaces past the end edge, where nothing is. In a plain text in an LTR window they are still drawn there, as before; anywhere else no hanging space is drawn. Labels cut them.

Whether spaces hang depends on the line being the last of its paragraph, so a text area also paints the line above when Enter or Backspace changes that.

### Caret, selection and hit test

`Env::line_map(role, run, room) -> LineMap` (`Env::line` is the height of a line), in logical space (offsets from the start of the line; `room` is the width of the area, for what hangs):

| function | answer |
|---|---|
| `x_of(byte, leading)` | place of the caret |
| `byte_at(x)` | the byte and `leading`: the nearest side of the caret cluster under x. Beside the letters it is the end of the line on that side, by the direction of the line, so a drag over all of a mixed line selects all of it |
| `spans(a, b)` | the rectangles of a selection, from start to end; one in a plain text |
| `cell(byte)` | both sides of a caret cluster |

In an RTL `Ui` the list is turned over with **the width the drawing uses**: `x_of = width64(what is aligned) - nearest64(advances before it)`, for plain and mixed lines alike. `width64` rounds up, and the last entry of a list of edges rounds
to the nearest: with it, a fractional advance (the page, 125 %) would put caret and selection one pixel off the letters. GDI has whole advances and does not show it, so the test uses an engine that has not. This is needed even for plain English in an RTL window: the letters are upright in a mirrored tree, and `left + edges[i]` would be wrong.

- **Caret between two directions:** one bit in `Editor`, `leading`. The caret is by the side of what was just typed or crossed: false after typing, deleting and going forward; true after going back, Home, and a press on the leading half of a letter.
- **At the far edge of a full line** the caret would be drawn out of the area. It is held inside, but for plain text in an LTR window, which is as before.
- **For the host**, `AccessText::x` is where the caret is drawn. `AccessLine::edges` has only the leading side of each character, which between two directions is a word away.
- **Up and Down** keep a visual x.
- **Resting scroll** of a field without the focus shows the start of its text: the far end when its direction is not that of the `Ui`.
- **Password:** the bullets take the direction of the `Ui`, explicitly, and the arrows and Delete go by one character, so neither tells anything about the text.
- The caret goes by caret cluster, so it stops between lam and alef; Backspace removes one character, so a mark alone; Delete removes the caret cluster. Marks, ZWNJ and ZWJ after a letter do not end its word (Persian). Typed direction characters are
  kept in the text and are not stops of the caret.
- **One definition of character and word**, in `uui-bidi` (`src/unit.rs`), re-exported by `uui-core` as the module `unit`: the next and the previous cluster, and whether a character belongs to a word. `edit.rs`, `chip.rs` and `text.rs` of `uui-access-win32` call it,
  so what a reader reads is what the caret crossed. In a text without Hebrew, Arabic or controls of direction it answers as they did before.

## 4. Keyboard

`Ui::key` changes Left and Right over **once**, at the entry, in an RTL `Ui`. So `Key::Left` means *towards the start* for every widget, and the 15 files of components that use it stay as they are: tabs, trees, menus, segments, sliders, calendar, table and the rest.

Only the editor turns it back. One helper of `Editor` says whether an arrow means the previous character or the next: `Key::Left` is the previous one when the direction of the paragraph is that of the `Ui`, and the next one otherwise. Everything
that asks uses it, Ctrl, Alt and Meta with the arrow too. A key the editor does not use goes up to the parents unchanged. There is no method of `Widget` for a component to forget.

- **The direction is the one drawn, and the field tells it.** `Editor` works out `turned`, whether the paragraph is drawn against the `Ui`, by these rules: for a password it is false, because the bullets have the
  direction of the `Ui`, and so the keys do not tell the script of the secret either; for a field with `direction()`, it comes from that; otherwise from `Auto`. An empty line goes as the window.
- **The paragraph is the one with the caret**, between line breaks. The arrows **keep the sense of the first one** until something else moves the caret or changes the text: `Editor` keeps `turned` while only Left and Right come. Without it, a held arrow
  would go back and forth for ever between an English and a Hebrew paragraph. With it, the arrow goes on through both, and in the second one the caret goes against it, as in a run of the other direction. The other arrow goes back the same way.
- **The chips before an editor** are reached from the side of the text where they are, and only from it. `Editor` answers whether the caret is alone at the start side: at byte 0, or at the end of the text when it is `turned`. `ChipField::key` tests
  this for `Key::Left`, in place of byte 0. So with `abc` in an RTL window, the arrow towards the chips crosses `abc` first, and the other one stops at its far end. Backspace stays logical: it removes a chip at byte 0.

| key | |
|---|---|
| Left, Right, with Shift, Ctrl or Alt too | swap |
| Home, End, Page Up, Page Down, Tab, Up, Down, Backspace, Delete, letters | do not |
| Left, Right that nothing used | the host gets them back as pressed |

- **In mixed text the arrows go in logical order**, in the sense above: always one way, never stuck, one stretch selected. Inside a run of the other direction the caret goes against the arrow. Visual movement is §10.
- **A slider** grows towards the end: Left increases it in RTL, as in Flutter's `Slider`. Up always increases.

## 5. Themes

Everything mirrors: the side of the label, scroll bars (to the left), tree lines, submenus, tabs, switches, sliders, linear progress, column order, dialog buttons, side bars, drawers, page slides. What does not:

| what | how | source |
|---|---|---|
| tick of a check box and of a menu, in every theme | `upright` | measured on Windows 11 (`DrawFrameControl` in a DC with `LAYOUT_RTL`); [HIG]: universal marks do not flip |
| `?` of the Help button | `upright` | the same measure. Flutter flips its `help` icon; one rule for all here |
| rings and spinners | `upright`, once, in `range.rs` and `loading.rs` | Flutter: the linear indicator takes the direction, the circular one does not |
| images, wallpaper | upright | [HIG]; for the Windows themes it is ours (§2) |
| **bevels: they mirror, light from the top right** | nothing to do; emboss and the shift of a pressed label go along | measured: `DrawEdge` and the push button are exact mirrors. For 9x and 3.11 this stands in for a measure not made |
| shadows | they fall straight down | |

**Window buttons** mirror with the frame. For the Windows themes it is what a mirrored window is. For macOS and iOS frames they go to the right: AppKit publishes that the direction of a title bar includes the standard buttons and the title
(`NSWindow.windowTitlebarLayoutDirection`). There it follows the *system* language, even in an app that is not translated; here it follows the `Ui`.

**Icons:** one table in `icon.rs`, `Icon::mirrors()`, for all themes.

| mirror | source |
|---|---|
| Back, Left, Right, Reply, ReplyAll, Forward, Undo, Redo, Rows | `matchTextDirection` in Flutter's `icons.dart` (BSD-3); Rows as `list` |
| Mute, Article | [HIG]: the waves of a speaker, and what stands for text. Flutter does not turn them |
| Exit, SideBar | ours. Exit shows a motion forward, which [HIG] turns; Flutter does not turn `exit_to_app`. SideBar shows the side where the bar is |

All the others are upright (`Open` is an open envelope, equal on both sides): Search, Check, Clock, Play, Edit, Folder, Win and so on. `draw_turning` always mirrors. `uui-view` gives an icon `.upright()` (`Glyph::upright`), for what the app knows better: an arrow that really means "to the right" [HIG].

## 6. Hosts, accessibility, page

**Win32**

- `Options.direction: Direction`; `Auto` does not overrule a tree that chose already. At `attach`, a window with `WS_EX_LAYOUTRTL` counts as the host saying RTL, and **the bit is cleared** (`SetWindowLong`, then `InvalidateRect`, as documented [MS-WIN]). Otherwise GDI and the engine would both mirror. Child windows
  inherit the bit. `WM_STYLECHANGED` does the same later; the bit is not in the window any more, so a program goes back with `Ui::set_direction`. After it all coordinates are physical and the blit, the mouse, `ScrollDC` and `to_screen` are those of any window.
- **A window with the frame of the system** loses the mirrored title bar with the bit (measured: the close button goes back to the right). Such a program attaches to a child window: the form keeps its bit and its frame.
- Popups are owned windows and do not inherit the bit; it is cleared after creation too, in case the program called `SetProcessDefaultLayout`.
- `system_right_to_left()`: the language of the interface (`GetUserDefaultUILanguage`; that of the user where it is missing), and of it `LOCALE_IREADINGLAYOUT`, and where that fails (before Windows 7) bit 123 of `LOCALE_FONTSIGNATURE`; false where both do.
- The input method keeps `CFS_POINT`, at the caret; that and `SetCaretPos` go by `AccessText::x`.

**C interface:** surface property `DIRECTION = 109` (0 LTR, 1 RTL, 2 what the host says, the default), and `VERSION` 1.1. In `bindings/winforms`, nothing but the notice of §3.

**Popups:** `place_layer` stays as it is. In logical space Below aligns the starts and Beside opens towards the end; the room is turned over at the entry.

**Accessibility**

- The tree and its order do not change: a reader hears the logical order. Rectangles are physical.
- `AccessLine.edges` is *the place of the caret before each character, and after the last one*. Two members came with RTL: `rtl`, and `cells`, the two sides of each character, empty when the edges rise. A line that is all LTR is byte by byte as it was without them.
  `AccessLine::cell(n)` answers in both cases, and who asks for the place of a character goes through it.
- `text.rs` of `uui-access-win32` takes its characters and words from the functions of §3.
- UI Automation: `UIA_TextFlowDirectionsAttributeId` (40028). When no line of the field is RTL, it is not supported. Otherwise the lines of the range are compared: `FlowDirections_RightToLeft` or `FlowDirections_Default` when they agree, the
  mixed value (`UiaGetReservedMixedAttributeValue`, loaded like the other functions) when they do not. `FindAttribute` goes line by line for it, from the end when asked, and gives the first stretch that matches; for the other attributes the whole range
  is still the answer.
- One rectangle for each line of a range, around its cells. MSAA does not change.
- **The language of a text is not told**, on the page or on Windows: the engine has no place for it. It is a gap that Hebrew and Arabic make worse (§10); `docs/accessibility.md` says so.

**Page**

- `uui_choose` and `Choice` have `rtl`; the tools of the page have *Direction* (as the page, left to right, right to left), which turns the examples and not the page. Two examples, one in Hebrew and one in Arabic, which start from right to left, show text, numbers and brackets; the page puts `lang="he"` and `lang="ar"` on their layers, or a reader would read them in English.
- A host reads its element with `getComputedStyle(…).direction` and tells it, **and tells it again when it changes**: the engine does not see the page. Ours watches `dir` of the document and of its body.
- The canvas stays at the left of its place when the page goes from right to left; the layer of elements is placed from there.
- `dir` goes on the layer of accessible elements, and on a field whose text has another direction. In RTL the inner padding of a native field is measured from the right, and `scrollLeft` follows the convention of the browser, found once with a hidden field, not by its version. The page sets -1 to find out: Chrome gives back 1 after `scrollLeft = 1` in such a field with Latin letters, although nothing scrolls.
- Whenever a native field gets a `dir`, it gets a physical `text-align` too, `right` in an RTL `Ui` and `left` in an LTR one: CSS aligns by the direction of the element, and the engine by that of the `Ui`.
- The accessible drop button of a combo box (`arrow` in `site.js`) goes to the left end of the box in RTL (`n.rect[0]`), where the drawn one is.
- The JSON has members of RTL only when there is something of it: `dir` of a field (`auto` for a text area with lines of both kinds) and `far`, the other end of its first line, from which the scroll of a text against the window is measured.

## 7. Tests

The double mirror of all the examples is `uui-docs/tests/mirror.rs`; `uui_testkit::Twins` does it for the trees of the other crates.

| test | what it proves |
|---|---|
| **Double mirror.** The RTL `Ui`, painted on a `Mirror` of the picture and with the pointer turned over, gives the picture of the LTR one, byte for byte, and the same rectangles: every example in every theme at 7 scales, at rest, and a walk of presses, drags, keys and wheel over each pair of them, light and dark, also with the frame of another theme (`UUI_SEED` takes others); letters and icons too (`mirrored()` is then false and nothing is upright). A focused field is left out: its caret goes by the letters | the doors: nothing forgotten, nothing turned twice |
| **`Mirror` itself.** Each operation and shape, against the picture turned over pixel by pixel; tolerance of one sample on each of the 4 lines of a pixel for polygon and arc, and of 1 for a horizontal gradient | that the mirror is a mirror |
| The caret that is told is the one that blinks, at every stop of mixed lines in 120 widths; a drag over every mixed line; random edits of a mixed text, each with its damage against a whole paint | §3 |
| Marks over the forms are the picture of the marks over the letters, in bold, in three faces of GDI | §3 |
| **Each theme, part and state** on `Mirror`: with a wrapper that answers `mirrored() = false`, the picture turned over; without it, ticks and `?` equal to the LTR ones, moved | §5 |
| Each wrapper of `Target`: a glyph inside it comes out readable in RTL, and a row of coverage turned over, with its opacity | the forgotten `mirrored()`; a veil that forwards `mask_back` |
| A double click at every x of the title bar, and every edge that resizes, in RTL | `hit` and `hit_test` |
| Random walks (`damage`, `moving`, `motion`, `kept_layout`, popups, `scrolls`): direction from the dice, told on failure | partial equals whole; slides |
| LTR: `uui-bench hash` equal to the base, 1,716 lines, sha256 `71099eae…15a`, made at `68d5eba` (`hash` without `rtl` leaves out the two examples of RTL); the 42 reference images untouched, never with `UUI_BLESS` | nothing changed. Its glyphs are blocks: the two engines have tests of their own |
| A recording text engine: a plain text gives the same calls (x, text) as before | the fast way; `BlockText` cannot see order |
| Caret, hit and selection: go and return for every byte of mixed texts, in both directions; a long value scrolled; wrap and ellipsis with Arabic. With an engine of fractional advances too (`WebText` off the web) | §3 |
| Text area: an English paragraph in RTL and a Hebrew one in LTR, with widths that leave one pixel, and a space typed at the end of a full last line: the edge of the ink of each line is within a side bearing of the start edge, and no first letter is cut | what hangs |
| Lam and alef, with and without marks: arrows, Delete, Backspace, a press on each half, `cells` | the two units |
| Numbers alone, with sign, percent, spaces and `+`, in the three kinds of digits, in both directions of the `Ui`; the same with U+061C and with `Direction::Rtl` | rules 1 to 4 |
| Arrows: a held one across both kinds of paragraph boundary, and back; a Latin and a Hebrew password; `direction()` against the text; two chips before `abc` and before Hebrew, from both ends, all in both directions of the `Ui` | §4 |
| Persian with ZWNJ, Hebrew with points, Arabic with vowels: each step of the caret is the `Character` and the `Word` of the reader | one definition |
| The attribute of flow over one paragraph, over two of different directions, and its search both ways | §6 |
| Text order for readers: the same nodes, names, values and order in RTL and LTR, on Windows and in the ARIA tree | §6 |
| Page: `<html dir>` and `<body dir>` changed while it is open, elements over what is drawn, the drop button too, caret, an English value in an RTL window, the native scroll of a long Hebrew value, `dir` in the tree, the same canvas with `<html dir=rtl>` | §6 |

**Unicode conformance.** `BidiTest.txt` (497,590 lines, 8.0 MB) and `BidiCharacterTest.txt` (96,465 lines, 6.9 MB) do not go into the repository. The full run is an `#[ignore]`d test that reads the folder in `UUI_UCD`, and **must pass with no exception** at each change of
the tables or of `uax9.rs`; its date and counts are in `ORIGEM.md` of the crate. In the repository stays `sample.txt`, under 40 KB, picked by `tables.py`: cases spread over both files, with more of those that have brackets or isolates, as many as fit. It runs always. Forms are checked against `ArabicShaping.txt` in the same way.

## 8. Cost

Measured on 2026-12-24 on Windows 11, a machine with other work on it: times are the best of several runs that take turns, in µs, of `uui-bench time` with 500 components. "Before" is `68d5eba`.

| what | limit of the design | now | |
|---|---|---|---|
| LTR, pixels written, copied and moved, and allocations | the same | the same in every row, `w9x` and `material` | met |
| LTR, time | the noise | `w9x`: 414 for 406 with the layout, 211 for 220 without it, a list that scrolls 109 for 102. `material`: 491 for 477, 279 for 285, 97 for 96 | met but for 2 or 3 % with the layout: some nanoseconds for each text, to see that it is plain |
| LTR, memory of `Env` | less than 100 bytes more | a list and a pointer, empty until there is such a text, and 5 bytes: some 40 | met |
| RTL, plain text, to paint | 10 % over LTR | all of the window: 2 % at most. Lists, tables and trees that scroll in `material`: 109 for 97, 101 for 90, 107 for 97, up to **14 %** | met, but for those |
| RTL, a screen in Arabic | twice the same in English | with the layout, 879 for 414 in `w9x` (**2.1 times**) and 954 for 491 in `material` (1.9); without it, 248 for 211 | **missed** in `w9x`, by a little: each text is still resolved in the layout and again in the paint |
| Arabic text area of 25,000 letters, a turn of the wheel | none was set | 0.12 ms; in English 0.43, whose lines are not kept | |
| Long Arabic text, a key on the P100 | 50 ms with 2,000 letters | **not measured**; here 0.18 ms before 8 paragraphs were kept | open |
| size of the module of the page | 24 KB more than 1,471,026 bytes | 1,553,693: **80.7 KB more**, 10 of them the two new examples | **missed** |
| size of `uui.dll`, x64 | 32 KB more | 2,345,984 for 2,245,632: **98 KB more** | **missed** |
| memory | 2 KB for each font that meets Hebrew or Arabic | 1,376 bytes in GDI, and the glyphs | met |

**Where the size is.** In the page: `uui-bidi` 24 KB of code and 7.5 KB of tables, `uui-core` 20 KB, the two examples 10 KB, the text engine 4 KB, and the rest in small pieces over all crates. What could be cut without losing anything was
cut (two sorts of the standard library, one body of `mask_back` for all targets, types of a sequence in one list): 14 KB less than before that, with the paragraphs kept already counted. `opt-level = "z"` for `uui-bidi` would give 1.9 KB more, and paints were slower with it in the runs made. The limit cannot be met this way.
**Decided [D] (2026-12-25):** right to left is always in, with this size; there is no cargo feature that leaves it out (it would have given back some 34 KB of the page).

**Measuring:** the time of small paints changes by up to 25 % from one build to the next with the same work, by where the linker puts the loops: with every loop and function aligned (`-Cllvm-args=-align-loops=64`) the difference is gone. `uui-bench time web` measures
the text engine of the page, which GDI hides: it had become 1.7 times slower without being seen.

## 9. Where it left the first design

What was planned first and is not so, with the reason; the text above is already as it is.

- **Mirror:** a gradient one column wide keeps its colours; `Mirror` notes the patterns; the tolerance of its test is one sample on each line of a pixel. `upright` stays generic: one function that takes a `dyn FnMut` under a thin shell made the module larger.
- **Text:**
  - the controls that are dropped still part the line; `plain` looks at the second byte after `D6`, or Armenian would have gone the slow way; marks have no table;
  - `base_of` takes a text and not a character, for a ligature with its marks; a form with marks is drawn by GDI from its letter;
  - a lam and an alef forced from left to right are two glyphs; a mark over nothing has a U+00A0 of its own;
  - `Text::each`, in `uui-text`, does for both engines what each was going to do alone.
- **Core:** `Anchor::At` is a pixel; `Run::line` finds its paragraph, and `ParagraphSpan` is for who has many lines; `wrap` takes a `Run`; the functions of characters and words are in `uui_core::unit`, because names such as `next` would reach everyone at the root;
  8 paragraphs are kept, and the lines of the last text wrapped.
- **Fields:** `Editor` works out `turned` by itself; an empty line goes as the window; hanging spaces of plain text in an LTR window are still drawn, or its pixels would change; the caret of a full line is held inside the area.
- **Look:** the ZWNJ between the initials of an avatar comes only after an Arabic letter, so no other name changes. A `?` that is pressed shifts to the other side, as every label, and its shape stays.
- **Hosts:** `system_right_to_left` asks for the language of the interface; the JSON of the page has `far` and `dir="auto"`; the two examples start from right to left, and *Direction* turns them too; `uui-bench hash` without `rtl` leaves them out.

One question of the text of UAX #9 is open, and the tests of Unicode pass with either answer: `crates/uui-bidi/ORIGEM.md`.

## 10. What stays out

- **Subtrees of another direction** (§1): media controls, number pads and maps made of controls mirror with the rest.
- **Visual movement of the caret** in mixed text (§4).
- **Paragraphs of three lines or more aligned by their language** [HIG]: the app sets `Align::End`.
- **Shaping by the font:** Nastaliq and other faces that need it, exact places of vowel marks, kashida, letters without forms, Syriac, N'Ko, Indic scripts. It needs a shaper, one for each host.
- **Latin letters with loose accents** (`e` + U+0301) drawn as one glyph, and crossed as one by the caret: right, and easy with the clusters of §3, but it changes LTR drawing. It waits for Eric's word **[P]**.
- **The language of a text for screen readers:** a string that the app gives to the `Ui`, as `lang` on the layer of the page and as the culture in UI Automation. Proposed as the next piece of accessibility **[P]**.
- Localised digits, calendars and words: they are of the app.
- Vertical text; a separate direction for the window frame; high-contrast changes.
- The property in the classes of Windows Forms: the C interface has it.
- `.mirrored()` of an image in `uui-view`, which has no image.

Not measured, and said so wherever it matters:

- mirrored bevels and ticks on real 9x, XP, 7, macOS and iOS (a question for the dirty side, for the systems of the UniversalBox);
- the time of any of this on the Pentium 100 of `poc/w95`;
- fonts with Arabic on Windows 95, and whether Hebrew and Arabic keys arrive there as Unicode: `WM_CHAR` is read as such;
- Safari and the floor versions of the browsers with presentation forms, and all but Chrome with `scrollLeft` and with bold marks;
- the sentences of the two examples, which no speaker read;
- an input method over RTL text; screen readers reading Arabic or Hebrew;
- how the edit controls of the hosts move the caret in mixed text.

## Sources

Read on 2026-12-24, all published by who defines them.

| mark | source |
|---|---|
| | Unicode Standard Annex #9, revision 52 (Unicode 18.0.0); its data files; Unicode License V3 |
| | CSS Text Module Level 3: shaping of a word that is broken |
| [HIG] | Apple, Human Interface Guidelines, "Right to left"; AppKit, `NSWindow.windowTitlebarLayoutDirection` |
| [MS-RTL] | Microsoft Learn, "Adjust layout and fonts, and support RTL" |
| [MS-WIN] | Microsoft Learn, "Window Features", Window Layout and Mirroring; UI Automation text attributes; `UiaGetReservedMixedAttributeValue`; `LOCALE_IREADINGLAYOUT` |
| | Flutter (BSD-3): `icons.dart`, `progress_indicator.dart`, `slider.dart`, `slider_parts.dart`; the page of `Icons.exit_to_app` |
| | Measures of 2026-12-24, by public interfaces, without a visible window: GDI on Windows 11 26300 and Chrome 159 |

The page of Material on bidirectionality could not be read (it is built by a script): what is said of Material comes from Flutter. That old browsers have another convention for `scrollLeft` is prior knowledge, declared in `crates/uui-docs/ORIGEM.md`.

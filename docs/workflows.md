# Workflows

How work on `universal-ui` flows. Agreed with Eric on 2026-12-04 and 2026-12-05.

Six workflows exist in the project. Five belong to the UniversalBox and are described in
`../universal-box/docs/workflows.md` (A to E). This file describes the sixth, **F**, the library's own flow.

Marks: unmarked text is what was agreed or what the existing documents state; **[P]** is a proposal that still
needs Eric's decision. The list of every [P] is in the last section.

## Where F meets the other workflows

`universal-ui` has no other side: the reference is our own design. So F has no spec-of-the-original stages (A and
C do not exist here), and it may version reference images, because they are ours.

It touches the UniversalBox in two places only:

- **Expected values of system themes.** When a theme draws "like system X", what it should look like arrives as
  numbers (measures, positions, colours), through the bridge (`../universal-box/docs/plataformas/`) or from public
  documentation. It never arrives as a capture of the original. If a number is missing, it is a request in
  `../pedidos/`, answered by workflow A. A theme does not have to be visually identical to the original.
- **Consumer.** The UniversalBox configurator consumes the library; its tests are B and E, not F.

The clean-room rule in `../CLAUDE.md` applies to every session here.

## Roles and models

The same as in every workflow of the project.

| role | model | what it receives |
|---|---|---|
| planner | Opus | the request, `AGENTS.md`, the specs in `docs/`, the existing code; for a system theme, the numbers from the bridge |
| sceptic (reviewer) | Opus | only the artefact under review and the yardstick of its lens; never the author's reasoning |
| implementer | Sonnet | only the approved plan and the documents it cites |

Every sceptic is a fresh agent. One lens per agent.

**Licence review (2026-12-05).** Every sceptic also reviews the licence of what it examines, besides its own lens:
code from another project (another UI library or anything else) is copied or ported only under a licence
compatible with MPL-2.0, with its notice and attribution kept (2026-12-08); code under an incompatible licence or
without a clear licence never enters; a new dependency enters only with a licence compatible with MPL-2.0, the licence of this library
(`LICENSE`; `../universal-box/docs/projeto/11-licencas-e-clean-room.md`, "Dependências"). A finding on either fails
the review, whatever the lens says.

**Training-memory review (2026-12-05).** A model can reproduce from memory code of Wine, of another project or of
the original without noticing. So every sceptic, in every workflow, also looks for implementation choices that the
spec does not require and that resemble a known implementation:

- tables in the same order;
- the same sequence of tests or of `match`/`switch` arms;
- names of internal helpers;
- comments phrased the same way.

What the spec or the language requires does not count: public API names, error codes, `to_string`, common loops and
structures.

A suspect passage goes into **quarantine**, without discarding the rest. The sceptic points only at the block (file
and function), without saying what it resembles. The block is removed by the other side, never by a clean session:

1. the other side cuts the block out in a local branch, with a stub of neutral name in its place; it checks that
   the code builds, commits in the local branch and applies the same diff to the original branch, without a commit;
2. the rewrite request carries only the behaviour and the names of the stubs;
3. a new session on this side rewrites the block without reading the deleted version or the git history of that
   passage;
4. if the rewrite comes out similar again, call Eric.

If the passage is already in a commit, history is rewritten to remove it:

- before: a full copy of the repository (bundle) and the list of files with their hashes;
- after: a comparison, which may show only the passage missing;
- force push only with Eric.

## F. universal-ui

Starts from a directive or request of Eric, or from an open item of a spec in `docs/`. Each round is a new session
started in `clean/`. **[P1]** The approved plan of a round is kept in the session, not in a file of the
repository.

1. **Plan** (planner). The plan states:
   - the modularisation yardstick for the slice (below);
   - where each expected value comes from, for a system theme;
   - which artefacts the tests will write, and which rows of the host matrix the slice needs.
2. **Sceptics of the plan**, three lenses, each with the licence review:
   - **cleanliness:** nothing from another vendor enters (bitmap, theme, icon, font; `AGENTS.md`); every expected
     value of a system theme is a number with its origin marked (bridge or public documentation, with what was
     consulted recorded); no code of a test tool with an incompatible licence enters (Rust-DOS is GPL: a tool,
     never a source);
   - **over-engineering and reuse:** the plan uses what already exists (the engine, the scaffold, the theme bases,
     the test modes) and adds no more than the slice needs;
   - **modularisation:** the plan follows the yardstick.
3. **Implement** (implementer).
4. **Sceptics of the implementation**, the same three lenses, on the diff, each with the licence review.
5. **Test on hosts.** Artefact tests on the rows of the matrix the plan named. The round ends when they pass, or
   when a failure needs a decision from Eric or a number from the bridge (then it goes to `../pedidos/`).

### The modularisation yardstick

Written by the planner for each slice. It answers: what is behaviour (one implementation, in the common
components) and what is drawing (the theme); what is shared between themes and what belongs to one theme; what is
the frame and what is the controls; what is host-specific and what is portable.

**[P2]** The layers the yardstick is measured against are those of `docs/temas.md` §3 (app, frame, common
components, theme, host), which are themselves still a proposal there.

### Where the expected result comes from

| what is tested | source of the expected result |
|---|---|
| our own design (Material, scaffold, frame, components) | our specs in `docs/` and our versioned reference images |
| a system theme's measures, positions and colours | numbers from the bridge or from public documentation, origin marked |
| partial repaint, scrolling, retained buffer | the same window painted whole again: zero differing pixels (what `poc/janela` `/test` does) |
| behaviour (focus, keyboard, hit-test, state) | our specs; one behaviour on every platform |

The test conditions of `../CLAUDE.md` hold: only through the public interface, the expected result as behaviour or
number (never a resource of the original, such as a rendered image or a message text), origin marked.

### Test by artefact

The program runs off-screen and writes text and image; the test compares them. No visible window.

- `poc/janela` already does this: `/shot` writes the screens as images and the timings as text without opening a
  window; `/test` runs the real message loop with the window off-screen and without activation, sends mouse and
  keyboard messages, and writes `TESTE.TXT` and `TESTE.BMP`.
- On the web, `poc/web-integracao` runs one Playwright script on every app; any console error or warning fails
  the test.
- **[P3]** The text artefact (geometry, hit-test answers, states, accessibility roles) is compared exactly on
  every host. The image artefact is compared exactly only against a reference recorded with the same fonts,
  because fonts are the host's and no font enters the repository; across hosts, the image is compared with the
  text masked, or not compared.
- **[P4]** Reference images live next to the tests, in a `tests/reference/` folder per crate, named by theme,
  scheme and situation. A reference changes only in a round whose plan says so. Run outputs are not versioned.
- **[P5]** Tests that cannot run without a visible window (the NVDA script needs Chrome in the foreground and the
  machine free) are a manual track, run on request and outside the round's gate.

### Host matrix

| where | hosts | what runs | status |
|---|---|---|---|
| GitHub Actions | current Windows, macOS and Linux runners | build; artefact tests of the desktop engine; Playwright on current browsers | **[P6]** no CI exists in this repository yet |
| local, the development machine | Windows 11 | `/shot`, `/test`, `/native` (the WinUI 3 painter); Playwright on the installed Chrome | used |
| local emulator | the embedded Windows 9x of Rust-DOS, headless, driven by its debug server | the same 9x executable: `/shot`, the message loop, `/drag` | used |
| local emulator | a real Windows 95 booted by Rust-DOS from a disk image | the window on a real 9x; programs enter by floppy image | used; the image is local and never enters a repository |
| local VM | Tiny Core i586 on QEMU (`-cpu pentium`), the UniversalBox test machine | proves the binary is i586-only; measures memory | used (`poc/signals`); the X11 host does not exist yet |
| real hardware, over SSH or ADB | weak and middling machines, x86 and ARM, with a recent system at least | **[D] (2026-12-25)** the artefact tests and the measures of the performance track; which machine it is, its address and how to reach it are never written in a repository | to begin |
| BrowserStack | the floor browsers: Chrome 77, Firefox 98, Safari 16.4 | the web artefact tests | used by hand on Chrome 60, Safari 12.1, Firefox 60 and 98, Safari 16.5 |

- Before running, the plan trims the matrix, as in workflow E: a test that does not touch the host (layout,
  scaffold, reactive graph) runs on few hosts; a test that touches it (window, input, fonts, the host's
  environment) runs on all of them.
- Local first; CI confirms after the push, because commits happen at the end.
- Known limits of BrowserStack: no Linux, no screen reader, and its MCP does not run JavaScript in the page, so
  results were read from captures and from the DOM. **[P7]** The floor browsers run the same Playwright script
  through BrowserStack Automate instead of by hand.
- Not covered by anything yet: Windows XP to 10, a real macOS and a real Linux desktop for the host mode, mobile,
  256-colour and 16-bit displays, real hardware with an old system, 86Box or PCem. **[P8]** Windows XP and 7 enter as local VMs
  when their themes enter the list; macOS and Linux desktops run on the hosted runners.
- **[P9]** CI structure follows workflow E: one build job per target, the binary handed to the test jobs, nothing
  compiled twice.

### Performance on weak machines (separate track)

Less frequent than the round, and it does not fail a round: it produces measures.

- **[D] (2026-12-24, changed on 2026-12-25) Against native:** the native controls of the system are the yardstick, and a slowness that
  the user sees is a fault; one that is only measured is accepted (Windows 95). On Windows 11 we stay not slower. The measure is the w9x theme against the classic controls, on Windows 11 and in Windows 95, and the Windows 10/11 theme
  against those with visual styles; the other themes are measured in the same scenes against our w9x, and Material may cost
  a little more, for its shadows. How to run it and where we stand: `docs/native-comparison.md`.
- **[D] (2026-12-24) Paused:** simulations of a 486 or a Pentium 100, so that a test ends sooner. The Windows 95 of the emulator runs
  at 400,000 instructions a millisecond instead, about 7 times a Pentium 233. The method below stays for when they are back.
- Method already used: Rust-DOS with fixed `cycles` (Pentium 100 = 25,000 instructions per ms), counting
  instructions per operation (`/time`), and, on the real Windows 95, timing by screen capture every 34 ms
  (`poc/janela/comparacao/medir.py`). Memory on the i586 VM. On the web, private memory of headless Chrome
  (`poc/web-integracao/tests/mem.mjs`).
- Known limits of the method are in `docs/aprendizados.md` §3: every instruction costs the same, no cache, block
  copies are undercounted. The numbers are approximations, not hardware measures.
- Measures are recorded with date, host and method.
- **[P10]** They go to one table per track in `docs/` (today they are spread over the POC `README.md` files and
  `docs/aprendizados.md`), and the track runs when a round changes painting, text, layout or the reactive
  runtime, or when Eric asks.
- **[P11]** A measure that gets worse than the last recorded one opens an item for Eric; it never blocks.

## M. Components of Material and the grid [D] (2026-12-26)

For the components of `universal-material`, of `data-grid` and of the page of Material (`AGENTS.md`). They are clean by nature: there is no sceptic of cleanliness.

| step | model | what comes out |
|---|---|---|
| 1. Plan | Opus | the component by the page of Material, **read now**, with the address and the date: variants, states, sizes, colours, movements, keyboard, accessibility; what `universal-material` lacks; what Flutter does; how it looks in each other theme; the Rust API, and its shape in each binding |
| 2. Review of the plan | Opus | what is missing against the page, what is more than needed, whether each theme is in harmony |
| 3. Implementation | Sonnet | code, tests, an example in the documentation page |
| 4. Review of the implementation | Opus | the component against the page and the plan, in pictures and in behaviour |

- **[P]** When Sonnet fails twice at the same point, Opus takes it. `check_clean_side.py` goes on running before a commit; a licence is reviewed only when a dependency or ported code comes in; a measure of a system theme keeps its origin
  written, as in F.
- **Steps are small:** each one leaves something that can be kept, because the work may stop at any time.
- **Memory check** (2026-12-26), after the model of Eric's `uo-alloc` (MIT) of the Universal Office: `crates/uui-memory` is an allocator that counts by thread, with `nothing_left` and `does_not_grow`. They take a few seconds:
  - `cargo test -p uui-docs --test memory`: every example in three themes. Nothing is alive after the window closes; the same round of use, over and over, does not grow; components that come and go leave nothing. A component is in it as soon
    as it has an example. With `-- --ignored --nocapture peaks` it tells the most that each example has at once: 70 to 220 KB on 2026-12-26, and 1.5 MB in the list of 10,000 rows;
  - `cargo test -p uui-capi --test memory`: every kind through the C interface, with and without a window, painted, pressed, read through `IAccessible` and closed in both orders; the objects of Windows (GDI and USER) are counted too.
    A new kind goes into `KINDS` there;
  - in the bindings: "leaks" in the tests of Windows Forms, and `bindings/delphi/test/test.py` (memory of Pascal and objects of Windows, over 100 forms);
  - not covered yet: the objects of UI Automation and the web page.
  - **What it found at first:** snackbars piled up, each over the one before; a component that asked to be woken and was removed stayed in a list; the letters kept by a font had no limit, which matters in Chinese (now 512 KB for each font).

## Language

Code, file names, folders and specs are in English. What is still in Portuguese migrates gradually; the
conversation with Eric stays in Brazilian Portuguese.

## Commit gate

Commit and push only when Eric asks, at the end. Before the commit: a cleanliness sceptic over the whole diff, with the licence review.

**[P12]** This repository has no verifier or pre-commit hook of its own. Proposal: run the UniversalBox verifier
(`../universal-box/tools/check_clean_side.py`) over this repository too, as its pre-commit hook.

## Open proposals

| mark | what needs a decision |
|---|---|
| P1 | whether the approved plan of a round is kept in a file |
| P2 | the layers of `docs/temas.md` §3 as the base of the modularisation yardstick |
| P3 | exact comparison for text artefacts on every host; images exact only with the same fonts |
| P4 | where reference images live and when they may change |
| P5 | tests that need a visible window (NVDA) as a manual track outside the gate |
| P6 | creating the CI of this repository, and on which runners |
| P7 | BrowserStack Automate for the floor browsers |
| P8 | how Windows XP to 10, macOS and Linux desktops are covered |
| P9 | the CI structure of workflow E |
| P10 | where performance measures are recorded and what triggers the track |
| P11 | what happens when a measure gets worse |
| P12 | the verifier and the pre-commit hook |
| P13 | the macOS theme measures in `docs/temas.md` §3.2 were taken from captures of the original sent by Eric; under the rule above they would have to come through the bridge or from public documentation. The same holds for the toolbars of 3.11 and 9x, measured on two captures of Word 97 that Eric sent on 2026-12-28 (`docs/ribbon.md` §3) |

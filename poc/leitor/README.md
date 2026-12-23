# POC: a window that screen readers can read

A Win32 window with our own frame that shows any example of `uui-docs` and answers assistive technology through
`uui-access-win32`.

```
cd poc/leitor
cargo build --offline --release
leitor.exe [example|all] [theme] [--dark] [--msaa]
leitor.exe --list             # examples and themes
```

- Without an example, all the components are in one page. The theme is `winui` unless another is given.
- `--msaa` uses only MSAA, as in a system without UI Automation.
- `--test` keeps the window off the screen and never active. Options also take a slash (`/dark`).
- Alt or F10 goes to the menu bar.

## Test

`test/test.ps1` compiles `test/client.cs` with the compiler of the .NET Framework and runs it against `leitor.exe`. The
client is another process and uses only the public client interfaces. No window shows.

```
powershell -NoProfile -ExecutionPolicy Bypass -File test/test.ps1 -Leitor PATH\leitor.exe [-Mode all|uia|msaa|tree] [-Examples "a b"]
```

In about one of 50 windows (Windows 11, 2026-12-23) the events of one window come late or stop reaching the client, and every check of an
event after that fails. The calls that raise them still return success, and an earlier build
of the bridge does the same; the cause is not known. Run that example again.

The example `dialog_form` is only in this program, for the test. With NVDA: `tools/nvda/nvda.py`, whose hosts `desktop` and
`msaa` run the program named by the variable `LEITOR`.

## Origin

Ours, MPL-2.0. What a window needs besides its frame is in `crates/uui-platform-win32`, and the text in `crates/uui-text-gdi`.
The functions are from the published Win32 reference and SDK headers.

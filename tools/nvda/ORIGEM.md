# Origin of tools/nvda

The script drives a copy of NVDA from the outside, as a user does, and reads its log. No NVDA source file was opened
to write it, and none is in this repository.

| what | source |
|---|---|
| command line (`-c`, `-f`, `-l`, `-q`, `--minimal`), sections of `nvda.ini`, the scratchpad folder | prior knowledge of the published user and developer guides; confirmed by running NVDA 2025.3.3 on 2026-12-22 |
| the plugin that ignores windows that are not in front (`GlobalPlugin`, `event_*`, `nextHandler`, `api.getForegroundObject`) | prior knowledge of the published developer guide |
| lines of the log (`Speaking [`, `NVDA initialized`) and the error of the silent voice that is left out (`getSpeechSequenceWithLangs`) | the log of NVDA 2025.3.3, run in the session of 2026-12-22 |
| keys and `SendInput`, `GetLastInputInfo`, `GetForegroundWindow` | Win32 reference, learn.microsoft.com |
| the Alt key pressed around `SetForegroundWindow`, so that the system accepts the window in front | prior knowledge; not measured apart |
| the pause between the keys of a combination | measured on 2026-12-22: sent all at once, NVDA sometimes kept its own key as pressed |
| what each component should say (`components.json`) | our examples, and the roles and states of WAI-ARIA 1.2 as NVDA words them in English, heard on 2026-12-22 |
| preferences of the Firefox test profile (`user.js`) | prior knowledge of the published names. They hide the first-run windows, terms of use included, only in the temporary profile of a run; Eric allowed it on 2026-12-23 |

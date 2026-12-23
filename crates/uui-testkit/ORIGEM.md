# Origin — uui-testkit

> Licence: MPL-2.0 (`../../LICENSE`). No dependency outside this repository.

| What | Source |
|---|---|
| `BlockText`, windowless painting, partial-repaint check | ours, after `docs/workflows.md` (test by artefact) |
| `assert_accessible` | ours; roles that can be selected or checked, and those with nothing inside: WAI-ARIA 1.2 (https://www.w3.org/TR/wai-aria-1.2/#aria-selected, #aria-checked, #button). An exception of ours: a `Role::Link` may be selected, for the chosen destination of a navigation, which the Windows bridge tells as the chosen item of a list and the web page leaves out in favour of `aria-current`. A check that can be on in `Role::Button` is `aria-pressed` |
| `Recorder`, the plain theme that notes the parts it is asked for | ours |
| PNG writer | ours, from the public formats: PNG specification (W3C), RFC 1950 (zlib, Adler-32) and RFC 1951 (deflate, fixed codes). Format knowledge is prior knowledge of public standards |

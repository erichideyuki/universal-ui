# Origin — uui-text

> Licence: MPL-2.0, the same as `universal-ui` (`../../LICENSE`).

Skeleton of the boundary between `universal-ui` and the UniversalBox personalities, 2026-12-08. Contract and
reasons: [`../../docs/estrutura-e-fronteira.md`](../../docs/estrutura-e-fronteira.md); engines planned:
[`../../docs/tecnica-de-desenho.md`](../../docs/tecnica-de-desenho.md) §5. Not compiled yet (no-compile round; the
orchestrator compiles).

## Where each thing came from

- The design is ours: one engine both measures and draws, so extents match drawing; the caller keeps the layout
  rules (line breaks, prefixes, ellipses, tabs).
- The meaning of a negative `FontSpec::height` follows the documented public `LOGFONT.lfHeight` convention, so a
  personality passes the guest's value unchanged.
- No code, table or comment from another project was consulted or copied. No dependency besides `uui-scene`.

## Prior knowledge declared

- None beyond the public `LOGFONT` convention above.

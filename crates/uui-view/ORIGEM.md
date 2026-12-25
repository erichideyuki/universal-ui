# uui-view: origin

The model, boxes built with chained methods that carry the names of Tailwind, is that of GPUI. The names of the methods and
the steps of their scales are ported from it; the code is ours, because the two engines work in different ways: GPUI
builds its tree again for each frame, uses floats and callbacks, and hands the arrangement to Taffy. Here the tree is
kept, everything is in whole pixels and events are data.

## Sources

GPUI: <https://github.com/zed-industries/zed>, commit `5e63e6da9fbb768b526ba1262f9be2281275f6b3` (2026-12), the last one
where it was in that repository; read on 2026-12-23. Only `crates/gpui` and `crates/gpui_macros` were opened: both say
`license = "Apache-2.0"` in their manifests, and their `LICENSE-APACHE` is the text at the end of this file. Nothing
else of that repository, which is GPL, was opened.

| what | where | source |
|---|---|---|
| names of the methods of padding, margin, size, limits, gap and inset, and their steps (`0`, `0p5`... `128`, `px`, `full`, `1_2`... `1_12`) | `scale.rs` | `gpui_macros/src/styles.rs` |
| names and radii of `rounded_*`; names of `border_*`, `shadow_*`, `cursor_*`, `overflow_*`, `visible`, `invisible` | `style.rs` | `gpui_macros/src/styles.rs` |
| names of the methods of flex, alignment, text, `truncate`, `line_clamp`, and what each one means | `style.rs` | `gpui/src/styled.rs` |
| `div`, `child`, `children`, `id`, `group`, `hover`, `active`, `focus`, `group_hover`, `tooltip`; a state as a refinement over the base style, always in one order | `build.rs`, `view.rs` | `gpui/src/elements/div.rs` (`compute_style_internal`) |
| `when`, `when_some`, `when_else`, `map` | `style.rs` | `gpui/src/util.rs` (`FluentBuilder`) |
| the fields a style has | `layout.rs`, `style.rs` | `gpui/src/style.rs` |
| flexible boxes: base sizes, lines, growing and shrinking with limits, automatic minimum, automatic margins, alignment, absolute children | `layout.rs` | W3C, CSS Flexible Box Layout Module Level 1, §4 and §9. Taffy was not read |
| block, percentages of a height that is not known, inherited properties | `layout.rs`, `text.rs` | W3C, CSS 2.2 §8, §10; CSS Cascading and Inheritance |
| widths of `sm`, `md`, `lg` and `xl` | `build.rs` | Tailwind CSS documentation, "Responsive design" |
| a name from the contents of a button or a heading, and from the tooltip when there are none | `uui-core`, `Widget::named_by_content` | W3C, Accessible Name and Description Computation; WAI-ARIA 1.2 |
| Enter and Space press a box | `uui_controls::items::press` | WAI-ARIA APG, "Button" pattern |

§9.7, §9.8 and the paragraph on percentages of `flex-basis` were read again on 2026-12-23, and so was the page of Tailwind; the
other sections of the W3C were written from knowledge of the published texts, and have to be checked against them.

## Our choices, to be reviewed

| choice | reason |
|---|---|
| a state changes only the look (`Look`), never the arrangement; the compiler refuses `.hover(\|s\| s.p_4())` | a hover on a weak machine paints one box and lays nothing out |
| the sizes of text are roles of the theme: `text_xs` small, `text_sm` and `text_base` body, `text_lg` and `text_xl` title, `text_2xl` and `text_3xl` headline; every weight from medium up is `TextRole::Strong`, only in the size of the body | the engine opens one font for each role |
| `Painted::surface`, `Painted::tint`, `Len` and `Radius` from a measure or a corner of the theme | what a box needs to follow every theme; GPUI has a colour table of its app instead |
| order of the states: focus, group, hover, active, disabled | that of GPUI, with ours at the end |
| shadows: spread, offset and strength of each step; none in a theme without shadows or with hard edges; none farther than the theme's own reach | the engine repaints no more than that |
| the focus mark: a line of 2 in the accent, or in the colour of the text on a coloured background; the dotted rectangle in the themes with hard edges. It goes over what is inside. A background of the theme keeps its own mark, unless a colour or something inside closer than 4 to the edge may cover it | it has to be seen whatever the box holds |
| the height of a box in a container of another kind counts as known when it is not that of its contents | such a container does not tell who chose it |
| a disabled box has the arrow, and not the hand | it cannot be pressed |
| `flex_col` and `flex_row` turn `flex` on; a component does not shrink and grows only when told | |
| `h_flex` and `v_flex` | see below |
| widths of `from_width` are of the window, not of the container | it costs nothing in the arrangement |
- `ps`, `pe`, `ms`, `me`, `start`, `end`, `text_start` and `text_end` are the names Tailwind has for the side where a line starts and the one where it ends (MIT;
  only the names, 2026-12-24). Here `pl`, `left` and the like mean the same, which is ours: `docs/rtl.md` §2. `Glyph::upright` is ours.
- `transition()`: the name, the 150 ms and the curve `cubic-bezier(0.4, 0, 0.2, 1)` are those of Tailwind (MIT, `packages/tailwindcss/theme.css`, v4.1.0, commit
  8f631d0d8ac9c26c0b6af89eb065deeebdde6915, read on 2026-12-23): two values, no code. That it moves only the colours of the box itself is ours.

## Prior knowledge, to be replaced

- The names of Tailwind with start and end: known, and given in `docs/rtl.md`; its page was not opened for them.
- `h_flex` and `v_flex` as names for a centred row and a column: known from applications of GPUI, and asked for in the
  task. They are not in the two crates that were read, and no code of them was.

## Licence of the ported names and scales

```text
Copyright 2022 - 2025 Zed Industries, Inc.


   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at


       http://www.apache.org/licenses/LICENSE-2.0


   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.




Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/


   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION


   1. Definitions.


      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.


      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.


      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.


      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.


      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.


      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.


      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).


      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.


      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."


      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.


   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.


   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.


   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:


      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and


      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and


      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and


      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.


      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.


   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.


   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.


   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.


   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.


   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.


   END OF TERMS AND CONDITIONS
```

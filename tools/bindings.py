#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Makes the repeated part of the bindings from one description.

  python -I tools/bindings.py            writes the files
  python -I tools/bindings.py --check    fails when one of them is not what the description says

Read: `crates/uui-capi/include/uui.h` (the numbers) and `bindings/components.json` (the components over a control of the toolkit).
Written: `UniversalUINumbers.pas`, `UniversalUI.pas` and `UniversalUIReg.pas` of Delphi, `Generated.cs` of Windows Forms, and
`names.json` for the scripts that replace the original controls.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "crates/uui-capi/include/uui.h"
DESCRIPTION = ROOT / "bindings/components.json"
DELPHI = ROOT / "bindings/delphi"
NET = ROOT / "bindings/winforms/UniversalUI.WinForms"
NOTE = "Made by tools/bindings.py from bindings/components.json and uui.h: change those, and not this."


def numbers():
    """Name and number of each constant, without `UUI_`."""
    text = HEADER.read_text(encoding="utf-8")
    return [(n, v) for n, v in re.findall(r"^#define UUI_(\w+) (0x[0-9A-Fa-f]+|\d+)u?\b", text, re.M)]


def camel(name):
    return "".join(p.capitalize() for p in name.split("_"))


# ----- Delphi -----


def pascal_numbers(all_):
    lines = [f"  UUI_{n} = {'$' + v[2:] if v.startswith('0x') else v};" for n, v in all_]
    return "\n".join([
        "{ SPDX-License-Identifier: MPL-2.0 }", "", f"{{ {NOTE} }}", "", "{ The numbers of the interface of uui.dll. }", "unit UniversalUINumbers;", "",
        "interface", "", "const", *lines, "", "implementation", "", "end.", ""])


def pas_name(p):
    return p.get("pas", p["name"])


def pas_type(d, p):
    return {"text": "string", "bool": "Boolean"}.get(p["type"]) or d["enums"][p["type"]]["pas"]


def pascal_unit(d):
    out = ["{ SPDX-License-Identifier: MPL-2.0 }", "", f"{{ {NOTE} }}", "",
           "{ The controls of UniversalUI in the place of those of the VCL: each descends from the original, and has all of its properties,",
           "  methods and events. In a form, the name of the class is all that changes. }", "unit UniversalUI;", "",
           "{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}", "{$H+}", "", "interface", "", "uses",
           "  Windows, Messages, Classes, Graphics, Controls, StdCtrls{$IFDEF FPC}, LCLType{$ENDIF}, UniversalUISkin;", "", "type"]
    for e in d["enums"].values():
        names = [e["prefix"] + v for v in e["values"]]
        rows, row = [], "    "
        for i, n in enumerate(names):
            word = n + (", " if i + 1 < len(names) else "")
            if len(row) + len(word) > 130:
                rows.append(row.rstrip())
                row = "    "
            row += word
        rows.append(row)
        out += [f"  {{ {e['doc']} }}", f"  {e['pas']} = (", *rows, "  );", ""]
    # not Get and Set: TButton of Delphi 7 has a SetButtonStyle of its own
    for c in d["components"]:
        n, base = c["pas"]["class"], c["pas"]["base"]
        height = c["natural_height"]
        out += [f"  {{ {c['doc']} }}", f"  {n} = class({base})", "  private", "    FSkin: TUniversalSkin;",
                "    function ReadTheme: string;", "    procedure PutTheme(const Value: string);",
                "    function ReadDark: TUniversalDark;", "    procedure PutDark(Value: TUniversalDark);",
                "    function ReadAccent: TColor;", "    procedure PutAccent(Value: TColor);"]
        for p in c["props"]:
            t, name = pas_type(d, p), pas_name(p)
            out += [f"    function Read{name}: {t};", f"    procedure Put{name}({'const ' if t == 'string' else ''}Value: {t});"]
        out += ["    { nothing is painted before the control: it would be seen }",
                "    procedure WMEraseBkgnd(var Message: TWMEraseBkgnd); message WM_ERASEBKGND;",
                "    procedure CMParentColorChanged(var Message: TMessage); message CM_PARENTCOLORCHANGED;",
                "  protected", "    procedure CreateParams(var Params: TCreateParams); override;", "    procedure CreateWnd; override;"]
        out += ["    {$IFDEF FPC}", "    procedure CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean); override;", "    {$ENDIF}"]
        out += ["  public", "    constructor Create(AOwner: TComponent); override;", "    destructor Destroy; override;"]
        if height:
            out += ["    procedure SetBounds(ALeft, ATop, AWidth, AHeight: Integer); override;"]
        out += ["    { What is behind it, for what is not here. }", "    property Skin: TUniversalSkin read FSkin;"]
        for p in c["props"]:
            if not p["box"]:
                name = pas_name(p)
                out += [f"    {{ {p['doc']} }}", f"    property {name}: {pas_type(d, p)} read Read{name} write Put{name};"]
        out += ["  published", "    { Theme of this control; empty is that of the form. }", "    property Theme: string read ReadTheme write PutTheme;",
                "    property Dark: TUniversalDark read ReadDark write PutDark default udAsTheme;",
                "    { Accent colour of this control; clNone is that of the form. }", "    property Accent: TColor read ReadAccent write PutAccent default clNone;"]
        for p in c["props"]:
            if p["box"]:
                name, t = pas_name(p), pas_type(d, p)
                default = {"string": "", "Boolean": " default False"}.get(t)
                if default is None:
                    e = d["enums"][p["type"]]
                    default = f" default {e['prefix']}{e['values'][0]}"
                out += [f"    {{ {p['doc']} }}", f"    property {name}: {t} read Read{name} write Put{name}{default};"]
        out += ["  end;", ""]
    out += ["implementation", "", "uses", "  UniversalUINumbers;", ""]
    for c in d["components"]:
        n, height = c["pas"]["class"], c["natural_height"]

        def method(head, *body, result=False):
            return [f"{'function' if result else 'procedure'} {n}.{head}", "begin", *["  " + b for b in body], "end;", ""]

        out += [f"{{ {n} }}", "", f"constructor {n}.Create(AOwner: TComponent);", "begin", "  inherited Create(AOwner);",
                f"  FSkin := TUniversalSkin.Create(Self, UUI_KIND_{c['kind']});"]
        if height:
            out += ["  FSkin.Forget;"]
        out += ["end;", "", f"destructor {n}.Destroy;", "begin", "  inherited Destroy;", "  { the window went, and it was in use until then }", "  FSkin.Free;", "end;", ""]
        out += method("CreateParams(var Params: TCreateParams);", "inherited CreateParams(Params);", "FSkin.Prepare(Params);")
        out += method("CreateWnd;", "inherited CreateWnd;", "FSkin.Made;")
        out += method("WMEraseBkgnd(var Message: TWMEraseBkgnd);", "if UniversalAvailable then", "  Message.Result := 1", "else", "  inherited;")
        out += method("CMParentColorChanged(var Message: TMessage);", "inherited;", "if FSkin <> nil then", "  FSkin.GiveBackground;")
        if height:
            out += method("SetBounds(ALeft, ATop, AWidth, AHeight: Integer);", "{ the inherited constructor comes here too }",
                          "if (FSkin <> nil) and AutoSize and not (Align in [alLeft, alRight, alClient]) then", "  AHeight := FSkin.NaturalHeight(AWidth, AHeight);",
                          "inherited SetBounds(ALeft, ATop, AWidth, AHeight);")
        body = ["  PreferredHeight := FSkin.NaturalHeight(Width, PreferredHeight);"] if height else ["  FSkin.NaturalSize(0, PreferredWidth, PreferredHeight);"]
        out += ["{$IFDEF FPC}"]
        out += method("CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean);",
                      "inherited CalculatePreferredSize(PreferredWidth, PreferredHeight, WithThemeSpace);", "if FSkin <> nil then", *body)[:-1]
        out += ["{$ENDIF}", ""]
        for prop, t in (("Theme", "string"), ("Dark", "TUniversalDark"), ("Accent", "TColor")):
            out += method(f"Read{prop}: {t};", f"Result := FSkin.{prop};", result=True)
            out += method(f"Put{prop}({'const ' if t == 'string' else ''}Value: {t});", f"FSkin.{prop} := Value;")
        for p in c["props"]:
            name, t, number = pas_name(p), pas_type(d, p), "UUI_" + p["prop"]
            after = ["FSkin.Forget;"] if p.get("sizes") else []
            if t == "string":
                out += method(f"Read{name}: {t};", f"Result := FSkin.GetText({number});", result=True)
                out += method(f"Put{name}(const Value: {t});", f"FSkin.SetText({number}, Value);", *after)
            else:
                got = f"FSkin.GetNumber({number}, 0)"
                out += method(f"Read{name}: {t};", f"Result := {got} <> 0;" if t == "Boolean" else f"Result := {t}({got});", result=True)
                out += method(f"Put{name}(Value: {t});", f"FSkin.SetNumber({number}, Ord(Value));", *after)
    return "\n".join([*out, "end.", ""])


def pascal_reg(d):
    classes = ", ".join(["TUniversalTheme"] + [c["pas"]["class"] for c in d["components"]])
    return f"""{{ SPDX-License-Identifier: MPL-2.0 }}

{{ {NOTE} }}

{{ Puts the controls in the palette of the IDE. }}
unit UniversalUIReg;

{{$IFDEF FPC}}{{$MODE DELPHI}}{{$ENDIF}}

interface

procedure Register;

implementation

uses
  Classes, UniversalUISkin, UniversalUI;

procedure Register;
begin
  RegisterComponents('UniversalUI', [{classes}]);
end;

end.
"""


# ----- Windows Forms -----


def net_unit(d, all_):
    kinds = [(camel(n[5:]), v) for n, v in all_ if n.startswith("KIND_")]
    events = [(camel(n[6:]), v) for n, v in all_ if n.startswith("EVENT_")]
    items = [(camel(n[5:]), v) for n, v in all_ if n.startswith("ITEM_")]
    skip = ("KIND_", "EVENT_", "ITEM_", "SURFACE_", "E_", "VERSION", "NO_DATE")
    props = [(camel(n), v) for n, v in all_ if not n.startswith(skip)]
    props += [(camel(n[8:]), v) for n, v in all_ if n.startswith("SURFACE_") and int(v, 0) >= 100]
    flags = [(camel(n[8:]), v) for n, v in all_ if n.startswith("SURFACE_") and int(v, 0) < 100]

    def rows(pairs):
        out, row = [], "       "
        for n, v in pairs:
            word = f" {n} = {v},"
            if len(row) + len(word) > 180:
                out.append(row)
                row = "       "
            row += word
        return [*out, row]

    out = ["// SPDX-License-Identifier: MPL-2.0", f"// <auto-generated>{NOTE}</auto-generated>", "", "using System;", "using System.ComponentModel;", "using System.Drawing;", "using System.Windows.Forms;", "",
           "namespace UniversalUI.WinForms", "{"]
    for doc, name, pairs in (("Kinds of components (UUI_KIND_).", "Kind", kinds), ("Properties of a component; those from 100 on are of the surface (UUI_SURFACE_).", "Prop", props),
                             ("Events (UUI_EVENT_).", "Happened", events)):
        out += [f"    /// <summary>{doc}</summary>", f"    internal enum {name} : uint", "    {", *rows(pairs), "    }", ""]
    out += ["    /// <summary>Flags of an item (UUI_ITEM_).</summary>", "    [Flags]", "    internal enum ItemFlags", "    {", *rows([("None", "0"), *items]), "    }", ""]
    out += ["    /// <summary>Flags of a surface (UUI_SURFACE_).</summary>", "    [Flags]", "    internal enum SurfaceFlags : uint", "    {", *rows([("None", "0"), *flags]), "    }", ""]
    for e in d["enums"].values():
        out += [f"    /// <summary>{e['doc']}</summary>", f"    public enum {e['net']}", "    {", *rows((v, str(i)) for i, v in enumerate(e["values"])), "    }", ""]
    for c in d["components"]:
        n = c["net"]["class"]
        out += [f"    [ToolboxBitmap(typeof({c['net']['base']})), Description(\"{c['doc']}\")]", f"    public partial class {n} : {c['net']['base']}, ISkinned", "    {",
                "        readonly Skin skin;", "        Skin ISkinned.Skin { get { return skin; } }", ""]
        out += ["        [DefaultValue(\"\"), Category(\"Appearance\"), TypeConverter(typeof(ThemeNames)), Description(\"Theme of this control; empty is that of the form.\")]",
                "        public string Theme { get { return skin.Theme; } set { skin.Theme = value; } }",
                "        [DefaultValue(null), Category(\"Appearance\"), Description(\"The dark version for this control; empty is as in the form.\")]",
                "        public bool? Dark { get { return skin.Dark; } set { skin.Dark = value; } }",
                "        [DefaultValue(typeof(Color), \"\"), Category(\"Appearance\"), Description(\"Accent colour of this control; empty is that of the form.\")]",
                "        public Color Accent { get { return skin.Accent; } set { skin.Accent = value; } }",
                "        /// <summary>The theme it is drawn with changed.</summary>",
                "        public event EventHandler ThemeChanged { add { skin.ThemeChanged += value; } remove { skin.ThemeChanged -= value; } }", ""]
        out += ["        protected override CreateParams CreateParams { get { CreateParams p = base.CreateParams; if (Skinned) Skin.Prepare(p); return p; } }",
                "        protected override void DefWndProc(ref Message m)", "        {", "            if (!Skinned || !skin.Answer(ref m)) base.DefWndProc(ref m);", "            if (Skinned) skin.After(ref m);", "        }",
                "        // Windows Forms of .NET 10 would answer a screen reader by itself, and of what it knows",
                "        protected override void WndProc(ref Message m)", "        {",
                "            if (Skinned && m.Msg == Skin.WM_GETOBJECT && skin.Answer(ref m)) return;",
                "            // and a TextBox would print the border of Windows over ours",
                "            if (Skinned && m.Msg == Skin.WM_PRINT) DefWndProc(ref m); else base.WndProc(ref m);", "        }",
                "        protected override void OnParentBackColorChanged(EventArgs e) { base.OnParentBackColorChanged(e); if (skin != null) skin.GiveBackground(); }", ""]
        for p in c["props"]:
            t = {"text": "string", "bool": "bool"}.get(p["type"]) or d["enums"][p["type"]]["net"]
            default = {"string": '""', "bool": "false"}.get(t) or f"{t}.{d['enums'][p['type']]['values'][0]}"
            seen = "" if p["box"] else "Browsable(false), DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden), "
            words = "Localizable(true), " if t == "string" and p["box"] else ""
            get = {"string": f"skin.GetText(Prop.{camel(p['prop'])})", "bool": f"skin.GetInt(Prop.{camel(p['prop'])}) != 0"}.get(t) or f"({t})skin.GetInt(Prop.{camel(p['prop'])})"
            give = {"string": "value", "bool": "value ? 1 : 0"}.get(t) or "(int)value"
            # Windows Forms of .NET 10 has some of them by itself
            word = "PLACEHOLDER_WORD " if p["name"] == "PlaceholderText" else ""
            line = f"        public {word}{t} {p['name']} {{ get {{ return {get}; }} set {{ skin.Set(Prop.{camel(p['prop'])}, {give}); }} }}"
            head = f"        [{seen}{words}DefaultValue({default}), Category(\"{p['category']}\"), Description(\"{p['doc']}\")]"
            if word:
                out += [head, "#if NETFRAMEWORK", line.replace(word, ""), "#else", line.replace(word, "override "), "#endif"]
            else:
                out += [head, line]
        out += ["    }", ""]
    out[-1] = "}"
    return "\n".join([*out, ""])


def names(d):
    return json.dumps({k: {c[k]["base"]: c[k]["class"] for c in d["components"]} for k in ("pas", "net")}, indent=2) + "\n"


def main():
    d = json.loads(DESCRIPTION.read_text(encoding="utf-8"))
    all_ = numbers()
    known = {n for n, _ in all_}
    for c in d["components"]:
        for need in ["KIND_" + c["kind"], *(p["prop"] for p in c["props"])]:
            if need not in known:
                sys.exit(f"{need} is not in uui.h")
        for p in c["props"]:
            if not p["box"] and not p.get("why"):
                sys.exit(f"{c['kind']}.{p['name']} is only for the code, and does not say why")
    files = {
        DELPHI / "UniversalUINumbers.pas": pascal_numbers(all_),
        DELPHI / "UniversalUI.pas": pascal_unit(d),
        DELPHI / "UniversalUIReg.pas": pascal_reg(d),
        NET / "Generated.cs": net_unit(d, all_),
        ROOT / "bindings/names.json": names(d),
    }
    old = [f for f, text in files.items() if not f.exists() or f.read_text(encoding="utf-8") != text]
    if "--check" in sys.argv:
        for f in old:
            print(f"{f.relative_to(ROOT)} is not what the description says")
        sys.exit(bool(old))
    for f in old:
        f.write_text(files[f], encoding="utf-8", newline="\n")
        print("wrote", f.relative_to(ROOT))


main()

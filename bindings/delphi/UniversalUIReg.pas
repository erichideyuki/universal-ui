{ SPDX-License-Identifier: MPL-2.0 }

{ Made by tools/bindings.py from bindings/components.json and uui.h: change those, and not this. }

{ Puts the controls in the palette of the IDE. }
unit UniversalUIReg;

{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}

interface

procedure Register;

implementation

uses
  Classes, UniversalUISkin, UniversalUI;

procedure Register;
begin
  RegisterComponents('UniversalUI', [TUniversalTheme, TUniversalEdit, TUniversalButton, TUniversalCheckBox]);
end;

end.

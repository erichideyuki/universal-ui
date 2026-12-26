{ SPDX-License-Identifier: MPL-2.0 }

{ Uses the sample form as a program and a user would, and writes all that it said. It is compiled twice: with the original controls, and
  with ours after the replace-all. The two texts have to be the same. The window is out of the screen. }
program Probe;

{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}

uses
  {$IFDEF FPC}Interfaces,{$ENDIF}
  Windows, Messages, TypInfo, SysUtils, Classes, Graphics, Controls, StdCtrls, Forms, SampleForm
  {$IFDEF OURS}, UniversalUISkin{$ENDIF};

var
  Form: TSample;

procedure Show(const What: string; C: TWinControl);
var
  Line: string;
begin
  Line := '  ' + What + ': ' + C.Name + ' "' + TEdit(C).Text + '"';
  if C is TEdit then
    with TEdit(C) do
      Line := Line + Format(' [%d, %d] "%s" modified %d max %d read only %d undo %d', [SelStart, SelLength, SelText, Ord(Modified), MaxLength, Ord(ReadOnly), Ord(CanUndo)]);
  if C is TCheckBox then
    Line := Line + Format(' checked %d state %d', [Ord(TCheckBox(C).Checked), Ord(TCheckBox(C).State)]);
  if C is TButton then
    Line := Line + Format(' default %d cancel %d', [Ord(TButton(C).Default), Ord(TButton(C).Cancel)]);
  Form.Say(Line + Format(' enabled %d focused %d', [Ord(C.Enabled), Ord(Form.ActiveControl = C)]));
end;

procedure Send(C: TWinControl; Msg: UINT; W: WPARAM; L: LPARAM);
begin
  SendMessage(C.Handle, Msg, W, L);
  Application.ProcessMessages;
end;

procedure Typed(C: TWinControl; const Text: string);
var
  I: Integer;
begin
  for I := 1 to Length(Text) do
    Send(C, WM_CHAR, Ord(Text[I]), 1);
end;

procedure Key(C: TWinControl; Code: Word);
begin
  Send(C, WM_KEYDOWN, Code, 1);
  Send(C, WM_KEYUP, Code, LPARAM($C0000001));
end;

procedure Press(C: TWinControl; X, Y: Integer);
begin
  Send(C, WM_LBUTTONDOWN, MK_LBUTTON, MakeLong(X, Y));
  Send(C, WM_LBUTTONUP, 0, MakeLong(X, Y));
end;

{ Every published property of the original is there, with the same type. }
procedure Properties(C: TControl; Base: TClass);
var
  All: PPropList;
  I, N: Integer;
  Info: PPropInfo;
  S: string;
begin
  N := GetPropList(PTypeInfo(Base.ClassInfo), tkAny, nil);
  GetMem(All, N * SizeOf(Pointer));
  try
    N := GetPropList(PTypeInfo(Base.ClassInfo), tkAny, All);
    for I := 0 to N - 1 do
    begin
      Info := GetPropInfo(C, All^[I]^.Name);
      S := Base.ClassName + '.' + All^[I]^.Name + ': ' + All^[I]^.PropType^.Name;
      if Info = nil then
        S := S + ' is missing'
      else if Info^.PropType <> All^[I]^.PropType then
        S := S + ' is another'
      else if (All^[I]^.PropType^.Kind in [tkInteger, tkEnumeration, tkSet, tkBool]) and (All^[I]^.Name <> 'Height') and (All^[I]^.Name <> 'Width') and (All^[I]^.Name <> 'Handle') then
        S := S + ' = ' + IntToStr(GetOrdProp(C, Info)) + ', default ' + IntToStr(Info^.Default);
      Form.Say(S);
    end;
  finally
    FreeMem(All);
  end;
end;

procedure Run;
var
  I: Integer;
begin
  for I := 0 to Form.ControlCount - 1 do
    if Form.Controls[I] is TWinControl then
      Show('at first', TWinControl(Form.Controls[I]));
  Properties(Form.NameEdit, TEdit);
  Properties(Form.SaveButton, TButton);
  Properties(Form.ThreeBox, TCheckBox);

  Form.Say('-- the program');
  Form.NameEdit.Text := 'by program';
  Show('given', Form.NameEdit);
  Form.NameEdit.SelectAll;
  Show('all', Form.NameEdit);
  Form.NameEdit.SelStart := 3;
  Form.NameEdit.SelLength := 4;
  Show('some', Form.NameEdit);
  Form.NameEdit.SelText := '--';
  Show('replaced', Form.NameEdit);
  Form.NameEdit.Undo;
  Show('undone', Form.NameEdit);
  Form.NameEdit.Modified := False;
  Form.NameEdit.Clear;
  Show('cleared', Form.NameEdit);
  Form.Say('filled ' + IntToStr(Ord(Form.IsFilled(Form.NameEdit))) + IntToStr(Ord(Form.IsFilled(Form.FixedEdit))));

  Form.Say('-- the user');
  Form.NameEdit.SetFocus;
  Typed(Form.NameEdit, 'typed by hand and more');
  Show('typed', Form.NameEdit);
  Key(Form.NameEdit, VK_HOME);
  Show('home', Form.NameEdit);
  { the handler takes End }
  Key(Form.NameEdit, VK_END);
  Show('end', Form.NameEdit);
  Key(Form.NameEdit, VK_DELETE);
  Show('deleted', Form.NameEdit);
  Form.CodeEdit.SetFocus;
  Typed(Form.CodeEdit, 'a1,5'#8'b');
  Show('filtered', Form.CodeEdit);
  Form.CodeEdit.OnKeyPress := nil;
  Typed(Form.CodeEdit, 'abc');
  Show('capitals', Form.CodeEdit);
  Press(Form.CodeEdit, 60, 8);
  Typed(Form.FixedEdit, 'x');
  Show('read only', Form.FixedEdit);
  Form.FixedEdit.ReadOnly := False;
  Typed(Form.FixedEdit, 'x');
  Show('not any more', Form.FixedEdit);
  Typed(Form.SecretEdit, '!');
  Show('secret', Form.SecretEdit);

  Form.Say('-- presses');
  Press(Form.SaveButton, 20, 10);
  Show('pressed', Form.SaveButton);
  Form.SaveButton.Click;
  Form.SaveButton.Enabled := False;
  Show('disabled', Form.SaveButton);
  Form.SaveButton.Enabled := True;
  Press(Form.CancelButton, 20, 10);
  Form.Say('result ' + IntToStr(Form.ModalResult));
  for I := 1 to 3 do
  begin
    Press(Form.KeepBox, 6, 8);
    Show('pressed', Form.KeepBox);
    Press(Form.ThreeBox, 6, 8);
    Show('pressed', Form.ThreeBox);
  end;
  Form.KeepBox.Checked := False;
  Show('by program', Form.KeepBox);
  Form.ThreeBox.State := cbGrayed;
  Show('by program', Form.ThreeBox);
  Form.KeepBox.Caption := 'Another';
  Form.SaveButton.Caption := 'S&tore';
  Show('caption', Form.KeepBox);
  Show('caption', Form.SaveButton);

  Form.Say('-- another window');
  { what the user wrote stays when the window is made again }
  Form.NameEdit.Text := 'kept';
  Form.NameEdit.Parent := nil;
  Form.NameEdit.Parent := Form;
  Show('again', Form.NameEdit);
  Form.ThreeBox.Parent := nil;
  Form.ThreeBox.Parent := Form;
  Show('again', Form.ThreeBox);
  Form.NameEdit.Enabled := False;
  Show('disabled', Form.NameEdit);
end;

function PrintWindow(Window: HWND; DC: HDC; Flags: UINT): BOOL; stdcall; external 'user32.dll';

{ The form as the system prints it. }
procedure Picture(const FileName: string);
var
  Info: TBitmapInfo;
  Head: TBitmapFileHeader;
  DC: HDC;
  Bits: Pointer;
  Image, Before: HBITMAP;
  F: TFileStream;
begin
  FillChar(Info, SizeOf(Info), 0);
  Info.bmiHeader.biSize := SizeOf(Info.bmiHeader);
  Info.bmiHeader.biWidth := Form.Width;
  Info.bmiHeader.biHeight := Form.Height;
  Info.bmiHeader.biPlanes := 1;
  Info.bmiHeader.biBitCount := 32;
  DC := CreateCompatibleDC(0);
  Image := CreateDIBSection(DC, Info, DIB_RGB_COLORS, Bits, 0, 0);
  Before := SelectObject(DC, Image);
  PrintWindow(Form.Handle, DC, 0);
  GdiFlush;
  FillChar(Head, SizeOf(Head), 0);
  Head.bfType := $4D42;
  Head.bfOffBits := SizeOf(Head) + SizeOf(Info.bmiHeader);
  Head.bfSize := Head.bfOffBits + DWORD(Form.Width * Form.Height * 4);
  F := TFileStream.Create(FileName, fmCreate);
  try
    F.Write(Head, SizeOf(Head));
    F.Write(Info.bmiHeader, SizeOf(Info.bmiHeader));
    F.Write(Bits^, Form.Width * Form.Height * 4);
  finally
    F.Free;
  end;
  SelectObject(DC, Before);
  DeleteObject(Image);
  DeleteDC(DC);
end;

{ Where a failure came from, in a program with nobody to read a box. }
procedure Failed(Obj: TObject; Addr: Pointer; Count: LongInt; Frames: PPointer);
var
  F: TextFile;
  I: Integer;
begin
  AssignFile(F, ParamStr(1));
  Rewrite(F);
  if Obj is Exception then
    WriteLn(F, 'FAILED: ', Obj.ClassName, ': ', Exception(Obj).Message);
  WriteLn(F, BackTraceStrFunc(Addr));
  for I := 0 to Count - 1 do
    WriteLn(F, BackTraceStrFunc(Frames[I]));
  CloseFile(F);
end;

function GetGuiResources(Process: THandle; Which: DWORD): DWORD; stdcall; external 'user32.dll';

{ A form that opens and closes, over and over: what is alive after each does not grow. }
procedure Leaks;
var
  Alive, Now: array[0..2] of PtrUInt;
  I, K: Integer;
  F: TSample;
begin
  for I := 0 to 29 do
  begin
    F := TSample.Create(nil);
    ShowWindow(F.Handle, SW_SHOWNOACTIVATE);
    F.Visible := True;
    F.NameEdit.Text := 'something';
    Application.ProcessMessages;
    F.ThreeBox.Parent := nil;
    F.ThreeBox.Parent := F;
    F.Free;
    Application.ProcessMessages;
    Now[0] := GetFPCHeapStatus.CurrHeapUsed;
    Now[1] := GetGuiResources(GetCurrentProcess, 0);
    Now[2] := GetGuiResources(GetCurrentProcess, 1);
    if I = 9 then
      Alive := Now;
  end;
  for K := 0 to 2 do
    if Now[K] > Alive[K] + 2 then
      Form.Say(Format('FAILED: grew from %d to %d (%d)', [Alive[K], Now[K], K]));
  Form.Say('no leaks');
end;

begin
  ExceptProc := @Failed;
  {$IFDEF OURS}
  UniversalQuiet := True;
  if not UniversalAvailable then
  begin
    WriteLn(UniversalProblem);
    Halt(2);
  end;
  if ParamCount > 1 then
    UniversalTheme.Theme := ParamStr(2);
  UniversalTheme.Motion := umOff;
  {$ENDIF}
  Application.Initialize;
  Application.ShowMainForm := False;
  Form := TSample.Create(Application);
  try
    ShowWindow(Form.Handle, SW_SHOWNOACTIVATE);
    Form.Visible := True;
    Application.ProcessMessages;
    if (ParamCount > 2) and (ParamStr(3) <> 'leaks') then
      Picture(ParamStr(3));
    try
      if ParamStr(3) = 'leaks' then
        Leaks
      else
        Run;
    except
      on E: Exception do
        Form.Say('FAILED: ' + E.ClassName + ': ' + E.Message);
    end;
    Form.Log.SaveToFile(ParamStr(1));
  finally
    Form.Free;
  end;
end.

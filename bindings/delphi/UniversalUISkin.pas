{ SPDX-License-Identifier: MPL-2.0 }

{ What every control of UniversalUI shares: the functions of uui.dll, the window procedure under the control of the VCL, and the
  theme. The classes themselves are in UniversalUI.pas, made from the description in bindings\components.json.

  How it works. A control descends from that of the VCL (TEdit, TButton...) and has a window of the same sort, where the procedure
  under the VCL is ours, and not that of Windows. All that the VCL does it does by messages, and uui.dll answers them as the
  control of Windows does. So the properties, the methods and the events are those of the class it descends from.

  For Delphi 7 and for Lazarus in Delphi mode. Where the two are not the same there is an IFDEF FPC. }
unit UniversalUISkin;

{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}
{$H+}

interface

uses
  Windows, Messages, SysUtils, Classes, Graphics, Controls, StdCtrls, Forms{$IFDEF FPC}, LCLType{$ENDIF};

type
  EUniversalUI = class(Exception);

  { Whether the version for a dark screen is used. }
  TUniversalDark = (udAsTheme, udLight, udDark);
  { Whether the controls move: as Windows says, always, or never. }
  TUniversalMotion = (umAuto, umOn, umOff);

  TUniversalNumber = record
    Prop: LongWord;
    Value: Integer;
  end;
  TUniversalText = record
    Prop: LongWord;
    Value: WideString;
  end;

  { A component of uui.dll in the window of a control. }
  TUniversalSkin = class
  private
    FOwner: TWinControl;
    FKind: LongWord;
    FWindow: HWND;
    FSurface, FComponent: LongWord;
    FUnder: Pointer;
    FNumbers: array of TUniversalNumber;
    FTexts: array of TUniversalText;
    FTheme: string;
    FDark: TUniversalDark;
    FAccent: TColor;
    FTokens: TStringList;
    FMeasured, FMeasuredFor: Integer;
    procedure Give(Surface, Component: LongWord);
    procedure SetTheme(const Value: string);
    procedure SetDark(Value: TUniversalDark);
    procedure SetAccent(Value: TColor);
    function SpokenName: WideString;
  public
    constructor Create(AOwner: TWinControl; AKind: LongWord);
    destructor Destroy; override;
    { The window is being made: Params have the class of the control of Windows, and get our procedure. }
    procedure Prepare(var Params: TCreateParams);
    { The window was made. }
    procedure Made;
    procedure Attach(Window: HWND);
    procedure Detach;
    function Answer(Window: HWND; Msg: UINT; W: WPARAM; L: LPARAM): LRESULT;
    procedure Dress;
    procedure GiveBackground;
    procedure SetNumber(Prop: LongWord; Value: Integer);
    function GetNumber(Prop: LongWord; IfNone: Integer): Integer;
    procedure SetText(Prop: LongWord; const Value: string);
    function GetText(Prop: LongWord): string;
    { How large the theme wants it, in pixels; false without uui.dll. }
    function NaturalSize(MaxWidth: Integer; var Width, Height: Integer): Boolean;
    { How high, with that width. }
    function NaturalHeight(Width, IfNone: Integer): Integer;
    { Something that says how high it is changed. }
    procedure Forget;
    property Surface: LongWord read FSurface;
    property Component: LongWord read FComponent;
    property Theme: string read FTheme write SetTheme;
    property Dark: TUniversalDark read FDark write SetDark;
    property Accent: TColor read FAccent write SetAccent;
  end;

  { The look of the controls: on a form, that of the controls of the form; UniversalTheme is that of all the others. }
  TUniversalTheme = class(TComponent)
  private
    FTheme: string;
    FDark: Boolean;
    FAccent: TColor;
    FTokens: TStringList;
    FOnChange: TNotifyEvent;
    procedure SetTheme(const Value: string);
    procedure SetDark(Value: Boolean);
    procedure SetAccent(Value: TColor);
    function GetMotion: TUniversalMotion;
    procedure SetMotion(Value: TUniversalMotion);
    procedure Changed;
  protected
    procedure Loaded; override;
  public
    constructor Create(AOwner: TComponent); override;
    destructor Destroy; override;
    { The names that Theme takes. }
    class procedure GetNames(Names: TStrings);
    { Changes a token of the theme by its name ('uui.radius.control'), as '8px', '#6750A4' or '500'; an empty value gives it back.
      One that means nothing is refused. The list is in docs\tokens.md. }
    procedure SetToken(const Name, Value: string);
  published
    property Theme: string read FTheme write SetTheme;
    property Dark: Boolean read FDark write SetDark default False;
    { clNone is that of the theme. }
    property Accent: TColor read FAccent write SetAccent default clNone;
    property Motion: TUniversalMotion read GetMotion write SetMotion default umAuto;
    property OnChange: TNotifyEvent read FOnChange write FOnChange;
  end;

{ The theme of the controls whose form has none. }
function UniversalTheme: TUniversalTheme;
{ uui.dll is there. Without it the controls are those of Windows. }
function UniversalAvailable: Boolean;
{ Why it is not. }
function UniversalProblem: string;

var
  { For tests: the keys that somebody holds meanwhile do not count. }
  UniversalQuiet: Boolean = False;

implementation

uses
  {$IFDEF FPC}Win32Proc,{$ENDIF}
  UniversalUINumbers;

type
  TUuiSurfaceOptions = record
    Size, Flags: LongWord;
    Window: HWND;
    Callback, User: Pointer;
  end;
  TUuiPair = array[0..1] of Integer;

var
  uui_version: function: LongWord; cdecl;
  uui_last_error: function(Text: PWideChar; Room: Integer): Integer; cdecl;
  uui_themes: function(Text: PWideChar; Room: Integer): Integer; cdecl;
  uui_surface_create: function(Options: Pointer; var Surface: LongWord): Integer; cdecl;
  uui_surface_destroy: function(Surface: LongWord): Integer; cdecl;
  uui_surface_message: function(Surface: LongWord; Window: HWND; Msg: LongWord; W: WPARAM; L: LPARAM; var Answer: LRESULT): Integer; cdecl;
  uui_component_create: function(Surface, Parent, Kind: LongWord): Integer; cdecl;
  uui_component_destroy: function(Surface, Component: LongWord): Integer; cdecl;
  uui_set_int: function(Surface, Component, Prop: LongWord; Value: Integer): Integer; cdecl;
  uui_set_text: function(Surface, Component, Prop: LongWord; Text: PWideChar; Length: Integer): Integer; cdecl;
  uui_set_token: function(Surface: LongWord; Name, Value: PWideChar): Integer; cdecl;
  uui_measure: function(Surface, Component: LongWord; MaxWidth, MaxHeight: Integer; var Size: TUuiPair): Integer; cdecl;

  Library_: HMODULE = 0;
  Tried: Boolean = False;
  Problem: string = '';
  { A surface without a window, to measure before there is one. }
  Loose: LongWord = 0;
  Living: TList = nil;
  Themes: TList = nil;
  Shared: TUniversalTheme = nil;
  { The control whose window is being made. }
  Making: TUniversalSkin = nil;

const
  SkinProp = 'UniversalUISkin';

function ToWide(const Text: string): WideString;
begin
  {$IFDEF FPC}Result := UTF8Decode(Text);{$ELSE}Result := Text;{$ENDIF}
end;

function FromWide(const Text: WideString): string;
begin
  {$IFDEF FPC}Result := UTF8Encode(Text);{$ELSE}Result := Text;{$ENDIF}
end;

function UniversalAvailable: Boolean;

  function Find(const Name: string): Pointer;
  begin
    Result := GetProcAddress(Library_, PChar(Name));
    if (Result = nil) and (Problem = '') then
      Problem := 'uui.dll has no ' + Name + '.';
  end;

begin
  if not Tried then
  begin
    Tried := True;
    Library_ := LoadLibrary('uui.dll');
    if Library_ = 0 then
      Problem := 'uui.dll was not found: it goes beside the program.'
    else
    begin
      @uui_version := Find('uui_version');
      @uui_last_error := Find('uui_last_error');
      @uui_themes := Find('uui_themes');
      @uui_surface_create := Find('uui_surface_create');
      @uui_surface_destroy := Find('uui_surface_destroy');
      @uui_surface_message := Find('uui_surface_message');
      @uui_component_create := Find('uui_component_create');
      @uui_component_destroy := Find('uui_component_destroy');
      @uui_set_int := Find('uui_set_int');
      @uui_set_text := Find('uui_set_text');
      @uui_set_token := Find('uui_set_token');
      @uui_measure := Find('uui_measure');
      if (Problem = '') and ((uui_version shr 16 <> UUI_VERSION shr 16) or (uui_version and $FFFF < UUI_VERSION and $FFFF)) then
        Problem := 'uui.dll has another version.';
    end;
  end;
  Result := Problem = '';
end;

function UniversalProblem: string;
begin
  UniversalAvailable;
  Result := Problem;
end;

function Check(Answer: Integer): Integer;
var
  Room: array[0..511] of WideChar;
begin
  if (Answer = -6) and (uui_last_error(@Room[0], 512) < 512) then
    raise EUniversalUI.Create('uui.dll: ' + FromWide(WideString(PWideChar(@Room[0]))));
  if Answer < 0 then
    raise EUniversalUI.Create('uui.dll: error ' + IntToStr(Answer));
  Result := Answer;
end;

procedure PutText(Surface, Component, Prop: LongWord; const Text: WideString);
begin
  Check(uui_set_text(Surface, Component, Prop, PWideChar(Text), Length(Text)));
end;

function RedFirst(Color: TColor): Integer;
var
  C: Integer;
begin
  C := ColorToRGB(Color);
  Result := ((C and $FF) shl 16) or (C and $FF00) or ((C shr 16) and $FF);
end;

function UniversalWindowProc(Window: HWND; Msg: UINT; W: WPARAM; L: LPARAM): LRESULT; stdcall;
var
  Skin: TUniversalSkin;
begin
  if (Msg = WM_NCCREATE) and (Making <> nil) then
  begin
    SetProp(Window, SkinProp, THandle(Making));
    Making := nil;
  end;
  Skin := TUniversalSkin(GetProp(Window, SkinProp));
  if Skin <> nil then
    Result := Skin.Answer(Window, Msg, W, L)
  else
    Result := {$IFDEF FPC}DefWindowProcW{$ELSE}DefWindowProc{$ENDIF}(Window, Msg, W, L);
end;

{ TUniversalSkin }

constructor TUniversalSkin.Create(AOwner: TWinControl; AKind: LongWord);
begin
  inherited Create;
  FOwner := AOwner;
  FKind := AKind;
  FAccent := clNone;
  FMeasured := -1;
  FTokens := TStringList.Create;
  if Living = nil then
    Living := TList.Create;
  Living.Add(Self);
end;

destructor TUniversalSkin.Destroy;
begin
  Detach;
  if Making = Self then
    Making := nil;
  if Living <> nil then
    Living.Remove(Self);
  FTokens.Free;
  inherited Destroy;
end;

procedure TUniversalSkin.Prepare(var Params: TCreateParams);
begin
  if not UniversalAvailable then
    Exit;
  Making := Self;
  { the theme draws the border, inside the window }
  Params.Style := Params.Style and not WS_BORDER;
  Params.ExStyle := Params.ExStyle and not WS_EX_CLIENTEDGE;
  {$IFNDEF FPC}
  { the VCL calls this one where it would call that of Windows }
  Params.WindowClass.lpfnWndProc := @UniversalWindowProc;
  {$ENDIF}
end;

procedure TUniversalSkin.Made;
{$IFDEF FPC}
var
  Info: PWin32WindowInfo;
  Limit, Bullet, Checked, Font: LRESULT;
  First, Last: DWORD;
{$ENDIF}
begin
  Making := nil;
  {$IFDEF FPC}
  if not UniversalAvailable or (FSurface <> 0) then
    Exit;
  { Lazarus makes a control of Windows with its own procedure, and gives it some of what it has while it is made }
  Info := GetWin32WindowInfo(FOwner.Handle);
  FUnder := @Info^.DefWndProc;
  Limit := SendMessageW(FOwner.Handle, EM_GETLIMITTEXT, 0, 0);
  Bullet := SendMessageW(FOwner.Handle, EM_GETPASSWORDCHAR, 0, 0);
  Checked := SendMessageW(FOwner.Handle, BM_GETCHECK, 0, 0);
  Font := SendMessageW(FOwner.Handle, WM_GETFONT, 0, 0);
  First := 0;
  Last := 0;
  SendMessageW(FOwner.Handle, EM_GETSEL, WPARAM(@First), LPARAM(@Last));
  @Info^.DefWndProc := @UniversalWindowProc;
  Info^.needParentPaint := False;
  SetProp(FOwner.Handle, SkinProp, THandle(Self));
  Attach(FOwner.Handle);
  SendMessageW(FOwner.Handle, WM_SETFONT, Font, 0);
  case FKind of
    UUI_KIND_TEXT_FIELD:
      begin
        SendMessageW(FOwner.Handle, EM_LIMITTEXT, Limit, 0);
        SendMessageW(FOwner.Handle, EM_SETPASSWORDCHAR, Bullet, 0);
        SendMessageW(FOwner.Handle, EM_SETSEL, First, Last);
      end;
    UUI_KIND_CHECK_BOX:
      { by the message Lazarus would tell of a click }
      Check(uui_set_int(FSurface, FComponent, UUI_CHECKED, Checked));
  end;
  InvalidateRect(FOwner.Handle, nil, False);
  {$ENDIF}
end;

procedure TUniversalSkin.Attach(Window: HWND);
var
  Options: TUuiSurfaceOptions;
  {$IFDEF FPC}
  Text: WideString;
  N: Integer;
  {$ENDIF}
begin
  Options.Size := SizeOf(Options);
  Options.Flags := UUI_SURFACE_CLASSIC;
  if UniversalQuiet then
    Options.Flags := Options.Flags or UUI_SURFACE_QUIET;
  Options.Window := Window;
  Options.Callback := nil;
  Options.User := nil;
  {$IFDEF FPC}
  { the control of Windows has its text in a place of its own }
  N := CallWindowProcW(WNDPROC(FUnder), Window, WM_GETTEXTLENGTH, 0, 0);
  SetLength(Text, N);
  if N > 0 then
    CallWindowProcW(WNDPROC(FUnder), Window, WM_GETTEXT, N + 1, LPARAM(PWideChar(Text)));
  {$ENDIF}
  {$IFDEF FPC}
  { where the library looks for what the window had }
  DefWindowProcW(Window, WM_SETTEXT, 0, LPARAM(PWideChar(Text)));
  {$ENDIF}
  Check(uui_surface_create(@Options, FSurface));
  FWindow := Window;
  Dress;
  FComponent := LongWord(Check(uui_component_create(FSurface, 0, FKind)));
  Give(FSurface, FComponent);
  GiveBackground;
end;

procedure TUniversalSkin.Detach;
var
  Surface: LongWord;
begin
  if FSurface = 0 then
    Exit;
  Surface := FSurface;
  FSurface := 0;
  FComponent := 0;
  FTokens.Clear;
  uui_surface_destroy(Surface);
  RemoveProp(FWindow, SkinProp);
  FWindow := 0;
end;

function TUniversalSkin.Answer(Window: HWND; Msg: UINT; W: WPARAM; L: LPARAM): LRESULT;
begin
  Result := 0;
  case Msg of
    WM_CREATE:
      begin
        Result := {$IFDEF FPC}DefWindowProcW{$ELSE}DefWindowProc{$ENDIF}(Window, Msg, W, L);
        Attach(Window);
        Exit;
      end;
    WM_NCDESTROY:
      begin
        Detach;
        RemoveProp(Window, SkinProp);
        {$IFDEF FPC}
        { what Windows made for its control goes with it }
        Result := CallWindowProcW(WNDPROC(FUnder), Window, Msg, W, L);
        {$ELSE}
        Result := DefWindowProc(Window, Msg, W, L);
        {$ENDIF}
        Exit;
      end;
  end;
  { with DoubleBuffered, and in Lazarus always, the place to paint in comes along }
  if (Msg = WM_PAINT) and (W <> 0) then
  begin
    Msg := WM_PRINTCLIENT;
    L := PRF_CLIENT;
  end;
  if (FSurface = 0) or (uui_surface_message(FSurface, Window, Msg, W, L, Result) <= 0) then
    Result := {$IFDEF FPC}DefWindowProcW{$ELSE}DefWindowProc{$ENDIF}(Window, Msg, W, L);
end;

function TUniversalSkin.SpokenName: WideString;
var
  I: Integer;
  C: TControl;
begin
  { an edit has no name of its own: that of the label that brings the keyboard to it }
  Result := '';
  if (FKind = UUI_KIND_TEXT_FIELD) and (FOwner.Parent <> nil) then
    for I := 0 to FOwner.Parent.ControlCount - 1 do
    begin
      C := FOwner.Parent.Controls[I];
      if (C is TLabel) and (TLabel(C).FocusControl = FOwner) then
      begin
        Result := ToWide(StringReplace(TLabel(C).Caption, '&', '', [rfReplaceAll]));
        Exit;
      end;
    end;
end;

{ Puts in a component all that was given to the control. }
procedure TUniversalSkin.Give(Surface, Component: LongWord);
var
  I: Integer;
begin
  for I := 0 to High(FTexts) do
    PutText(Surface, Component, FTexts[I].Prop, FTexts[I].Value);
  for I := 0 to High(FNumbers) do
    Check(uui_set_int(Surface, Component, FNumbers[I].Prop, FNumbers[I].Value));
  PutText(Surface, Component, UUI_NAME, SpokenName);
end;

function ThemeOf(Control: TControl): TUniversalTheme;
var
  Form: TCustomForm;
  I: Integer;
begin
  Result := UniversalTheme;
  Form := GetParentForm(Control);
  if (Form = nil) or (Themes = nil) then
    Exit;
  for I := 0 to Themes.Count - 1 do
    if TUniversalTheme(Themes[I]).Owner = Form then
      Result := TUniversalTheme(Themes[I]);
end;

procedure TUniversalSkin.Dress;

  procedure DressOne(Surface: LongWord);
  var
    From: TUniversalTheme;
    Name: string;
    IsDark: Boolean;
    Color: TColor;
    I: Integer;
  begin
    From := ThemeOf(FOwner);
    Name := FTheme;
    if Name = '' then
      Name := From.Theme;
    IsDark := (FDark = udDark) or ((FDark = udAsTheme) and From.Dark);
    Color := FAccent;
    if Color = clNone then
      Color := From.Accent;
    PutText(Surface, 0, UUI_SURFACE_THEME, ToWide(Name));
    uui_set_int(Surface, 0, UUI_SURFACE_DARK, Ord(IsDark));
    if Color = clNone then
      uui_set_int(Surface, 0, UUI_SURFACE_ACCENT, -1)
    else
      uui_set_int(Surface, 0, UUI_SURFACE_ACCENT, RedFirst(Color));
    { those of before go first }
    for I := 0 to FTokens.Count - 1 do
      uui_set_token(Surface, PWideChar(ToWide(FTokens.Names[I])), nil);
    FTokens.Assign(From.FTokens);
    for I := 0 to FTokens.Count - 1 do
      uui_set_token(Surface, PWideChar(ToWide(FTokens.Names[I])), PWideChar(ToWide(FTokens.Values[FTokens.Names[I]])));
  end;

begin
  if FSurface <> 0 then
    DressOne(FSurface);
end;

procedure TUniversalSkin.GiveBackground;
begin
  if (FSurface <> 0) and (FOwner.Parent <> nil) then
    uui_set_int(FSurface, 0, UUI_SURFACE_BACKGROUND, RedFirst(FOwner.Parent.Brush.Color));
end;

procedure TUniversalSkin.Forget;
begin
  FMeasured := -1;
  if not (csLoading in FOwner.ComponentState) and not (csDestroying in FOwner.ComponentState) then
    FOwner.SetBounds(FOwner.Left, FOwner.Top, FOwner.Width, FOwner.Height);
end;

procedure TUniversalSkin.SetNumber(Prop: LongWord; Value: Integer);
var
  I: Integer;
begin
  I := 0;
  while (I < Length(FNumbers)) and (FNumbers[I].Prop <> Prop) do
    Inc(I);
  if I = Length(FNumbers) then
    SetLength(FNumbers, I + 1);
  FNumbers[I].Prop := Prop;
  FNumbers[I].Value := Value;
  if FSurface <> 0 then
    Check(uui_set_int(FSurface, FComponent, Prop, Value));
end;

function TUniversalSkin.GetNumber(Prop: LongWord; IfNone: Integer): Integer;
var
  I: Integer;
begin
  Result := IfNone;
  for I := 0 to High(FNumbers) do
    if FNumbers[I].Prop = Prop then
      Result := FNumbers[I].Value;
end;

procedure TUniversalSkin.SetText(Prop: LongWord; const Value: string);
var
  I: Integer;
begin
  I := 0;
  while (I < Length(FTexts)) and (FTexts[I].Prop <> Prop) do
    Inc(I);
  if I = Length(FTexts) then
    SetLength(FTexts, I + 1);
  FTexts[I].Prop := Prop;
  FTexts[I].Value := ToWide(Value);
  if FSurface <> 0 then
    PutText(FSurface, FComponent, Prop, FTexts[I].Value);
end;

function TUniversalSkin.GetText(Prop: LongWord): string;
var
  I: Integer;
begin
  Result := '';
  for I := 0 to High(FTexts) do
    if FTexts[I].Prop = Prop then
      Result := FromWide(FTexts[I].Value);
end;

function Measuring: LongWord;
var
  Options: TUuiSurfaceOptions;
begin
  if Loose = 0 then
  begin
    Options.Size := SizeOf(Options);
    Options.Flags := UUI_SURFACE_QUIET;
    Options.Window := 0;
    Options.Callback := nil;
    Options.User := nil;
    Check(uui_surface_create(@Options, Loose));
  end;
  Result := Loose;
end;

function TUniversalSkin.NaturalSize(MaxWidth: Integer; var Width, Height: Integer): Boolean;
var
  Keep, Made: LongWord;
  Tokens: TStringList;
  Size: TUuiPair;
  I: Integer;
begin
  Result := UniversalAvailable;
  if not Result then
    Exit;
  Keep := FSurface;
  Tokens := FTokens;
  FTokens := TStringList.Create;
  try
    FSurface := Measuring;
    Dress;
    Check(uui_set_int(Loose, 0, UUI_SURFACE_SCALE, Screen.PixelsPerInch * 1000 div 96));
    Made := LongWord(Check(uui_component_create(Loose, 0, FKind)));
    { the text of an edit does not say how large it is }
    if FKind <> UUI_KIND_TEXT_FIELD then
      PutText(Loose, Made, UUI_TEXT, ToWide(StringReplace(TButton(FOwner).Caption, '&', '', [rfReplaceAll])));
    Give(Loose, Made);
    Check(uui_measure(Loose, Made, MaxWidth, 0, Size));
    uui_component_destroy(Loose, Made);
    { the next one to be measured may have other tokens }
    for I := 0 to FTokens.Count - 1 do
      uui_set_token(Loose, PWideChar(ToWide(FTokens.Names[I])), nil);
  finally
    FTokens.Free;
    FTokens := Tokens;
    FSurface := Keep;
  end;
  Width := Size[0];
  Height := Size[1];
end;

function TUniversalSkin.NaturalHeight(Width, IfNone: Integer): Integer;
var
  W: Integer;
begin
  if (FMeasured < 0) or (FMeasuredFor <> Width) then
  begin
    FMeasured := IfNone;
    if not NaturalSize(Width, W, FMeasured) then
    begin
      FMeasured := -1;
      Result := IfNone;
      Exit;
    end;
    FMeasuredFor := Width;
  end;
  Result := FMeasured;
end;

procedure TUniversalSkin.SetTheme(const Value: string);
begin
  if FTheme = Value then
    Exit;
  FTheme := Value;
  Dress;
  Forget;
end;

procedure TUniversalSkin.SetDark(Value: TUniversalDark);
begin
  if FDark = Value then
    Exit;
  FDark := Value;
  Dress;
end;

procedure TUniversalSkin.SetAccent(Value: TColor);
begin
  if FAccent = Value then
    Exit;
  FAccent := Value;
  Dress;
end;

{ TUniversalTheme }

function UniversalTheme: TUniversalTheme;
begin
  if Shared = nil then
    Shared := TUniversalTheme.Create(nil);
  Result := Shared;
end;

constructor TUniversalTheme.Create(AOwner: TComponent);
begin
  inherited Create(AOwner);
  FTheme := 'winui';
  FAccent := clNone;
  FTokens := TStringList.Create;
  if AOwner <> nil then
  begin
    if Themes = nil then
      Themes := TList.Create;
    Themes.Add(Self);
    Changed;
  end;
end;

destructor TUniversalTheme.Destroy;
begin
  if Themes <> nil then
    Themes.Remove(Self);
  FTokens.Free;
  inherited Destroy;
end;

procedure TUniversalTheme.Loaded;
begin
  inherited Loaded;
  Changed;
end;

procedure TUniversalTheme.Changed;
var
  I: Integer;
  Skin: TUniversalSkin;
begin
  if (csLoading in ComponentState) or (csDestroying in ComponentState) then
    Exit;
  if Living <> nil then
    for I := 0 to Living.Count - 1 do
    begin
      Skin := TUniversalSkin(Living[I]);
      if ThemeOf(Skin.FOwner) <> Self then
        Continue;
      Skin.Dress;
      Skin.Forget;
    end;
  if Assigned(FOnChange) then
    FOnChange(Self);
end;

class procedure TUniversalTheme.GetNames(Names: TStrings);
var
  Room: array[0..4095] of WideChar;
  All: WideString;
  Name: WideString;
  I: Integer;
  Inside: Boolean;
begin
  Names.Clear;
  if not UniversalAvailable or (uui_themes(@Room[0], 4096) >= 4096) then
    Exit;
  All := WideString(PWideChar(@Room[0]));
  Name := '';
  Inside := True;
  { of each record, the first field }
  for I := 1 to Length(All) do
    case Ord(All[I]) of
      $1E:
        begin
          Names.Add(FromWide(Name));
          Name := '';
          Inside := True;
        end;
      $1F: Inside := False;
    else
      if Inside then
        Name := Name + All[I];
    end;
  if Name <> '' then
    Names.Add(FromWide(Name));
end;

procedure TUniversalTheme.SetTheme(const Value: string);
var
  Names: TStringList;
begin
  if FTheme = Value then
    Exit;
  if UniversalAvailable then
  begin
    Names := TStringList.Create;
    try
      GetNames(Names);
      if Names.IndexOf(Value) < 0 then
        raise EUniversalUI.Create('There is no theme "' + Value + '".');
    finally
      Names.Free;
    end;
  end;
  FTheme := Value;
  Changed;
end;

procedure TUniversalTheme.SetDark(Value: Boolean);
begin
  if FDark = Value then
    Exit;
  FDark := Value;
  Changed;
end;

procedure TUniversalTheme.SetAccent(Value: TColor);
begin
  if FAccent = Value then
    Exit;
  FAccent := Value;
  Changed;
end;

function TUniversalTheme.GetMotion: TUniversalMotion;
var
  Now: string;
begin
  Now := FTokens.Values['uui.motion'];
  Result := umAuto;
  if Now = 'on' then
    Result := umOn
  else if Now = 'off' then
    Result := umOff;
end;

procedure TUniversalTheme.SetMotion(Value: TUniversalMotion);
const
  Words: array[TUniversalMotion] of string = ('', 'on', 'off');
begin
  if Value <> GetMotion then
    SetToken('uui.motion', Words[Value]);
end;

procedure TUniversalTheme.SetToken(const Name, Value: string);
var
  I: Integer;
begin
  if (Value <> '') and UniversalAvailable then
  begin
    if uui_set_token(Measuring, PWideChar(ToWide(Name)), PWideChar(ToWide(Value))) < 0 then
      raise EUniversalUI.Create('The token "' + Name + '" does not take "' + Value + '".');
    uui_set_token(Loose, PWideChar(ToWide(Name)), nil);
  end;
  I := FTokens.IndexOfName(Name);
  if I >= 0 then
    FTokens.Delete(I);
  if Value <> '' then
    FTokens.Add(Name + '=' + Value);
  Changed;
end;

initialization

finalization
  if Loose <> 0 then
    uui_surface_destroy(Loose);
  Shared.Free;
  Themes.Free;
  Themes := nil;
  Living.Free;
  Living := nil;
end.

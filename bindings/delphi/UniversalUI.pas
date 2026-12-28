{ SPDX-License-Identifier: MPL-2.0 }

{ Made by tools/bindings.py from bindings/components.json and uui.h: change those, and not this. }

{ The controls of UniversalUI in the place of those of the VCL: each descends from the original, and has all of its properties,
  methods and events. In a form, the name of the class is all that changes. }
unit UniversalUI;

{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}
{$H+}

interface

uses
  Windows, Messages, Classes, Graphics, Controls, StdCtrls{$IFDEF FPC}, LCLType{$ENDIF}, UniversalUISkin;

type
  { Emphasis of a button; the first one is the button of the theme. }
  TUniversalButtonStyle = (
    ubsStandard, ubsFilled, ubsTonal, ubsText, ubsElevated, ubsOutlined
  );

  { Size of a button; the first one is that of the theme. }
  TUniversalButtonSize = (
    ubzDefault, ubzExtraSmall, ubzSmall, ubzMedium, ubzLarge, ubzExtraLarge
  );

  { Look of the box of a field. }
  TUniversalFieldStyle = (
    ufsOutlined, ufsFilled
  );

  { An icon of the library. }
  TUniversalIcon = (
    uiNone, uiMenu, uiEdit, uiInbox, uiArticle, uiChat, uiVideo, uiGear, uiSearch, uiStar, uiTrash, uiChevron, uiCheck, uiGrid,
    uiMore, uiClose, uiMin, uiMax, uiReply, uiReplyAll, uiForward, uiPrint, uiFolder, uiMute, uiOpen, uiSave, uiExit, uiUndo,
    uiRedo, uiCut, uiCopy, uiPaste, uiInfo, uiKeyboard, uiBack, uiPie, uiLayers, uiPlay, uiBell, uiDisk, uiDir, uiClock, uiApp,
    uiShield, uiBrush, uiCode, uiTheme, uiScale, uiWin, uiButton, uiFont, uiPalette, uiFile, uiRows, uiRight, uiUp, uiDiag,
    uiPlus, uiLeft, uiUpDown, uiSideBar, uiCalendar, uiWarning, uiFilter
  );

  { Text field of one line. }
  TUniversalEdit = class(TEdit)
  private
    FSkin: TUniversalSkin;
    function ReadTheme: string;
    procedure PutTheme(const Value: string);
    function ReadDark: TUniversalDark;
    procedure PutDark(Value: TUniversalDark);
    function ReadAccent: TColor;
    procedure PutAccent(Value: TColor);
    function ReadFieldStyle: TUniversalFieldStyle;
    procedure PutFieldStyle(Value: TUniversalFieldStyle);
    function ReadIcon: TUniversalIcon;
    procedure PutIcon(Value: TUniversalIcon);
    function ReadLabelText: string;
    procedure PutLabelText(const Value: string);
    function ReadHelperText: string;
    procedure PutHelperText(const Value: string);
    function ReadPlaceholderText: string;
    procedure PutPlaceholderText(const Value: string);
    function ReadRequired: Boolean;
    procedure PutRequired(Value: Boolean);
    function ReadErrorText: string;
    procedure PutErrorText(const Value: string);
    { nothing is painted before the control: it would be seen }
    procedure WMEraseBkgnd(var Message: TWMEraseBkgnd); message WM_ERASEBKGND;
    procedure CMParentColorChanged(var Message: TMessage); message CM_PARENTCOLORCHANGED;
  protected
    procedure CreateParams(var Params: TCreateParams); override;
    procedure CreateWnd; override;
    {$IFDEF FPC}
    procedure CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean); override;
    {$ENDIF}
  public
    constructor Create(AOwner: TComponent); override;
    destructor Destroy; override;
    procedure SetBounds(ALeft, ATop, AWidth, AHeight: Integer); override;
    { What is behind it, for what is not here. }
    property Skin: TUniversalSkin read FSkin;
    { Marks the field as wrong, with the reason. }
    property ErrorText: string read ReadErrorText write PutErrorText;
  published
    { Theme of this control; empty is that of the form. }
    property Theme: string read ReadTheme write PutTheme;
    property Dark: TUniversalDark read ReadDark write PutDark default udAsTheme;
    { Accent colour of this control; clNone is that of the form. }
    property Accent: TColor read ReadAccent write PutAccent default clNone;
    { Look of the box. }
    property FieldStyle: TUniversalFieldStyle read ReadFieldStyle write PutFieldStyle default ufsOutlined;
    { Icon at the start of the field. }
    property Icon: TUniversalIcon read ReadIcon write PutIcon default uiNone;
    { Name of the field: above it, or inside it in the themes that float it. }
    property LabelText: string read ReadLabelText write PutLabelText;
    { Line below the field. }
    property HelperText: string read ReadHelperText write PutHelperText;
    { Text shown while the field is empty. }
    property PlaceholderText: string read ReadPlaceholderText write PutPlaceholderText;
    { Assistive technology tells that it has to be filled. }
    property Required: Boolean read ReadRequired write PutRequired default False;
  end;

  { Button drawn by the theme. }
  TUniversalButton = class(TButton)
  private
    FSkin: TUniversalSkin;
    function ReadTheme: string;
    procedure PutTheme(const Value: string);
    function ReadDark: TUniversalDark;
    procedure PutDark(Value: TUniversalDark);
    function ReadAccent: TColor;
    procedure PutAccent(Value: TColor);
    function ReadButtonStyle: TUniversalButtonStyle;
    procedure PutButtonStyle(Value: TUniversalButtonStyle);
    function ReadIcon: TUniversalIcon;
    procedure PutIcon(Value: TUniversalIcon);
    function ReadButtonSize: TUniversalButtonSize;
    procedure PutButtonSize(Value: TUniversalButtonSize);
    function ReadSquare: Boolean;
    procedure PutSquare(Value: Boolean);
    { nothing is painted before the control: it would be seen }
    procedure WMEraseBkgnd(var Message: TWMEraseBkgnd); message WM_ERASEBKGND;
    procedure CMParentColorChanged(var Message: TMessage); message CM_PARENTCOLORCHANGED;
  protected
    procedure CreateParams(var Params: TCreateParams); override;
    procedure CreateWnd; override;
    {$IFDEF FPC}
    procedure CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean); override;
    {$ENDIF}
  public
    constructor Create(AOwner: TComponent); override;
    destructor Destroy; override;
    { What is behind it, for what is not here. }
    property Skin: TUniversalSkin read FSkin;
  published
    { Theme of this control; empty is that of the form. }
    property Theme: string read ReadTheme write PutTheme;
    property Dark: TUniversalDark read ReadDark write PutDark default udAsTheme;
    { Accent colour of this control; clNone is that of the form. }
    property Accent: TColor read ReadAccent write PutAccent default clNone;
    { Emphasis; the standard one is the button of the theme. }
    property ButtonStyle: TUniversalButtonStyle read ReadButtonStyle write PutButtonStyle default ubsStandard;
    { Icon before the text. }
    property Icon: TUniversalIcon read ReadIcon write PutIcon default uiNone;
    { Size of the text, the icon and the corners; the rectangle is that of the form. }
    property ButtonSize: TUniversalButtonSize read ReadButtonSize write PutButtonSize default ubzDefault;
    { Square with rounded corners, where the theme has round buttons. }
    property Square: Boolean read ReadSquare write PutSquare default False;
  end;

  { Check box. }
  TUniversalCheckBox = class(TCheckBox)
  private
    FSkin: TUniversalSkin;
    function ReadTheme: string;
    procedure PutTheme(const Value: string);
    function ReadDark: TUniversalDark;
    procedure PutDark(Value: TUniversalDark);
    function ReadAccent: TColor;
    procedure PutAccent(Value: TColor);
    { nothing is painted before the control: it would be seen }
    procedure WMEraseBkgnd(var Message: TWMEraseBkgnd); message WM_ERASEBKGND;
    procedure CMParentColorChanged(var Message: TMessage); message CM_PARENTCOLORCHANGED;
  protected
    procedure CreateParams(var Params: TCreateParams); override;
    procedure CreateWnd; override;
    {$IFDEF FPC}
    procedure CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean); override;
    {$ENDIF}
  public
    constructor Create(AOwner: TComponent); override;
    destructor Destroy; override;
    { What is behind it, for what is not here. }
    property Skin: TUniversalSkin read FSkin;
  published
    { Theme of this control; empty is that of the form. }
    property Theme: string read ReadTheme write PutTheme;
    property Dark: TUniversalDark read ReadDark write PutDark default udAsTheme;
    { Accent colour of this control; clNone is that of the form. }
    property Accent: TColor read ReadAccent write PutAccent default clNone;
  end;

implementation

uses
  UniversalUINumbers;

{ TUniversalEdit }

constructor TUniversalEdit.Create(AOwner: TComponent);
begin
  inherited Create(AOwner);
  FSkin := TUniversalSkin.Create(Self, UUI_KIND_TEXT_FIELD);
  FSkin.Forget;
end;

destructor TUniversalEdit.Destroy;
begin
  inherited Destroy;
  { the window went, and it was in use until then }
  FSkin.Free;
end;

procedure TUniversalEdit.CreateParams(var Params: TCreateParams);
begin
  inherited CreateParams(Params);
  FSkin.Prepare(Params);
end;

procedure TUniversalEdit.CreateWnd;
begin
  inherited CreateWnd;
  FSkin.Made;
end;

procedure TUniversalEdit.WMEraseBkgnd(var Message: TWMEraseBkgnd);
begin
  if UniversalAvailable then
    Message.Result := 1
  else
    inherited;
end;

procedure TUniversalEdit.CMParentColorChanged(var Message: TMessage);
begin
  inherited;
  if FSkin <> nil then
    FSkin.GiveBackground;
end;

procedure TUniversalEdit.SetBounds(ALeft, ATop, AWidth, AHeight: Integer);
begin
  { the inherited constructor comes here too }
  if (FSkin <> nil) and AutoSize and not (Align in [alLeft, alRight, alClient]) then
    AHeight := FSkin.NaturalHeight(AWidth, AHeight);
  inherited SetBounds(ALeft, ATop, AWidth, AHeight);
end;

{$IFDEF FPC}
procedure TUniversalEdit.CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean);
begin
  inherited CalculatePreferredSize(PreferredWidth, PreferredHeight, WithThemeSpace);
  if FSkin <> nil then
    PreferredHeight := FSkin.NaturalHeight(Width, PreferredHeight);
end;
{$ENDIF}

function TUniversalEdit.ReadTheme: string;
begin
  Result := FSkin.Theme;
end;

procedure TUniversalEdit.PutTheme(const Value: string);
begin
  FSkin.Theme := Value;
end;

function TUniversalEdit.ReadDark: TUniversalDark;
begin
  Result := FSkin.Dark;
end;

procedure TUniversalEdit.PutDark(Value: TUniversalDark);
begin
  FSkin.Dark := Value;
end;

function TUniversalEdit.ReadAccent: TColor;
begin
  Result := FSkin.Accent;
end;

procedure TUniversalEdit.PutAccent(Value: TColor);
begin
  FSkin.Accent := Value;
end;

function TUniversalEdit.ReadFieldStyle: TUniversalFieldStyle;
begin
  Result := TUniversalFieldStyle(FSkin.GetNumber(UUI_VARIANT, 0));
end;

procedure TUniversalEdit.PutFieldStyle(Value: TUniversalFieldStyle);
begin
  FSkin.SetNumber(UUI_VARIANT, Ord(Value));
end;

function TUniversalEdit.ReadIcon: TUniversalIcon;
begin
  Result := TUniversalIcon(FSkin.GetNumber(UUI_ICON, 0));
end;

procedure TUniversalEdit.PutIcon(Value: TUniversalIcon);
begin
  FSkin.SetNumber(UUI_ICON, Ord(Value));
end;

function TUniversalEdit.ReadLabelText: string;
begin
  Result := FSkin.GetText(UUI_LABEL);
end;

procedure TUniversalEdit.PutLabelText(const Value: string);
begin
  FSkin.SetText(UUI_LABEL, Value);
  FSkin.Forget;
end;

function TUniversalEdit.ReadHelperText: string;
begin
  Result := FSkin.GetText(UUI_HELPER);
end;

procedure TUniversalEdit.PutHelperText(const Value: string);
begin
  FSkin.SetText(UUI_HELPER, Value);
  FSkin.Forget;
end;

function TUniversalEdit.ReadPlaceholderText: string;
begin
  Result := FSkin.GetText(UUI_PLACEHOLDER);
end;

procedure TUniversalEdit.PutPlaceholderText(const Value: string);
begin
  FSkin.SetText(UUI_PLACEHOLDER, Value);
end;

function TUniversalEdit.ReadRequired: Boolean;
begin
  Result := FSkin.GetNumber(UUI_REQUIRED, 0) <> 0;
end;

procedure TUniversalEdit.PutRequired(Value: Boolean);
begin
  FSkin.SetNumber(UUI_REQUIRED, Ord(Value));
end;

function TUniversalEdit.ReadErrorText: string;
begin
  Result := FSkin.GetText(UUI_ERROR);
end;

procedure TUniversalEdit.PutErrorText(const Value: string);
begin
  FSkin.SetText(UUI_ERROR, Value);
  FSkin.Forget;
end;

{ TUniversalButton }

constructor TUniversalButton.Create(AOwner: TComponent);
begin
  inherited Create(AOwner);
  FSkin := TUniversalSkin.Create(Self, UUI_KIND_BUTTON);
end;

destructor TUniversalButton.Destroy;
begin
  inherited Destroy;
  { the window went, and it was in use until then }
  FSkin.Free;
end;

procedure TUniversalButton.CreateParams(var Params: TCreateParams);
begin
  inherited CreateParams(Params);
  FSkin.Prepare(Params);
end;

procedure TUniversalButton.CreateWnd;
begin
  inherited CreateWnd;
  FSkin.Made;
end;

procedure TUniversalButton.WMEraseBkgnd(var Message: TWMEraseBkgnd);
begin
  if UniversalAvailable then
    Message.Result := 1
  else
    inherited;
end;

procedure TUniversalButton.CMParentColorChanged(var Message: TMessage);
begin
  inherited;
  if FSkin <> nil then
    FSkin.GiveBackground;
end;

{$IFDEF FPC}
procedure TUniversalButton.CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean);
begin
  inherited CalculatePreferredSize(PreferredWidth, PreferredHeight, WithThemeSpace);
  if FSkin <> nil then
    FSkin.NaturalSize(0, PreferredWidth, PreferredHeight);
end;
{$ENDIF}

function TUniversalButton.ReadTheme: string;
begin
  Result := FSkin.Theme;
end;

procedure TUniversalButton.PutTheme(const Value: string);
begin
  FSkin.Theme := Value;
end;

function TUniversalButton.ReadDark: TUniversalDark;
begin
  Result := FSkin.Dark;
end;

procedure TUniversalButton.PutDark(Value: TUniversalDark);
begin
  FSkin.Dark := Value;
end;

function TUniversalButton.ReadAccent: TColor;
begin
  Result := FSkin.Accent;
end;

procedure TUniversalButton.PutAccent(Value: TColor);
begin
  FSkin.Accent := Value;
end;

function TUniversalButton.ReadButtonStyle: TUniversalButtonStyle;
begin
  Result := TUniversalButtonStyle(FSkin.GetNumber(UUI_VARIANT, 0));
end;

procedure TUniversalButton.PutButtonStyle(Value: TUniversalButtonStyle);
begin
  FSkin.SetNumber(UUI_VARIANT, Ord(Value));
end;

function TUniversalButton.ReadIcon: TUniversalIcon;
begin
  Result := TUniversalIcon(FSkin.GetNumber(UUI_ICON, 0));
end;

procedure TUniversalButton.PutIcon(Value: TUniversalIcon);
begin
  FSkin.SetNumber(UUI_ICON, Ord(Value));
end;

function TUniversalButton.ReadButtonSize: TUniversalButtonSize;
begin
  Result := TUniversalButtonSize(FSkin.GetNumber(UUI_BUTTON_SIZE, 0));
end;

procedure TUniversalButton.PutButtonSize(Value: TUniversalButtonSize);
begin
  FSkin.SetNumber(UUI_BUTTON_SIZE, Ord(Value));
end;

function TUniversalButton.ReadSquare: Boolean;
begin
  Result := FSkin.GetNumber(UUI_SQUARE, 0) <> 0;
end;

procedure TUniversalButton.PutSquare(Value: Boolean);
begin
  FSkin.SetNumber(UUI_SQUARE, Ord(Value));
end;

{ TUniversalCheckBox }

constructor TUniversalCheckBox.Create(AOwner: TComponent);
begin
  inherited Create(AOwner);
  FSkin := TUniversalSkin.Create(Self, UUI_KIND_CHECK_BOX);
end;

destructor TUniversalCheckBox.Destroy;
begin
  inherited Destroy;
  { the window went, and it was in use until then }
  FSkin.Free;
end;

procedure TUniversalCheckBox.CreateParams(var Params: TCreateParams);
begin
  inherited CreateParams(Params);
  FSkin.Prepare(Params);
end;

procedure TUniversalCheckBox.CreateWnd;
begin
  inherited CreateWnd;
  FSkin.Made;
end;

procedure TUniversalCheckBox.WMEraseBkgnd(var Message: TWMEraseBkgnd);
begin
  if UniversalAvailable then
    Message.Result := 1
  else
    inherited;
end;

procedure TUniversalCheckBox.CMParentColorChanged(var Message: TMessage);
begin
  inherited;
  if FSkin <> nil then
    FSkin.GiveBackground;
end;

{$IFDEF FPC}
procedure TUniversalCheckBox.CalculatePreferredSize(var PreferredWidth, PreferredHeight: Integer; WithThemeSpace: Boolean);
begin
  inherited CalculatePreferredSize(PreferredWidth, PreferredHeight, WithThemeSpace);
  if FSkin <> nil then
    FSkin.NaturalSize(0, PreferredWidth, PreferredHeight);
end;
{$ENDIF}

function TUniversalCheckBox.ReadTheme: string;
begin
  Result := FSkin.Theme;
end;

procedure TUniversalCheckBox.PutTheme(const Value: string);
begin
  FSkin.Theme := Value;
end;

function TUniversalCheckBox.ReadDark: TUniversalDark;
begin
  Result := FSkin.Dark;
end;

procedure TUniversalCheckBox.PutDark(Value: TUniversalDark);
begin
  FSkin.Dark := Value;
end;

function TUniversalCheckBox.ReadAccent: TColor;
begin
  Result := FSkin.Accent;
end;

procedure TUniversalCheckBox.PutAccent(Value: TColor);
begin
  FSkin.Accent := Value;
end;

end.

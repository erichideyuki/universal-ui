{ SPDX-License-Identifier: MPL-2.0 }

{ A form with the original controls. The test compiles it as it is, and again after a replace-all of the names of the classes. }
unit SampleForm;

{$IFDEF FPC}{$MODE DELPHI}{$ENDIF}

interface

uses
  SysUtils, Classes, Controls, StdCtrls, Forms;

type
  TSample = class(TForm)
    NameLabel: TLabel;
    NameEdit: TEdit;
    CodeEdit: TEdit;
    FixedEdit: TEdit;
    SecretEdit: TEdit;
    SaveButton: TButton;
    CancelButton: TButton;
    KeepBox: TCheckBox;
    ThreeBox: TCheckBox;
    procedure Changed(Sender: TObject);
    procedure Clicked(Sender: TObject);
    procedure Entered(Sender: TObject);
    procedure Left_(Sender: TObject);
    procedure KeyWentDown(Sender: TObject; var Key: Word; Shift: TShiftState);
    procedure KeyTyped(Sender: TObject; var Key: Char);
    procedure MouseWentDown(Sender: TObject; Button: TMouseButton; Shift: TShiftState; X, Y: Integer);
  public
    Log: TStringList;
    constructor Create(AOwner: TComponent); override;
    destructor Destroy; override;
    procedure Say(const What: string);
    { A program has routines that take the classes of the VCL. }
    function IsFilled(Edit: TCustomEdit): Boolean;
  end;

implementation

{$IFDEF FPC}{$R *.lfm}{$ELSE}{$R *.dfm}{$ENDIF}

constructor TSample.Create(AOwner: TComponent);
begin
  Log := TStringList.Create;
  inherited Create(AOwner);
end;

destructor TSample.Destroy;
begin
  inherited Destroy;
  Log.Free;
end;

procedure TSample.Say(const What: string);
begin
  Log.Add(What);
end;

function TSample.IsFilled(Edit: TCustomEdit): Boolean;
begin
  Result := Edit.Text <> '';
end;

procedure TSample.Changed(Sender: TObject);
begin
  Say((Sender as TEdit).Name + ' changed to "' + TEdit(Sender).Text + '"');
end;

procedure TSample.Clicked(Sender: TObject);
begin
  if Sender is TCheckBox then
    Say(TCheckBox(Sender).Name + ' clicked: ' + IntToStr(Ord(TCheckBox(Sender).State)))
  else
    Say((Sender as TButton).Name + ' clicked');
end;

procedure TSample.Entered(Sender: TObject);
begin
  Say(TControl(Sender).Name + ' entered');
end;

procedure TSample.Left_(Sender: TObject);
begin
  Say(TControl(Sender).Name + ' left');
end;

procedure TSample.KeyWentDown(Sender: TObject; var Key: Word; Shift: TShiftState);
begin
  Say(TControl(Sender).Name + ' key ' + IntToStr(Key));
  { a program may take a key for itself }
  if Key = 35 then
    Key := 0;
end;

procedure TSample.KeyTyped(Sender: TObject; var Key: Char);
begin
  Say(TControl(Sender).Name + ' typed ' + IntToStr(Ord(Key)));
  { and only take some characters, or change them }
  if not (Key in ['0'..'9', #8, ',']) then
    Key := #0;
  if Key = ',' then
    Key := '.';
end;

procedure TSample.MouseWentDown(Sender: TObject; Button: TMouseButton; Shift: TShiftState; X, Y: Integer);
begin
  Say(TControl(Sender).Name + ' pressed at ' + IntToStr(X) + ', ' + IntToStr(Y));
end;

end.

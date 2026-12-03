{ O mesmo cliente de email da POC (`src\mail.rs`), feito com os controles nativos do Windows pela VCL do Delphi 7:
  botões, caixa de edição, caixa de lista desenhada pelo dono e uma área de rolagem com painéis. Serve de
  comparação: mesma tela, mesmos emails, mesmo Windows 95, medido por `comparacao\medir.py`.

  Este arquivo fica em UTF-8 no repositório; `compilar.sh` converte para Windows-1252 antes de chamar o dcc32. }
program EmailVcl;

uses
  Windows, Messages, SysUtils, Classes, Graphics, Controls, Forms, StdCtrls, ExtCtrls;

type
  TMsg = record
    From, Time, Body: string;
  end;
  TMail = record
    Subject, Dest: string;
    Starred: Boolean;
    Msgs: array of TMsg;
  end;

  TMain = class(TForm)
  private
    Nav, ListPane, Detail, Head: TPanel;
    Search: TEdit;
    List: TListBox;
    Title, Count: TLabel;
    Box: TScrollBox;
    Shown, ShownWidth: Integer;
    procedure DrawMail(Control: TWinControl; Index: Integer; Rect: TRect; State: TOwnerDrawState);
    procedure ListClick(Sender: TObject);
    procedure BoxResize(Sender: TObject);
    procedure ShowMail(Index: Integer);
  public
    constructor Create(AOwner: TComponent); override;
  end;

const
  NL = #13#10#13#10;
  ITEM = 64;

var
  Mails: array of TMail;
  Main: TMain;

procedure Mail(const Subject, Dest: string);
begin
  SetLength(Mails, Length(Mails) + 1);
  Mails[High(Mails)].Subject := Subject;
  Mails[High(Mails)].Dest := Dest;
  Mails[High(Mails)].Starred := False;
end;

procedure Msg(const From, Time, Body: string);
var
  n: Integer;
begin
  n := Length(Mails[High(Mails)].Msgs);
  SetLength(Mails[High(Mails)].Msgs, n + 1);
  Mails[High(Mails)].Msgs[n].From := From;
  Mails[High(Mails)].Msgs[n].Time := Time;
  Mails[High(Mails)].Msgs[n].Body := Body;
end;

procedure Fill;
begin
  Mail('Feijoada de sábado', 'Para mim, Zeca e Lia');
  Msg('Dona Marta', 'há 10 min', 'Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. ' +
    'Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome.');
  Mail('Clube do jantar', 'Para mim, Zeca e Lia');
  Msg('Sofia Duarte', 'há 20 min', 'Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. ' +
    'Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ' +
    'ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)' + NL + 'Sofia');
  Msg('Eu', 'há 4 min', 'Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. ' +
    'Se der errado, a sobremesa é por minha conta.' + NL + 'Alguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã.');
  Msg('Lia Macedo', 'há 2 min', 'Reservo eu. Mesa para seis, às oito, em nome do clube.');
  Mail('Este programa de culinária é a sua cara', 'Para mim');
  Msg('Lia Macedo', 'há 2 horas', 'Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda ' +
    'para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim.');
  Mail('Orçamento do conserto', 'Para mim');
  Msg('Oficina do Raul', 'há 3 horas', 'Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. ' +
    'Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã.');
  Mail('Fotos da trilha', 'Para mim, Bia e Tom');
  Mails[High(Mails)].Starred := True;
  Msg('Bia Nogueira', 'ontem', 'Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. ' +
    'A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo.');
  Msg('Tom Reis', 'ontem', 'Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida.');
  Mail('Reunião de condomínio', 'Para os moradores');
  Msg('Síndico', 'ontem', 'Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, ' +
    'o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito.');
  Mail('Sua assinatura vence em 5 dias', 'Para mim');
  Msg('Jornal da Cidade', 'segunda', 'Olá! Sua assinatura vence em 5 dias. Para continuar recebendo a edição de domingo em casa e o acesso ' +
    'completo ao site, renove até sexta. Quem renova por um ano ganha dois meses.');
  Mail('Receita do pão', 'Para mim');
  Msg('Vó Nena', 'domingo', 'Meu filho, a receita do pão é esta: um quilo de farinha, dois ovos, um copo de leite morno, uma colher de fermento, ' +
    'sal e paciência. Sova bem e deixa crescer até dobrar. Não abre o forno antes da hora, que ele murcha.');
end;

constructor TMain.Create(AOwner: TComponent);
const
  NAMES: array[0..4] of string = ('Escrever', 'Entrada', 'Artigos', 'Conversas', 'Vídeo');
var
  i: Integer;
  b: TButton;
begin
  CreateNew(AOwner);
  Caption := 'Universal UI - Correio (VCL)';
  Font.Name := 'MS Sans Serif';
  Font.Size := 8;
  SetBounds(40, 40, 1040, 720);
  WindowState := wsMaximized;
  Shown := -1;

  Nav := TPanel.Create(Self);
  Nav.Parent := Self;
  Nav.Align := alLeft;
  Nav.Width := 80;
  Nav.BevelOuter := bvNone;
  for i := 0 to High(NAMES) do
  begin
    b := TButton.Create(Self);
    b.Parent := Nav;
    b.SetBounds(4, 6 + i * 34, 72, 28);
    b.Caption := NAMES[i];
    b.TabStop := False;
  end;

  ListPane := TPanel.Create(Self);
  ListPane.Parent := Self;
  ListPane.Left := 100;
  ListPane.Align := alLeft;
  ListPane.Width := 300;
  ListPane.BevelOuter := bvNone;
  Search := TEdit.Create(Self);
  Search.Parent := ListPane;
  Search.Align := alTop;
  Search.Text := 'Buscar nas mensagens';
  Search.TabStop := False;
  List := TListBox.Create(Self);
  List.Parent := ListPane;
  List.Align := alClient;
  List.Style := lbOwnerDrawFixed;
  List.ItemHeight := ITEM;
  List.OnDrawItem := DrawMail;
  List.OnClick := ListClick;
  for i := 0 to High(Mails) do
    List.Items.Add(Mails[i].Subject);

  Detail := TPanel.Create(Self);
  Detail.Parent := Self;
  Detail.Align := alClient;
  Detail.BevelOuter := bvNone;
  Head := TPanel.Create(Self);
  Head.Parent := Detail;
  Head.Align := alTop;
  Head.Height := 44;
  Head.BevelOuter := bvNone;
  Title := TLabel.Create(Self);
  Title.Parent := Head;
  Title.SetBounds(10, 4, 400, 20);
  Title.Font.Size := 12;
  Title.Font.Style := [fsBold];
  Count := TLabel.Create(Self);
  Count.Parent := Head;
  Count.SetBounds(10, 26, 400, 14);
  Count.Font.Color := clGrayText;
  b := TButton.Create(Self);
  b.Parent := Head;
  b.Caption := 'Apagar';
  b.SetBounds(420, 8, 64, 26);
  b.TabStop := False;

  Box := TScrollBox.Create(Self);
  Box.Parent := Detail;
  Box.Align := alClient;
  Box.Color := clBtnFace;
  Box.OnResize := BoxResize;

  List.ItemIndex := 1;
  ActiveControl := List;
  ShowMail(1);
end;

procedure Star(Canvas: TCanvas; cx, cy: Integer; Filled: Boolean);
var
  p: array[0..9] of TPoint;
  i: Integer;
  r: Double;
begin
  for i := 0 to 9 do
  begin
    if Odd(i) then r := 2.6 else r := 6.5;
    p[i].X := cx + Round(r * Sin(i * Pi / 5));
    p[i].Y := cy - Round(r * Cos(i * Pi / 5));
  end;
  if Filled then Canvas.Brush.Color := Canvas.Pen.Color;
  Canvas.Polygon(p);
end;

procedure TMain.DrawMail(Control: TWinControl; Index: Integer; Rect: TRect; State: TOwnerDrawState);
var
  c: TCanvas;
  r: TRect;
  first: TMsg;
  back: TColor;
begin
  c := List.Canvas;
  first := Mails[Index].Msgs[0];
  back := c.Brush.Color;
  c.FillRect(Rect);
  c.Font.Style := [fsBold];
  c.TextOut(Rect.Left + 6, Rect.Top + 5, first.From);
  c.TextOut(Rect.Left + 6, Rect.Top + 23, Mails[Index].Subject);
  c.Font.Style := [];
  c.TextOut(Rect.Right - 6 - c.TextWidth(first.Time), Rect.Top + 5, first.Time);
  r := Classes.Rect(Rect.Left + 6, Rect.Top + 41, Rect.Right - 6, Rect.Bottom - 4);
  DrawText(c.Handle, PChar(first.Body), -1, r, DT_SINGLELINE or DT_END_ELLIPSIS or DT_NOPREFIX);
  c.Pen.Color := c.Font.Color;
  c.Brush.Color := back;
  Star(c, Rect.Right - 14, Rect.Top + 29, Mails[Index].Starred);
  c.Brush.Color := back;
  c.Pen.Color := clBtnShadow;
  c.MoveTo(Rect.Left, Rect.Bottom - 1);
  c.LineTo(Rect.Right, Rect.Bottom - 1);
end;

procedure TMain.ListClick(Sender: TObject);
begin
  ShowMail(List.ItemIndex);
end;

procedure TMain.BoxResize(Sender: TObject);
begin
  if (Shown >= 0) and (Box.Width <> ShownWidth) then
    ShowMail(Shown);
end;

{ O detalhe: um painel por mensagem da conversa, com remetente, destinatários, hora, texto e, na primeira, os botões. }
procedure TMain.ShowMail(Index: Integer);
var
  i, y, w: Integer;
  card: TPanel;
  l: TLabel;
  b: TButton;
begin
  if (Index < 0) or (Box = nil) then Exit;
  Shown := Index;
  Title.Caption := Mails[Index].Subject;
  if Length(Mails[Index].Msgs) = 1 then Count.Caption := '1 mensagem'
  else Count.Caption := IntToStr(Length(Mails[Index].Msgs)) + ' mensagens';
  SendMessage(Box.Handle, WM_SETREDRAW, 0, 0);
  try
    Box.VertScrollBar.Position := 0;
    while Box.ControlCount > 0 do
      Box.Controls[0].Free;
    w := Box.Width - 20 - GetSystemMetrics(SM_CXVSCROLL);
    ShownWidth := Box.Width;
    y := 8;
    for i := 0 to High(Mails[Index].Msgs) do
    begin
      card := TPanel.Create(Box);
      card.Parent := Box;
      card.BevelOuter := bvLowered;
      card.Color := clWindow;
      l := TLabel.Create(card);
      l.Parent := card;
      l.Font.Style := [fsBold];
      l.Caption := Mails[Index].Msgs[i].From;
      l.SetBounds(10, 8, l.Width, l.Height);
      l := TLabel.Create(card);
      l.Parent := card;
      l.Caption := Mails[Index].Msgs[i].Time;
      l.Left := w - 10 - l.Width;
      l.Top := 8;
      l := TLabel.Create(card);
      l.Parent := card;
      l.Font.Color := clGrayText;
      l.Caption := Mails[Index].Dest;
      l.SetBounds(10, 24, l.Width, l.Height);
      l := TLabel.Create(card);
      l.Parent := card;
      l.AutoSize := False;
      l.WordWrap := True;
      l.SetBounds(10, 48, w - 20, 13);
      l.Caption := Mails[Index].Msgs[i].Body;
      l.AutoSize := True;
      card.SetBounds(8, y, w, l.Top + l.Height + 12);
      if i = 0 then
      begin
        b := TButton.Create(card);
        b.Parent := card;
        b.Caption := 'Responder';
        b.SetBounds(10, l.Top + l.Height + 10, 110, 24);
        b.TabStop := False;
        b := TButton.Create(card);
        b.Parent := card;
        b.Caption := 'Responder a todos';
        b.SetBounds(128, l.Top + l.Height + 10, 130, 24);
        b.TabStop := False;
        card.Height := card.Height + 34;
      end;
      y := y + card.Height + 8;
    end;
  finally
    SendMessage(Box.Handle, WM_SETREDRAW, 1, 0);
    RedrawWindow(Box.Handle, nil, 0, RDW_ERASE or RDW_FRAME or RDW_INVALIDATE or RDW_ALLCHILDREN);
  end;
end;

begin
  Fill;
  Application.Initialize;
  Application.CreateForm(TMain, Main);
  Application.Run;
end.

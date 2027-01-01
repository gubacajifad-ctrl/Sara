#ifndef Version
#define Version "1.19.0"
#endif
#define ModelHash GetSHA256OfFile(SourcePath + "\..\voz\modelos\base-q8.bin")
[Setup]
AppId={{B9D59A92-630C-47AD-804A-738182F209B5}
AppName=Sara
AppVersion={#Version}
AppPublisher=gubacajifad-ctrl
AppPublisherURL=https://github.com/gubacajifad-ctrl/Sara
AppUpdatesURL=https://github.com/gubacajifad-ctrl/Sara/releases
VersionInfoVersion={#Version}.0
VersionInfoDescription=Instalação da Sara
VersionInfoProductName=Sara
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={localappdata}\Programs\Sara
DefaultGroupName=Sara
DisableWelcomePage=no
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
AllowNoIcons=no
WizardStyle=modern
WizardResizable=no
WizardImageFile=sky.bmp
WizardSmallImageFile=fox.bmp
WizardImageStretch=yes
SetupIconFile=Sara.ico
UninstallDisplayIcon={app}\Sara.ico
OutputDir=..\dist
OutputBaseFilename=Sara-Setup
Compression=lzma2/normal
SolidCompression=no
CloseApplications=yes
RestartApplications=no
ChangesAssociations=no
ShowLanguageDialog=no
SetupLogging=no
[Languages]
Name: "ptbr"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"
[Messages]
SetupWindowTitle=Instalação da %1
ButtonNext=&Instalar
ButtonInstall=&Instalar
FinishedHeadingLabel=Sara instalada
FinishedLabel=A Sara já pode ser aberta pelo menu Iniciar.%n%nDê dois cliques na raposa e escolha um provedor de conversa em Configurações. Para falar, clique com o botão esquerdo na raposa.
[Files]
Source: "..\roupas\pecas.fox"; DestDir: "{app}\roupas"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "..\roupas\LEIA-ME.txt"; DestDir: "{app}\roupas"; Flags: ignoreversion
Source: "..\assets\Font-Awesome-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\setup\Sara.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "Sara.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\voz\sara-voz.exe"; DestDir: "{app}\voz"; Flags: ignoreversion
Source: "..\docs\LICENCAS-VOZ.txt"; DestDir: "{app}\voz"; Flags: ignoreversion
#if FileExists(SourcePath + "\..\target\asr\bin\quantize.exe")
Source: "..\target\asr\bin\quantize.exe"; Flags: dontcopy
#else
#define PrebuiltQ8
Source: "..\voz\modelos\base-q8.bin"; DestDir: "{app}\voz\modelos"; Flags: ignoreversion
#endif
Source: "..\voz\modelos\tiny-q5.bin"; DestDir: "{app}\voz\modelos"; Flags: ignoreversion
Source: "..\voz\modelos\base.bin"; DestDir: "{app}\voz\modelos"; Flags: ignoreversion; AfterInstall: PrepareModel
[UninstallRun]
Filename: "{app}\Sara.exe"; Parameters: "--cancel-alerts"; Flags: runhidden waituntilterminated skipifdoesntexist; RunOnceId: "SaraCancelAlerts"
[UninstallDelete]
Type: files; Name: "{app}\voz\modelos\base-q8.bin"
[Icons]
Name: "{userprograms}\Sara"; Filename: "{app}\Sara.exe"; IconFilename: "{app}\Sara.ico"; WorkingDir: "{app}"
Name: "{userdesktop}\Sara"; Filename: "{app}\Sara.exe"; IconFilename: "{app}\Sara.ico"; WorkingDir: "{app}"; Check: DesktopRequested
[Run]
Filename: "{app}\Sara.exe"; WorkingDir: "{app}"; Description: "Abrir a Sara"; Flags: postinstall nowait skipifsilent
[Code]
var
  DesktopChoice: TNewCheckBox;
  Location: TNewEdit;
  Choose: TNewButton;

procedure PrepareModel;
var
  Dir, Model, Tmp: String;
  Code: Integer;
begin
  Dir := ExpandConstant('{app}\voz\modelos');
  Model := Dir + '\base-q8.bin';
  if FileExists(Model) and (CompareText(GetSHA256OfFile(Model), '{#ModelHash}') = 0) then exit;
#ifdef PrebuiltQ8
  RaiseException('Falha ao verificar o modelo de voz. Baixe o instalador novamente.');
#else
  WizardForm.StatusLabel.Caption := 'Preparando o modelo de voz e verificando a integridade...';
  ExtractTemporaryFile('quantize.exe');
  Tmp := Dir + '\' + ExtractFileName(ExpandConstant('{tmp}')) + '-q8.tmp';
  if FileExists(Tmp) then RaiseException('Arquivo temporário de voz já existe. Reinicie a instalação.');
  try
    if not Exec(ExpandConstant('{tmp}\quantize.exe'), 'base.bin "' + ExtractFileName(Tmp) + '" q8_0', Dir, SW_HIDE, ewWaitUntilTerminated, Code)
       or (Code <> 0) or not FileExists(Tmp)
       or (CompareText(GetSHA256OfFile(Tmp), '{#ModelHash}') <> 0)
       or not FileCopy(Tmp, Model, False) then
      RaiseException('Falha ao preparar o modelo de voz. Verifique o espaço livre e tente novamente.');
  finally
    DeleteFile(Tmp);
  end;
#endif
end;

function DesktopRequested: Boolean;
begin
  Result := DesktopChoice.Checked;
end;

procedure BrowseClick(Sender: TObject);
var
  Folder: String;
begin
  Folder := WizardForm.DirEdit.Text;
  if BrowseForFolder('Onde você quer instalar a Sara?', Folder, True) then begin
    if CompareText(ExtractFileName(RemoveBackslashUnlessRoot(Folder)), 'Sara') <> 0 then
      Folder := AddBackslash(Folder) + 'Sara';
    WizardForm.DirEdit.Text := Folder;
    Location.Text := Folder;
    Location.Hint := Folder;
  end;
end;

procedure InitializeWizard;
var
  Title, Details, PathLabel, Space: TNewStaticText;
  X, Y, W, H: Integer;
begin
  WizardForm.WelcomeLabel1.Hide;
  WizardForm.WelcomeLabel2.Hide;
  X := WizardForm.WizardBitmapImage.Width + ScaleX(25);
  W := WizardForm.WelcomePage.ClientWidth - X - ScaleX(24);
  H := WizardForm.WelcomePage.ClientHeight;
  Title := TNewStaticText.Create(WizardForm);
  Title.Parent := WizardForm.WelcomePage;
  Title.AutoSize := True;
  Title.Font.Size := 19;
  Title.Font.Style := [fsBold];
  Title.Font.Color := $002A1215;
  Title.Caption := 'Sara {#Version}';
  Title.Left := X;
  Title.Top := ScaleY(22);

  Details := TNewStaticText.Create(WizardForm);
  Details.Parent := WizardForm.WelcomePage;
  Details.AutoSize := False;
  Details.WordWrap := True;
  Details.Font.Size := 10;
  Details.Font.Color := $00544137;
  Y := Title.Top + Title.Height + ScaleY(16);
  Details.SetBounds(X, Y, W, H div 2);
  Details.Caption := 'Converse por voz ou texto. A Sara transcreve o áudio no seu computador.' + #13#10#13#10 +
    'A instalação vale só para a sua conta. Suas conversas e preferências serão mantidas.';
  Details.AdjustHeight;

  DesktopChoice := TNewCheckBox.Create(WizardForm);
  DesktopChoice.Parent := WizardForm.WelcomePage;
  DesktopChoice.SetBounds(X, H - ScaleY(52), W, ScaleY(23));
  DesktopChoice.Caption := 'Criar atalho na Área de Trabalho';
  DesktopChoice.Checked := ExpandConstant('{param:ATALHO|1}') <> '0';

  Y := H - ScaleY(125);
  PathLabel := TNewStaticText.Create(WizardForm);
  PathLabel.Parent := WizardForm.WelcomePage;
  PathLabel.Font.Style := [fsBold];
  PathLabel.Caption := 'Pasta de instalação';
  PathLabel.Left := X;
  PathLabel.Top := Y - PathLabel.Height - ScaleY(6);

  Choose := TNewButton.Create(WizardForm);
  Choose.Parent := WizardForm.WelcomePage;
  Choose.SetBounds(X + W - ScaleX(67), Y, ScaleX(67), ScaleY(24));
  Choose.Caption := '&Alterar...';
  Choose.OnClick := @BrowseClick;

  Location := TNewEdit.Create(WizardForm);
  Location.Parent := WizardForm.WelcomePage;
  Location.ReadOnly := True;
  Location.SetBounds(X, Y + ScaleY(2), W - Choose.Width - ScaleX(6), ScaleY(22));
  Location.Text := WizardForm.DirEdit.Text;
  Location.Hint := Location.Text;
  Location.ShowHint := True;

  Space := TNewStaticText.Create(WizardForm);
  Space.Parent := WizardForm.WelcomePage;
  Space.Font.Color := $00726761;
  Space.Top := Y + ScaleY(29);
  Space.Left := X;
  Space.Caption := 'Espaço necessário: cerca de 280 MB';
end;

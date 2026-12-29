; Instalador do Kon nativo (Rust), por usuário, sem pedir administrador.
; Compilado no CI com: makensis -DVERSION=x.y.z installer\kon.nsi  (gera installer\KonSetup.exe)
Unicode true
SetCompressor /SOLID lzma
RequestExecutionLevel user
ManifestDPIAware true

!include "MUI2.nsh"
!include "LogicLib.nsh"

!define APP "Kon"
!define EXE "Kon.exe"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\KonNativo"

Name "${APP}"
OutFile "KonSetup.exe"
InstallDir "$LOCALAPPDATA\Programs\KonNativo"
BrandingText "Kon ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Kon"
VIAddVersionKey "FileDescription" "Instalador do Kon"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "jvruiz7"
VIAddVersionKey "OriginalFilename" "KonSetup.exe"
VIAddVersionKey "LegalCopyright" "jvruiz7"

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Instalar o Kon ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "O Kon é uma ilha dinâmica para o Windows: música, Claude Code, arquivos, clima e IA no topo da tela.$\r$\n$\r$\nEsta é a versão nativa (Rust): leve, rápida e sem navegador embutido.$\r$\n$\r$\nA instalação é só para o seu usuário e não pede permissão de administrador."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir o Kon agora"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "PortugueseBR"

!macro CloseKon
  ; fecha o Kon nativo aberto pela janela dele (título "KonNativo"; o Kon antigo, em Electron, usa outro título e não é tocado)
  StrCpy $R8 0
  ${Do}
    FindWindow $R0 "" "KonNativo"
    ${If} $R0 = 0
      ${ExitDo}
    ${EndIf}
    System::Call 'user32::GetWindowThreadProcessId(p R0, *i .R1) i'
    System::Call 'kernel32::OpenProcess(i 0x100001, i 0, i R1) p .R2'
    ${If} $R2 <> 0
      System::Call 'kernel32::TerminateProcess(p R2, i 0) i'
      System::Call 'kernel32::WaitForSingleObject(p R2, i 4000) i'
      System::Call 'kernel32::CloseHandle(p R2) i'
    ${EndIf}
    Sleep 200
    IntOp $R8 $R8 + 1
  ${LoopUntil} $R8 >= 5
!macroend

Section "Kon" SecMain
  SectionIn RO
  !insertmacro CloseKon
  SetOutPath "$INSTDIR"
  Delete "$INSTDIR\Kon.old.exe"
  ; se ainda estiver aberto, um exe em uso pode ser renomeado (não sobrescrito): o novo entra no lugar
  IfFileExists "$INSTDIR\${EXE}" 0 +2
    Rename "$INSTDIR\${EXE}" "$INSTDIR\Kon.old.exe"
  File "/oname=${EXE}" "..\target\release\kon.exe"
  ; a cópia antiga já pode sair (se ainda estiver em uso, o Kon apaga quando abrir)
  Delete "$INSTDIR\Kon.old.exe"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\Kon (nativo).lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "Kon (nativo)"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "jvruiz7"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
  ; abre com o Windows (pode desligar em Configurações do Kon)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "KonNativo" '"$INSTDIR\${EXE}"'
SectionEnd

Section "Uninstall"
  !insertmacro CloseKon
  ; tira os avisos do Kon do Claude Code: sem o Kon, ele ficaria tentando falar com um programa que não existe mais
  nsExec::Exec '"$INSTDIR\${EXE}" --limpar'
  Delete "$INSTDIR\${EXE}"
  Delete "$INSTDIR\Kon.old.exe"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Kon (nativo).lnk"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "KonNativo"
  ; os dados ficam, a não ser que você peça para apagar (na desinstalação silenciosa, sempre ficam)
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Apagar também seus dados do Kon?$\r$\n$\r$\nAjustes, tarefas, lembretes, textos copiados e chaves de IA. Escolha Não se pretende instalar de novo." /SD IDNO IDNO +2
    RMDir /r "$APPDATA\KonNativo"
SectionEnd

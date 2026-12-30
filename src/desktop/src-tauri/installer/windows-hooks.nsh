; Without this, the header image is on the left, before the title.
!define MUI_HEADERIMAGE_RIGHT
; Until version 1.0. A test in tools/release checks this.
!define MUI_WELCOMEPAGE_TITLE "Liftoff Beta"

; An assistant may still run the command line. Windows cannot replace a running program, but it can rename it.
; The copy keeps the command line if the user cancels after this.
!macro NSIS_HOOK_PREINSTALL
  ${If} ${FileExists} "$INSTDIR\liftoff.exe"
    Delete "$INSTDIR\liftoff-old.exe"
    Rename "$INSTDIR\liftoff.exe" "$INSTDIR\liftoff-old.exe"
    CopyFiles /SILENT "$INSTDIR\liftoff-old.exe" "$INSTDIR\liftoff.exe"
  ${EndIf}
!macroend

; Fails without a message while the old one still runs. Then the next setup deletes it.
!macro NSIS_HOOK_POSTINSTALL
  Delete "$INSTDIR\liftoff-old.exe"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  Delete "$INSTDIR\liftoff-old.exe"
!macroend

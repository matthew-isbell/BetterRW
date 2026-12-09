; betterRW needs administrator rights to read the CPU temperature. Instead of a prompt at every
; start, it sets up two scheduled tasks that run it with them (see src/tasks.rs).
;
; It also needs the PawnIO driver for that temperature, so PawnIO's own setup (unmodified, signed by
; its author, from github.com/namazso/PawnIO.Setup) is carried along and run silently when PawnIO
; isn't installed yet. It refuses to run over an existing PawnIO, so one already there is left as it
; is, and uninstalling betterRW leaves PawnIO in place for any other program that uses it.

; Resolved here, where __FILEDIR__ is this file's folder, not where the macro is used.
!define PAWNIO_SETUP "${__FILEDIR__}\pawnio\PawnIO_setup.exe"

!macro NSIS_HOOK_POSTINSTALL
  ; PawnIO is 64-bit and registers itself in the 64-bit registry; this installer is 32-bit.
  SetRegView 64
  ReadRegStr $0 HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO" "InstallLocation"
  SetRegView lastused
  ${If} $0 == ""
    DetailPrint "Installing PawnIO (the driver for the CPU temperature)..."
    InitPluginsDir
    SetOutPath "$PLUGINSDIR"
    File "${PAWNIO_SETUP}"
    nsExec::Exec '"$PLUGINSDIR\PawnIO_setup.exe" -install -silent'
    Pop $0
    DetailPrint "PawnIO setup finished ($0)"
    SetOutPath "$INSTDIR"
  ${EndIf}

  nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --register'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --unregister'
!macroend

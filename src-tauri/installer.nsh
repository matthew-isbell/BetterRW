; betterRW needs administrator rights to read the CPU temperature. Instead of a prompt at every
; start, it sets up two scheduled tasks that run it with them (see src/tasks.rs).
!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --register'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --unregister'
!macroend

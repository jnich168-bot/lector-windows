!define LECTOR_RUN "Software\Microsoft\Windows\CurrentVersion\Run"
Var LectorPreviousPath
Var LectorForeignCommand

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $LectorPreviousPath HKCU "${MANUPRODUCTKEY}" ""
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Carry an opt-in across a change of install directory, never invent one.
  ReadRegStr $0 HKCU "${LECTOR_RUN}" "${PRODUCTNAME}"
  ${If} $LectorPreviousPath != ""
  ${AndIf} $0 == '"$LectorPreviousPath\${MAINBINARYNAME}.exe"'
    WriteRegStr HKCU "${LECTOR_RUN}" "${PRODUCTNAME}" '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; The stock template removes the Run value by name. Preserve other commands.
  ReadRegStr $LectorForeignCommand HKCU "${LECTOR_RUN}" "${PRODUCTNAME}"
  ${If} $LectorForeignCommand == '"$INSTDIR\${MAINBINARYNAME}.exe"'
    StrCpy $LectorForeignCommand ""
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $LectorForeignCommand != ""
    WriteRegStr HKCU "${LECTOR_RUN}" "${PRODUCTNAME}" "$LectorForeignCommand"
  ${EndIf}
!macroend

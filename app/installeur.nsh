; Pilote des LED : Windows demande l'accord une seule fois. Sans joystick branché ou déjà en place,
; rien n'est demandé ; le panneau de Starled garde un bouton « Autoriser ».
!macro customInstall
  nsExec::Exec '"$INSTDIR\resources\starled-moteur.exe" autoriser'
  Pop $0
!macroend

; Désinstaller remet les joysticks comme avant. Les réglages de l'utilisateur restent.
!macro customUnInstall
  ${ifNot} ${isUpdated}
    nsExec::Exec '"$INSTDIR\resources\starled-moteur.exe" defaire'
    Pop $0
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Starled"
  ${endIf}
!macroend

; Mise à jour ou désinstallation : ferme Starled s'il tourne. Son moteur s'arrête avec lui.
!macro customCheckAppRunning
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM Starled.exe'
  Pop $0
  Sleep 1000
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM starled-moteur.exe'
  Pop $0
!macroend

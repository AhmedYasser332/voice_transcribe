Unicode True
Name "Voice Lens Studio"
OutFile "target\Voice-Lens-Setup.exe"
InstallDir "$LOCALAPPDATA\VoiceLens"
RequestExecutionLevel user
SetCompressor /SOLID lzma
SetCompressorDictSize 16
Icon "src\studio.ico"
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles
Section
 SetShellVarContext current
 SetRegView 64
 SetOutPath "$INSTDIR"
 File "target\release\voice-lens.exe"
 File "target\release\voice-host.exe"
 File "src\studio.ico"
 File "native.json"
 SetOutPath "$INSTDIR\extension"
 File "extension\*.js"
 File "extension\manifest.json"
 SetOutPath "$INSTDIR\audio-helper"
 File /r "target\helpers\audio-helper\*"
 SetOutPath "$INSTDIR"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoiceLens" "DisplayName" "Voice Lens Studio"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoiceLens" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoiceLens" "DisplayIcon" "$INSTDIR\studio.ico"
 CreateShortcut "$DESKTOP\Voice Lens.lnk" "$INSTDIR\voice-lens.exe" "" "$INSTDIR\studio.ico"
 CreateShortcut "$SMSTARTUP\Voice Lens.lnk" "$INSTDIR\voice-lens.exe" "--startup" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Google\Chrome\NativeMessagingHosts\local.voicelens" "" "$INSTDIR\native.json"
WriteRegStr HKCU "Software\Microsoft\Edge\NativeMessagingHosts\local.voicelens" "" "$INSTDIR\native.json"
WriteRegStr HKCU "Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\local.voicelens" "" "$INSTDIR\native.json"
WriteRegStr HKCU "Software\Chromium\NativeMessagingHosts\local.voicelens" "" "$INSTDIR\native.json"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ogg\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ogg\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ogg\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ogg\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.oga\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.oga\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.oga\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.oga\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.opus\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.opus\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.opus\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.opus\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wav\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wav\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wav\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wav\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp3\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp3\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp3\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp3\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4a\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4a\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4a\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4a\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aac\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aac\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aac\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aac\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.flac\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.flac\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.flac\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.flac\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.webm\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.webm\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.webm\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.webm\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wma\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wma\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wma\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wma\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aiff\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aiff\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aiff\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aiff\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aif\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aif\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aif\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aif\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aifc\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aifc\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aifc\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.aifc\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.amr\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.amr\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.amr\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.amr\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mka\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mka\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mka\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mka\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp2\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp2\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp2\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.mp2\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ac3\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ac3\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ac3\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ac3\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.caf\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.caf\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.caf\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.caf\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.weba\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.weba\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.weba\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.weba\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wv\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wv\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wv\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.wv\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ape\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ape\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ape\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.ape\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4b\shell\VoiceLens.Transcribe" "MUIVerb" "تفريغ بـ Voice Lens"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4b\shell\VoiceLens.Transcribe" "Icon" "$INSTDIR\studio.ico"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4b\shell\VoiceLens.Transcribe" "MultiSelectModel" "Single"
WriteRegStr HKCU "Software\Classes\SystemFileAssociations\.m4b\shell\VoiceLens.Transcribe\command" "" '"$INSTDIR\voice-lens.exe" --transcribe "%1"'
 IfSilent +2
 Exec '"$INSTDIR\voice-lens.exe"'
SectionEnd
Section "Uninstall"
 SetShellVarContext current
 SetRegView 64
 Delete "$DESKTOP\Voice Lens.lnk"
 Delete "$SMSTARTUP\Voice Lens.lnk"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoiceLens"
DeleteRegKey HKCU "Software\Google\Chrome\NativeMessagingHosts\local.voicelens"
DeleteRegKey HKCU "Software\Microsoft\Edge\NativeMessagingHosts\local.voicelens"
DeleteRegKey HKCU "Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\local.voicelens"
DeleteRegKey HKCU "Software\Chromium\NativeMessagingHosts\local.voicelens"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.ogg\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.oga\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.opus\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.wav\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.mp3\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.m4a\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.aac\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.flac\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.webm\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.wma\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.aiff\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.aif\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.aifc\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.amr\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.mka\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.mp2\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.ac3\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.caf\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.weba\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.wv\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.ape\shell\VoiceLens.Transcribe"
DeleteRegKey HKCU "Software\Classes\SystemFileAssociations\.m4b\shell\VoiceLens.Transcribe"
 Delete "$INSTDIR\voice-host.exe"
 Delete "$INSTDIR\voice-lens.exe"
 Delete "$INSTDIR\native.json"
 Delete "$INSTDIR\studio.ico"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir /r "$INSTDIR\extension"
 RMDir /r "$INSTDIR\audio-helper"
 RMDir "$INSTDIR"
SectionEnd
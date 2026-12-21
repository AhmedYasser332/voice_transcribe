$ErrorActionPreference='Stop'
$target=Join-Path $env:LOCALAPPDATA 'VoiceLens'
New-Item -ItemType Directory -Force $target | Out-Null
foreach($file in 'voice-lens.exe','voice-host.exe'){
 Copy-Item -LiteralPath (Join-Path $PSScriptRoot "target\release\$file") -Destination $target -Force
}
$manifest=Join-Path $target 'native.json'
$settings=@{name='local.voicelens';description='Voice Lens Studio';path=(Join-Path $target 'voice-host.exe');type='stdio';allowed_origins=@('chrome-extension://hckdeenfhkmecllfeefhkchhhehkljpj/')}
[IO.File]::WriteAllText($manifest,($settings | ConvertTo-Json),[Text.UTF8Encoding]::new($false))
foreach($browser in 'Google\Chrome','Microsoft\Edge','BraveSoftware\Brave-Browser','Chromium'){
 $entry="HKCU:\Software\$browser\NativeMessagingHosts\local.voicelens"
 New-Item -Path $entry -Force | Out-Null
 Set-Item -Path $entry -Value $manifest
}
$shell=New-Object -ComObject WScript.Shell
$shortcut=$shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'Voice Lens.lnk'))
$shortcut.TargetPath=Join-Path $target 'voice-lens.exe'
$shortcut.WorkingDirectory=$target
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'src\studio.ico') -Destination $target -Force
$shortcut.IconLocation=(Join-Path $target 'studio.ico')+',0'
$shortcut.Save()
& (Join-Path $PSScriptRoot 'windows.ps1')
Start-Process -FilePath $shortcut.TargetPath -WorkingDirectory $target -WindowStyle Hidden



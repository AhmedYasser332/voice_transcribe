$ErrorActionPreference='Stop'
$target=Join-Path $env:LOCALAPPDATA 'VoiceLens'
$exe=Join-Path $target 'voice-lens.exe'
if(!(Test-Path -LiteralPath $exe)){throw 'Install Voice Lens first'}
$startup=Join-Path ([Environment]::GetFolderPath('Startup')) 'Voice Lens.lnk'
$link=(New-Object -ComObject WScript.Shell).CreateShortcut($startup)
$link.TargetPath=$exe
$link.WorkingDirectory=$target
$link.Arguments='--startup'
$link.IconLocation=(Join-Path $target 'studio.ico')+',0'
$link.Save()
$types='ogg','oga','opus','wav','mp3','m4a','aac','flac','webm','wma','aiff','aif','aifc','amr','mka','mp2','ac3','caf','weba','wv','ape','m4b'
foreach($ext in $types){
 $verb=[Microsoft.Win32.Registry]::CurrentUser.CreateSubKey("Software\Classes\SystemFileAssociations\.$ext\shell\VoiceLens.Transcribe")
 try {
 $verb.SetValue('MUIVerb','تفريغ بـ Voice Lens')
 $verb.SetValue('Icon',(Join-Path $target 'studio.ico'))
 $verb.SetValue('MultiSelectModel','Single')
 $command=$verb.CreateSubKey('command')
 try{$command.SetValue('',('"'+$exe+'" --transcribe "%1"'))}finally{$command.Dispose()}
 }finally{$verb.Dispose()}
}
Add-Type 'using System.Runtime.InteropServices; public static class LensNotify { [DllImport("shell32.dll")] public static extern void SHChangeNotify(int e, uint f, System.IntPtr a, System.IntPtr b); }'
[LensNotify]::SHChangeNotify(0x08000000,0,[IntPtr]::Zero,[IntPtr]::Zero)
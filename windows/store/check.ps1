# Installs Kolmus.msix, starts it, and looks at what is different in a package: where the settings are, that there is no
# looking for versions, and starting with Windows. Only for the throwaway computer of the workflow: it trusts a
# certificate made here, and writes settings of its own. Usage: powershell -File check.ps1 Kolmus.msix folder-for-pictures
param([Parameter(Mandatory)][string]$Msix, [Parameter(Mandatory)][string]$Shots)
$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'Only for the workflow' }
[void](New-Item -ItemType Directory -Force $Shots)

Add-Type -AssemblyName System.Windows.Forms, System.Drawing, System.IO.Compression.FileSystem
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Win {
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string c, IntPtr title);
  [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w, int id);
  [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
}
'@
$bad = @()
function Check([string]$what, [bool]$ok) {
  Write-Host "$(if ($ok) { 'ok  ' } else { 'BAD ' }) $what"
  if (-not $ok) { $script:bad += $what }
}
function Wait-For([scriptblock]$what, [int]$seconds = 30) {
  for ($i = 0; $i -lt $seconds * 4; $i++) { if (& $what) { return $true }; Start-Sleep -Milliseconds 250 }
  $false
}
function Shot([string]$name) {
  $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
  $p = New-Object Drawing.Bitmap $b.Width, $b.Height
  [Drawing.Graphics]::FromImage($p).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size)
  $p.Save((Join-Path (Resolve-Path $Shots) "$name.png"))
}

# a signature that only this computer trusts
$zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path $Msix))
$read = New-Object IO.StreamReader $zip.GetEntry('AppxManifest.xml').Open()
$id = ([xml]$read.ReadToEnd()).Package.Identity
$zip.Dispose()
$signed = Join-Path $env:RUNNER_TEMP 'signed.msix'
Copy-Item $Msix $signed
$cert = New-SelfSignedCertificate -Type Custom -Subject $id.Publisher -KeyUsage DigitalSignature -CertStoreLocation Cert:\CurrentUser\My `
  -TextExtension '2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}'
Export-Certificate -Cert $cert -FilePath "$env:RUNNER_TEMP\test.cer" | Out-Null
Import-Certificate "$env:RUNNER_TEMP\test.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock /v AllowAllTrustedApps /t REG_DWORD /d 1 /f | Out-Null
$signtool = Get-Item "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
& $signtool sign /fd SHA256 /s My /sha1 $cert.Thumbprint $signed
if ($LASTEXITCODE) { throw 'not signed' }

# whoever had Kolmus.exe before keeps the settings
$old = "$env:APPDATA\Kolmus\settings.txt"
[void](New-Item -ItemType Directory -Force (Split-Path $old))
[IO.File]::WriteAllText($old, "languages=he,en`nupdates=yes`nlooked=0`nnewest=99.0`nat_login=set`n")

Add-AppxPackage $signed
$app = Get-AppxPackage $id.Name
$app | Format-List PackageFullName, PackageFamilyName, InstallLocation, SignatureKind, Status | Out-Host
$start = "shell:AppsFolder\$($app.PackageFamilyName)!Kolmus"
$new = "$env:LOCALAPPDATA\Packages\$($app.PackageFamilyName)\LocalState\settings.txt"
try {
  Start-Process $start
  # it saves the settings as soon as it is up
  $saved = Wait-For { (Test-Path $new) -and (Get-Content -Raw $new) -match 'updates=no' }
  $running = @(Get-Process kolmus -ErrorAction SilentlyContinue)
  Check 'it runs, from the package' ($running.Count -eq 1 -and $running[0].Path -like "$($app.InstallLocation)\*")
  Check 'the settings are in the folder of the package, and do not look for versions' $saved
  Check 'and are the ones of Kolmus.exe' ($saved -and (Get-Content -Raw $new) -match 'languages=he,en\n')
  Check 'which stay as they were' ((Get-Content -Raw $old) -match 'updates=yes')

  # the models are files of the package, and are loaded ahead of the first dictation
  function Loaded { Wait-For { $script:mb = [int]((Get-Process kolmus).PrivateMemorySize64 / 1MB); $mb -gt 40 } }
  Check 'Hebrew and the detection of languages are loaded' (Loaded)
  Write-Host "     $mb MB"

  Start-Process $start
  Check 'a second start opens the settings' (Wait-For { [Win]::FindWindowW('KolmusSettings', [IntPtr]::Zero) -ne [IntPtr]::Zero })
  $w = [Win]::FindWindowW('KolmusSettings', [IntPtr]::Zero)
  Start-Sleep 2
  Shot 'store-settings'
  Check 'and there is still one of it' (@(Get-Process kolmus -ErrorAction SilentlyContinue).Count -eq 1)
  # the numbers of the controls are in src/settings.rs; 0xF5 is BM_CLICK and 0xF0 is BM_GETCHECK
  Check 'the settings say nothing of looking for versions' ([Win]::GetDlgItem($w, 208) -eq [IntPtr]::Zero)
  $box = [Win]::GetDlgItem($w, 202)
  $states = foreach ($i in 0..2) {
    if ($i) { [void][Win]::SendMessageW($box, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero) }
    [int][Win]::SendMessageW($box, 0xF0, [IntPtr]::Zero, [IntPtr]::Zero) # what Windows answered, and not only the click
  }
  Check "starting with Windows is on by itself, then off, then on: $states" ("$states" -eq '1 0 1')
  [void][Win]::SendMessageW($box, 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
  [void][Win]::SendMessageW([Win]::GetDlgItem($w, 209), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
  Check 'the licenses open' (Wait-For { Get-Process | Where-Object MainWindowTitle -like '*licenses*' })
  Shot 'store-licenses'
  Get-Process | Where-Object MainWindowTitle -like '*licenses*' | Stop-Process -Force

  # another language is downloaded from inside the package: 0x14E is CB_SETCURSEL and 0x111 is WM_COMMAND, with CBN_SELCHANGE
  [void][Win]::SendMessageW([Win]::GetDlgItem($w, 214), 0x14E, [IntPtr]1, [IntPtr]::Zero)
  [void][Win]::SendMessageW($w, 0x111, [IntPtr](214 + 0x10000), [Win]::GetDlgItem($w, 214))
  [void][Win]::SendMessageW([Win]::GetDlgItem($w, 216), 0xF5, [IntPtr]::Zero, [IntPtr]::Zero)
  Check 'a language is downloaded' (Wait-For { (Get-Content -Raw $new) -match 'added=\w' } 90)
  Shot 'store-language'

  Get-Process kolmus | Stop-Process -Force
  Start-Sleep 1
  $english = (Get-Content -Raw $new) -replace 'languages=\S+', 'languages=en'
  [IO.File]::WriteAllText($new, $english)
  Start-Process $start
  Check 'English is loaded' ((Wait-For { Get-Process kolmus -ErrorAction SilentlyContinue }) -and (Loaded))
  Write-Host "     $mb MB"
  Start-Process $start
  [void](Wait-For { [Win]::FindWindowW('KolmusSettings', [IntPtr]::Zero) -ne [IntPtr]::Zero })
  Start-Sleep 2
  $box = [Win]::GetDlgItem([Win]::FindWindowW('KolmusSettings', [IntPtr]::Zero), 202)
  Check 'starting with Windows stays off, once it was turned off' ($box -ne [IntPtr]::Zero -and [int][Win]::SendMessageW($box, 0xF0, [IntPtr]::Zero, [IntPtr]::Zero) -eq 0)
} finally {
  Get-Process kolmus -ErrorAction SilentlyContinue | Stop-Process -Force
  Get-Content "$(Split-Path $new)\error.txt", "$(Split-Path $new)\startup.txt" -ErrorAction SilentlyContinue | Out-Host
  # what Windows itself has of the task
  Get-ChildItem "HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\$($app.PackageFamilyName)" -ErrorAction SilentlyContinue | Out-Host
}
Remove-AppxPackage $app.PackageFullName
Check 'removing it leaves nothing' (Wait-For { -not (Test-Path $new) })
if ($bad) { throw "Failed: $($bad -join '; ')" }

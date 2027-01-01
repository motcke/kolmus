# Makes Kolmus.msix for the Microsoft Store. It is not signed: the Store signs it.
# It takes the program that `cargo build --release --features store` makes, whose models are files beside it. Inside it,
# the tests of the Store would read 77 MB of compressed data as text, and find in it names like CMD and Reg by chance.
# Needs the Windows SDK. Usage: powershell -File pack.ps1 path\to\Kolmus.exe path\to\engine\models path\to\Kolmus.msix
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Models, [Parameter(Mandatory)][string]$Msix)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3

$sdk = Get-Item "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'No Windows SDK on this computer' }
function Run([string]$tool, [string[]]$with) {
  & (Join-Path $sdk.DirectoryName $tool) $with | Out-Host
  if ($LASTEXITCODE) { throw "$tool failed: $LASTEXITCODE" }
}

$temp = Join-Path ([IO.Path]::GetTempPath()) "kolmus-msix-$PID"
$in = New-Item -ItemType Directory "$temp\in"
try {
  if ((Get-Item $Exe).Length -gt 20MB) { throw "$Exe has the models inside it. Build it with --features store" }
  Copy-Item $Exe "$in\Kolmus.exe"
  [void](New-Item -ItemType Directory "$in\models")
  # unpacked: the package is compressed itself, and the tests of the Store do not like archives inside it
  foreach ($f in 'he.tzf', 'en-ru-uk.tzf', 'silero_vad.onnx', 'tinylid.bin') {
    $from = [IO.File]::OpenRead((Resolve-Path "$Models\$f.gz"))
    $gz = New-Object IO.Compression.GzipStream $from, ([IO.Compression.CompressionMode]::Decompress)
    $to = [IO.File]::Create("$in\models\$f")
    $gz.CopyTo($to)
    $to.Dispose(); $gz.Dispose(); $from.Dispose()
  }
  Copy-Item -Recurse "$PSScriptRoot\logos" "$in\logos"
  # the same picture on the taskbar, dark or light, and without a square behind it
  foreach ($f in Get-Item "$in\logos\*.targetsize-*.png") {
    foreach ($kind in 'unplated', 'lightunplated') { Copy-Item $f "$in\logos\$($f.BaseName)_altform-$kind.png" }
  }

  # the fourth number of a version belongs to the Store
  $version = (Select-String -Path "$PSScriptRoot\..\Cargo.toml" -Pattern '^version = "(\d+\.\d+\.\d+)"' | Select-Object -First 1).Matches[0].Groups[1].Value + '.0'
  $identity = Get-Content -Raw -Encoding UTF8 "$PSScriptRoot\identity.json" | ConvertFrom-Json
  $manifest = [IO.File]::ReadAllText("$PSScriptRoot\AppxManifest.xml").Replace('@Version@', $version)
  foreach ($p in $identity.PSObject.Properties) {
    $manifest = $manifest.Replace("@$($p.Name)@", [Security.SecurityElement]::Escape($p.Value))
  }
  [IO.File]::WriteAllText("$in\AppxManifest.xml", $manifest)

  # the index that finds the picture for each size of screen. Without <packaging> it stays one file
  Run makepri.exe createconfig, /cf, "$temp\pri.xml", /dq, he-IL, /pv, 10.0.0, /o
  $config = New-Object Xml.XmlDocument
  $config.Load("$temp\pri.xml")
  $split = $config.SelectSingleNode('/resources/packaging')
  if ($split) { [void]$split.ParentNode.RemoveChild($split) }
  $config.Save("$temp\pri.xml")
  Run makepri.exe new, /pr, "$in", /cf, "$temp\pri.xml", /mn, "$in\AppxManifest.xml", /of, "$temp\resources.pri", /o
  Move-Item "$temp\resources.pri" "$in\resources.pri"

  Run makeappx.exe pack, /d, "$in", /p, $Msix, /o
  Write-Host "$Msix $version, $([math]::Round((Get-Item $Msix).Length / 1MB)) MB, for $($identity.Publisher)"
  if ($identity.Name -eq 'Kolmus.Test') { Write-Host '::notice::identity.json is still the one for tests: this package is not for the Store yet.' }
} finally {
  Remove-Item -Recurse -Force $temp -ErrorAction SilentlyContinue
}

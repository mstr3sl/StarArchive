param([string]$Bin="$PSScriptRoot\..\..\target\release",[string]$Out="$PSScriptRoot\..\..\release",[string]$NSIS="makensis.exe")
$ErrorActionPreference="Stop"
$Bin=(Resolve-Path -LiteralPath $Bin).Path
New-Item -ItemType Directory -Path $Out -Force | Out-Null
$Out=(Resolve-Path -LiteralPath $Out).Path
& $NSIS /V2 "/DBIN=$Bin" "/DOUT=$Out" "$PSScriptRoot\StarArchive.nsi"
if ($LASTEXITCODE) { throw "NSIS failed" }
$payload=@("$Bin\star.exe","$Bin\stararchive.exe","$PSScriptRoot\..\..\LICENSE","$PSScriptRoot\..\..\NOTICES.txt","$PSScriptRoot\..\..\FORMAT.md")
if(Test-Path -LiteralPath "$Bin\WebView2Loader.dll"){$payload+="$Bin\WebView2Loader.dll"}
Compress-Archive -LiteralPath $payload -DestinationPath "$Out\StarArchive-Portable-x64.zip" -Force


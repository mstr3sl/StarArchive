param([string]$Bin="$PSScriptRoot\..\..\target\release",[string]$Out="$PSScriptRoot\..\..\release",[string]$NSIS="makensis.exe",[ValidatePattern("^[A-Fa-f0-9]{40}$")][string]$SignThumbprint,[switch]$TestOnly)
$ErrorActionPreference="Stop"
$Bin=(Resolve-Path -LiteralPath $Bin).Path
New-Item -ItemType Directory -Path $Out -Force | Out-Null
$Out=(Resolve-Path -LiteralPath $Out).Path
$extra=@()
if($SignThumbprint){
    $stage=Join-Path ([IO.Path]::GetTempPath()) ("star-package-"+[guid]::NewGuid())
    New-Item -ItemType Directory -Path $stage | Out-Null
    foreach($file in 'star.exe','stararchive.exe','WebView2Loader.dll'){
        if(Test-Path -LiteralPath "$Bin\$file"){Copy-Item -LiteralPath "$Bin\$file" -Destination $stage}
    }
    $Bin=$stage
    foreach($file in 'star.exe','stararchive.exe'){
        & "$PSScriptRoot/sign.ps1" -Path "$Bin\$file" -Thumbprint $SignThumbprint -TestOnly:$TestOnly
    }
    $cmd='"'+(Get-Process -Id $PID).Path+'" -NoProfile -NonInteractive -File "'+$PSScriptRoot+'\sign.ps1" -Thumbprint '+$SignThumbprint
    if($TestOnly){$cmd+=' -TestOnly'}
    $extra+=('/DSIGN_COMMAND='+$cmd+' -Path')
}
& $NSIS /V2 @extra "/DBIN=$Bin" "/DOUT=$Out" "$PSScriptRoot\StarArchive.nsi"
if ($LASTEXITCODE) { throw "NSIS failed" }
if($SignThumbprint){
    & "$PSScriptRoot/sign.ps1" -Path "$Out\StarArchive-Setup-x64.exe" -Thumbprint $SignThumbprint -TestOnly:$TestOnly
}
$payload=@("$Bin\star.exe","$Bin\stararchive.exe","$PSScriptRoot\..\..\LICENSE","$PSScriptRoot\..\..\NOTICES.txt","$PSScriptRoot\..\..\FORMAT.md")
if(Test-Path -LiteralPath "$Bin\WebView2Loader.dll"){$payload+="$Bin\WebView2Loader.dll"}
Compress-Archive -LiteralPath $payload -DestinationPath "$Out\StarArchive-Portable-x64.zip" -Force

if($SignThumbprint){
    foreach($file in 'star.exe','stararchive.exe','WebView2Loader.dll'){
        if(Test-Path -LiteralPath "$stage\$file"){Remove-Item -LiteralPath "$stage\$file"}
    }
    [IO.Directory]::Delete($stage,$false)
}

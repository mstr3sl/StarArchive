param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference='Stop'
$dir=Join-Path ([IO.Path]::GetTempPath()) ("star-test-"+[guid]::NewGuid())
$setupPath=(Resolve-Path $Setup).Path
foreach ($pass in 1,2) {
 $proc=Start-Process -FilePath $setupPath -ArgumentList "/S /TESTLOCAL /D=$dir" -WindowStyle Hidden -Wait -PassThru
 if ($proc.ExitCode -ne 0) {throw "Installer failed"}
 foreach ($item in 'StarArchive.exe','star.exe','Uninstall.exe','.star-test') {
  if (!(Test-Path -LiteralPath "$dir\$item")) {throw "Missing $item"}
 }
 & "$dir\star.exe" --version
 if ($LASTEXITCODE) { throw "CLI failed" }
}
$proc=Start-Process -FilePath "$dir\Uninstall.exe" -ArgumentList "/S _?=$dir" -WindowStyle Hidden -Wait -PassThru
if($proc.ExitCode -ne 0 -or (Test-Path -LiteralPath "$dir\star.exe") -or (Test-Path -LiteralPath "$dir\StarArchive.exe")) {throw "Uninstall failed"}
if(Test-Path -LiteralPath "$dir\Uninstall.exe"){Remove-Item -LiteralPath "$dir\Uninstall.exe" -Force}
if(Test-Path -LiteralPath $dir){[IO.Directory]::Delete($dir,$false)}
Write-Output "Local install, reinstall and removal passed"


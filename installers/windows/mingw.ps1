# Invoke at the repository root after building the UI.
$ErrorActionPreference='Stop'
$specs=gcc -dumpspecs
$line=$specs | Where-Object {$_ -match 'default-manifest\.o'}
if($line -and $line.Contains('%{!shared:%:if-exists(default-manifest.o%s)}')){
  # Keep Tauri's Common Controls v6 resource. Omit GCC's competing default manifest.
  $dir=if($env:CARGO_TARGET_DIR){$env:CARGO_TARGET_DIR}else{"$PWD\target"}
  New-Item -Path $dir -ItemType Directory -Force|Out-Null
  $file=Join-Path $dir "stararchive.specs"
  $end=$line.Replace('%{!shared:%:if-exists(default-manifest.o%s)}','')
  [IO.File]::WriteAllText($file,"*endfile:"+[char]10+$end+[char]10+[char]10)
  cargo rustc --locked --release -p stararchive -- -C "link-arg=-specs=$file"
} else {
  cargo build --locked --release -p stararchive
}
if($LASTEXITCODE){throw "MinGW build failed"}


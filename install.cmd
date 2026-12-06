@echo off

setlocal EnableExtensions

where powershell >nul 2>&1 || (
  echo error: PowerShell is required
  exit /b 1
)

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$ErrorActionPreference = 'Stop';" ^
  "$installDir = Join-Path $env:USERPROFILE '.local\bin';" ^
  "$target = 'x86_64-pc-windows-msvc';" ^
  "$releases = 'https://github.com/magomedcoder/haratsan/releases';" ^
  "Write-Host 'Fetching latest release...';" ^
  "$req = [System.Net.HttpWebRequest]::Create(($releases + '/latest'));" ^
  "$req.AllowAutoRedirect = $false;" ^
  "$req.UserAgent = 'haratsan-install';" ^
  "$req.Method = 'HEAD';" ^
  "try { $resp = $req.GetResponse() } catch [System.Net.WebException] { $resp = $_.Exception.Response };" ^
  "if ($null -eq $resp) { throw 'no response from releases/latest' };" ^
  "$loc = $resp.Headers['Location'];" ^
  "$resp.Close();" ^
  "if ([string]::IsNullOrWhiteSpace($loc)) { throw 'releases/latest did not redirect to a tag' };" ^
  "$m = [regex]::Match($loc, '/releases/tag/([^/?#]+)');" ^
  "if (-not $m.Success) { throw ('unexpected redirect: {0}' -f $loc) };" ^
  "$version = $m.Groups[1].Value;" ^
  "if ($version -notmatch '^v') { $version = 'v' + $version };" ^
  "Write-Host ('Version:  {0}' -f $version);" ^
  "Write-Host ('Platform: {0}' -f $target);" ^
  "$asset = 'haratsan-{0}-{1}.zip' -f $version, $target;" ^
  "$url = '{0}/download/{1}/{2}' -f $releases, $version, $asset;" ^
  "$tmp = Join-Path $env:TEMP ('haratsan-install-' + [guid]::NewGuid().ToString('n'));" ^
  "New-Item -ItemType Directory -Force -Path $tmp | Out-Null;" ^
  "try {" ^
  "  Write-Host ('Downloading {0}...' -f $asset);" ^
  "  $zip = Join-Path $tmp $asset;" ^
  "  $wc = New-Object System.Net.WebClient;" ^
  "  $wc.Headers.Add('User-Agent', 'haratsan-install');" ^
  "  $wc.DownloadFile($url, $zip);" ^
  "  $out = Join-Path $tmp 'out';" ^
  "  Expand-Archive -LiteralPath $zip -DestinationPath $out -Force;" ^
  "  $src = Join-Path $out 'haratsan.exe';" ^
  "  if (-not (Test-Path -LiteralPath $src)) { throw 'haratsan.exe not found in archive' };" ^
  "  New-Item -ItemType Directory -Force -Path $installDir | Out-Null;" ^
  "  Copy-Item -LiteralPath $src -Destination (Join-Path $installDir 'haratsan.exe') -Force;" ^
  "  Write-Host ('Installed: {0}' -f (Join-Path $installDir 'haratsan.exe'));" ^
  "  if (($env:PATH -split ';') -notcontains $installDir) {" ^
  "    Write-Host ('warning: {0} is not in PATH' -f $installDir)" ^
  "  };" ^
  "  Write-Host 'Run \"haratsan --help\" to get started.';" ^
  "  Write-Host 'For completions: haratsan completions powershell';" ^
  "} finally {" ^
  "  if (Test-Path -LiteralPath $tmp) {" ^
  "    Remove-Item -LiteralPath $tmp -Recurse -Force -ErrorAction SilentlyContinue" ^
  "  }" ^
  "}"

set "ERR=%ERRORLEVEL%"
endlocal & exit /b %ERR%

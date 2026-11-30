@echo off
setlocal EnableDelayedExpansion

if not defined INSTALL_DIR set "INSTALL_DIR=%USERPROFILE%\.local\bin"
if not defined TARGET set "TARGET=x86_64-pc-windows-msvc"

where powershell >nul 2>&1 || (echo error: PowerShell is required & exit /b 1)

if not defined VERSION (
    echo Fetching latest release...
    for /f "usebackq delims=" %%v in (`powershell -NoProfile -NonInteractive -Command ^
        "$ErrorActionPreference='Stop'; $u='https://github.com/magomedcoder/tester/releases/latest'; try { (Invoke-WebRequest -UseBasicParsing -MaximumRedirection 0 -Uri $u).Headers.Location } catch { if ($_.Exception.Response.Headers['Location']) { $_.Exception.Response.Headers['Location'] } else { throw } }"`) do set "REDIR=%%v"
    if defined REDIR for %%p in ("!REDIR!") do set "VERSION=%%~nxp"
)
if "!VERSION!"=="" (echo error: could not fetch latest release & exit /b 1)
if /I not "!VERSION:~0,1!"=="v" set "VERSION=v!VERSION!"

echo Version:  !VERSION!
echo Platform: !TARGET!

set "ASSET=tester-!VERSION!-!TARGET!.zip"
set "URL=https://github.com/magomedcoder/tester/releases/download/!VERSION!/!ASSET!"
set "TMP=%TEMP%\tester-install-%RANDOM%%RANDOM%"
mkdir "!TMP!" >nul 2>&1

echo Downloading !ASSET!...
powershell -NoProfile -NonInteractive -Command ^
    "$ErrorActionPreference='Stop'; [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri '%URL%' -OutFile '%TMP%\%ASSET%'" || goto :fail_dl

powershell -NoProfile -NonInteractive -Command ^
    "$ErrorActionPreference='Stop'; Expand-Archive -LiteralPath '%TMP%\%ASSET%' -DestinationPath '%TMP%\out' -Force" || goto :fail_zip

if not exist "!TMP!\out\tester.exe" goto :fail_bin
if not exist "!INSTALL_DIR!" mkdir "!INSTALL_DIR!"
copy /y "!TMP!\out\tester.exe" "!INSTALL_DIR!\tester.exe" >nul || goto :fail_copy
rd /s /q "!TMP!" >nul 2>&1

echo Installed: !INSTALL_DIR!\tester.exe
echo %PATH% | findstr /I /C:"!INSTALL_DIR!" >nul || echo warning: !INSTALL_DIR! is not in PATH
echo Run "tester --help" to get started.
echo For completions: tester completions powershell
endlocal
exit /b 0

:fail_dl
echo error: download failed: !URL!
goto :cleanup
:fail_zip
echo error: could not extract archive
goto :cleanup
:fail_bin
echo error: tester.exe not found in archive
goto :cleanup
:fail_copy
echo error: could not write to !INSTALL_DIR!
:cleanup
rd /s /q "!TMP!" >nul 2>&1
endlocal
exit /b 1

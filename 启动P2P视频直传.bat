@echo off
setlocal

set "ROOT=%~dp0"
set "PROGRAM=%ROOT%target\release\harddrive-party.exe"
set "SHARE_DIR=%ROOT%share"
set "STORAGE_DIR=%ROOT%storage"
set "DOWNLOAD_DIR=%ROOT%downloads"

if not exist "%PROGRAM%" (
    echo Cannot find the program:
    echo %PROGRAM%
    pause
    exit /b 1
)

if not exist "%SHARE_DIR%" mkdir "%SHARE_DIR%"
if not exist "%STORAGE_DIR%" mkdir "%STORAGE_DIR%"
if not exist "%DOWNLOAD_DIR%" mkdir "%DOWNLOAD_DIR%"

echo Starting P2P video transfer...
echo Web UI: http://127.0.0.1:3030
echo Shared folder: %SHARE_DIR%
echo Close this window to stop the service.
echo.

"%PROGRAM%" start --share-dir "%SHARE_DIR%" --storage "%STORAGE_DIR%" --download-dir "%DOWNLOAD_DIR%"

echo.
echo The service has stopped. Press any key to close this window.
pause >nul
endlocal

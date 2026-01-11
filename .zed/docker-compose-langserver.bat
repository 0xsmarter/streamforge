@echo off
REM Docker Compose Language Server Batch Wrapper
REM This script ensures the docker-compose language server runs correctly on Windows

setlocal

REM Get the path to the PowerShell script
set "PS_SCRIPT=%USERPROFILE%\AppData\Local\Zed\extensions\work\docker-compose\node_modules\.bin\docker-compose-langserver.ps1"

REM Check if the PowerShell script exists
if not exist "%PS_SCRIPT%" (
    echo ERROR: Docker Compose Language Server not found at: %PS_SCRIPT%
    exit /b 1
)

REM Run the PowerShell script with all arguments passed to this batch file
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%PS_SCRIPT%" %*

REM Exit with the same code as the PowerShell script
exit /b %ERRORLEVEL%
```
</tool_response>

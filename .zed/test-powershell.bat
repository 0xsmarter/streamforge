@echo off
REM Test script for PowerShell wrapper
REM This script tests if the PowerShell wrapper can properly locate and launch PowerShell

echo Testing PowerShell wrapper...
echo.

REM Source the PowerShell wrapper
call "%~dp0powershell-wrapper.bat" -Command "Write-Host 'PowerShell test successful!'; $PSVersionTable.PSVersion"

if %ERRORLEVEL%==0 (
    echo.
    echo SUCCESS: PowerShell wrapper is working correctly
) else (
    echo.
    echo ERROR: PowerShell wrapper failed with exit code %ERRORLEVEL%
    echo Please check that PowerShell is installed on your system
)

echo.
echo Testing completed.
pause

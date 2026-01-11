@echo off
REM PowerShell Language Server Wrapper
REM This script ensures PowerShell is properly launched for the language server

setlocal

REM Try to find PowerShell
set "POWERSHELL_PATH="

REM Check common PowerShell locations
if exist "C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe" (
    set "POWERSHELL_PATH=C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
) else if exist "C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe" (
    set "POWERSHELL_PATH=C:\Windows\SysWOW64\WindowsPowerShell\v1.0\powershell.exe"
) else if exist "C:\Program Files\PowerShell\7\pwsh.exe" (
    set "POWERSHELL_PATH=C:\Program Files\PowerShell\7\pwsh.exe"
) else if exist "C:\Program Files (x86)\PowerShell\7\pwsh.exe" (
    set "POWERSHELL_PATH=C:\Program Files (x86)\PowerShell\7\pwsh.exe"
)

REM If PowerShell not found, try using system PATH
if "%POWERSHELL_PATH%"=="" (
    where powershell >nul 2>&1
    if %ERRORLEVEL%==0 (
        set "POWERSHELL_PATH=powershell"
    ) else (
        where pwsh >nul 2>&1
        if %ERRORLEVEL%==0 (
            set "POWERSHELL_PATH=pwsh"
        )
    )
)

REM Check if we found PowerShell
if "%POWERSHELL_PATH%"=="" (
    echo ERROR: PowerShell not found on this system
    echo Please install PowerShell from: https://docs.microsoft.com/en-us/powershell/
    exit /b 1
)

echo Using PowerShell at: %POWERSHELL_PATH%

REM Launch PowerShell with the provided arguments
"%POWERSHELL_PATH%" -NoProfile -ExecutionPolicy Bypass %*

REM Exit with the same code as PowerShell
exit /b %ERRORLEVEL%
```

<tool_call>
<function=edit_file>
<parameter=path>
C:\Users\PC\Documents\streamforge\.zed\settings.json
</parameter>
<parameter=mode>
overwrite
</parameter>
<parameter=display_description>
Update settings to use PowerShell wrapper
</parameter>
</function>
</tool_call>

# Zed Configuration for StreamForge Project

This directory contains configuration files to fix language server issues in Zed on Windows.

## Issues Fixed

### 1. Docker Compose Language Server Error

**Problem**: The docker-compose language server extension was failing with:
```
SyntaxError: missing ) after argument list
    at wrapSafe (node:internal/modules/cjs/loader:1486:18)
```

**Solution**: Created a batch file wrapper that properly calls the PowerShell version of the language server.

### 2. PowerShell Language Server Error

**Problem**: The PowerShell extension reported:
```
PowerShell must be installed for PowerShell Extension
```

**Solution**: Created a PowerShell wrapper script and configuration to properly locate and launch PowerShell.

## Files Created

1. **`.zed\settings.json`** - Main Zed configuration for both language servers
2. **`.zed\docker-compose-langserver.bat`** - Batch file wrapper for docker-compose language server
3. **`.zed\powershell-wrapper.bat`** - Batch file wrapper for PowerShell language server
4. **`.zed\docker-compose-langserver-wrapper.ps1`** - PowerShell wrapper for docker-compose (alternative)
5. **`.zed\powershell-settings.json`** - PowerShell-specific configuration
6. **`.zed\language_servers.json`** - Additional language server configuration

## How It Works

### Docker Compose Language Server
The batch file wrapper (`docker-compose-langserver.bat`) properly calls the PowerShell version of the language server that comes with the extension, bypassing the problematic Unix shell script.

### PowerShell Language Server
The PowerShell wrapper (`powershell-wrapper.bat`) automatically detects and uses the correct PowerShell installation on your system, whether it's:
- Windows PowerShell (v1.0)
- PowerShell Core 7 (x64 or x86)
- PowerShell available in system PATH

## Testing

After applying these changes:

1. **Restart Zed** - This is important for the new configuration to take effect
2. **Test docker-compose files** - Open a `docker-compose.yml` file, the language server should initialize without errors
3. **Test PowerShell files** - Open a `.ps1` file, PowerShell language server should work properly
4. **Check functionality** - You should get syntax highlighting, IntelliSense, and other language server features

## Troubleshooting

### If Docker Compose Language Server Still Fails

1. **Check paths**: Ensure the paths in `docker-compose-langserver.bat` match your system's extension directory
2. **Try PowerShell wrapper**: Update `settings.json` to use `docker-compose-langserver-wrapper.ps1` instead
3. **Disable extension**: Set `"enabled": false` in the docker-compose language server configuration to use Zed's built-in YAML support

### If PowerShell Language Server Still Fails

1. **Check PowerShell installation**: Ensure PowerShell is installed on your system
2. **Check wrapper script**: Verify that `powershell-wrapper.bat` can find PowerShell on your system
3. **Manual PowerShell path**: Set `"powershellExePath"` in settings to the full path of your PowerShell executable
4. **Use built-in support**: Disable the PowerShell language server and rely on Zed's built-in syntax highlighting

### Common PowerShell Installation Paths

- Windows PowerShell: `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`
- PowerShell Core 7 (x64): `C:\Program Files\PowerShell\7\pwsh.exe`
- PowerShell Core 7 (x86): `C:\Program Files (x86)\PowerShell\7\pwsh.exe`

### Disabling Language Servers

If you want to disable either language server, set `"enabled": false` in the respective configuration:

```json
{
  "language_servers": {
    "docker-compose": {
      "enabled": false
    },
    "powershell": {
      "enabled": false
    }
  }
}
```

## Alternative Solutions

### Using Built-in Language Support

Zed has good built-in support for both YAML and PowerShell syntax highlighting. If the language servers continue to cause issues, you can:

1. Disable the language servers as shown above
2. Rely on Zed's built-in syntax highlighting and basic language features
3. Use external tools for advanced language server features when needed

### Manual PowerShell Installation

If PowerShell is not installed on your system:

1. **Windows PowerShell**: Comes pre-installed on Windows 7+ (may need to be enabled)
2. **PowerShell Core 7**: Download from [Microsoft's GitHub releases](https://github.com/PowerShell/PowerShell/releases)
3. **Windows Package Manager**: `winget install --id Microsoft.PowerShell`

## Support

If you continue to experience issues:

1. Check the Zed logs for more detailed error information
2. Verify that the wrapper scripts have execute permissions
3. Ensure that the language server extensions are properly installed in Zed
4. Consider filing an issue with the respective language server extension repositories
```

<tool_call>
<function=edit_file>
<parameter=path>
C:\Users\PC\Documents\streamforge\.zed\README.md
</parameter>
<parameter=mode>
overwrite
</parameter>
<parameter=display_description>
Update README with comprehensive PowerShell and docker-compose fixes
</parameter>
</function>
</tool_call>
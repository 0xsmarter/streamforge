#!/usr/bin/env pwsh
# Docker Compose Language Server Wrapper
# This script ensures the docker-compose language server runs correctly on Windows

$ErrorActionPreference = 'Stop'

# Get the path to the actual language server
$homePath = $env:USERPROFILE
$serverPath = Join-Path $homePath "AppData\Local\Zed\extensions\work\docker-compose\node_modules\.bin\docker-compose-langserver.ps1"

# Check if the server file exists
if (-Not (Test-Path $serverPath)) {
    Write-Error "Docker Compose Language Server not found at: $serverPath"
    exit 1
}

# Run the language server with all arguments passed to this wrapper
try {
    & $serverPath @args
    exit $LASTEXITCODE
} catch {
    Write-Error "Failed to start Docker Compose Language Server: $_"
    exit 1
}
```
</tool_response>

@echo off
REM StreamForge Backend Servers Startup Script
REM This script starts multiple backend servers for testing the load balancer

echo.
echo 🚀 Starting StreamForge Backend Servers...
echo ======================================================

REM Check if Python is installed
python --version >nul 2>&1
if %ERRORLEVEL% neq 0 (
    echo ❌ Python is not installed or not in PATH
    echo Please install Python 3.6+ from https://www.python.org/downloads/
    pause
    exit /b 1
)

REM Check if backend server script exists
if not exist "scripts\backend_server.py" (
    echo ❌ Backend server script not found: scripts\backend_server.py
    echo Please ensure the backend_server.py file exists
    pause
    exit /b 1
)

echo ✅ Python found, starting backend servers...

REM Start Backend Server 1 (Port 3000)
echo.
echo 📦 Starting Backend Server 1 (Port 3000)...
start "Backend Server 1 - Port 3000" cmd /k "python scripts\backend_server.py --port 3000 --id 1"

REM Wait a moment between starting servers
timeout /t 2 >nul

REM Start Backend Server 2 (Port 3001)
echo 📦 Starting Backend Server 2 (Port 3001)...
start "Backend Server 2 - Port 3001" cmd /k "python scripts\backend_server.py --port 3001 --id 2"

REM Wait a moment between starting servers
timeout /t 2 >nul

REM Start Backend Server 3 (Port 3002)
echo 📦 Starting Backend Server 3 (Port 3002)...
start "Backend Server 3 - Port 3002" cmd /k "python scripts\backend_server.py --port 3002 --id 3"

echo.
echo ✅ All backend servers started successfully!
echo ======================================================
echo.
echo 📊 Backend Server URLs:
echo   Server 1: http://localhost:3000/health
echo   Server 2: http://localhost:3001/health
echo   Server 3: http://localhost:3002/health
echo.
echo 🌐 Test your load balancer at: http://localhost:8080/
echo 📈 View metrics at: http://localhost:9090/metrics
echo.
echo 💡 Each server window will show incoming requests
echo 💡 Press Ctrl+C in any server window to stop that server
echo.
echo 📝 Next steps:
echo   1. Start StreamForge load balancer: cargo run -- --config config/streamforge.yaml
echo   2. Test the load balancer by visiting http://
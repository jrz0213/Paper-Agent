@echo off
setlocal
cd /d "%~dp0"
set "PYTHONUTF8=1"
set "UV_PROJECT_ENVIRONMENT=.venv"
where uv >nul 2>nul
if not errorlevel 1 (
  uv sync --frozen --python 3.12
  if errorlevel 1 goto failed
  goto run
)
if not exist ".bootstrap\Scripts\uv.exe" (
  py -3.12 -m venv .bootstrap
  if errorlevel 1 goto failed
  ".bootstrap\Scripts\python.exe" -m pip install uv
  if errorlevel 1 goto failed
)
".bootstrap\Scripts\uv.exe" sync --frozen --python 3.12
if errorlevel 1 goto failed
:run
if not exist "front\dist\index.html" (
  where npm >nul 2>nul
  if errorlevel 1 (
    echo Install Node.js and npm to build the frontend.
    pause
    exit /b 1
  )
  call npm --prefix front ci --replace-registry-host=always --no-audit --no-fund
  if errorlevel 1 goto failed
  call npm --prefix front run build
  if errorlevel 1 goto failed
)
echo Paper Agent - http://127.0.0.1:8000
".venv\Scripts\python.exe" -m uvicorn main:app --host 127.0.0.1 --port 8000
if errorlevel 1 goto failed
exit /b 0
:failed
echo Install uv or Python 3.12 and check the network. Port 8000 must be free.
pause
exit /b 1

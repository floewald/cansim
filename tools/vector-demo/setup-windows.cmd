@echo off
setlocal
cd /d "%~dp0"
if exist .venv (
  echo .venv already exists. Use its Python explicitly or choose a fresh bundle folder.
  exit /b 1
)
py -3.12 -m venv .venv
if errorlevel 1 exit /b 1
.venv\Scripts\python.exe -m pip install --no-index --find-links wheels cansim-vector-demo==0.1.0
if errorlevel 1 exit /b 1
echo Installed locally. Read README.md, then try the software-only example and rehearsal.
endlocal

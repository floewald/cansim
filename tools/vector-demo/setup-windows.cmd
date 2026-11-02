@echo off
setlocal
cd /d "%~dp0"
if not "%~2"=="" goto usage
if not "%~1"=="" goto explicit
where py >nul 2>&1
if errorlevel 1 goto usage
set /p CANSIM_BUNDLE_PYTHON=<"%~dp0python-version.txt"
call py -%CANSIM_BUNDLE_PYTHON% "%~dp0setup_windows.py"
exit /b %errorlevel%
:explicit
"%~1" "%~dp0setup_windows.py"
exit /b %errorlevel%
:usage
echo Run setup-windows.cmd "C:\Path\To\python.exe" with the bundle's matching 64-bit Python, or install the Python launcher.
exit /b 1

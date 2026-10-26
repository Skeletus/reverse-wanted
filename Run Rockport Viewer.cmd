@echo off
setlocal
cd /d "%~dp0"
set "GAME_ROOT=%NFS_MW_ROOT%"
if not defined GAME_ROOT set "GAME_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
set "VIEW=overview"
if not "%~1"=="" set "VIEW=%~1"
if exist "target\debug\nfsmw-sector-viewer.exe" (
  "target\debug\nfsmw-sector-viewer.exe" --game-root "%GAME_ROOT%" --view "%VIEW%" --capture-dir "analysis\m2\user-captures"
) else (
  cargo run --offline -p nfsmw-sector-viewer -- --game-root "%GAME_ROOT%" --view "%VIEW%" --capture-dir "analysis\m2\user-captures"
)
if errorlevel 1 pause

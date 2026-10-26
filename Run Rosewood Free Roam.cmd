@echo off
setlocal
cd /d "%~dp0"
set "GAME_ROOT=%NFS_MW_ROOT%"
if not defined GAME_ROOT set "GAME_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
if not "%~1"=="" set "GAME_ROOT=%~1"
if exist "target\debug\nfsmw-drive.exe" (
  "target\debug\nfsmw-drive.exe" --rosewood --game-root "%GAME_ROOT%" --capture-dir "analysis\m4\user-captures"
) else (
  cargo run --offline -p nfsmw-drive -- --rosewood --game-root "%GAME_ROOT%" --capture-dir "analysis\m4\user-captures"
)
if errorlevel 1 pause

@echo off
setlocal
cd /d "%~dp0"
set "BMW_GAME_ROOT=%NFS_MW_ROOT%"
if "%BMW_GAME_ROOT%"=="" set "BMW_GAME_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
if not "%~1"=="" set "BMW_GAME_ROOT=%~1"
if exist "target\debug\nfsmw-viewer.exe" (
    "target\debug\nfsmw-viewer.exe" --game-root "%BMW_GAME_ROOT%" --capture-dir "analysis\m1-viewer\user-captures"
) else (
    cargo run --offline -p nfsmw-viewer -- --game-root "%BMW_GAME_ROOT%" --capture-dir "analysis\m1-viewer\user-captures"
)
if errorlevel 1 pause

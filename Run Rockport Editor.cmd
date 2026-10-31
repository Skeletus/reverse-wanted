@echo off
setlocal
cd /d "%~dp0"
set "GAME_ROOT=%NFS_MW_ROOT%"
if not defined GAME_ROOT set "GAME_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
cargo run --offline -p rockport-editor -- --game-root "%GAME_ROOT%" %*
if errorlevel 1 pause

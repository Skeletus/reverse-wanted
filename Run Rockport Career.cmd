@echo off
setlocal
cd /d "%~dp0"
set "GAME_ROOT=%NFS_MW_ROOT%"
if not defined GAME_ROOT set "GAME_ROOT=%NFSMW_GAME_ROOT%"
if not defined GAME_ROOT if exist "C:\NFS MW 2005\GLOBAL\gameplay.bin" set "GAME_ROOT=C:\NFS MW 2005"
if not defined GAME_ROOT set "GAME_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
call "%~dp0tools\career-media.cmd"
cargo run --offline --locked -p rockport-editor -- --game-root "%GAME_ROOT%" --career %*
if errorlevel 1 pause

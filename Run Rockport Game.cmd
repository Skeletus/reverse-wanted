@echo off
setlocal
cd /d "%~dp0"
call "%~dp0tools\career-media.cmd"
if not defined NFS_MW_ROOT if defined NFSMW_GAME_ROOT set "NFS_MW_ROOT=%NFSMW_GAME_ROOT%"
if not defined NFS_MW_ROOT if exist "C:\NFS MW 2005\GLOBAL\gameplay.bin" set "NFS_MW_ROOT=C:\NFS MW 2005"
if not defined NFS_MW_ROOT set "NFS_MW_ROOT=D:\NFS MW\Need for Speed Most Wanted 2005"
cargo build --release --offline --locked -p rockport-game
if errorlevel 1 exit /b 1
start "" "%~dp0target\release\rockport-game.exe" %*

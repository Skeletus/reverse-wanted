@echo off
rem Optional decoders, local to the calling launcher's setlocal scope.
rem Respect explicit settings first, then tools already on PATH.
if not defined ROCKPORT_FFMPEG for %%F in (ffmpeg.exe) do set "ROCKPORT_FFMPEG=%%~$PATH:F"
if not defined ROCKPORT_VGMSTREAM for %%F in (vgmstream-cli.exe) do set "ROCKPORT_VGMSTREAM=%%~$PATH:F"
if not defined ROCKPORT_VGMSTREAM if exist "%~dp0..\target\m11-media\vgmstream\vgmstream-cli.exe" set "ROCKPORT_VGMSTREAM=%~dp0..\target\m11-media\vgmstream\vgmstream-cli.exe"
rem Some Windows machines ship FFmpeg in LegionSpace, outside PATH.
if not defined ROCKPORT_FFMPEG for /d %%D in ("%ProgramFiles%\Lenovo\LegionSpace\*") do if exist "%%D\gamingai\services\editor\ffmpeg.exe" set "ROCKPORT_FFMPEG=%%D\gamingai\services\editor\ffmpeg.exe"

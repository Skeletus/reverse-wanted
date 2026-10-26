param([string]$Route='analysis/m6.1.5/map-fidelity/resumed-validation/tc-detour-clear-endpoint/road-route.tsv',[string]$Name='tc-detour-drive',[string]$Binary='analysis/m6.1.5/map-fidelity/after-final/nfsmw-drive.exe')
$repo='D:\Repositorios Github\reverse-most-wanted'
$destination=Join-Path $repo ('analysis/m6.1.5/map-fidelity/resumed-validation/'+$Name)
New-Item -ItemType Directory -Path $destination -Force | Out-Null
$exe=Join-Path $repo $Binary
$arguments=@('--game-root','"D:\NFS MW\Need for Speed Most Wanted 2005"','--rockport','--validate-route',('"'+(Join-Path $repo $Route)+'"'),'--capture-dir',('"'+$destination+'"'),'--no-audio')
$run=Start-Process -FilePath $exe -ArgumentList $arguments -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $destination 'stdout.log') -RedirectStandardError (Join-Path $destination 'stderr.log')
$timer=[System.Diagnostics.Stopwatch]::StartNew()
'seconds,working_set_bytes,private_memory_bytes,handles' | Set-Content -LiteralPath (Join-Path $destination 'process-memory.csv')
while(-not $run.HasExited){
  $run.Refresh()
  ('{0:F3},{1},{2},{3}' -f $timer.Elapsed.TotalSeconds,$run.WorkingSet64,$run.PrivateMemorySize64,$run.HandleCount) | Add-Content -LiteralPath (Join-Path $destination 'process-memory.csv')
  Start-Sleep -Seconds 1
}
$run.WaitForExit()
('exit_code='+$run.ExitCode) | Set-Content -LiteralPath (Join-Path $destination 'process-result.txt')
exit $run.ExitCode

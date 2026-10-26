param(
    [string]$GameRoot = 'D:\NFS MW\Need for Speed Most Wanted 2005',
    [string]$OutputDirectory = 'analysis/m5/vehicle-audio-scheduled-runtime',
    [int]$Frames = 360,
    [string]$Executable = 'target/debug/nfsmw-drive.exe',
    [switch]$DeviceTest
)
$ErrorActionPreference = 'Stop'
$workspace = Split-Path $PSScriptRoot -Parent
$destination = [IO.Path]::GetFullPath((Join-Path $workspace $OutputDirectory))
if (-not $destination.StartsWith($workspace + [IO.Path]::DirectorySeparatorChar)) {
    throw 'Diagnostic output must stay inside the workspace.'
}
New-Item -ItemType Directory -Path $destination -Force | Out-Null
# Query only the process created below. No priority or process state is changed.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public sealed class AudioThreadSnapshot {
    public int Tid;
    public string Name;
    public int NativePriority;
    public long Cpu100ns;
}
public static class M5AudioThreadProbe {
    [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr OpenThread(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread, out IntPtr description);
    [DllImport("kernel32.dll")] static extern int GetThreadPriority(IntPtr thread);
    [DllImport("kernel32.dll")] static extern bool GetThreadTimes(IntPtr thread, out long created, out long exited, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);
    public static AudioThreadSnapshot Read(int id) {
        IntPtr thread = OpenThread(0x0800, false, (uint)id);
        if (thread == IntPtr.Zero) return new AudioThreadSnapshot {Tid=id, Name="probe-open-error-"+Marshal.GetLastWin32Error()};
        try {
            IntPtr text;
            int status = GetThreadDescription(thread, out text);
            if (status < 0) return new AudioThreadSnapshot {Tid=id, Name="probe-description-error-"+status};
            string name;
            try { name = Marshal.PtrToStringUni(text); }
            finally { LocalFree(text); }
            long c, e, k, u;
            if (!GetThreadTimes(thread, out c, out e, out k, out u)) return new AudioThreadSnapshot {Tid=id, Name="probe-times-error-"+name};
            return new AudioThreadSnapshot { Tid=id, Name=name, NativePriority=GetThreadPriority(thread), Cpu100ns=k+u };
        } finally { CloseHandle(thread); }
    }
}
'@
$env:NFS_MW_PROFILE_FRAMES = [string]$Frames
$env:NFS_MW_PROFILE_INPUT = 'scripted'
Remove-Item Env:NFS_MW_PROFILE_DIR -ErrorAction SilentlyContinue
$program = Join-Path $workspace $Executable
Get-FileHash -LiteralPath $program | ConvertTo-Json | Set-Content (Join-Path $destination 'binary-identity.json')
$startInfo = [Diagnostics.ProcessStartInfo]::new($program)
$startInfo.WorkingDirectory = $workspace
$startInfo.UseShellExecute = $false
$startInfo.CreateNoWindow = $true
$startInfo.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
$startInfo.RedirectStandardOutput = $true
$startInfo.RedirectStandardError = $true
$arguments = if ($DeviceTest) {
    @('audio_output::tests::installed_default_device_runs_nonblocking_callbacks', '--ignored', '--exact', '--nocapture')
} else {
    @('--game-root', $GameRoot, '--rosewood', '--transmission', 'automatic')
}
foreach ($argument in $arguments) { $startInfo.ArgumentList.Add($argument) }
$process = [Diagnostics.Process]::Start($startInfo)
$stdout = $process.StandardOutput.ReadToEndAsync()
$stderr = $process.StandardError.ReadToEndAsync()
$watch = [Diagnostics.Stopwatch]::StartNew()
$rows = [Collections.Generic.List[object]]::new()
$iterations = 0
while (-not $process.HasExited) {
    $iterations++
    $process.Refresh()
    try { $threads = [Diagnostics.Process]::GetProcessById($process.Id).Threads } catch { if ($process.HasExited) { break }; throw }
    foreach ($thread in $threads) {
        try {
            $info = [M5AudioThreadProbe]::Read($thread.Id)
            if ($null -ne $info) {
                $rows.Add([pscustomobject]@{
                    elapsed_ms=$watch.Elapsed.TotalMilliseconds
                    tid=$info.Tid; name=$info.Name
                    native_priority=$info.NativePriority
                    base_priority=$thread.BasePriority
                    current_priority=$thread.CurrentPriority
                    cpu_100ns=$info.Cpu100ns
                })
            }
        } catch [System.ComponentModel.Win32Exception] { }
    }
    Start-Sleep -Milliseconds $(if ($DeviceTest) {10} else {100})
}
$process.WaitForExit()
[IO.File]::WriteAllText((Join-Path $destination 'stdout.txt'), $stdout.GetAwaiter().GetResult())
[IO.File]::WriteAllText((Join-Path $destination 'stderr.txt'), $stderr.GetAwaiter().GetResult())
$rows | Export-Csv -NoTypeInformation -Path (Join-Path $destination 'process-threads.csv')
$audioRows = @($rows | Where-Object { $_.name -eq 'cpal_wasapi_out' })
$audioRows | Export-Csv -NoTypeInformation -Path (Join-Path $destination 'audio-thread.csv')
Write-Output "exit=$($process.ExitCode) iterations=$iterations process_thread_samples=$($rows.Count) audio_thread_samples=$($audioRows.Count)"
if ($process.ExitCode -ne 0 -or $audioRows.Count -eq 0) { throw 'Audio runtime/thread diagnostic failed.' }
Get-Content -LiteralPath (Join-Path $destination 'stdout.txt') -Tail 1
Get-Content -LiteralPath (Join-Path $destination 'stderr.txt')

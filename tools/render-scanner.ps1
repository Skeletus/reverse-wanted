# Rebuild the original radio voice bank on Windows, offline. No game audio used.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
$folder = Join-Path $PSScriptRoot '..\crates\rockport-runtime\src\scanner'
[void][IO.Directory]::CreateDirectory($folder)
$format = [System.Speech.AudioFormat.SpeechAudioFormatInfo]::new(8000,
    [System.Speech.AudioFormat.AudioBitsPerSample]::Sixteen,
    [System.Speech.AudioFormat.AudioChannel]::Mono)
# Work from the same prompts used for captions.
$lines = Select-String -Path (Join-Path $folder '..\scanner.rs') -Pattern '^    (\w+) => "([^"]+)"'
if ($lines.Count -eq 0) { throw 'No scanner lines found' }
try {
    foreach ($line in $lines) {
        $name = $line.Matches[0].Groups[1].Value
        $message = $line.Matches[0].Groups[2].Value
        $voice.Rate = if ($message.StartsWith("Patrol")) { 3 } else { 1 }
        $stream = [IO.MemoryStream]::new()
        try {
            $voice.SetOutputToAudioStream($stream, $format)
            $voice.Speak($message)
            $voice.SetOutputToNull()
            if ($stream.Length -lt 1000) { throw "Empty scanner line $name" }
            [IO.File]::WriteAllBytes((Join-Path $folder "$name.pcm"), $stream.ToArray())
        } finally { $stream.Dispose() }
    }
} finally { $voice.Dispose() }

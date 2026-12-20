param([Parameter(Mandatory)][string]$Release)
$ErrorActionPreference = 'Stop'
$root = Join-Path $Release 'Rockport'
$archive = [IO.Compression.ZipFile]::Open((Join-Path $Release 'Rockport.zip'), 'Create')
try {
    $items = [IO.Directory]::GetFiles($root, '*', 'AllDirectories')
    [Array]::Sort($items, [StringComparer]::Ordinal)
    foreach ($item in $items) {
        $name = [IO.Path]::GetRelativePath($root, $item).Replace('\','/')
        $level = if ($name -match '\.(vp6|bc|rgba|rpk|gin|abk|big)$|STREAML2RA.BUN$') {'NoCompression'} else {'Optimal'}
        $entry = $archive.CreateEntry($name, [IO.Compression.CompressionLevel]$level)
        $entry.LastWriteTime = [DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
        $source = [IO.File]::OpenRead($item)
        try {
            $target = $entry.Open()
            try { $source.CopyTo($target) } finally { $target.Dispose() }
        } finally { $source.Dispose() }
    }
} finally { $archive.Dispose() }

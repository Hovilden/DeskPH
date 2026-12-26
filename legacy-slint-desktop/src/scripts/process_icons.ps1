param([string]$ListPath)
Add-Type -AssemblyName System.Drawing
$paths = Get-Content -LiteralPath $ListPath
foreach ($p in $paths) {
    try {
        $ico = [System.Drawing.Icon]::ExtractAssociatedIcon($p)
        if ($ico) {
            $bmp = $ico.ToBitmap()
            $ms = New-Object System.IO.MemoryStream
            $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
            $b64 = [Convert]::ToBase64String($ms.ToArray())
            Write-Output ($p + "|" + $b64)
            $ms.Dispose()
            $bmp.Dispose()
            $ico.Dispose()
        }
    } catch {
        # Sin icono: se omite esa ruta.
    }
}

param(
  [ValidateSet("status", "playpause", "next", "previous", "stop")]
  [string]$Action = "status"
)

$ErrorActionPreference = "Stop"

try {
  Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null

  $asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
      $_.Name -eq "AsTask" -and
      $_.GetParameters().Count -eq 1 -and
      $_.GetParameters()[0].ParameterType.Name -eq "IAsyncOperation``1"
    })[0]

  function Await($operation, $resultType) {
    $task = $asTaskGeneric.MakeGenericMethod($resultType).Invoke($null, @($operation))
    $task.Wait(-1) | Out-Null
    return $task.Result
  }

  $null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
  $null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties, Windows.Media.Control, ContentType = WindowsRuntime]
  $null = [Windows.Storage.Streams.IRandomAccessStreamWithContentType, Windows.Storage.Streams, ContentType = WindowsRuntime]
  $null = [Windows.Storage.Streams.DataReader, Windows.Storage.Streams, ContentType = WindowsRuntime]

  $manager = Await ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]::RequestAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager])
  $session = $manager.GetCurrentSession()

  if ($null -eq $session) {
    @{ ok = $true; active = $false } | ConvertTo-Json -Compress
    exit 0
  }

  switch ($Action) {
    "playpause" {
      Await ($session.TryTogglePlayPauseAsync()) ([bool]) | Out-Null
      @{ ok = $true; active = $true; action = $Action } | ConvertTo-Json -Compress
      exit 0
    }
    "next" {
      Await ($session.TrySkipNextAsync()) ([bool]) | Out-Null
      @{ ok = $true; active = $true; action = $Action } | ConvertTo-Json -Compress
      exit 0
    }
    "previous" {
      Await ($session.TrySkipPreviousAsync()) ([bool]) | Out-Null
      @{ ok = $true; active = $true; action = $Action } | ConvertTo-Json -Compress
      exit 0
    }
    "stop" {
      Await ($session.TryStopAsync()) ([bool]) | Out-Null
      @{ ok = $true; active = $true; action = $Action } | ConvertTo-Json -Compress
      exit 0
    }
  }

  $properties = Await ($session.TryGetMediaPropertiesAsync()) ([Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties])
  $playback = $session.GetPlaybackInfo()
  $status = if ($null -ne $playback) { $playback.PlaybackStatus.ToString() } else { "Unknown" }

  $artPath = $null
  try {
    if ($null -ne $properties.Thumbnail) {
      $stream = Await ($properties.Thumbnail.OpenReadAsync()) ([Windows.Storage.Streams.IRandomAccessStreamWithContentType])
      $size = [uint32]$stream.Size
      if ($size -gt 0 -and $size -le 4MB) {
        $reader = [Windows.Storage.Streams.DataReader]::new($stream)
        Await ($reader.LoadAsync($size)) ([uint32]) | Out-Null
        $bytes = New-Object byte[] $size
        $reader.ReadBytes($bytes)
        $artPath = Join-Path $env:TEMP "streamdeck-art.png"
        [IO.File]::WriteAllBytes($artPath, $bytes)
        $reader.Dispose()
      }
      $stream.Dispose()
    }
  } catch {
    $artPath = $null
  }

  @{
    ok = $true
    active = $true
    title = $properties.Title
    artist = $properties.Artist
    album = $properties.AlbumTitle
    status = $status
    artPath = $artPath
  } | ConvertTo-Json -Compress
} catch {
  @{ ok = $false; active = $false; error = $_.Exception.Message } | ConvertTo-Json -Compress
}

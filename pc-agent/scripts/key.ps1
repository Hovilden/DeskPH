param([int]$Vk)

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class StreamDeckKeyboard {
  [DllImport("user32.dll")]
  public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
}
"@

[StreamDeckKeyboard]::keybd_event([byte]$Vk, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 30
[StreamDeckKeyboard]::keybd_event([byte]$Vk, 0, 2, [UIntPtr]::Zero)

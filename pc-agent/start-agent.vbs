Set fso = CreateObject("Scripting.FileSystemObject")
scriptDir = fso.GetParentFolderName(WScript.ScriptFullName)

Set wmi = GetObject("winmgmts:\\.\root\cimv2")
Set processes = wmi.ExecQuery("SELECT ProcessId, CommandLine FROM Win32_Process WHERE Name='node.exe'")
For Each process In processes
    If Not IsNull(process.CommandLine) Then
        cmd = LCase(process.CommandLine)
        If InStr(cmd, "dist/index.js") > 0 Or InStr(cmd, "dist\index.js") > 0 Then
            WScript.Quit
        End If
    End If
Next

Set shell = CreateObject("WScript.Shell")
shell.CurrentDirectory = scriptDir
shell.Run """C:\Program Files\nodejs\node.exe"" dist/index.js", 0, False

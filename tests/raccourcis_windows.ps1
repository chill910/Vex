param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class RaccourcisTest {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern bool ScreenToClient(IntPtr hwnd, ref Point point);
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
}
'@
$p = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Application non disponible.' }
    $p.Refresh()
    $parent = $p.MainWindowHandle
    if ($parent -eq [IntPtr]::Zero) { throw 'Fenetre principale absente.' }
    $edit = [RaccourcisTest]::FindWindowExW($parent, [IntPtr]::Zero, 'EDIT', [IntPtr]::Zero)
    $label = [RaccourcisTest]::FindWindowExW($parent, [IntPtr]::Zero, 'STATIC', [IntPtr]::Zero)
    if ($edit -eq [IntPtr]::Zero -or $label -eq [IntPtr]::Zero) { throw 'Controle absent.' }
    [void][RaccourcisTest]::PostMessageW($edit, 0x0100, [IntPtr]27, [IntPtr]::Zero)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        Start-Sleep -Milliseconds 50
        $buffer = [Text.StringBuilder]::new(512)
        [void][RaccourcisTest]::SendMessageW($label, 0x000D, [IntPtr]$buffer.Capacity, $buffer)
    } while ($buffer.ToString() -cne 'Echap a ete presse' -and [DateTime]::UtcNow -lt $deadline)
    if ($buffer.ToString() -cne 'Echap a ete presse') { throw 'Evenement clavier non execute depuis le champ.' }
    $rect = [RaccourcisTest+Rect]::new()
    if (-not [RaccourcisTest]::GetWindowRect($label, [ref]$rect)) { throw 'Lecture de la taille impossible.' }
    $point = [RaccourcisTest+Point]::new(); $point.X = $rect.Left; $point.Y = $rect.Top
    [void][RaccourcisTest]::ScreenToClient($parent, [ref]$point)
    if ($point.X -ne 40 -or $point.Y -ne 25 -or $rect.Right-$rect.Left -ne 320 -or $rect.Bottom-$rect.Top -ne 30) { throw 'Deplacement ou redimensionnement incorrect.' }
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

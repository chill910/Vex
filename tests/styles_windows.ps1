param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class StylesTest {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr hwnd, int id);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool RedrawWindow(IntPtr hwnd, IntPtr rect, IntPtr region, uint flags);
    [DllImport("user32.dll")] public static extern IntPtr GetDC(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern int ReleaseDC(IntPtr hwnd, IntPtr dc);
    [DllImport("gdi32.dll")] public static extern uint GetPixel(IntPtr dc, int x, int y);
}
'@
function Couleur([IntPtr]$Panneau, [int]$X = 5, [int]$Y = 5) {
    [void][StylesTest]::RedrawWindow($Panneau, [IntPtr]::Zero, [IntPtr]::Zero, 0x0101)
    $dc = [StylesTest]::GetDC($Panneau)
    if ($dc -eq [IntPtr]::Zero) { throw 'Contexte graphique indisponible.' }
    try { return [StylesTest]::GetPixel($dc, $X, $Y) }
    finally { [void][StylesTest]::ReleaseDC($Panneau, $dc) }
}
$p = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Application non disponible.' }
    $p.Refresh()
    $parent = $p.MainWindowHandle
    $panel = [StylesTest]::GetDlgItem($parent, 100)
    if ($panel -eq [IntPtr]::Zero) { throw 'Panneau absent.' }
    $list = [StylesTest]::FindWindowExW($parent, [IntPtr]::Zero, 'LISTBOX', [IntPtr]::Zero)
    if ($list -eq [IntPtr]::Zero -or [StylesTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -ne 1) { throw 'Ajout dans la liste incorrect.' }
    $edit = [StylesTest]::FindWindowExW($parent, [IntPtr]::Zero, 'EDIT', [IntPtr]::Zero)
    if ($edit -eq [IntPtr]::Zero) { throw 'Zone de texte absente.' }
    if ((Couleur $edit 300 80) -ne 0x514031) { throw "Fond initial du champ incorrect : $(Couleur $edit 300 80)" }
    if ((Couleur $panel) -ne 0x302010) { throw "Couleur initiale du panneau incorrecte : $(Couleur $panel)" }
    [void][StylesTest]::PostMessageW($parent, 0x0100, [IntPtr]27, [IntPtr]::Zero)
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do { Start-Sleep -Milliseconds 50; $pixel = Couleur $panel } while ($pixel -ne 0x202020 -and [DateTime]::UtcNow -lt $deadline)
    if ($pixel -ne 0x202020) { throw "Couleur dynamique du panneau incorrecte : $pixel" }
    if ((Couleur $edit 300 80) -ne 0x304050) { throw "Fond dynamique du champ incorrect : $(Couleur $edit 300 80)" }
    if ([StylesTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -ne 0) { throw 'Liste non vide.' }
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

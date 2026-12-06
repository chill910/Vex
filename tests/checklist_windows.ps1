param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class ChecklistTest {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
}
'@
function Lire-Texte([IntPtr]$Handle) {
    $buffer = [Text.StringBuilder]::new(512)
    [void][ChecklistTest]::SendMessageW($Handle, 0x000D, [IntPtr]$buffer.Capacity, $buffer)
    return $buffer.ToString()
}
function Lire-Etat([IntPtr]$Liste, [int]$Index) {
    return [ChecklistTest]::SendMessageW($Liste, 0x0199, [IntPtr]$Index, [IntPtr]::Zero).ToInt64()
}
function Clic-Case([IntPtr]$Liste, [int]$Y) {
    $position = [IntPtr](($Y -shl 16) -bor 8)
    [void][ChecklistTest]::SendMessageW($Liste, 0x0201, [IntPtr]1, $position)
    [void][ChecklistTest]::SendMessageW($Liste, 0x0202, [IntPtr]::Zero, $position)
}
$p = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Application non disponible.' }
    $p.Refresh()
    $parent = $p.MainWindowHandle
    $liste = [ChecklistTest]::FindWindowExW($parent, [IntPtr]::Zero, 'LISTBOX', [IntPtr]::Zero)
    $etat = [ChecklistTest]::FindWindowExW($parent, [IntPtr]::Zero, 'STATIC', [IntPtr]::Zero)
    if ($parent -eq [IntPtr]::Zero -or $liste -eq [IntPtr]::Zero -or $etat -eq [IntPtr]::Zero) { throw 'Fenetre ou controle absent.' }
    if ([ChecklistTest]::SendMessageW($liste, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -ne 2) { throw 'Nombre initial incorrect.' }
    if ((Lire-Etat $liste 0) -ne 0 -or (Lire-Etat $liste 1) -ne 1) { throw 'Etat initial incorrect.' }
    if ((Lire-Texte $etat) -cne 'Cliquez sur une case ou utilisez Espace') { throw 'Un ajout initial ne doit pas declencher de cochage.' }
    Clic-Case $liste 11
    if ((Lire-Etat $liste 0) -ne 1 -or (Lire-Texte $etat) -cne 'Tache cochee') { throw 'Cochage souris incorrect.' }
    Clic-Case $liste 11
    if ((Lire-Etat $liste 0) -ne 0 -or (Lire-Texte $etat) -cne 'Tache decochee') { throw 'Decochage souris incorrect.' }
    [void][ChecklistTest]::SendMessageW($liste, 0x0186, [IntPtr]1, [IntPtr]::Zero)
    [void][ChecklistTest]::SendMessageW($liste, 0x0100, [IntPtr]32, [IntPtr]::Zero)
    if ((Lire-Etat $liste 1) -ne 0 -or (Lire-Texte $etat) -cne 'Tache decochee') { throw 'Decochage clavier incorrect.' }
    [void][ChecklistTest]::SendMessageW($liste, 0x0100, [IntPtr]32, [IntPtr]::Zero)
    if ((Lire-Etat $liste 1) -ne 1 -or (Lire-Texte $etat) -cne 'Tache cochee') { throw 'Cochage clavier incorrect.' }
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

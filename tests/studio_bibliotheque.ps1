param([Parameter(Mandatory = $true)][string]$Studio)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class BibliothequeTest {
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr EnvoyerTexte(IntPtr hwnd, uint msg, IntPtr w, string text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr LireTexte(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
}
'@
function Lire([IntPtr]$Handle) {
    $buffer = [Text.StringBuilder]::new(8192)
    [void][BibliothequeTest]::LireTexte($Handle, 0x000D, [IntPtr]$buffer.Capacity, $buffer)
    $buffer.ToString()
}
$p = Start-Process -FilePath $Studio -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Studio ne repond pas.' }
    $p.Refresh()
    $parent = $p.MainWindowHandle
    if ($parent -eq [IntPtr]::Zero) { throw 'Fenetre Studio absente.' }
    $edit = [BibliothequeTest]::GetDlgItem($parent, 100)
    $list = [BibliothequeTest]::GetDlgItem($parent, 101)
    $search = [BibliothequeTest]::GetDlgItem($parent, 110)
    $detail = [BibliothequeTest]::GetDlgItem($parent, 111)
    $insert = [BibliothequeTest]::GetDlgItem($parent, 211)
    if (@($edit, $list, $search, $detail, $insert) -contains [IntPtr]::Zero) { throw 'Un controle de la bibliotheque est absent.' }
    $count = [BibliothequeTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64()
    if ($count -lt 50) { throw "Bibliotheque incomplete : $count modeles." }
    [void][BibliothequeTest]::EnvoyerTexte($search, 0x000C, [IntPtr]::Zero, 'panneau colore')
    $count = [BibliothequeTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64()
    if ($count -ne 1) { throw "Recherche du panneau : $count resultats." }
    if ((Lire $detail) -notmatch 'Panneau|panneau') { throw 'Apercu du panneau absent.' }
    [void][BibliothequeTest]::SendMessageW($insert, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
    if ((Lire $edit) -cne "    panel carte at 10, 10 size 450x200 bg #102030 border gold border_width 2`r`n") { throw 'Insertion du panneau incorrecte.' }
    [void][BibliothequeTest]::EnvoyerTexte($search, 0x000C, [IntPtr]::Zero, 'impossiblexyz')
    if ([BibliothequeTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -ne 0) { throw 'Recherche sans resultat incorrecte.' }
    if ((Lire $detail) -notmatch 'Aucun') { throw 'Aide de recherche vide absente.' }
    [void][BibliothequeTest]::EnvoyerTexte($search, 0x000C, [IntPtr]::Zero, 'repetition')
    if ([BibliothequeTest]::SendMessageW($list, 0x018B, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -lt 1) { throw 'Recherche insensible aux accents incorrecte.' }
    [void][BibliothequeTest]::SendMessageW($edit, 0x00B9, [IntPtr]::Zero, [IntPtr]::Zero)
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

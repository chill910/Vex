param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class ChecklistFichiersTest {
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Texte(IntPtr hwnd, uint msg, IntPtr w, string text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Lire(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
}
'@
function Envoyer([IntPtr]$h, [int]$m, [long]$w=0, [long]$l=0) {
    return [ChecklistFichiersTest]::SendMessageW($h, [uint32]$m, [IntPtr]$w, [IntPtr]$l).ToInt64()
}
function Clic([IntPtr]$h) { [void](Envoyer $h 0x00F5) }
function Case([IntPtr]$h) {
    [void](Envoyer $h 0x0201 1 ((11 -shl 16) -bor 8))
    [void](Envoyer $h 0x0202 0 ((11 -shl 16) -bor 8))
}
$work = Join-Path ([IO.Path]::GetTempPath()) ('vex-checklist-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work | Out-Null
$p = $null
try {
    $p = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -WorkingDirectory $work -PassThru
    if (-not $p.WaitForInputIdle(15000)) { throw 'Application non disponible.' }
    $p.Refresh(); $parent=$p.MainWindowHandle
    $champ=[ChecklistFichiersTest]::FindWindowExW($parent,[IntPtr]::Zero,'EDIT',[IntPtr]::Zero)
    $prio=[ChecklistFichiersTest]::FindWindowExW($parent,$champ,'EDIT',[IntPtr]::Zero)
    $checkbox=[ChecklistFichiersTest]::FindWindowExW($parent,[IntPtr]::Zero,'BUTTON',[IntPtr]::Zero)
    $liste=[ChecklistFichiersTest]::FindWindowExW($parent,[IntPtr]::Zero,'LISTBOX',[IntPtr]::Zero)
    $ajouter=[ChecklistFichiersTest]::GetDlgItem($parent,105)
    $supprimer=[ChecklistFichiersTest]::GetDlgItem($parent,107)
    $recharger=[ChecklistFichiersTest]::GetDlgItem($parent,109)
    if (@($parent,$champ,$prio,$checkbox,$liste,$ajouter,$supprimer,$recharger) -contains [IntPtr]::Zero) { throw 'Controle absent.' }
    [void][ChecklistFichiersTest]::Texte($champ,0x000C,[IntPtr]::Zero,'Premiere')
    [void][ChecklistFichiersTest]::Texte($prio,0x000C,[IntPtr]::Zero,'Haute\Urgent')
    Clic $ajouter
    $fichier=Join-Path $work 'taskflow.txt'
    if (-not (Test-Path -LiteralPath $fichier)) { throw 'Sauvegarde automatique absente.' }
    if ((Get-Content -LiteralPath $fichier -Raw) -cne "VEXCHECKLIST1`n0`tHaute\\Urgent - Premiere`n") { throw 'Contenu de la sauvegarde incorrect.' }
    Case $liste
    if ((Envoyer $liste 0x0199 0) -ne 1 -or (Get-Content -LiteralPath $fichier -Raw) -cne "VEXCHECKLIST1`n1`tHaute\\Urgent - Premiere`n") { throw 'Cochage ou sauvegarde automatique incorrects.' }
    [void](Envoyer $checkbox 0x00F1 0)
    Clic $supprimer
    if ((Envoyer $liste 0x018B) -ne 0) { throw 'Suppression incorrecte.' }
    Clic $recharger
    if ((Envoyer $liste 0x018B) -ne 1 -or (Envoyer $liste 0x0199 0) -ne 1) { throw 'Etat coche non restaure.' }
    $buffer=[Text.StringBuilder]::new(512)
    [void][ChecklistFichiersTest]::Lire($liste,0x0189,[IntPtr]0,$buffer)
    if ($buffer.ToString() -cne 'Haute\Urgent - Premiere') { throw 'Texte non restaure.' }
    [void](Envoyer $checkbox 0x00F1 1)
    Case $liste
    if ((Envoyer $liste 0x0199 0) -ne 0 -or (Get-Content -LiteralPath $fichier -Raw) -cne "VEXCHECKLIST1`n0`tHaute\\Urgent - Premiere`n") { throw 'Decochage ou sauvegarde incorrects.' }
} finally {
    if ($p -and -not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}

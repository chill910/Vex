param([Parameter(Mandatory=$true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class ListesAvanceesTest {
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Texte(IntPtr hwnd, uint msg, IntPtr w, string text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Lire(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
}
'@
function Envoyer([IntPtr]$h,[int]$m,[long]$w=0,[long]$l=0) { return [ListesAvanceesTest]::SendMessageW($h,[uint32]$m,[IntPtr]$w,[IntPtr]$l).ToInt64() }
function Clic([IntPtr]$h) { [void](Envoyer $h 0x00F5) }
function Texte([IntPtr]$h,[int]$msg=0x000D,[int]$w=512) {
    $buffer=[Text.StringBuilder]::new(512)
    [void][ListesAvanceesTest]::Lire($h,[uint32]$msg,[IntPtr]$w,$buffer)
    return $buffer.ToString()
}
$p=Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Fenetre non disponible.' }
    $p.Refresh(); $parent=$p.MainWindowHandle
    $champ=[ListesAvanceesTest]::GetDlgItem($parent,103)
    $dropdown=[ListesAvanceesTest]::GetDlgItem($parent,104)
    $liste=[ListesAvanceesTest]::GetDlgItem($parent,106)
    $ajouter=[ListesAvanceesTest]::GetDlgItem($parent,108)
    $inserer=[ListesAvanceesTest]::GetDlgItem($parent,109)
    $modifier=[ListesAvanceesTest]::GetDlgItem($parent,110)
    $cocher=[ListesAvanceesTest]::GetDlgItem($parent,111)
    $actualiser=[ListesAvanceesTest]::GetDlgItem($parent,112)
    $message=[ListesAvanceesTest]::FindWindowExW($parent,[IntPtr]::Zero,'STATIC',[IntPtr]::Zero)
    $status=[ListesAvanceesTest]::FindWindowExW($parent,$message,'STATIC',[IntPtr]::Zero)
    if (@($parent,$champ,$dropdown,$liste,$ajouter,$inserer,$modifier,$cocher,$actualiser,$message,$status) -contains [IntPtr]::Zero) { throw 'Controle manquant.' }
    Clic $actualiser
    if ((Texte $message) -cne '0 lignes, premiere non cochee' -or (Texte $status) -cne 'Selection :  | actif : true') { throw 'Valeurs sans selection incorrectes.' }
    [void][ListesAvanceesTest]::Texte($champ,0x000C,[IntPtr]::Zero,'Alpha')
    [void](Envoyer $dropdown 0x014E 2)
    Clic $ajouter; Clic $inserer
    if ((Envoyer $liste 0x018B) -ne 2 -or (Texte $liste 0x0189 0) -cne 'Prioritaire : Alpha' -or (Texte $liste 0x0189 1) -cne 'Haute - Alpha' -or (Envoyer $liste 0x0199 0) -ne 1) { throw 'Insertion ou interpolation incorrecte.' }
    [void](Envoyer $liste 0x0186 1)
    [void][ListesAvanceesTest]::Texte($champ,0x000C,[IntPtr]::Zero,'Beta')
    Clic $modifier
    if ((Texte $liste 0x0189 1) -cne 'Haute - Beta' -or (Envoyer $liste 0x0188) -ne 1 -or (Envoyer $liste 0x0199 1) -ne 0) { throw 'Modification ou preservation de la selection incorrecte.' }
    Clic $cocher
    if ((Envoyer $liste 0x0199 1) -ne 1) { throw 'Modification de la case incorrecte.' }
    Clic $actualiser
    if ((Texte $message) -cne '2 lignes, premiere cochee' -or (Texte $status) -cne 'Selection : Haute - Beta | actif : true') { throw 'Lecture de liste incorrecte.' }
    [void](Envoyer $liste 0x0186 -1)
    Clic $cocher
    if ((Envoyer $liste 0x0199 0) -ne 1 -or (Envoyer $liste 0x0199 1) -ne 1) { throw 'Un indice invalide a modifie la liste.' }
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

param([Parameter(Mandatory = $true)][string]$Studio)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class InterfaceTest {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Texte(IntPtr hwnd, uint msg, IntPtr w, string text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode, EntryPoint="SendMessageW")] public static extern IntPtr Lire(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
}
'@
function Texte([IntPtr]$Handle) {
    $b = [Text.StringBuilder]::new(16384)
    [void][InterfaceTest]::Lire($Handle, 0x000D, [IntPtr]$b.Capacity, $b)
    return $b.ToString()
}
function Clic([IntPtr]$Handle) { [void][InterfaceTest]::SendMessageW($Handle, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) }
function Position([int]$X, [int]$Y) { return [IntPtr](($Y -shl 16) -bor $X) }
$p = Start-Process -FilePath $Studio -PassThru
try {
    if (-not $p.WaitForInputIdle(15000)) { throw 'Studio ne repond pas.' }
    $p.Refresh(); $parent = $p.MainWindowHandle
    $edit = [InterfaceTest]::GetDlgItem($parent, 100)
    $code = [InterfaceTest]::GetDlgItem($parent, 300)
    $visuel = [InterfaceTest]::GetDlgItem($parent, 301)
    $canvas = [InterfaceTest]::GetDlgItem($parent, 302)
    $types = [InterfaceTest]::GetDlgItem($parent, 303)
    $styles = [InterfaceTest]::GetDlgItem($parent, 304)
    $ajouter = [InterfaceTest]::GetDlgItem($parent, 305)
    $texte = [InterfaceTest]::GetDlgItem($parent, 307)
    $taille = [InterfaceTest]::GetDlgItem($parent, 308)
    $appliquer = [InterfaceTest]::GetDlgItem($parent, 309)
    $style = [InterfaceTest]::GetDlgItem($parent, 310)
    if (@($edit,$code,$visuel,$canvas,$types,$styles,$ajouter,$texte,$taille,$appliquer,$style) -contains [IntPtr]::Zero) { throw 'Controle de construction absent.' }
    $source = "window `"Demo`" size 500x300 light`r`n    text titre `"Ancien`" at 20, 20 color red # commentaire`r`n    button bouton `"OK`" at 20, 100`r`n        popup `"Titre`" `"Action intacte`"`r`n"
    [void][InterfaceTest]::Texte($edit, 0x000C, [IntPtr]::Zero, $source)
    Clic $visuel
    if (-not [InterfaceTest]::IsWindowVisible($canvas) -or [InterfaceTest]::IsWindowVisible($edit)) { throw 'Onglet graphique non visible.' }
    $r = [InterfaceTest+Rect]::new(); [void][InterfaceTest]::GetClientRect($canvas, [ref]$r)
    $scale = [Math]::Min(1, [Math]::Min(($r.Right - 24) / 500, ($r.Bottom - 24) / 300))
    $x = 12 + [int][Math]::Floor(22 * $scale); $y = 12 + [int][Math]::Floor(22 * $scale)
    [void][InterfaceTest]::SendMessageW($canvas, 0x0201, [IntPtr]1, (Position $x $y))
    [void][InterfaceTest]::SendMessageW($canvas, 0x0202, [IntPtr]::Zero, (Position ($x+20) ($y+10)))
    $result = Texte $edit
    if ($result -notmatch 'text titre "Ancien" at (?!20, 20)\d+, \d+ color red # commentaire' -or $result -notmatch 'popup "Titre" "Action intacte"') { throw 'Deplacement ou preservation des actions incorrect.' }
    [void][InterfaceTest]::Texte($texte, 0x000C, [IntPtr]::Zero, 'Nouveau')
    Clic $appliquer
    if ((Texte $edit) -notmatch 'text titre "Nouveau"') { throw 'Modification de texte incorrecte.' }
    [void][InterfaceTest]::SendMessageW($styles, 0x014E, [IntPtr]1, [IntPtr]::Zero)
    Clic $style
    if ((Texte $edit) -notmatch 'color white bg #256A8B.*# commentaire') { throw 'Application du style incorrecte.' }
    [void][InterfaceTest]::SendMessageW($types, 0x014E, [IntPtr]6, [IntPtr]::Zero)
    Clic $ajouter
    $result = Texte $edit
    if ($result -notmatch 'list vue_1 at 20, 20 size 260x120 color white bg #256A8B' -or $result -notmatch 'Action intacte') { throw 'Ajout ou conservation du code incorrect.' }
    if ([InterfaceTest]::SendMessageW($edit, 0x00B8, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -eq 0) { throw 'Modification non signalee.' }
    Clic $code
    if (-not [InterfaceTest]::IsWindowVisible($edit) -or [InterfaceTest]::IsWindowVisible($canvas)) { throw 'Retour au code incorrect.' }
    [void][InterfaceTest]::SendMessageW($edit, 0x00B9, [IntPtr]::Zero, [IntPtr]::Zero)
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

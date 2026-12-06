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
    $b = [Text.StringBuilder]::new(200000)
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
    $gouttiere = [InterfaceTest]::GetDlgItem($parent, 314)
    $types = [InterfaceTest]::GetDlgItem($parent, 303)
    $styles = [InterfaceTest]::GetDlgItem($parent, 304)
    $ajouter = [InterfaceTest]::GetDlgItem($parent, 305)
    $texte = [InterfaceTest]::GetDlgItem($parent, 307)
    $taille = [InterfaceTest]::GetDlgItem($parent, 308)
    $appliquer = [InterfaceTest]::GetDlgItem($parent, 309)
    $style = [InterfaceTest]::GetDlgItem($parent, 310)
    $avantPlan = [InterfaceTest]::GetDlgItem($parent, 311)
    $fond = [InterfaceTest]::GetDlgItem($parent, 312)
    $couleurs = [InterfaceTest]::GetDlgItem($parent, 313)
    if (@($edit,$code,$visuel,$canvas,$gouttiere,$types,$styles,$ajouter,$texte,$taille,$appliquer,$style,$avantPlan,$fond,$couleurs) -contains [IntPtr]::Zero) { throw 'Controle de construction absent.' }
    if (-not [InterfaceTest]::IsWindowVisible($gouttiere)) { throw 'Numeros de lignes absents.' }
    [void][InterfaceTest]::Texte($edit, 0x000C, [IntPtr]::Zero, "alpha`r`nbeta`r`nfin")
    [void][InterfaceTest]::SendMessageW($edit, 0x00B1, [IntPtr]0, [IntPtr]11)
    [void][InterfaceTest]::SendMessageW($edit, 0x0102, [IntPtr]9, [IntPtr]::Zero)
    if ((Texte $edit) -ne "    alpha`r`n    beta`r`nfin") { throw 'Indentation de la selection incorrecte.' }
    [void][InterfaceTest]::SendMessageW($edit, 0x00C7, [IntPtr]::Zero, [IntPtr]::Zero)
    if ((Texte $edit) -ne "alpha`r`nbeta`r`nfin") { throw 'Annulation de l indentation incorrecte.' }
    $source = "window `"Demo`" size 500x300 light`r`n    text titre `"Ancien`" at 20, 20 color red # commentaire`r`n    button bouton `"OK`" at 20, 100`r`n        popup `"Titre`" `"Action intacte`"`r`n"
    [void][InterfaceTest]::Texte($edit, 0x000C, [IntPtr]::Zero, $source)
    Clic $visuel
    if (-not [InterfaceTest]::IsWindowVisible($canvas) -or [InterfaceTest]::IsWindowVisible($edit) -or [InterfaceTest]::IsWindowVisible($gouttiere)) { throw 'Onglet graphique non visible.' }
    $r = [InterfaceTest+Rect]::new(); [void][InterfaceTest]::GetClientRect($canvas, [ref]$r)
    $scale = [Math]::Min(1.0, [Math]::Min(($r.Right - 24) / 500.0, ($r.Bottom - 24) / 300.0))
    $x = 12 + [int][Math]::Floor(22 * $scale); $y = 12 + [int][Math]::Floor(22 * $scale)
    [void][InterfaceTest]::SendMessageW($canvas, 0x0201, [IntPtr]1, (Position $x $y))
    [void][InterfaceTest]::SendMessageW($canvas, 0x0202, [IntPtr]::Zero, (Position ($x+20) ($y+10)))
    $result = Texte $edit
    if ($result -notmatch 'text titre "Ancien" at (?!20, 20)\d+, \d+ color red # commentaire' -or $result -notmatch 'popup "Titre" "Action intacte"') { throw "Deplacement ou preservation des actions incorrect. Canvas: $($r.Right)x$($r.Bottom), scale=$scale, point=$x,$y. Source: $result" }
    [void][InterfaceTest]::Texte($texte, 0x000C, [IntPtr]::Zero, 'Nouveau')
    Clic $appliquer
    if ((Texte $edit) -notmatch 'text titre "Nouveau"') { throw 'Modification de texte incorrecte.' }
    [void][InterfaceTest]::SendMessageW($styles, 0x014E, [IntPtr]1, [IntPtr]::Zero)
    Clic $style
    if ((Texte $edit) -notmatch 'color white bg #256A8B.*# commentaire') { throw 'Application du style incorrecte.' }
    [void][InterfaceTest]::Texte($avantPlan, 0x000C, [IntPtr]::Zero, '#FF0000')
    [void][InterfaceTest]::Texte($fond, 0x000C, [IntPtr]::Zero, '#102030')
    Clic $couleurs
    if ((Texte $edit) -notmatch 'font "Segoe UI".*color #FF0000 bg #102030.*# commentaire') { throw 'Modification de couleurs incorrecte.' }
    [void][InterfaceTest]::SendMessageW($types, 0x014E, [IntPtr]6, [IntPtr]::Zero)
    Clic $ajouter
    $result = Texte $edit
    if ($result -notmatch 'list vue_1 at 20, 20 size 260x120 color white bg #256A8B' -or $result -notmatch 'Action intacte') { throw 'Ajout ou conservation du code incorrect.' }
    if ([InterfaceTest]::SendMessageW($edit, 0x00B8, [IntPtr]::Zero, [IntPtr]::Zero).ToInt64() -eq 0) { throw 'Modification non signalee.' }
    [void][InterfaceTest]::SendMessageW($canvas, 0x0201, [IntPtr]1, (Position 2 2))
    [void][InterfaceTest]::SendMessageW($canvas, 0x0202, [IntPtr]::Zero, (Position 2 2))
    [void][InterfaceTest]::Texte($texte, 0x000C, [IntPtr]::Zero, 'Ma fenetre')
    [void][InterfaceTest]::Texte($taille, 0x000C, [IntPtr]::Zero, '640x480')
    Clic $appliquer
    if ((Texte $edit) -notmatch 'window "Ma fenetre" size 640x480 light') { throw 'Modification de la fenetre incorrecte.' }
    [void][InterfaceTest]::SendMessageW($types, 0x014E, [IntPtr]9, [IntPtr]::Zero)
    Clic $ajouter
    if ((Texte $edit) -notmatch 'status "Pret" at bottom') { throw 'Ajout de barre d etat incorrect.' }
    Clic $code
    if (-not [InterfaceTest]::IsWindowVisible($edit) -or [InterfaceTest]::IsWindowVisible($canvas)) { throw 'Retour au code incorrect.' }
    $grand = "window `"Grand`" size 500x300 light`r`n" + ("    # ligne de remplissage pour tester le document long`r`n" * 1200)
    [void][InterfaceTest]::Texte($edit, 0x000C, [IntPtr]::Zero, $grand)
    Clic $visuel
    [void][InterfaceTest]::SendMessageW($types, 0x014E, [IntPtr]0, [IntPtr]::Zero)
    Clic $ajouter
    $result = Texte $edit
    if ($result.Length -lt $grand.Length -or $result -notmatch 'text vue_1 "Texte"') { throw 'Un document long a ete tronque ou le controle est absent.' }
    [void][InterfaceTest]::SendMessageW($edit, 0x00B9, [IntPtr]::Zero, [IntPtr]::Zero)
} finally {
    if (-not $p.HasExited) { [void]$p.CloseMainWindow(); if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() } }
}

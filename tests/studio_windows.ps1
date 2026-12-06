param([Parameter(Mandatory = $true)][string]$Studio)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class StudioTest {
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr LoadLibraryExW(string file, IntPtr reserved, uint flags);
    [DllImport("kernel32.dll", SetLastError=true)] public static extern IntPtr FindResourceW(IntPtr module, IntPtr name, IntPtr type);
    [DllImport("kernel32.dll")] public static extern bool FreeLibrary(IntPtr module);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, IntPtr title);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hwnd, uint msg, IntPtr w, StringBuilder text);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr parent, int id);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint msg, IntPtr w, IntPtr l);
}
'@
$module = [StudioTest]::LoadLibraryExW($Studio, [IntPtr]::Zero, 2)
if ($module -eq [IntPtr]::Zero) { throw 'Chargement des ressources impossible.' }
try {
    if ([StudioTest]::FindResourceW($module, [IntPtr]1, [IntPtr]14) -eq [IntPtr]::Zero) { throw 'RT_GROUP_ICON absent.' }
    if ([StudioTest]::FindResourceW($module, [IntPtr]1, [IntPtr]3) -eq [IntPtr]::Zero) { throw 'RT_ICON absent.' }
} finally { [void][StudioTest]::FreeLibrary($module) }

function Lire-Editeur([IntPtr]$Parent) {
    $edit = [StudioTest]::FindWindowExW($Parent, [IntPtr]::Zero, 'EDIT', [IntPtr]::Zero)
    if ($edit -eq [IntPtr]::Zero) { throw 'Editeur absent.' }
    $buffer = [Text.StringBuilder]::new(4096)
    [void][StudioTest]::SendMessageW($edit, 0x000D, [IntPtr]$buffer.Capacity, $buffer)
    $buffer.ToString()
}
function Lancer-Studio([string]$Argument, [string]$Attendu, [bool]$Reparer) {
    $parameters = @{ FilePath = $Studio; PassThru = $true }
    if ($null -ne $Argument) { $parameters.ArgumentList = @('"' + $Argument + '"') }
    $p = Start-Process @parameters
    try {
        if (-not $p.WaitForInputIdle(15000)) { throw 'Studio ne repond pas.' }
        $p.Refresh()
        if ($p.HasExited -or $p.MainWindowHandle -eq [IntPtr]::Zero) { throw 'Fenetre Studio absente.' }
        $text = Lire-Editeur $p.MainWindowHandle
        if ($text -cne $Attendu) { throw "Contenu inattendu : [$text]" }
        if ($Reparer) {
            Remove-Item -LiteralPath 'HKCU:\Software\Classes\.vx' -Recurse -Force
            $button = [StudioTest]::GetDlgItem($p.MainWindowHandle, 210)
            if ($button -eq [IntPtr]::Zero) { throw 'Bouton association absent.' }
            [void][StudioTest]::PostMessageW($button, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
            $deadline = [DateTime]::UtcNow.AddSeconds(10)
            do {
                Start-Sleep -Milliseconds 100
                $key = Get-Item -LiteralPath 'HKCU:\Software\Classes\.vx' -ErrorAction SilentlyContinue
                $value = if ($key) { $key.GetValue('') } else { '' }
            } while ($value -ne 'Vex.SourceFile' -and [DateTime]::UtcNow -lt $deadline)
            if ($value -ne 'Vex.SourceFile') { throw "Reparation de l’association impossible." }
            $dialog = [StudioTest]::FindWindowExW($p.MainWindowHandle, [IntPtr]::Zero, '#32770', [IntPtr]::Zero)
            if ($dialog -ne [IntPtr]::Zero) { [void][StudioTest]::PostMessageW($dialog, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) }
        }
    } finally {
        if (-not $p.HasExited) {
            [void]$p.CloseMainWindow()
            if (-not $p.WaitForExit(3000)) { $p.Kill(); $p.WaitForExit() }
        }
    }
}
$dir = Join-Path ([IO.Path]::GetTempPath()) ('vex test ' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $dir | Out-Null
try {
    $file = Join-Path $dir 'élève.vx'
    [IO.File]::WriteAllText($file, "window `"École`" size 400x200 light`n", [Text.UTF8Encoding]::new($false))
    Lancer-Studio $file "window `"École`" size 400x200 light`r`n" $true
    Lancer-Studio (Join-Path $dir 'absent.vx') '' $false
    Lancer-Studio $null '' $false
    Lancer-Studio '' '' $false
    $command = (Get-Item -LiteralPath 'HKCU:\Software\Classes\Vex.SourceFile\shell\open\command').GetValue('')
    if ($command -cne ('"{0}" "%1"' -f $Studio)) { throw "Commande d'association incorrecte : $command" }
    $icon = (Get-Item -LiteralPath 'HKCU:\Software\Classes\Vex.SourceFile\DefaultIcon').GetValue('')
    if ($icon -cne ('"{0}",0' -f $Studio)) { throw "Icone d'association incorrecte : $icon" }
} finally { Remove-Item -LiteralPath $dir -Recurse -Force }

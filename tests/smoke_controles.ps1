param([Parameter(Mandatory = $true)][string]$Executable)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class VexWin32 {
    [DllImport("user32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
    public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string cls, IntPtr text);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    public static extern int GetWindowText(IntPtr hwnd, StringBuilder text, int max);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    public static extern IntPtr SendMessage(IntPtr hwnd, uint message, IntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll", EntryPoint="SendMessageW", CharSet=CharSet.Unicode)]
    public static extern IntPtr SendMessageText(IntPtr hwnd, uint message, IntPtr wparam, StringBuilder lparam);
    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")]
    public static extern bool IsWindowEnabled(IntPtr hwnd);
}
'@
function Texte([IntPtr]$Handle) {
    $buffer = New-Object System.Text.StringBuilder 512
    [void][VexWin32]::SendMessageText($Handle, 0x000D, [IntPtr]$buffer.Capacity, $buffer)
    return $buffer.ToString()
}
function Controle([IntPtr]$Parent, [string]$Classe, [string]$Titre) {
    $handle = [IntPtr]::Zero
    $textes = @()
    while ($true) {
        $handle = [VexWin32]::FindWindowEx($Parent, $handle, $Classe, [IntPtr]::Zero)
        if ($handle -eq [IntPtr]::Zero) { throw "Controle introuvable : $Classe / $Titre ; textes observes : $($textes -join ' | ')" }
        $texteObserve = Texte $handle
        $textes += "[$texteObserve]"
        if ($texteObserve -ceq $Titre) { return $handle }
    }
}
$process = Start-Process -FilePath (Resolve-Path -LiteralPath $Executable).ProviderPath -PassThru
try {
    if (-not $process.WaitForInputIdle(15000)) { throw 'Application non disponible.' }
    $process.Refresh()
    if ($process.HasExited -or $process.MainWindowHandle -eq [IntPtr]::Zero) { throw 'Fenetre principale introuvable.' }
    $parent = $process.MainWindowHandle
    $inputControl = Controle $parent 'EDIT' 'Claire'
    $message = Controle $parent 'STATIC' 'En attente'
    $button = Controle $parent 'BUTTON' 'Mettre a jour'
    $reset = Controle $parent 'BUTTON' 'Reinitialiser'
    $status = Controle $parent 'STATIC' 'Pret'
    [void][VexWin32]::SendMessage($button, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
    if ((Texte $message) -cne 'Bonjour Claire') { throw 'Le texte nomme ne correspond pas.' }
    if ((Texte $button) -cne 'Modifie') { throw 'Le bouton ne correspond pas.' }
    if ((Texte $inputControl) -cne 'Nouveau') { throw 'Le champ ne correspond pas.' }
    if ((Texte $status) -cne 'Termine') { throw 'Le statut ne correspond pas.' }
    if ([VexWin32]::IsWindowVisible($inputControl) -or [VexWin32]::IsWindowVisible($status)) { throw 'Les controles devraient etre masques.' }
    if ([VexWin32]::IsWindowEnabled($button)) { throw 'Le bouton devrait etre desactive.' }
    [void][VexWin32]::SendMessage($reset, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
    if (-not [VexWin32]::IsWindowVisible($inputControl) -or -not [VexWin32]::IsWindowVisible($status)) { throw 'Les controles devraient etre visibles.' }
    if (-not [VexWin32]::IsWindowEnabled($button) -or (Texte $button) -cne 'Mettre a jour') { throw 'Le bouton devrait etre reactive.' }
    Write-Host 'Les controles dynamiques ont ete verifies.'
} finally {
    if (-not $process.HasExited) {
        [void]$process.CloseMainWindow()
        if (-not $process.WaitForExit(3000)) { $process.Kill(); $process.WaitForExit() }
    }
}

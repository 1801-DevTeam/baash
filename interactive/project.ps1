# SPDX-License-Identifier: GPL-3.0-or-later
# Dot-source once, then call this function from a PSReadLine key handler.
function Invoke-BaashProject {
    $exe = if ($env:BAASH_BIN) { $env:BAASH_BIN } else { 'baash' }
    $mode = if ($env:BAASH_WIDGET_PRIVATE -and $env:BAASH_WIDGET_PRIVATE -ne '0') {
        '--widget-private'
    } else { '--widget' }
    try {
        $raw = & $exe $mode powershell
        if ($LASTEXITCODE -ne 0 -or $raw -isnot [string] -or !$raw.EndsWith("end`0")) { return }
        $items = $raw.Substring(0, $raw.Length-1).Split([char]0)
        if ($items.Count -lt 4 -or $items.Count % 2 -or
            $items[0] -cne 'baash-widget-1-powershell' -or $items[-1] -cne 'end') { return }
        [Console]::WriteLine()
        for ($i=1; $i -lt $items.Count-1; $i+=2) {
            if (!$items[$i] -or !$items[$i+1]) { return }
            [Console]::WriteLine(('{0,3}  {1}   {2}' -f (($i+1)/2),$items[$i],$items[$i+1]))
        }
        [Console]::Write('Insert number, or Enter to cancel: ')
        $choice = ''
        while ($true) {
            $key = [Console]::ReadKey($true)
            if ($key.Key -eq 'Escape' -or $key.KeyChar -eq [char]7) { return }
            if ($key.Key -eq 'Enter') { break }
            if ($key.Key -eq 'Backspace' -and $choice.Length) {
                $choice = $choice.Substring(0,$choice.Length-1)
                [Console]::Write("`b `b")
            } elseif ($choice.Length -lt 3 -and $key.KeyChar -cmatch '^[0-9]$') {
                $choice += $key.KeyChar
                [Console]::Write($key.KeyChar)
            }
        }
        if ($choice -notmatch '^[1-9][0-9]{0,2}$') { return }
        $index = 2 * [int]$choice - 1
        if ($index -ge $items.Count-1) { return }
        $line = $null
        $pos = 0
        [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line,[ref]$pos)
        [Microsoft.PowerShell.PSConsoleReadLine]::Replace(0,$line.Length,$items[$index])
        [Microsoft.PowerShell.PSConsoleReadLine]::SetCursorPosition($items[$index].Length)
    } finally {
        [Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()
    }
}

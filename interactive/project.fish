# SPDX-License-Identifier: GPL-3.0-or-later
# Source, then bind a free key to baash_project.
function baash_project
    set -l exe baash
    if set -q BAASH_BIN; and test -n "$BAASH_BIN"
        set exe "$BAASH_BIN"
    end
    set -l mode --widget
    if status is-interactive; and set -q fish_private_mode
        set mode --widget-private
    else if set -q BAASH_WIDGET_PRIVATE; and test "$BAASH_WIDGET_PRIVATE" != 0
        set mode --widget-private
    end
    set -l items (command "$exe" "$mode" fish | string split0)
    set -l n (count $items)
    if test $n -lt 4; or test (math $n % 2) != 0; or test "$items[1]" != baash-widget-1-fish; or test "$items[-1]" != end
        printf '\nNo compatible project choices available.\n' >&2
        commandline -f repaint
        return
    end
    printf '\n' >&2
    for i in (seq 2 2 (math $n - 2))
        set -l j (math $i + 1)
        if test -z "$items[$i]"; or test -z "$items[$j]"
            commandline -f repaint
            return
        end
        printf '%3d  %s   %s\n' (math $i / 2) "$items[$i]" "$items[$j]" >&2
    end
    set -l choice
    if read --prompt-str 'Insert number, or Enter to cancel: ' choice
        if string match -qr '^[1-9][0-9]{0,2}$' -- "$choice"
            set -l index (math $choice x 2)
            if test $index -lt $n
                commandline --replace -- "$items[$index]"
                commandline --cursor (string length -- "$items[$index]")
            end
        end
    end
    commandline -f repaint
end

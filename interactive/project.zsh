# SPDX-License-Identifier: GPL-3.0-or-later
# Source once in Zsh, then choose a free key with bindkey.
baash_project() {
    emulate -L zsh
    local -a entries
    local item key choice='' mode=--widget
    local -i i index
    [[ ${BAASH_WIDGET_PRIVATE:-0} == 0 ]] || mode=--widget-private
    while IFS= read -r -d '' item; do
        entries+=("$item")
    done < <(command "${BAASH_BIN:-baash}" "$mode" zsh)
    if (( ${#entries} < 4 || ${#entries} % 2 )) ||
        [[ ${entries[1]} != baash-widget-1-zsh || ${entries[-1]} != end ]]; then
        zle -M 'No compatible project choices available.'
        return 0
    fi
    for ((i=2; i<${#entries}; i+=2)); do
        [[ -n ${entries[i]} && -n ${entries[i+1]} ]] || return 0
    done
    {
        print -u2
        for ((i=2; i<${#entries}; i+=2)); do
            printf '%3d  %s   %s\n' "$((i/2))" "${entries[i]}" "${entries[i+1]}" >&2
        done
        print -nu2 'Insert number, or Enter to cancel: '
        while true; do
            read -k 1 key || return 0
            case $key in
                $'\r'|$'\n') break ;;
                $'\e'|$'\x07') return 0 ;;
                $'\x7f'|$'\b') if [[ -n $choice ]]; then choice=${choice%?}; printf '\b \b' >&2; fi ;;
                [0-9]) if ((${#choice}<3)); then choice+=$key; printf '%s' "$key" >&2; fi ;;
            esac
        done
        [[ $choice == [1-9]* ]] || return 0
        index=$((2*choice))
        (( index < ${#entries} )) || return 0
        BUFFER=${entries[index]}
        CURSOR=${#BUFFER}
    } always {
        zle -I
    }
}
zle -N baash_project

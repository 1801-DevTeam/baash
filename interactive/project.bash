# SPDX-License-Identifier: GPL-3.0-or-later
# Source this file in interactive Bash 4.4+. Bind only if you want the key.
baash_project() {
    local -a entries
    local i choice index mode=--widget
    [[ ${BAASH_WIDGET_PRIVATE:-0} == 0 ]] || mode=--widget-private
    mapfile -d '' -t entries < <(command "${BAASH_BIN:-baash}" "$mode" bash)
    if (( ${#entries[@]} < 4 || ${#entries[@]} % 2 )) ||
        [[ ${entries[0]} != baash-widget-1-bash || ${entries[-1]} != end ]]; then
        printf '\nNo compatible project choices available.\n' >&2
        return 0
    fi
    entries=("${entries[@]:1:${#entries[@]}-2}")
    for ((i=0; i<${#entries[@]}; i++)); do
        [[ -n ${entries[i]} ]] || return 0
    done
    printf '\n' >&2
    for ((i=0; i+1<${#entries[@]}; i+=2)); do
        printf '%3d  %s   %s\n' "$((i/2+1))" "${entries[i]}" "${entries[i+1]}" >&2
    done
    # bind -x already owns a Readline session. Do not start nested Readline.
    local key
    choice=''
    printf 'Insert number, or Enter to cancel: ' >&2
    while true; do
        IFS= read -rsn1 key || return 0
        case $key in
            ''|$'\r') break ;;
            $'\e'|$'\x07') return 0 ;;
            $'\x7f'|$'\b') if [[ -n $choice ]]; then choice=${choice%?}; printf '\b \b' >&2; fi ;;
            [0-9]) if ((${#choice}<3)); then choice+=$key; printf '%s' "$key" >&2; fi ;;
        esac
    done
    printf '\n' >&2
    [[ $choice =~ ^[1-9][0-9]{0,2}$ ]] || return 0
    index=$(( (choice - 1) * 2 ))
    ((index < ${#entries[@]})) || return 0
    READLINE_LINE=${entries[index]}
    local LC_ALL=C
    READLINE_POINT=${#READLINE_LINE}
}

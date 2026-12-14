" SPDX-License-Identifier: GPL-3.0-or-later
" Only explicit commands invoke the compiler. Never execute the script.
function! s:compiler(mode) abort
    let path = expand('%:p')
    if &modified || !filereadable(path) || readfile(path) !=# getline(1, '$')
        throw 'BAASH requires a saved, unchanged file'
    endif
    let exe = get(g:, 'baash_executable', 'baash')
    let cmd = shellescape(exe) . ' --script --json ' . a:mode . ' ' . shellescape(path)
    let lines = systemlist(cmd . ' 2>&1')
    if v:shell_error
        if empty(lines) || lines[0] !~# '^{'
            throw 'Cannot run BAASH Script. Check g:baash_executable'
        endif
        let err = json_decode(lines[0])
        let source = get(getline(err.span.line, err.span.line), 0, '')
        let byte = strlen(strcharpart(source, 0, err.span.column - 1)) + 1
        let item = {'filename': err.file, 'lnum': err.span.line, 'col': byte,
                    \ 'text': err.code . ' ' . err.message . ' ' . err.fix, 'type': 'E'}
        call setloclist(0, [item], 'r')
        echo item.text
        return v:null
    endif
    call setloclist(0, [], 'r')
    return lines
endfunction

function! baash#check() abort
    if s:compiler('check') isnot v:null
        echo 'BAASH check passed'
    endif
endfunction

function! baash#format() abort
    let lines = s:compiler('fmt')
    if lines is v:null || lines ==# getline(1, '$') | return | endif
    if empty(lines) | let lines = [''] | endif
    let view = winsaveview()
    try
        if setline(1, lines) | throw 'BAASH could not update this buffer' | endif
        if line('$') > len(lines)
            undojoin
            call deletebufline('%', len(lines) + 1, '$')
        endif
    finally
        call winrestview(view)
    endtry
endfunction

let s:help = {
    \ 'let': 'let name = value    Bind an immutable value.',
    \ 'var': 'var name = value    Bind a mutable local.',
    \ 'defer': 'defer call(...)    Run at block exit in reverse order.',
    \ 'cmd': 'cmd(program, ...args)    Build an inert pipeline stage.',
    \ 'run': 'run(spec)    Run a pipeline with inherited output and check status.',
    \ 'capture': 'capture(spec)    Capture stdout and stderr separately as Bytes.',
    \ 'parallel_map': 'parallel_map(items, limit: 2, do: fn)    Keep input order.',
    \ 'files': 'files(path)    Stream file records with name, path and size.',
    \ 'where': 'where(predicate)    Keep rows where the predicate is true.',
    \ 'map': 'map(expression)    Transform one row at a time.',
    \ 'take': 'take(n)    Read at most n rows.',
    \ 'collect': 'collect(rows)    Consume a stream into a list.',
    \ 'sort_by': 'sort_by(key)    Materialize rows and order by key.',
    \ 'select': 'select("name", ...)    Project named fields.',
    \ 'read_text': 'read_text(path)    Read UTF-8 text up to 64 MiB.',
    \ 'json.decode': 'json.decode(text, as: Type)    Validate external JSON.',
    \ 'json.lines.decode': 'json.lines.decode(text, as: Row)    Stream JSON Lines.',
    \ 'json.write': 'json.write(value)    Emit one JSON value.',
    \ 'csv.decode': 'csv.decode(text, as: Row)    Read a header and typed rows.',
    \ 'http.get': 'http.get(url, timeout: 2s, max_bytes: 1MiB)    Explicit GET.',
    \ 'print': 'print(value)    Write one scalar and a newline.',
    \ 'assert_eq': 'assert_eq(actual, expected)    Compare two values.',
    \ }
function! baash#hover() abort
    let before = strpart(getline('.'), 0, col('.') - 1)
    let after = strpart(getline('.'), col('.') - 1)
    let name = matchstr(before, '[a-zA-Z0-9_.]*$') . matchstr(after, '^[a-zA-Z0-9_.]*')
    let msg = get(s:help, name, 'No built-in help for ' . name)
    if exists('*popup_atcursor') && has('ttyin')
        call popup_atcursor(msg, {'moved': 'any', 'maxwidth': 72})
    else
        echo msg
    endif
    return msg
endfunction

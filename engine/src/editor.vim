" SPDX-License-Identifier: GPL-3.0-or-later
" A scratch buffer, never a request to execute its contents.
set nomodeline noswapfile noundofile nobackup nowritebackup noautoindent
set shiftwidth=2 expandtab showmatch nowrapscan wrap mouse= laststatus=2
set statusline=\ Draft\ \ F2\ return\ \ F3\ cancel\ \ F4\ mark\ \ F5\ indent\ \ F6\ mouse%=%l:%c
let s:lines = {}
function! s:mark() range
  for n in range(a:firstline, a:lastline)
    if has_key(s:lines, n)
      call matchdelete(remove(s:lines, n))
    elseif len(s:lines) < 64
      let s:lines[n] = matchaddpos('Visual', [[n]])
    endif
  endfor
endfunction
function! s:indent()
  if empty(s:lines)
    echo 'Mark lines with F4 first'
    return
  endif
  let first = 1
  for n in sort(keys(s:lines), 'n')
    if n <= line('$')
      if !first | undojoin | endif
      call setline(str2nr(n), '  ' . getline(str2nr(n)))
      let first = 0
    endif
    call matchdelete(s:lines[n])
  endfor
  let s:lines = {}
endfunction
function! s:accept()
  if bufnr('%') != 1
    echoerr 'Return to the original draft first'
    return
  endif
  if writefile(getline(1, '$'), s:output) == 0
    qall!
  endif
endfunction
setlocal buftype=nofile
let s:output = $BAASH_EDIT_RESULT
command! BaashAccept call <SID>accept()
command! BaashCancel cquit 3
command! -range BaashMark <line1>,<line2>call <SID>mark()
command! BaashIndent call <SID>indent()
nnoremap <F2> :BaashAccept<CR>
nnoremap <F3> :BaashCancel<CR>
nnoremap <F4> :BaashMark<CR>
xnoremap <F4> :BaashMark<CR>
nnoremap <F5> :BaashIndent<CR>
nnoremap <F6> :let &mouse = empty(&mouse) ? 'a' : ''<CR>
inoremap <F2> <Esc>:BaashAccept<CR>
inoremap <F3> <Esc>:BaashCancel<CR>

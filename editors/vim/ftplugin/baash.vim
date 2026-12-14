" SPDX-License-Identifier: GPL-3.0-or-later
if exists('b:did_ftplugin') | finish | endif
let b:did_ftplugin = 1
command! -buffer BaashCheck call baash#check()
command! -buffer BaashFormat call baash#format()
command! -buffer BaashHover call baash#hover()
let b:undo_ftplugin = 'delcommand -buffer BaashCheck | delcommand -buffer BaashFormat | delcommand -buffer BaashHover'

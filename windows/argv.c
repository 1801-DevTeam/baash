/* SPDX-License-Identifier: GPL-3.0-or-later
   The MSYS startup parser has POSIX glob and quoting rules. For the
   Windows launcher only, consume the original Windows argument vector. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include <stdlib.h>
#include <string.h>

void baash_windows_args(int *argc, char ***argv) {
    if (*argc < 2 || strcmp((*argv)[1], "--baash-windows-entry") != 0)
        return;
    int count;
    WCHAR **wide = CommandLineToArgvW(GetCommandLineW(), &count);
    if (!wide || count < 2 || lstrcmpW(wide[1], L"--baash-windows-entry"))
        exit(126);
    char **args = calloc(count, sizeof(*args));
    if (!args) exit(126);
    args[0] = (*argv)[0];
    for (int i = 2; i < count; ++i) {
        int n = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide[i], -1, NULL, 0, NULL, NULL);
        if (!n || !(args[i-1] = malloc(n)) ||
            !WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide[i], -1, args[i-1], n, NULL, NULL))
            exit(126);
    }
    LocalFree(wide);
    *argv = args;
    *argc = count-1;
}

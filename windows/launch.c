/* SPDX-License-Identifier: GPL-3.0-or-later
   Native console entry. Use only kernel32 so the MSYS SDK builds both
   executables and another installation's DLL search path is irrelevant. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#define CAP 32768
static WCHAR exe[CAP], path[CAP], line[CAP], value[CAP];
static STARTUPINFOW startup;
static PROCESS_INFORMATION child;

static void fail(void) {
    static const char message[] =
        "BAASH could not start. Extract the entire Windows archive together.\r\n";
    DWORD bytes;
    WriteFile(GetStdHandle(STD_ERROR_HANDLE), message, sizeof(message)-1, &bytes, NULL);
    ExitProcess(126);
}
static BOOL WINAPI control(DWORD signal) {
    /* The console delivers these to the foreground shell as well. */
    return signal == CTRL_C_EVENT || signal == CTRL_BREAK_EVENT;
}
static void append(WCHAR *dst, const WCHAR *text) {
    if (lstrlenW(dst) + lstrlenW(text) >= CAP) fail();
    lstrcatW(dst, text);
}
static void fallback(const WCHAR *name, const WCHAR *text) {
    if (!GetEnvironmentVariableW(name, NULL, 0) &&
        !SetEnvironmentVariableW(name, text)) fail();
}
void start(void) {
    DWORD n = GetModuleFileNameW(NULL, exe, CAP);
    if (!n || n >= CAP) fail();
    while (n && exe[n-1] != L'\\') n--;
    exe[n] = 0;
    append(exe, L"usr\\bin");
    append(path, exe);
    append(exe, L"\\baash.exe");
    n = GetEnvironmentVariableW(L"PATH", value, CAP);
    if (n >= CAP) fail();
    if (n) {
        append(path, L";");
        append(path, value);
    }
    if (!SetEnvironmentVariableW(L"PATH", path)) fail();
    n = GetEnvironmentVariableW(L"USERPROFILE", value, CAP);
    if (n && n < CAP) fallback(L"HOME", value);
    fallback(L"MSYSTEM", L"MSYS");
    fallback(L"MSYS", L"noglob winsymlinks:sys");
    fallback(L"TERM", L"xterm-256color");
    fallback(L"LANG", L"C.UTF-8");
    /* Replace argv[0] only. Do not pass commands through cmd or re-quote
       the tail. Preserve the caller's cwd, stream handles and exit status. */
    WCHAR *tail = GetCommandLineW();
    BOOL quoted = FALSE;
    while (*tail) {
        if (*tail == L'"') quoted = !quoted;
        if (!quoted && (*tail == L' ' || *tail == L'\t')) break;
        tail++;
    }
    append(line, L"/usr/bin/baash --baash-windows-entry");
    append(line, tail);
    startup.cb = sizeof(startup);
    if (!SetConsoleCtrlHandler(control, TRUE) ||
        !CreateProcessW(exe, line, NULL, NULL, TRUE, 0, NULL, NULL, &startup, &child)) fail();
    CloseHandle(child.hThread);
    DWORD code;
    if (WaitForSingleObject(child.hProcess, INFINITE) != WAIT_OBJECT_0 ||
        !GetExitCodeProcess(child.hProcess, &code)) fail();
    CloseHandle(child.hProcess);
    ExitProcess(code);
}

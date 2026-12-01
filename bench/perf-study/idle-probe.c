// Task Scheduler starts this GUI-subsystem program on the interactive desktop.
// It creates no console or window. Only an eligible gate starts the trial.
#include <windows.h>
#include <shellapi.h>
#include <stdio.h>
#include <wchar.h>

static unsigned long long utc_ms(void) {
    FILETIME stamp;
    ULARGE_INTEGER ticks;
    GetSystemTimeAsFileTime(&stamp);
    ticks.LowPart = stamp.dwLowDateTime;
    ticks.HighPart = stamp.dwHighDateTime;
    return (ticks.QuadPart - 116444736000000000ULL) / 10000;
}

static BOOL default_input_desktop(void) {
    HDESK desktop = OpenInputDesktop(0, FALSE, DESKTOP_READOBJECTS);
    if (!desktop) return FALSE;
    wchar_t name[32];
    DWORD size;
    BOOL ok = GetUserObjectInformationW(desktop, UOI_NAME, name, sizeof(name), &size)
        && !wcscmp(name, L"Default");
    CloseDesktop(desktop);
    return ok;
}

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE previous, PWSTR command, int show) {
    (void)instance; (void)previous; (void)command; (void)show;
    int argc;
    wchar_t **args = CommandLineToArgvW(GetCommandLineW(), &argc);
    if (!args || argc != 3 || (wcscmp(args[1], L"night-trial.ps1") && wcscmp(args[1], L"trial-fair.ps1"))) return 21;
    const wchar_t *mode = args[2];
    size_t length = wcslen(mode);
    if (!length || length > 64 || wcsspn(mode,L"abcdefghijklmnopqrstuvwxyz0123456789-") != length) return 21;
    if (!default_input_desktop() || GetSystemMetrics(SM_REMOTESESSION)) return 21;
    SYSTEMTIME now;
    GetSystemTime(&now);
    if (now.wYear != 2026 || now.wMonth != 12 || now.wDay != 1 || now.wHour > 7 ||
        (now.wHour == 7 && now.wMinute >= 40) || GetFileAttributesW(L"finish-now.txt") != INVALID_FILE_ATTRIBUTES) return 21;
    LASTINPUTINFO first = {sizeof(first),0}, final = {sizeof(final),0};
    unsigned long long start = utc_ms();
    if (!GetLastInputInfo(&first)) return 21;
    Sleep(200);
    if (!GetLastInputInfo(&final)) return 21;
    DWORD age = GetTickCount() - final.dwTime;
    unsigned long long end = utc_ms();
    DWORD required = GetFileAttributesW(L"input-pause.txt") != INVALID_FILE_ATTRIBUTES ? 1800000 : 300000;
    BOOL changed = first.dwTime != final.dwTime;
    BOOL eligible = !changed && age >= required;
    wchar_t path[96];
    swprintf(path,96,L"idle-%ls.json",mode);
    FILE *file = _wfopen(path,L"wb");
    if (!file) return 21;
    fprintf(file,"{\"probe\":\"windowless\",\"start_utc_ms\":%llu,\"end_utc_ms\":%llu,\"last_input_utc_ms\":%llu,\"first_tick\":%lu,\"last_tick\":%lu,\"idle_ms\":%lu,\"required_ms\":%lu,\"input_during_probe\":%s,\"eligible\":%s}\n",
            start,end,end-age,first.dwTime,final.dwTime,age,required,changed?"true":"false",eligible?"true":"false");
    if (fclose(file)) return 21;
    if (!eligible) {
        file = fopen("input-pause.txt","w");
        if (!file) return 21;
        fputs("Input gate refused. Require 30 minutes idle.\n",file);
        return fclose(file) ? 21 : 20;
    }
    wchar_t system[MAX_PATH], executable[2*MAX_PATH], line[3*MAX_PATH];
    if (!GetSystemDirectoryW(system,MAX_PATH)) return 21;
    swprintf(executable,2*MAX_PATH,L"%ls\\WindowsPowerShell\\v1.0\\powershell.exe",system);
    swprintf(line,3*MAX_PATH,L"\"%ls\" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File %ls -Mode %ls",executable,args[1],mode);
    STARTUPINFOW startup = {0}; startup.cb = sizeof(startup);
    PROCESS_INFORMATION process = {0};
    if (!CreateProcessW(executable,line,NULL,NULL,FALSE,CREATE_NO_WINDOW,NULL,NULL,&startup,&process)) return 21;
    CloseHandle(process.hThread);
    DWORD code = 21;
    if (WaitForSingleObject(process.hProcess,INFINITE) == WAIT_OBJECT_0) GetExitCodeProcess(process.hProcess,&code);
    CloseHandle(process.hProcess);
    return (int)code;
}

// Quitter • essai natif sur un bureau Windows privé sans basculement
// Date : 29/12/2026
#include <cstdio>
#include <string>
#include <windows.h>
int wmain(int argc, wchar_t **argv) {
  if (argc != 2)
    return 90;
  auto name =
      std::wstring(L"QuitterTest_") + std::to_wstring(GetCurrentProcessId());
  HDESK desktop =
      CreateDesktopW(name.c_str(), nullptr, nullptr, 0, GENERIC_ALL, nullptr);
  if (!desktop) {
    printf("Desktop %lu\n", GetLastError());
    return 91;
  }
  STARTUPINFOW si{};
  si.cb = sizeof(si);
  si.dwFlags = STARTF_USESTDHANDLES;
  si.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
  si.hStdError = GetStdHandle(STD_ERROR_HANDLE);
  si.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
  si.lpDesktop = name.data();
  PROCESS_INFORMATION pi{};
  auto cmd = std::wstring(L"\"") + argv[1] + L"\" --test --isolated";
  DWORD code = 92;
  if (CreateProcessW(argv[1], cmd.data(), nullptr, nullptr, TRUE, 0, nullptr,
                     nullptr, &si, &pi)) {
    CloseHandle(pi.hThread);
    if (WaitForSingleObject(pi.hProcess, 120000) == WAIT_OBJECT_0) {
      GetExitCodeProcess(pi.hProcess, &code);
      FILETIME created, exit, kernel, user;
      if (GetProcessTimes(pi.hProcess, &created, &exit, &kernel, &user)) {
        auto n = [](FILETIME t) {
          return ((ULONGLONG)t.dwHighDateTime << 32) + t.dwLowDateTime;
        };
        printf("CPU %.3fs wall %.3fs\n", (n(kernel) + n(user)) / 1.e7,
               (n(exit) - n(created)) / 1.e7);
      }
    } else
      code = 93;
    CloseHandle(pi.hProcess);
  }
  CloseDesktop(desktop);
  printf("Native desktop test %lu\n", code);
  return int(code);
}

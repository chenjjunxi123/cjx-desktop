/* MinGW 链接 MSVC 版 WebView2LoaderStatic.lib 时所需的最小运行库兼容层 */
#include <windows.h>
#include <stdint.h>
#include <limits.h>

/* 栈保护 Cookie（x64 默认值） */
uintptr_t __security_cookie = 0x00002B992DDFA232ULL;

void __cdecl __security_check_cookie(uintptr_t cookie) {
    if (cookie != __security_cookie) {
        ExitProcess(0xC0000409);
    }
}

/* MSVC 线程安全局部静态初始化 */
static SRWLOCK g_tss_lock = SRWLOCK_INIT;
__declspec(thread) int _Init_thread_epoch = INT_MIN;
int _Init_global_epoch = INT_MIN;

void __cdecl _Init_thread_header(int* pOnce) {
    AcquireSRWLockExclusive(&g_tss_lock);
    if (*pOnce == 0) {
        *pOnce = -1;
    } else {
        while (*pOnce == -1) {
            ReleaseSRWLockExclusive(&g_tss_lock);
            Sleep(1);
            AcquireSRWLockExclusive(&g_tss_lock);
        }
        _Init_thread_epoch = _Init_global_epoch;
    }
    ReleaseSRWLockExclusive(&g_tss_lock);
}

void __cdecl _Init_thread_footer(int* pOnce) {
    AcquireSRWLockExclusive(&g_tss_lock);
    ++_Init_global_epoch;
    *pOnce = _Init_global_epoch;
    _Init_thread_epoch = _Init_global_epoch;
    ReleaseSRWLockExclusive(&g_tss_lock);
}

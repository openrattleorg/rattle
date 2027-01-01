// ref_args.c: prints argc and each argument of this process as code points, in hex, the way
// argprint.rt does. Built twice on the Windows machine:
//   cl /nologo /utf-8 /O1 ref_args.c /Fe:ref_c.exe                  (the C runtime's own parser: wmain's argv)
//   cl /nologo /utf-8 /O1 /DSHELL ref_args.c shell32.lib /Fe:ref_shell.exe   (CommandLineToArgvW on GetCommandLineW)
// A lone surrogate prints as FFFD, as in argprint.rt.
#include <stdio.h>
#include <stdlib.h>
#include <windows.h>
#ifdef SHELL
#include <shellapi.h>
#endif

static void show(int index, const wchar_t *text) {
    printf("  %d:", index);
    for (const wchar_t *p = text; *p; p++) {
        unsigned long c = *p;
        if (c >= 0xD800 && c < 0xDC00 && p[1] >= 0xDC00 && p[1] < 0xE000) {
            c = 0x10000 + ((c - 0xD800) << 10) + (p[1] - 0xDC00);
            p++;
        } else if (c >= 0xD800 && c < 0xE000) {
            c = 0xFFFD;
        }
        printf(" %04lX", c);
    }
    printf("\n");
}

#ifdef SHELL
int wmain(void) {
    int argc = 0;
    wchar_t **argv = CommandLineToArgvW(GetCommandLineW(), &argc);
#else
int wmain(int argc, wchar_t **argv) {
#endif
    printf("argc=%d\n", argc);
    for (int i = 0; i < argc; i++) show(i, argv[i]);
    return 0;
}

-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Signature

/-! The table: what each function takes, writes and answers. Each row follows the page of
Microsoft's documentation that the declaration in `rattle/library/std/src/os/windows/` names. Where
a page says nothing, the row promises nothing. `../docs/CLAIM.md` lists what is promised without a
page. -/

namespace WinUser

namespace Row

/-- A `BOOL` or a count, where zero is a failure. -/
def truth : Returns := .unless top32 0
/-- `HANDLE`, where null is a failure. -/
def orNull : Returns := .unless top64 0
/-- `HANDLE` or `SOCKET`, where all ones is a failure. -/
def orOnes : Returns := .unless top64 ones64
/-- Winsock's zero or `SOCKET_ERROR`. -/
def orSocketError : Returns := .among [0] ones32

def dword : Param := .below top32
def quad : Param := .below top64
/-- The flags of a new file, but not `FILE_FLAG_OVERLAPPED`: Windows could then still use a buffer after
the call that got it has returned. -/
def fileFlags : Param := .flags 0xBFFFFFFF
/-- An `int` that is a length or a count, so not negative. -/
def size31 : Param := .below 0x80000000
def handle : Param := .handle .io
def sock : Param := .handle .socket
/-- The pseudo handle of the process. -/
def self : Param := .oneOf [ones64]
def noHandle : Param := .oneOf [0]

/-- A struct or number that a success fills. -/
def out (bytes : Nat) : Param := .writes (.fixed bytes) .whole false
def outCount (limit : Nat) : Param := .writes (.fixed 4) (.atMost limit) false
/-- `OVERLAPPED`, which holds an offset. Windows writes its status there. -/
def overlapped (optional : Bool) : Param := .updates (.fixed 32) .perhaps optional
/-- The room for an address, which is the number behind the next parameter, and gets its size. -/
def nameSize : Param := .updates (.fixed 4) .whole false

end Row

open Row in
def row : Api → Row
  -- What the runtime calls.
  | .TerminateProcess => { dll := .kernel32, params := [self, dword], returns := .never, effect := .ends 1 }
  | .GetStdHandle =>
    { dll := .kernel32, params := [.oneOf [0xFFFFFFF6, 0xFFFFFFF5, 0xFFFFFFF4]]
      returns := .any top64, effect := .standard }
  | .WriteFile =>
    { dll := .kernel32
      params := [handle, .reads (.items 2 1) false, dword, outCount 2, overlapped true]
      returns := truth }
  | .VirtualAlloc =>
    { dll := .kernel32, params := [.null, quad, .oneOf [0x3000], .oneOf [4]]
      returns := orNull, effect := .allocates }
  | .VirtualFree =>
    { dll := .kernel32, params := [.address, .oneOf [0], .oneOf [0x8000]]
      returns := truth, effect := .frees }
  | .SetErrorMode => { dll := .kernel32, params := [dword], returns := .any top32 }
  | .CreateThread =>
    { dll := .kernel32, params := [.null, quad, .address, quad, .oneOf [0], .null]
      returns := orNull, effect := .startsThread }
  | .CloseHandle =>
    { dll := .kernel32, params := [.handle .kernel], returns := truth, effect := .closes }
  | .SwitchToThread => { dll := .kernel32, params := [], returns := .any top32 }
  | .GetLastError =>
    { dll := .kernel32, params := [], returns := .any top32, effect := .tellsError }
  | .WaitOnAddress =>
    { dll := .synch, params := [.address, .reads (.items 2 1) false, .oneOf [1, 2, 4, 8], dword]
      returns := truth }
  | .WakeByAddressSingle => { dll := .synch, params := [.address], returns := .nothing }
  | .WakeByAddressAll => { dll := .synch, params := [.address], returns := .nothing }
  -- The process, its arguments and its environment.
  | .ExitProcess => { dll := .kernel32, params := [dword], returns := .never, effect := .ends 0 }
  | .GetCurrentProcess =>
    { dll := .kernel32, params := [], returns := .among [ones64] ones64 }
  | .GetCurrentProcessId =>
    { dll := .kernel32, params := [], returns := .nonzero top32, effect := .constant 0 }
  | .SetLastError =>
    { dll := .kernel32, params := [dword], returns := .nothing, effect := .setsError }
  | .GetModuleFileNameW =>
    { dll := .kernel32, params := [noHandle, .writes (.items 2 2) (.text 2) false, dword]
      returns := truth }
  | .GetCommandLineW =>
    { dll := .kernel32, params := [], returns := .nonzero top64, effect := .constant 1
      behind := .text }
  | .GetEnvironmentStringsW =>
    { dll := .kernel32, params := [], returns := orNull, effect := .lends, behind := .environment }
  | .FreeEnvironmentStringsW =>
    { dll := .kernel32, params := [.address], returns := truth, effect := .takesBack }
  -- Waiting, handles, processors, time.
  | .Sleep => { dll := .kernel32, params := [dword], returns := .nothing }
  | .WaitForSingleObject =>
    { dll := .kernel32, params := [.handle .waitable, dword], returns := .wait 1 }
  | .GetHandleInformation =>
    { dll := .kernel32, params := [.handle .any, out 4], returns := truth, effect := .tellsFlags }
  | .SetHandleInformation =>
    { dll := .kernel32, params := [.handle .any, .flags 3, .flags 3], returns := truth
      effect := .setsFlags }
  | .GetActiveProcessorCount => { dll := .kernel32, params := [.below 0x10000], returns := truth }
  | .GetProcessAffinityMask =>
    { dll := .kernel32, params := [self, out 8, out 8], returns := truth }
  | .CompareStringOrdinal =>
    { dll := .kernel32
      params := [.reads (.items 1 2) false, size31, .reads (.items 3 2) false, size31, .oneOf [0, 1]]
      returns := .among [1, 2, 3] 0 }
  | .QueryPerformanceCounter =>
    { dll := .kernel32, params := [out 8], returns := .nonzero top32, effect := .ticks }
  | .QueryPerformanceFrequency =>
    { dll := .kernel32, params := [out 8], returns := .nonzero top32, effect := .constantOut 2 }
  | .GetSystemTimePreciseAsFileTime =>
    { dll := .kernel32, params := [out 8], returns := .nothing }
  | .CreateWaitableTimerExW =>
    { dll := .kernel32, params := [.null, .null, .oneOf [0, 2], dword], returns := orNull
      effect := .opens .timer 0 }
  | .SetWaitableTimerEx =>
    { dll := .kernel32
      params := [.handle .timer, .reads (.fixed 8) false, size31, noHandle, .null, .null, dword]
      returns := truth }
  -- The console and files.
  | .GetConsoleMode => { dll := .kernel32, params := [handle, out 4], returns := truth }
  | .WriteConsoleW =>
    { dll := .kernel32, params := [handle, .reads (.items 2 2) false, dword, outCount 2, .null]
      returns := truth }
  | .ReadConsoleW =>
    { dll := .kernel32
      params := [handle, .writes (.items 2 2) (.counted 3 2) false, dword, outCount 2,
        .updates (.fixed 16) .perhaps true]
      returns := truth }
  | .GetFileType => { dll := .kernel32, params := [handle], returns := .among [0, 1, 2, 3, 0x8000] 0 }
  | .CreateFileW =>
    { dll := .kernel32
      params := [.text, dword, .flags 7, .security, .oneOf [1, 2, 3, 4, 5], fileFlags, noHandle]
      returns := orOnes, effect := .opens .file 3 }
  | .ReOpenFile =>
    { dll := .kernel32, params := [handle, dword, .flags 7, fileFlags], returns := orOnes
      effect := .opens .file 4 }
  | .ReadFile =>
    { dll := .kernel32
      params := [handle, .writes (.items 2 1) (.counted 3 1) false, dword, outCount 2, overlapped true]
      returns := truth }
  | .FlushFileBuffers => { dll := .kernel32, params := [handle], returns := truth }
  | .SetFilePointerEx =>
    { dll := .kernel32, params := [handle, quad, .writes (.fixed 8) .whole true, .oneOf [0, 1, 2]]
      returns := truth }
  | .GetFileSizeEx => { dll := .kernel32, params := [handle, out 8], returns := truth }
  | .GetFileInformationByHandle =>
    { dll := .kernel32, params := [handle, out 52], returns := truth }
  | .GetFileInformationByHandleEx =>
    { dll := .kernel32
      params := [handle, .oneOf [0, 1, 9, 10], .writes (.items 3 1) (.info 1) false, dword]
      returns := truth }
  | .SetFileInformationByHandle =>
    { dll := .kernel32
      params := [handle, .oneOf [0, 4, 6, 21, 22], .reads (.items 3 1) false, dword]
      returns := truth }
  | .GetFileAttributesW => { dll := .kernel32, params := [.text], returns := .unless top32 ones32 }
  | .SetFileAttributesW => { dll := .kernel32, params := [.text, dword], returns := truth }
  | .SetFileTime =>
    { dll := .kernel32
      params := [handle, .reads (.fixed 8) true, .reads (.fixed 8) true, .reads (.fixed 8) true]
      returns := truth }
  | .LockFileEx =>
    { dll := .kernel32, params := [handle, .flags 3, .oneOf [0], dword, dword, overlapped false]
      returns := truth }
  | .UnlockFileEx =>
    { dll := .kernel32, params := [handle, .oneOf [0], dword, dword, overlapped false]
      returns := truth }
  -- Names and folders.
  | .CreateDirectoryW => { dll := .kernel32, params := [.text, .null], returns := truth }
  | .MoveFileExW => { dll := .kernel32, params := [.text, .text, .oneOf [0, 1]], returns := truth }
  | .CreateHardLinkW => { dll := .kernel32, params := [.text, .text, .null], returns := truth }
  | .CreateSymbolicLinkW =>
    { dll := .kernel32, params := [.text, .text, .flags 3], returns := .unless 256 0 }
  | .DeviceIoControl =>
    { dll := .kernel32
      params := [handle, .oneOf [0x900A8], .null, .oneOf [0],
        .writes (.items 5 1) (.counted 6 1) false, dword, outCount 5, .null]
      returns := truth }
  | .GetCurrentDirectoryW =>
    { dll := .kernel32, params := [dword, .writes (.items 0 2) (.text 0) true], returns := truth }
  | .SetCurrentDirectoryW => { dll := .kernel32, params := [.text], returns := truth }
  | .GetFullPathNameW =>
    { dll := .kernel32
      params := [.text, dword, .writes (.items 1 2) (.text 1) true, .writes (.fixed 8) .perhaps true]
      returns := truth }
  | .GetFinalPathNameByHandleW =>
    { dll := .kernel32
      params := [handle, .writes (.items 2 2) (.text 2) true, dword, .flags 15]
      returns := truth }
  | .GetTempPathW =>
    { dll := .kernel32, params := [dword, .writes (.items 0 2) (.text 0) true], returns := truth }
  | .GetSystemDirectoryW =>
    { dll := .kernel32, params := [.writes (.items 1 2) (.text 1) true, dword], returns := truth }
  | .CreatePipe =>
    { dll := .kernel32, params := [out 8, out 8, .security, dword], returns := truth
      effect := .opensPipe }
  | .DuplicateHandle =>
    { dll := .kernel32
      params := [self, .handle .kernel, self, out 8, dword, .oneOf [0, 1], .oneOf [0, 2]]
      returns := truth, effect := .copies }
  -- Sockets.
  /- The two versions. Windows 11 leaves the rest of `WSADATA` partly as it was. -/
  | .WSAStartup =>
    { dll := .ws2_32, params := [.oneOf [0x202], .writes (.fixed 408) (.first 4) false]
      returns := .code
      effect := .startsWinsock }
  | .WSACleanup =>
    { dll := .ws2_32, params := [], returns := orSocketError, effect := .stopsWinsock }
  | .WSAGetLastError =>
    { dll := .ws2_32, params := [], returns := .any top32, effect := .tellsSocketError }
  | .WSASocketW =>
    { dll := .ws2_32, params := [dword, dword, dword, .null, .oneOf [0], .flags 0x81]
      returns := orOnes, effect := .opensSocket }
  | .closesocket =>
    { dll := .ws2_32, params := [sock], returns := orSocketError, effect := .closesSocket }
  | .bind =>
    { dll := .ws2_32, params := [sock, .reads (.items 2 1) false, size31], returns := orSocketError }
  | .listen => { dll := .ws2_32, params := [sock, dword], returns := orSocketError }
  | .accept =>
    { dll := .ws2_32
      params := [sock, .writes (.pointed 2) (.counted 2 1) true, .updates (.fixed 4) .whole true]
      returns := orOnes, effect := .accepts }
  | .connect =>
    { dll := .ws2_32, params := [sock, .reads (.items 2 1) false, size31], returns := orSocketError }
  | .shutdown => { dll := .ws2_32, params := [sock, .oneOf [0, 1, 2]], returns := orSocketError }
  | .send =>
    { dll := .ws2_32, params := [sock, .reads (.items 2 1) false, size31, dword]
      returns := .count 2 ones32 }
  | .recv =>
    { dll := .ws2_32, params := [sock, .writes (.items 2 1) .result false, size31, dword]
      returns := .count 2 ones32 }
  | .sendto =>
    { dll := .ws2_32
      params := [sock, .reads (.items 2 1) false, size31, dword, .reads (.items 5 1) true, size31]
      returns := .count 2 ones32 }
  | .recvfrom =>
    { dll := .ws2_32
      params := [sock, .writes (.items 2 1) .result false, size31, dword,
        .writes (.pointed 5) .perhaps true, .updates (.fixed 4) .perhaps true]
      returns := .count 2 ones32 }
  | .getsockname =>
    { dll := .ws2_32, params := [sock, .writes (.pointed 2) (.counted 2 1) false, nameSize]
      returns := orSocketError }
  | .getpeername =>
    { dll := .ws2_32, params := [sock, .writes (.pointed 2) (.counted 2 1) false, nameSize]
      returns := orSocketError }
  | .setsockopt =>
    { dll := .ws2_32, params := [sock, dword, dword, .reads (.items 4 1) false, size31]
      returns := orSocketError }
  | .getsockopt =>
    { dll := .ws2_32
      params := [sock, dword, dword, .writes (.pointed 4) (.counted 4 1) false, nameSize]
      returns := orSocketError }
  | .ioctlsocket =>
    { dll := .ws2_32, params := [sock, .oneOf [0x8004667E], .updates (.fixed 4) .perhaps false]
      returns := orSocketError }
  | .WSAIoctl =>
    { dll := .ws2_32
      params := [sock, .oneOf [0x9800000C], .reads (.items 3 1) false, dword, .null, .oneOf [0],
        .writes (.fixed 4) .perhaps false, .null, noHandle]
      returns := orSocketError }
  | .WSAPoll =>
    { dll := .ws2_32, params := [.polled 1, dword, dword], returns := .count 1 ones32
      effect := .polls }
  -- Network settings and random bytes.
  | .GetNetworkParams =>
    { dll := .iphlpapi, params := [.writes (.pointed 1) .perhaps true, .updates (.fixed 4) .perhaps false]
      returns := .code }
  | .GetAdaptersAddresses =>
    { dll := .iphlpapi
      params := [dword, dword, .null, .writes (.pointed 4) .perhaps true,
        .updates (.fixed 4) .perhaps false]
      returns := .code }
  | .ProcessPrng =>
    { dll := .bcryptprimitives, params := [.writes (.items 1 1) .whole false, quad]
      returns := .nonzero top32 }

end WinUser

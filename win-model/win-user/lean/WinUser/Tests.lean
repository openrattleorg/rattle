-- Copyright 2026 Open Rattle contributors
-- SPDX-License-Identifier: Apache-2.0
import WinUser.Step

/-! Small runs, checked as the package builds. Each rule of the model has a run that it allows and
one that it stops. -/

namespace WinUser.Tests

def a (x : Nat) : Arg := .num x
/-- `C` as a UTF-16 text. -/
def path : Arg := .bytes [67, 0, 0, 0]
/-- A pointer-sized number as bytes. -/
def quadOf (n : Nat) : List Nat := [n % 256, n / 256 % 256, 0, 0, 0, 0, 0, 0]
def dwordOf (n : Nat) : List Nat := [n % 256, n / 256 % 256, 0, 0]

def ok : Outcome → Bool
  | .next _ => true
  | _ => false

/-- A call of the first thread, and its return. -/
def call (api : Api) (args : List Arg) (reply : Reply) : List Event :=
  [.start 0 api args, .finish 0 reply]

def go (es : List (List Event)) : Outcome := run .initial es.flatten

def openFile (handle : Nat) : List Event :=
  call .CreateFileW [path, a 0x80000000, a 7, .null, a 3, a 0, a 0] { result := handle }
def close (handle : Nat) : List Event := call .CloseHandle [a handle] { result := 1 }

/-! ## Handles -/

#guard ok (go [openFile 8, close 8])
#guard ok (go [openFile 8, openFile 12, close 8, openFile 8])
-- A number that is in use is not given again, and a handle is a multiple of 4.
#guard go [openFile 8, openFile 8] == .impossible .notNew
#guard go [openFile 9] == .impossible .notNew
-- A closed handle is not to be used, nor one that Windows never gave.
#guard go [openFile 8, close 8, close 8] == .undefined .arguments
#guard go [close 8] == .undefined .arguments
-- A failure (all ones) opens nothing.
#guard go [openFile ones64, close ones64] == .undefined .arguments
-- `CloseHandle` is not for sockets, and `closesocket` is for them alone.
#guard go [openFile 8, call .WSAStartup [a 0x202, .room 408] { outputs := [(1, List.replicate 408 0)] },
  call .closesocket [a 8] {}] == .undefined .arguments

/-! ## Two threads -/

/-- The first thread starts another, which has the number 1. -/
def twoThreads : List Event :=
  [.start 0 .CreateThread [.null, a 262144, a 4096, a 0, a 0, .null], .begin 1 (some 0),
    .finish 0 { result := 16 }]

#guard ok (go [twoThreads])
-- It may also start only once the call has returned.
#guard ok (go [call .CreateThread [.null, a 262144, a 4096, a 0, a 0, .null] { result := 16 },
  [.begin 1 none]])
-- But not twice, nor if the call then fails.
#guard go [twoThreads, [.begin 2 none]] == .impossible .thread
#guard go [[.start 0 .CreateThread [.null, a 0, a 4096, a 0, a 0, .null], .begin 1 (some 0),
  .finish 0 {}]] == .impossible .outcome

-- While one thread closes 8, Windows may give 8 to the other before the close returns.
#guard ok (go [openFile 8, twoThreads, [.start 0 .CloseHandle [a 8],
  .start 1 .CreateFileW [path, a 0, a 7, .null, a 3, a 0, a 0], .finish 1 { result := 8 },
  .finish 0 { result := 1 }], call .FlushFileBuffers [a 8] {}])
-- The other thread may close its new 8 before the first close returns.
#guard ok (go [openFile 8, twoThreads, [.start 0 .CloseHandle [a 8],
  .start 1 .CreateFileW [path, a 0, a 7, .null, a 3, a 0, a 0], .finish 1 { result := 8 },
  .start 1 .CloseHandle [a 8], .finish 0 { result := 1 }, .finish 1 { result := 1 }]])
-- But not the 8 that is closing already.
#guard go [openFile 8, twoThreads, [.start 0 .CloseHandle [a 8], .start 1 .CloseHandle [a 8]]]
  == .undefined .arguments
-- Closing a handle under a call of another thread is not covered.
#guard go [openFile 8, twoThreads, [.start 1 .FlushFileBuffers [a 8], .start 0 .CloseHandle [a 8]]]
  == .undefined .handleInUse
-- A thread is in one call at a time.
#guard go [[.start 0 .Sleep [a 1], .start 0 .Sleep [a 1]]] == .undefined .thread

/-! ## Buffers -/

def readFile (asked : Nat) (reply : Reply) : List Event :=
  call .ReadFile [a 8, .room 4, a asked, .room 4, .null] reply

#guard ok (go [openFile 8,
  readFile 4 { result := 1, outputs := [(1, [1, 2]), (3, [2, 0, 0, 0])] }])
-- The room is as large as the count says.
#guard go [openFile 8, readFile 5 {}] == .undefined .arguments
-- Windows says that it read 3 bytes and wrote 2, read more than asked, or wrote past the end.
#guard go [openFile 8, readFile 4 { result := 1, outputs := [(1, [1, 2]), (3, [3, 0, 0, 0])] }]
  == .impossible .outputs
#guard go [openFile 8,
  readFile 4 { result := 1, outputs := [(1, [1, 2, 3, 4]), (3, [5, 0, 0, 0])] }]
  == .impossible .outputs
#guard go [openFile 8, readFile 4 { outputs := [(1, [1, 2, 3, 4, 5])] }] == .impossible .outputs
-- It writes nothing for a parameter that is no buffer.
#guard go [openFile 8, readFile 4 { outputs := [(0, [1])] }] == .impossible .outputs
-- A file can't be opened for calls that go on after they return.
#guard go [call .CreateFileW [path, a 0, a 7, .null, a 3, a 0x40000000, a 0] {}] == .undefined .arguments
-- Without a handle the call fails.
#guard ok (go [call .GetFileType [a 0] {}])
#guard go [call .GetFileType [a 0] { result := 1 }] == .impossible .outcome

/-! ## Memory -/

def alloc (size base : Nat) : List Event :=
  call .VirtualAlloc [.null, a size, a 0x3000, a 4] { result := base }
def free (base : Nat) (result : Nat := 1) : List Event :=
  call .VirtualFree [a base, a 0, a 0x8000] { result := result }

#guard ok (go [alloc 1 0x10000, alloc 0x10000 0x20000, free 0x10000, alloc 1 0x10000])
-- A mapping has whole pages, begins at a multiple of 64 KiB, and overlaps no other.
#guard go [alloc 0x10001 0x10000, alloc 1 0x20000] == .impossible .notNew
#guard go [alloc 1 0x11000] == .impossible .notNew
-- Freeing the middle of a mapping has to fail, and freeing what is no mapping is not covered.
#guard ok (go [alloc 0x2000 0x10000, free 0x11000 0])
#guard go [alloc 0x2000 0x10000, free 0x11000] == .impossible .outcome
#guard go [free 0x10000] == .undefined .notOwned
#guard go [alloc 1 0x10000, free 0x10000, free 0x10000] == .undefined .notOwned

/-! ## The last error -/

def lastError (code : Nat) : List Event := call .GetLastError [] { result := code }

#guard ok (go [openFile ones64, lastError 2, lastError 2])
#guard go [openFile ones64, lastError 0] == .impossible .changed
#guard go [openFile ones64, lastError 2, lastError 3] == .impossible .changed
#guard ok (go [call .SetLastError [a 7] {}, lastError 7])
#guard go [call .SetLastError [a 7] {}, lastError 8] == .impossible .changed
-- It is of the thread.
#guard ok (go [twoThreads, openFile ones64,
  [.start 1 .GetLastError [], .finish 1 {}]])

/-! ## Answers that stay the same -/

#guard go [call .GetCurrentProcessId [] { result := 40 }, call .GetCurrentProcessId [] { result := 44 }]
  == .impossible .changed
#guard ok (go [call .GetStdHandle [a 0xFFFFFFF5] { result := 84 }, call .GetConsoleMode [a 84, .room 4] {},
  call .GetStdHandle [a 0xFFFFFFF5] { result := 84 }])
-- After a standard handle is closed, the same number from `GetStdHandle` gives no right to use it.
#guard go [call .GetStdHandle [a 0xFFFFFFF5] { result := 84 }, close 84,
  call .GetStdHandle [a 0xFFFFFFF4] { result := 84 }, call .GetFileType [a 84] {}]
  == .undefined .arguments

def clock (count : Nat) : List Event :=
  call .QueryPerformanceCounter [.room 8] { result := 1, outputs := [(0, quadOf count)] }

#guard ok (go [clock 10, clock 10, clock 9, clock 30])
#guard go [clock 10, clock 8] == .impossible .changed

/-! ## Flags, copies and pipes -/

def pipe : List Event := call .CreatePipe [.room 8, .room 8, .null, a 0]
  { result := 1, outputs := [(0, quadOf 20), (1, quadOf 24)] }
def flags (handle value : Nat) : List Event := call .GetHandleInformation [a handle, .room 4]
  { result := 1, outputs := [(1, dwordOf value)] }

#guard ok (go [pipe, flags 20 0, call .SetHandleInformation [a 20, a 1, a 1] { result := 1 },
  flags 20 1, flags 24 0, close 20, close 24])
#guard go [pipe, flags 20 1] == .impossible .changed
#guard go [call .CreatePipe [.room 8, .room 8, .null, a 0]
  { result := 1, outputs := [(0, quadOf 20), (1, quadOf 20)] }] == .impossible .notNew
-- A handle whose close failed is not to be used again: the model does not say what became of it.
#guard go [pipe, call .SetHandleInformation [a 20, a 2, a 2] { result := 1 },
  call .CloseHandle [a 20] {}, flags 20 2] == .undefined .arguments
#guard ok (go [pipe, call .DuplicateHandle [a ones64, a 20, a ones64, .room 8, a 0, a 0, a 2]
  { result := 1, outputs := [(3, quadOf 28)] }, close 20, close 28])
-- An answer that may be older than another thread's change is no contradiction.
#guard ok (go [pipe, twoThreads, [.start 1 .GetHandleInformation [a 20, .room 4],
  .start 0 .SetHandleInformation [a 20, a 1, a 1], .finish 0 { result := 1 },
  .finish 1 { result := 1, outputs := [(1, [0, 0, 0, 0])] }], flags 20 1])

/-! ## Texts and blocks -/

def folder (room : Nat) (reply : Reply) : List Event :=
  call .GetCurrentDirectoryW [a room, .room (2 * room)] reply

#guard ok (go [folder 4 { result := 1, outputs := [(1, [67, 0, 0, 0])] }])
-- The room was too small: 9 units are needed.
#guard ok (go [folder 4 { result := 9 }])
#guard go [folder 4 { result := 2, outputs := [(1, [67, 0, 0, 0])] }] == .impossible .outputs

def environment (pointer : Nat) : List Event :=
  call .GetEnvironmentStringsW [] { result := pointer, behind := [65, 0, 0, 0, 66, 0, 0, 0, 0, 0] }
def giveBack (pointer : Nat) : List Event :=
  call .FreeEnvironmentStringsW [a pointer] { result := 1 }

#guard ok (go [environment 4096, giveBack 4096, environment 4096])
#guard go [environment 4096, environment 4096] == .impossible .notNew
#guard go [environment 4096, giveBack 4096, giveBack 4096] == .undefined .notOwned

/-! ## Sockets -/

def startup : List Event :=
  call .WSAStartup [a 0x202, .room 408] { outputs := [(1, List.replicate 408 0)] }
def cleanup : List Event := call .WSACleanup [] {}
def socket (s : Nat) : List Event :=
  call .WSASocketW [a 2, a 1, a 6, .null, a 0, a 0x81] { result := s }
def closeSocket (s : Nat) (result : Nat := 0) : List Event :=
  call .closesocket [a s] { result := result }

#guard ok (go [startup, socket 200, closeSocket 200, cleanup])
#guard go [socket 200] == .undefined .winsock
#guard go [startup, socket 200, cleanup] == .undefined .winsock
#guard ok (go [startup, startup, socket 200, cleanup, closeSocket 200, cleanup])
-- A close that would block leaves the socket open.
#guard ok (go [startup, socket 200, closeSocket 200 ones32, closeSocket 200])

/-- An entry of `WSAPoll`. -/
def entry (s events revents : Nat) : List Nat := quadOf s ++ [events, 1, revents, 0, 0, 0, 0, 0]
def poll (after : List Nat) (result : Nat) : List Event :=
  call .WSAPoll [.cell (entry 200 0 0), a 1, a 0] { result := result, outputs := [(0, after)] }

#guard ok (go [startup, socket 200, poll (entry 200 0 2) 1])
#guard ok (go [startup, socket 200, poll (entry 200 0 0) 0])
#guard go [startup, socket 200, poll (entry 200 0 0) 1] == .impossible .outputs
#guard go [startup, socket 200, poll (entry 204 0 2) 1] == .impossible .outputs
#guard go [startup, poll (entry 200 0 0) 0] == .undefined .arguments
-- An entry to skip is marked and not counted.
#guard ok (go [startup, call .WSAPoll [.cell (List.replicate 8 255 ++ List.replicate 8 0), a 1, a 0]
  { outputs := [(0, List.replicate 8 255 ++ [0, 0, 4, 0, 0, 0, 0, 0])] }])

/-! ## Waits and the end -/

def timer : List Event := call .CreateWaitableTimerExW [.null, .null, a 2, a 0x1F0003] { result := 32 }
def wait (milliseconds result : Nat) : List Event :=
  call .WaitForSingleObject [a 32, a milliseconds] { result := result }

#guard ok (go [timer, wait 5 258, wait ones32 0])
#guard go [timer, wait ones32 258] == .impossible .result
#guard go [openFile 32, wait 5 0] == .undefined .arguments
-- The call that ends the process does not return, and its code is what the process may end with.
#guard match go [[.start 0 .TerminateProcess [a ones64, a 3]]] with
  | .next s => mayEndWith s 3 && !mayEndWith s 0
  | _ => false
#guard go [call .TerminateProcess [a ones64, a 3] { result := 1 }] == .impossible .result

end WinUser.Tests

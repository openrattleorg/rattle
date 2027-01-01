# What the statement leaves out

| Subject | What is missing |
|---|---|
| Functions | Those that WinUser has no row for, such as `TlsAlloc` |
| Floating-point arguments and results | No function of WinUser has one. Arguments in XMM0 to XMM3 and results in XMM0 are not here, nor are functions with a variable number of arguments |
| Results in memory | No function of WinUser returns a struct |
| Registers of newer processors | R30 and R31 are kept by the page where the processor has them. The statement does not promise it |
| Status flags, and all volatile registers | Nothing is known of them after the call, as the pages say |
| The shadow stack | `ssp` is not named |
| Memory below `rsp` outside a call | The page says that it may change at any time. Here it may change during a call alone |
| The rest of a buffer | A call may change all of a buffer that it writes. That bytes behind the reported ones are as before is not said |
| Reads | What the call reads of the program's memory, and when |
| Order | What a call orders between threads, beyond the one assumption `Assumed.orders`. Open: that the waker's earlier stores have reached memory before the waiter that it wakes goes on. That joins two calls, and WinUser does not say which wake ends a wait |
| New memory | That its storage is apart from the program's other bytes. A model in which an address is its own place must also rule out that another thread wrote there and gave it back during the call |
| Progress | That a call returns, or that a store leaves its buffer |
| Exceptions | Faults inside a function, unwinding, and what a debugger does |
| Callbacks | A function that calls the program's code inside the call |
| The start of a program or a thread | What registers, stack and table hold then |
| The stub | That the machine code of a call leads to `AtImport`. The x86 model decides that |

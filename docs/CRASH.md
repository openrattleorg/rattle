# What is on the disk after a power cut

A Rattle contract speaks of the system calls that a program makes. It doesn't say what stays on the disk if the power fails. `rattle/logic/linux/disk` is a model of that, for files and folders on Linux. This page says what the model assumes, what is proved in it, and what is only tested.

The contract of one program uses the model: [`replace/crash_safe`](../rattle/tests/programs/replace/crash_safe), so what it claims is about its own system calls (P5 and P6). Nothing here is claimed of the libraries `db` and `jobs` of [openrattleorg/stack](https://github.com/openrattleorg/stack) or of any other library. No theorem of the compiler itself rests on the model.

## The model

A file has the bytes that the last `fsync` left, and each content that it has had since. A crash leaves some mix of those. A folder has the names that the last `fsync` left, and the changes of names since. A crash keeps some of those changes. What a crash may do is open, except for these seven rules.

| Rule | What it says | Source |
|---|---|---|
| A1 | A file's size after a crash lies between sizes that it had since the last `fsync`. | [ext4], "Data Mode"; [XFS size]; [Bornholt] for the sizes in between |
| A2 | Each byte is one that the file had in that place since then, or zero past the end of a version. | [Bornholt] saw such zeros on ext4; [Pillai], table 1, for tears and order |
| A3 | The changes of names that one call makes stay all or not at all, so a rename is never half done. | [Pillai], section 2.2.1, which observed it; [XFS log], section 1.9.3 |
| A4 | No name changes unless a call asked for it. | [ext4], on `commit=` |
| A5 | After an `fsync` of a file that succeeds, a crash leaves the content of that time. | [fsync] |
| A6 | After an `fsync` of a folder that succeeds, a crash leaves the names of that time. | [fsync] |
| A7 | A new file whose name stays is there, and starts empty. | [XFS log], sections 1.4 and 1.9.3; for ext4, inferred from "Data Mode" in [ext4] |

A3 and A7 are the weakest. For A3 the study found no exception, but no manual promises it. For A7 on ext4 no source says it outright.

These would be wrong to rely on, and the model doesn't have them: that a rename flushes the file ([Ts'o]: "it never was a guarantee"), that an `fsync` of a file keeps its name, and that writes reach the disk in order.

The model doesn't cover:

- ext4 with `data=writeback`, where old blocks may show up in a file;
- file systems other than ext4 and xfs on a local disk;
- a disk that says that a flush is done when it isn't;
- a disk that harms the bytes beside those it is writing. An `append` writes the sector again that holds the last synced bytes, and by A2 they stay as they are. SQLite calls this [powersafe overwrite][psow];
- the name of the folder itself. A folder that was just made can be lost, with all that is in it, until the folder above it is flushed. So make the folder, and flush the one above, before a file in it has to last;
- a `write` or an `fsync` that fails, and any call but `close` that fails with EIO (the model has no answer then, so nothing is claimed);
- an `open` with `O_CREAT` that fails, unless `O_EXCL` stands beside it and the error is EEXIST. Linux makes the file before its last checks, and doesn't remove it when one of them refuses;
- an `open` with `O_EXCL` that answers with a file that the model has, and one without `O_CREAT`, which the manual page leaves undefined (no answer either);
- the rename of a folder, or of a file from one folder to another (no answer either);
- a file's mode and owner. `fchmod`, `fchown`, `fstat` and `newfstatat` change no name and no byte in the model, and flush nothing. So it doesn't say which mode a file has after a crash;
- a file with two names, a file written by two programs, and calls of two threads that overlap, for the model takes the calls in the order of their answers;
- bytes that go bad later.

## What is proved

Each row names its theorem, below `rattle/logic/linux/disk`.

| Row | Claim | Theorem | Rules |
|---|---|---|---|
| P1 | Write a new file, flush it, rename it over the old one, flush the folder: after a crash at any point the name has its old bytes or all of the new ones. | `replace_is_old_or_new` in `src/Replace.antt` | A1 to A5, A7 |
| P2 | Once those calls have returned, the new bytes are there after any later crash. | `replace_is_durable` and `holds_after_a_crash` in `src/Replace.antt` | A1 to A7 |
| P3 | A crash during an `fsync` leaves nothing that a crash before it couldn't. | `flushing_a_file_allows_no_more` and `flushing_a_folder_allows_no_more` in `src/Lemmas.antt` | |
| P4 | The calls of a trace, with any number of short writes, ask the disk for just the steps of P1. | `replace_asks` in `calls/src/Program.antt` | |
| P5 | `replace/crash_safe`, a program: after a crash between any two of its calls, the file has its old bytes or all of the new ones, also if a `write` took only some of them. | `main`'s `always io`, by `power_safe` in its `proofs/Crash.antt` | A1 to A5, A7 |
| P6 | Once that program has ended with status 0, the file has the new bytes after any later crash. | `main`'s `ensures io`, by `durable` in its `proofs/Crash.antt` | A1 to A7 |

P5 and P6 are claims of a verdict, so they hold of the calls that the program makes. They rest on two things that no call shows. What the paths mean is the hypothesis `IfPlaced` of both clauses: that `new` and `out` are two different names in one folder, that `.` is this folder, and that no folder is named `new` (`Places` in its `specs/Lib.antt`). A link in the place of one of them breaks it. And as in P1, the old file and its name are on the disk already, and `new` isn't the same file (`Holds`). The clauses say nothing after a call whose effect the model doesn't know, such as a `write`, an `fsync` or the `open` of the new file that failed. `proofs/Checks.antt` shows that the model knows each call of a run that ends well, that P5 is false of the same calls without the `fsync` of the file, and P6 without that of the folder.

The theorems look at the disk before and after each call, and not during one. A crash during a call is covered all the same: for an `fsync` by the point before it (P3), and for any other call by the point after it, since each byte is then the old one or the new one, the size lies between the two, and a change of names is whole (A3). That last part is read off the model, and no lemma says it.

## After a flush that fails

The model says nothing about what is on the disk then. Linux may drop the bytes that it couldn't write and still show them to a reader, so a program that reads the file again may see bytes that aren't on the disk. To restart the process alone doesn't help, since it is the system that keeps showing those bytes ([Rebello], finding 8). So after such an error write the data again, to a new file, and flush that. PostgreSQL treats a failed `fsync` as fatal ([PgFsync]), and then writes the data again from its log ([Rebello], section 2).

## What is only tested

Each rule is needed, and a model in which every write lasts at once is refused. So are programs with a flush left out or in the wrong place. So is a model that answers for an `openat`, a `renameat2`, an `unlinkat` or a `newfstatat` from another folder or after EIO, or for one of the last three with a flag, one that gives an open with `O_EXCL` a file that was there, and one in which a change of a file's mode flushes the file. `tests/planted.py` plants each of these errors, and passes if `antt` then refuses the lemma that it names.

No test here cuts the power, or replays what a real file system wrote.

## To check it

From the repository, with `antt` in `PATH` and the bootstrap's `build/call-table` in place (`calls` needs it):

```
antt check --no-cache rattle/logic/linux/disk/tests/src
antt check --no-cache rattle/logic/linux/disk/calls/tests/src
for errors in model replace calls here; do
  python3 rattle/logic/linux/disk/tests/planted.py $errors
done
```

The workflow `rattle-programs` does that. Bazel checks the libraries too: `bazel test //logic/linux/disk/...` in `rattle/`.

[fsync]: https://man7.org/linux/man-pages/man2/fsync.2.html
[ext4]: https://docs.kernel.org/admin-guide/ext4.html
[XFS log]: https://kernel.org/doc/html/latest/filesystems/xfs/xfs-delayed-logging-design.html
[XFS size]: http://www.mail-archive.com/git-commits-head@vger.kernel.org/msg12249.html
[Pillai]: https://files.usenix.org/s3fs-public/cdn/osdi14-paper-pillai.pdf
[Bornholt]: https://doi.org/10.1145/2954680.2872406
[Ts'o]: https://lists.openwall.net/linux-kernel/2022/09/01/1102
[PgFsync]: https://wiki.postgresql.org/wiki/Fsync_Errors
[Rebello]: https://www.usenix.org/system/files/atc20-rebello.pdf
[psow]: https://www.sqlite.org/psow.html

# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""check_image.py EXE FOLDER: writes the bytes of an `.exe` as an AnTT project in the new folder FOLDER, so that the model's own
parser can read them. Then:

    antt check FOLDER/src                       # exit status 0: the parser accepts the file
    antt nf FOLDER/src/Lib.antt verdict         # the image that it finds, or the reason of a refusal

This is a test aid. It decides nothing about the file: the parser is `WinLoad.Parse`, and this script only hands it bytes. To keep
the project small it writes the page of headers and the sections that hold a data directory, and lists the others in the project as
left out: the parser would see zeros there. It reads the contents of a section only through the directories.
"""

import os
import struct
import sys
from pathlib import Path

ANTT = Path(__file__).resolve().parent.parent / "antt"
RUN = 32

HEAD = """-- Written by check_image.py.
{notes}
from Prim.Native.Nat use ℕ
from WinLoad.Bytes use File, Piece, every, fileOf, inPieces, nth, roundUp, uint
from WinLoad.Image use
    Image, inTable, mayExecute, mayRead, mayWrite, sectionAt, sectionByte, within
from WinLoad.Parse use
    Result, absent, adjacent, andThen, check, demand, demandAll, directoryAt, directorySize, endOf,
    field, fieldHolds, fixed, hasBuildId, hasKnownFlags, imageByte, imageChecks, imageOf, isAbsent, isCode, isInFile, isInTable, isNumber,
    isPaged, isStack, isWritableCode, name, need, noRelocations, number, between, namesAt, areAligned, areInOrder, isData, placeInFile, inFileOrder, parse, readDlls,
    readImage, readSections, readSlots, text
from std.Bool use Bool, false, true
from std.List use List, [], ◌∷◌
from std.Path use refl, ◌≡◌

unfoldable piece : ℕ → List ℕ → Piece
piece at bytes = record {{ at = at; bytes = bytes }}

unfoldable isAccepted : Result Image → Bool
isAccepted (Result.accepted _) = true
isAccepted (Result.refused _) = false

unfoldable image : File
image = fileOf {size}
  ({pieces}
  ∷ [])

verdict : Result Image
unfolding {names}
verdict = parse image

is_accepted : isAccepted (parse image) ≡ true
unfolding isAccepted {names}
is_accepted = refl
"""

NAMES = """
  image piece fileOf inPieces nth uint roundUp every within inTable mayExecute mayRead mayWrite
  sectionAt sectionByte absent adjacent andThen check demand demandAll directoryAt directorySize endOf field
  fieldHolds fixed hasBuildId hasKnownFlags imageByte imageChecks imageOf isAbsent isCode isInFile isInTable isNumber
  isPaged isStack isWritableCode name need noRelocations number between namesAt areAligned areInOrder isData placeInFile inFileOrder parse readDlls readImage
  readSections readSlots text"""


def ranges(data):
    """The parts of the file to write, and a comment for each one left out."""
    kept, notes = [(0, min(4096, len(data)))], []
    if len(data) < 4096:
        return kept, notes
    count = struct.unpack_from("<H", data, 134)[0]
    addresses = [struct.unpack_from("<I", data, 264 + 8 * i)[0] for i in range(16)]
    for i in range(min(count, 92)):
        memory, rva, raw, offset = struct.unpack_from("<IIII", data, 392 + 40 * i + 8)
        if any(rva <= a < rva + memory for a in addresses if a):
            kept.append((offset, min(offset + raw, len(data))))
        else:
            notes.append(f"-- Left out: section {i}, {raw} bytes from {offset}.")
    return kept, notes


def main():
    if len(sys.argv) != 3:
        print("usage: check_image.py EXE FOLDER", file=sys.stderr)
        return 2
    data = Path(sys.argv[1]).read_bytes()
    folder = Path(sys.argv[2])
    kept, notes = ranges(data)
    pieces = []
    for start, stop in kept:
        for at in range(start, stop, RUN):
            run = data[at : min(at + RUN, stop)].rstrip(b"\0")
            if run:
                pieces.append(f"piece {at} ({' ∷ '.join(map(str, run))} ∷ [])")
    text = HEAD.format(
        notes="\n".join(notes or ["-- No section is left out."]), size=len(data), pieces="\n  ∷ ".join(pieces) or "piece 0 []", names=NAMES.strip()
    )
    (folder / "src").mkdir(parents=True)
    (folder / "src/Lib.antt").write_text(text, encoding="utf-8", newline="\n")

    def mount(path):
        return Path(os.path.relpath(path, folder)).as_posix()

    library = ANTT.parent.parent.parent / "antt/lib"
    (folder / "antt-project.json").write_text(
        f'{{"name": "CheckedImage", "mounts": {{"WinLoad": "{mount(ANTT)}", "std": "{mount(library)}",'
        f' "native": "{mount(library / "native")}"}}, "native-extensions": ["nat"]}}\n',
        encoding="utf-8",
        newline="\n",
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

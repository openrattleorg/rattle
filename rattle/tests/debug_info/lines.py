# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0

"""Just enough of an ELF and DWARF 5 reader to check the tables of `rattle build -g`, so the test
needs no binutils.

    lines.py loaded FILE           each loaded segment's header, and the place, size and hash of what it
                                   shows of the file
    lines.py prefix FILE           where the section headers start; fails if a segment shows a byte there
                                   or after
    lines.py unloaded FILE         the .debug_* sections; fails if a segment shows one, or one is missing
    lines.py line FILE SYMBOL      the file, line and column of the row at the function SYMBOL's address
    lines.py symbols FILE          each function symbol and its address
    lines.py function FILE SYMBOL  the parameters' types and the result's of the function at SYMBOL's address
    lines.py type FILE TYPE        the size of a type, and the place and type of each field, or its numbers
    lines.py framed FILE SYMBOL    yes or no: whether .debug_frame has an entry at the function SYMBOL
"""

import hashlib
import struct
import sys

PAGE = 4096
PT_LOAD = 1
SHF_ALLOC = 2
STT_FUNC = 2
DEBUG_SECTIONS = [".debug_abbrev", ".debug_info", ".debug_line", ".debug_frame"]


class Elf:
    def __init__(self, path):
        with open(path, "rb") as file:
            self.bytes = file.read()
        if self.bytes[:4] != b"\x7fELF":
            sys.exit(f"{path} isn't an ELF file")
        (self.phoff, self.shoff) = struct.unpack_from("<QQ", self.bytes, 32)
        (self.phentsize, self.phnum, self.shentsize, self.shnum, self.shstrndx) = struct.unpack_from(
            "<HHHHH", self.bytes, 54
        )

    def segments(self):
        for index in range(self.phnum):
            at = self.phoff + index * self.phentsize
            kind, flags, offset, address, _, file_size, memory_size, _ = struct.unpack_from(
                "<IIQQQQQQ", self.bytes, at
            )
            yield kind, offset, file_size, address, memory_size

    def sections(self):
        names = self.section_header(self.shstrndx)
        for index in range(self.shnum):
            header = self.section_header(index)
            yield self.string(names["offset"], header["name"]), header

    def section_header(self, index):
        at = self.shoff + index * self.shentsize
        name, kind, flags, address, offset, size, link, info, _, _ = struct.unpack_from(
            "<IIQQQQIIQQ", self.bytes, at
        )
        return {"name": name, "kind": kind, "flags": flags, "address": address, "offset": offset,
                "size": size, "link": link}

    def section(self, wanted):
        for name, header in self.sections():
            if name == wanted:
                return self.bytes[header["offset"]:header["offset"] + header["size"]], header
        sys.exit(f"the file has no {wanted}")

    def string(self, start, offset):
        end = self.bytes.index(b"\0", start + offset)
        return self.bytes[start + offset:end].decode()

    def functions(self):
        symbols, header = self.section(".symtab")
        names = self.section_header(header["link"])["offset"]
        for at in range(24, len(symbols), 24):
            name, info, _, _, address, size = struct.unpack_from("<IBBHQQ", symbols, at)
            if info & 0xF == STT_FUNC:
                yield self.string(names, name), address, size


def unsigned(data, at):
    value, shift = 0, 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, at


def signed(data, at):
    value, shift = 0, 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return (value - (1 << shift) if byte & 0x40 else value), at


def string(data, at):
    end = data.index(b"\0", at)
    return data[at:end].decode(), end + 1


def entries(data, at):
    """A list of directories or files, each a dict by content type. Only the forms that Rattle writes."""
    count, at = data[at], at + 1
    formats = []
    for _ in range(count):
        content, at = unsigned(data, at)
        form, at = unsigned(data, at)
        formats.append((content, form))
    number, at = unsigned(data, at)
    found = []
    for _ in range(number):
        entry = {}
        for content, form in formats:
            if form == 0x08:
                entry[content], at = string(data, at)
            elif form == 0x0F:
                entry[content], at = unsigned(data, at)
            else:
                sys.exit(f"form {form:#x} isn't read here")
        found.append(entry)
    return found, at


def rows(data):
    """Each row of each line table: address, file, line, column, and whether it ends a sequence."""
    at = 0
    while at < len(data):
        (length,) = struct.unpack_from("<I", data, at)
        end = at + 4 + length
        version, address_size, _, header_length = struct.unpack_from("<HBBI", data, at + 4)
        if version != 5 or address_size != 8:
            sys.exit(f"a line table of version {version} isn't read here")
        at += 12
        program = at + header_length
        _, _, default_is_stmt, line_base, line_range, opcode_base = struct.unpack_from("<BBBbBB", data, at)
        lengths = data[at + 6:at + 5 + opcode_base]
        _, at = entries(data, at + 5 + opcode_base)
        files, at = entries(data, at)
        if at != program:
            sys.exit("the line table's header has another length")

        address, file, line, column = 0, 1, 1, 0
        while at < end:
            opcode, at = data[at], at + 1
            if opcode >= opcode_base:
                adjusted = opcode - opcode_base
                address += adjusted // line_range
                line += line_base + adjusted % line_range
                yield address, files[file][1], line, column, False
            elif opcode == 0:
                size, at = unsigned(data, at)
                extended = data[at]
                if extended == 1:
                    yield address, files[file][1], line, column, True
                    address, file, line, column = 0, 1, 1, 0
                elif extended == 2:
                    (address,) = struct.unpack_from("<Q", data, at + 1)
                at += size
            elif opcode == 1:
                yield address, files[file][1], line, column, False
            elif opcode == 2:
                step, at = unsigned(data, at)
                address += step
            elif opcode == 3:
                step, at = signed(data, at)
                line += step
            elif opcode == 4:
                file, at = unsigned(data, at)
            elif opcode == 5:
                column, at = unsigned(data, at)
            elif opcode == 8:
                address += (255 - opcode_base) // line_range
            elif opcode == 9:
                (step,) = struct.unpack_from("<H", data, at)
                address, at = address + step, at + 2
            else:
                for _ in range(lengths[opcode - 1]):
                    _, at = unsigned(data, at)
        at = end


def mapped(offset, file_size, address, memory_size):
    """The part of the file that a segment shows, as `Segment-byte` in the x86 model's `Elf.antt` reads
    it: whole pages, so its neighbours in the file show around it, but for the zeros after its file
    size, if it has any."""
    if file_size == 0:
        return offset, offset
    start = address // PAGE * PAGE
    if file_size < memory_size:
        end = address + file_size
    else:
        end = (address + memory_size + PAGE - 1) // PAGE * PAGE
    return offset - (address - start), offset + (end - address)


def loaded(elf):
    """What each loaded segment shows of the file, from `mapped`."""
    for kind, offset, file_size, address, memory_size in elf.segments():
        if kind == PT_LOAD:
            yield (offset, file_size, address, memory_size), mapped(offset, file_size, address, memory_size)


def line_at(elf, address):
    data, _ = elf.section(".debug_line")
    found = list(rows(data))
    for row, after in zip(found, found[1:]):
        if not row[4] and row[0] <= address < after[0]:
            return f"{row[1]}:{row[2]}:{row[3]}"
    return None


class Entry:
    """An entry of .debug_info: its place, tag, attributes, parent and children."""

    def __init__(self, at, tag, attributes, parent):
        self.at, self.tag, self.attributes, self.parent, self.children = at, tag, attributes, parent, []

    def having(self, tag):
        return [child for child in self.children if child.tag == tag]


def attribute(data, at, form):
    """Only the forms that Rattle writes."""
    if form == 0x08:
        return string(data, at)
    if form == 0x0F:
        return unsigned(data, at)
    if form == 0x0D:
        return signed(data, at)
    if form == 0x19:
        return True, at
    size = {0x01: 8, 0x05: 2, 0x07: 8, 0x0B: 1, 0x13: 4, 0x17: 4}.get(form)
    if size is None:
        sys.exit(f"form {form:#x} isn't read here")
    return int.from_bytes(data[at:at + size], "little"), at + size


def kinds(data):
    """The table of .debug_abbrev: each number's tag, whether it has children, and its attributes."""
    at, found = 0, {}
    while data[at]:
        number, at = unsigned(data, at)
        tag, at = unsigned(data, at)
        has_children, at = data[at], at + 1
        attributes = []
        while True:
            name, at = unsigned(data, at)
            form, at = unsigned(data, at)
            if name == form == 0:
                break
            attributes.append((name, form))
        found[number] = tag, has_children, attributes
    if at + 1 != len(data):
        sys.exit(".debug_abbrev goes on after its table")
    return found


class Types:
    """What .debug_info says, for one unit."""

    def __init__(self, elf):
        data, _ = elf.section(".debug_info")
        table = kinds(elf.section(".debug_abbrev")[0])
        length, version, kind, address_size, _ = struct.unpack_from("<IHBBI", data)
        if (length + 4, version, kind, address_size) != (len(data), 5, 1, 8):
            sys.exit(".debug_info isn't one compile unit of version 5")
        self.entries, parent, at = {}, None, 12
        while at < len(data):
            start = at
            number, at = unsigned(data, at)
            if number == 0:
                if parent is None:
                    sys.exit(".debug_info ends more entries than it starts")
                parent = parent.parent
                continue
            tag, has_children, attributes = table[number]
            values = {}
            for name, form in attributes:
                values[name], at = attribute(data, at, form)
            entry = Entry(start, tag, values, parent)
            self.entries[start] = entry
            if parent is not None:
                parent.children.append(entry)
            if has_children:
                parent = entry
        if parent is not None:
            sys.exit(".debug_info leaves an entry open")

    def name(self, entry):
        """With the namespaces around it. An array has no name in DWARF."""
        if entry.tag == 0x01:
            return f"[{self.type_name(entry)}; {entry.having(0x21)[0].attributes[0x37]}]"
        name, parent = entry.attributes[0x03], entry.parent
        while parent.tag == 0x39:
            name, parent = f"{parent.attributes[0x03]}::{name}", parent.parent
        return name

    def type_of(self, entry):
        return self.entries[entry.attributes[0x49]]

    def type_name(self, entry):
        return self.name(self.type_of(entry))

    def function(self, address):
        for entry in self.entries.values():
            if entry.tag == 0x2E and entry.attributes[0x11] == address:
                parameters = ", ".join(self.type_name(it) for it in entry.having(0x05))
                result = f" -> {self.type_name(entry)}" if 0x49 in entry.attributes else ""
                return f"{self.name(entry)}({parameters}){result}"
        return None

    def fields(self, entry):
        members = entry.having(0x0D)
        return "{" + ", ".join(
            f"{it.attributes[0x03]}: {self.type_name(it)} @{it.attributes[0x38]}" for it in members
        ) + "}"

    def described(self, name):
        found = [it for it in self.entries.values() if it.tag in (0x04, 0x13, 0x24) and self.name(it) == name]
        found = [it for it in found if it.parent.tag != 0x13]
        if len(found) != 1:
            sys.exit(f"{len(found)} types are named {name}")
        entry = found[0]
        size = entry.attributes.get(0x0B, "unknown")
        if entry.tag == 0x04:
            numbers = [f"{it.attributes[0x1C]} {it.attributes[0x03]}" for it in entry.having(0x28)]
            return f"{size}, {self.type_name(entry)}: {', '.join(numbers)}"
        variants = entry.having(0x33)
        if not variants:
            return f"{size} {self.fields(entry)}"
        [part] = variants
        tag = self.entries[part.attributes[0x15]] if 0x15 in part.attributes else None
        shown = []
        for variant in part.having(0x19):
            [member] = variant.having(0x0D)
            number = variant.attributes.get(0x16, "other")
            shown.append(f"{number} {member.attributes[0x03]} {self.fields(self.type_of(member))}")
        of = f"{self.type_name(tag)} @{tag.attributes[0x38]}" if tag else "no tag"
        return f"{size}, {of}: {', '.join(shown)}"


def main(arguments):
    command, path = arguments[0], arguments[1]
    elf = Elf(path)
    if command == "loaded":
        for header, (low, high) in loaded(elf):
            part = elf.bytes[low:high]
            print(" ".join(f"{number:#x}" for number in (*header, low, len(part))), hashlib.sha256(part).hexdigest())
    elif command == "prefix":
        for _, (_, high) in loaded(elf):
            if high > elf.shoff:
                sys.exit(f"a segment shows the file up to {high:#x}, past the section headers")
        print(elf.shoff)
    elif command == "unloaded":
        shown = [part for _, part in loaded(elf)]
        found = {name: header for name, header in elf.sections() if name.startswith(".debug_")}
        if sorted(found) != sorted(DEBUG_SECTIONS):
            sys.exit(f"the debug sections are {sorted(found)}")
        for name, header in found.items():
            start, end = header["offset"], header["offset"] + header["size"]
            if header["flags"] & SHF_ALLOC or any(low < end and start < high for low, high in shown):
                sys.exit(f"{name} is loaded")
            print(name)
    elif command == "line":
        for name, address, _ in elf.functions():
            if name == arguments[2]:
                print(line_at(elf, address))
                return
        sys.exit(f"no function is named {arguments[2]}")
    elif command == "function":
        for name, address, _ in elf.functions():
            if name == arguments[2]:
                print(Types(elf).function(address))
                return
        sys.exit(f"no function is named {arguments[2]}")
    elif command == "type":
        print(Types(elf).described(arguments[2]))
    elif command == "framed":
        data, _ = elf.section(".debug_frame")
        starts, at = set(), 0
        while at < len(data):
            length, common = struct.unpack_from("<II", data, at)
            if common != 0xFFFFFFFF:
                starts.add(struct.unpack_from("<Q", data, at + 8)[0])
            at += 4 + length
        for name, address, _ in elf.functions():
            if name == arguments[2]:
                print("yes" if address in starts else "no")
                return
        sys.exit(f"no function is named {arguments[2]}")
    elif command == "symbols":
        for name, address, _ in elf.functions():
            print(f"{address:#x} {name}")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])

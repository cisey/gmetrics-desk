"""Read-only PE evidence for comparing clean Windows builds; never normalize the EXE."""
import argparse
import hashlib
import json
import pathlib
import struct
import uuid


def digest(data):
    return hashlib.sha256(data).hexdigest()


def pe_info(data):
    def u16(offset):
        return struct.unpack_from("<H", data, offset)[0]

    def u32(offset):
        return struct.unpack_from("<I", data, offset)[0]

    if len(data) < 64 or data[:2] != b"MZ":
        raise ValueError("Invalid DOS header")
    pe = u32(60)
    if pe < 64 or pe + 24 > len(data) or data[pe:pe + 4] != b"PE\0\0":
        raise ValueError("Invalid PE signature")
    optional = pe + 24
    optional_size = u16(pe + 20)
    count = u16(pe + 6)
    if optional_size < 112 or optional + optional_size + count * 40 > len(data):
        raise ValueError("Truncated PE headers")
    if u16(optional) != 0x20B:
        raise ValueError("Expected PE32+")
    sections = []
    for i in range(count):
        off = optional + optional_size + i * 40
        name = data[off:off + 8].rstrip(b"\0").decode("ascii", errors="replace")
        virtual_size, address, size, raw = struct.unpack_from("<IIII", data, off + 8)
        if raw + size > len(data):
            raise ValueError("Truncated PE section")
        sections.append({
            "name": name, "virtual_size": virtual_size, "rva": address,
            "raw_offset": raw, "raw_size": size, "sha256": digest(data[raw:raw + size]),
        })

    def rva_offset(rva, size):
        for section in sections:
            relative = rva - section["rva"]
            if 0 <= relative and relative + size <= section["raw_size"]:
                return section["raw_offset"] + relative
        raise ValueError("Debug directory outside raw sections")

    debug = []
    directories = u32(optional + 108)
    if directories > 6 and optional_size >= 112 + 7 * 8:
        rva, size = struct.unpack_from("<II", data, optional + 112 + 6 * 8)
        if size:
            if size % 28:
                raise ValueError("Invalid debug directory size")
            off = rva_offset(rva, size)
            for i in range(size // 28):
                entry = off + 28 * i
                _, stamp, _, _, kind, length, _, raw = struct.unpack_from("<IIHHIIII", data, entry)
                if raw + length > len(data):
                    raise ValueError("Truncated debug data")
                payload = data[raw:raw + length]
                item = {"kind": kind, "timestamp": stamp, "size": length, "sha256": digest(payload)}
                if kind == 2 and length >= 24 and payload[:4] == b"RSDS":
                    item["pdb_guid"] = str(uuid.UUID(bytes_le=payload[4:20]))
                    item["pdb_age"] = struct.unpack_from("<I", payload, 20)[0]
                    # Paths may reveal usernames. Record only whether absolute and a hash.
                    path = payload[24:].split(b"\0", 1)[0]
                    item["pdb_path_sha256"] = digest(path)
                    item["pdb_path_absolute"] = path.startswith((b"\\", b"/")) or path[1:2] == b":"
                debug.append(item)
    return {
        "sha256": digest(data), "bytes": len(data), "machine": u16(pe + 4),
        "coff_timestamp": u32(pe + 8), "optional_checksum": u32(optional + 64),
        "sections": sections, "debug": debug,
    }


def compare(first, second):
    a, b = pe_info(first), pe_info(second)
    return {
        "identical": first == second,
        "first": a, "second": b,
        "different_byte_count_in_shared_length": sum(x != y for x, y in zip(first, second)),
        "length_difference": len(second) - len(first),
        "changed_sections": [
            {"index": i, "first": x["name"], "second": y["name"]}
            for i, (x, y) in enumerate(zip(a["sections"], b["sections"]))
            if x != y
        ],
        "section_count_changed": len(a["sections"]) != len(b["sections"]),
        "scope": "Diagnostic only; raw EXE equality is the acceptance criterion.",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("first", type=pathlib.Path)
    parser.add_argument("second", type=pathlib.Path)
    parser.add_argument("--output", required=True, type=pathlib.Path)
    args = parser.parse_args()
    report = compare(args.first.read_bytes(), args.second.read_bytes())
    args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "identical": report["identical"],
        "changed_sections": report["changed_sections"],
        "different_byte_count_in_shared_length": report["different_byte_count_in_shared_length"],
        "length_difference": report["length_difference"],
    }))


if __name__ == "__main__":
    main()

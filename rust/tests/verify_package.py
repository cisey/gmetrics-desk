"""Offline preview package verification. No extraction, network or executable launch."""
import argparse
import hashlib
import json
import pathlib
import re
import stat
import struct
import sys
import zipfile

MEMBERS = {
    "BUILD_COMMIT.txt", "Cargo.lock", "SHA256SUMS.txt",
    "gmetrics-desk.exe", "WINDOWS_TEST.md",
}
MAX_TOTAL = 128 * 1024 * 1024


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def verify_members(files, expected_commit):
    if set(files) != MEMBERS:
        raise ValueError("Unexpected package contents")
    if not re.fullmatch(r"[0-9a-f]{40}", expected_commit):
        raise ValueError("Expected full lowercase commit SHA")
    lines = files["BUILD_COMMIT.txt"].decode("ascii").splitlines()
    if not lines or lines[0].strip() != expected_commit:
        raise ValueError("Build commit mismatch")
    manifest = files["SHA256SUMS.txt"].decode("ascii")
    match = re.fullmatch(r"([0-9a-fA-F]{64})  gmetrics-desk\.exe\r?\n?", manifest)
    if not match:
        raise ValueError("Invalid EXE hash manifest")
    exe = files["gmetrics-desk.exe"]
    digest = sha256(exe)
    if digest != match.group(1).lower():
        raise ValueError("EXE SHA256 mismatch")
    if len(exe) < 64 or exe[:2] != b"MZ":
        raise ValueError("Invalid PE header")
    offset = struct.unpack_from("<I", exe, 60)[0]
    if offset < 64 or offset + 26 > len(exe) or exe[offset:offset + 4] != b"PE\0\0":
        raise ValueError("Invalid PE signature")
    if struct.unpack_from("<H", exe, offset + 4)[0] != 0x8664:
        raise ValueError("Not an x64 PE")
    if struct.unpack_from("<H", exe, offset + 24)[0] != 0x20B:
        raise ValueError("Not a PE32+ executable")
    return {"commit": expected_commit, "exe_sha256": digest,
            "exe_bytes": len(exe), "lock_sha256": sha256(files["Cargo.lock"]),
            "members": sorted(files)}


def verify_directory(path, expected_commit):
    children = list(path.iterdir())
    if {p.name for p in children} != MEMBERS:
        raise ValueError("Unexpected directory contents")
    if any(p.is_symlink() or not p.is_file() for p in children):
        raise ValueError("Non-regular package member")
    if sum(p.stat().st_size for p in children) > MAX_TOTAL:
        raise ValueError("Package exceeds size limit")
    return verify_members({p.name: p.read_bytes() for p in children}, expected_commit)


def verify_zip(path, expected_commit, expected_zip_sha256):
    if not re.fullmatch(r"[0-9a-fA-F]{64}", expected_zip_sha256):
        raise ValueError("Expected external ZIP SHA256 is required")
    if path.stat().st_size > MAX_TOTAL:
        raise ValueError("Archive exceeds size limit")
    data = path.read_bytes()
    digest = sha256(data)
    if digest != expected_zip_sha256.lower():
        raise ValueError("ZIP SHA256 mismatch")
    # Verify the same bytes that were hashed, not a reopened path.
    import io
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        members = archive.infolist()
        if len(members) != len(MEMBERS) or {m.filename for m in members} != MEMBERS:
            raise ValueError("Unexpected or duplicate ZIP members")
        if any(m.is_dir() or stat.S_ISLNK(m.external_attr >> 16) for m in members):
            raise ValueError("Non-regular ZIP member")
        if sum(m.file_size for m in members) > MAX_TOTAL:
            raise ValueError("Uncompressed package exceeds size limit")
        files = {m.filename: archive.read(m) for m in members}
    result = verify_members(files, expected_commit)
    result["zip_sha256"] = digest
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=pathlib.Path)
    parser.add_argument("--commit", required=True)
    parser.add_argument("--zip-sha256")
    args = parser.parse_args()
    try:
        if args.path.is_dir():
            if args.zip_sha256:
                raise ValueError("ZIP digest applies only to a ZIP file")
            result = verify_directory(args.path, args.commit)
        else:
            result = verify_zip(args.path, args.commit, args.zip_sha256 or "")
    except (OSError, ValueError, zipfile.BadZipFile, RuntimeError) as error:
        print(f"Package verification FAILED: {error}", file=sys.stderr)
        return 1
    print(json.dumps(result, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())

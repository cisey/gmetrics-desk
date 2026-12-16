"""Tests for the offline package checker, including deliberately damaged inputs."""
import pathlib
import struct
import tempfile
import unittest
import warnings
import zipfile

from verify_package import sha256, verify_directory, verify_zip

COMMIT = "a" * 40


def fixture():
    # Synthetic PE headers only; deliberately not a runnable executable.
    exe = bytearray(128)
    exe[:2] = b"MZ"
    struct.pack_into("<I", exe, 60, 64)
    exe[64:68] = b"PE\0\0"
    struct.pack_into("<H", exe, 68, 0x8664)
    struct.pack_into("<H", exe, 88, 0x20B)
    exe = bytes(exe)
    return {
        "BUILD_COMMIT.txt": (COMMIT + "\nfixture toolchain\n").encode("ascii"),
        "Cargo.lock": b"fixture lock",
        "WINDOWS_TEST.md": b"fixture instructions",
        "gmetrics-desk.exe": exe,
        "SHA256SUMS.txt": (sha256(exe) + "  gmetrics-desk.exe\n").encode("ascii"),
    }


class PackageVerifierTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)

    def archive(self, files, duplicate=None):
        path = self.root / "fixture.zip"
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
            for name, data in files.items():
                archive.writestr(name, data)
            if duplicate:
                with warnings.catch_warnings():
                    warnings.simplefilter("ignore", UserWarning)
                    archive.writestr(duplicate, b"duplicate")
        return path, sha256(path.read_bytes())

    def test_valid_zip_and_directory(self):
        files = fixture()
        path, digest = self.archive(files)
        result = verify_zip(path, COMMIT, digest)
        self.assertEqual(result["exe_sha256"], sha256(files["gmetrics-desk.exe"]))
        folder = self.root / "package"
        folder.mkdir()
        for name, data in files.items():
            (folder / name).write_bytes(data)
        self.assertEqual(verify_directory(folder, COMMIT)["members"], sorted(files))

    def test_wrong_external_hash_or_commit(self):
        path, digest = self.archive(fixture())
        with self.assertRaisesRegex(ValueError, "ZIP SHA256"):
            verify_zip(path, COMMIT, "0" * 64)
        with self.assertRaisesRegex(ValueError, "Build commit"):
            verify_zip(path, "b" * 40, digest)

    def test_modified_exe_and_manifest(self):
        files = fixture()
        files["gmetrics-desk.exe"] += b"changed"
        path, digest = self.archive(files)
        with self.assertRaisesRegex(ValueError, "EXE SHA256"):
            verify_zip(path, COMMIT, digest)
        files = fixture()
        files["SHA256SUMS.txt"] += b"extra"
        path, digest = self.archive(files)
        with self.assertRaisesRegex(ValueError, "manifest"):
            verify_zip(path, COMMIT, digest)

    def test_unexpected_traversal_duplicate_and_missing(self):
        files = fixture()
        files["../token.json"] = b"not a real secret"
        path, digest = self.archive(files)
        with self.assertRaisesRegex(ValueError, "ZIP members"):
            verify_zip(path, COMMIT, digest)
        path, digest = self.archive(fixture(), "Cargo.lock")
        with self.assertRaisesRegex(ValueError, "ZIP members"):
            verify_zip(path, COMMIT, digest)
        files = fixture()
        del files["WINDOWS_TEST.md"]
        path, digest = self.archive(files)
        with self.assertRaisesRegex(ValueError, "ZIP members"):
            verify_zip(path, COMMIT, digest)

    def test_hash_consistent_wrong_architecture(self):
        files = fixture()
        exe = bytearray(files["gmetrics-desk.exe"])
        struct.pack_into("<H", exe, 68, 0x14C)
        files["gmetrics-desk.exe"] = bytes(exe)
        files["SHA256SUMS.txt"] = (sha256(exe) + "  gmetrics-desk.exe\n").encode("ascii")
        path, digest = self.archive(files)
        with self.assertRaisesRegex(ValueError, "x64"):
            verify_zip(path, COMMIT, digest)


if __name__ == "__main__":
    unittest.main()

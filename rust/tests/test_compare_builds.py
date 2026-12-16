import struct
import unittest

from compare_builds import compare, pe_info


def fixture(stamp=1, value=7):
    data = bytearray(512)
    data[:2] = b"MZ"
    struct.pack_into("<I", data, 60, 64)
    data[64:68] = b"PE\0\0"
    struct.pack_into("<HHI", data, 68, 0x8664, 1, stamp)
    struct.pack_into("<H", data, 84, 112)
    struct.pack_into("<H", data, 88, 0x20B)
    section = 88 + 112
    data[section:section + 8] = b".text\0\0\0"
    struct.pack_into("<IIII", data, section + 8, 16, 4096, 16, 256)
    data[256] = value
    return bytes(data)


class BuildEvidenceTests(unittest.TestCase):
    def test_identical(self):
        data = fixture()
        self.assertTrue(compare(data, data)["identical"])

    def test_header_change_is_not_identical(self):
        result = compare(fixture(1), fixture(2))
        self.assertFalse(result["identical"])
        self.assertEqual(result["changed_sections"], [])
        self.assertNotEqual(result["first"]["coff_timestamp"], result["second"]["coff_timestamp"])

    def test_section_change(self):
        result = compare(fixture(value=7), fixture(value=8))
        self.assertFalse(result["identical"])
        self.assertEqual(result["changed_sections"][0]["first"], ".text")
        self.assertEqual(result["different_byte_count_in_shared_length"], 1)

    def test_truncated_section(self):
        with self.assertRaisesRegex(ValueError, "Truncated PE section"):
            pe_info(fixture()[:260])


if __name__ == "__main__":
    unittest.main()

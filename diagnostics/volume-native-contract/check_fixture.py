"""Exercise the diagnostic DLL exports in this Python process."""

import ctypes
from pathlib import Path
import unittest


DLL = Path(__file__).resolve().parent / "target/x86_64-pc-windows-gnu/release/fixture.dll"
FIXTURE = ctypes.CDLL(str(DLL))
REPLY = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t)
FIXTURE.sunbird_native_init.argtypes = [ctypes.POINTER(ctypes.c_uint32)]
FIXTURE.sunbird_native_init.restype = ctypes.c_int
FIXTURE.sunbird_native_unload.argtypes = []
FIXTURE.sunbird_native_unload.restype = None
FIXTURE.fixture_status.argtypes = [ctypes.c_char_p, ctypes.c_size_t, REPLY, ctypes.c_void_p]
FIXTURE.fixture_status.restype = None
REQUEST = b"\x00\x7f\xff"


def call(payload):
    replies = []

    @REPLY
    def reply(_slot, data, size):
        replies.append(ctypes.string_at(data, size))

    FIXTURE.fixture_status(payload, len(payload) if payload is not None else 3, reply, None)
    return replies


class FixtureContract(unittest.TestCase):
    def setUp(self):
        FIXTURE.sunbird_native_unload()

    def tearDown(self):
        FIXTURE.sunbird_native_unload()

    def initialize(self):
        self.assertEqual(FIXTURE.sunbird_native_init(ctypes.byref(ctypes.c_uint32(1))), 0)

    def test_inactive(self):
        self.assertEqual(call(REQUEST), [])

    def test_invalid_abi(self):
        self.assertEqual(FIXTURE.sunbird_native_init(None), 1)
        self.assertEqual(FIXTURE.sunbird_native_init(ctypes.byref(ctypes.c_uint32(2))), 1)
        self.assertEqual(call(REQUEST), [])

    def test_status(self):
        self.initialize()
        self.assertEqual(call(REQUEST), [b"ok"])

    def test_invalid_request(self):
        self.initialize()
        for payload in (None, b"", REQUEST[:-1], b"\x00\x7f\x00"):
            with self.subTest(payload=payload):
                self.assertEqual(call(payload), [])

    def test_cleanup_and_reinitialize(self):
        self.initialize()
        FIXTURE.sunbird_native_unload()
        FIXTURE.sunbird_native_unload()
        self.assertEqual(call(REQUEST), [])
        self.initialize()
        self.assertEqual(call(REQUEST), [b"ok"])

    def test_no_early_export(self):
        with self.assertRaises(AttributeError):
            FIXTURE.sunbird_native_early


if __name__ == "__main__":
    unittest.main(verbosity=2)

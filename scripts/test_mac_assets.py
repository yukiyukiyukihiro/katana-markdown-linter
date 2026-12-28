import hashlib
import tempfile
import unittest
from pathlib import Path

from scripts.ci.mac_assets import TARGET, manifest


class MacAssetsTest(unittest.TestCase):
    def test_manifest_hashes_and_checksums_expected_assets(self) -> None:
        version = "v0.21.0"
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            for name in ("kml", "kml-mcp", "kml-mcp-remote"):
                archive = directory / f"{name}-{version}-{TARGET}.tar.gz"
                archive.write_bytes(name.encode())
                digest = hashlib.sha256(archive.read_bytes()).hexdigest()
                (directory / f"{archive.name}.sha256").write_text(
                    f"{digest}  {archive.name}\n", encoding="utf-8"
                )
            result = manifest(directory, version)
            self.assertEqual(len(result), 6)
            self.assertEqual(result[f"kml-{version}-{TARGET}.tar.gz"], hashlib.sha256(b"kml").hexdigest())

            archive.write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "checksum mismatch"):
                manifest(directory, version)
            archive.unlink()
            with self.assertRaisesRegex(ValueError, "regular file"):
                manifest(directory, version)

    def test_manifest_rejects_non_v_version_and_bad_checksum(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            with self.assertRaises(ValueError):
                manifest(directory, "0.21.0")


if __name__ == "__main__":
    unittest.main()

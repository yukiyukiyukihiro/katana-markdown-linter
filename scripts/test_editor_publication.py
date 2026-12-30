"""Unit contracts for editor publication state and evidence gates."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent / "release"))
import editor_publication as publication


class PublicationContractTests(unittest.TestCase):
    def test_flags_reject_invalid_values(self):
        with self.assertRaises(ValueError):
            publication.flags({"PUBLISH_VSCODE_EXTENSION": "yes"})

    def test_require_evidence_rejects_missing_capability_and_dogfood(self):
        with self.assertRaises(ValueError):
            publication.require_evidence("- [ ] 4.3 missing", "")

    def test_gate_requires_the_manual_release_context_without_credentials(self):
        version = publication.tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
        workflow = "yukiyukiyukihiro/katana-markdown-linter/.github/workflows/editor-publication.yml"
        env = {
            "PUBLISH_VSCODE_EXTENSION": "true",
            "PUBLISH_ZED_EXTENSION": "false",
            "GITHUB_ACTIONS": "true",
            "GITHUB_EVENT_NAME": "workflow_dispatch",
            "GITHUB_WORKFLOW_REF": workflow + "@refs/heads/master",
        }
        publication.gate(version, env)
        for key, value in (("GITHUB_ACTIONS", "false"), ("GITHUB_EVENT_NAME", "push"),
                           ("GITHUB_WORKFLOW_REF", workflow + "@refs/heads/other"),
                           ("GITHUB_WORKFLOW_REF", "other/" + workflow + "@refs/heads/master")):
            with self.subTest(key=key, value=value), self.assertRaisesRegex(ValueError, "manual"):
                publication.gate(version, {**env, key: value, "VSCE_PAT": "unused"})

    def test_missing_registry_match_is_recorded_as_failed(self):
        with tempfile.TemporaryDirectory() as directory:
            destination = Path(directory) / "channel.json"
            with self.assertRaisesRegex(ValueError, "verification failed"):
                publication.verify("0.21.0", {"PUBLISH_VSCODE_EXTENSION": "true"},
                                   {"vscode": lambda _: False}, destination, allow_deferred=True)
            row = json.loads(destination.read_text())["vscode"]
            self.assertEqual(row["state"], "failed")
            self.assertIn("channel v0.21.0", row["command"])
            self.assertTrue(row["checked_at"])

    def test_target_rejects_each_existing_editor_version(self):
        for editor in ("zed", "vscode"):
            with self.subTest(editor=editor), self.assertRaisesRegex(ValueError, "already published"):
                publication.check_target("0.21.0", {editor: lambda version: version == "0.21.0"})

    def test_verify_records_deferred_states(self):
        with tempfile.TemporaryDirectory() as directory:
            destination = Path(directory) / "editors.json"
            publication.verify(
                "0.21.0",
                {},
                {"vscode": lambda _: True, "zed": lambda _: True},
                destination,
            )
            report = json.loads(destination.read_text(encoding="utf-8"))
            self.assertEqual(report["vscode"]["state"], "deferred")
            self.assertEqual(report["zed"]["state"], "deferred")

    def test_partial_publication_is_rejected_after_recording_states(self):
        with tempfile.TemporaryDirectory() as directory:
            destination = Path(directory) / "editors.json"
            with self.assertRaises(ValueError):
                publication.verify(
                    "0.21.0",
                    {"PUBLISH_VSCODE_EXTENSION": "true", "PUBLISH_ZED_EXTENSION": "false"},
                    {"vscode": lambda _: True, "zed": lambda _: False},
                    destination,
                )
            report = json.loads(destination.read_text(encoding="utf-8"))
            self.assertEqual(report["vscode"]["state"], "published")
            self.assertEqual(report["zed"]["state"], "deferred")


if __name__ == "__main__":
    unittest.main()

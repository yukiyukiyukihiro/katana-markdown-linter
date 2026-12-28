"""Check the manual release path and keep credentials out of the build."""

from pathlib import Path
import re
import unittest

WORKFLOW = Path(".github/workflows/editor-publication.yml").read_text(encoding="utf-8")


class EditorWorkflowTests(unittest.TestCase):
    def test_only_dispatch_can_publish(self):
        header = WORKFLOW.split("permissions:")[0]
        self.assertEqual(re.findall(r"^  (\w+):", header, re.M), ["workflow_dispatch"])
        self.assertIn("github.ref == 'refs/heads/master'", WORKFLOW)
        self.assertEqual(header.count("default: false"), 2)
        for name in ("publish_vscode_extension", "publish_zed_extension", "zed_extension_publication_pr_url"):
            self.assertIn(f"{name.upper()}: " + "${{ inputs." + name + " }}", WORKFLOW)
        self.assertNotIn("vsce publish", Path(".github/workflows/release.yml").read_text(encoding="utf-8"))

    def test_only_verified_sources_and_package_are_published(self):
        markers = ("verify-version.sh", "verify-tag-verified.sh", "gh release view", "git diff --exit-code",
                   "just editor-publish-gate", "vscode-target", "just editor-extension-check",
                   "vsce publish --packagePath", "editor_publication.py channel", "channel.json")
        offsets = [WORKFLOW.index(marker) for marker in markers]
        self.assertEqual(sorted(offsets), offsets)
        self.assertEqual(WORKFLOW.count("vsce publish"), 1)
        self.assertIn("persist-credentials: false", WORKFLOW)
        for ref in re.findall(r"uses: [^@]+@([^\s]+)", WORKFLOW):
            self.assertRegex(ref, "^[a-f0-9]{40}$")

    def test_no_marketplace_credentials_in_tests_or_other_steps(self):
        self.assertNotIn("id-token", WORKFLOW)
        self.assertNotIn("ZED_EXTENSION_TOKEN", WORKFLOW)
        steps = WORKFLOW.split("\n      - ")
        privileged = [step for step in steps if "secrets." in step]
        self.assertEqual(len(privileged), 2)
        self.assertIn("just editor-publish-gate", privileged[0])
        self.assertIn("if: inputs.publish_vscode_extension", privileged[1])
        self.assertIn("vsce publish --packagePath", privileged[1])
        for step in privileged:
            self.assertIn("secrets.VSCE_PAT", step)
            self.assertNotIn("npm ci", step)

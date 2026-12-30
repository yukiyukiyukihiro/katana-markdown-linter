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
        self.assertEqual(header.count("default: false"), 3)
        for name in ("publish_vscode_extension", "publish_zed_extension", "zed_extension_publication_pr_url"):
            self.assertIn(f"{name.upper()}: " + "${{ inputs." + name + " }}", WORKFLOW)
        self.assertNotIn("vsce publish", Path(".github/workflows/release.yml").read_text(encoding="utf-8"))

    def test_only_verified_sources_and_package_are_published(self):
        markers = ("verify-version.sh", "verify-tag-verified.sh", "gh release view", "git diff --exit-code",
                   "just editor-publish-gate", "vscode-target", "just editor-extension-check",
                   "vsce publish --oidc --packagePath", "editor_publication.py channel", "channel.json")
        offsets = [WORKFLOW.index(marker) for marker in markers]
        self.assertEqual(sorted(offsets), offsets)
        self.assertEqual(WORKFLOW.count("vsce publish"), 1)
        self.assertIn("persist-credentials: false", WORKFLOW)
        for ref in re.findall(r"uses: [^@]+@([^\s]+)", WORKFLOW):
            self.assertRegex(ref, "^[a-f0-9]{40}$")

    def test_only_marketplace_job_gets_oidc(self):
        prepare, rest = WORKFLOW.split("\n  marketplace:\n")
        marketplace, verify = rest.split("\n  verify:\n")
        self.assertNotIn("id-token", prepare + verify)
        self.assertNotIn("secrets.", WORKFLOW)
        self.assertNotIn("VSCE_PAT", WORKFLOW)
        self.assertNotIn("ZED_EXTENSION_TOKEN", WORKFLOW)
        self.assertIn("needs: prepare", marketplace)
        self.assertIn("if: github.ref == 'refs/heads/master' && "
                      "(inputs.publish_vscode_extension || inputs.verify_vscode_identity)\n", marketplace)
        self.assertIn("environment: vscode-marketplace", marketplace)
        self.assertIn("permissions:\n      contents: read\n      id-token: write\n", marketplace)
        self.assertNotIn("publish_zed_extension", marketplace)
        self.assertNotIn("just ", marketplace)
        self.assertIn("npm ci --ignore-scripts", marketplace)
        self.assertIn("needs: [prepare, marketplace]", verify)
        self.assertIn("!cancelled()", verify)
        self.assertIn("(inputs.publish_vscode_extension || inputs.publish_zed_extension)", verify)
        self.assertIn("editor_publication.py channel", verify)

    def test_zed_gitlink_checks_have_the_release_tag_in_both_jobs(self):
        prepare, rest = WORKFLOW.split("\n  marketplace:\n")
        verify = rest.split("\n  verify:\n")[1]
        for job, check in ((prepare, "editor-publish-gate"), (verify, "editor_publication.py channel")):
            checkout = job.split("uses: actions/checkout@")[1].split("\n      - ")[0]
            self.assertIn("fetch-depth: 0", checkout)
            self.assertLess(job.index("fetch-depth: 0"), job.index(check))

    def test_only_the_tested_vsix_can_be_uploaded(self):
        prepare, rest = WORKFLOW.split("\n  marketplace:\n")
        self.assertIn("just coverage-blocking", prepare)
        self.assertIn("sha256sum target/vscode/katana-markdown-linter.vsix", prepare)
        self.assertIn("digest: ${{ steps.package.outputs.digest }}", prepare)
        self.assertIn("name: tested-vsix", prepare)
        markers = ("actions/download-artifact@", "name: tested-vsix", "needs.prepare.outputs.digest",
                   "sha256sum --check --strict", "vscode-target", "vsce publish --oidc --packagePath")
        self.assertEqual([rest.index(k) for k in markers], sorted(rest.index(k) for k in markers))
        self.assertNotIn("--skip-duplicate", WORKFLOW)
        self.assertNotIn("vsce package", rest)

    def test_identity_check_never_uploads(self):
        self.assertIn("if: inputs.verify_vscode_identity && (inputs.publish_vscode_extension || "
                      "inputs.publish_zed_extension)\n        run: exit 1", WORKFLOW)
        steps = WORKFLOW.split("\n      - ")
        probe, = (step for step in steps if "getOIDCCredential" in step)
        self.assertIn("if: inputs.verify_vscode_identity", probe)
        self.assertIn("getOIDCCredential('HiroyukiFuruno')", probe)
        self.assertNotIn("vsce publish", probe)
        publish, = (step for step in steps if "vsce publish" in step)
        self.assertIn("if: inputs.publish_vscode_extension && !inputs.verify_vscode_identity", publish)

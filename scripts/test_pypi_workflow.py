"""Contract for the job that holds the PyPI environment and OIDC permission."""
import re
import unittest
from pathlib import Path


class PyPIWorkflowTests(unittest.TestCase):
    def setUp(self):
        self.workflow = Path(".github/workflows/release.yml").read_text()
        self.build = Path(".github/actions/release-pypi/action.yml").read_text()
        self.job = self.workflow.split("\n  publish-pypi-wrapper:\n", 1)[1]

    def test_publisher_runs_directly_after_verification(self):
        publisher = "uses: pypa/gh-action-pypi-publish@"
        self.assertNotIn(publisher, self.build)
        self.assertEqual(self.workflow.count(publisher), 1)
        self.assertRegex(self.job, re.escape(publisher) + r"[0-9a-f]{40}\s")
        self.assertLess(self.job.index("uses: ./.github/actions/release-pypi"), self.job.index(publisher))
        self.assertLess(self.build.index("verify-pypi-target.sh"), self.build.index("python3 -m build"))
        self.assertIn("just pypi-package-check", self.build)
        self.assertIn("environment: pypi", self.job)
        self.assertIn("id-token: write", self.job)
        self.assertIn("packages-dir: wrappers/python/dist/", self.job)

    def test_recovery_is_opt_in_and_skips_the_core_release(self):
        inputs = self.workflow.split("recover_pypi_only:", 1)[1].split("      version:", 1)[0]
        self.assertIn("default: false", inputs)
        jobs = self.workflow.split("jobs:", 1)[1]
        binaries, rest = jobs.split("\n  release:\n", 1)
        self.assertIn("github.event_name == 'workflow_dispatch' && !inputs.recover_pypi_only", binaries)
        self.assertIn("needs: binary-artifacts", rest.split("\n  release-cleanup:", 1)[0])
        self.assertIn("needs.release.result == 'success'", self.job)
        self.assertIn("github.event_name == 'workflow_dispatch' && github.ref == 'refs/heads/master'", self.job)
        self.assertIn("inputs.recover_pypi_only && needs.release.result == 'skipped'", self.job)
        for flag in ("publish_crate", "publish_npm_wrapper", "publish_pypi_wrapper"):
            self.assertIn("!inputs." + flag, self.job)

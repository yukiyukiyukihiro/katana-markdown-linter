"""Reject invalid publication metadata before the first binary is built."""

import os
import subprocess
import sys
import unittest
from pathlib import Path

from scripts.release.mcp_identity import (
    REPOSITORY,
    REPOSITORY_ID,
    REPOSITORY_URL,
    SERVER,
    identity_violations,
    publisher_violations,
)


class PublicationIdentity(unittest.TestCase):
    def setUp(self):
        self.server = {
            "name": SERVER,
            "repository": {"url": REPOSITORY_URL, "source": "github", "id": REPOSITORY_ID},
        }

    def test_consistent_metadata(self):
        self.assertEqual(identity_violations(self.server), [])

    def test_previous_github_owner_is_not_authorized(self):
        stale = dict(self.server, name="io.github.HiroyukiFuruno/kml")
        self.assertIn(SERVER, identity_violations(stale)[0])

    def test_reject_different_repository_metadata(self):
        for key in ("id", "url", "source"):
            repository = self.server["repository"].copy()
            repository[key] = "unrelated"
            self.assertTrue(identity_violations(dict(self.server, repository=repository)))
        self.assertTrue(identity_violations(dict(self.server, repository=None)))


class ReleasePublisher(unittest.TestCase):
    def setUp(self):
        self.publisher = {"GITHUB_REPOSITORY": REPOSITORY, "GITHUB_REPOSITORY_ID": REPOSITORY_ID}
        self.fork = {"GITHUB_REPOSITORY": "fork/katana-markdown-linter", "GITHUB_REPOSITORY_ID": "99"}

    def test_missing_or_different_github_repository(self):
        for key in self.publisher:
            env = self.publisher.copy()
            del env[key]
            self.assertTrue(publisher_violations(env))
            env[key] = "other"
            self.assertTrue(publisher_violations(env))

    def resolve(self, job, publisher):
        env = dict(os.environ, GITHUB_ACTIONS="true", GITHUB_JOB=job, **publisher)
        env.pop("GITHUB_OUTPUT", None)
        bash = "bash"
        if sys.platform == "win32":
            bash = str(Path(os.environ["ProgramFiles"]) / "Git" / "bin" / "bash.exe")
        return subprocess.run(
            [bash, "scripts/release/resolve-release-version.sh", "workflow_dispatch"],
            env=env, capture_output=True, text=True,
        )

    def test_fork_can_validate_without_publishing(self):
        result = self.resolve("preflight", self.fork)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_only_the_publisher_can_prepare_release(self):
        rejected = self.resolve("release", self.fork)
        self.assertNotEqual(rejected.returncode, 0)
        self.assertIn("GITHUB_REPOSITORY_ID", rejected.stderr, rejected.stdout + rejected.stderr)
        allowed = self.resolve("release", self.publisher)
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)

    def test_release_job_checks_identity_before_tagging(self):
        workflow = Path(".github/workflows/release.yml").read_text()
        release = workflow.split("\n  release:\n", 1)[1].split("\n  release-cleanup:", 1)[0]
        self.assertLess(release.index("resolve-release-version.sh"), release.index("release-sign"))
        sign = Path(".github/actions/release-sign/action.yml").read_text()
        self.assertIn("scripts/release/assert-tag-safe.sh", sign)

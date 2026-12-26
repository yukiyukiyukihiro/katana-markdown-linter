"""Reject invalid publication metadata before the first binary is built."""

import unittest

from scripts.release.mcp_identity import REPOSITORY, REPOSITORY_ID, REPOSITORY_URL, SERVER, identity_violations


class PublicationIdentity(unittest.TestCase):
    def setUp(self):
        self.actions = {
            "GITHUB_ACTIONS": "true",
            "GITHUB_REPOSITORY": REPOSITORY,
            "GITHUB_REPOSITORY_ID": REPOSITORY_ID,
        }
        self.server = {
            "name": SERVER,
            "repository": {"url": REPOSITORY_URL, "source": "github", "id": REPOSITORY_ID},
        }

    def test_consistent_metadata(self):
        self.assertEqual(identity_violations(self.server, {}), [])
        self.assertEqual(identity_violations(self.server, self.actions), [])

    def test_previous_github_owner_is_not_authorized(self):
        stale = dict(self.server, name="io.github.HiroyukiFuruno/kml")
        for env in ({}, self.actions):
            self.assertIn(SERVER, identity_violations(stale, env)[0])

    def test_missing_or_different_github_repository(self):
        for key in ("GITHUB_REPOSITORY", "GITHUB_REPOSITORY_ID"):
            env = self.actions.copy()
            del env[key]
            self.assertTrue(identity_violations(self.server, env))
            env[key] = "other"
            self.assertTrue(identity_violations(self.server, env))

    def test_reject_different_repository_metadata(self):
        for key in ("id", "url", "source"):
            repository = self.server["repository"].copy()
            repository[key] = "unrelated"
            self.assertTrue(identity_violations(dict(self.server, repository=repository), self.actions))
        self.assertTrue(identity_violations(dict(self.server, repository=None), self.actions))

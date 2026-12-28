"""Verify trust, revision, artifact and time binding before using local evidence."""
import sys
import unittest
from unittest import mock
from pathlib import Path
from scripts.test_mac_checks import report

sys.path.insert(0, str(Path(__file__).parent / "ci"))
import mac_evidence
import mac_receipt as receipt


def target():
    return receipt.binding(111, "b" * 40, "a" * 40, "f" * 40)


def evidence():
    return dict(target=target(), started=42, finished=99, checks=report(),
                assets={name: "f" * 64 for name in receipt.mac_assets.expected_files(target()["version"])})


def entry(data):
    return {"user": {"id": receipt.OWNER, "type": "User"}, "body": receipt.encode(data)}


class ReceiptTests(unittest.TestCase):
    def test_author_and_target_must_match(self):
        data = evidence()
        comment = entry(data)
        self.assertEqual(receipt.choose([comment], target(), 111)[1], data)
        for field in ("pr", "tree", "head", "base", "repo", "version", "lock"):
            with self.subTest(field=field), self.assertRaises(ValueError):
                receipt.choose([comment], dict(target(), **{field: "other"}), 111)
        for uid, kind in [(receipt.OWNER, "Bot"), (0, "User")]:
            with self.assertRaises(ValueError):
                receipt.choose([dict(comment, user={"id": uid, "type": kind})], target(), 111)

    def test_stale_or_missing_binaries_and_future_measurements_fail(self):
        for now in (receipt.MAX_AGE + 200, 0):
            with self.assertRaises(ValueError):
                receipt.choose([entry(evidence())], target(), now)
        data = evidence()
        data["assets"].popitem()
        with self.assertRaises(ValueError):
            receipt.choose([entry(data)], target(), 111)

    def test_merge_parent_order_and_actual_tree(self):
        data = target()
        repo = {"full_name": receipt.REPO}
        pr = dict(number=111, merged_at="now", merge_commit_sha="merge",
                  base=dict(sha=data["base"], ref="master", repo=repo),
                  head=dict(sha=data["head"], repo=repo))
        parents = [data["base"], data["head"]]
        self.assertEqual(receipt.context(pr, "merge", data["tree"], parents, True), data)
        for sha, revisions in [("merge", parents[::-1]), ("other", parents), ("merge", parents[1:])]:
            with self.assertRaises(ValueError):
                receipt.context(pr, sha, data["tree"], revisions, True)


class StagingTests(unittest.TestCase):
    def setUp(self):
        self.data = evidence()
        self.version = self.data["target"]["version"]
        self.info = dict(draft=True, author={"id": receipt.OWNER},
                         target_commitish=self.data["target"]["head"], assets=[])
        self.uploaded = dict(self.info, assets=[
            {"name": name, "digest": "sha256:" + digest}
            for name, digest in self.data["assets"].items()
        ])
        self.call = self.start_patch("call")
        self.lookup = self.start_patch("release_info")
        self.sleep = self.start_patch("time.sleep")

    def start_patch(self, name):
        patch = mock.patch("mac_evidence." + name)
        self.addCleanup(patch.stop)
        return patch.start()

    def stage(self):
        mac_evidence.stage(self.data, Path("assets"), "release/" + self.version)

    def mutations(self):
        return [item.args[2] for item in self.call.call_args_list if item.args[0] == "gh"]

    def test_new_draft_becomes_visible_without_duplicate_creation(self):
        self.lookup.side_effect = [None, None, None, self.info, self.uploaded]
        self.stage()
        self.assertEqual(self.mutations(), ["create", "upload"])
        self.assertEqual(self.sleep.call_count, 2)

    def test_new_draft_never_appears(self):
        self.lookup.return_value = None
        with self.assertRaisesRegex(ValueError, "not visible"):
            self.stage()
        self.assertEqual(self.lookup.call_count, 4)
        self.assertEqual(self.mutations(), ["create"])

    def test_visible_mismatches_or_api_errors_are_never_retried(self):
        for change in ({"author": {"id": 0}}, {"draft": False}, {"target_commitish": "other"},
                       {"assets": [{"name": "unknown"}]}, None):
            with self.subTest(change=change):
                self.call.reset_mock()
                self.lookup.reset_mock()
                item = dict(self.info, **change) if change else OSError("network")
                self.lookup.side_effect = [None, item]
                with self.assertRaises(ValueError if change else OSError):
                    self.stage()
                self.assertEqual(self.lookup.call_count, 2)
                self.sleep.assert_not_called()
                self.assertEqual(self.mutations(), ["create"])

    def test_existing_draft_goes_straight_to_upload(self):
        self.lookup.side_effect = [self.info, self.uploaded]
        self.stage()
        self.assertEqual(self.mutations(), ["upload"])
        self.sleep.assert_not_called()

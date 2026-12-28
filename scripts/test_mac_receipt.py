"""Verify trust, revision, artifact and time binding before using local evidence."""
import sys
import unittest
from pathlib import Path
from scripts.test_mac_checks import report

sys.path.insert(0, str(Path(__file__).parent / "ci"))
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

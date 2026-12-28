"""Tests for strict editor registry publication checks."""

import subprocess
from unittest.mock import patch
import unittest

from scripts.release.editor_registries import (
    _pr_number,
    RegistryError,
    verify_zed_pr,
    parse_vscode_versions,
    parse_zed_registry,
    vscode_published,
)


class EditorRegistryParserTests(unittest.TestCase):
    def test_vscode_parser_accepts_all_versions(self):
        payload = {"results": [{"extensions": [{"publisher": "HiroyukiFuruno", "extensionName": "vscode-katana-markdown-linter", "versions": [{"version": "0.20.0"}, {"version": "0.21.0"}]}]}]}
        self.assertEqual(parse_vscode_versions(payload), {"0.20.0", "0.21.0"})

    def test_vscode_parser_rejects_missing_history(self):
        with self.assertRaises(ValueError):
            parse_vscode_versions({"results": [{"extensions": [{"publisher": "HiroyukiFuruno", "extensionName": "vscode-katana-markdown-linter"}]}]})

    def test_vscode_publisher_uses_full_history_flag(self):
        with patch("scripts.release.editor_registries._json_request") as request:
            request.return_value = {"results": [{"extensions": []}]}
            self.assertFalse(vscode_published("0.21.0"))
            self.assertEqual(request.call_args.args[1]["flags"], 1)

    def test_vscode_parser_rejects_malformed_or_duplicate_history(self):
        malformed = {"results": [{"extensions": [{"publisher": "HiroyukiFuruno", "extensionName": "vscode-katana-markdown-linter", "versions": [{"version": 1}]}]}]}
        with self.assertRaises(ValueError):
            parse_vscode_versions(malformed)
        duplicate = {"results": [{"extensions": [{"publisher": "HiroyukiFuruno", "extensionName": "vscode-katana-markdown-linter", "versions": [{"version": "0.21.0"}, {"version": "0.21.0"}]}]}]}
        self.assertEqual(parse_vscode_versions(duplicate), {"0.21.0"})

    def test_zed_parser_requires_complete_layout(self):
        content = '[katana-markdown-linter]\nsubmodule = "extensions/katana-markdown-linter"\npath = "editors/zed"\nversion = "0.21.0"\n'
        self.assertEqual(parse_zed_registry(content)["version"], "0.21.0")
        with self.assertRaises(ValueError):
            parse_zed_registry('[katana-markdown-linter]\nversion = "0.21.0"\n')

    def test_unmerged_or_unrelated_pr_cannot_confirm_zed(self):
        pr = {"base": {"repo": {"full_name": "zed-industries/extensions"}}}
        url = "https://github.com/zed-industries/extensions/pull/42"
        with patch("scripts.release.editor_registries._gh_api", return_value=pr):
            with self.assertRaisesRegex(RegistryError, "not merged"):
                verify_zed_pr(url, "0.21.0")
        pr.update(merged_at="2026-12-28", merge_commit_sha="abc")
        with patch("scripts.release.editor_registries._gh_api", side_effect=[pr, [[{"filename": "other"}]]]):
            with self.assertRaisesRegex(RegistryError, "does not modify"):
                verify_zed_pr(url, "0.21.0")

    def test_merged_zed_pr_must_pin_release_source(self):
        pr = {"base": {"repo": {"full_name": "zed-industries/extensions"}},
              "merged_at": "2026-12-28", "merge_commit_sha": "abc"}
        paths = [{"filename": "extensions.toml"}, {"filename": "extensions/katana-markdown-linter"}]
        link = {"submodule_git_url": "https://github.com/yukiyukiyukihiro/katana-markdown-linter", "sha": "bad"}
        tag = subprocess.CompletedProcess([], 0, stdout="good")
        with patch("scripts.release.editor_registries._gh_api", side_effect=[pr, [paths], link]), \
                patch("subprocess.run", return_value=tag):
            with self.assertRaisesRegex(RegistryError, "commit differs"):
                verify_zed_pr("https://github.com/zed-industries/extensions/pull/42", "0.21.0")

    def test_zed_pr_url_is_strictly_validated(self):
        self.assertEqual(_pr_number("https://github.com/zed-industries/extensions/pull/42"), 42)
        for url in (
            "http://github.com/zed-industries/extensions/pull/42",
            "https://github.com/other/extensions/pull/42",
            "https://github.com/zed-industries/extensions/pull/0",
            "https://github.com/zed-industries/extensions/pull/42?x=1",
        ):
            with self.subTest(url=url), self.assertRaises(ValueError):
                _pr_number(url)

if __name__ == "__main__":
    unittest.main()

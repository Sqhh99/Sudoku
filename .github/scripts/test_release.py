#!/usr/bin/env python3
"""Unit tests for .github/scripts/release.py."""

from __future__ import annotations

import importlib.util
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT_PATH = pathlib.Path(__file__).with_name("release.py")
SPEC = importlib.util.spec_from_file_location("release", SCRIPT_PATH)
assert SPEC is not None and SPEC.loader is not None
release = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(release)


def make_repo(root: pathlib.Path, version: str, tags: list[str]) -> None:
    """Creates a git repository with one commit of a workspace Cargo.toml."""
    root.mkdir()
    (root / "Cargo.toml").write_text(f'[workspace.package]\nversion = "{version}"\n', encoding="utf-8")
    env = {
        **os.environ,
        "GIT_AUTHOR_NAME": "test",
        "GIT_AUTHOR_EMAIL": "test@example.invalid",
        "GIT_COMMITTER_NAME": "test",
        "GIT_COMMITTER_EMAIL": "test@example.invalid",
    }

    def git(*args: str) -> None:
        subprocess.run(
            ["git", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", *args],
            cwd=root,
            env=env,
            check=True,
            capture_output=True,
        )

    git("init", "-q")
    git("add", "Cargo.toml")
    git("commit", "-q", "-m", "init")
    for tag in tags:
        git("tag", tag)


class ReleaseHelperTests(unittest.TestCase):
    def test_find_previous_stable_tag_ignores_preview_and_future_tags(self) -> None:
        tags = [
            "v0.1.0",
            "v0.1.1-preview.20261214.12",
            "v0.2.0-rc.1",
            "v0.2.0",
            "v0.2.1-preview.20261215.18",
            "v0.3.0",
        ]
        self.assertEqual(release.find_previous_stable_tag("v0.2.0", tags), "v0.1.0")
        self.assertEqual(release.find_previous_stable_tag("v0.3.0", tags), "v0.2.0")
        self.assertEqual(release.find_previous_stable_tag("v0.1.0", tags), "")

    def test_strip_frontmatter(self) -> None:
        raw = "---\ndate: 2026-12-14\nversion: v0.2.0\n---\n\n**v0.2.0** · 10 changes\n\n- **Hint.** Faster hints.\n"
        self.assertEqual(
            release.strip_frontmatter(raw),
            "**v0.2.0** · 10 changes\n\n- **Hint.** Faster hints.",
        )
        plain = "**v0.2.0** · 10 changes\n"
        self.assertEqual(release.strip_frontmatter(plain), "**v0.2.0** · 10 changes")

    def test_assemble_stable_notes_position_a_order(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            notes_dir = pathlib.Path(tmp)
            (notes_dir / "v0.2.0.md").write_text(
                "---\ndate: 2026-12-14\nversion: v0.2.0\nstatus: published\n---\n\n"
                "**v0.2.0** · 12 changes from 2 contributors\n\n"
                "- **Minimalist mode.** Hide chrome while solving puzzles.\n\n"
                "### Plus 4 more bug fixes.\n",
                encoding="utf-8",
            )
            assembled = release.assemble_stable_notes(
                tag="v0.2.0",
                notes_dir=notes_dir,
                changelog_body="## What's Changed\n* feat: minimalist mode\n",
            )
            self.assertNotIn("status: published", assembled)
            idx_header = assembled.index("**v0.2.0** · 12 changes from 2 contributors")
            idx_plus = assembled.index("### Plus 4 more bug fixes.")
            idx_downloads = assembled.index("## Downloads")
            idx_details = assembled.index("<details>\n<summary>Full changelog</summary>")
            self.assertLess(idx_header, idx_plus)
            self.assertLess(idx_plus, idx_downloads)
            self.assertLess(idx_downloads, idx_details)
            self.assertIn("`Sudoku-v0.2.0-windows-x86_64.zip`", assembled)
            self.assertIn("`Sudoku-v0.2.0-macos-universal.dmg`", assembled)

    def test_assemble_stable_notes_fallback_when_file_missing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            assembled = release.assemble_stable_notes(
                tag="v0.2.0",
                notes_dir=pathlib.Path(tmp),
                changelog_body="## What's Changed\n* fix: something\n",
            )
            self.assertTrue(assembled.startswith("**v0.2.0**\n\n## Downloads\n"))
            self.assertIn("<details>\n<summary>Full changelog</summary>", assembled)

    def test_preview_notes_has_warning_and_no_changelog(self) -> None:
        notes = release.build_preview_notes(
            ref_name="feat-branch",
            sha="abcdef1234567890",
            server_url="https://github.com",
            repo="Sqhh99/Sudoku",
            run_id="99",
        )
        self.assertIn("> [!WARNING]", notes)
        self.assertIn("feat-branch", notes)
        self.assertIn("https://github.com/Sqhh99/Sudoku/actions/runs/99", notes)
        self.assertNotIn("Full changelog", notes)

    def test_preflight_cli_stable_and_preview_validation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            # A throwaway repository with its own version and tag, so the test
            # does not depend on this repository's version or on whether the
            # checkout fetched tags (CI checkouts usually do not).
            repo_root = pathlib.Path(tmp) / "repo"
            make_repo(repo_root, version="0.1.0", tags=["v0.1.0"])
            out_file = pathlib.Path(tmp) / "github_output.txt"
            env_base = {
                **os.environ,
                "GITHUB_OUTPUT": str(out_file),
                "GITHUB_SHA": "1234567890abcdef1234567890abcdef12345678",
                "GITHUB_RUN_NUMBER": "42",
            }

            # 1. Preview from any branch succeeds and bumps past existing v0.1.0 tag.
            res_preview = subprocess.run(
                [sys.executable, str(SCRIPT_PATH), "preflight"],
                cwd=repo_root,
                env={
                    **env_base,
                    "GITHUB_EVENT_NAME": "workflow_dispatch",
                    "GITHUB_REF": "refs/heads/feature-test",
                    "GITHUB_REF_NAME": "feature-test",
                    "INPUT_CHANNEL": "preview",
                    "INPUT_TAG": "",
                },
                capture_output=True,
                text=True,
                check=True,
            )
            self.assertIn("channel=preview", res_preview.stdout)
            self.assertIn("is_draft=true", res_preview.stdout)
            self.assertIn("tag=v0.1.1-preview.", res_preview.stdout)
            self.assertIn("bundle_version=0.1.1.42", res_preview.stdout)

            # 2. Stable dispatch from non-main fails.
            res_non_main = subprocess.run(
                [sys.executable, str(SCRIPT_PATH), "preflight"],
                cwd=repo_root,
                env={
                    **env_base,
                    "GITHUB_EVENT_NAME": "workflow_dispatch",
                    "GITHUB_REF": "refs/heads/feature-test",
                    "GITHUB_REF_NAME": "feature-test",
                    "INPUT_CHANNEL": "stable",
                    "INPUT_TAG": "v0.1.0",
                },
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(res_non_main.returncode, 0)
            self.assertIn("must be dispatched from main", res_non_main.stderr)

            # 3. Stable dispatch on main with mismatched Cargo.toml version fails.
            res_mismatch = subprocess.run(
                [sys.executable, str(SCRIPT_PATH), "preflight"],
                cwd=repo_root,
                env={
                    **env_base,
                    "GITHUB_EVENT_NAME": "workflow_dispatch",
                    "GITHUB_REF": "refs/heads/main",
                    "GITHUB_REF_NAME": "main",
                    "INPUT_CHANNEL": "stable",
                    "INPUT_TAG": "v0.9.9",
                },
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(res_mismatch.returncode, 0)
            self.assertIn("Version mismatch", res_mismatch.stderr)

            # 4. Stable dispatch on main with matching Cargo.toml version (0.1.0) succeeds.
            out_file.unlink(missing_ok=True)
            res_ok = subprocess.run(
                [sys.executable, str(SCRIPT_PATH), "preflight"],
                cwd=repo_root,
                env={
                    **env_base,
                    "GITHUB_EVENT_NAME": "workflow_dispatch",
                    "GITHUB_REF": "refs/heads/main",
                    "GITHUB_REF_NAME": "main",
                    "INPUT_CHANNEL": "stable",
                    "INPUT_TAG": "",
                },
                capture_output=True,
                text=True,
                check=True,
            )
            self.assertIn("channel=stable", res_ok.stdout)
            self.assertIn("tag=v0.1.0", res_ok.stdout)
            self.assertIn("is_draft=false", res_ok.stdout)


if __name__ == "__main__":
    unittest.main()

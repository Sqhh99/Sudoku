#!/usr/bin/env python3
"""Release workflow helpers for Sudoku (Stable and Preview channels)."""

from __future__ import annotations

import argparse
import datetime as dt
import os
import pathlib
import re
import subprocess
import sys

try:
    import tomllib  # type: ignore[import-not-found]
except ModuleNotFoundError:  # Python < 3.11 (e.g. macOS CommandLineTools python3)
    tomllib = None

STABLE_TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
SEMVER_CORE_RE = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")
FRONTMATTER_RE = re.compile(r"\A---\r?\n.*?\r?\n---(?:\r?\n|\Z)", re.DOTALL)


def die(message: str) -> None:
    print(f"::error::{message}", file=sys.stderr)
    sys.exit(1)


def read_cargo_version(cargo_toml: pathlib.Path = pathlib.Path("Cargo.toml")) -> str:
    if tomllib is not None:
        with cargo_toml.open("rb") as f:
            data = tomllib.load(f)
        try:
            version = data["workspace"]["package"]["version"]
        except KeyError as exc:
            die(f"Could not find [workspace.package].version in {cargo_toml}: {exc}")
    else:
        in_section = False
        version = None
        for raw_line in cargo_toml.read_text(encoding="utf-8").splitlines():
            line = raw_line.split("#", 1)[0].strip()
            if not line:
                continue
            if line.startswith("[") and line.endswith("]"):
                in_section = line == "[workspace.package]"
                continue
            if in_section:
                match = re.match(r'^version\s*=\s*"([^"]+)"$', line)
                if match:
                    version = match.group(1)
                    break
        if version is None:
            die(f"Could not find [workspace.package].version in {cargo_toml}")
    if not isinstance(version, str) or not SEMVER_CORE_RE.match(version):
        die(f"Invalid [workspace.package].version '{version}' in {cargo_toml}; expected X.Y.Z")
    return version


def list_git_tags() -> list[str]:
    result = subprocess.run(
        ["git", "tag", "--list"],
        check=True,
        capture_output=True,
        text=True,
    )
    return [line.strip() for line in result.stdout.splitlines() if line.strip()]


def parse_stable_tag(tag: str) -> tuple[int, int, int] | None:
    match = STABLE_TAG_RE.match(tag)
    if not match:
        return None
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


def find_previous_stable_tag(current_tag: str, tags: list[str]) -> str:
    current = parse_stable_tag(current_tag)
    if current is None:
        return ""
    candidates: list[tuple[tuple[int, int, int], str]] = []
    for tag in tags:
        parsed = parse_stable_tag(tag)
        if parsed is not None and parsed < current:
            candidates.append((parsed, tag))
    if not candidates:
        return ""
    candidates.sort(key=lambda item: item[0], reverse=True)
    return candidates[0][1]


def verify_head_on_main() -> None:
    # Ensure origin/main exists locally before checking ancestry.
    has_origin_main = subprocess.run(
        ["git", "rev-parse", "--verify", "refs/remotes/origin/main"],
        capture_output=True,
        text=True,
    )
    if has_origin_main.returncode != 0:
        subprocess.run(["git", "fetch", "origin", "main"], check=True)
    check = subprocess.run(
        ["git", "merge-base", "--is-ancestor", "HEAD", "refs/remotes/origin/main"],
        capture_output=True,
        text=True,
    )
    if check.returncode != 0:
        die("Stable releases must point to a commit on main. Use channel=preview for branch builds.")


def write_outputs(outputs: dict[str, str]) -> None:
    github_output = os.environ.get("GITHUB_OUTPUT")
    if github_output:
        with open(github_output, "a", encoding="utf-8") as f:
            for key, value in outputs.items():
                f.write(f"{key}={value}\n")
    for key, value in outputs.items():
        print(f"{key}={value}")


def cmd_preflight(args: argparse.Namespace) -> None:
    event_name = os.environ.get("GITHUB_EVENT_NAME", "")
    ref = os.environ.get("GITHUB_REF", "")
    ref_name = os.environ.get("GITHUB_REF_NAME", "")
    sha = os.environ.get("GITHUB_SHA", "")
    run_number = os.environ.get("GITHUB_RUN_NUMBER", "1")
    input_channel = os.environ.get("INPUT_CHANNEL", "").strip()
    input_tag = os.environ.get("INPUT_TAG", "").strip()

    cargo_version = read_cargo_version(pathlib.Path(args.cargo_toml))
    tags = list_git_tags()

    if event_name == "push":
        channel = "stable"
    elif event_name == "workflow_dispatch":
        channel = input_channel or "preview"
    else:
        die(f"Unsupported event '{event_name}'")

    if channel not in {"stable", "preview"}:
        die(f"Unsupported release channel '{channel}'; expected 'stable' or 'preview'")

    if channel == "stable":
        if event_name == "workflow_dispatch":
            if ref != "refs/heads/main":
                die(
                    f"Stable releases must be dispatched from main (got '{ref}'). "
                    "Use channel=preview for non-main branch builds."
                )
            tag = input_tag or f"v{cargo_version}"
        else:
            tag = ref_name
            if not args.skip_main_check:
                verify_head_on_main()

        if parse_stable_tag(tag) is None:
            die(f"Invalid stable release tag '{tag}'; expected strict semver vX.Y.Z (e.g. v0.2.0)")

        expected_tag = f"v{cargo_version}"
        if tag != expected_tag:
            die(
                f"Version mismatch: Cargo.toml [workspace.package].version is '{cargo_version}' "
                f"(expects '{expected_tag}'), but release tag is '{tag}'."
            )

        previous_tag = find_previous_stable_tag(tag, tags)
        write_outputs(
            {
                "channel": "stable",
                "tag": tag,
                "version": cargo_version,
                "bundle_version": cargo_version,
                "release_name": f"Sudoku {tag}",
                "is_draft": "false",
                "previous_tag": previous_tag,
            }
        )
        return

    # Preview channel: allowed from any branch, always produces a draft release.
    if input_tag:
        print(
            f"::warning::Ignoring tag input '{input_tag}' on preview channel; preview versions are generated automatically."
        )

    match = SEMVER_CORE_RE.match(cargo_version)
    assert match is not None
    major, minor, patch = int(match.group(1)), int(match.group(2)), int(match.group(3))

    # If v{cargo_version} is already tagged, label previews against the next patch version.
    if f"v{cargo_version}" in set(tags):
        base_version = f"{major}.{minor}.{patch + 1}"
    else:
        base_version = cargo_version

    utc_date = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%d")
    version = f"{base_version}-preview.{utc_date}.{run_number}"
    tag = f"v{version}"
    short_sha = sha[:12] if sha else "local"

    write_outputs(
        {
            "channel": "preview",
            "tag": tag,
            "version": version,
            "bundle_version": f"{base_version}.{run_number}",
            "release_name": f"Sudoku Preview {version} ({short_sha})",
            "is_draft": "true",
            "previous_tag": "",
        }
    )


def strip_frontmatter(text: str) -> str:
    return FRONTMATTER_RE.sub("", text, count=1).strip()


def build_downloads_section(tag: str) -> str:
    return "\n".join(
        [
            "## Downloads",
            "",
            "| Platform | File |",
            "| --- | --- |",
            f"| Windows 10/11 (x86_64) | `Sudoku-{tag}-windows-x86_64.zip` — unzip and run `Sudoku.exe` |",
            f"| macOS 10.15+ (Apple Silicon & Intel) | `Sudoku-{tag}-macos-universal.dmg` — drag `Sudoku.app` into Applications |",
            "",
            "> The builds are not code-signed/notarized. On macOS, right-click `Sudoku.app` → **Open** the first time",
            "> (or run `xattr -dr com.apple.quarantine /Applications/Sudoku.app`). On Windows, choose",
            "> **More info → Run anyway** if SmartScreen warns.",
        ]
    )


def build_preview_notes(ref_name: str, sha: str, server_url: str, repo: str, run_id: str) -> str:
    run_url = f"{server_url}/{repo}/actions/runs/{run_id}" if (server_url and repo and run_id) else "N/A"
    return "\n".join(
        [
            "> [!WARNING]",
            "> **This is a maintainer preview build. Do not install it unless you are testing this branch.**",
            ">",
            "> Preview builds are created as drafts from development branches to verify packaging, icons, and installers before cutting a stable release. Delete this draft once verification finishes; never publish it.",
            "",
            f"- **Branch / Ref:** `{ref_name}`",
            f"- **Commit:** `{sha}`",
            f"- **Workflow run:** {run_url}",
            "",
        ]
    )


def assemble_stable_notes(
    tag: str,
    notes_dir: pathlib.Path,
    changelog_body: str,
) -> str:
    curated_path = notes_dir / f"{tag}.md"
    if curated_path.is_file():
        lead = strip_frontmatter(curated_path.read_text(encoding="utf-8"))
        if not lead:
            print(f"::warning::{curated_path} is empty after stripping frontmatter; using minimal header.")
            lead = f"**{tag}**"
    else:
        print(
            f"::warning::{curated_path} not found; falling back to minimal header + folded GitHub generated changelog."
        )
        lead = f"**{tag}**"

    sections = [lead]

    if not re.search(r"^##\s+Downloads\b", lead, re.MULTILINE):
        sections.append(build_downloads_section(tag))

    trimmed_changelog = changelog_body.strip()
    if trimmed_changelog and "<details>" not in lead:
        sections.append(
            "\n".join(
                [
                    "<details>",
                    "<summary>Full changelog</summary>",
                    "",
                    trimmed_changelog,
                    "",
                    "</details>",
                ]
            )
        )

    return "\n\n".join(sections) + "\n"


def cmd_assemble_notes(args: argparse.Namespace) -> None:
    if args.channel == "preview":
        content = build_preview_notes(
            ref_name=args.ref_name,
            sha=args.sha,
            server_url=args.server_url,
            repo=args.repo,
            run_id=args.run_id,
        )
    elif args.channel == "stable":
        changelog_body = ""
        if args.changelog_file:
            changelog_path = pathlib.Path(args.changelog_file)
            if changelog_path.is_file():
                changelog_body = changelog_path.read_text(encoding="utf-8")
        content = assemble_stable_notes(
            tag=args.tag,
            notes_dir=pathlib.Path(args.notes_dir),
            changelog_body=changelog_body,
        )
    else:
        die(f"Unsupported release channel '{args.channel}'")

    output_path = pathlib.Path(args.output)
    tmp_path = output_path.with_suffix(output_path.suffix + ".tmp")
    tmp_path.write_text(content, encoding="utf-8")
    os.replace(tmp_path, output_path)


def main() -> None:
    parser = argparse.ArgumentParser(description="Sudoku release workflow helper")
    subparsers = parser.add_subparsers(dest="command", required=True)

    preflight = subparsers.add_parser("preflight", help="Validate release metadata and emit outputs")
    preflight.add_argument("--cargo-toml", default="Cargo.toml")
    preflight.add_argument("--skip-main-check", action="store_true")
    preflight.set_defaults(func=cmd_preflight)

    assemble = subparsers.add_parser("assemble-notes", help="Assemble GitHub release notes")
    assemble.add_argument("--channel", required=True, choices=["stable", "preview"])
    assemble.add_argument("--tag", required=True)
    assemble.add_argument("--sha", default="")
    assemble.add_argument("--ref-name", default="")
    assemble.add_argument("--repo", default="")
    assemble.add_argument("--run-id", default="")
    assemble.add_argument("--server-url", default="")
    assemble.add_argument("--notes-dir", default="docs/releases")
    assemble.add_argument("--changelog-file", default="")
    assemble.add_argument("--output", required=True)
    assemble.set_defaults(func=cmd_assemble_notes)

    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()

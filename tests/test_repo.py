#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Repository checks for Negs-zh (stdlib only).

Run with: python -m unittest discover -s tests -v
"""
import glob
import json
import re
import subprocess
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DICT = ROOT / "localization" / "dict"
GEN = ROOT / "localization" / "tools" / "gen_zh.py"


class NegsZhRepoTest(unittest.TestCase):
    def test_generated_zh_rs_is_current(self):
        result = subprocess.run(
            [sys.executable, str(GEN), "--check"],
            capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("up to date", result.stdout)

    def test_dictionary_json_and_entries(self):
        files = [DICT / "zh-map.json", *sorted(DICT.glob("zh-extra-*.json"))]
        self.assertGreaterEqual(len(files), 5)
        merged = {}
        for path in files:
            data = json.loads(path.read_text(encoding="utf-8"))
            self.assertIsInstance(data, dict, path.name)
            for key, value in data.items():
                self.assertIsInstance(key, str, path.name)
                self.assertTrue(key, f"empty key in {path.name}")
                self.assertIsInstance(value, str, f"{path.name}: {key}")
                self.assertTrue(value.strip(), f"empty translation for {key!r}")
            merged.update(data)
        # 词表原始条目约 1117 条；gen_zh.py 会额外补充大写形式与占位符模板，最终生成 1411 条 + 82 个模板。
        self.assertGreaterEqual(len(merged), 1000)

    def test_readme_screenshots_exist(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        images = re.findall(r"!\[[^\]]*\]\(([^)]+)\)", readme)
        self.assertGreaterEqual(len(images), 3)
        for rel in images:
            if rel.startswith(("http://", "https://")):
                continue
            self.assertTrue((ROOT / rel).is_file(), f"missing image {rel}")

    def test_relative_markdown_links_exist(self):
        skip = {
            ".git", "localization/overlay", "docs/assets",
        }
        for md in ROOT.rglob("*.md"):
            rel_md = md.relative_to(ROOT).as_posix()
            if any(rel_md.startswith(prefix) for prefix in skip):
                continue
            text = md.read_text(encoding="utf-8")
            in_fence = False
            for line in text.splitlines():
                if line.strip().startswith("```"):
                    in_fence = not in_fence
                    continue
                if in_fence:
                    continue
                for target in re.findall(r"\]\(([^)]+)\)", line):
                    target = target.split("#", 1)[0].strip()
                    if not target or target.startswith(("http://", "https://", "mailto:")):
                        continue
                    if re.match(r"^[A-Za-z]:[\\/]", target) or target.startswith("/"):
                        continue
                    path = (md.parent / target).resolve()
                    self.assertTrue(path.exists(), f"{rel_md}: broken link {target}")

    def test_no_machine_specific_paths_in_public_docs(self):
        for rel in [
            "README.md", "localization/README.md",
            "docs/localization.md", "localization/apply.ps1",
        ]:
            text = (ROOT / rel).read_text(encoding="utf-8")
            matches = re.findall(r"[A-Za-z]:\\[^\s`\"']+", text)
            self.assertEqual(matches, [], f"{rel}: machine-specific paths {matches[:5]}")

    def test_overlay_and_screenshots_present(self):
        overlay = list((ROOT / "localization" / "overlay").rglob("*.rs"))
        self.assertGreaterEqual(len(overlay), 40)
        self.assertTrue((ROOT / "localization" / "negs-zh-d3d6a6e.patch").is_file())
        screenshots = list((ROOT / "docs" / "assets").glob("*.png"))
        self.assertGreaterEqual(len(screenshots), 5)


if __name__ == "__main__":
    unittest.main()
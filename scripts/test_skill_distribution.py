"""Check the source link and test npm installation in a clean project offline."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
SKILL = Path("skills/storytelling")
PACKAGE_NAME = "@bynanci/storytelling"
REQUIRED_SKILL_FILES = {
    "SKILL.md", "SKILL.zh-TW.md", "LICENSE", "agents/openai.yaml",
    "assets/umbrella-workshop/bench.svg", "assets/umbrella-workshop/taps.wav",
    "references/multimodal-templates.md", "references/workshop-demo.md",
    "references/examples.md", "references/graph-loops.md",
    "references/graphify-tools.md", "references/video-cli.md",
    "scripts/check_trace.py", "scripts/graph_plan.py",
}
REQUIRED_SKILL_FILES |= {
    name.removesuffix(".md") + ".zh-TW.md"
    for name in REQUIRED_SKILL_FILES if name.startswith("references/")
}
REQUIRED_SKILL_FILES.update({"references/writing-zh-tw.md", "references/writing-zh-tw.zh-TW.md"})


def file_names(directory):
    return {path.relative_to(directory).as_posix()
            for path in directory.rglob("*") if path.is_file()}


class DistributionTest(unittest.TestCase):
    def test_traditional_chinese_guidance_is_reachable(self):
        # Structural checks only. Whether a line sounds natural needs a reader.
        source = ROOT / SKILL
        guide = "writing-zh-tw.zh-TW.md"
        for name in ("SKILL.md", "SKILL.zh-TW.md"):
            with self.subTest(entry=name):
                entry = (source / name).read_text(encoding="utf-8")
                self.assertIn(f"](references/{guide})", entry)
        other = "writing-zh-tw.md"
        for current, sibling in ((guide, other), (other, guide)):
            with self.subTest(reference=current):
                text = (source / "references" / current).read_text(encoding="utf-8")
                self.assertIn(f"]({sibling})", text)
                for section in ("spoken", "notice", "editing", "scope"):
                    self.assertIn(f'<a id="{section}"></a>', text)

    def test_pack_and_install(self):
        npm = shutil.which("npm.cmd" if os.name == "nt" else "npm")
        self.assertIsNotNone(npm, "npm is required to test the distribution")
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary).resolve()

            def run_npm(directory, *args):
                result = subprocess.run(
                    [npm, *args, "--offline", "--ignore-scripts", "--no-audit",
                     "--no-fund", "--cache", str(work / "npm-cache")],
                    cwd=directory, capture_output=True, text=True, timeout=60,
                )
                self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
                return result.stdout

            packed, = json.loads(run_npm(ROOT, "pack", "--json", "--pack-destination", str(work)))
            self.assertEqual(packed["name"], PACKAGE_NAME)
            source = ROOT / SKILL
            expected = file_names(source)
            self.assertFalse(REQUIRED_SKILL_FILES - expected, REQUIRED_SKILL_FILES - expected)
            package_paths = {item["path"] for item in packed["files"]}
            metadata = {"package.json", "README.md", "README.zh-TW.md", "README.en.md", "LICENSE"}
            self.assertEqual(package_paths, metadata | {f"{SKILL.as_posix()}/{p}" for p in expected})

            consumer = work / "consumer"
            consumer.mkdir()
            (consumer / "package.json").write_text('{"name":"consumer","private":true}', encoding="utf-8")
            run_npm(consumer, "install", "--save-dev", str(work / packed["filename"]))
            installed = consumer / "node_modules" / PACKAGE_NAME
            manifest = json.loads((installed / "package.json").read_text(encoding="utf-8"))
            self.assertEqual(manifest["name"], PACKAGE_NAME)
            for key in ("dependencies", "optionalDependencies", "peerDependencies",
                        "bundleDependencies", "bundledDependencies"):
                self.assertFalse(manifest.get(key), f"Unexpected runtime dependencies in {key}")
            hooks = {"preinstall", "install", "postinstall", "prepublish", "preprepare",
                     "prepare", "postprepare", "prepack", "postpack"}
            self.assertFalse(hooks.intersection(manifest.get("scripts", {})), "Unexpected lifecycle hook")
            self.assertEqual(file_names(installed), package_paths)
            # Check the actual shipped starter, independently of file-copy parity.
            # This checks configuration only. No assistant is invoked.
            agent = (installed / SKILL / "agents/openai.yaml").read_text(encoding="utf-8")
            starters = [line.strip() for line in agent.splitlines()
                        if line.strip().startswith("default_prompt:")]
            self.assertEqual(starters, [
                'default_prompt: "Use $storytelling to turn my notes into one short spoken outline."'
            ])

            for relative in sorted(expected):
                with self.subTest(relative=relative):
                    self.assertEqual((installed / SKILL / relative).read_bytes(),
                                     (source / relative).read_bytes())


class SourceCheckoutTest(unittest.TestCase):
    def test_codex_source_link(self):
        """Check the tracked entry in this checkout without installing the skill."""
        link = ROOT / ".agents" / SKILL
        source = ROOT / SKILL
        target = "../../skills/storytelling"
        entries = ("SKILL.md", "SKILL.zh-TW.md")
        for name in entries:
            self.assertTrue((source / name).is_file(), f"Missing source entry: {name}")
        if os.name == "nt" and not link.is_symlink() and link.is_file():
            self.assertEqual(link.stat().st_size, len(target))
            self.assertTrue(link.read_bytes() == target.encode(), "Unexpected Codex entry")
            self.skipTest("Codex entry is a file. See the Windows copy steps in docs/PLATFORMS.md.")
        self.assertTrue(link.is_symlink(), "Missing source link at .agents/skills/storytelling")
        self.assertTrue(Path(os.readlink(link)) == Path(target), f"Expected {target}")
        for name in entries:
            self.assertTrue((link / name).is_file(), f"Cannot open {name} through the Codex link")
        self.assertTrue(link.samefile(source), "The link opens a different skill directory")


if __name__ == "__main__":
    unittest.main()

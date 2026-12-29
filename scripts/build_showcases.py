#!/usr/bin/env python3
"""Package original makeSNES showcases for GitHub Pages and release CI."""

import argparse
import hashlib
import json
import os
import shutil
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, stderr=subprocess.STDOUT, text=True).strip()


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def package(output, games, toolchain, commit, verified):
    """Write a manifest, standard checksums, and a deterministic ZIP without timestamps."""
    if not verified:
        # Cache-safe content addresses: a Pages edge can serve an older bare ROM
        # while the new manifest is already live. Never reuse a hashed URL.
        for game in games:
            browser_file = f"by-sha256/{game['sha256']}/{game['file']}"
            target = output / browser_file
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(output / game["file"], target)
            game["browser_file"] = browser_file
    manifest = {
        "format": 1,
        "source_commit": commit,
        "toolchain": toolchain,
        "verification": "strict_campaign" if verified else "build_only",
        "physical_hardware": "unverified",
        "bundle": "makeSNES_showcase_roms.zip",
        "checksums": "SHA256SUMS.txt",
        "games": games,
    }
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    (output / "SHA256SUMS.txt").write_text(
        "".join(f'{game["sha256"]}  {game["file"]}\n' for game in games), encoding="utf-8"
    )
    reports = [game[key] for game in games for key in ("verification_report", "coop_verification_report") if key in game]
    names = sorted([game["file"] for game in games] + reports + ["manifest.json", "SHA256SUMS.txt"])
    with zipfile.ZipFile(output / manifest["bundle"], "w") as archive:
        for name in names:
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, (output / name).read_bytes(), compress_type=zipfile.ZIP_STORED)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/makesnes")
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--verify", action="store_true", help="Require strict Mesen 2.1.1 campaign validation and identical second build")
    args = parser.parse_args()
    binary = args.binary.resolve()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if args.verify:
        (output / "reports").mkdir(exist_ok=True)
    toolchain = {tool: command(tool, "--version").splitlines()[0] for tool in ("rustc", "cargo", "ca65", "ld65")}
    commit = command("git", "rev-parse", "HEAD") if (ROOT / ".git").exists() and subprocess.run(["git", "rev-parse", "--verify", "HEAD"], cwd=ROOT, capture_output=True).returncode == 0 else "0" * 40
    if args.verify:
        candidates = [Path(os.environ["MESEN_BIN"])] if os.environ.get("MESEN_BIN") else []
        candidates += [Path(directory) / name for directory in os.get_exec_path() for name in ("Mesen", "mesen")]
        candidates.append(Path.home() / "tools/mesen/Mesen")
        mesen = next((candidate.resolve() for candidate in candidates if candidate.is_file()), None)
        if mesen is None:
            raise RuntimeError("Mesen 2.1.1 is required for verified collections")
        toolchain["mesen_sha256"] = sha256(mesen)

    showcases = []
    for spec_path in sorted((ROOT / "games").glob("*/spec.json")):
        base = spec_path.parent
        showcases.append((base, base.name, None))
        showcases.append((base, f"{base.name}_hirom", "hirom"))

    games = []
    with tempfile.TemporaryDirectory(prefix="makesnes-showcases-") as scratch:
        for directory, name, mapper in sorted(showcases, key=lambda x: x[1]):
            spec_path = directory / "spec.json"
            spec = json.loads(spec_path.read_text(encoding="utf-8"))
            rom = output / f"{name}.sfc"
            cmd = [str(binary), "build", "--spec", str(spec_path)]
            if (directory / "assets").is_dir():
                cmd += ["--assets", str(directory / "assets")]
            if (directory / "levels.txt").is_file():
                cmd += ["--levels", str(directory / "levels.txt")]
            if (directory / "music.json").is_file():
                cmd += ["--music", str(directory / "music.json")]
            if mapper:
                cmd += ["--mapper", mapper]
            validation = []
            if args.verify:
                report_path = output / "reports" / f"{name}.md"
                validation = ["--strict", "--replay", str(directory / "campaign.json"), "--commit", commit, "--report", str(report_path)]
            print(f"Building {name} ({mapper or spec['mapper']})", flush=True)
            try:
                subprocess.run(cmd + validation + ["-o", str(rom)], cwd=ROOT, check=True)
            except subprocess.CalledProcessError:
                if args.verify and report_path.is_file():
                    print(report_path.read_text(encoding="utf-8"), flush=True)
                raise
            if args.verify:
                repeated = Path(scratch) / rom.name
                subprocess.run(cmd + ["-o", str(repeated)], cwd=ROOT, check=True)
                if rom.read_bytes() != repeated.read_bytes():
                    raise RuntimeError(f"Non-reproducible ROM: {name}")
            evidence = {}
            if args.verify:
                md = report_path.read_text(encoding="utf-8")
                if "- **Passed**: `true`" not in md or "| `emu_replay` | `pass` |" not in md:
                    raise RuntimeError(f"{name}: verification report did not pass emu_replay")
                for line in md.splitlines():
                    if line.startswith(("- Replay timing:", "- Completed stage gameplay updates:", "- Boss encounter:")):
                        print(f"{name}: {line}", flush=True)
                evidence = {
                    "verification_report": report_path.relative_to(output).as_posix(),
                    "report_sha256": sha256(report_path),
                    "replay_sha256": sha256(directory / "campaign.json"),
                }
                coop_replay = directory / "coop.json"
                if spec["genre"] == "run-and-gun" and not coop_replay.is_file():
                    raise RuntimeError(f"{name}: run-and-gun requires a separate co-op campaign replay")
                if coop_replay.is_file():
                    coop_report = output / "reports" / f"{name}_coop.md"
                    try:
                        subprocess.run([str(binary), "validate", str(rom), "--genre", spec["genre"],
                                        "--strict", "--replay", str(coop_replay), "--commit", commit,
                                        "--report", str(coop_report)], cwd=ROOT, check=True)
                    except subprocess.CalledProcessError:
                        if coop_report.is_file():
                            print(coop_report.read_text(encoding="utf-8"), flush=True)
                        raise
                    coop_md = coop_report.read_text(encoding="utf-8")
                    if "- **Passed**: `true`" not in coop_md or "| `emu_replay` | `pass` |" not in coop_md:
                        raise RuntimeError(f"{name}: co-op verification report did not pass emu_replay")
                    for line in coop_md.splitlines():
                        if line.startswith(("- Replay timing:", "- Completed stage gameplay updates:", "- Boss encounter:")):
                            print(f"{name} co-op: {line}", flush=True)
                    evidence.update({
                        "coop_verification_report": coop_report.relative_to(output).as_posix(),
                        "coop_report_sha256": sha256(coop_report),
                        "coop_replay_sha256": sha256(coop_replay),
                    })
            rom.with_suffix(".dbg").unlink(missing_ok=True)
            games.append({
                "file": rom.name,
                "title": spec["title"] + (" (HIROM)" if mapper == "hirom" else ""),
                "genre": spec["genre"],
                "mapper": mapper or spec["mapper"],
                "bytes": rom.stat().st_size,
                "sha256": sha256(rom),
                **evidence,
            })
    package(output, games, toolchain, commit, args.verify)
    print(json.dumps({"games": len(games), "output": str(output), "verified": args.verify}))


if __name__ == "__main__":
    main()

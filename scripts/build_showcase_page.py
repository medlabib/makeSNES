#!/usr/bin/env python3
"""Render the static SNES showcase gallery from the exact deployed ROM manifest."""

import argparse
import html
import json
from pathlib import Path
import re
from urllib.parse import quote

ROOT = Path(__file__).resolve().parents[1]
MARKER = "<!-- makeSNES:game-cards -->"
GENRES = {
    "platformer": "Platformer",
    "shmup": "Scrolling shooter",
    "mode7-racer": "Mode 7 time attack",
    "action-rpg": "Action-RPG",
    "run-and-gun": "Vertical run-and-gun · 1–2 players",
    "jrpg": "Turn-based party RPG",
    "tactics": "Grid tactics",
    "fighting": "CPU fighting arena",
    "beat-em-up": "Scrolling belt brawler",
    "sports": "Goal-scoring time attack",
}
MAPPERS = {"lorom": "LoROM $30", "hirom": "HiROM $31"}


def render(site, template):
    """Use only the deployed games and screenshots, with escaped text and URLs."""
    manifest = json.loads((site / "roms" / "manifest.json").read_text(encoding="utf-8"))
    if manifest["verification"] != "build_only":
        raise ValueError("Pages must distinguish build-only ROMs from verified releases")
    commit = manifest["source_commit"]
    if not isinstance(commit, str) or not re.fullmatch(r"[a-f0-9]{40}", commit):
        raise ValueError("Invalid showcase source commit")
    cards = []
    seen = set()
    for game in manifest["games"]:
        name = game["file"]
        if not isinstance(name, str) or not re.fullmatch(r"[a-z0-9_]+\.sfc", name):
            raise ValueError(f"Unexpected cartridge name: {name!r}")
        if name in seen or not (site / "roms" / name).is_file():
            raise ValueError(f"Missing or duplicate cartridge: {name}")
        seen.add(name)
        stem = name.removesuffix(".sfc")
        source = stem.removesuffix("_hirom")
        title = html.escape(game["title"], quote=True)
        genre = html.escape(GENRES.get(game["genre"], game["genre"]), quote=True)
        mapper = html.escape(MAPPERS.get(game["mapper"], game["mapper"]), quote=True)
        image_path = f"showcase/{source}.png"
        if (site / image_path).is_file():
            suffix = " (shared screenshot for the HiROM variant)" if source != stem else ""
            image = (
                f'<img src="{image_path}" width="256" height="224" loading="lazy" '
                f'alt="{title} gameplay screenshot{suffix}">'
            )
        else:
            image = '<div class="no-image">Screenshot not available</div>'
        rom = f"roms/{quote(name)}"
        download = f"roms/{quote(game['browser_file'])}"
        cards.append(f"""      <article class="game">
        {image}
        <div class="game-body">
          <h2>{title}</h2>
          <p class="mapper">{genre} · {mapper}</p>
          <div class="links"><a class="play" href="index.html?rom={rom}">Play</a><a href="{download}" download>ROM</a><a href="https://github.com/medlabib/makeSNES/tree/{commit}/games/{source}">Source</a></div>
        </div>
      </article>""")
    if not cards or template.count(MARKER) != 1:
        raise ValueError("Empty collection or incorrect gallery template")
    return template.replace(MARKER, "\n".join(cards))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--site", type=Path, required=True)
    parser.add_argument("--template", type=Path, default=ROOT / "web" / "showcase.html")
    args = parser.parse_args()
    template = args.template.read_text(encoding="utf-8")
    (args.site / "showcase.html").write_text(render(args.site, template), encoding="utf-8")


if __name__ == "__main__":
    main()

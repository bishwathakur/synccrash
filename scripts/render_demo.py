"""Render the README GIF from real CLI output. Requires Pillow and a mono font."""
import argparse
import os
from pathlib import Path
import re
import subprocess

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "demo.gif"
SIZE = (1000, 540)
SEED = ["replay", "42", "lost-ack"]


def replay(buggy):
    args = SEED + (["--buggy"] if buggy else [])
    cmd = ["cargo", "run", "--quiet", "--offline", "--locked", "--", *args]
    result = subprocess.run(cmd, cwd=ROOT, text=True, capture_output=True)
    lines = result.stdout.splitlines()
    mode, verdict, total = ("buggy", "FAIL", 3) if buggy else ("fixed", "PASS", 2)
    if (
        result.returncode != int(buggy)
        or len(lines) < 3
        or not lines[-2].endswith(f"mode={mode} {verdict}")
        or not re.match(rf"expected=2 actual={total} effects=", lines[-1])
    ):
        raise SystemExit(f"Unexpected {mode} output: {result.stdout}\n{result.stderr}")
    return args, lines


def render(font_path):
    mono = ImageFont.truetype(str(font_path), 19)
    sub = ImageFont.truetype(str(font_path), 17)
    heading = ImageFont.truetype(str(font_path), 36)
    frames, durations = [], []

    def add(title, subtitle, command, lines, caption, color, ms):
        frame = Image.new("RGB", SIZE, "#0b1019")
        d = ImageDraw.Draw(frame)
        d.text((39, 26), title, font=heading, fill="#edf3fc")
        d.text((41, 78), subtitle, font=sub, fill="#aebdd5")
        d.rounded_rectangle((38, 116, 962, 464), radius=18, fill="#141e2e", outline="#2a3b50", width=2)
        for x, dot in [(60, "#fa7486"), (78, "#ffcf76"), (96, "#70e1b1")]:
            d.ellipse((x, 133, x + 10, 143), fill=dot)
        d.text((120, 128), "SyncCrash / terminal replay", font=sub, fill="#aebdd5")
        if command:
            d.text((59, 163), command, font=mono, fill="#83b8ff")
        for i, line in enumerate(lines):
            highlighted = any(s in line for s in ("loses", "deduplicates", "attempt 2", "actual=", "FAIL", "PASS"))
            d.text((59, 195 + 22 * i), line, font=mono, fill=color if highlighted else "#d6e0ee")
        d.text((41, 483), caption, font=sub, fill=color)
        frames.append(frame)
        durations.append(ms)

    add("One scan. Two deliveries.", "Two scanners each scan once. One acknowledgement goes missing.",
        None, [], "Seed 42 / lost acknowledgement / warehouse sync", "#83b8ff", 1700)
    for buggy, title, subtitle, caption, color in [
        (True, "Before / the retry double-counts", "The server stored the scan, but the scanner did not hear back.",
         "FAIL: 3 counted, 2 expected.", "#ff8b99"),
        (False, "After / same seed, no double count", "The server recognizes the retry as the same operation.",
         "PASS: 2 counted, 2 expected.", "#7ee8b5"),
    ]:
        args, output = replay(buggy)
        command = "$ cargo run -- " + " ".join(args)
        add(title, subtitle, command, [], "Replaying seed 42...", color, 750)
        add(title, subtitle, command, output[:7], "The scanner retries because no acknowledgement arrived.", color, 2000)
        add(title, subtitle, command, output, caption, color, 3600)

    frames[0].save(OUT, save_all=True, append_images=frames[1:], duration=durations, loop=0, optimize=True)
    with Image.open(OUT) as gif:
        assert gif.n_frames == len(frames) and gif.size == SIZE
    print(f"Rendered {len(frames)} frames to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    windows_font = Path(os.environ.get("WINDIR", r"C:\Windows")) / "Fonts" / "consola.ttf"
    default = windows_font if windows_font.is_file() else Path("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--font", type=Path, default=default, help="Path to a monospaced TrueType font")
    render(parser.parse_args().font)

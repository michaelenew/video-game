#!/usr/bin/env python3
"""Build a timestamped contact sheet from an animated GIF or video.

GIF labels use cumulative per-frame delays from the file. Video labels use
ffprobe's presentation timestamps. Frame ranges are zero-based, half-open.
"""
import argparse
import json
import math
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps


def parse_range(value):
    try:
        start, end = value.split(":", 1)
        start = int(start) if start else 0
        end = int(end) if end else None
        if start < 0 or (end is not None and end <= start):
            raise ValueError
        return start, end
    except ValueError as exc:
        raise argparse.ArgumentTypeError("use a zero-based half-open range, e.g. 12:48") from exc


def gif_frames(path, start, end, every, width):
    image = Image.open(path)
    elapsed = 0.0
    frames = []
    for index in range(image.n_frames):
        image.seek(index)
        if index >= start and (end is None or index < end) and (index - start) % every == 0:
            frame = image.convert("RGB")
            frame.thumbnail((width, width * 100000), Image.Resampling.LANCZOS)
            frames.append((index, elapsed, frame.copy()))
        elapsed += (image.info.get("duration") or 0) / 1000
    return frames


def video_frames(path, start, end, every, width):
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_frames",
         "-show_entries", "frame=best_effort_timestamp_time", "-of", "json", str(path)],
        check=True, capture_output=True, text=True,
    )
    stamps = [float(frame["best_effort_timestamp_time"])
              for frame in json.loads(probe.stdout)["frames"]
              if "best_effort_timestamp_time" in frame]
    stop = min(end, len(stamps)) if end is not None else len(stamps)
    selected = list(range(start, stop, every))
    if not selected:
        raise ValueError("frame range contains no frames")
    # Decode selected presentation frame numbers in one ffmpeg pass.
    expression = f"between(n\\,{start}\\,{stop - 1})*not(mod(n-{start}\\,{every}))"
    with tempfile.TemporaryDirectory(prefix="contact-sheet-") as tmp:
        pattern = str(Path(tmp) / "frame-%06d.png")
        subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-vf",
                        f"select='{expression}',scale={width}:-1",
                        "-vsync", "0", pattern], check=True)
        paths = sorted(Path(tmp).glob("frame-*.png"))
        if len(paths) != len(selected):
            raise RuntimeError(f"ffmpeg decoded {len(paths)} frames; expected {len(selected)}")
        return [(index, stamps[index], Image.open(frame).convert("RGB").copy())
                for index, frame in zip(selected, paths)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--frames", type=parse_range, default=(0, None), metavar="START:END",
                        help="zero-based half-open frame range (default: all frames)")
    parser.add_argument("--every", type=int, default=1, help="keep every Nth frame within the range")
    parser.add_argument("--columns", type=int, default=4)
    parser.add_argument("--width", type=int, default=360, help="thumbnail width in pixels")
    args = parser.parse_args()
    if args.every < 1 or args.columns < 1 or args.width < 1:
        parser.error("--every, --columns, and --width must be positive")
    start, end = args.frames
    if args.input.suffix.lower() == ".gif":
        frames = gif_frames(args.input, start, end, args.every, args.width)
    else:
        frames = video_frames(args.input, start, end, args.every, args.width)
    if not frames:
        parser.error("frame range contains no frames")
    font = ImageFont.load_default()
    thumb_h = max(1, round(args.width * frames[0][2].height / frames[0][2].width))
    label_h, pad = 22, 8
    cell_w, cell_h = args.width + pad, thumb_h + label_h + pad
    rows = math.ceil(len(frames) / args.columns)
    sheet = Image.new("RGB", (args.columns * cell_w, rows * cell_h), "#f2f0eb")
    draw = ImageDraw.Draw(sheet)
    for n, (index, timestamp, image) in enumerate(frames):
        x, y = (n % args.columns) * cell_w, (n // args.columns) * cell_h
        thumb = ImageOps.contain(image, (args.width, thumb_h), Image.Resampling.LANCZOS)
        sheet.paste(thumb, (x, y + label_h))
        draw.text((x + 2, y + 3), f"frame {index}   {timestamp:.3f}s", fill="#151515", font=font)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(args.output)
    print(f"wrote {len(frames)} frames ({frames[0][1]:.3f}s–{frames[-1][1]:.3f}s) to {args.output}")


if __name__ == "__main__":
    main()

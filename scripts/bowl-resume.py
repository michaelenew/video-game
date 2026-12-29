#!/usr/bin/env python3
"""Checkpoint a long native capture and resume at the next simulation tick.

Run from the checkout, after display setup. Reuse the identical command to
resume. Each completed chunk stands alone. Never mix two different builds.
"""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess as sp
from tempfile import mkdtemp
import time

from PIL import Image, ImageDraw, ImageStat

ROOT = Path(__file__).resolve().parents[1]
CHUNK = 45


def digest(path):
    h = sha256()
    with path.open('rb') as f:
        for data in iter(lambda: f.read(1 << 20), b''):
            h.update(data)
    return h.hexdigest()


def frames(path):
    return int(sp.check_output([
        'ffprobe', '-v', 'error', '-select_streams', 'v:0', '-show_entries',
        'stream=nb_frames', '-of', 'csv=p=0', path]))


def encode(src, dest, count, step):
    tmp = dest.with_suffix('.part.mp4')
    cmd = ['ffmpeg', '-v', 'error', '-y', '-xerror', '-framerate', f'60/{step}',
           '-f', 'image2pipe', '-vcodec', 'png', '-i', '-', '-pix_fmt', 'yuv420p',
           '-c:v', 'libx264', '-threads', '1', '-preset', 'veryfast', '-crf', '16',
           '-vf', 'pad=ceil(iw/2)*2:ceil(ih/2)*2', tmp]
    with sp.Popen(cmd, stdin=sp.PIPE) as enc:
        for path in src:
            enc.stdin.write(path.read_bytes())
        enc.stdin.close()
        if enc.wait() or frames(tmp) != count:
            raise RuntimeError(f'Failed to verify {dest}')
    tmp.replace(dest)


def finish(out, chunks, count, first, step):
    names = out / 'parts.txt'
    names.write_text(''.join(f"file '{p.name}'\n" for p in chunks))
    tmp = out / 'take.part.mp4'
    sp.run(['ffmpeg', '-y', '-v', 'error', '-f', 'concat', '-i', names,
            '-c', 'copy', '-movflags', '+faststart', tmp], check=True)
    if frames(tmp) != count:
        raise RuntimeError('Incomplete assembled take')
    sheet = Image.new('RGB', (960, 800), '#161616')
    draw = ImageDraw.Draw(sheet)
    for i in range(12):
        n = round((count - 1) * i / 11)
        sample = out / 'sample.png'
        sp.run(['ffmpeg', '-v', 'error', '-y', '-threads', '1', '-ss',
                str(n * step / 60), '-i', tmp, '-frames:v', '1',
                '-vf', 'scale=320:180', '-threads', '1', sample], check=True)
        with Image.open(sample) as image:
            if max(ImageStat.Stat(image).stddev) < 2:
                raise RuntimeError(f'Featureless sample at index {n}')
            x, y = i % 3 * 320, i // 3 * 200
            sheet.paste(image, (x, y))
            tick = first + n * step
            draw.text((x + 4, y + 182), f'{tick}   {tick / 60:.2f}s', fill='white')
        sample.unlink()
    sheet.save(out / 'contact.jpg', quality=94)
    tmp.replace(out / 'take.mp4')


def capture(game, out, take, size, step):
    source = ROOT / 'docs/world/intro/scene'
    tape, track = (source / f'{take}.{ext}' for ext in ('replay', 'track'))
    limit = len(track.read_text().splitlines()) - 1
    out.mkdir(parents=True, exist_ok=True)
    state = out / 'capture.json'
    cfg = dict(game=digest(game), tape=digest(tape), track=digest(track),
               width=size, step=step, chunk=CHUNK)
    first = None
    if state.exists():
        old = json.loads(state.read_text())
        first = old.pop('first')
        if old != cfg:
            raise ValueError('Build, recording or capture settings changed. Use a new directory.')
    elif list(out.glob('part-*.mp4')):
        raise ValueError('Missing metadata for pre-existing chunks')
    chunks = []
    start = step
    if first is not None:
        start = first
        while start <= limit:
            end = min(start + (CHUNK - 1) * step, limit - (limit - first) % step)
            dest = out / f'part-{start:05}-{end:05}.mp4'
            if not dest.exists():
                break
            if frames(dest) != (end - start) // step + 1:
                raise ValueError(f'Corrupt checkpoint {dest}')
            chunks.append(dest)
            start = end + step
    if start <= limit:
        raw = Path(mkdtemp(prefix='raw-', dir=out))
        # End at the last point of the original grid. Pre-roll is 60 ticks,
        # an exact multiple of every supported step. Warm up poses and FX.
        stop = limit - (limit - start) % step
        env = dict(os.environ, DEMO='0', RUST_LOG='warn', SHOT_BARE='1',
                   ARENA_CHECKOUT=str(ROOT), CARGO_MANIFEST_DIR=str(ROOT / 'crates/game'),
                   BEVY_ASSET_ROOT=str(ROOT / 'crates/game'), SHOT_WIDTH=str(size),
                   SHOT_TRACK=str(track), SHOT_REC=f'{start},{stop},{step}',
                   SHOT_PREROLL=str(max(start - 60, 0)), SHOT_OUT=str(raw / 'f'))
        env_start = start
        log = raw / 'render.log'
        print(f'{take} starting at {start}, log {log}', flush=True)
        with log.open('wb') as output:
            proc = sp.Popen([game, '--replay', tape], cwd=ROOT, env=env, stdout=output, stderr=sp.STDOUT)
        try:
            loaded = False
            while start <= stop:
                live = proc.poll() is None
                if not loaded:
                    lines = log.read_text(errors='replace')
                    loaded = f'replaying {tape}: {limit} frames of ' in lines
                    if f'not replaying {tape}' in lines or not (loaded or live):
                        raise RuntimeError(f'Game failed to open {tape}. See {log}')
                found = sorted(raw.glob('f_*.png')) if loaded else []
                if found:
                    initial = int(found[0].stem[2:])
                    if first is None:
                        if not step <= initial < 2 * step:
                            raise RuntimeError(f'Unexpected first tick {initial}')
                        first = start = initial
                        stop = limit - (limit - first) % step
                        # Initial capture might stop one sample sooner if the
                        # first tick was offset. The same command resumes it.
                        temp = state.with_suffix('.tmp')
                        temp.write_text(json.dumps(dict(cfg, first=first)))
                        temp.replace(state)
                        env_start = initial
                    elif initial != env_start:
                        raise RuntimeError(f'Resume offset, expected {env_start}, got {initial}')
                end = min(start + (CHUNK - 1) * step, stop)
                paths = [raw / f'f_{i:05}.png' for i in range(start, end + 1, step)]
                if all(p.exists() for p in paths) and (not live or paths[-1] != found[-1]):
                    dest = out / f'part-{start:05}-{end:05}.mp4'
                    encode(paths, dest, len(paths), step)
                    print(f'Checked {dest}', flush=True)
                    chunks.append(dest)
                    start = end + step
                elif not live:
                    raise RuntimeError(f'Incomplete at {start}. See {log}, then repeat this command.')
                else:
                    time.sleep(2)
            if proc.wait():
                raise RuntimeError(f'Render failed, see {log}')
        finally:
            if proc.poll() is None:
                proc.terminate()
                proc.wait()
    finish(out, chunks, (limit - first) // step + 1, first, step)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('game', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('take', choices=['column', 'bowl'])
    parser.add_argument('--width', type=int, default=960)
    parser.add_argument('--step', type=int, default=4, choices=range(1, 6))
    args = parser.parse_args()
    if not 320 <= args.width <= 3840:
        parser.error('width must be 320..3840')
    capture(args.game.resolve(), args.output.resolve() / args.take, args.take, args.width, args.step)

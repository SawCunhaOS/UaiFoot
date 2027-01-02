"""Renders both films and the title music.

    python3 render.py                 everything
    python3 render.py frames logo     draw again only these shots, then encode
    python3 render.py encode          only encode what is already drawn

Each shot is drawn once at 480x270 into a lossless file outside the repository (BUILD). The mp4 is made one
file per shot with identical settings and joined with the concat demuxer; the webm reads the same frames."""
import os
import shutil
import subprocess
import sys
from multiprocessing import Pool
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import lib as L  # noqa: E402
import soundtrack  # noqa: E402
import timeline  # noqa: E402

BUILD = Path(os.environ.get('FILM_BUILD', '/tmp/uaifoot-film'))
VIDEO = L.UNITY / 'Assets/StreamingAssets/Video'
MUSIC = L.UNITY / 'Assets/UaiFoot/Resources/UI/Music'
FILMS = {'vinheta': timeline.STING, 'abertura': timeline.OPENING}
# video bit rate ceilings that keep the files under the size limits
RATE = {'vinheta': 2600, 'abertura': 1750}
SCALE = 'scale=1920:1080:flags=neighbor:out_color_matrix=bt709,format=yuv420p'
COLOR = ['-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-color_range', 'tv']


def ff(*args, **kw):
    subprocess.run(['ffmpeg', '-y', '-v', 'error', *map(str, args)], check=True, **kw)


def shots():
    for film, table in FILMS.items():
        for i, (name, _, _, start, end) in enumerate(table):
            yield film, i, name, start, end


def paths(film, i, name):
    return BUILD / film / f'{i:02d}_{name}.mkv', BUILD / film / f'{i:02d}_{name}.mp4'


def draw(job):
    film, i, name, start, end = job
    raw, _ = paths(film, i, name)
    tmp = raw.with_name('tmp_' + raw.name)
    fn = timeline.scene(name)
    n = round(end * L.FPS) - round(start * L.FPS)
    p = subprocess.Popen(['ffmpeg', '-y', '-v', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{L.W}x{L.H}', '-r',
                          str(L.FPS), '-i', '-', '-c:v', 'libx264rgb', '-qp', '0', '-preset', 'veryfast', str(tmp)],
                         stdin=subprocess.PIPE)
    for f in range(n):
        img = fn(f / L.FPS, f)
        assert img.shape == (L.H, L.W, 3), (name, img.shape)
        p.stdin.write(img.tobytes())
    p.stdin.close()
    if p.wait():
        raise RuntimeError(f'ffmpeg failed on {name}')
    tmp.replace(raw)
    return name, n


def encode_shot(job):
    film, i, name, _, _ = job
    raw, mp4 = paths(film, i, name)
    tmp = mp4.with_name('tmp_' + mp4.name)
    rate = RATE[film]
    ff('-i', raw, '-vf', SCALE, '-c:v', 'libx264', '-profile:v', 'high', '-level', '4.2', '-preset', 'slow', '-tune',
       'animation', '-crf', '19', '-maxrate', f'{rate}k', '-bufsize', f'{rate}k', '-g', '60', '-threads', '1', *COLOR,
       '-video_track_timescale', '15360', tmp)
    tmp.replace(mp4)


def concat_list(film, kind):
    lst = BUILD / film / f'{kind}.txt'
    lst.write_text(''.join(f"file '{paths(film, i, n)[0 if kind == 'mkv' else 1]}'\n"
                           for i, (n, *_) in enumerate(FILMS[film])))
    return lst


def join(film):
    wav = BUILD / f'{film}.wav'
    seconds = FILMS[film][-1][4]
    mp4 = BUILD / f'{film}.mp4'
    ff('-f', 'concat', '-safe', '0', '-i', concat_list(film, 'mp4'), '-i', wav, '-map', '0:v', '-map', '1:a', '-c:v', 'copy',
       '-c:a', 'aac', '-b:a', '160k', '-ar', '48000', '-t', seconds, '-movflags', '+faststart', mp4)
    webm = BUILD / f'{film}.webm'
    rate = RATE[film] - (50 if film == 'abertura' else 0)
    common = ['-f', 'concat', '-safe', '0', '-i', concat_list(film, 'mkv')]
    video = ['-vf', SCALE, '-c:v', 'libvpx', '-b:v', f'{rate}k', '-crf', '8', '-qmin', '4', '-qmax', '52', '-quality', 'good',
             '-cpu-used', '2', '-threads', '2', '-g', '60', '-auto-alt-ref', '1', '-lag-in-frames', '16', *COLOR,
             '-passlogfile', str(BUILD / film / 'vp8')]
    ff(*common, *video, '-pass', '1', '-an', '-f', 'null', '-')
    ff(*common, '-i', wav, '-map', '0:v', '-map', '1:a', *video, '-pass', '2', '-c:a', 'libvorbis', '-q:a', '4', '-t',
       seconds, webm)
    publish(mp4, VIDEO)
    publish(webm, VIDEO)


def publish(src, folder):
    """The repository only ever sees a complete file."""
    part = folder / f'.{src.name}.part'
    shutil.copyfile(src, part)
    os.replace(part, folder / src.name)


def audio():
    for name in ('vinheta', 'abertura', 'title'):
        m = {'vinheta': soundtrack.vinheta, 'abertura': soundtrack.abertura, 'title': soundtrack.title}[name]()
        lufs, peak = soundtrack.master(m, BUILD / f'{name}.wav', wrap=name == 'title')
        print(f'{name}.wav {lufs} LUFS, {peak} dBTP', flush=True)
    ff('-i', BUILD / 'title.wav', '-c:a', 'libvorbis', '-q:a', '5', BUILD / 'title.ogg')
    publish(BUILD / 'title.ogg', MUSIC)


def main(argv):
    for d in (BUILD / 'vinheta', BUILD / 'abertura', VIDEO, MUSIC):
        d.mkdir(parents=True, exist_ok=True)
    mode = argv[0] if argv else 'all'
    jobs = list(shots())
    if mode == 'all':
        todo = jobs
    elif mode == 'frames':
        todo = [j for j in jobs if j[2] in argv[1:]]
    else:
        todo = []
    with Pool(2) as pool:
        for name, n in pool.imap_unordered(draw, todo):
            print(f'drawn {name}: {n} frames', flush=True)
        changed = todo if mode == 'frames' else jobs
        pool.map(encode_shot, changed)
    audio()
    for film in FILMS:
        join(film)
    for f in sorted(VIDEO.glob('*.mp4')) + sorted(VIDEO.glob('*.webm')) + sorted(MUSIC.glob('*.ogg')):
        print(f'{f.relative_to(L.UNITY)} {f.stat().st_size / 1e6:.2f} MB')


if __name__ == '__main__':
    main(sys.argv[1:])

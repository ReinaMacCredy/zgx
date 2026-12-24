#!/usr/bin/env python3
"""A page kept awake runs on in a covered window (macOS,
`WebView::keep_awake`), and one that isn't sleeps there.

    python3 scripts/macos_covered_page_probe.py [--target-dir DIR]

Builds the covered_page_probe example and runs it, a window of its own over
the probe's (about a minute and a half). Covered, WebKit slows the page and a
page mounted then isn't made. Kept awake, the page runs at its full rate,
still after a minute in which nothing in the window changed, and the other is
made. Let go, covered all along, it sleeps again and the next mounted waits
until the window shows.

It is launched as a direct child, from /tmp, with a clean environment. macOS
only.
"""
import argparse
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--target-dir', default=os.environ.get('CARGO_TARGET_DIR', str(ROOT / 'target')))
    args = parser.parse_args()
    if platform.system() != 'Darwin':
        print('macOS only')
        return 2
    env = dict(os.environ, CARGO_TARGET_DIR=args.target_dir)
    subprocess.run(['cargo', 'build', '-q', '-p', 'zgx-desktop', '--example', 'covered_page_probe', '--locked'],
                   cwd=ROOT, env=env, check=True)
    with tempfile.TemporaryDirectory(prefix='zgx-covered-') as stage:
        binary = pathlib.Path(stage) / 'covered_page_probe'
        shutil.copy2(pathlib.Path(args.target_dir) / 'debug/examples/covered_page_probe', binary)
        clean = {key: os.environ[key] for key in ('HOME', 'TMPDIR', 'USER') if key in os.environ}
        clean['PATH'] = '/usr/bin:/bin'
        out = subprocess.run([str(binary)], cwd='/tmp', env=clean, capture_output=True, text=True,
                             timeout=180).stdout
    timers = {name: float(rate) for name, rate in re.findall(r'^RATE (\w+) (\S+)', out, re.M)}
    made = dict(re.findall(r'^MADE (\w+) (\w+)$', out, re.M))
    checks = {
        'covered, a page slows': 0 <= timers.get('covered', -1) < 4,
        'and a page mounted then is not made': made.get('covered') == 'false',
        'kept awake, it runs at its rate': timers.get('awake', 0) > 15,
        'and the other page is made': made.get('awake') == 'true',
        'still, a minute on': timers.get('idle', 0) > 15,
        'let go, it slows again': 0 <= timers.get('asleep', -1) < 4,
        'and a page mounted then waits': made.get('asleep') == 'false',
        'until the window shows': made.get('shown') == 'true',
        'done': 'COVERED_DONE' in out,
    }
    print(out.strip())
    for name, ok in checks.items():
        print(('ok  ' if ok else 'FAIL') + ' ' + name)
    return 0 if all(checks.values()) else 1


if __name__ == '__main__':
    sys.exit(main())

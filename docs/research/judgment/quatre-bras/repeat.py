#!/usr/bin/env python3
"""Repeat the full Quatre Bras study, resuming from verified local files."""
import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import runpy
import shlex
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
PACK = Path('data/eras/napoleonic')
STUDY = runpy.run_path(str(HERE / 'study.py'))


def digest(file):
    with file.open('rb') as f:
        return file_digest(f, 'sha256').hexdigest()


def plan():
    """Six original trials and the four instrumented repeats."""
    options = ['--limit', '1800', '--no-legacy', '--hz', '1', '--thin', '10']
    for case in STUDY['CASES']:
        packet, _ = STUDY['read_packet'](HERE, case)
        for seed in STUDY["SEEDS"]:
            name = f'{case}.{seed}'
            settings = ['--pack', str(PACK), '--scenario', case, '--seed', str(seed), *options]
            log = ['chronology', *settings, '--travel-from', '600', '--leader-every', '60']
            outputs = [name + '.json', 'replay-' + name + '.json']
            original = packet['runs'][seed-1]
            expect = [original[k + '_sha256'] for k in ('chronology', 'replay')]
            yield 'parent', log, outputs, expect
            yield 'parent', ['run', '--log', *settings], [name + '.timeline'], None
            if case.endswith('69th') or seed == 1:
                trace = ['--motion-of', '384'] if seed == 1 and case.endswith('69th') else []
                yield 'default', [*log, *trace], outputs, None


def command(binary, args, paths):
    out = [str(binary), *args]
    if len(paths) == 2:
        out.extend(['--replay-out', str(paths[1])])
    return out


def record(binary, work, inputs, arm, args, names, expected):
    folder = work / arm
    folder.mkdir(parents=True, exist_ok=True)
    targets = [folder / name for name in names]
    receipt = folder / (names[0] + '.receipt')
    identity = dict(inputs=inputs, options=args, files=names)
    if receipt.exists() and all(f.is_file() for f in targets):
        saved = json.loads(receipt.read_bytes())
        if saved['job'] == identity and saved['sha256'] == [digest(f) for f in targets]:
            if not expected or saved['sha256'] == expected:
                return 'verified'
    env = dict(os.environ, RB_THREADS='1', RB_SIM_THREADS='1')
    for key in ('RB_DOCTRINE_ON', 'RB_DOCTRINE_OFF', 'RB_WIP'):
        env.pop(key, None)
    with tempfile.TemporaryDirectory(dir=folder) as path:
        tmp = [Path(path) / name for name in names]
        with tmp[0].open('wb') as log:
            subprocess.run(command(binary, args, tmp), stdout=log, cwd=ROOT, check=True, env=env)
        hashes = [digest(f) for f in tmp]
        if expected and hashes != expected:
            raise ValueError(f"{names[0]} differs from the original packet. Check the parent build label and pack.")
        note = Path(path) / receipt.name
        note.write_text(json.dumps(dict(job=identity, sha256=hashes)), encoding='utf-8')
        for src, dest in zip(tmp, targets):
            src.replace(dest)
        note.replace(receipt)
    return 'recorded'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--parent', required=True, type=Path, help='rb at ' + STUDY['REVISION'][:12])
    parser.add_argument('--revised', required=True, type=Path, help='rb with horse contacts')
    parser.add_argument('--work', required=True, type=Path, help='dedicated cache directory for the full recordings')
    parser.add_argument('--plan', action='store_true', help='print the rb commands without running them')
    args = parser.parse_args()
    jobs = list(plan())
    work = args.work.resolve()
    if not args.plan:
        packs = {str(f.relative_to(ROOT)): digest(f) for f in sorted((ROOT / PACK).rglob('*')) if f.is_file()}
    for i, job in enumerate(jobs, 1):
        arm, flags, outputs, expected = job
        binary = (args.parent if arm == 'parent' else args.revised).resolve()
        if args.plan:
            files = [work / arm / name for name in outputs]
            print(shlex.join(command(binary, flags, files)), '>', shlex.quote(str(files[0])))
            continue
        print(f"{i}/{len(jobs)} {arm} {outputs[0]} ", end='', flush=True)
        print(record(binary, work, dict(binary=digest(binary), pack=packs), *job), flush=True)
    if args.plan:
        return
    STUDY['export'](work / 'report', source=work / 'parent', inspection=work / 'default',
                    recordings=work / 'default')
    for name in ('summary', 'incidents', 'posture', 'companies'):
        filename = name + '.csv'
        if (HERE / filename).read_bytes() != (work / 'report' / filename).read_bytes():
            raise ValueError(f"{filename} differs from the published measurements")
    print(f"Four tables reproduced. Open {work / 'report/index.html'}")


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"Quatre Bras: {error}")

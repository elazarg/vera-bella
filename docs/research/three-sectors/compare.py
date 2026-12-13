"""Compare the same simulation inputs before and after the neutral stop.

Pass an original replay and a candidate replay. Each is an ordinary, uncompressed
rb replay JSON file. This check does not simulate, fit, or select a seed.
"""
import hashlib
import json
from pathlib import Path
import sys


def sha(path):
    with path.open('rb') as src:
        return hashlib.file_digest(src, 'sha256').hexdigest()


def movement(frame):
    return any(frame['p'][1::6]) or any(frame['p'][2::6])


def latest(frames, where):
    return max((f['t'] for f in frames[1:] if where(f)), default=None)


def compare(before, after):
    old, new = (json.loads(p.read_bytes()) for p in (before, after))
    start, stop = old['duration'], new['duration']
    old_build = old['meta'].pop('build')
    new_build = new['meta'].pop('build')
    if old['meta'] != new['meta'] or any(old[k] != new[k] for k in ('terrain2', 'units', 'persons')):
        raise ValueError('different run inputs')
    if stop > start or (stop < start and new['outcome'] != 'Inactive'):
        raise ValueError('unexpected end')
    # A terminal sample is always written. The old recording may have skipped
    # that quiet second. Its final track keys can also span the cut, so compare
    # event records by their own clocks, independently of the sample times.
    common = [e for e in old['events2'] if e[0] <= stop]
    if common != new['events2']:
        raise ValueError('different event histories before stop')
    unchanged = old == new
    if stop == start and not unchanged:
        raise ValueError('equal duration but changed replay data')
    frames = old['frames2']
    suffix = [f for f in frames if f['t'] > stop]
    # Signed position deltas include even small crawls. The recorded resolution
    # is 0.1 m. Treat speaking and free as equivalent, retaining every other
    # recorded activity. The live check uses unrounded positions.
    packed = [None] * len(old['persons'])
    later_state_changes = 0
    movers = set()
    for f in frames:
        for i, dx, dy, angle, k, count in zip(*[iter(f['p'])]*6, strict=True):
            if f['t'] > start - 300 and f['t'] > 0 and (dx or dy):
                movers.add(i)
            if (k >> 10) & 7 == 3:
                k &= ~(7 << 10)
            state = angle, k, count
            if f['t'] > stop and packed[i] != state:
                later_state_changes += 1
            packed[i] = state
    later = [e for e in old['events2'] if e[0] > stop]
    prior_reports = {tuple(e[1:]) for e in common if e[1] == 'say'}
    novel_reports = sum(e[1] == 'say' and tuple(e[1:]) not in prior_reports for e in later)
    return dict(scenario=old['scenario'], seed=old['meta']['seed'],
                pack_hash=old['meta']['pack_hash'], people=len(old['persons']),
                before_build=old_build, after_build=new_build,
                before_sha256=sha(before), after_sha256=sha(after),
                before_s=start, after_s=stop, saved_s=start-stop,
                before=old['outcome'], after=new['outcome'],
                equal_except_build=unchanged, matched_events=len(common),
                last_position_key_s=latest(frames, movement),
                people_with_motion_keys_in_last_300s=len(movers),
                last_non_speech_event_s=max((e[0] for e in old['events2'] if e[1] != 'say'), default=None),
                later_motion_samples=sum(movement(f) for f in suffix),
                later_state_changes=later_state_changes,
                later_new_reports=novel_reports,
                later_effect_samples=sum(any(f.get(k) for k in ('s','w','h','n','g','b','L')) for f in suffix),
                later_event_kinds={k:sum(e[1]==k for e in later) for k in sorted({e[1] for e in later})})


if __name__ == '__main__':
    result = compare(*map(Path, sys.argv[1:]))
    print(json.dumps(result, indent=2))
    if (result['later_motion_samples'] or result['later_state_changes'] or result['later_effect_samples']
            or result['later_new_reports'] or set(result['later_event_kinds']) - {'say'}):
        raise SystemExit('review activity after cutoff')

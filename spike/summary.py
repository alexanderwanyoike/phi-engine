#!/usr/bin/env python3
"""SPIKE: the median of N runs of spike/run-bench.sh for each value. Usage: summary.py <dir>..."""
import json, sys, glob, statistics, os

def med(values):
    values = [v for v in values if v is not None]
    return round(statistics.median(values), 3) if values else None

for folder in sys.argv[1:]:
    runs = [json.load(open(f)) for f in sorted(glob.glob(os.path.join(folder, 'run*.json')))]
    if not runs:
        print(folder, 'no runs'); continue
    get = lambda r, *path: (lambda v: v)(
        __import__('functools').reduce(lambda d, k: (d or {}).get(k) if isinstance(d, dict) else None, path, r))
    row = {
        'runs': len(runs),
        'fps': med([get(r, 'fps_from_median_interval') for r in runs]),
        'interval_med': med([get(r, 'interval_ms', 'median') for r in runs]),
        'interval_p95': med([get(r, 'interval_ms', 'p95') for r in runs]),
        'interval_p99': med([get(r, 'interval_ms', 'p99') for r in runs]),
        'interval_worst': med([get(r, 'interval_ms', 'worst') for r in runs]),
        'cpu_med': med([get(r, 'cpu_ms', 'median') for r in runs]),
        'cpu_p95': med([get(r, 'cpu_ms', 'p95') for r in runs]),
        'tick_med': med([get(r, 'cpu_tick_ms', 'median') for r in runs]),
        'render_cmd_med': med([get(r, 'cpu_render_ms', 'median') for r in runs]),
        'gpu_med': med([get(r, 'gpu_ms', 'median') for r in runs]),
        'gpu_p95': med([get(r, 'gpu_ms', 'p95') for r in runs]),
        'gpu_p99': med([get(r, 'gpu_ms', 'p99') for r in runs]),
        'gpu_worst': med([get(r, 'gpu_ms', 'worst') for r in runs]),
        'first_frame_ms': med([get(r, 'launch_to_first_frame_ms') for r in runs]),
        'renderer_init_ms': med([get(r, 'renderer_init_ms') for r in runs]),
        'early_over_2x': med([get(r, 'early_frames_over_2x_median') for r in runs]),
        'missed_144': med([get(r, 'intervals_over_1_5x_144hz_refresh') for r in runs]),
        'frames': med([get(r, 'frames_measured') for r in runs]),
    }
    passes = {}
    for r in runs:
        for k, v in (r.get('gpu_pass_ms') or {}).items():
            passes.setdefault(k, []).append(v['median'] if isinstance(v, dict) else None)
    row['pass_med'] = {k: med(v) for k, v in passes.items()}
    row['load'] = [r.get('load_average') for r in runs]
    print(os.path.basename(folder.rstrip('/')), json.dumps(row))

#!/usr/bin/env python3
"""SPIKE: raw, gzip -9 and Brotli q11 sizes of the engine files and of the whole web build."""
import brotli, gzip, os, sys, json

for folder in sys.argv[1:]:
    rows = {}
    total = [0, 0, 0]
    for dirpath, _, files in os.walk(folder):
        for f in files:
            path = os.path.join(dirpath, f)
            data = open(path, 'rb').read()
            sizes = (len(data), len(gzip.compress(data, 9)), len(brotli.compress(data, quality=11)))
            rel = os.path.relpath(path, folder)
            if rel in ('phi_web_bg.wasm', 'phi_web.js'):
                rows[rel] = sizes
            total = [a + b for a, b in zip(total, sizes)]
    kb = lambda s: [round(x / 1000, 1) for x in s]
    print(json.dumps({'build': os.path.basename(folder.rstrip('/')),
                      'wasm_kB_raw_gz_br': kb(rows.get('phi_web_bg.wasm', (0, 0, 0))),
                      'js_kB_raw_gz_br': kb(rows.get('phi_web.js', (0, 0, 0))),
                      'all_files_kB_raw_gz_br': kb(total)}))

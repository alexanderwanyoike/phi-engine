#!/bin/sh
# Web cost of each run-time path: build the cdylib, run wasm-opt -Oz, gzip -9, then run it in Node.
set -e
mkdir -p target/wasm-sizes
for f in none oil wesl; do
  if [ "$f" = none ]; then
    cargo build --lib --target wasm32-unknown-unknown --profile wasm --ignore-rust-version
  else
    cargo build --lib --target wasm32-unknown-unknown --profile wasm --features "$f" --ignore-rust-version
  fi
  cp target/wasm32-unknown-unknown/wasm/shader_composer_trial.wasm "target/wasm-sizes/$f.wasm"
  wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
    --enable-mutable-globals "target/wasm-sizes/$f.wasm" -o "target/wasm-sizes/$f.opt.wasm"
  gzip -9 -k -f "target/wasm-sizes/$f.opt.wasm"
  echo "$f: $(wc -c < "target/wasm-sizes/$f.opt.wasm.gz") bytes gzip"
  node -e '
    const b = require("fs").readFileSync(process.argv[1]);
    WebAssembly.instantiate(b, {}).then(({ instance }) => {
      console.log("  GLSL ES bytes, Standard:", instance.exports.trial_run(0), "Full (0 = fails, as expected):", instance.exports.trial_run(1));
    });' "target/wasm-sizes/$f.opt.wasm"
done

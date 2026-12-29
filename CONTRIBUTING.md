# How to contribute

## Plan the work

The [Phi Project in Notion](https://app.notion.com/p/429b86307d1c8172b171d280de39d656) contains the plan and the current status. You need access to open it.

1. A **feature** describes a result for a person who uses Phi.
2. A **PRD** explains the problem, the result and how to accept the work. The owner approves it before work on the HLDD starts.
3. An **HLDD** explains the design. The owner approves it before anyone makes Story cards.
4. A **card** is small enough for one PR that a person can review in one sitting. It lists the tests and the other cards that must be complete first.
5. A feature moves to **Release** only after a release PR merges it into `main` and the owner accepts the result.

Bug and Tech Debt cards do not need a PRD or an HLDD. Use a spike to answer one question when you do not have the facts for a decision. Do not merge code from a spike.

Put each important design decision in an ADR in `docs/adr/`.

## Use the branches

```text
feature/<name> -> dev -> main
```

1. Make a `feature/<name>` branch from the latest `dev`.
2. Open a PR from the feature branch to `dev`.
3. To make a release, open a PR from `dev` to `main`. CI also does a release build for this PR. [docs/RELEASING.md](docs/RELEASING.md) gives all the release steps, with the npm release of the SDK.

Use merge commits for all PRs. A squash merge removes the separate test and change commits. A squash or rebase merge into `main` also makes the history of `dev` and `main` different.

Do not push changes directly to `dev` or `main`. Only the owner can approve a merge.

## Make the change

1. Write a test for the new behaviour. Run it and make sure that it fails for the correct reason. Commit the test.
2. Write the smallest change that makes the test pass. Commit the change.
3. Improve the code in separate commits. Keep the tests successful.

Each commit does one thing. Keep format changes, renames and refactors separate from changes in behaviour. Use a prefix such as `feat`, `fix`, `test`, `refactor`, `docs`, `build` or `ci`.

Because some commits contain a test that must fail, use `git bisect skip` for those commits. Do not run the tests in a pre-commit hook.

Documentation and format changes do not need new tests.

### Change a template

The 2D and 3D starter games are real projects in `templates/<name>/`. `phi new` copies them from the `phi` binary, so rebuild `phi` after you change a template. Change a template as a game: run it with `cargo run -p phi_cli -- run templates/<name>`. Each template has its own ESLint, Prettier and TypeScript setup, because it must work alone after `phi new` copies it. Prettier formats the `.scn` scene files and the `.pfb` prefab files with its JSON parser, and `.gitattributes` tells GitHub to show them as JSON. In the template folder, run `yarn format:check`, `yarn typecheck` and `yarn lint`. The `description` in its `package.json` is the text that `phi new --list` shows. Each template and example commits a `phi-names.d.ts`. After you change `phi.toml` or a scene file of one of them, `phi run` of the folder writes the file again. You can also run `cargo run -p phi_cli -- types <folder>`. Commit the file. A cargo test fails when the file is out of date.

When a template dependency changes, [update its lockfile](docs/RELEASING.md#update-a-template-lockfile).

After you change a template or `phi new`, check a new project from each template as CI does. The script needs an empty folder outside the repository, and `mktemp -d` makes a new one for each run:

```bash
cargo build -p phi_cli
scripts/check-new-projects.sh target/debug/phi "$(mktemp -d)"
```

## Meet the quality rules

- Correct the cause of a problem. Do not add a workaround.
- Follow the [script API style guide](docs/API_STYLE.md) for each new or changed public name in `sdk/` and each new script example.
- Do not merge `TODO` comments, code that is not used, or code that only looks complete. Put later work on a card.
- Do not hide errors or turn off a check to make CI pass.
- A test that checks a log line captures the log with `phi_test_log`, not with `tracing::subscriber::with_default`. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) gives the reason.
- Say that something works only if a test or recorded manual check proves it. Keep the docs and website in agreement with the code.
- Use a well-maintained library with a permissive license when it meets the need. If you do not use one, give the reason in the PR.

## Check and review the change

The repository pins Rust in `rust-toolchain.toml`. Rustup selects the version, Clippy, rustfmt and the WebAssembly target from the file. CI uses the same file.

The workspace tests also test `phi build --web`. They need the WebAssembly target of Rust, `wasm-opt`, and the `wasm-bindgen` CLI at the version of the `wasm-bindgen` crate in `Cargo.lock`. On Linux x86_64, install them with these commands. On other systems, get binaryen from its [releases page](https://github.com/WebAssembly/binaryen/releases).

```bash
rustup toolchain install
cargo install wasm-bindgen-cli --version 0.2.130 --locked
scripts/install-binaryen.sh ~/.local/binaryen
export PATH="$HOME/.local/binaryen/bin:$PATH"
```

To upgrade Rust, change the channel in `rust-toolchain.toml`. Update the workspace `rust-version` in `Cargo.toml` if the minimum supported version changes. Install the new toolchain and run the local checks below and the CI checks in a PR before merging.

Run these commands before you push:

```bash
yarn install --frozen-lockfile
yarn format:check
yarn typecheck
yarn lint
cargo build --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

CI runs the same tests with [cargo-nextest](https://nexte.st/) in 3 parts on parallel runners (the web build tests, and two halves of the other tests), with the settings in `.config/nextest.toml`. Nextest runs each test in its own process, and runs tests of different programs at the same time. So a test must not share a file or a folder with another test, also in another program. You do not need nextest: `cargo test` runs the same tests.

If a test in a `workspace-tests` job stops with a crash such as SIGSEGV, the job writes the stack of each thread. It writes one crash for each test program, for 5 programs at most. Look at the step "Write the stacks of the tests that crashed", or at the artifact of the run with a name that starts with `core-traces`. Rust functions have their names there but no line numbers, because CI builds without debug information.

`yarn typecheck` checks the SDK with the root `tsconfig.json`, and each example with the `tsconfig.json` in its folder. Each example is a separate program, so a name that one game adds to the SDK types is not visible in the other games. ESLint uses the `tsconfig.json` that is nearest to each file. When you add an example, give it a `tsconfig.json` and add `tsc -p examples/<name>` to the `typecheck` script in the root `package.json`.

`yarn typecheck` also checks the type tests of the SDK in `tests/sdk-types/`. A line that the SDK types must refuse has a `// @ts-expect-error` comment with the reason. If the types accept that line, `tsc` gives an error, so the test fails. The package does not include these tests.

Also run the browser tests before you push. They need the tools above, Bun, Chromium for Playwright, a headless graphics backend and cwebp. The animation fixture generates its desktop reference pictures and WebP preview before the web build:

```bash
yarn playwright install chromium
yarn test:web
```

If the change affects `phi build --web`, also check `phi` with the `prebuilt-web-engine` feature, as CI does. The tests use small fixture engine files. Remove them after the tests, so that a later build with the feature does not put them in `phi`. Some tests of the web build, in `crates/phi_cli/tests/build_web/project_side.rs`, read only the files that `phi` makes from the project, so they run only with this feature. These commands also run them without `wasm-opt` and `wasm-bindgen`, because the feature needs only Bun:

```bash
mkdir -p crates/phi_cli/web-engine
cp -r crates/phi_cli/tests/fixtures/web_engine/. crates/phi_cli/web-engine/
cargo clippy -p phi_cli --all-targets --locked --features prebuilt-web-engine -- -D warnings
cargo test -p phi_cli --locked --features prebuilt-web-engine
rm -r crates/phi_cli/web-engine
```

If the change affects the window host or the save store, also run the window tests, as CI does. On Linux, they need Xvfb, xrandr, xmessage, metacity, wmctrl, xdotool and the Mesa OpenGL driver. Each test starts its own virtual screen:

```bash
cargo test --workspace --locked --test window_exit --test window_modes -- --ignored --test-threads=1
```

If the change affects the game interface or the scripts, also check the frame time of the Lampwarden HUD, as CI does. It builds the engine with optimisations, and fails if the median frame is above the limit:

```bash
cargo bench --locked -p phi_engine --bench hud_frame_time
```

If the change can make frames faster or slower, measure the frame time with the bench. It runs the example games and a stress scene of 1,000 entities. Run it on `dev` and on your branch in turns, at least three times each. Use the same computer and the same power mode. Put the fps of both branches in the PR. Run the bench with these commands:

```bash
cargo bench --locked -p phi_engine --bench frame_time
cargo bench --locked -p phi_engine --bench frame_time -- stress_1000
```

The checksum is a hash of all transforms at the end. If the checksums are different, the change made the games do something different.

Also complete the checks in [AGENTS.md](AGENTS.md) that apply to the change. Use the feature as a user would. For a visual change, put screenshots of the result in the **Tested** section of the PR. Use image URLs that all reviewers can open.

For code PRs into `dev`, CI runs Rust, TypeScript, Linux render, WebAssembly compile and workflow checks. TypeScript checks include the templates and site. For a release PR into `main`, CI adds the Windows and macOS render tests. It also runs each template headless, checks new projects, builds and tests the web game, and measures HUD frame time. CI checks the release build and SDK publish dry run. Use the `full-ci` label on a PR into `dev` to run these additional checks. Its npm dry run uses a temporary SDK version, so the released version does not fail the check. Documentation-only PRs do not run the code jobs. The website workflow runs on relevant PRs into `main` and pushes to `main`.

After you open the PR, get a review from a person or agent that did not write the change. Correct each problem, or explain why it is not part of the PR. Then get another review. A PR with only a few changed lines, one configuration change or a fix in one file needs only one review.

# How to release Phi

A release puts a new version of Phi on `main` and a new version of the `phi-engine` SDK package on npm. The Cargo crates and the SDK package always have the same version.

The release workflow (`.github/workflows/release.yml`) starts when you push a release tag. It builds `phi` for five targets and tests the install on clean computers. Then it publishes the package to npm and makes the GitHub release with the archives, `sha256.sum`, `install.sh` and `install.ps1`. There is no step after the tag. The npm publish uses [trusted publishing](https://docs.npmjs.com/trusted-publishers) (OIDC), so GitHub has no npm token.

[dist](https://axodotdev.github.io/cargo-dist/) generates `release.yml` from `dist-workspace.toml`. Do not edit `release.yml` by hand. Change `dist-workspace.toml` and run `dist generate`. `dist plan` fails when `release.yml` is out of date, and the release dry run runs `dist plan`.

## Make a release

Do these steps for each release. The examples use version `0.4.0`.

### 1. Bump the version on `dev`

Make one commit on a feature branch from `dev` that changes the version in all of these places:

- `version` in `[workspace.package]` in `Cargo.toml`.
- `Cargo.lock`. Run `cargo update --workspace` to write the new crate versions.
- `version` in `sdk/package.json`.
- The `phi-engine` range in the `package.json` of each example and each template, for example `"phi-engine": "^0.4.0"`. `phi new` copies the template range into each new project.

Then run `yarn install` and `cargo test --workspace --locked`. The version tests in `crates/phi_cli/tests/sdk_package.rs` fail if these versions do not agree.

Merge the feature branch into `dev` with a PR, as for all changes to `dev`.

### 2. Merge `dev` into `main`

Open a release PR from `dev` to `main`. CI also does a release build for this PR, and runs `npm publish --dry-run` in `sdk/`. The npm dry run fails if npm already has the version in `sdk/package.json`. CI also runs the release dry run (`release-dry-run.yml`). It builds the engine files one time and builds `phi` with them, with dist, on each release target. It then checks the archives against `sha256.sum`, and runs the install test (`install-test.yml`). The install test installs the archives from a local server on five clean computers with no Rust. Then it makes a project from each template, runs it, and builds it for the web. A PR that changes the release files (`dist-workspace.toml` or the release workflows, for example) also runs the dry run. `dist-workspace.toml` holds the dist settings. Merge the PR with a merge commit.

### 3. Tag the merge commit

```bash
git fetch origin
git tag v0.4.0 origin/main
git push origin v0.4.0
```

The tag must be `v` and the version in `sdk/package.json` and `Cargo.toml`. The workflow runs these jobs in this order:

1. `plan` (dist) and `custom-web-engine`. `web-engine.yml` builds the engine files one time.
2. `build-local-artifacts` builds `phi` with the engine files on each target.
3. `build-global-artifacts` makes `sha256.sum` and the installers. At the same time, two more jobs run:
   - `custom-release-checks` runs `release-checks.yml`. It stops the release if the tag does not agree with the version in `sdk/package.json` or in `Cargo.toml`. It also stops the release if the tagged commit is not on `main`. It also runs `yarn format:check`, `yarn typecheck` and `yarn lint`.
   - `custom-install-test` runs `install-test.yml` on the five targets.
4. `host` runs only when the release checks and the install test pass.
5. `custom-publish-npm` runs `publish-npm.yml`. It first makes sure that the run has the global release files. Then it runs `npm publish` in `sdk/`.
6. `announce` makes the GitHub release with the files and their [attestations](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations).
7. `custom-install-smoke` runs `install-smoke.yml`. It installs with the real one-line command and the SDK from npm on Linux, macOS and Windows. It cannot stop the release, but a failure shows a problem that users have. It does not run for a prerelease, because `latest/download` never gives a prerelease.

The release checks and the install test are global artifacts jobs, because `host` checks their results. A failed job in `host-jobs` would not stop `announce`, so the checks are not host jobs.

The dist `host` job also runs when the jobs before it are skipped. For example, a failed `custom-web-engine` stops the builds. So `publish-npm.yml` needs the `artifacts-build-global` artifact, which only a run with the builds has. Without it, `custom-publish-npm` fails before `npm publish`, and `announce` does not run. A prerelease skips `custom-publish-npm`, so this check does not protect a prerelease.

npm checks the name of the calling workflow, so the trusted publisher names `release.yml`. The `custom-publish-npm` job in `release.yml` and the job in `publish-npm.yml` both have the `id-token: write` permission that trusted publishing needs.

npm adds a [provenance statement](https://docs.npmjs.com/generating-provenance-statements) to each version that a trusted publisher publishes from a public repository. You do not set `--provenance`.

### 4. Make sure that npm has the new version

```bash
npm view phi-engine version
```

On the `phi-engine` page on npmjs.com, the new version shows its provenance.

The publish job can pass while npm still processes the version, and the install smoke test waits up to 30 minutes for it. If the version does not appear, open the `phi-engine` page on npmjs.com. A trusted publisher that allows only a staged publish puts the version in a queue, and the owner must approve it with 2FA. This happened to 0.10.2. After the owner approves it, re-run the failed smoke jobs.

Then make sure that GitHub has the release page:

```bash
gh release view vX.Y.Z
```

If a job fails before `npm publish`, npm and GitHub have nothing. For a prerelease, GitHub can show a release with no files. Delete it with `gh release delete vX.Y.Z`. Then delete the tag, fix the problem on `dev`, and tag the new merge commit with the same version.

If `custom-publish-npm` passed and `announce` failed, npm has the version and GitHub has no release. Use "Re-run failed jobs" on the workflow run. Do not use "Re-run all jobs", because the npm publish fails when npm already has the version.

## Update a template lockfile

When a template dependency changes, update its `yarn.lock` outside the Yarn workspace. For example, use these commands for the 2D template:

```bash
template_work="$(mktemp -d)"
cp templates/2d/{package.json,yarn.lock} "$template_work/"
yarn --cwd "$template_work" install && cp "$template_work/yarn.lock" templates/2d/yarn.lock
rm -r "$template_work"
```

Commit the updated lockfile with the manifest. If the SDK version changes, update its lock entry after npm publishes that version.

## Trusted publisher setup, one time only

The owner does these steps one time, with their own npm login. Do not put an npm token in GitHub.

A new trusted publisher expires if it does not publish in 2 days. Then you cannot use it or edit it. Thus add it only when the next release is ready, immediately before you push its tag. After its first publish, it does not expire.

1. Make sure that 2FA is on for your npm account.
2. Add a trusted publisher for GitHub Actions. Use one of these methods:

   - On npmjs.com, open the settings of `phi-engine`. Under **Trusted Publisher**, select **GitHub Actions** and set:
     - Organization or user: `alexanderwanyoike`
     - Repository: `phi-engine`
     - Workflow filename: `release.yml`
     - Environment name: leave it empty.
     - Allowed actions: select the option that allows `npm publish`. If you do not select it, a new trusted publisher allows only `npm stage publish`, and the workflow cannot publish.
   - With npm 11.15.0 or later, in `sdk/`:

     ```bash
     npm trust github --repo alexanderwanyoike/phi-engine --file release.yml --allow-publish
     ```

     The npm CLI allows only one trusted publisher for each package. If `npm trust list` shows an old one, remove it first with `npm trust revoke --id <id>`.

3. On npmjs.com, open the settings of `phi-engine`. Under **Publishing access**, select **Require two-factor authentication and disallow tokens**. Then select **Update Package Settings**. Trusted publishing still works, because it does not use a token.
4. Push the release tag in the next 2 days (step 3 of [Make a release](#make-a-release)). Make sure that the `custom-publish-npm` job passes and that npm has the new version.

If the 2 days end before the workflow publishes, delete the trusted publisher and add it again.

If the `custom-publish-npm` job fails with an authentication error, make sure that the trusted publisher has exactly the values above. npm does not check them when you save them. It checks them only when the workflow publishes.

## History of the first npm release

- The owner released Phi v0.1.0 on 2026-12-02 without npm.
- Nobody published 0.2.0 to npm.
- The owner published 0.3.0 by hand from the `v0.3.0` tag on 2026-12-03. It is the first `phi-engine` version on npm. The placeholder version `0.0.0-stage` on npm is from that first publish.
- From the next release, the release tag publishes the package from CI.
- The owner made the GitHub release pages for v0.1.0 to v0.3.0 by hand. The release workflow made no pages for v0.4.0 to v0.8.0, so Claude made them on 2026-12-14 with generated notes. From v0.9.0, the `github-release` job made them. From the first release after dist, the dist `announce` job makes them, with the release files.

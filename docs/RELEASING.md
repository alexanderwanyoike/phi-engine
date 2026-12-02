# How to release Phi

A release puts a new version of Phi on `main` and a new version of the `phi-engine` SDK package on npm. The Cargo crates and the SDK package always have the same version.

The release workflow (`.github/workflows/release.yml`) does not publish a public version. It stages the package on npm. The owner must approve the staged version with 2FA before it becomes public. CI never approves a release.

## Make a release

Do these steps for each release. The examples use version `0.3.0`.

### 1. Bump the version on `dev`

Make one commit on a feature branch from `dev` that changes the version in all of these places:

- `version` in `[workspace.package]` in `Cargo.toml`.
- `Cargo.lock`. Run `cargo update --workspace` to write the new crate versions.
- `version` in `sdk/package.json`.
- The `phi-engine` range in the `package.json` of each example and each template, for example `"phi-engine": "^0.3.0"`. `phi new` copies the template range into each new project.

Then run `yarn install` and `cargo test --workspace --locked`. The version tests in `crates/phi_cli/tests/sdk_package.rs` fail if these versions do not agree.

Merge the feature branch into `dev` with a PR, as for all changes to `dev`.

### 2. Merge `dev` into `main`

Open a release PR from `dev` to `main`. CI also does a release build for this PR. Merge it with a merge commit.

### 3. Tag the merge commit

```bash
git fetch origin
git tag v0.3.0 origin/main
git push origin v0.3.0
```

The tag must be `v` and the version in `sdk/package.json`. The release workflow stops before it publishes if:

- the tag does not agree with the version in `sdk/package.json`, or
- the tagged commit is not on `main`.

Then the workflow runs the SDK checks (`yarn format:check`, `yarn typecheck` and `yarn lint`) and runs `npm stage publish` in `sdk/`. It uses trusted publishing (OIDC), so the repository has no npm token.

### 4. Approve the staged version

The owner approves the staged version with 2FA. Use one of these methods:

- On npmjs.com, open the staged versions of `phi-engine` and approve `0.3.0`.
- With npm 11.15.0 or later:

  ```bash
  npm stage list phi-engine
  npm stage approve <stage-id>
  ```

Then make sure that npm has the new version:

```bash
npm view phi-engine version
```

## First npm release (0.2.0), one time only

Phi v0.1.0 was released on 2026-12-02 without npm. The first npm version of `phi-engine` is 0.2.0.

The release workflow cannot publish the first version. You can add a trusted publisher only to a package that exists on npm. Thus the owner publishes 0.2.0 from their own computer. No npm token goes into GitHub.

1. Make an npm account and turn on 2FA.
2. Do steps 1 and 2 of [Make a release](#make-a-release) for version 0.2.0. Then tag the merge commit `v0.2.0` and push the tag.

   The tag starts the release workflow. The workflow cannot publish yet, so it fails at the last step. This is expected.

3. Install Node 22.14 or later. Then install the npm version that the "Install npm" step of `.github/workflows/release.yml` installs, for example:

   ```bash
   npm install --global npm@<version>
   ```

4. Log in to npm:

   ```bash
   npm login
   ```

5. Get a clean checkout of the tag and run the SDK checks:

   ```bash
   git clone https://github.com/alexanderwanyoike/phi-engine.git phi-engine-release
   cd phi-engine-release
   git checkout v0.2.0
   yarn install --frozen-lockfile
   yarn format:check
   yarn typecheck
   yarn lint
   ```

6. Stage the package:

   ```bash
   cd sdk
   npm pack --dry-run
   npm stage publish
   ```

   Make sure that `npm pack --dry-run` lists only the `.ts` files, `README.md` and `package.json`. For a new package, npm also makes a public placeholder version `0.0.0-stage`. The staged 0.2.0 is not public until you approve it.

7. Approve 0.2.0 with 2FA, as in [step 4](#4-approve-the-staged-version).
8. Make sure that `npm view phi-engine version` gives `0.2.0`.

### Add the trusted publisher before the next release

A new trusted publisher expires if it does not publish in 2 days. Then you cannot use it or edit it. Thus do these steps only when the next release is ready, immediately before you push its tag.

1. On npmjs.com, open the settings of `phi-engine`.
2. Add a trusted publisher for GitHub Actions:
   - Organization or user: `alexanderwanyoike`
   - Repository: `phi-engine`
   - Workflow filename: `release.yml`
   - Environment name: leave it empty.
   - Allowed actions: do not allow `npm publish`. npm always lets a trusted publisher run `npm stage publish`.
3. Under **Publishing access**, select **Require two-factor authentication and disallow tokens**. Then select **Update Package Settings**. Trusted publishing still works, because it does not use a token.
4. Push the release tag in the next 2 days (step 3 of [Make a release](#make-a-release)). Make sure that the workflow stages the version, then approve it.

If the 2 days end before the workflow publishes, delete the trusted publisher on npmjs.com and add it again.

# Ticket: The Dev Container and CI run different ShellCheck releases

<!-- Filed on 2026-12-30 from the backlog entry
     the-dev-container-and-ci-run-different-shellcheck-releases, by the maintainer's mini triage of
     that evening, without a spec. The pull request of ticket 01 of triage-2026-12-30 (#178) found
     it. The line numbers stand here as on 13270a70; the runner image and the releases of
     ShellCheck as read on 2026-12-30. -->

## What to build

The Dev Container and CI install the same ShellCheck release, a release with its checksum, and
the pin check holds the two equal, as it holds Rust, cargo-deny, cargo-mutants, and gitleaks. A
green `nuc gate` in the Dev Container then decides the declared checks "ShellCheck" and "Own
ShellCheck" of `nuc.toml` as CI runs them.

How each side gets its ShellCheck today:

- **The Dev Container** installs the package of the base image's Debian archive, unpinned
  (`.devcontainer/devcontainer.json:50`, entry `"shellcheck"` of `postCreateCommand`, the comment
  at `:40-48`): release 0.10.0 in the Dev Container on 2026-12-30.
- **CI** installs nothing for it. The header of `.github/workflows/checks.yml` says ShellCheck
  "ships preinstalled on the GitHub-hosted runner image" (`:13-14`). The job runs on
  `ubuntu-latest` (`:76`), which the README of actions/runner-images maps to Ubuntu 26.04; the
  failed job of #178 names the image ubuntu-26.04, version 20261214.36.1 ("Set up job"), whose
  readme lists the package `shellcheck` 0.11.0-2. ShellCheck 0.11.0 reports SC2329, which 0.10.0
  does not, the failure of #178. The log of the job prints no release.

How the other tools are pinned, the golden path:

- Rust by `rust-toolchain.toml` and the Rust Feature; cargo-deny and cargo-mutants by
  `cargo install --locked … --version <v>` in `postCreateCommand` (`:51`) and in the steps of
  `.github/workflows/checks.yml` (`:118-121`), with their versions in the cache key and its
  restore keys (`:112-115`).
- gitleaks by its release archive, downloaded by `curl` and verified by `sha256sum -c` against a
  SHA-256 written beside the URL, in the entry `"gitleaks"` (`:52`) and in the step "Install
  gitleaks" (`:122-131`). gitleaks publishes a checksum file for each release.
- `.github/scripts/check-pins.sh`, the declared check "Pin check" of `nuc.toml` (`:187-189`),
  reads each pin on both sides and fails where two differ or one is missing (its header
  `:1-29`; gitleaks at `:109-115`). Its self-test `.github/scripts/test-check-pins.sh`, the check
  "Pin check self-test" (`:183-185`), changes one pin of a copy per case (gitleaks at `:84-90`).

ShellCheck publishes its release archives on GitHub (koalaman/shellcheck), as
`shellcheck-v<v>.linux.x86_64.tar.xz`, for x86_64 alone here, as the gitleaks pin takes
`linux_x64` alone, and from 0.11.0 on as `.tar.gz` too, but no checksum file; the GitHub API
reports a `sha256:` digest for each asset of 0.11.0 and 0.12.0, and none for 0.10.0 and the
releases before it. 0.12.0 is the newest release (2026-12-03).

### The maintainer's decisions before the work

The session asks these first and implements nothing before the maintainer answers them.

1. **Which release?**
   - (a) 0.10.0, the Dev Container's today: CI moves back one release; `.tar.xz` only, and GitHub
     reports no digest of its asset, so the checksum of question 2 would rest on one download alone.
   - (b) 0.11.0, CI's today: the Dev Container moves forward one release; CI passes with it
     today, and the SC2329 directives the scripts already carry stay needed.
   - (c) 0.12.0, the newest: both move; it may report findings on scripts that pass today, which
     the same branch must fix.

   Recommendation: (b). It changes what CI finds in nothing, so the change only moves the Dev
   Container, and a raise to 0.12.0 is one later commit the pin check then holds.
2. **Where does the checksum come from, and where does it live?**
   - (a) A SHA-256 literal beside the URL in the entry `"shellcheck"` of
     `.devcontainer/devcontainer.json` and in a step "Install ShellCheck" of
     `.github/workflows/checks.yml`, as for gitleaks; the pin check compares the release and the
     checksum. The value is GitHub's digest of the asset, confirmed by `sha256sum` of one
     download, with the date it was read in the comment.
   - (b) One file in the tree, such as `.devcontainer/shellcheck.sha256`, that both sides hand to
     `sha256sum -c`; the pin check compares the release only, since one value cannot differ.
   - (c) No download: the Dev Container keeps Debian's package, and CI pins a runner image.
     Debian and Ubuntu ship different releases (0.10.0 and 0.11.0 today), so the two stay apart;
     it does not meet the maintainer's decision.

   Recommendation: (a). It is the form the pin check already reads for gitleaks, so the new code
   copies a golden path, and a raise is one commit on both sides.
3. **Does an ADR decide it?** The Dev Container trades the signature of Debian's archive for a
   pinned checksum of a download, a choice of the supply chain no ADR decides. What it touches:
   - OPS-dev-container-with-nuc decides the definition and names Rust and cargo-deny, not
     ShellCheck. Its *Alternatives* reject a prebuilt cargo-deny for the checksum per release and
     platform it needs, the cost this pin takes on. Its *Enforcement* names what the pin check
     compares, without ShellCheck.
   - SEC-action-references-by-nuc-sense is touched only if CI takes ShellCheck by an action of
     the Marketplace; a `run:` step that downloads it touches no action reference.
   - SEC-secret-scan-as-declared-check carries the gitleaks pin, the golden path, and stays as it
     is.

   Options:
   - (a) No ADR: the pin check's header and the comments of both files carry the pin, and the
     self-test's `Verifies:` lines stay.
   - (b) A `proposed` project ADR, by the skill `propose-adr`, that decides ShellCheck's source
     and its pin, which the self-test then cites; the maintainer accepts it before the work
     lands.
   - (c) An action that installs ShellCheck: it touches SEC-action-references-by-nuc-sense and
     adds a dependency for one download.

   Recommendation: (a). ShellCheck is development-only tooling, which
   NUC-decisions-are-proposed-then-accepted §2 exempts, and the maintainer's decision of
   2026-12-30 already fixes the shape; a raise or a revert is one commit. Against it stands the
   same NUC-decisions-are-proposed-then-accepted §2, which asks for an ADR where a reader without
   the conversation takes the choice for a mistake, here the signed archive given up for a
   download, and that the three other tool pins each stand in an ADR. Under (a) the pin check
   compares what no ADR's *Enforcement* names, the class of the backlog entry
   the-pin-check-adrs-do-not-name-the-cache-key-comparison; the session names both in its
   hand-off.
4. **What of the template's text?** `CONTRIBUTING.md:31-33` says the Dev Container installs
   ShellCheck "and CI's runner ships" it, and the header of `.github/workflows/checks.yml` says
   the same (`:13-14`, and `:36-40` on a matrix). Both are the template's text, as hivevm/nuc
   carries it at v0.18.0 and on main (read on 2026-12-30), which a take-up may write again.
   - (a) The project corrects both, and the session files a finding about the template in the
     backlog (NUC-template-learns-from-projects).
   - (b) The project leaves both, and the new step's comment says that the project installs its
     own release.

   Recommendation: (a), so no document says what the project no longer does.

## Acceptance criteria

The criteria stand for the recommendations; where the maintainer picks another option, the
session writes the criteria that change here before the work.

- [ ] Given a copy of the pins whose ShellCheck release differs between the Dev Container and CI,
  or whose ShellCheck checksum differs, or that lacks either pin on one side, when
  `.github/scripts/test-check-pins.sh` runs, then each case expects the pin check to fail; and
  run against `.github/scripts/check-pins.sh` as it stands on the base, those cases fail: the run
  is seen to fail before the change.
- [ ] Given this repository's pins, when the pin check runs, then it passes, and its line names
  ShellCheck beside the other tools.
- [ ] Given the existing cases of the self-test, when it runs, then they pass; a case that changes,
  such as the one that replaces every SHA-256 of the workflow (`:88-90`), says why in the commit.
- [ ] Given the Dev Container rebuilt from the branch, when `shellcheck --version` runs in it,
  then it prints the pinned release. The maintainer rebuilds it, or the session runs the entry
  `"shellcheck"` by hand in a scratch directory and shows its output.
- [ ] Given the branch's run of CI, when its log of the install step is read
  (`gh run view --log`), then it shows the pinned release, and `command -v shellcheck` in the job
  finds the one installed, not the image's package.
- [ ] Given the change, when `grep -n -i shellcheck` runs over `.devcontainer/devcontainer.json`,
  `.github/workflows/checks.yml`, `.github/scripts/check-pins.sh`, and `CONTRIBUTING.md`, then
  each comment and sentence it finds says what the files do after it, and none says that the
  runner image or CI's runner ships ShellCheck.
- [ ] Given the change, when `nuc sense backlog` runs, then it lists an entry, created in a
  commit of its own, that names the template's sentence in `CONTRIBUTING.md` and the header of
  its `.github/workflows/checks.yml` as saying that CI's runner ships ShellCheck
  (NUC-template-learns-from-projects §1).
- [ ] Given the change, when `git diff --stat <base> -- docs/adr/ docs/SPECIFICATION.md` runs,
  then it prints nothing, unless the maintainer picked option (b) of question 3.
- [ ] Given the change, when `nuc check` and `nuc gate` run in the Dev Container with the pinned
  release, then both pass, "ShellCheck" and "Own ShellCheck" among them.

`<base>` is the commit this ticket's branch was cut from.

## Read first

- Touches: `.devcontainer/devcontainer.json`, the comment `:40-48` and the entries `:50-52` of
  `postCreateCommand`; `.github/workflows/checks.yml`, its header `:13-17` and `:36-40`, the
  toolchain steps `:95-131`; `.github/scripts/check-pins.sh`; `.github/scripts/test-check-pins.sh`;
  `nuc.toml`, the tables "Pin check self-test", "Pin check", "ShellCheck", and "Own ShellCheck"
  (`:92-98`, `:183-203`), which stay as they are; and, by question 4, `CONTRIBUTING.md:31-33`.
- The ADRs that bind the paths, by `nuc sense binding-adrs --compact` with a `--path` for each;
  OPS-dev-container-with-nuc, SEC-secret-scan-as-declared-check, and NUC-checks-run-by-nuc by
  their *Decision* and *Enforcement*.
- The golden path: the gitleaks pin, in both files and in the pin check (`:109-115`) and its
  self-test (`:84-90`), as SEC-secret-scan-as-declared-check brought it.
- The seam: the pin check's self-test, which runs the check on a copy of the three files of pins.
- Beside it, not in scope: the backlog entry the-pin-check-adrs-do-not-name-the-cache-key-comparison
  reads the same check.

## Blocked by

- None (can start immediately)

## Mode

with the human. The maintainer decided on 2026-12-30 that the maintainer works this ticket, and
it waits for the answers to the four questions above: the release, the checksum's source and
place, whether an ADR decides the supply chain, and the template's text. The rebuilt Dev
Container and the run of CI are seen only once the maintainer rebuilds it and has the branch
pushed. Stop: the session hands off with what it found where a release reports findings beyond
what the scripts already disable, where the pin check would need to read a form other than the
one the maintainer picked, or where the checks stay red after three attempts.

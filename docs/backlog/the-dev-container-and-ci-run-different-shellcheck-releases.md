# The Dev Container and CI run different ShellCheck releases

**Observed:** On 2026-12-30 the pull request of ticket 01 of triage-2026-12-30 (#178) passed `nuc
gate` in the Dev Container and failed "Own ShellCheck" in CI. CI's ShellCheck reported SC2329 (info,
"This function is never invoked") on a function the self-test calls only indirectly; the Dev
Container's ShellCheck 0.10.0 reports no SC2329 on the same commit, and the log of CI prints no
release. The fix added SC2329 beside SC2317 in the script's `# shellcheck disable=` directive, the
form six other self-tests already use. The pin check holds Rust, cargo-deny, cargo-mutants, and
gitleaks equal between the Dev Container and CI, not ShellCheck, so a session's green gate does not
decide the ShellCheck of CI.

**Where:** `.devcontainer/devcontainer.json:50` installs ShellCheck from the distribution's
packages; CI takes the ShellCheck of its runner image; the pin check (`[[check]]` "Pin check" in
`nuc.toml`) does not list it.

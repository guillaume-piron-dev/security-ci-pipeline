# security-ci-pipeline

A security audit pipeline for GitHub Actions, attached to a deliberately small Rust project.
The Rust code is not the point: the workflow is.

## What runs on every push and pull request

| Job | Tool | What it checks |
|---|---|---|
| Secrets | gitleaks | Credentials committed to the repository, including its history |
| Static analysis | semgrep | Insecure code patterns, reported to the Security tab (SARIF) |
| Dependencies and misconfigurations | trivy | Known vulnerabilities in dependencies, risky configuration files |
| SBOM | syft | Software bill of materials in SPDX format, kept as a build artifact |
| Rust advisories | cargo-audit | RustSec advisories against `Cargo.lock` |

The workflow also runs once a week, because new advisories are published against code that has not changed.

## Design choices

- **Actions pinned by commit SHA.** In March 2026 the version tags of a widely used scanning action were
  redirected to malicious commits. A tag can be moved; a full SHA cannot. Dependabot proposes the updates.
- **Least privilege.** The workflow token is read-only by default. Only the jobs that upload results get
  `security-events: write`.
- **No stored credentials.** Checkouts use `persist-credentials: false`.
- **Scanner image pinned by digest** for semgrep.

## Reuse

Copy `.github/workflows/security-audit.yml` and `.github/dependabot.yml` into a repository.
The Rust job is skipped automatically when there is no `Cargo.lock`.
Uploading results to the Security tab is free on public repositories.

## Local run

```
cargo test
```

---
status: accepted
area: build
scope: repo
---

# Releases

Gildframe releases are built by GitHub Actions from a signed tag on main, as static musl binaries for x86-64 and arm64 Linux with checksums and build provenance, rather than built on the maintainer's machine.
Anyone can check which commit and workflow made a binary.
The cost is trusting GitHub's runners and Sigstore, and no macOS binaries yet.

## Decision

- Pushing a `vX.Y.Z` tag runs `.github/workflows/release.yml`, which publishes only when GitHub verifies the tag's signature, the tagged commit is on `main`, and the tag names `Cargo.toml`'s version.
- `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` are each built natively, with `--locked`, the pinned toolchain, and build paths remapped.
- Each archive holds the binary, `LICENSE`, `README.md`, and the bundled fonts' licence, which the binary carries.
- Pull requests run the builds, publishing nothing.
- The release carries the archives, `SHA256SUMS`, and a build-provenance attestation of each, and takes its notes from the tag's message, as Muniment's [releases](https://github.com/vixygrey/muniment/blob/main/docs/decisions/releases.md) sets out.
- Only the publish job can write contents or attestations.

## Options considered

- **Built in CI, with provenance (chosen):** as Hedgewitch's releases are, so a binary traces to its commit and workflow.
- **Built and uploaded by the maintainer:** nothing to check a binary against.
- **cargo-dist:** a generated workflow, and another tool to pin and trust.

## Consequences

- macOS binaries, Homebrew, and crates.io wait for issues of their own.
- A tag GitHub can't verify fails its release, and must be deleted and pushed again.

## History

- 2026-12-28: first recorded (#23).

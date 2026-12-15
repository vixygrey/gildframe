# Security policy

## Status and supported versions

Gildframe is a seedling: nothing is released yet, and no version is supported.
Once releases exist, only the latest one receives security fixes.

## Reporting a vulnerability

Report vulnerabilities privately, through GitHub's [private vulnerability reporting](https://github.com/vixygrey/gildframe/security/advisories/new).
Do not open a public issue, pull request, or discussion for a suspected vulnerability.

A useful report says what the problem is, which version or commit it affects, how to reproduce it, and what an attacker gains.
If an AI tool helped you find or write it up, confirm the problem yourself first and include a working reproduction.

## What to expect

Gildframe is maintained by one person, so these are targets, not guarantees:

- an acknowledgement within 7 days;
- a fix prepared privately, released, then published as a GitHub security advisory that credits you unless you prefer otherwise.

If you hear nothing after 7 days, follow up on the advisory.

## Scope

Gildframe reads palette files, themes and artwork that may come from someone else, and writes theme files and images that end up in dotfiles, repositories and READMEs.
In scope is anything that breaks the promises it makes about that:

- a crafted palette file, theme, SVG or image that makes Gildframe run code, write outside the output path it was given, or exhaust memory or disk;
- writing or overwriting a file it wasn't asked to write;
- generated output that carries active content, such as a script or an event handler in an SVG, or a theme file that runs a command when it is loaded;
- `gildframe check` passing art or a theme that breaks the palette rules it claims to enforce, in a way someone could exploit to get unchecked content past CI or Hedgewitch;
- once the optional image-model engine exists ([#27](https://github.com/vixygrey/gildframe/issues/27)): exposing its API key, which comes only from an environment variable and is never written or logged, or contacting any network service without being asked to.

Out of scope: vulnerabilities in Gildframe's dependencies, Rust, or an image-model service themselves, which go to their own projects, though tell us if Gildframe uses one unsafely; and anything that needs control of your machine or GitHub account already.

## Dependencies

Dependabot keeps the Cargo dependencies, the pinned Rust toolchain, the GitHub Actions and the pre-commit hooks current, after a 7-day cooldown that security updates skip.
Gildframe has no dependencies yet; each one it adds is reviewed in the pull request that adds it.

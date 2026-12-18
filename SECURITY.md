# Security Policy

This repository holds the Groth16 circuits of Logos Blockchain (PoC, PoL, PoQ and Signature), their witness generators,
the Rust crates that wrap them, and the release bundles that ship them with their proving keys.

## Supported Versions

Please see [Releases](https://github.com/logos-blockchain/logos-blockchain-circuits/releases).
We recommend using the [most recently released version](https://github.com/logos-blockchain/logos-blockchain-circuits/releases/latest).
Always pin it by hash, not by its tag name alone, to avoid tag hijacking:

- **Nix flake and Rust crates:** pin the commit hash of the release's tag.
- **Bundles:** pin each bundle's SHA-256.

Write the version in a comment next to the hash, e.g. `# v0.8.0-rc.4`.
See [Pinning a Release](README.md#pinning-a-release).

## Reporting a Vulnerability

If you believe you have found a security vulnerability in this repository, please **do not** report it through a
public GitHub issue, pull request, or Discord message.

Instead, report it privately by email to [**security@status.im**](mailto:security@status.im).

Please include enough detail for us to reproduce and assess the issue, for example:

- a description of the vulnerability and its potential impact, such as a statement that can be proven without being
  true
- the affected circuit or component, and the branch, commit, or release
- steps to reproduce, along with any proof-of-concept code, inputs (such as a circuit input file), or logs

We will get back to you once we have looked into your report.

This project is under active development.
We do not currently maintain a list of supported versions, nor do we commit to response or remediation timelines.

## Known Limitation: the Trusted Setup

The proving keys in releases come from two phases. The first is the Hermez Powers of Tau ceremony. The second, which
is specific to each circuit, is a single random contribution that CI makes when it builds a release. Anyone who
learned the randomness of that contribution could forge proofs for that circuit, so these keys are not fit for
production. [#17](https://github.com/logos-blockchain/logos-blockchain-circuits/issues/17) tracks the multi-party
ceremony that production needs. You don't need to report this limitation.

## Verifying Releases

Each release carries a `SHA256SUMS` file, and a build provenance attestation for each bundle. Check a downloaded
bundle with:

```bash
gh attestation verify <bundle> --repo logos-blockchain/logos-blockchain-circuits
```

## Encrypting Your Report

Encrypting your report is optional, but encouraged if it contains sensitive details.
Use the PGP key in the [Logos Blockchain security policy](https://github.com/logos-blockchain/logos-blockchain/blob/master/SECURITY.md#encrypting-your-report),
and send the encrypted message to the same address.

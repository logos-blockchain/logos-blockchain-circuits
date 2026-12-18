# Logos Blockchain Circuits

ZK-SNARK circuits for the [Logos Blockchain](https://github.com/logos-blockchain/logos-blockchain), built with
[Circom](https://docs.circom.io/) and distributed as linkable static libraries.

## Circuits

| Circuit                       | What it proves                                                                            |
|-------------------------------|-------------------------------------------------------------------------------------------|
| **PoL** — Proof of Leadership | A note holder would win the leadership lottery for a given slot with an unspent note      |
| **PoQ** — Proof of Quota      | A node has quota to participate in a blend session                                        |
| **Transfer**                  | Notes owned by the prover are consumed, notes are created, and the excess value is output |

## Architecture

```mermaid
flowchart TD
    A["Source circuit\n({circuit}.circom)"]
    B("Circom compilation")
    C["{circuit}_cpp/"]
    R["{circuit}.r1cs"]
    PK("Proving key generation")
    Z["proving_key.zkey\nverification_key.json"]
    DAT["{circuit}.dat"]
    D["src/\n(circom_adapter, types, ...)"]
    D2["src/{circuit}/ffi.cpp"]
    E("Makefile")
    F["lib{circuit}.a\nlibgmp.a"]
    G["lbc-{circuit}-sys"]

    A --> B -->|Generates| C
    B -->|Generates| R --> PK --> Z
    B -->|Generates| DAT
    D -.-> C
    D2 -.-> C
    C --> E -->|Produces| F
    F -->|Linked by| G
    DAT -->|Embedded into| G
```

Each circuit is compiled from Circom source to C++, combined with shared common files (`circom_adapter`, `types`, ...)
and a circuit-specific FFI layer (`src/{circuit}/ffi.cpp`), and built into a static library.

The Rust sys crates link directly against these libraries.

## Pinning a Release

Always pin a release by the commit hash of its tag, not by the tag name alone, to avoid tag hijacking.
Write the version in a comment next to the hash.

- **Nix flake:** pin the commit in the flake input, as in [Nix](#nix).
- **Rust crates:** they aren't on crates.io. Use them as git dependencies, with the commit as `rev`:

  ```toml
  [dependencies.lbc-pol-sys]
  package = "logos-blockchain-circuits-pol-sys"
  git = "https://github.com/logos-blockchain/logos-blockchain-circuits.git"
  rev = "<commit>"  # v<x.y.z>
  features = ["prebuilt"]
  ```

  The `prebuilt` feature checks the bundles it downloads against the hashes at that commit.
- **Bundles:** pin each bundle's SHA-256, from the release's `SHA256SUMS`.

## Nix

The flake packages the release bundle of the version in `rust/Cargo.toml`, for `x86_64-linux`, `aarch64-linux` and
`aarch64-darwin`.
Pin it to the commit of a release tag:

```nix
{
  inputs.logos-blockchain-circuits.url = "github:logos-blockchain/logos-blockchain-circuits/<commit>";  # v<x.y.z>

  # logos-blockchain-circuits.packages.${system}.default
}
```

## Docs

| Document                                         | What's in it                                               |
|--------------------------------------------------|------------------------------------------------------------|
| [CHANGELOG.md](CHANGELOG.md)                     | What changed and why, by version                           |
| [CONTRIBUTING.md](CONTRIBUTING.md)               | Dev setup, build details, and release process              |
| [rust/README.md](rust/README.md)                 | How to use the Rust sys crates                             |
| [docs/build-pipeline.md](docs/build-pipeline.md) | CI build steps, from `.circom` source to release artifacts |

# Dependency and License Audit

**Audit date:** 2026-11-19  
**Scope:** Current workspace manifests, Cargo.lock, Rust source files, LICENSE, and NOTICE.

## Runtime dependency inventory

The workspace contains five first-party crates. All dependency edges are local path dependencies:

| Crate | Dependencies |
|---|---|
| cwf-core | None |
| cwf-eval | cwf-core |
| cwf-search | cwf-core, cwf-eval |
| cwf-uci | cwf-core, cwf-search |
| cwf-engine | cwf-core, cwf-search, cwf-uci |

Cargo.lock contains only these five workspace packages. No crates.io or other third-party runtime packages are currently included.

## License review

- The workspace package license is Apache-2.0.
- LICENSE contains the Apache License, Version 2.0 text.
- NOTICE identifies the project and records that third-party notices will be added if dependencies are introduced.
- No third-party source code is intentionally incorporated into the engine.

## Unsafe Rust scan

A source scan of all 18 Rust files on the current main branch found no occurrences of the Rust `unsafe` keyword. This is a repository scan, not a formal proof of memory safety.

## Ongoing policy

Before adding a dependency:
1. Record its purpose and whether an equivalent standard-library solution is practical.
2. Review its SPDX license and compatibility with Apache-2.0 distribution.
3. Review maintenance, security advisories, transitive dependencies, and platform support.
4. Update Cargo.lock and this audit.
5. Add required third-party attribution to NOTICE.

Repeat this review before each stable release.

# BIG-IP traffic map

This repository holds BIG-IP traffic profile and iRules event maps for tools
that inspect or explain device configuration.

- [Profiles](maps/profiles.rs) records profile types, protocol namespaces and
  stack modification commands.
- [Events](maps/events.rs) records event properties, profile requirements,
  firing order and flow chains.
- [Event categories](maps/event_categories.rs) records event membership in
  protocol categories. The profile requirements in the event table define the
  inverse mapping from a profile to its events.

The Rust crate supplies the source tables to the registry at build time.
Pin the crate to a revision. The consuming registry provides the types that
interpret the tables. It also checks the consistency of the relationships.

## Provenance and licences

The tables come from
[tcl-lsp revision `bbe237a`](https://github.com/bitwisecook/tcl-lsp/tree/bbe237a2048ed8ca204ecefe3d18601ee617b297/rust/tcl-registry/src).
The source files retain their copyright and
[AGPL-3.0-or-later licence](LICENSES/AGPL-3.0-or-later.txt).
The crate wrapper uses the [MIT licence](LICENSE).

The public profile and event tables do not include raw device captures or
vendor binary data. HUD filter evidence still needs review before it becomes
part of the shared map.

## Use a pinned map

A build can consume the Rust source constants, or vendor the three source
files at a verified revision. Keep a single revision for all three tables.
The repository's CI packages the checked-in source and its checksum for
each successful push to `main`.

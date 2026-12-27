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

## Provenance and licence

The tables come from
[tcl-lsp revision `bbe237a`](https://github.com/bitwisecook/tcl-lsp/tree/bbe237a2048ed8ca204ecefe3d18601ee617b297/rust/tcl-registry/src).
The tables retain their copyright. All source in this repository uses the
[MIT licence](LICENSE).

A HUD filter in the virtual-server view is an attached profile. The profile
and event tables give its layer, side and event requirements. The consumer
combines those facts with the configured profile paths and iRule handlers.
The original [HUD chain implementation](https://github.com/bitwisecook/tcl-lsp/blob/29a666b7ee/rust/tcl-bigip/src/hud_chain.rs)
documents that boundary. The tables here contain no raw device captures or
vendor binary data.

## Observed traffic

[Lab-019 HTTPS observations](observations/trafficmap-lab-019.md) record two
backend configurations on one BIG-IP build. Use them as scoped evidence
when interpreting the profile and event maps.

## Use a pinned map

A build can consume the Rust source constants, or vendor the three source
files at a verified revision. Keep a single revision for all three tables.
The repository's CI packages the checked-in source and its checksum for
each successful push to `main`.

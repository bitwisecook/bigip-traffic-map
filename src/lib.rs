// Copyright (c) 2026 James Deucker
// SPDX-License-Identifier: MIT

//! Source tables shared by BIG-IP traffic registry consumers.

#![no_std]
#![forbid(unsafe_code)]

/// Profile, protocol namespace and stack modification tables for the registry.
pub const PROFILE_TABLES: &str = include_str!("../maps/profiles.rs");

/// Event properties, firing order and flow chains for the registry.
pub const EVENT_TABLES: &str = include_str!("../maps/events.rs");

/// Per-event protocol category tables for the registry.
pub const EVENT_CATEGORIES: &str = include_str!("../maps/event_categories.rs");

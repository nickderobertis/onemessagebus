# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.11.3](https://github.com/nickderobertis/onemessagebus/compare/v0.11.2...v0.11.3) - 2026-12-31

### Fixed

- *(redact)* find a credential wherever it stands in a text ([#234](https://github.com/nickderobertis/onemessagebus/pull/234))

## [0.11.2](https://github.com/nickderobertis/onemessagebus/compare/v0.11.1...v0.11.2) - 2026-11-25

### Performance

- *(schema)* compile a registered payload's validator on its first check, not at registration ([#221](https://github.com/nickderobertis/onemessagebus/pull/221))

## [0.11.1](https://github.com/nickderobertis/onemessagebus/compare/v0.11.0...v0.11.1) - 2026-11-10

### Fixed

- the coverage floor reports the same coverage for the same tree ([#213](https://github.com/nickderobertis/onemessagebus/pull/213))

## [0.11.0](https://github.com/nickderobertis/onemessagebus/compare/v0.10.0...v0.11.0) - 2026-11-10

### Added

- *(hooks)* [**breaking**] remove validators, which message hooks replace ([#206](https://github.com/nickderobertis/onemessagebus/pull/206))

## [0.10.0](https://github.com/nickderobertis/onemessagebus/compare/v0.9.5...v0.10.0) - 2026-11-08

### Added

- *(hooks)* [**breaking**] let a script hook keep, change, reroute, drop or refuse a message, and deprecate validators ([#204](https://github.com/nickderobertis/onemessagebus/pull/204))

## [0.9.5](https://github.com/nickderobertis/onemessagebus/compare/v0.9.4...v0.9.5) - 2026-11-01

### Added

- *(inbox)* claim only the first queued message a receiver can present ([#199](https://github.com/nickderobertis/onemessagebus/pull/199))

## [0.9.4](https://github.com/nickderobertis/onemessagebus/compare/v0.9.3...v0.9.4) - 2026-10-24

### Performance

- *(transport)* claim from and submit to a queue at a cost its history does not grow ([#195](https://github.com/nickderobertis/onemessagebus/pull/195))

## [0.9.3](https://github.com/nickderobertis/onemessagebus/compare/v0.9.2...v0.9.3) - 2026-10-19

### Added

- probe an offer for its answer without consuming or blocking ([#189](https://github.com/nickderobertis/onemessagebus/pull/189))

## [0.9.2](https://github.com/nickderobertis/onemessagebus/compare/v0.9.1...v0.9.2) - 2026-10-19

### Added

- offer a message with admission, a deadline and atomic withdrawal ([#186](https://github.com/nickderobertis/onemessagebus/pull/186))

## [0.9.1](https://github.com/nickderobertis/onemessagebus/compare/v0.9.0...v0.9.1) - 2026-10-13

### Fixed

- *(deps)* read bus configuration and filters with serde-saphyr in place of serde_norway ([#165](https://github.com/nickderobertis/onemessagebus/pull/165))

## [0.9.0](https://github.com/nickderobertis/onemessagebus/compare/v0.8.0...v0.9.0) - 2026-09-22

### Added

- *(cli)* [**breaking**] retire the onemessagebus-agent crate and its agent profile ([#136](https://github.com/nickderobertis/onemessagebus/pull/136))

## [0.8.0](https://github.com/nickderobertis/onemessagebus/compare/v0.7.0...v0.8.0) - 2026-09-21

### Added

- *(layout)* [**breaking**] declare a layout as linked data, and remove onepipeline's planner channel from the bus ([#131](https://github.com/nickderobertis/onemessagebus/pull/131))

## [0.7.0](https://github.com/nickderobertis/onemessagebus/compare/v0.6.0...v0.7.0) - 2026-09-17

### Added

- *(channel)* [**breaking**] declare every planner-channel author but the planner in configuration ([#115](https://github.com/nickderobertis/onemessagebus/pull/115))

## [0.6.0](https://github.com/nickderobertis/onemessagebus/compare/v0.5.0...v0.6.0) - 2026-09-16

### Added

- *(serve)* [**breaking**] serve a member protocol through a configured binding and delete the onejudge codec ([#111](https://github.com/nickderobertis/onemessagebus/pull/111))

## [0.5.0](https://github.com/nickderobertis/onemessagebus/compare/v0.4.0...v0.5.0) - 2026-09-16

### Added

- *(schema)* link schema bundles by pinned URL through an on-disk cache, with schemas verbs ([#108](https://github.com/nickderobertis/onemessagebus/pull/108))
- *(sdk)* Python and TypeScript SDKs over the resident core, held to CLI parity, with message types in any language ([#104](https://github.com/nickderobertis/onemessagebus/pull/104))

## [0.4.0](https://github.com/nickderobertis/onemessagebus/compare/v0.3.0...v0.4.0) - 2026-09-14

### Added

- *(ask)* correlated asks with typed answers, pre-send validators, and the onejudge codec behind serve ([#30](https://github.com/nickderobertis/onemessagebus/pull/30))

## [0.3.0](https://github.com/nickderobertis/onemessagebus/compare/v0.2.0...v0.3.0) - 2026-09-13

### Added

- *(transport)* the transport plugin seam, a byte-compatible local transport, queues, subscriptions and capabilities ([#11](https://github.com/nickderobertis/onemessagebus/pull/11))

## [0.2.0](https://github.com/nickderobertis/onemessagebus/compare/v0.1.0...v0.2.0) - 2026-09-13

### Added

- *(inbox)* typed consumer inboxes with dispositions, and the agent note contract ([#9](https://github.com/nickderobertis/onemessagebus/pull/9))
# Changelog

All notable changes to this project are documented in this file, written by
release-plz from the conventional commits that land on `main`.

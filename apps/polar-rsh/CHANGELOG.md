# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.1](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.5.0...polar-rsh-v0.5.1) - 2026-12-31

### Added

- *(sdk)* the unified usage-tracking client — one feature, one facade, clippy-clean everywhere ([#25](https://github.com/undefined-oss/polar-rsh/pull/25))
- *(sdk)* port upstream's metering module — the consumer-level client above Outpost ([#24](https://github.com/undefined-oss/polar-rsh/pull/24))
- *(sdk)* port upstream's OpenTelemetry reporting for the outpost client ([#23](https://github.com/undefined-oss/polar-rsh/pull/23))
- *(sdk)* migrate the Outpost client into polar-rsh as the outpost feature ([#22](https://github.com/undefined-oss/polar-rsh/pull/22))
- *(sdk)* update generated Polar SDKs ([#20](https://github.com/undefined-oss/polar-rsh/pull/20))

### Added

- `usage-tracking` feature: Polar's usage-based-billing surface — the
  offline Outpost client (`polar_rsh::outpost`) and the consumer-level
  metering client (`polar_rsh::metering`) — as one feature, since the
  metering layer requires the Outpost layer. `usage-tracking-reqwest` adds
  the bundled reqwest transport, and `usage-tracking-telemetry` adds the
  OpenTelemetry reporting. Previously the workspace crate
  `apps/polar-outpost` (which now carries only the conformance adapter
  binary).

## [0.5.0](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.4.0...polar-rsh-v0.5.0) - 2026-12-28

### Added

- *(sdk)* sync generation with upstream, regenerate all versions, add Outpost conformance ([#18](https://github.com/undefined-oss/polar-rsh/pull/18))
- *(sdk)* update generated Polar SDKs ([#17](https://github.com/undefined-oss/polar-rsh/pull/17))
- *(sdk)* update generated Polar SDKs ([#15](https://github.com/undefined-oss/polar-rsh/pull/15))

### Changed

- **Breaking:** removed the `models` module layer. Every resource now lives
  directly under its version namespace (`polar_rsh::v2026_10::benefit_grants`
  instead of `...::models::benefit_grants`), grouping its facade, operations,
  parameters, errors, and data types in one place. `common`, `pagination`,
  and `webhooks` moved to the version root as well.
- Data type modules (`types`, `enums`, `newtypes`, `unions`, `aliases`, `ids`)
  are no longer glob-re-exported into their resource's root; reference them
  through their submodule (`benefit_grants::types::BenefitGrant`). Operation
  builders, parameters, and errors remain at the resource root.

### Added

- Documented navigation: every version module now opens with a getting-started
  example and a linked index of all resources; every resource module names its
  entry point and lists its operations; every submodule carries a role
  description; the client accessors link to the resource facades.
- Synthetic fallback documentation for generated types without a schema
  description (required-field structs, validation errors, newtypes, enums,
  unions, aliases, and branded identifiers).

## [0.4.0](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.3.0...polar-rsh-v0.4.0) - 2026-11-18

### Added

- *(sdk)* update generated Polar SDKs ([#14](https://github.com/undefined-oss/polar-rsh/pull/14))
- *(sdk)* update generated Polar SDKs ([#12](https://github.com/undefined-oss/polar-rsh/pull/12))

## [0.3.0](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.2.0...polar-rsh-v0.3.0) - 2026-11-03

### Added

- feat!(sdk): New Polar SDKs generator. ([#9](https://github.com/undefined-oss/polar-rsh/pull/9))

## [0.2.0](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.1.1...polar-rsh-v0.2.0) - 2026-10-22

### Added

- *(sdk)* update generated Polar SDKs ([#2](https://github.com/undefined-oss/polar-rsh/pull/2))

### Other

- updated README and Roadmap

## [0.1.1](https://github.com/undefined-oss/polar-rsh/compare/polar-rsh-v0.1.0...polar-rsh-v0.1.1) - 2026-10-22

### Other

- *(test)* using nextest instead of the default cargo test runner

## [0.1.0](https://github.com/undefined-oss/polar-rsh/releases/tag/polar-rsh-v0.1.0) - 2026-10-20

### Added

- add versioned Polar Rust SDK and automation

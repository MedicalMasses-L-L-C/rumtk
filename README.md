# rumtk

<a href="https://opencollective.com/medicalmasses-llc/projects/rumtk-v2" rel="Help finance the project!">
    <img src="https://opencollective.com/medicalmasses-llc/contribute/button@2x.png?color=blue" width=300 />
</a>

Rust's Universal Medical Toolkit is a toolkit being developed to put together a set of tools and libraries to facilitate
communication and automation in medicine.

# Components

## Rumtk-arena

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-arena)](COPYING.LESSER) [![Crates.io](https://img.shields.io/crates/v/rumtk-arena)](https://crates.io/crates/rumtk-arena) [![Released API docs](https://docs.rs/rumtk-arena/badge.svg)](https://docs.rs/rumtk-arena) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-core

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-core)](COPYING.LESSER) [![Crates.io](https://img.shields.io/crates/v/rumtk-core)](https://crates.io/crates/rumtk-core) [![Released API docs](https://docs.rs/rumtk-core/badge.svg)](https://docs.rs/rumtk-core) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-HL7-V2

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-hl7-v2)](COPYING.LESSER) [![Crates.io](https://img.shields.io/crates/v/rumtk-hl7-v2)](https://crates.io/crates/rumtk-hl7-v2) [![Released API docs](https://docs.rs/rumtk-hl7-v2/badge.svg)](https://docs.rs/rumtk-hl7-v2) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-Web

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-web)](COPYING.LESSER) [![Crates.io](https://img.shields.io/crates/v/rumtk-web)](https://crates.io/crates/rumtk-web) [![Released API docs](https://docs.rs/rumtk-web/badge.svg)](https://docs.rs/rumtk-web) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-HL7-V2-Interface

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-v2-interface)](COPYING) [![Crates.io](https://img.shields.io/crates/v/rumtk-v2-interface)](https://crates.io/crates/rumtk-v2-interface) [![Released API docs](https://docs.rs/rumtk-v2-interface/badge.svg)](https://docs.rs/rumtk-v2-interface) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-HL7-V2-Parser

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-hl7-v2-parse)](COPYING) [![Crates.io](https://img.shields.io/crates/v/rumtk-hl7-v2-parse)](https://crates.io/crates/rumtk-hl7-v2-parse) [![Released API docs](https://docs.rs/rumtk-hl7-v2-parse/badge.svg)](https://docs.rs/rumtk-hl7-v2-parse) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

## Rumtk-Sanitizer

[![Build Status](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml/badge.svg)](https://github.com/MedicalMasses-L-L-C/rumtk/actions/workflows/check.yml) [![Crates.io](https://img.shields.io/crates/l/rumtk-sanitize)](COPYING) [![Crates.io](https://img.shields.io/crates/v/rumtk-sanitize)](https://crates.io/crates/rumtk-sanitize) [![Released API docs](https://docs.rs/rumtk-sanitize/badge.svg)](https://docs.rs/rumtk-sanitize) [![Maintenance](https://img.shields.io/maintenance/yes/2026)](https://github.com/MedicalMasses-L-L-C/rumtk)

# Goal

+ To create a simple toolkit with the necessary libraries, dependencies, and utilities for managing bridging HL7 V2
  Medical IT infrastructure to FHIR based systems.
+ Also, I would like the project to be accessible to hospitals to enable interoperability between systems. I plan to
  package it for package managers and containers.
+ The toolkit will focus on increasing security and simplicity with the first step taken by starting the project using
  Rust.
+ The toolkit shall foster reliability and will make attempts to be as strictly standards compliant as possible.
  Strictness may be relaxed later once the project sees use in the wild.

# Features

- [ ] Toolkit Core Library
    - [x] UTF-8 Support
    - [x] Small String Optimization Support
    - [x] String Encodings to UTF-8 Support
    - [x] RegEx Support
    - [x] Memory Cache Support
    - [x] Network Core library
    - [x] JSON Serialization Support
    - [ ] Cryptographic Adapters
    - [x] Commandline Standard Argument Interface
    - [x] Enable STDIN|Pipe Functionality
    - [ ] Toolkit Core Tests
    - [x] Async support
    - [x] Multithreaded support
    - [x] SQLite Bindings
    - [x] PyO3 for extending message processing
    - [x] SIMD support?? [Maybe]
- [ ] Healthcare Web Dashboard Library
    - [x] Server Side Rendering.
    - [x] High Performance Web framework (see [MedicalMasses L.L.C.'s](https://www.medicalmasses.com/) website which
      uses this framework).
    - [x] Simple old-school organization of web project via the Askama templating engine.
    - [x] Mechanism for component definition.
    - [x] Mechanism for rendering components that is familiar to React users while being based on pure SSR.
    - [x] Mechanism for registering user made components (can be used to override library components).
    - [x] Mechanism for statically defining web page layout in Rust.
    - [x] Mechanism for rendering pages.
    - [x] Mechanism for bundling CSS via component level and as part of a global minified bundle generated on first
      run.
    - [x] Usage of HTMX as a very light JS front end to extend HTML tag functionality.
    - [x] Mechanism for falling back to local copies of HTMX and FontAwesome as needed if CDNs are down.
    - [x] Features exposed via Rust macros.
    - [ ] Tests
    - [ ] Fuzz Targets
- [ ] HL7 v2 Library
    - [ ] Parser
        - [x] HL7 v2 Sanitize Segment Separator (\n\r, \n) => \r
        - [x] HL7 v2 Escape Sequences Support
        - [x] HL7 v2 Repeating Field Support
        - [x] HL7 v2 UTF-8/Unicode Support
        - [x] HL7 v2 Encodings to UTF-8 Conversion
        - [x] Hl7 v2 Message to JSON Serialization Support
        - [x] HL7 v2 Component Searching (\<segment\>(\<subgroup\>)\<field\>\[sub_field\].\<component\>)
        - [x] HL7 v2 Primitive Types
        - [ ] HL7 v2 Component Optionality
        - [ ] HL7 v2 Complex Types (aka structs)
        - [ ] HL7 v2 Tables + Validation
        - [ ] HL7 v2 Complex traits
        - [ ] HL7 v2 Base Message to HL7 Type casting
        - [ ] HL7 v2 Custom Message Overrides
        - [ ] HL7 v2 Message Validator
        - [x] HL7 v2 Message to ASCII Message Generation
        - [x] HL7 v2 Message Python Bindings
    - [x] MLLP
        - [x] Protocol
        - [x] Client
        - [x] Server
        - [x] Tests
    - [ ] Fuzz Targets
- [ ] MLLP Interfaces
    - [x] HL7 v2 Endpoint Interface utility
    - [x] HL7 v2 Client Interface utility
    - [ ] HL7 v2 Tests
- [ ] HL7 v2 Parser
    - [x] Basic parsing of v2 message from pipes to `V2Message` type.
    - [x] Basic generation of v2 message from `V2Message` to pipes format.
    - [x] Allow reading of JSON or HL7 messages
    - [ ] Tests
    - [ ] Fuzz Targets
- [x] Sanitizer Utility
    - [x] HTML Fragment Sanitization
    - [x] ASCII Escape Sequence Sanitization
    - [x] HL7 V2 Message Sanitization
    - [x] Tests
- [ ] HL7 v2 to FHIR Conversion
    - [ ] HL7 v2 to FHIR Basic Mapping
    - [ ] HL7 v2 to FHIR Custom Mappings
    - [ ] HL7 v2 to FHIR Conversion utility
    - [ ] HL7 v2 to FHIR Conversion Tests
- [ ] HL7 v2 to DB [Maybe]
    - [ ] HL7 v2 Python bindings
    - [ ] HL7 v2 to DB utility
    - [ ] HL7 v2 to DB Tests
- [ ] HL7 v2 Dashboard [Maybe]
    - [ ] HL7 v2 Message History DB
    - [ ] HL7 v2 Dashboard service
    - [ ] HL7 v2 Dashboard Tests
- [ ] HL7 FHIR Interface
    - [ ] HL7 FHIR CRUD
    - [ ] HL7 FHIR Client
    - [ ] HL7 FHIR Client utility
    - [ ] HL7 FHIR Tests
- [ ] HIFLAMES utility => HL7 Interface - FHIR Loader And Message Exporter System
- [ ] OS
    - [x] Linux
    - [x] Windows
    - [ ] Docker
- [ ] Package [Maybe]
    - [ ] Fedora
    - [ ] Ubuntu
    - [ ] Arch
    - [ ] Windows
    - [ ] Docker

# Awards

- Best Open Source and Best Security

[![Best Open Source and Best Security](awards/siim-hackathon-2025-spotlight-award-winner222x222.png)](https://siim.org/award/hackathon-awards/)

# Attributions

- "WCAG 2.1 Compliant Theme" by Nathan McComber is licensed under CC BY SA 4.0

# Contributing

- [ ] Create an issue ticket if it has not been done.
- [ ] Fork this repository.
- [ ] Create your own feature.
- [ ] Include the ticket number in feature branch name.
- [ ] Open PR when ready to submit code for review.
- [ ] Include an appropriate set of tests to help protect against regressions. I don't require full TDD, but some basic
  testing is useful. Some of those tests should be doctests if applicable (introducing new APIs).

If coming from SIIM, welcome!
Follow the steps above to start contributing.

Any contributions are very appreciated. 

# Financial Contributors
<object type="image/svg+xml" data="https://opencollective.com/medicalmasses-llc/tiers/backers.svg?avatarHeight=36&width=600"></object> 

# Articles

* [Parser Optimizations](./articles/parser/optimizations/intro.md)

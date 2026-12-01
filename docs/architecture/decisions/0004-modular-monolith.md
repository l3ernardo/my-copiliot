# ADR 0004: Modular Monolith and Provider Boundaries

- **Status:** Proposed
- **Date:** 2026-12-01
- **Deciders:** Project owner and technical reviewer

## Context

The proposed product includes a desktop host, UI, audio, transcription, interview intelligence, AI providers, knowledge content, and persistence. The experimental documents sometimes depict these as separate services and IPC components. The project direction is a minimal local desktop application, not a service platform.

Transcription and reasoning providers may evolve independently and must be configured independently.

## Proposed decision

Build the application as a modular monolith: React/TypeScript UI plus a Rust/Tauri host, with typed internal modules and narrow command/event boundaries. Do not introduce internal microservices, message brokers, containers, or a distributed deployment model.

Define distinct transcription and reasoning provider contracts/configuration when the first real use case is implemented. A Python/CTranslate2 child process or the external Ollama process may be an adapter integration detail; neither makes the product a microservice architecture.

This proposal is **not accepted** until the project owner explicitly reviews and accepts this ADR.

## Rationale

- Keeps the deployment and development foundation proportionate to a Windows desktop product.
- Preserves testable domain/application boundaries without making every logical area an empty package.
- Keeps provider selection independent without committing to unvalidated runtimes or cloud integrations.
- Allows internal modules to be introduced incrementally with approved use cases.

## Consequences

- The foundation contains only an app shell and a small provider-selection configuration model.
- Audio, transcription orchestration, interview intelligence, retrieval, and persistence modules are added only when authorized work needs them.
- Provider interfaces should be stable at the application boundary; concrete adapters remain replaceable.
- External local programs are integrated through narrow adapters rather than internal service infrastructure.

## Validation and revision criteria

Revisit this proposal if module coupling, independent release needs, or measured runtime constraints demonstrate a concrete benefit from a different architecture. Do not introduce distributed infrastructure speculatively.

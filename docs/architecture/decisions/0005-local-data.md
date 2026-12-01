# ADR 0005: Local Metadata and Knowledge Content

- **Status:** Proposed
- **Date:** 2026-12-01
- **Deciders:** Project owner and technical reviewer

## Context

The initial architecture direction calls for SQLite for application metadata and session information, and Markdown for the professional knowledge base. Existing discovery documentation recommends ephemeral audio and transcript handling. Choosing SQLite does not decide whether raw audio or transcript content may be retained.

## Proposed decision

Use SQLite for application metadata and session records, and Markdown as the initial knowledge-content format. Keep transcript/audio retention, schema, migrations, and retrieval behavior out of the engineering foundation; they require separate product and implementation decisions.

This proposal is **not accepted** until the project owner explicitly reviews and accepts this ADR.

## Rationale

- SQLite is local and sufficient for metadata/session records without introducing a database service.
- Markdown remains editable, reviewable, and suitable for an initial curated knowledge corpus.
- Separating session metadata from content avoids implicitly storing sensitive audio or transcripts.

## Alternatives

- JSON/files for structured metadata: simple initially, but weaker transactional/update behavior as records grow.
- A server database: unnecessary infrastructure for the proposed single-user desktop foundation.
- A vector database/search service: premature before retrieval requirements and knowledge corpus are established.

## Consequences

- The foundation adds no SQLite dependency, schema, migration, or persistence workflow.
- Knowledge content has no indexing or retrieval implementation in the foundation.
- A later approved persistence issue must define retention, deletion, backup, migration, and encryption behavior before storing sensitive session data.

## Validation and revision criteria

Revisit this proposal if session-volume, concurrency, backup, portability, knowledge retrieval, or retention requirements make SQLite/Markdown unsuitable.

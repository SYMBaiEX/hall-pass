# Shared study workspace

The Mac reader and Cloud workspace now compile the same lesson toolbar, Python notebook, recording controls, feedback, medal receipts, practice list, review schedule and activity calendar. The browser manifest checks Cargo input membership and freshness. See docs/APP-PARITY.md for ownership and platform exceptions.

Verified with release Rust tests and Clippy, native smoke profiles, release WebAssembly, generated-site fixtures and isolated Chrome. Browser tests use a local signed-in fixture, protected lesson routes, and a simulated voice list for speech selection. These tests do not establish hosted account synchronization or audio quality on a physical speaker.

Notes, bookmarks and scratch code are device-local. The Cloud calendar reflects the dated credits available to it. Diagram source remains visible where Mermaid cannot render. The standard HTML fallback and OS integrations remain separate.

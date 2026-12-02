# Architecture — AgentKernel

## Design Summary

Layered runtime: the kernel manages agent lifecycle, a capability layer grants access to files/network/tools explicitly, and tool execution happens inside a Wasm sandbox with quotas enforced per agent. MCP support lets agents discover and call external tools without escaping the sandbox.

## Category & Role

- **Category:** agent-infra
- **Project type:** library
- **Stack:** Rust, WebAssembly, MCP

## Repository Layout

| Path | Purpose |
|---|---|
| `src/` | Core runtime modules (kernel, capabilities, scheduler) |
| `tests/` | Rust integration and unit tests |
| `Cargo.toml` | Package manifest and dependencies |

## Key Design Principles

1. **Clarity over cleverness** — the codebase favors readable, reviewable logic.
2. **Honest documentation** — behavior, requirements, and limits are documented as they actually are.
3. **Safe defaults** — out-of-the-box configuration errs on the side of safety.
4. **Reproducibility** — pinned dependencies and deterministic workflows wherever possible.
5. **Bilingual-first docs** — English and Arabic documentation kept in sync.

## Data & Control Flow (typical run)

```
Input (files / commands / requests)
   │
   ▼
Entry point (see README → Usage)
   │
   ▼
Core processing (AgentKernel main logic)
   │
   ▼
Output (results / artifacts / responses)
   │
   ▼
Verification (tests / CI where configured)
```

## Extension Points

- **New features:** follow [CONTRIBUTING.md](../CONTRIBUTING.md), keeping the module boundaries described above.
- **Integrations:** where an API exists, see [API.md](API.md).
- **Documentation:** README.md and README_AR.md must change together.

## Testing & CI

The repository ships a CI workflow (`ci.yml`) that validates the primary language toolchain: lint/compile/test as applicable. See `.github/workflows/` for the exact pipeline.

## Known Limitations

Limitations are documented honestly in the README of this repository. If you find an undocumented limitation, please open an issue — closing the gap matters more than the gap existing.

---

Maintained by [Abdulaziz Mohammed Alqudimi](https://github.com/Alqudimi) · Alqudimi Technology

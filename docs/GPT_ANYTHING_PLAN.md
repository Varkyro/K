# GPT Anything — project plan

**Project:** GPT Anything  
**Upstream foundation:** [storytold/craft-anything](https://github.com/storytold/craft-anything)  
**Fork:** [begumsainara05-gif/Gpt-anything-](https://github.com/begumsainara05-gif/Gpt-anything-)  
**Audit date:** 2026-12-19  
**Plan status:** Initial baseline; implementation and runtime verification are still pending.

## Product direction

GPT Anything is an independent, phone-friendly project for understanding software through permitted observation and building original websites, applications and games.

The intended workflow is:

1. **Study** — collect permitted, observable evidence about a target.
2. **Understand** — organize findings, confidence, unknowns and limitations.
3. **Build** — create a separate implementation from the user's requirements and permitted evidence.
4. **Test** — run functional and visual checks and report what was actually verified.
5. **Improve** — let the user request changes and repeat the checks.

The product must not bypass authentication, DRM, paywalls or anti-cheat; access private source or accounts without authorization; or reproduce protected logos, text, images, code or other assets without permission. It should help users make original work, not provide a shortcut for copying someone else's protected product.

## Baseline audit

The fork is public, its default branch is `main`, and the connected GitHub account currently has repository write and administrative permissions. The inspected tree contains 1,519 entries and includes the upstream project structure.

The current codebase is a substantial Rust workspace:

- `apps/craft-anything`: native desktop application.
- `apps/craft-anything-cli`: command-line interface and MCP entry point.
- `apps/craft-anything-web`: browser viewer built with WebAssembly.
- `crates/evidence`, `formats`, `disasm`, `js`, `analysis`, `platform`, `engines`, `engine`, `ai`, `mcp`, `setup`, `ui-egui`, and `testkit`: layered engine and support crates.
- `xtask`: repository maintenance and validation tasks.

The engine uses a registered tool model so that capabilities can be shared by the desktop UI, CLI, MCP and agent workflow. New engine tools generally belong in `crates/engine/src/tools/`; the extension guide documents the registration and test requirements.

The upstream README describes a Study → Build → Check → Ready workflow for websites, apps and games. It also identifies the project as early alpha. The existing tool-status and status documents explicitly distinguish verified, partial and unverified capabilities. Those distinctions must be retained; this plan does not treat upstream claims as independently re-tested.

### Existing foundations worth preserving

- Layered Rust architecture and headless engine/tool interface.
- Evidence records, confidence, coverage and explicit unknowns.
- Clean-room and Deep inspection modes with different permissions.
- CLI and MCP access to engine capabilities.
- Existing automated tests, formatting, lint, layer and secret checks.
- MIT and Apache-2.0 licence files, attribution and third-party notices.

### Known constraints and items requiring verification

- This audit inspected repository metadata, the complete Git tree and key documentation, but did not compile or execute the project.
- The tool-status document lists platform-, device- and external-engine-dependent capabilities that remain unverified or partial.
- Building and running the native Rust desktop application requires a suitable computer environment; an Android phone alone is not a practical native build machine.
- The browser viewer is not automatically equivalent to the complete desktop app or its local inspection capabilities.
- Build-agent integrations, model/API-backed paths and real device workflows need explicit live verification before being advertised as working.
- The fork's GitHub metadata currently reports Issues disabled. Work can be tracked in branches and pull requests unless that setting is deliberately changed later.

## Development phases

### Phase 0 — Establish a trustworthy baseline

- [ ] Record the exact upstream and fork commit relationship.
- [ ] Review workspace manifests, dependency sources, lockfile, build scripts and feature flags.
- [ ] Review CI workflows, security policy, licence allowlist, vendored code and attribution.
- [ ] Identify existing upstream roadmap work and avoid duplicating active work.
- [ ] Run the documented formatting, test, clippy, layer, licence and secret checks in a supported cloud/Linux environment.
- [ ] Produce a verified capability matrix for websites, apps, games, CLI, MCP and browser viewer.

**Exit condition:** a reproducible baseline report with actual command output and clearly marked untested items.

### Phase 1 — Establish GPT Anything identity safely

- [ ] Define product name, description, icon and visual direction as original work.
- [ ] Update user-facing branding in small, reviewable changes.
- [ ] Preserve upstream copyright notices, MIT and Apache-2.0 licence texts, NOTICE and ATTRIBUTION requirements.
- [ ] Keep upstream product identity and attribution where legally required; do not imply upstream endorsement.
- [ ] Review package identifiers, update channels, release metadata and signing implications before changing them.

**Exit condition:** consistent original identity without breaking packaging, attribution or update paths.

### Phase 2 — Make the core workflow dependable

- [ ] Prioritize truthful status reporting: never mark a build or check successful without evidence.
- [ ] Improve the website study → build → responsive check → refine path.
- [ ] Improve app and game workflows only where a real check can validate the result.
- [ ] Make approvals, file boundaries and process execution understandable to the user.
- [ ] Preserve headless parity so UI actions are also reachable through supported CLI/MCP tools.
- [ ] Add regression tests for each behavior change.

**Exit condition:** a user can complete a supported workflow and see evidence, failures, limitations and next steps.

### Phase 3 — Improve extensibility and affordability

- [ ] Review existing agent adapters before adding another.
- [ ] Prefer optional, user-configured providers and local OpenAI-compatible endpoints where practical.
- [ ] Keep provider keys out of source, logs and project exports.
- [ ] Avoid mandatory paid services and disclose when a provider may charge.
- [ ] Add new dependencies only after checking their licences and maintenance status.
- [ ] Keep target kinds, builders, checks and providers behind existing registry seams.

**Exit condition:** optional integrations are documented, permissioned and tested without making paid services mandatory.

### Phase 4 — Phone-friendly access and delivery

- [ ] Assess the existing WebAssembly viewer and its real capabilities.
- [ ] Identify which safe, useful workflows can be exposed through a responsive browser interface.
- [ ] Keep heavy compilation and native-device tasks in a cloud workspace or supported computer environment.
- [ ] Document a phone-first GitHub workflow: inspect, edit, commit, review CI and open a pull request.
- [ ] Do not promise full native development from Android until it is demonstrated.

**Exit condition:** the maintainer can manage the project from Android and users have a clearly documented way to access supported features.

### Phase 5 — Release readiness

- [ ] Complete platform-specific functional and accessibility testing.
- [ ] Verify dependency and licence reports, notices and software provenance.
- [ ] Document privacy, data handling, security reporting and support.
- [ ] Verify release builds, checksums, signing and update behavior.
- [ ] Publish only after an explicit release decision.

**Exit condition:** a release checklist with evidence for each supported platform and no hidden placeholders.

## Working rules

1. Work on a dedicated branch; keep changes small and reviewable.
2. Inspect existing implementation before changing it.
3. Prefer free tools and existing dependencies; do not add a service or dependency without a clear need.
4. Never overwrite `main`, force-push, delete branches, merge, publish or release without explicit approval.
5. Never expose secrets, personal data or private project content in commits, fixtures or logs.
6. Preserve upstream notices and the MIT OR Apache-2.0 licensing of the inherited code.
7. Follow the repository's `AGENTS.md`, clean-room, naming, accessibility, testing and licence rules.
8. Report exactly what changed and which checks actually ran. Separate verified, partial, unverified and blocked work.
9. Use the upstream roadmap for upstream-owned work; track GPT Anything-specific work separately until its relationship to upstream work is clear.

## Immediate next engineering task

Finish Phase 0 with a focused manifest, CI, licence and capability audit. Do not start a broad rewrite or branding sweep until the build baseline and packaging dependencies are understood.

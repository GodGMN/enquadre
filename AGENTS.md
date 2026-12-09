# enquadre

## Writing, copy, and product voice

Read these before writing or editing any user-facing text, marketing copy, documentation, changelog entries, packaging metadata, or in-app UI strings:

- [docs/TONE.md](docs/TONE.md): Required before drafting or editing copy on any surface (website, `README.md`, `website/`, `CHANGELOG.md`, `packaging/`, `src/` UI strings, or release notes). Defines the Sharp & Opinionated voice, per-surface register and casing rules (`README.md` lowercase vs. sentence case elsewhere), `enquadre` vs. `Enquadre` naming, benchmark claim guardrails, and banned patterns.
- [docs/COPY.md](docs/COPY.md): Required when building or updating the landing page, repository/package descriptions, launch blurbs, or benchmark numbers. Holds the verified published numbers from `enquadre.micr.dev/benchmarks/` and the canonical reusable copy bank; update it first whenever published benchmark tables change.

## Benchmarks

Competitor numbers are only comparable with enquadre's when both came from the same harness on the same machine. Re-measure a competitor only when one of these changes:

- the harness source (`bench/mac-latency`, `bench/linux-latency`, `bench/latency`);
- the machine or OS version;
- the competitor's version.

Otherwise reuse its stored results and re-measure only enquadre. Note in the run's `run-record.md` which harness version and machine each reused number came from.

Machines: Windows Arm64 is the Lenovo Yoga self-hosted runner (`yoga-bench`); Windows x64 is `blacksmith-4vcpu-windows-2025` (dispatched via `micr-dev/enquadre-blacksmith-probe`, running enquadre only against `bench/vm-ci/blacksmith-x64-baseline.json.gz`); macOS and Linux run serially in OSMates VMs on `macbook-lan` (`osmates-bench`).

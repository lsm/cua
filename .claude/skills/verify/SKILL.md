---
name: verify
description: Verify a Cua change through the affected user journey and report observable evidence and coverage gaps.
---

# Verify a change

From the repository root, identify the revision and list the available journeys.

```sh
git rev-parse HEAD
git status --short
ls .claude/skills/verify/journeys/*.md
```

Read each journey that covers a changed entry point. Add a file in `journeys/`
when a user path is missing. Keep setup here and feature-specific steps there.

## Driver setup

Start from a clean checkout. Follow [verify-cua-driver](../../../.cursor/skills/verify-cua-driver/SKILL.md)
for lane selection, dependencies, launch, diagnostics, evidence and cleanup.
Use only disposable desktops. Stop before any irreversible action.

- On Linux, run the first X11 launch with the build enabled. Reuse it for
  focused journeys only after preflight and fixture staging succeed. For CI,
  follow the [execution guide](../../../.cursor/skills/verify-cua-driver/execution.md)
  at the exact revision.
- On macOS, run `.cursor/skills/verify-cua-driver/scripts/verify-macos.sh doctor`
  before selecting a guest cell from the [Lume guide](../../../.cursor/skills/verify-cua-driver/macos-lume.md).
  If the guest is unavailable, leave that lane unverified.
  For app-specific input, record pre-dispatch refusals separately from the
  visible effects of an explicit foreground retry.

Report the revision, entry point, observed effect, evidence location and
cleanup result. Name blocked or skipped lanes and why. A successful doctor
or a different platform's result cannot establish delivery.

---
name: verify-cua-driver
description: Verify Cua Driver desktop tools against real fixture apps in disposable desktops after changes to the driver, its clients, or this skill. Run the canonical desktop lanes and retain evidence of the actual action and its effect.
---

# Verify Cua Driver

Read the [canonical procedure](../../../.cursor/skills/verify-cua-driver/SKILL.md)
and [feature map](../../../.cursor/skills/verify-cua-driver/features/README.md).
Follow the mapped journeys for the routes the change affects. Use a disposable desktop
because the fixture exercises real focus and input. Run commands from the repository root.

## Run the affected lanes

- **Linux X11:** Use the canonical setup and run the default background click proof.
  It exercises a real Electron fixture through MCP and the typed SDK. Use this lane
  to verify changes to this skill.

  ```bash
  CUA_E2E_RETRY_ONCE=0 .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11
  ```

- **Wayland:** For capture or input changes, follow the canonical Wayland setup and
  run the same helper with `wayland`. Use the affected compositor when behavior is
  compositor-specific.
- **macOS:** For macOS changes, use the [Lume lane](../../../.cursor/skills/verify-cua-driver/macos-lume.md)
  on the exact candidate SHA. The macOS wrapper runs the fixture in a disposable
  guest with the required grants. The native lane's `bring-to-front` tests
  include a window on another desktop with a same-app sibling on the active
  desktop. The fixture needs one display and native Control-arrow shortcuts for
  switching desktops. It uses Mission Control to add and remove a temporary
  desktop. Check that the target becomes visible and focused and its sibling
  leaves the display.
- **Windows:** For Windows changes, use the native interactive runner described in
  the [desktop runner guide](../../../scripts/ci/README.md#desktop-runners).

For shared behavior, run each affected platform lane. Name any unavailable lane and
the reason in the report.

## Run the X11 proof in CI

When the host cannot run X11, use `Linux / verification skill proof` in
`e2e-rust-linux.yml`. A pull request that only changes the Claude skill is outside
the workflow's pull request path filter. Dispatch the pushed candidate branch and
pass its full commit SHA explicitly.

```bash
gh workflow run e2e-rust-linux.yml --ref <candidate-branch> -f ref=<full-candidate-sha> -f lane=verify
```

Use the [execution guide](../../../.cursor/skills/verify-cua-driver/execution.md)
to inspect the `verify-cua-driver-evidence` artifact from that run. Confirm the
recorded source SHA before reporting a pass.

## Check the result

Use fresh AX handles and verify the fixture's independent state after the action.
The default X11 run must deliver both click cells and record `last_action=left_click`.
Check the tool response, before/after images, playable recordings and desktop isolation
together. A refusal needs the expected error and unchanged fixture state. Preserve the
runner's evidence and require its owned-process cleanup check to pass.

Report the tested SHA, platform, cells, outcome and evidence location. Identify skipped
or inconclusive coverage. Update the canonical procedure when a shared runner step
changes so both skill entry points use the same commands.

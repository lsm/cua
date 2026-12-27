---
name: verify-cua-driver
description: Verify Cua Driver desktop tools against real fixture apps in disposable desktops after changes to the driver, its clients, or this skill. Run the canonical desktop lanes and retain evidence of the actual action and its effect.
---

# Verify Cua Driver

Read the [canonical procedure](../../../.cursor/skills/verify-cua-driver/SKILL.md)
and [feature map](../../../.cursor/skills/verify-cua-driver/features/README.md).
Follow the mapped journeys for the routes the change affects. Use a disposable desktop
because the fixture exercises real focus and input. Run commands from the repository root
of a clean checkout at the candidate commit.

## Run the affected lanes

- **Linux X11:** Use the canonical setup and run the default background click proof.
  It exercises a real Electron fixture through MCP and the typed SDK. Use this lane
  to verify changes to this skill.

  ```bash
  CUA_E2E_SOURCE_SHA="$(git rev-parse HEAD)" CUA_E2E_RETRY_ONCE=0 \
    .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11
  ```

- **Wayland:** For capture or input changes, follow the canonical Wayland setup and
  run the same helper with `wayland` for a focused Sway proof. Use the affected native
  compositor runner from the [desktop runner guide](../../../scripts/ci/README.md#desktop-runners)
  for compositor-specific behavior.
- **macOS:** For macOS changes, use the [Lume lane](../../../.cursor/skills/verify-cua-driver/macos-lume.md)
  on the exact candidate SHA. Use `focus <cell>` with the Lume wrapper for a focused
  check or `full` for the complete matrix, which includes installed Chrome and Edge.
- **Windows:** For Windows changes, run `.\scripts\ci\windows\run-rust-e2e.ps1 -RequireGui`
  in the native interactive lane. Require strict desktop preflight to pass.

For shared behavior, run each affected platform lane. For browser-facing changes,
also run the [standalone browser lane](../../../scripts/ci/README.md#canonical-and-supporting-runners)
on affected Linux and Windows targets. Follow the [harness guide](../../../libs/cua-driver/docs/test-harnesses-guide.md#evidence-authority)
for full certification. A focused run establishes the selected fixture behavior only.
Name any unavailable lane and the reason in the report.

For native macOS button presses, follow the [AppKit button journey](journeys/appkit-button-effects.md).
It checks the receipt against the fixture after each press.

For element web origins and focus, follow the [web origin journey](journeys/web-origin-and-focus.md).

For text set in WebKit fields, follow the [WebKit field journey](journeys/webkit-set-value.md).

## Verify exact-window activation across Spaces

Run `CI: Rust macOS unit` on the candidate branch. The synthetic two-window
case checks that activating the visible sibling keeps the current Space and
that persistent activation can raise the requested off-Space window. For native
proof, use a disposable Mac with two ordinary desktops and one window from the
same app on each. Call `bring_to_front` with the off-Space window ID and confirm
that its desktop becomes active and the requested window has focus.

## Verify native popup selection

Follow the [popup journey](journeys/native-popup.md) for native menu discovery,
selection and sheet refusals on macOS.

## Run the X11 proof in CI

When the host cannot run X11, use `Linux / verification skill proof` in
`e2e-rust-linux.yml`. Dispatch the pushed candidate branch with its full commit SHA
to run the focused proof for a skill-only pull request.

```bash
gh workflow run e2e-rust-linux.yml --ref "$(git branch --show-current)" \
  -f ref="$(git rev-parse HEAD)" -f lane=verify
```

Use the [execution guide](../../../.cursor/skills/verify-cua-driver/execution.md)
to inspect the `verify-cua-driver-evidence` artifact from that run. Compare the
`Source SHA` in `summary.md` with the requested commit before reporting a pass.

## Check the result

Use fresh AX handles and verify the fixture's independent state after the action.
The default X11 run must deliver both click cells and record `last_action=left_click`.
Check the tool response, before/after images, playable recordings and desktop isolation
together. A refusal needs the expected error and unchanged fixture state. Preserve the
runner's evidence and require its owned-process cleanup check to pass.

Report the tested SHA, platform, cells, outcome and evidence location. Identify skipped
or inconclusive coverage. Update the canonical procedure when a shared runner step
changes so both skill entry points use the same commands.

For Safari select rows, follow the [Safari native select journey](../../../.cursor/skills/verify-cua-driver/journeys/safari-native-select.md).

For `launch_app` in a build-bound embedded driver, follow the [embedded launch journey](journeys/embedded-launch-app.md).

For Epic Games Launcher, follow the [input journey](journeys/epic-input.md).
Record pre-dispatch refusals separately from visible foreground retry effects.

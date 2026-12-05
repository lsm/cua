# Click

Click activates the intended app control without changing an unrelated app or stealing input during background delivery.

## Sub-features

- `left-click-ax`: activate the border target using a fresh AX handle.
- `click-px`: address the same target through screenshot-local pixels.
- `right-click` and `double-click`: preserve their distinct action semantics.
- `sdk-identity`: reject stale tokens and mismatched windows before valid delivery.

## How to get to it (user POV)

Call MCP `click`, `right_click` or `double_click`; use the CLI `cua-driver call` surface or typed SDK `click` for the same native-window operation. Select the app window first and explicitly choose `background` or `foreground` delivery.

## Driving it with MCP/testkit

Preconditions: [Launch and Doctor](../SKILL.md) succeed, with the Electron fixture staged.

- **AX background and SDK:** run `timeout 1260 .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11 --no-build`. Both left-click AX background cells must deliver. The MCP request uses the fresh `border-click-target` element token; `fixture-state.json` must contain `last_action=left_click` and observer evidence must show no stolen focus/pointer/input.
- **Pixel foreground:** run `CUA_E2E_CELL_FILTER=linux-electron-left-click-px-foreground timeout 1260 .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11 --no-build`. Require the same marker and screenshot-local targeting in the transcript.
- **Right click:** run `CUA_E2E_CELL_FILTER=linux-electron-right-click-ax-foreground timeout 1260 .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11 --no-build`. Require `last_action=right_click`.
- **Double click:** run `CUA_E2E_CELL_FILTER=linux-electron-double-click-ax-foreground timeout 1260 .cursor/skills/verify-cua-driver/scripts/verify-linux.sh x11 --no-build`. Require `last_action=double_click`.
- **Proof:** inspect both turn screenshots, the tool response and fixture journal. The SDK sibling must reject stale/mismatched targets without fixture mutation, then deliver a valid click. CLI transport remains separately unverified by these commands.

## macOS popover from a second app

On an authorized desktop, open a Safari login page and show the password manager's real popover. Discover the popover with `list_windows` filtered by the password manager's PID. Snapshot the popover using its own PID and window ID and confirm that the AX tree and screenshot show the same controls.

Use a fresh element token for one background click on a control that does not fill or submit the form. Reopen the popover, take a new snapshot, and click the same control with window-local pixels. Confirm the visible effect after each click and record the driver revision and results.

## Gotchas

A new snapshot invalidates old element tokens. Do not substitute tree indices for tokens. Pixel coordinates are local to the captured window, accounting for origin and screenshot scale; the existing harness converts them. Linux background right/double/pixel click cells expect typed refusals, not successful delivery. The default substring filter intentionally selects two cells, including `-typed-sdk`.

# Verify AppKit button effects

Use the disposable macOS guest from the [verification skill](../SKILL.md).
Run the focused cell from a clean candidate checkout.

```sh
.cursor/skills/verify-cua-driver/scripts/verify-macos.sh --source "$PWD" focus macos-appkit-button-effects-ax-background
```

Inspect the recording and tool calls. Each background click must use a fresh
token from the same fixture window. Compare the receipt with the next AX read.

| Button | Fixture after the press | Effect |
| --- | --- | --- |
| Count | The counter reads 1. The button stays unchanged. | unverifiable |
| Delete | A sheet opens. Delete stays enabled. | confirmed |
| Idle | The same sheet stays open. | unverifiable |
| Yes | The sheet closes after 200 ms. The parent window stays open. | confirmed |
| Finish | The button reads Finished and becomes disabled. | confirmed |

Require five clicks, passing background isolation checks and a stopped worker.
Record the source SHA and evidence directory. The hosted macOS native lane
also runs this cell. Identify which environment supplied the evidence.

Check both ways to address a native sheet. Require a confirmed receipt in each case.

- In `macos-appkit-cached-click-sheet-ax-foreground`, use the parent window ID.
  Check that the fixture records closure and accepts the next parent click.
- In `open_panel_buttons_are_read_and_pressed_at_either_window_id`, press Cancel
  using the Open panel's own window ID. Verify that CoreGraphics no longer lists it.

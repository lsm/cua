# Safari native select

Run on a disposable macOS desktop with the source-built driver and Safari
frontmost. Open this fixture in a new tab:

```text
data:text/html,%3Clabel%3EFruit%20%3Cselect%3E%3Coption%3EApple%3C/option%3E%3Coption%3EBanana%3C/option%3E%3Coption%3ECherry%3C/option%3E%3C/select%3E%3C/label%3E
```

Snapshot the Safari window. Confirm that the popup button reports Apple.
Open it with its fresh element token or a foreground click on the popup button
in the fixture screenshot. After each open, check that the menu is visible, and
keep the window and menu overlay IDs distinct. Run all three selection actions
in background delivery mode.

| Route | Input | Required result |
| --- | --- | --- |
| AX | Snapshot the Safari window again, then background `click` with `action: "pick"` and the Banana menu item's fresh token. | Menu closes and the closed control reports Banana. |
| Host pixels | Reopen the menu, take a fresh screenshot of the Safari window and background `click` on the visible Cherry row in that image. Omit `action` to exercise the default. | Menu closes and the closed control reports Cherry. |
| Overlay pixels | Reopen the menu, take a fresh screenshot of the menu overlay and background `click` on the Apple row using that image's window ID and coordinates. Omit `action`. | Menu closes and the closed control reports Apple. |

After every input, capture the tool response and independently read the closed
control via `get_window_state`. Fail the case if the driver refuses, if the menu
only closes, or if the selected value does not change. Record how many of the
three cases passed. Reload the fixture before any case whose starting value
would already match the chosen row.

On the affected driver, the AX and host pixel routes can return
`stale_element_token` with the sheet-block message while the menu is visible.
The overlay window can report `ax_window_unresolved` because its CGWindowID
does not belong to an AXWindow. Down and Return on the Safari window are a
control for the fixture and do not count as a passing pointer case.

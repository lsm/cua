# Native popup selection on macOS

Use the disposable desktop and evidence procedure in the [verification skill](../SKILL.md).
Run these focused cells at the candidate commit.

- `macos-appkit-popup-click-ax-background` must report an open menu. Press
  Research by its fresh menu item token. Check the original popup value, the
  independent selection label and the front application's uninterrupted focus.
- `macos-appkit-cached-click-sheet-ax-foreground` must return
  `attached_sheet_blocked` in both modes with zero underlying clicks. Close
  the sheet by its own control and check that the underlying button works.
- `macos-appkit-cached-click-identity-ax-foreground` must still return
  `stale_element_token` when a button changes identity.

In Safari and Chrome open a local page with two identical selects over a link.
Use this fixture in the guest. The link changes the URL fragment if pressed.

```html
<select><option>Noon</option><option>Dawn</option></select>
<select><option>Noon</option><option>Dawn</option></select>
<a href="#hit" style="display:block;height:150px">Under the popup</a>
```

Read the window, press the second popup by token in foreground mode, then read
again. Check that the press saw the open menu even when it appears beside the
web area. Click Dawn by its AXMenuItem token. Repeat from a reload with
`action: "pick"` if advertised. Read both original controls again. Only the
second should show Dawn and the URL must be unchanged.

Repeat after dismissing the menu and with a different window ID. Require a
refusal and unchanged controls. When the AX parent read fails, check the
attribute, role and numeric status in the sheet diagnostics. An unproven
path must return `sheet_ancestry_unproven` without claiming a stale token.
Record any case where the failure could not be induced as unverified.

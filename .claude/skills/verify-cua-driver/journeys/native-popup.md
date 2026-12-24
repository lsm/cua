# Native popup selection on macOS

Use the disposable desktop and evidence procedure in the [verification skill](../SKILL.md).
Run these focused cells at the candidate commit.

- `macos-appkit-popup-click-ax-background` must be refused with
  `popup_menu_would_raise_window`, with the popup value unchanged and the
  window never raised. Then call `bring_to_front`, press the popup by token in
  foreground mode and press Research by its fresh menu item token. Check the
  original popup value and the independent selection label.
- `macos-appkit-cached-click-sheet-ax-foreground` must return
  `attached_sheet_blocked` in both modes with zero underlying clicks. Close
  the sheet by its own control and check that the underlying button works.
- `macos-appkit-cached-click-identity-ax-foreground` must still return
  `stale_element_token` when a button changes identity.

In a WKWebView app that is not Safari, open a page with a `<select>` of Choose, New York
and New Jersey, and cover its window with another app's. `set_value` New Jersey must fail
with `popup_chose_another_item`, `chose_instead` New York and `put_back` true, and the page
must show Choose again. `set_value` New York must select it. Repeat with a page whose
`change` handler focuses a text field: that field must stay empty, `put_back` is false for
New Jersey, and New York is still selected.

In Safari and Chrome open this local page in the guest. Both controls have
the same accessible name and 48 options. The output records change events.
The link changes the URL fragment if pressed.

```html
<select aria-label="Select Time"></select>
<select aria-label="Select Time"></select>
<a href="#hit" style="display:block;height:150px">Under the popup</a>
<output>Unchanged</output>
<script>
  document.querySelectorAll("select").forEach((select, index) => {
    for (let n = 0; n < 48; n++) {
      const hour = Math.floor(n / 2) % 12 || 12
      const minutes = n % 2 ? "30" : "00"
      select.add(new Option(hour + ":" + minutes + (n < 24 ? " AM" : " PM")))
    }
    select.addEventListener("change", () => {
      document.querySelector("output").value += " / " + (index + 1) + " " + select.value
    })
  })
</script>
```

Read the window. Press the first popup by token in foreground mode and read
again. Press the fresh AXMenuItem for 5:00 AM. Repeat on the second popup for
10:00 PM. Check that each press saw the menu even when it appeared beside
the web area. Use the default press action without text entry or coordinates.

Read both controls again. Require 5:00 AM on the first, 10:00 PM on the
second, `Unchanged / 1 5:00 AM / 2 10:00 PM` in the output and no URL change.
Repeat from a reload with `action: "pick"` on the items if advertised.

Repeat after dismissing the menu and with a different window ID. Require a
refusal and unchanged controls. When the AX parent read fails, check the
attribute, role and numeric status in the sheet diagnostics. An unproven
path must return `sheet_ancestry_unproven` without claiming a stale token.
Record any case where the failure could not be induced as unverified.

# Focus a field in Epic Games Launcher

Use a disposable macOS guest with the launcher already present and signed out.
Keep a second app frontmost with an empty scratch document. Capture the launcher
window and use its PID and window ID for each action. Never use credentials,
submit the form or interact with a challenge.

1. With automatic retries disabled, send a background pixel click on the empty
   email field, then `type_text` with a single period and `press_key` with Tab.
   Inspect the receipt and capture after each call. The bug reports dispatch
   while the field, text and focus remain unchanged.
2. Require each background call to return `effect: refused` and recommend
   foreground before sending input. Neither app should change.
3. Repeat each action once with explicit foreground delivery. Check for a caret,
   exactly one period, then a focus change. Check the scratch document stays
   empty and its app regains focus. Repeat Tab with pixel focus on the field.
   In separate empty fields or fresh sessions, repeat with `A!a` and `Aé!`.
   Check exact case, punctuation and accent with no repeated prefix.
4. Check the same refusal for a pixel `right_click` and a Shift+Tab `hotkey`.
   In foreground, verify the context menu appears, dismiss it with Escape,
   then verify Shift+Tab moves focus backward.
5. Omit the window ID on a PID-only foreground request. Require refusal without
   input. Confirm an ordinary browser still accepts background input.

Record receipts and observable changes separately. A dispatch receipt alone
does not prove the launcher consumed input.

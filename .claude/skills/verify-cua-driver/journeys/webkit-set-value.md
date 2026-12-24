# Set WebKit text fields on macOS

WebKit applies an `AXValue` write on a text field to the field the page has focused.
`set_value` therefore confirms the focus on the addressed field before it writes, and
fails without writing when the focus does not move.

Use the disposable desktop in the [verification skill](../SKILL.md) and run:

```sh
cargo test -p cua-driver-e2e --test cross_platform_behavior_test -- --ignored --nocapture webkit_set_value_writes_only_the_addressed_field
```

The WKWebView and Tauri harnesses each set two text fields from one window read. Require
`first` in `keyboard-input` and `2015550123` in `txt-input` at the end. Without the focus
check the second write also replaces the first field. A number written as a number
instead of text leaves the field empty.

# Verify web origins and focus

`get_window_state` elements carry `web_origin`, the origin of the innermost
web area or frame that holds them, `web_path`, the path of that area's HTTP(S)
document URL without query or fragment, and `focused` on the focused element.

Run the standalone browser lane on macOS with Chrome, case
`browser_frame_roundtrip`. The page is served from `127.0.0.1` and its
out-of-process frame from `localhost`, so they are different origins.

```sh
cargo test -p cua-driver-e2e --test standalone_browser_behavior_test -- --nocapture standalone_browser_frames
```

After the frame round trip, the test reads the browser window with
`tree_format:"elements"`. Require at least one element with each origin and
its page's path.
An `about:blank` or `data:` frame has no tuple origin, so its elements carry
no `web_origin` and never inherit the parent page origin.

For `focused`, click into a web text field, read the window, and require
`focused: true` on that field only. Record the source SHA and the browser.

Origins stay out of `tree_markdown`. After a frame navigates to another site,
a `since` read must return `since_status: site_changed` with a full read, and
`ui_tree_revision` must change.

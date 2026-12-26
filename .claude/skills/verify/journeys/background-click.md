# Click a control without taking focus

Use the [click recipe](../../../../.cursor/skills/verify-cua-driver/features/click.md)
for the changed platform. On Linux the initial X11 launch already exercises
the background AX left click through MCP and the typed SDK.

Check both deliveries against the fixture journal. Require `last_action=left_click`
and confirm the foreground app kept focus and received no click. Inspect the
[background observations](../../../../.cursor/skills/verify-cua-driver/features/background-input.md)
before claiming the pointer and window order stayed stable.

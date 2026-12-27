// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Cua AI, Inc.

use cua_driver_core::protocol::ToolResult;

// The launcher can silently ignore PID posts. Refuse before even a focus
// click so a caller can retry once without risking duplicate input.
pub(super) fn requires_hid(
    pid: i32,
    foreground: bool,
    window_id: Option<u32>,
) -> Result<bool, ToolResult> {
    route(
        crate::apps::bundle_id_for_pid(pid).as_deref(),
        foreground,
        window_id,
    )
}

fn route(
    bundle: Option<&str>,
    foreground: bool,
    window_id: Option<u32>,
) -> Result<bool, ToolResult> {
    if bundle != Some("com.epicgames.EpicGamesLauncher") {
        return Ok(false);
    }
    if foreground && window_id.is_some() {
        return Ok(true);
    }
    Err(cua_driver_core::delivery::background_unavailable_result(
        "Epic Games Launcher requires foreground input with an exact window_id.",
        "background_unavailable",
        "The launcher can ignore PID-routed events. Specify window_id for guarded foreground input.",
        serde_json::json!({"reason": "launcher_requires_hid"}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_requires_explicit_foreground_and_a_window() {
        let launcher = Some("com.epicgames.EpicGamesLauncher");
        for (fg, window) in [(false, None), (false, Some(7)), (true, None)] {
            let Err(error) = route(launcher, fg, window) else {
                panic!("unsafe launcher input accepted");
            };
            assert_eq!(error.is_error, Some(true));
            let receipt = error.structured_content.unwrap();
            assert_eq!(receipt["effect"], "refused");
            assert_eq!(receipt["escalation"]["recommended"], "foreground");
        }
        assert!(matches!(route(launcher, true, Some(7)), Ok(true)));
        for other in [
            None,
            Some("com.google.Chrome"),
            Some("com.epicgames.EpicGamesLauncher.helper"),
        ] {
            assert!(matches!(route(other, false, Some(7)), Ok(false)));
        }
    }
}

//! Consent-orb class from the tool name on `approval_pending`.
//!
//! Policy *mode* is `suggest` / `auto-edit` / `yolo`. `ask` is a per-tool rule.
//! The orb colour follows the shipped `config/policy.toml` classes, not the mode.

/// Visual / interaction class of a consent orb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrbClass {
    /// Reversible workspace write. Poke / palm-touch grants.
    Gold,
    /// Network / fetch. Slower pulse.
    Copper,
    /// Destructive / evolution / shell. Two-hand hold.
    Violet,
}

/// Classify `approval_pending.call.tool`. Unknown ask-tools default gold
/// (reversible-until-proven).
pub fn orb_class(tool: &str) -> OrbClass {
    match tool {
        "run_command"
        | "delete_path"
        | "propose_evolution"
        | "rollback_evolution"
        | "apply_daemon_update"
        | "git_push"
        | "git_reset"
        | "git_checkout"
        | "git_merge"
        | "gpio_write"
        | "gpio_pulse"
        | "gpio_pwm"
        | "gpio_servo"
        | "imaginarium_video_generate"
        | "imaginarium_video_edit"
        | "imaginarium_video_extend" => OrbClass::Violet,
        "http_fetch" | "web_submit" | "web_click" => OrbClass::Copper,
        _ => OrbClass::Gold,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_policy_toml_classes() {
        assert_eq!(orb_class("write_file"), OrbClass::Gold);
        assert_eq!(orb_class("imaginarium_image_generate"), OrbClass::Gold);
        assert_eq!(orb_class("generate_song"), OrbClass::Gold);
        assert_eq!(orb_class("http_fetch"), OrbClass::Copper);
        assert_eq!(orb_class("web_submit"), OrbClass::Copper);
        assert_eq!(orb_class("run_command"), OrbClass::Violet);
        assert_eq!(orb_class("propose_evolution"), OrbClass::Violet);
        assert_eq!(orb_class("apply_daemon_update"), OrbClass::Violet);
        assert_eq!(orb_class("delete_path"), OrbClass::Violet);
    }
}

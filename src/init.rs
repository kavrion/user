//! Native KNA-1 PID 1 plan and entry skeleton.
//!
//! `init_main` is the entry point the native profile will call in the first
//! user task. This skeleton validates an [`InitPlan`] and reports failures;
//! spawning the shell and other privileged steps are future userland work and
//! are not faked here. Store an allocation-free plan with ASCII constraints so
//! the host tests exercise the same validation used by the kernel-side console.

use crate::{io, rt};

/// Maximum banner length accepted by [`InitPlan`].
pub const BANNER_MAX: usize = 64;
/// Maximum prompt length accepted by [`InitPlan`].
pub const PROMPT_MAX: usize = 16;

/// Declarative description of the native first-boot environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitPlan {
    /// Banner printed once at startup.
    pub banner: &'static str,
    /// Prompt used by the line console.
    pub prompt: &'static str,
    /// Whether the init should start the interactive shell.
    pub start_shell: bool,
}

impl InitPlan {
    /// Default native KNA-1 plan.
    pub const DEFAULT: Self = Self {
        banner: "X (Kavrion) KNA-1 userland",
        prompt: "kna> ",
        start_shell: true,
    };

    /// Validate the plan before any runtime action runs.
    pub fn validate(&self) -> Result<(), InitError> {
        validate_text(self.banner, BANNER_MAX).map_err(|error| match error {
            TextError::Empty => InitError::EmptyBanner,
            TextError::TooLong => InitError::BannerTooLong,
            TextError::InvalidByte => InitError::InvalidBanner,
        })?;
        validate_text(self.prompt, PROMPT_MAX).map_err(|error| match error {
            TextError::Empty => InitError::EmptyPrompt,
            TextError::TooLong => InitError::PromptTooLong,
            TextError::InvalidByte => InitError::InvalidPrompt,
        })?;
        Ok(())
    }
}

enum TextError {
    Empty,
    TooLong,
    InvalidByte,
}

fn validate_text(text: &str, max: usize) -> Result<(), TextError> {
    if text.is_empty() {
        return Err(TextError::Empty);
    }
    if text.len() > max {
        return Err(TextError::TooLong);
    }
    if !text
        .bytes()
        .all(|byte| byte == b'\n' || (0x20..=0x7e).contains(&byte))
    {
        return Err(TextError::InvalidByte);
    }
    Ok(())
}

/// Errors from plan validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InitError {
    EmptyBanner,
    BannerTooLong,
    InvalidBanner,
    EmptyPrompt,
    PromptTooLong,
    InvalidPrompt,
}

/// Run the non-privileged part of the plan.
pub fn run(plan: &InitPlan) -> Result<(), InitError> {
    plan.validate()?;
    Ok(())
}

/// Entry point for native PID 1.
///
/// Reports a validation failure and exits; on success the future shell loop
/// takes over. The host build reaches only the syscall stub and exits.
pub fn init_main() -> ! {
    match run(&InitPlan::DEFAULT) {
        Ok(()) => {
            io::print(format_args!("{}\n", InitPlan::DEFAULT.banner));
            rt::exit(0)
        }
        Err(error) => {
            io::print(format_args!("kna-init: invalid plan: {error:?}\n"));
            rt::exit(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_is_valid() {
        let plan = InitPlan::DEFAULT;
        assert_eq!(plan.validate(), Ok(()));
        assert_eq!(run(&plan), Ok(()));
        assert!(plan.banner.starts_with("X (Kavrion)"));
        assert!(plan.start_shell);
    }

    #[test]
    fn rejects_invalid_banner() {
        let mut plan = InitPlan::DEFAULT;
        plan.banner = "";
        assert_eq!(plan.validate(), Err(InitError::EmptyBanner));
        plan.banner =
            "kavrion userland banner that is definitely too long for the fixed plan limit";
        assert_eq!(plan.validate(), Err(InitError::BannerTooLong));
        plan.banner = "bad\tbanner";
        assert_eq!(plan.validate(), Err(InitError::InvalidBanner));
    }

    #[test]
    fn rejects_invalid_prompt() {
        let mut plan = InitPlan::DEFAULT;
        plan.prompt = "";
        assert_eq!(plan.validate(), Err(InitError::EmptyPrompt));
        plan.prompt = "aaaaaaaaaaaaaaaaaaaaaaaaa";
        assert_eq!(plan.validate(), Err(InitError::PromptTooLong));
        plan.prompt = "kna\u{1}> ";
        assert_eq!(plan.validate(), Err(InitError::InvalidPrompt));
    }
}

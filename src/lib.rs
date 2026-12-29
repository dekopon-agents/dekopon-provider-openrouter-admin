use std::convert::Infallible;
use std::io::Write;

use dekopon_provider_sdk::provider::{Capability, Proposal, Provider, Stdout, Usage};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct OpenrouterAdmin;

#[derive(clap::Parser)]
#[command(
    name = "openrouter",
    about = "Not built yet: this provider can't call OpenRouter.",
    disable_help_subcommand = true
)]
pub struct Args {}

/// Holds the place of the first real capability, because a broker refuses a component with none.
#[derive(Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Status {}

impl Provider for OpenrouterAdmin {
    const ID: &'static str = "openrouter-admin";
    const COMMAND_WORDS: &'static [&'static str] = &["openrouter"];
    const DESCRIPTION: &'static str = "Not built yet: this provider can't call OpenRouter.";
    type Args = Args;
    type Capabilities = (Status,);

    fn propose(_: Args, _: bool) -> Result<Proposal<Self>, Usage> {
        Ok(Proposal::to::<Status>(Status {}))
    }
}

impl Capability for Status {
    type Provider = OpenrouterAdmin;
    const NAME: &'static str = "status";
    const DESCRIPTION: &'static str = "Say that this provider can't call OpenRouter yet.";
    type Input = Self;
    type Needs = ();
    type Error = Infallible;

    fn run(_: Self, (): (), out: &mut Stdout) -> Result<(), Infallible> {
        // A closed stdout only means that nobody is reading the answer.
        let _ = writeln!(out, "This provider can't call OpenRouter yet.");
        Ok(())
    }
}

mod export {
    dekopon_provider_sdk::export!(super::OpenrouterAdmin);
}

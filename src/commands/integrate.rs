use anyhow::{bail, Result};
use eggsearch::integrations::{self, Scope, Transport};
use std::path::PathBuf;

pub async fn run(
    harness: String,
    transport: Transport,
    scope: Scope,
    apply: bool,
    json: bool,
    executable: Option<PathBuf>,
) -> Result<()> {
    if harness == "list" {
        if apply {
            bail!("integrate list is read-only; --apply is not supported");
        }
        let summaries = integrations::summaries();
        if json {
            println!("{}", serde_json::to_string_pretty(&summaries)?);
        } else {
            println!(
                "client\tavailable\tstdio\thttp\tapply-mode\tscopes\taliases\treadback\tstrategies"
            );
            for summary in summaries {
                let aliases = if summary.aliases.is_empty() {
                    "-".to_string()
                } else {
                    summary.aliases.join(",")
                };
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    summary.client,
                    summary.available,
                    summary.stdio,
                    summary.http,
                    summary.apply_mode,
                    summary.scopes.join(","),
                    aliases,
                    summary.readback,
                    summary.strategies.join(",")
                );
            }
        }
        return Ok(());
    }
    integrations::run(&harness, transport, scope, apply, json, executable).await
}

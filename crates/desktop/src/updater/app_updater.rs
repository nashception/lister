use crate::utils::dialogs::{popup_error, popup_info};
use self_update::backends::github::Update;
use std::path::PathBuf;
use std::process::{Command, exit};
use std::sync::Arc;
use std::{env, io};
use thiserror::Error;
use ureq::Agent;
use ureq::tls::{TlsConfig, TlsProvider};

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("Self-update error: {0}")]
    SelfUpdate(#[from] self_update::errors::Error),
}

pub fn self_update() {
    let exe_path = match env::current_exe() {
        Ok(path) => path,
        Err(e) => {
            popup_error(format!("Failed to get current exe path: {e}"));
            return;
        }
    };
    let just_updated = env::args().any(|arg| arg == "--updated");

    if !just_updated {
        match try_update() {
            Ok(new_version) => {
                if !new_version.is_empty() {
                    popup_info(format!("New version has been installed: {new_version}"));
                    if let Err(e) = restart(exe_path) {
                        popup_error(format!("Failed to restart: {e}"));
                    }
                }
            }
            Err(e) => popup_error(format!("Update failed: {e}")),
        }
    }
}

fn try_update() -> Result<String, UpdateError> {
    let status = Update::configure()
        .repo_owner("nashception")
        .repo_name("lister")
        .bin_name("lister")
        .current_version(env!("CARGO_PKG_VERSION"))
        .no_confirm(true)
        .show_output(false)
        .ureq_agent(updater_agent())
        .build()?
        .update()?;

    Ok(if status.is_updated() {
        String::from(status.version())
    } else {
        String::new()
    })
}

fn restart(exe_path: PathBuf) -> Result<(), UpdateError> {
    Command::new(exe_path).arg("--updated").spawn()?;

    exit(0);
}

fn updater_agent() -> Agent {
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());

    Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::Rustls)
                .unversioned_rustls_crypto_provider(provider)
                .build(),
        )
        .build()
        .new_agent()
}

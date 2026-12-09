//! Alpine Remote: commands the portal sends in heartbeat responses.
//!
//! A command is accepted only if it is signed with the portal's key (public half built in as
//! the "alpine-cmd-key" hard setting from alpine/custom.json), names this device's ID and is
//! fresh. A hijacked server address or a replayed message can't trigger anything.
use hbb_common::{
    config::{self, Config},
    log,
    sodiumoxide::crypto::sign,
};
use serde::Deserialize;

/// Commands older (or further in the future) than this are ignored.
const MAX_AGE_SECS: i64 = 600;

#[derive(Deserialize)]
struct Command {
    cmd: String,
    id: String,
    ts: i64,
}

fn verify(signed_b64: &str) -> Option<Command> {
    let key = config::HARD_SETTINGS
        .read()
        .unwrap()
        .get("alpine-cmd-key")
        .cloned()
        .unwrap_or_default();
    let pk = crate::common::decode64(key.trim()).ok()?;
    let pk = sign::PublicKey::from_slice(&pk)?;
    let signed = crate::common::decode64(signed_b64.trim()).ok()?;
    let msg = sign::verify(&signed, &pk).ok()?;
    let c: Command = serde_json::from_slice(&msg).ok()?;
    if c.id != Config::get_id() {
        log::warn!("Alpine command for another device ignored");
        return None;
    }
    let now = hbb_common::get_time() / 1000;
    if (now - c.ts).abs() > MAX_AGE_SECS {
        log::warn!("Stale Alpine command ignored");
        return None;
    }
    Some(c)
}

/// Handles the "alpine_cmd" field of a heartbeat response.
pub fn handle(signed_b64: &str) {
    let Some(c) = verify(signed_b64) else {
        log::warn!("Rejected Alpine command: bad signature or not for this device");
        return;
    };
    match c.cmd.as_str() {
        "uninstall" => {
            log::info!("Removed from the Alpine Remote portal: uninstalling");
            // Let the heartbeat thread finish its log line first.
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_secs(1));
                uninstall();
            });
        }
        other => log::warn!("Unknown Alpine command {other}"),
    }
}

#[cfg(windows)]
fn uninstall() {
    if crate::platform::is_installed() {
        // RustDesk's own uninstaller: service, program folder, shortcuts. Runs in the service's
        // process, which has the rights; it ends this process too.
        if let Err(e) = crate::platform::uninstall_me(true) {
            log::error!("Uninstall failed: {e}");
        }
    } else {
        // A portable copy (support invitation): nothing is installed, just stop.
        std::process::exit(0);
    }
}

#[cfg(not(windows))]
fn uninstall() {
    // Removing the app here needs an administrator password, so switch the client off for good:
    // it stops serving connections and this process ends.
    Config::set_option("stop-service".to_owned(), "Y".to_owned());
    std::thread::sleep(std::time::Duration::from_millis(500));
    std::process::exit(0);
}

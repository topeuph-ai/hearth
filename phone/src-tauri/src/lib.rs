//! Hearth on a phone.
//!
//! The same Hearth as the desktop app — the same rules, the same screens, the
//! same circles — with Holochain running inside the app instead of beside it.
//! Built on Holochain's own runtime for phones (holochain/runtime-tauri).
//!
//! Nothing here is Hearth's own logic. It starts Holochain, installs the Hearth
//! package exactly as the desktop does, and opens the screens. Everything that
//! has to match the desktop is said plainly below, because getting any of it
//! wrong does not fail: it puts the phone on a network of its own, where it
//! works perfectly and can never find anybody.

use std::collections::HashMap;

use holochain::prelude::{AppBundleSource, InstallAppPayload};
use tauri::{AppHandle, Listener, Manager};
use tauri_plugin_holochain::{
    vec_to_locked, HolochainExt, HolochainPluginConfig, NetworkConfig, WindowOptions,
    EVENT_SETUP_FAILED,
};

/// What the desktop calls Hearth. See `HAPP_APP_ID` in the desktop app.
const APP_ID: &str = "hearth.rules.3";

/// The network the desktop installs Hearth into: `Hearth-` and the version's
/// breaking part, which for 0.4.1 is `0.4.x`. See `defaultAppNetworkSeed` and
/// `breakingVersion` in the desktop app.
///
/// Circles carry their own network in every invitation, so strictly this only
/// decides which lobby the phone stands in. It is matched anyway: a phone that
/// differs from the desktop in nothing is easier to reason about than one that
/// differs in something harmless.
const NETWORK_SEED: &str = "Hearth-0.4.x";

/// The servers the desktop uses to find people and to pass traffic between
/// them. See `bootstrapUrl` and `relayUrl` in the desktop's kangaroo.config.ts.
///
/// **The relay matters most.** Holochain's default relay is a different server,
/// and a peer advertised on a relay another device does not use is turned away
/// ("Peer is on unknown relay"). Left at the default, the phone would never
/// reach anybody on a desktop.
const BOOTSTRAP_URL: &str = "https://dev-test-bootstrap2.holochain.org/";
const RELAY_URL: &str = "https://dev-test-bootstrap2.holochain.org/";

/// The Hearth package: the released rules, with the coordinator from
/// `phone/hearth-rules/` when there is one there. See
/// `phone/scripts/fetch-hearth.sh`. Never built on the build machine: the
/// rules' wasm differs by machine, and different rules are different circles.
const HAPP_BUNDLE_BYTES: &[u8] = include_bytes!("../../hearth/aboutme.happ");

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    say_why_on_a_crash();
    write_to_phone_log("Hearth is starting");

    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Warn)
                .level_for("hearth_phone_lib", log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            app.handle().listen(EVENT_SETUP_FAILED, |event| {
                log::error!("Holochain did not start: {}", event.payload());
            });

            // Where Holochain keeps its data: the app's own folder on the
            // phone. This has to be asked of the running app, so Holochain is
            // started here rather than before it. (The first build asked a
            // desktop-only helper instead, which answers "not supported" on a
            // phone, and the app closed the moment it opened.)
            let holochain_dir = app.path().app_data_dir()?.join("holochain");
            app.handle().plugin(tauri_plugin_holochain::init(
                // No keystore password yet, as on the desktop's first run.
                vec_to_locked(vec![]),
                HolochainPluginConfig::new(holochain_dir, network_config()),
            ))?;

            tauri_plugin_holochain::on_ready(app.handle(), setup_and_open);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Runs once Holochain is up: install Hearth on first launch, then open it.
async fn setup_and_open(handle: AppHandle) -> anyhow::Result<()> {
    let plugin = handle.holochain()?;

    plugin
        .runtime()
        .install_app_if_missing(
            InstallAppPayload {
                source: AppBundleSource::Bytes(HAPP_BUNDLE_BYTES.to_vec().into()),
                agent_key: None,
                installed_app_id: Some(APP_ID.into()),
                network_seed: Some(NETWORK_SEED.into()),
                roles_settings: Some(HashMap::new()),
                ignore_genesis_failure: false,
                restore_from_dht: false,
            },
            true,
        )
        .await?;

    /*
     * New code under the same rules, on a phone that already has Hearth.
     *
     * Installing happens once, so without this an updated app would show new
     * screens over the old functions behind them: they would fail, or quietly
     * take the slow way round. This swaps the coordinator into every circle and
     * waiting room, keeping all their data, the same as the desktop app does on
     * every launch (desktop patch 03). The rules are never changed this way;
     * the toolkit refuses a bundle whose rules differ and changes nothing.
     *
     * Never stops Hearth opening: an old phone with old code still works.
     */
    match plugin
        .runtime()
        .update_app_coordinators(APP_ID.into(), HAPP_BUNDLE_BYTES)
        .await
    {
        Ok(outcome) => log::info!("Bringing the code up to date: {outcome:?}"),
        Err(error) => log::error!("Could not bring the code up to date: {error:?}"),
    }

    plugin
        .main_window_builder(
            "main",
            Some(APP_ID.to_string()),
            WindowOptions {
                title: Some("Hearth".into()),
                ..Default::default()
            },
        )
        .await?
        .build()?;

    log::info!("Hearth is open");
    Ok(())
}

/// The desktop's network settings, as far as a phone shares them. See
/// resources/conductor-config.yaml in the desktop app.
fn network_config() -> NetworkConfig {
    let mut config = NetworkConfig::default();
    config.bootstrap_url = url2::Url2::parse(BOOTSTRAP_URL);
    config.relay_url = url2::Url2::parse(RELAY_URL);
    config.request_timeout_s = 60;
    config.target_arc_factor = 1;
    // Look for newcomers at least every 30 seconds rather than backing off to
    // five minutes, the same as the desktop app (desktop patch 07) and Moss.
    config.advanced = Some(serde_json::json!({
        "coreBootstrap": { "backoffMaxMs": 30000 }
    }));
    config
}

/// On Android a crash in Rust closes the app without a word: the reason goes to
/// a place Android throws away. This sends it to the phone's own log instead,
/// where `adb logcat -s Hearth` shows it.
fn say_why_on_a_crash() {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let why = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(no message)".into());
        write_to_phone_log(&format!("Hearth crashed{place}: {why}"));
        before(info);
    }));
}

#[cfg(target_os = "android")]
fn write_to_phone_log(text: &str) {
    use std::ffi::CString;
    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: i32, tag: *const std::os::raw::c_char, text: *const std::os::raw::c_char) -> i32;
    }
    const ERROR: i32 = 6;
    let tag = CString::new("Hearth").unwrap();
    let text = CString::new(text.replace('\0', " ")).unwrap();
    unsafe {
        __android_log_write(ERROR, tag.as_ptr(), text.as_ptr());
    }
}

#[cfg(not(target_os = "android"))]
fn write_to_phone_log(text: &str) {
    eprintln!("{text}");
}

/// The crash can come before `run()`: the phone toolkit does its own start-up
/// first, and a failure there never reaches the hook `run()` sets. This sets
/// it the moment Android loads Hearth's code, before anything else runs.
#[cfg(target_os = "android")]
#[used]
#[link_section = ".init_array"]
static SAY_WHY_FROM_THE_START: extern "C" fn() = {
    extern "C" fn at_load() {
        say_why_on_a_crash();
        write_to_phone_log("Hearth's code is loaded");
    }
    at_load
};

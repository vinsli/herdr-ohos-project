//! TASK-1.4.8 — the exec/sandbox evidence pass, loadable from the probe HAP's
//! ArkTS page. See `../src/spawn.rs` for what each test proves.
//!
//! `import { runSpawnTests } from 'libherdr_spawnprobe.so'` in
//! `ohos/entry/src/main/ets/pages/Index.ets`; the returned string is the same
//! transcript that goes to hilog, so the UI can show it too.

#[path = "../../src/spawn.rs"]
mod spawn;

/// `spawn.rs` logs through this tag; keep it in sync with the probe crate.
pub const TAG: &str = "herdr-probe";

use log::LevelFilter;
use ohos_hilog_binding::log::Config;

#[napi_derive_ohos::napi]
#[allow(non_snake_case)]
// The export name is the Rust fn name (this napi version does not camelCase it).
pub fn runSpawnTests() -> String {
    ohos_hilog_binding::log::init_once(Config::default().with_max_level(LevelFilter::Info));
    log::set_max_level(LevelFilter::Info);
    spawn::run();
    "spawn probe ran; see hilog `herdr-probe spawn:`".to_string()
}

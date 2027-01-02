use std::sync::OnceLock;

use crate::memory::{PLAYER_MAIN_SYMBOL, SEARCH, UNITY_PLAYER_MODULE};
use crate::state::unitas::callbacks;
use detour::{ContextDetour, Transaction};
use log::error;
use pattern_macro::pattern;

pub fn install(transaction: &mut Transaction) {
    last_update_hook(transaction);
}

#[cfg(all(unix, target_arch = "x86_64"))]
fn last_update_hook(transaction: &mut Transaction) {
    let main_symbol = SEARCH
        .search()
        .module(UNITY_PLAYER_MODULE)
        .expect("failed to find unity player module")
        .symbol(PLAYER_MAIN_SYMBOL)
        .expect("failed to find unity main module");

    let addr = main_symbol
        // 2019.4.40f1 - 6000.0.0b11
        .pattern(pattern!(22, "e8 ?? ?? ?? ?? 0f b6 ?? ?? ?? ?? ?? e8 ?? ?? ?? ?? e8"))
        .or_else(|| 
            // 6000.0.25f1 - 6000.0.40f1
            main_symbol
            .pattern(pattern!(11, "8b ?? ?? ?? ?? ?? e8 ?? ?? ?? ?? ?? 8b ?? ?? ?? ?? ?? e8 ?? ?? ?? ?? 83 ?? ?? ?? 8d"))
        .or_else(||
            // 2017.4.6f1 - 2018.1.5f1
            main_symbol
            .pattern(pattern!(17, "0f b6 ?? ?? ?? ?? ?? e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? eb"))
        )).expect("failed to find last update hook");

    last_update_install(addr.start(), transaction);
}

#[cfg(all(windows, target_arch = "x86"))]
fn last_update_hook(transaction: &mut Transaction) {
    let module = SEARCH
        .search()
        .module(UNITY_PLAYER_MODULE)
        .expect("failed to find unity main symbol");

    let addr = module
        // 6000.0.41f1
        .pattern(pattern!(23, "83 ?? ?? 75 ?? 8d ?? ?? e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? e8"))
        .or_else(||
            // 2022.2.21f1 - 2023.1.0f1
            module
            .pattern(pattern!(0, "83 3d ?? ?? ?? ?? ?? 74 ?? e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? e8"))
        .or_else(||
            // 2019.3.8f1 - 2021.3.45f1
            module
            .pattern(pattern!(23, "75 ?? ?? 6a ?? e8 ?? ?? ?? ?? 83 ?? ?? e8 ?? ?? ?? ?? e8"))
        .or_else(||
            // 2017.3.0f? - 2018.4.25f1
            module
            .pattern(pattern!(23, "83 ?? ?? e8 ?? ?? ?? ?? 6a ?? e8 ?? ?? ?? ?? 83 ?? ?? e8"))
        .or_else(||
            // 5.4.0f3
            // NOTE: the instruction mnemonics are the same with 4.2.2f1
            module
            .pattern(pattern!(22, "e8 ?? ?? ?? ?? 0f b6 ?? ?? ?? ?? ?? 6a ?? 6a ?? ?? e8 ?? ?? ?? ?? 83 ?? ?? e9"))
        .or_else(||
            // 4.2.2f1 - 5.0.2f1
            module
            .pattern(pattern!(21, "e8 ?? ?? ?? ?? 0f b6 ?? ?? ?? ?? ?? ?? 6a ?? ?? e8 ?? ?? ?? ?? 83"))
        ))))).expect("failed to find last update hook");

    last_update_install(addr.start(), transaction);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn last_update_hook(transaction: &mut Transaction) {
    let module = SEARCH
        .search()
        .module(UNITY_PLAYER_MODULE)
        .expect("failed to find unity main symbol");

    let addr = module
        // 2022.2.0f1 - 6000.0.41f1
        .pattern(pattern!(10, "e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? ?? 8b ?? ?? ?? ?? ?? ?? 85 ?? 74 ?? ?? 38 ?? ?? ?? ?? ?? 74"))
        .or_else(||
            // 2019.3.7f1 - 2021.3.10f1
            module
            .pattern(pattern!(26, "83 ?? ?? 75 ?? 0f b6 ?? 8d ?? ?? e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? e8"))
        .or_else(||
            // 2017.4.22f1 - 2018.4.1f1
            module
            .pattern(pattern!(25, "8d ?? ?? e8 ?? ?? ?? ?? e8 ?? ?? ?? ?? ?? ?? e8 ?? ?? ?? ?? e8"))
        )).expect("failed to find last update hook");

    last_update_install(addr.start(), transaction);
}

fn last_update_install(addr: usize, transaction: &mut Transaction) {
    static LAST_UPDATE_HOOK: OnceLock<ContextDetour> = OnceLock::new();

    let hook =
        unsafe { ContextDetour::new(addr as *const (), |_| last_update_hook_callback()) }.expect("failed to create detour for last update hook");
    LAST_UPDATE_HOOK.get_or_init(|| hook);

    transaction.enable(LAST_UPDATE_HOOK.get().unwrap());
}

fn last_update_hook_callback() {
    match callbacks::LAST_UPDATE_CALLBACK.get() {
        Some(callback) => unsafe { callback(); },
        None => error!("last update callback is not set"),
    }
}

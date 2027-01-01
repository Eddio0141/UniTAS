use std::sync::OnceLock;

pub type LastUpdateCallbackFn = unsafe extern "C" fn();

pub static LAST_UPDATE_CALLBACK: OnceLock<LastUpdateCallbackFn> = OnceLock::new();

use crate::state::unitas::callbacks;

#[unsafe(no_mangle)]
pub extern "C" fn last_update_set_callback(callback: callbacks::LastUpdateCallbackFn) {
    callbacks::LAST_UPDATE_CALLBACK.get_or_init(|| callback);
}

#[unsafe(no_mangle)]
pub extern "C" fn init() {
    crate::init();
}

// #[unsafe(no_mangle)]
// pub extern "C" fn update_actual(_delta_time: f64) {
//     TIME.lock()
//         .unwrap()
//         .add_frame_time(Duration::from_secs_f64(delta_time));
// }

// #[unsafe(no_mangle)]
// pub extern "C" fn restart(_secs: u64, _nano_secs: u32) -> bool {
//     if let Err(err) = TIME.lock().unwrap().restart(Duration::new(secs, nano_secs)) {
//         error!("restart: {err}");
//         return false;
//     }
//
//     true
// }

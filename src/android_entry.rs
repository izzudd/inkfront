//! Android entry point. The Java glue (`MainActivity`) calls `quad_main` on its worker
//! thread. Desktop and web have their own entry modules.

use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::prelude::*;

use crate::storage;

static BACK_PENDING: AtomicBool = AtomicBool::new(false);

pub fn take_back_pressed() -> bool {
    BACK_PENDING.swap(false, Ordering::SeqCst)
}

#[no_mangle]
pub extern "C" fn quad_main() {
    macroquad::Window::new("INKFRONT", crate::platform::run());
}

/// Java bridge: `id.izzudd.inkfront.InkBridge.nativeSetFilesDir(String)`.
#[no_mangle]
pub extern "system" fn Java_id_izzudd_inkfront_InkBridge_nativeSetFilesDir<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    path: jni::objects::JString<'local>,
) {
    if let Ok(s) = env.get_string(&path) {
        let s: String = s.into();
        storage::set_android_files_dir(s);
    }
}

/// Java bridge: `id.izzudd.inkfront.InkBridge.nativeOnBack()`.
#[no_mangle]
pub extern "system" fn Java_id_izzudd_inkfront_InkBridge_nativeOnBack(
    _env: jni::JNIEnv<'_>,
    _class: jni::objects::JClass<'_>,
) {
    BACK_PENDING.store(true, Ordering::SeqCst);
}

/// Ask Android `MainActivity` to finish & close the game (after exit confirmation).
pub fn request_exit() {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    if let Ok(vm) = vm {
        if let Ok(mut env) = vm.attach_current_thread() {
            let _ = env.call_static_method(
                "id/izzudd/inkfront/InkBridge",
                "exitGame",
                "()V",
                &[],
            );
        }
    }
}

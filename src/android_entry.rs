//! Android entry point. The Java glue (`MainActivity`) calls `quad_main` on its worker
//! thread. Desktop and web have their own entry modules.

use macroquad::prelude::*;

use crate::storage;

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

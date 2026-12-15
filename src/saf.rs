use std::sync::{Arc, Mutex, PoisonError};

use gridcraft_ui_egui::{Inbox, Services};
use jni::{
    JNIEnv, JavaVM,
    objects::{JByteArray, JClass, JObject, JString, JValue},
    sys::jobject,
};
use winit::platform::android::activity::AndroidApp;

static PENDING_INBOX: Mutex<Option<Inbox>> = Mutex::new(None);

pub fn services(app: AndroidApp) -> Services {
    let inbox: Inbox = Arc::new(Mutex::new(Vec::new()));
    let open_app = app.clone();
    let save_app = app.clone();
    let clipboard_app = app.clone();
    let picture_app = app;
    let open_inbox = inbox.clone();

    Services {
        open_async: Some(Box::new(move || {
            choose_document(&open_app, open_inbox.clone(), "workbook");
        })),
        pick_picture_async: Some(Box::new(move |inbox| {
            choose_document(&picture_app, inbox, "picture");
        })),
        download: Some(Box::new(move |name, bytes| {
            save_document(&save_app, name, bytes);
        })),
        paste_text: Some(Box::new(move || read_clipboard_text(&clipboard_app))),
        inbox: Some(inbox),
        ..Default::default()
    }
}

fn read_clipboard_text(app: &AndroidApp) -> Option<String> {
    match call_activity(app, |env, activity| {
        let value = env
            .call_method(
                activity,
                "readGridCraftClipboardText",
                "()Ljava/lang/String;",
                &[],
            )?
            .l()?;
        if value.is_null() {
            return Ok(None);
        }
        let text = JString::from(value);
        Ok(Some(env.get_string(&text)?.to_string_lossy().into_owned()))
    }) {
        Ok(text) => text,
        Err(error) => {
            log::error!("could not read Android clipboard text: {error}");
            None
        }
    }
}

fn choose_document(app: &AndroidApp, inbox: Inbox, kind: &str) {
    {
        let mut pending = PENDING_INBOX.lock().unwrap_or_else(PoisonError::into_inner);
        if pending.is_some() {
            log::warn!("SAF picker request ignored because another picker is active");
            return;
        }
        *pending = Some(inbox);
    }

    if let Err(error) = call_activity(app, |env, activity| {
        let kind = env.new_string(kind)?;
        env.call_method(
            activity,
            "openGridCraftDocument",
            "(Ljava/lang/String;)V",
            &[JValue::Object(kind.as_ref())],
        )?;
        Ok(())
    }) {
        PENDING_INBOX
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        log::error!("could not launch Android document picker: {error}");
    }
}

fn save_document(app: &AndroidApp, name: &str, bytes: &[u8]) {
    if let Err(error) = call_activity(app, |env, activity| {
        let name = env.new_string(name)?;
        let bytes = env.byte_array_from_slice(bytes)?;
        env.call_method(
            activity,
            "saveGridCraftDocument",
            "(Ljava/lang/String;[B)V",
            &[
                JValue::Object(name.as_ref()),
                JValue::Object(bytes.as_ref()),
            ],
        )?;
        Ok(())
    }) {
        log::error!("could not launch Android save picker: {error}");
    }
}

fn call_activity<T>(
    app: &AndroidApp,
    call: impl FnOnce(&mut JNIEnv<'_>, &JObject<'_>) -> jni::errors::Result<T>,
) -> Result<T, String> {
    let vm =
        unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|error| error.to_string())?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jobject) };
    call(&mut env, &activity).map_err(|error| error.to_string())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_fpqayoom_gridcraft_MainActivity_nativeDocumentPicked(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    kind: JString<'_>,
    name: JString<'_>,
    contents: JByteArray<'_>,
) {
    let result = (|| -> jni::errors::Result<(String, String, Vec<u8>)> {
        let kind = env.get_string(&kind)?.to_string_lossy().into_owned();
        let name = env.get_string(&name)?.to_string_lossy().into_owned();
        let contents = env.convert_byte_array(contents)?;
        Ok((kind, name, contents))
    })();

    match result {
        Ok((kind, name, contents)) if !kind.is_empty() => {
            let pending = PENDING_INBOX
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            if let Some(inbox) = pending {
                inbox
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((name, contents));
            } else {
                log::warn!("Android returned a document without a pending picker request");
            }
        }
        Ok((_, _, _)) => {
            PENDING_INBOX
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        }
        Err(error) => {
            PENDING_INBOX
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            log::error!("could not read selected Android document: {error}");
        }
    }
}

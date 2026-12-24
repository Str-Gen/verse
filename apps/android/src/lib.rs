//! JNI entry point for RuneActivity. The reader and its entire UI live in Verse.
#![forbid(unsafe_code)]

#[cfg(target_os = "android")]
verse::android_main!(verse::run);

//! `dedupe` — the Dedupelifier.
//!
//! Library surface so every stage is unit-testable and the binary stays a
//! thin dispatcher. Module order follows the data flow:
//!
//! cli → walk → exact → keeper → actions (journal, interrupt) → render
//!
//! `doctor`, `help` and `menu` are the remaining entry points.

// Outside tests, nothing unwraps: a value that cannot be missing says why
// in an `expect("invariant: …")`, everything else is handled (Phase 12,
// SC-06). Clippy runs with `-D warnings`, so this holds.
#![cfg_attr(not(test), deny(clippy::unwrap_used))]

pub mod actions;
pub mod capture;
pub mod cli;
pub mod decode;
#[cfg(feature = "deep")]
pub mod deep;
#[cfg(not(feature = "deep"))]
pub mod deep {
    //! Stub for builds without the deep tier: nothing is ever installed.
    use std::path::{Path, PathBuf};
    pub const MODEL_FILE: &str = "sscd_disc_mixup.onnx";
    pub const MODEL_SHA256: &str =
        "e65e2a5b9a5e44a0b0f011bddaa6f28621021f6120ca7ce8b526c19f2f6156f8";
    pub const MODEL_BYTES: u64 = 98_156_202;
    pub const MODEL_URL: &str =
        "https://huggingface.co/nutszebra/sscd_onnx/resolve/main/sscd_disc_mixup.onnx";
    pub const DIM: usize = 512;
    pub const DEEP_MIN: f32 = 0.70;
    pub const DEEP_FIT_MIN: f32 = 0.60;
    pub type Embedding = [f32; DIM];
    pub struct Deep;
    #[derive(Debug)]
    pub struct DeepError;
    impl std::fmt::Display for DeepError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "built without the deep tier")
        }
    }
    pub fn model_path() -> PathBuf {
        if let Ok(p) = std::env::var("DEDUPE_MODEL") {
            if !p.is_empty() {
                return PathBuf::from(p);
            }
        }
        crate::journal::app_dir().join("models").join(MODEL_FILE)
    }
    pub fn installed() -> Option<PathBuf> {
        None
    }
    impl Deep {
        pub fn load(_: &Path) -> Result<Deep, DeepError> {
            Err(DeepError)
        }
        pub fn embed(&self, _: &image::DynamicImage) -> Result<Embedding, DeepError> {
            Err(DeepError)
        }
    }
    pub fn cosine(a: &Embedding, b: &Embedding) -> f32 {
        a.iter().zip(b).map(|(x, y)| x * y).sum()
    }
}
pub mod doctor;
pub mod exact;
pub mod fetch;
pub mod fsops;
pub mod geometry;
pub mod hamming;
pub mod heif;
pub mod help;
pub mod interrupt;
pub mod journal;
pub mod keeper;
pub mod kind;
pub mod menu;
pub mod near;
pub mod pdq;
pub mod perceptual;
pub mod preview;
pub mod quant;
pub mod raw;
pub mod recent;
pub mod recycle;
pub mod render;
pub mod resample;
pub mod session;
pub mod skip;
pub mod theme;
pub mod tools;
pub mod util;
pub mod video;
pub mod walk;
pub mod workspace;

/// Name of the directory `milk` moves duplicates into, created under the root.
pub const MILKED_DIR: &str = "_milked";

/// What this binary is: `0.2.0 · 9720ec7`, the commit it was built from
/// after the version (`+` when its sources differed from that commit), or
/// the version alone when it was built outside a clone.
pub fn build_id() -> String {
    match option_env!("DEDUPE_COMMIT") {
        Some(c) => format!("{} · {c}", env!("CARGO_PKG_VERSION")),
        None => env!("CARGO_PKG_VERSION").to_string(),
    }
}

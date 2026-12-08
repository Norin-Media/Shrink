use crate::encoder::{encode, Quality, Tools};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::{path::PathBuf, sync::atomic::AtomicBool};

pub const NAME: &str = "shrink";
pub const ROUTE: &str = "/v1/compressions";

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Video inside the selected workspace. Relative paths start at its root.
    pub input: PathBuf,
    /// Existing destination folder. Defaults to the input file's folder.
    pub output_dir: Option<PathBuf>,
    /// Balanced (1080p) by default, or low (720p).
    #[serde(default)]
    pub quality: Quality,
}
pub struct Processor(Tools);
impl Processor {
    pub fn new() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        Ok(Self(Tools::for_automation(&exe)?))
    }
    pub fn run(
        &self,
        req: Request,
        cancel: &AtomicBool,
        progress: impl Fn(Option<u8>) + Sync,
    ) -> Result<Value, String> {
        let result = encode(
            &self.0,
            &req.input,
            req.output_dir.as_deref(),
            req.quality,
            cancel,
            |p| progress(p.percent),
        )?;
        serde_json::to_value(result).map_err(|e| e.to_string())
    }
}

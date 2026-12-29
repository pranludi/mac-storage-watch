//! No transport is enabled in Phase 1.
pub trait Transport {
    type Error;
    fn enqueue(&self, summary: &Summary) -> Result<(), Self::Error>;
}
pub struct Summary {
    pub schema_version: u32,
    pub device_id: String,
    pub scan_id: String,
    pub allocated: Option<u64>,
    pub errors: u64,
}

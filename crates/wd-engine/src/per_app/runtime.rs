#[cfg(any(windows, test))]
pub(crate) struct ReviewedApps {
    pub(crate) direct: Vec<String>,
    pub(crate) protected: Vec<String>,
}

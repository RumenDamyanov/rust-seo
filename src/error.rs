/// Errors returned while building SEO output.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// A required text field was empty.
    #[error("{0} is required")]
    Required(&'static str),

    /// The value is not an absolute `http` or `https` URL.
    #[error("{context} is not an absolute http(s) URL: {value}")]
    InvalidUrl {
        /// Which field failed.
        context: &'static str,
        /// The rejected value.
        value: String,
    },
}

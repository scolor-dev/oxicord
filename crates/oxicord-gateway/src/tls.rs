//! The rustls crypto provider (aws-lc-rs, with the `aws-lc-rs` feature).

/// Installs aws-lc-rs as the process default (with the `aws-lc-rs` feature), unless a provider
/// is installed already (by the app or another crate). Returns whether a process default is
/// installed afterwards.
///
/// The process default is set once: whoever installs first wins (an app that installs its own
/// beforehand keeps it). Without the feature, nothing is installed here, and the app must
/// install a provider (such as ring) beforehand.
pub(crate) fn install_crypto_provider() -> bool {
    #[cfg(feature = "aws-lc-rs")]
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        // Losing a race to another installer is fine: some provider is installed either way
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    }
    rustls::crypto::CryptoProvider::get_default().is_some()
}

#[cfg(all(test, feature = "aws-lc-rs"))]
mod tests {
    /// A provider is installed without relying on other crates. Without one, connecting panics.
    #[test]
    fn installs_a_crypto_provider() {
        assert!(super::install_crypto_provider());
    }
}

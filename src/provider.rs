//! `MetalProvider`: a structural placeholder for an Apple Metal execution
//! Provider, deliberately not a real device-discovery skeleton the way
//! `providers/rocm`'s `RocmProvider` is for ROCm.
//!
//! # Current support profile
//!
//! Unlike CUDA or ROCm -- vendor GPU runtimes that *could* be installed
//! on any of Windows/Linux/macOS, so "the shared library is missing" is a
//! real, dynamically-loadable-and-testable absence -- Metal is an Apple
//! operating-system framework, not a redistributable driver library.
//! There is no `dlopen`-and-see-if-it-fails story for Metal on a non-
//! macOS host: the framework, its headers, and its Objective-C runtime
//! dependencies simply do not exist there at all. This crate has never
//! been developed, compiled, or run on macOS (no macOS environment or CI
//! runner exists anywhere in this repository's current tooling), so
//! writing `#[cfg(target_os = "macos")]`-gated real Metal FFI here would
//! be code this repository's own tooling could never even type-check,
//! let alone verify against real Apple Silicon hardware -- the one thing
//! this repository's development practice consistently avoids (every
//! other Provider/Kernel in this workspace is verified against something
//! real before being considered done).
//!
//! `MetalProvider::new()` therefore always constructs successfully and
//! reports [`ProviderHealth::Unavailable`] and zero Devices on every
//! platform. No Apple hardware qualification exists, so this crate advertises
//! no native compute profile. WGPU remains the available Apple GPU route
//! within its independently qualified scope.

use magnetar_core::provider_status::ProviderHealth;
use magnetar_provider_api::provider_api::{
    Provider, ProviderError, ProviderMetadata, ProviderRegistry,
};

const METAL_PROVIDER_NAME: &str = "metal";
const METAL_PROVIDER_VERSION: &str = env!("CARGO_PKG_VERSION");
const METAL_PROVIDER_VENDOR: &str = "Apple";

pub fn metal_provider_metadata() -> ProviderMetadata {
    ProviderMetadata::new(
        METAL_PROVIDER_NAME,
        METAL_PROVIDER_VERSION,
        METAL_PROVIDER_VENDOR,
        "Experimental Apple Metal Provider; currently unavailable with no \
         hardware-qualified native compute profile (see this crate's README)",
    )
}

/// The Metal Provider itself. It remains unavailable until a native profile
/// passes real Apple hardware qualification.
pub struct MetalProvider {
    metadata: ProviderMetadata,
}

impl MetalProvider {
    pub fn new() -> Self {
        Self {
            metadata: metal_provider_metadata(),
        }
    }

    /// False until a qualified native profile is implemented and enabled.
    pub fn is_available(&self) -> bool {
        false
    }
}

impl Default for MetalProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl Provider for MetalProvider {
    fn metadata(&self) -> ProviderMetadata {
        self.metadata.clone()
    }

    fn register(&self, _registry: &mut ProviderRegistry) -> Result<(), ProviderError> {
        Ok(())
    }

    fn health(&self) -> ProviderHealth {
        ProviderHealth::Unavailable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remains_unavailable_without_a_qualified_profile() {
        let provider = MetalProvider::new();
        assert!(!provider.is_available());
        assert_eq!(provider.health(), ProviderHealth::Unavailable);
        assert!(provider.devices().is_empty());
        assert!(provider.execution_api().is_none());
        assert!(provider.kernel_advertisements().is_empty());
    }

    #[test]
    fn reports_no_native_compute_profile_in_metadata() {
        let provider = MetalProvider::new();
        assert!(
            provider
                .metadata()
                .description
                .contains("no hardware-qualified native compute profile")
        );
        assert!(!provider.is_available());
    }

    #[test]
    fn metadata_is_well_formed() {
        let provider = MetalProvider::new();
        let metadata = provider.metadata();
        assert_eq!(metadata.name, METAL_PROVIDER_NAME);
        assert_eq!(metadata.vendor, METAL_PROVIDER_VENDOR);
        assert!(!metadata.description.is_empty());
    }
}

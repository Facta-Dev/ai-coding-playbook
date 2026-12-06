//! The policy loader — the layered reader.
//!
//! The precedence is strongest first:
//!
//! ```text
//! managed policy (locks keys) > environment > user > defaults
//! ```
//!
//! The loader returns the effective settings with their provenance, so
//! the app can say "your administrator set this" rather than "this is
//! disabled".

use contracts::{EffectivePolicy, ManagedPolicy, PartialPolicyLayer, PolicySource, resolve_policy};

/// Where one layer of the policy came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerSource {
    /// The shipped defaults.
    Defaults,
    /// The user's own configuration file.
    UserConfig,
    /// The environment.
    Env,
    /// The operator's managed policy.
    Managed,
}

/// The layers the loader reads.
#[derive(Debug, Clone, Default)]
pub struct PolicyLayers {
    /// The shipped defaults.
    pub defaults: PartialPolicyLayer,
    /// The user's configuration.
    pub user: PartialPolicyLayer,
    /// The environment overrides.
    pub env: PartialPolicyLayer,
    /// The operator's managed policy.
    pub managed: ManagedPolicy,
}

/// The loader.
#[derive(Debug, Clone, Default)]
pub struct PolicyLoader {
    layers: PolicyLayers,
}

impl PolicyLoader {
    /// A loader over the given layers.
    #[must_use]
    pub fn new(layers: PolicyLayers) -> Self {
        Self { layers }
    }

    /// The layers the loader reads.
    #[must_use]
    pub fn layers(&self) -> &PolicyLayers {
        &self.layers
    }

    /// Resolve the layers into the effective policy.
    #[must_use]
    pub fn resolve(&self) -> EffectivePolicy {
        resolve_policy(
            &self.layers.defaults,
            &self.layers.user,
            &self.layers.env,
            self.layers.managed.layer(),
        )
    }

    /// The source of the API base URL, for the diagnostics bundle.
    ///
    /// The loader reports the provenance of every setting it resolves,
    /// so the app can say WHO set a value, not just what it is.
    #[must_use]
    pub fn source_of_api_base_url(&self) -> PolicySource {
        let layer = &self.layers;
        if layer.managed.layer().api_base_url.is_some() {
            PolicySource::ManagedPolicy
        } else if layer.env.api_base_url.is_some() {
            PolicySource::EnvOverride
        } else if layer.user.api_base_url.is_some() {
            PolicySource::UserConfig
        } else {
            PolicySource::Default
        }
    }

    /// The layer a source names, for the diagnostics bundle.
    #[must_use]
    pub fn layer_of(source: PolicySource) -> LayerSource {
        match source {
            PolicySource::ManagedPolicy => LayerSource::Managed,
            PolicySource::EnvOverride => LayerSource::Env,
            PolicySource::UserConfig => LayerSource::UserConfig,
            PolicySource::Default => LayerSource::Defaults,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{LayerSource, PolicyLayers, PolicyLoader};
    use contracts::{ManagedPolicy, PartialPolicyLayer, PolicySource};

    fn layer(url: &str) -> PartialPolicyLayer {
        PartialPolicyLayer {
            api_base_url: Some(url.to_string()),
            ..PartialPolicyLayer::default()
        }
    }

    #[test]
    fn the_managed_policy_wins() {
        let loader = PolicyLoader::new(PolicyLayers {
            defaults: PartialPolicyLayer::default(),
            user: layer("https://user.example.com"),
            env: layer("https://env.example.com"),
            managed: ManagedPolicy {
                settings: layer("https://managed.example.com"),
                locked_keys: Vec::new(),
            },
        });
        let policy = loader.resolve();
        assert_eq!(policy.api_base_url.value, "https://managed.example.com");
        assert_eq!(policy.api_base_url.source, PolicySource::ManagedPolicy);
        assert!(policy.api_base_url.locked);
    }

    #[test]
    fn the_environment_beats_the_user_layer() {
        let loader = PolicyLoader::new(PolicyLayers {
            user: layer("https://user.example.com"),
            env: layer("https://env.example.com"),
            ..PolicyLayers::default()
        });
        let policy = loader.resolve();
        assert_eq!(policy.api_base_url.value, "https://env.example.com");
        assert_eq!(policy.api_base_url.source, PolicySource::EnvOverride);
    }

    #[test]
    fn the_provenance_names_the_layer() {
        let loader = PolicyLoader::new(PolicyLayers {
            user: layer("https://user.example.com"),
            ..PolicyLayers::default()
        });
        assert_eq!(loader.source_of_api_base_url(), PolicySource::UserConfig);
        assert_eq!(
            PolicyLoader::layer_of(PolicySource::UserConfig),
            LayerSource::UserConfig
        );
    }
}

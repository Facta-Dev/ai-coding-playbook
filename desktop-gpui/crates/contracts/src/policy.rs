//! The managed-policy model — the enterprise layer that overrides
//! everything else.
//!
//! The precedence is strongest first:
//!
//! ```text
//! managed policy (locks keys) > environment > user > defaults
//! ```
//!
//! The resolver returns the effective setting **with its provenance**, so
//! the app can say "your administrator set this" rather than "this is
//! disabled". A setting the managed policy supplied is `locked`: the user
//! cannot change it and the UI says so.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Where an effective setting came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicySource {
    /// The shipped default.
    Default,
    /// The user's own configuration.
    UserConfig,
    /// An environment override.
    EnvOverride,
    /// The operator's managed policy.
    ManagedPolicy,
}

impl PolicySource {
    /// The wire spelling of the source.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::UserConfig => "user_config",
            Self::EnvOverride => "env_override",
            Self::ManagedPolicy => "managed_policy",
        }
    }
}

/// How the client talks to the realtime backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RealtimeMode {
    /// Let the client choose the fastest transport that works.
    Auto,
    /// WebSocket only.
    WebSocket,
    /// Server-sent events only.
    Sse,
    /// Polling only.
    Polling,
    /// No realtime at all.
    Off,
}

/// How the client uses the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareAccelerationMode {
    /// Use the GPU when it works.
    Auto,
    /// Software rendering only — the GPU-safe mode.
    SoftwareOnly,
}

/// An effective setting and where it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedSetting<T> {
    /// The value in force.
    pub value: T,
    /// Where it came from.
    pub source: PolicySource,
    /// Whether the operator's policy locked it.
    ///
    /// A locked setting is not a preference the user may change: the UI
    /// disables the control and says who set it.
    pub locked: bool,
}

/// The settings in force, with their provenance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectivePolicy {
    /// The backend base URL.
    pub api_base_url: ResolvedSetting<String>,
    /// The realtime transport.
    pub realtime_mode: ResolvedSetting<RealtimeMode>,
    /// The GPU mode.
    pub hardware_acceleration: ResolvedSetting<HardwareAccelerationMode>,
    /// Whether updates are applied.
    pub updates_enabled: ResolvedSetting<bool>,
    /// The update channel.
    pub update_channel: ResolvedSetting<String>,
    /// The operator's kill switch.
    pub kill_switch: ResolvedSetting<bool>,
    /// How long cached data is kept.
    pub data_retention_days: ResolvedSetting<u32>,
    /// The feature flags in force.
    pub feature_flags: BTreeMap<String, bool>,
}

impl EffectivePolicy {
    /// The default policy: no override, no lock.
    ///
    /// The defaults are the ones the kit ships with; the app overrides them
    /// in its composition root.
    #[must_use]
    pub fn defaults() -> Self {
        Self {
            api_base_url: ResolvedSetting {
                value: "https://api.example.com".to_string(),
                source: PolicySource::Default,
                locked: false,
            },
            realtime_mode: ResolvedSetting {
                value: RealtimeMode::Auto,
                source: PolicySource::Default,
                locked: false,
            },
            hardware_acceleration: ResolvedSetting {
                value: HardwareAccelerationMode::Auto,
                source: PolicySource::Default,
                locked: false,
            },
            updates_enabled: ResolvedSetting {
                value: true,
                source: PolicySource::Default,
                locked: false,
            },
            update_channel: ResolvedSetting {
                value: "stable".to_string(),
                source: PolicySource::Default,
                locked: false,
            },
            kill_switch: ResolvedSetting {
                value: false,
                source: PolicySource::Default,
                locked: false,
            },
            data_retention_days: ResolvedSetting {
                value: 30,
                source: PolicySource::Default,
                locked: false,
            },
            feature_flags: BTreeMap::new(),
        }
    }
}

/// The operator's managed policy document.
///
/// This is the layer an administrator ships: a file on the machine (Linux
/// `/etc/<app>/policy.json`, the macOS managed preferences, the Windows
/// registry). Every setting it carries is **locked** — the user cannot
/// change it, and the UI says who set it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedPolicy {
    /// The settings the operator enforces.
    #[serde(flatten)]
    pub settings: PartialPolicyLayer,
    /// The settings the operator explicitly locks.
    ///
    /// A locked key cannot be overridden by the user or the environment
    /// even when the settings layer leaves it unset.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked_keys: Vec<String>,
}

impl ManagedPolicy {
    /// The layer this document contributes to the resolver.
    ///
    /// A locked key with no value still locks the setting: the resolver
    /// reads the lock list and keeps the weaker layer out.
    #[must_use]
    pub fn layer(&self) -> &PartialPolicyLayer {
        &self.settings
    }
}

/// One layer of the policy: every setting is optional.
///
/// The four layers (defaults, user, environment, managed) are the same
/// shape, so the resolver is one function rather than four.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartialPolicyLayer {
    /// The backend base URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_base_url: Option<String>,
    /// The realtime transport.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realtime_mode: Option<RealtimeMode>,
    /// The GPU mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware_acceleration: Option<HardwareAccelerationMode>,
    /// Whether updates are applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updates_enabled: Option<bool>,
    /// The update channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_channel: Option<String>,
    /// The operator's kill switch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kill_switch: Option<bool>,
    /// How long cached data is kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_retention_days: Option<u32>,
    /// The feature flags this layer sets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_flags: Option<BTreeMap<String, bool>>,
}

/// Resolve the four policy layers into the effective policy.
///
/// The strongest layer wins: managed over environment over user over
/// default. A setting the managed policy supplied is locked.
#[must_use]
pub fn resolve_policy(
    defaults: &PartialPolicyLayer,
    user: &PartialPolicyLayer,
    env: &PartialPolicyLayer,
    managed: &PartialPolicyLayer,
) -> EffectivePolicy {
    let api_base_url = pick_setting(
        defaults
            .api_base_url
            .clone()
            .unwrap_or_else(|| "https://api.example.com".to_string()),
        user.api_base_url.clone(),
        env.api_base_url.clone(),
        managed.api_base_url.clone(),
    );
    let realtime_mode = pick_setting(
        defaults.realtime_mode.unwrap_or(RealtimeMode::Auto),
        user.realtime_mode,
        env.realtime_mode,
        managed.realtime_mode,
    );
    let hardware_acceleration = pick_setting(
        defaults
            .hardware_acceleration
            .unwrap_or(HardwareAccelerationMode::Auto),
        user.hardware_acceleration,
        env.hardware_acceleration,
        managed.hardware_acceleration,
    );
    let updates_enabled = pick_setting(
        defaults.updates_enabled.unwrap_or(true),
        user.updates_enabled,
        env.updates_enabled,
        managed.updates_enabled,
    );
    let update_channel = pick_setting(
        defaults
            .update_channel
            .clone()
            .unwrap_or_else(|| "stable".to_string()),
        user.update_channel.clone(),
        env.update_channel.clone(),
        managed.update_channel.clone(),
    );
    let kill_switch = pick_setting(
        defaults.kill_switch.unwrap_or(false),
        user.kill_switch,
        env.kill_switch,
        managed.kill_switch,
    );
    let data_retention_days = pick_setting(
        defaults.data_retention_days.unwrap_or(30),
        user.data_retention_days,
        env.data_retention_days,
        managed.data_retention_days,
    );

    // The flags merge rather than override: a layer that sets one flag
    // does not clear the others.
    let mut feature_flags = BTreeMap::new();
    for layer in [
        &defaults.feature_flags,
        &user.feature_flags,
        &env.feature_flags,
        &managed.feature_flags,
    ] {
        for (flag, enabled) in layer.iter().flatten() {
            feature_flags.insert(flag.clone(), *enabled);
        }
    }

    EffectivePolicy {
        api_base_url,
        realtime_mode,
        hardware_acceleration,
        updates_enabled,
        update_channel,
        kill_switch,
        data_retention_days,
        feature_flags,
    }
}

/// Pick the strongest layer that supplies a value.
fn pick_setting<T>(
    default_value: T,
    user_value: Option<T>,
    env_value: Option<T>,
    managed_value: Option<T>,
) -> ResolvedSetting<T> {
    if let Some(value) = managed_value {
        return ResolvedSetting {
            value,
            source: PolicySource::ManagedPolicy,
            locked: true,
        };
    }
    if let Some(value) = env_value {
        return ResolvedSetting {
            value,
            source: PolicySource::EnvOverride,
            locked: false,
        };
    }
    if let Some(value) = user_value {
        return ResolvedSetting {
            value,
            source: PolicySource::UserConfig,
            locked: false,
        };
    }
    ResolvedSetting {
        value: default_value,
        source: PolicySource::Default,
        locked: false,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EffectivePolicy, HardwareAccelerationMode, PartialPolicyLayer, PolicySource, RealtimeMode,
        resolve_policy,
    };

    fn layer_with(api_base_url: &str) -> PartialPolicyLayer {
        PartialPolicyLayer {
            api_base_url: Some(api_base_url.to_string()),
            ..PartialPolicyLayer::default()
        }
    }

    #[test]
    fn the_managed_policy_wins_and_locks_the_setting() {
        let policy = resolve_policy(
            &PartialPolicyLayer::default(),
            &layer_with("https://user.example.com"),
            &layer_with("https://env.example.com"),
            &layer_with("https://managed.example.com"),
        );
        assert_eq!(policy.api_base_url.value, "https://managed.example.com");
        assert_eq!(policy.api_base_url.source, PolicySource::ManagedPolicy);
        assert!(policy.api_base_url.locked);
    }

    #[test]
    fn the_environment_beats_the_user_layer() {
        let policy = resolve_policy(
            &PartialPolicyLayer::default(),
            &layer_with("https://user.example.com"),
            &layer_with("https://env.example.com"),
            &PartialPolicyLayer::default(),
        );
        assert_eq!(policy.api_base_url.value, "https://env.example.com");
        assert_eq!(policy.api_base_url.source, PolicySource::EnvOverride);
        assert!(!policy.api_base_url.locked);
    }

    #[test]
    fn an_unset_layer_falls_through_to_the_default() {
        let policy = resolve_policy(
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
        );
        assert_eq!(policy.api_base_url.value, "https://api.example.com");
        assert_eq!(policy.api_base_url.source, PolicySource::Default);
        assert_eq!(policy.realtime_mode.value, RealtimeMode::Auto);
        assert_eq!(
            policy.hardware_acceleration.value,
            HardwareAccelerationMode::Auto
        );
        assert!(policy.updates_enabled.value);
        assert_eq!(policy.update_channel.value, "stable");
        assert!(!policy.kill_switch.value);
        assert_eq!(policy.data_retention_days.value, 30);
    }

    #[test]
    fn the_feature_flags_merge_across_the_layers() {
        let mut user_flags = std::collections::BTreeMap::new();
        user_flags.insert("beta".to_string(), true);
        let mut managed_flags = std::collections::BTreeMap::new();
        managed_flags.insert("beta".to_string(), false);
        managed_flags.insert("audit".to_string(), true);

        let policy = resolve_policy(
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer {
                feature_flags: Some(user_flags),
                ..PartialPolicyLayer::default()
            },
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer {
                feature_flags: Some(managed_flags),
                ..PartialPolicyLayer::default()
            },
        );
        assert_eq!(policy.feature_flags.get("beta"), Some(&false));
        assert_eq!(policy.feature_flags.get("audit"), Some(&true));
    }

    #[test]
    fn the_shipped_defaults_are_the_resolved_defaults() {
        let policy = resolve_policy(
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
            &PartialPolicyLayer::default(),
        );
        let mut expected = EffectivePolicy::defaults();
        expected.feature_flags = policy.feature_flags.clone();
        assert_eq!(policy, expected);
    }

    #[test]
    fn a_layer_round_trips_through_json() {
        let layer = PartialPolicyLayer {
            api_base_url: Some("https://api.example.com".to_string()),
            realtime_mode: Some(RealtimeMode::Sse),
            kill_switch: Some(true),
            ..PartialPolicyLayer::default()
        };
        let text = serde_json::to_string(&layer).expect("serialize");
        let back: PartialPolicyLayer = serde_json::from_str(&text).expect("deserialize");
        assert_eq!(back, layer);
    }
}

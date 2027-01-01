//! The composition root.
//!
//! The decisions that are taken once, before the first window opens: the
//! effective policy, whether the app may use the GPU, and the bridge
//! between the tokio services and the GPUI foreground thread
//! (`PLAYBOOK_DESKTOP_GPUI.md` §4.2).
//!
//! The bridge is bounded and cancellable on purpose. A service that
//! produces faster than the UI consumes must push back instead of growing
//! a queue in memory, and an in-flight request must not mutate the state
//! after the user navigated away.

use contracts::{EffectivePolicy, HardwareAccelerationMode, RealtimeEnvelope};
use services::{PolicyLayers, PolicyLoader};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

/// The capacity of the service-to-UI channel.
pub(crate) const EVENT_CHANNEL_CAPACITY: usize = 64;

/// How the app may use the GPU.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GpuMode {
    /// Use the GPU when it works.
    Auto,
    /// Software rendering only — the GPU-safe mode.
    Software,
}

/// The boot state of the application.
#[derive(Debug)]
pub(crate) struct Bootstrap {
    policy: EffectivePolicy,
    gpu_mode: GpuMode,
    /// The service side of the bridge.
    ///
    /// The shell keeps it alive, so the channel stays open while the app
    /// runs; a background service clones it when it produces events.
    _events_tx: mpsc::Sender<RealtimeEnvelope>,
    /// The UI side of the bridge. Taken once, by the shell.
    events_rx: Option<mpsc::Receiver<RealtimeEnvelope>>,
    cancel: CancellationToken,
}

impl Bootstrap {
    /// Builds the boot state from the policy layers and the CLI flag.
    ///
    /// `disable_gpu` is the `--disable-gpu` flag: a box with no working
    /// Vulkan device links the binary and panics at runtime, so the
    /// software path has to be reachable without a display.
    pub(crate) fn new(layers: PolicyLayers, disable_gpu: bool) -> Self {
        let policy = PolicyLoader::new(layers).resolve();
        let gpu_mode = if disable_gpu
            || policy.hardware_acceleration.value == HardwareAccelerationMode::SoftwareOnly
        {
            GpuMode::Software
        } else {
            GpuMode::Auto
        };
        let (events_tx, events_rx) = mpsc::channel(EVENT_CHANNEL_CAPACITY);
        Self {
            policy,
            gpu_mode,
            _events_tx: events_tx,
            events_rx: Some(events_rx),
            cancel: CancellationToken::new(),
        }
    }

    /// The effective policy, with the provenance of every setting.
    pub(crate) fn policy(&self) -> &EffectivePolicy {
        &self.policy
    }

    /// How the app may use the GPU.
    pub(crate) fn gpu_mode(&self) -> GpuMode {
        self.gpu_mode
    }

    /// The token every background task carries.
    ///
    /// Cancelling it stops the in-flight work; the clone cancels them
    /// all, because they share one token.
    pub(crate) fn cancel_token(&self) -> CancellationToken {
        self.cancel.clone()
    }

    /// The UI side of the bridge. The shell takes it once.
    pub(crate) fn take_events(&mut self) -> mpsc::Receiver<RealtimeEnvelope> {
        self.events_rx
            .take()
            .expect("the event bridge is taken exactly once")
    }
}

#[cfg(test)]
mod tests {
    use super::{Bootstrap, GpuMode};
    use contracts::{HardwareAccelerationMode, ManagedPolicy, PartialPolicyLayer};
    use services::PolicyLayers;

    fn managed_hardware(mode: HardwareAccelerationMode) -> PolicyLayers {
        PolicyLayers {
            managed: ManagedPolicy {
                settings: PartialPolicyLayer {
                    hardware_acceleration: Some(mode),
                    ..PartialPolicyLayer::default()
                },
                locked_keys: vec![],
            },
            ..PolicyLayers::default()
        }
    }

    #[test]
    fn the_default_policy_leaves_the_gpu_on_auto() {
        let bootstrap = Bootstrap::new(PolicyLayers::default(), false);
        assert_eq!(bootstrap.gpu_mode(), GpuMode::Auto);
    }

    #[test]
    fn the_flag_forces_the_software_renderer() {
        let bootstrap = Bootstrap::new(PolicyLayers::default(), true);
        assert_eq!(bootstrap.gpu_mode(), GpuMode::Software);
    }

    #[test]
    fn a_managed_policy_forces_the_software_renderer() {
        let bootstrap = Bootstrap::new(
            managed_hardware(HardwareAccelerationMode::SoftwareOnly),
            false,
        );
        assert_eq!(bootstrap.gpu_mode(), GpuMode::Software);
    }

    #[test]
    fn cancelling_the_token_stops_the_background_work() {
        let bootstrap = Bootstrap::new(PolicyLayers::default(), false);
        let token = bootstrap.cancel_token();
        assert!(!token.is_cancelled());
        token.cancel();
        assert!(token.is_cancelled());
    }
}

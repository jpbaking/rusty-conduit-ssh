//! Unit-test fixtures: the engine's `test-support` helpers plus the ssh-only direct dialer.

use std::sync::Arc;

use crate::net::{DirectDialer, UpstreamDialer};

pub(crate) use rusty_conduit_engine::test_support::*;

/// Dialer for isolated tests: connects directly, without a tunnel.
pub fn direct_dialer() -> Arc<dyn UpstreamDialer> {
    Arc::new(DirectDialer::new())
}

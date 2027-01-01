//! How much may be on its way at once (RFC 9002 section 7 and Appendix B): the
//! window of NewReno, which grows while packets arrive and is halved when some
//! are lost.
//!
//! Never absorbs which packets are lost; `recovery` tells it.

/// NewReno for one path. Sizes are in bytes of UDP payload, times in
/// microseconds from any fixed start.
#[derive(Clone, Debug)]
pub struct Congestion {
    max_datagram: u64,
    window: u64,
    /// Below it the window doubles in each round trip (slow start).
    threshold: u64,
    in_flight: u64,
    /// When the window was last cut. What was sent up to then says nothing new.
    cut_at: Option<u64>,
    /// Bytes acknowledged since the window last grew, outside slow start.
    credit: u64,
    /// One packet may go over the window after a cut (section 7.3.2).
    may_exceed: bool,
    app_limited: bool,
}

impl Congestion {
    /// `max_datagram` is the largest UDP payload sent on this path. It counts as
    /// at least 1200 bytes, the least that QUIC works with.
    pub fn new(max_datagram: u64) -> Congestion {
        let max_datagram = max_datagram.max(1200);
        Congestion {
            max_datagram,
            // Section 7.2.
            window: (10 * max_datagram).min(14_720.max(2 * max_datagram)),
            threshold: u64::MAX,
            in_flight: 0,
            cut_at: None,
            credit: 0,
            may_exceed: false,
            app_limited: false,
        }
    }

    /// The most bytes that may be in flight.
    pub fn window(&self) -> u64 {
        self.window
    }

    /// The bytes that were sent and are neither acknowledged nor lost.
    pub fn in_flight(&self) -> u64 {
        self.in_flight
    }

    /// Whether a packet of `size` bytes may go now. Don't ask for a packet with
    /// only ACK frames or for a probe: neither may be held back.
    pub fn may_send(&self, size: u64) -> bool {
        self.may_exceed || self.in_flight.saturating_add(size) <= self.window
    }

    /// Tell whether sending stopped for want of data or of the peer's flow
    /// control, not because of the window. The window then doesn't grow, since
    /// nothing has tried it (section 7.8). Waiting for the pacer isn't this.
    pub fn set_app_limited(&mut self, limited: bool) {
        self.app_limited = limited;
    }

    fn min_window(&self) -> u64 {
        2 * self.max_datagram
    }

    /// Whether what was sent at `sent` was sent before the last cut.
    fn is_before_cut(&self, sent: u64) -> bool {
        self.cut_at.is_some_and(|cut| sent <= cut)
    }

    pub(super) fn on_sent(&mut self, size: u64) {
        self.in_flight = self.in_flight.saturating_add(size);
        self.may_exceed = false;
    }

    /// Takes out of flight what was lost or can no longer be acknowledged.
    pub(super) fn forget(&mut self, size: u64) {
        self.in_flight = self.in_flight.saturating_sub(size);
    }

    pub(super) fn on_acked(&mut self, size: u64, sent: u64) {
        self.forget(size);
        if self.app_limited || self.is_before_cut(sent) {
            return;
        }
        if self.window < self.threshold {
            self.window = self.window.saturating_add(size);
            return;
        }
        // One datagram for each window that is acknowledged. Counted in bytes,
        // so that no division rounds the growth of a large window down to 0.
        self.credit = self.credit.saturating_add(size);
        if self.credit >= self.window {
            self.credit -= self.window;
            self.window = self.window.saturating_add(self.max_datagram);
        }
    }

    /// A packet sent at `sent` was lost, or came with a mark of congestion. The
    /// window is cut at most once for what was sent before the cut.
    pub(super) fn on_congestion(&mut self, sent: u64, now: u64) {
        if self.is_before_cut(sent) {
            return;
        }
        self.cut_at = Some(now);
        self.threshold = self.window / 2;
        self.window = self.threshold.max(self.min_window());
        self.credit = 0;
        self.may_exceed = true;
    }

    /// Nothing came through for a long time: starts again from the smallest
    /// window, in slow start (section 7.6.2).
    pub(super) fn on_persistent(&mut self) {
        self.window = self.min_window();
        self.cut_at = None;
        self.credit = 0;
    }
}

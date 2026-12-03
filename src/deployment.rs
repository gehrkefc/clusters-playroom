/// Runtime state for the World 2 Deployment crate.
/// The player fills three bays. Once the crate is full, the middle Pod is
/// deleted and the ReplicaSet puts it back. Slotted Pods stay slotted across death.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeployPhase {
    Filling,
    Sealing,
    Draining,
    Healed,
}

#[derive(Clone, Debug)]
pub struct DeploymentCrate {
    pub filled: [bool; 3],
    pub v2: [bool; 3],
    pub phase: DeployPhase,
    pub timer: f64,
    pub bolt_pending: bool,
    /// After a death, hold the heal beat until Geeko is back at the crate.
    pub wait_near: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotResult {
    Rejected,
    Placed,
    Sealed,
}

pub struct DeployTick {
    pub spawn_bolt: bool,
    pub just_draining: bool,
    pub just_healed: bool,
}

const SEAL_SECS: f64 = 0.7;
const DRAIN_SECS: f64 = 1.25;
/// The surge waits after the middle bay drops, so Geeko can step off the pad.
const BOLT_ARM_SECS: f64 = 0.9;
/// The terminating bay shows red immediately, then hurts once this grace ends.
const BAY_GRACE_SECS: f64 = 0.45;

impl DeploymentCrate {
    pub fn new() -> Self {
        Self {
            filled: [false; 3],
            v2: [false; 3],
            phase: DeployPhase::Filling,
            timer: 0.0,
            bolt_pending: false,
            wait_near: false,
        }
    }

    pub fn count(&self) -> u8 {
        self.filled.iter().filter(|filled| **filled).count() as u8
    }

    pub fn can_carry(&self) -> bool {
        self.phase == DeployPhase::Filling
    }

    pub fn bay_is_hazard(&self, index: usize) -> bool {
        self.phase == DeployPhase::Draining
            && index == 1
            && (DRAIN_SECS - self.timer) >= BAY_GRACE_SECS
    }

    /// 0 at the start of the drain, 1 when the replacement Pod lands.
    /// The drone waits through the first quarter, then falls.
    pub fn drone_fall(&self) -> f64 {
        if self.phase != DeployPhase::Draining {
            return 0.0;
        }
        let progress = 1.0 - (self.timer / DRAIN_SECS).clamp(0.0, 1.0);
        if progress <= 0.25 {
            0.0
        } else {
            ((progress - 0.25) / 0.75).clamp(0.0, 1.0)
        }
    }

    pub fn try_slot(&mut self, index: usize) -> SlotResult {
        if self.phase != DeployPhase::Filling || index > 2 || self.filled[index] {
            return SlotResult::Rejected;
        }
        self.filled[index] = true;
        if self.count() == 3 {
            self.phase = DeployPhase::Sealing;
            self.timer = SEAL_SECS;
            SlotResult::Sealed
        } else {
            SlotResult::Placed
        }
    }

    pub fn tick_near(&mut self, dt: f64, player_near: bool) -> DeployTick {
        let mut ev = DeployTick {
            spawn_bolt: false,
            just_draining: false,
            just_healed: false,
        };
        if self.wait_near {
            if !player_near {
                return ev;
            }
            self.wait_near = false;
        }
        match self.phase {
            DeployPhase::Sealing => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.filled[1] = false;
                    self.phase = DeployPhase::Draining;
                    self.timer = DRAIN_SECS;
                    self.bolt_pending = true;
                    ev.just_draining = true;
                }
            }
            DeployPhase::Draining => {
                self.timer -= dt;
                let elapsed = DRAIN_SECS - self.timer;
                if self.bolt_pending && elapsed >= BOLT_ARM_SECS {
                    self.bolt_pending = false;
                    ev.spawn_bolt = true;
                }
                if self.timer <= 0.0 {
                    self.filled[1] = true;
                    self.phase = DeployPhase::Healed;
                    self.timer = 0.0;
                    ev.just_healed = true;
                }
            }
            DeployPhase::Filling | DeployPhase::Healed => {}
        }
        ev
    }

    /// Death mid-heal replays the beat. The player cannot carry a replacement in.
    pub fn replay_if_healing(&mut self) {
        match self.phase {
            DeployPhase::Sealing => {
                self.filled = [true, true, true];
                self.timer = SEAL_SECS;
                self.wait_near = true;
            }
            DeployPhase::Draining => {
                self.filled[1] = false;
                self.timer = DRAIN_SECS;
                self.bolt_pending = true;
                self.wait_near = true;
            }
            DeployPhase::Filling | DeployPhase::Healed => {}
        }
    }

    pub fn mark_v2(&mut self, index: usize) {
        if index < 3 {
            self.v2[index] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn third_pod_seals_then_self_heals_the_middle_bay() {
        let mut crate_ = DeploymentCrate::new();
        assert_eq!(crate_.try_slot(0), SlotResult::Placed);
        assert_eq!(crate_.try_slot(2), SlotResult::Placed);
        assert_eq!(crate_.count(), 2);
        assert_eq!(crate_.try_slot(1), SlotResult::Sealed);
        assert_eq!(crate_.phase, DeployPhase::Sealing);
        assert_eq!(crate_.count(), 3);
        assert!(!crate_.can_carry());

        let entered = crate_.tick_near(0.7, true);
        assert!(entered.just_draining);
        assert_eq!(crate_.phase, DeployPhase::Draining);
        assert!(!crate_.filled[1]);
        assert!(crate_.filled[0] && crate_.filled[2]);
        assert_eq!(crate_.count(), 2);
        assert_eq!(crate_.try_slot(1), SlotResult::Rejected);
        assert!(!crate_.bay_is_hazard(1), "the bay is red before it hurts");

        let early = crate_.tick_near(0.4, true);
        assert!(
            !early.spawn_bolt,
            "the surge waits so Geeko can leave the pad"
        );
        assert!(!crate_.bay_is_hazard(1));
        let shot = crate_.tick_near(0.55, true);
        assert!(shot.spawn_bolt);
        assert!(crate_.bay_is_hazard(1));
        assert!(!crate_.tick_near(1.0 / 60.0, true).spawn_bolt);

        let landed = crate_.tick_near(1.25, true);
        assert!(landed.just_healed);
        assert_eq!(crate_.phase, DeployPhase::Healed);
        assert_eq!(crate_.count(), 3);
        assert!(crate_.filled[1]);
    }

    #[test]
    fn death_during_drain_replays_without_a_hand_carried_pod() {
        let mut crate_ = DeploymentCrate::new();
        crate_.try_slot(0);
        crate_.try_slot(1);
        crate_.try_slot(2);
        crate_.tick_near(0.7, true);
        assert_eq!(crate_.phase, DeployPhase::Draining);
        crate_.tick_near(0.4, true);
        crate_.replay_if_healing();
        assert_eq!(crate_.phase, DeployPhase::Draining);
        assert!((crate_.timer - 1.25).abs() < 1e-9);
        assert!(!crate_.filled[1]);
        assert!(crate_.filled[0] && crate_.filled[2]);
        assert_eq!(crate_.try_slot(1), SlotResult::Rejected);
        assert!(crate_.wait_near);
        assert!(!crate_.tick_near(0.5, false).spawn_bolt);
        assert!((crate_.timer - 1.25).abs() < 1e-9);
        assert!(!crate_.tick_near(0.0, true).spawn_bolt);
        assert!(crate_.tick_near(0.95, true).spawn_bolt);
    }

    #[test]
    fn drone_waits_then_falls_during_the_drain() {
        let mut crate_ = DeploymentCrate::new();
        crate_.try_slot(0);
        crate_.try_slot(1);
        crate_.try_slot(2);
        crate_.tick_near(0.7, true);
        assert_eq!(crate_.drone_fall(), 0.0);
        crate_.timer = 1.25 * 0.75;
        assert_eq!(crate_.drone_fall(), 0.0);
        crate_.timer = 1.25 * 0.5;
        let mid = crate_.drone_fall();
        assert!(mid > 0.3 && mid < 0.7, "fall was {mid}");
        crate_.timer = 0.0;
        assert!((crate_.drone_fall() - 1.0).abs() < 1e-9);
    }
}

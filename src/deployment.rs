/// Runtime state for the World 2 Deployment crate.
/// The player fills three bays. A full Deployment stays full. A later rollout
/// flips those Pods from app:v1 to app:v2 one at a time. Slotted Pods stay slotted across death.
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
    /// The app:v2 image is in the template slot.
    pub template_set: bool,
    /// The rollout button was pressed and Pods are still flipping.
    pub rolling: bool,
    /// How many docked Pods have flipped to app:v2.
    pub roll_index: u8,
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
            template_set: false,
            rolling: false,
            roll_index: 0,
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
                    self.phase = DeployPhase::Healed;
                    self.timer = 0.0;
                    ev.just_healed = true;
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

    /// Starts the one-at-a-time flip. The template must already be app:v2.
    pub fn start_rollout(&mut self) -> bool {
        if self.phase != DeployPhase::Healed
            || !self.template_set
            || self.rolling
            || self.roll_index > 0
        {
            return false;
        }
        self.rolling = true;
        self.timer = 0.7;
        true
    }

    /// Advances the rollout. Returns the new app:v2 count when a Pod flips.
    pub fn tick_rollout(&mut self, dt: f64) -> Option<u8> {
        if !self.rolling {
            return None;
        }
        self.timer -= dt;
        if self.timer > 0.0 {
            return None;
        }
        if (self.roll_index as usize) < 3 {
            self.mark_v2(self.roll_index as usize);
            self.roll_index += 1;
        }
        if self.roll_index >= 3 {
            self.rolling = false;
            return Some(3);
        }
        self.timer = 0.7;
        Some(self.roll_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn third_pod_seals_and_the_deployment_stays_full() {
        let mut crate_ = DeploymentCrate::new();
        assert_eq!(crate_.try_slot(0), SlotResult::Placed);
        assert_eq!(crate_.try_slot(2), SlotResult::Placed);
        assert_eq!(crate_.try_slot(1), SlotResult::Sealed);
        assert_eq!(crate_.phase, DeployPhase::Sealing);
        assert_eq!(crate_.count(), 3);

        let done = crate_.tick_near(0.7, true);
        assert!(done.just_healed);
        assert!(!done.just_draining);
        assert_eq!(crate_.phase, DeployPhase::Healed);
        assert!(crate_.filled.iter().all(|on| *on));
        assert!(!crate_.start_rollout(), "the template is not set yet");
        crate_.template_set = true;
        assert!(crate_.start_rollout());
        assert!(crate_.tick_rollout(0.69).is_none());
        assert_eq!(crate_.tick_rollout(0.02), Some(1));
        assert_eq!(crate_.tick_rollout(0.7), Some(2));
        assert_eq!(crate_.tick_rollout(0.7), Some(3));
        assert!(!crate_.rolling);
        assert!(crate_.v2.iter().all(|on| *on));
        assert_eq!(crate_.count(), 3);
    }

    #[test]
    fn death_during_seal_keeps_every_pod() {
        let mut crate_ = DeploymentCrate::new();
        crate_.try_slot(0);
        crate_.try_slot(1);
        crate_.try_slot(2);
        crate_.tick_near(0.2, true);
        crate_.replay_if_healing();
        assert_eq!(crate_.phase, DeployPhase::Sealing);
        assert!(crate_.filled.iter().all(|on| *on));
        assert!(crate_.wait_near);
        assert!(!crate_.tick_near(0.7, false).just_healed);
        assert!(crate_.tick_near(0.7, true).just_healed);
        assert_eq!(crate_.count(), 3);
    }
}

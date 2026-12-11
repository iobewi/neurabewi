//! Tests de `hw-hr8833` (API publique uniquement).

use std::cell::Cell;
use std::rc::Rc;

use embedded_hal::pwm::{ErrorType, SetDutyCycle};
use embedded_hal_mock::eh1::digital::{Mock as Pin, State, Transaction as T};
use hw_hr8833::*;

#[test]
fn coast_forward_reverse_coast_sequence() {
    let in1 = Pin::new(&[
        T::set(State::Low),  // new
        T::set(State::High), // Forward
        T::set(State::Low),  // Reverse : IN1 descend d'abord
        T::set(State::Low),  // release → Coast
    ]);
    let in2 = Pin::new(&[
        T::set(State::Low),  // new
        T::set(State::Low),  // Forward
        T::set(State::High), // Reverse : IN2 monte ensuite
        T::set(State::Low),  // release → Coast
    ]);
    let mut b = HBridge::new(in1, in2).unwrap();
    b.set(Drive::Forward).unwrap();
    b.set(Drive::Reverse).unwrap();
    assert_eq!(b.state(), Some(Drive::Reverse));
    let (mut a, mut c) = b.release().unwrap();
    a.done();
    c.done();
}

#[test]
fn release_coasts() {
    let in1 = Pin::new(&[T::set(State::Low), T::set(State::High), T::set(State::Low)]);
    let in2 = Pin::new(&[T::set(State::Low), T::set(State::High), T::set(State::Low)]);
    let mut b = HBridge::new(in1, in2).unwrap();
    b.set(Drive::Brake).unwrap();
    let (mut a, mut c) = b.release().unwrap();
    a.done();
    c.done();
}

#[test]
fn pwm_duty_tables() {
    let d = Duty(0x4000);
    let pwm = |direction, decay| Excitation::Pwm {
        direction,
        decay,
        duty: d,
    };
    assert_eq!(
        pwm(Direction::Forward, Decay::Fast).duties(),
        (d, Duty::ZERO)
    );
    assert_eq!(
        pwm(Direction::Forward, Decay::Slow).duties(),
        (Duty::FULL, Duty(0xBFFF))
    );
    assert_eq!(
        pwm(Direction::Reverse, Decay::Fast).duties(),
        (Duty::ZERO, d)
    );
    assert_eq!(
        pwm(Direction::Reverse, Decay::Slow).duties(),
        (Duty(0xBFFF), Duty::FULL)
    );
    assert_eq!(Excitation::Brake.duties(), (Duty::FULL, Duty::FULL));
}

/// Canal PWM factice : le test garde une copie partagée du dernier rapport
/// cyclique écrit et du nombre d'écritures.
#[derive(Clone, Default)]
struct FakePwm {
    duty: Rc<Cell<u16>>,
    writes: Rc<Cell<u32>>,
}
impl ErrorType for FakePwm {
    type Error = core::convert::Infallible;
}
impl SetDutyCycle for FakePwm {
    fn max_duty_cycle(&self) -> u16 {
        1000
    }
    fn set_duty_cycle(&mut self, duty: u16) -> Result<(), Self::Error> {
        self.duty.set(duty);
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
}

#[test]
fn pwm_bridge_applies_scaled_duties() {
    let (p1, p2) = (FakePwm::default(), FakePwm::default());
    let mut b = PwmHBridge::new(p1.clone(), p2.clone()).unwrap();
    b.apply(Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Slow,
        duty: Duty(u16::MAX / 4),
    })
    .unwrap();
    assert_eq!((p1.duty.get(), p2.duty.get()), (750, 1000));
    b.release().unwrap();
    assert_eq!((p1.duty.get(), p2.duty.get()), (0, 0));
    assert_eq!((p1.writes.get(), p2.writes.get()), (3, 3));
}

/// Canal PWM factice qui journalise ses écritures dans un journal partagé
/// avec l'autre canal (ordre global des écritures).
struct LoggedPwm {
    id: u8,
    log: Log,
}
impl ErrorType for LoggedPwm {
    type Error = core::convert::Infallible;
}
impl SetDutyCycle for LoggedPwm {
    fn max_duty_cycle(&self) -> u16 {
        1000
    }
    fn set_duty_cycle(&mut self, duty: u16) -> Result<(), Self::Error> {
        self.log.borrow_mut().push((self.id, duty));
        Ok(())
    }
}

/// Journal partagé des écritures : (canal, rapport cyclique brut).
type Log = Rc<std::cell::RefCell<Vec<(u8, u16)>>>;

fn logged_bridge() -> (PwmHBridge<LoggedPwm, LoggedPwm>, Log) {
    let log = Rc::new(std::cell::RefCell::new(Vec::new()));
    let b = PwmHBridge::new(
        LoggedPwm {
            id: 1,
            log: log.clone(),
        },
        LoggedPwm {
            id: 2,
            log: log.clone(),
        },
    )
    .unwrap();
    log.borrow_mut().clear();
    (b, log)
}

/// Revue PR #8, P1 : marche avant 25 % décroissance lente → roue libre ne doit
/// jamais passer par (0 %, 75 %), qui commande le sens inverse.
#[test]
fn slow_decay_forward_to_coast_never_reverses() {
    let (mut b, log) = logged_bridge();
    b.apply(Excitation::Pwm {
        direction: Direction::Forward,
        decay: Decay::Slow,
        duty: Duty(u16::MAX / 4),
    })
    .unwrap();
    log.borrow_mut().clear();
    b.apply(Excitation::Coast).unwrap();
    // Le canal modulé (IN2) descend en premier : (100 %, 0 %) puis (0 %, 0 %).
    assert_eq!(*log.borrow(), vec![(2, 0), (1, 0)]);
}

/// Même propriété dans l'autre sens.
#[test]
fn slow_decay_reverse_to_coast_never_forwards() {
    let (mut b, log) = logged_bridge();
    b.apply(Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Slow,
        duty: Duty(u16::MAX / 4),
    })
    .unwrap();
    log.borrow_mut().clear();
    b.apply(Excitation::Coast).unwrap();
    assert_eq!(*log.borrow(), vec![(1, 0), (2, 0)]);
}

/// Inversion de sens en décroissance rapide : passage par la roue libre.
#[test]
fn fast_decay_reversal_goes_through_coast() {
    let (mut b, log) = logged_bridge();
    let pwm = |direction| Excitation::Pwm {
        direction,
        decay: Decay::Fast,
        duty: Duty(u16::MAX / 2),
    };
    b.apply(pwm(Direction::Forward)).unwrap();
    log.borrow_mut().clear();
    b.apply(pwm(Direction::Reverse)).unwrap();
    assert_eq!(*log.borrow(), vec![(1, 0), (2, 499)]);
}

/// Canal PWM qui échoue à partir de la n-ième écriture.
struct FailingPwm {
    remaining_ok: u32,
}
impl ErrorType for FailingPwm {
    type Error = embedded_hal::pwm::ErrorKind;
}
impl SetDutyCycle for FailingPwm {
    fn max_duty_cycle(&self) -> u16 {
        1000
    }
    fn set_duty_cycle(&mut self, _duty: u16) -> Result<(), Self::Error> {
        if self.remaining_ok == 0 {
            return Err(embedded_hal::pwm::ErrorKind::Other);
        }
        self.remaining_ok -= 1;
        Ok(())
    }
}

/// Une écriture partielle rend l'état inconnu au lieu de conserver l'ancien.
#[test]
fn partial_write_failure_makes_state_unknown() {
    let ok = FailingPwm {
        remaining_ok: u32::MAX,
    };
    let fails_second = FailingPwm { remaining_ok: 1 }; // new() réussit, puis échec
    let mut b = PwmHBridge::new(ok, fails_second).unwrap();
    let r = b.apply(Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Fast,
        duty: Duty(u16::MAX / 2),
    });
    assert!(r.is_err());
    assert_eq!(b.state(), None);
}

#[test]
fn write_order_table() {
    use Drive::*;
    let lv = |d: Drive| {
        let (a, b) = d.levels();
        (
            if a { Duty::FULL } else { Duty::ZERO },
            if b { Duty::FULL } else { Duty::ZERO },
        )
    };
    // Inversions : via la roue libre (IN qui descend d'abord).
    assert_eq!(write_order(Some(lv(Forward)), lv(Reverse)), Order::In1First);
    assert_eq!(write_order(Some(lv(Reverse)), lv(Forward)), Order::In2First);
    // Une seule entrée change : ordre indifférent.
    assert_eq!(write_order(Some(lv(Forward)), lv(Brake)), Order::In1First);
    // État inconnu : la valeur la plus basse d'abord.
    assert_eq!(write_order(None, lv(Forward)), Order::In2First);
    assert_eq!(write_order(None, lv(Reverse)), Order::In1First);
}

/// Propriété sur une grille de transitions : l'état intermédiaire ne commande
/// jamais un sens opposé à la fois au départ et à l'arrivée, sauf quand les
/// deux ont une commande nette nulle (roue libre ↔ freinage), seul cas où ce
/// n'est pas évitable.
#[test]
fn no_avoidable_parasitic_reversal() {
    let mut all = vec![Excitation::Coast, Excitation::Brake];
    for direction in [Direction::Forward, Direction::Reverse] {
        for decay in [Decay::Fast, Decay::Slow] {
            for duty in [0, 1, 16_383, 32_767, 49_151, 65_534, 65_535] {
                all.push(Excitation::Pwm {
                    direction,
                    decay,
                    duty: Duty(duty),
                });
            }
        }
    }
    let net = |(a, b): (Duty, Duty)| i32::from(a.0) - i32::from(b.0);
    for &from in &all {
        for &to in &all {
            let (old, new) = (from.duties(), to.duties());
            let mid = match write_order(Some(old), new) {
                Order::In1First => (new.0, old.1),
                Order::In2First => (old.0, new.1),
            };
            let (s, so, sn) = (net(mid).signum(), net(old).signum(), net(new).signum());
            let reverses = s != 0 && s != so && s != sn;
            assert!(
                !reverses || (so == 0 && sn == 0),
                "{from:?} -> {to:?} via {mid:?}"
            );
        }
    }
}

/// Canal PWM journalisé qui échoue une fois, sur l'écriture globale de rang
/// `fail_at` (comptée dans le journal partagé).
struct FlakyPwm {
    id: u8,
    log: Log,
    fail_at: Rc<Cell<Option<usize>>>,
}
impl ErrorType for FlakyPwm {
    type Error = embedded_hal::pwm::ErrorKind;
}
impl SetDutyCycle for FlakyPwm {
    fn max_duty_cycle(&self) -> u16 {
        1000
    }
    fn set_duty_cycle(&mut self, duty: u16) -> Result<(), Self::Error> {
        if self.fail_at.get() == Some(self.log.borrow().len()) {
            self.fail_at.set(None);
            return Err(embedded_hal::pwm::ErrorKind::Other);
        }
        self.log.borrow_mut().push((self.id, duty));
        Ok(())
    }
}

/// Pont arrivé en état inconnu : marche avant décroissance lente, dont la
/// seconde écriture échoue.
fn bridge_in_unknown_state() -> (PwmHBridge<FlakyPwm, FlakyPwm>, Log) {
    let log: Log = Rc::new(std::cell::RefCell::new(Vec::new()));
    let fail_at = Rc::new(Cell::new(None));
    let mk = |id| FlakyPwm {
        id,
        log: log.clone(),
        fail_at: fail_at.clone(),
    };
    let mut b = PwmHBridge::new(mk(1), mk(2)).unwrap();
    log.borrow_mut().clear();
    fail_at.set(Some(1));
    let r = b.apply(Excitation::Pwm {
        direction: Direction::Forward,
        decay: Decay::Slow,
        duty: Duty(u16::MAX / 4),
    });
    assert!(r.is_err());
    assert_eq!(b.state(), None);
    log.borrow_mut().clear();
    (b, log)
}

/// Contre-revue PR #8 : une demande de roue libre rétablit un état connu.
#[test]
fn coast_restores_known_state_after_partial_failure() {
    let (mut b, log) = bridge_in_unknown_state();
    b.apply(Excitation::Coast).unwrap();
    assert_eq!(b.state(), Some(Excitation::Coast));
    assert_eq!(*log.borrow(), vec![(1, 0), (2, 0)]);
}

/// Contre-revue PR #8 : une excitation demandée depuis l'état inconnu passe
/// d'abord par la roue libre, puis s'applique depuis cet état connu.
#[test]
fn excitation_from_unknown_state_goes_through_coast() {
    let (mut b, log) = bridge_in_unknown_state();
    b.apply(Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Fast,
        duty: Duty(u16::MAX / 2),
    })
    .unwrap();
    // Roue libre (IN1, IN2 à 0), puis cible ; IN1 inchangé est réécrit à 0.
    assert_eq!(*log.borrow(), vec![(1, 0), (2, 0), (1, 0), (2, 499)]);
    assert!(b.state().is_some());
}

/// Même reprise pour le pont en sorties logiques.
#[test]
fn digital_bridge_recovers_through_coast() {
    use embedded_hal_mock::eh1::MockError;
    use std::io::ErrorKind;
    let in1 = Pin::new(&[
        T::set(State::Low),  // new
        T::set(State::High), // Forward : IN1 écrit
        T::set(State::Low),  // reprise : Coast
        T::set(State::Low),  // Reverse
        T::set(State::Low),  // release
    ]);
    let in2 = Pin::new(&[
        T::set(State::Low),                                             // new
        T::set(State::Low).with_error(MockError::Io(ErrorKind::Other)), // Forward : échec
        T::set(State::Low),                                             // reprise : Coast
        T::set(State::High),                                            // Reverse
        T::set(State::Low),                                             // release
    ]);
    let mut b = HBridge::new(in1, in2).unwrap();
    assert!(b.set(Drive::Forward).is_err());
    assert_eq!(b.state(), None);
    b.set(Drive::Reverse).unwrap();
    assert_eq!(b.state(), Some(Drive::Reverse));
    let (mut a, mut c) = b.release().unwrap();
    a.done();
    c.done();
}

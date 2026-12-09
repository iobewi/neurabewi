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
    assert_eq!(b.state(), Drive::Reverse);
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

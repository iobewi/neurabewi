//! Commande d'un pont en H HR8833 (Heroic Technology) à deux entrées IN1 / IN2.
//!
//! Le HR8833 contient deux ponts (A et B). Cette crate commande **un pont
//! logique** défini par deux entrées ; le câblage décide de ce qu'il recouvre :
//!
//! - un pont seul (AIN1/AIN2 ou BIN1/BIN2), un [`HBridge`] par pont ;
//! - deux ponts en parallèle (AIN1+BIN1 = IN1, AIN2+BIN2 = IN2, mode
//!   parallèle de la fiche HR8833-S402-V1.2 p. 11), un seul [`HBridge`].
//!
//! La même table de vérité s'applique aux ponts compatibles à deux entrées
//! (famille DRV8833 notamment), à vérifier sur leur fiche.
//!
//! | IN1 | IN2 | [`Drive`] |
//! |:---:|:---:|---|
//! | 0 | 0 | [`Drive::Coast`] : haute impédance, décroissance rapide |
//! | 0 | 1 | [`Drive::Reverse`] : excitation inverse |
//! | 1 | 0 | [`Drive::Forward`] : excitation directe |
//! | 1 | 1 | [`Drive::Brake`] : freinage, décroissance lente |
//!
//! Deux interfaces :
//!
//! - [`HBridge`] : deux sorties logiques ([`OutputPin`]) ;
//! - [`PwmHBridge`] : deux sorties PWM ([`SetDutyCycle`]) et une
//!   [`Excitation`] (sens, décroissance, rapport cyclique).
//!
//! Cette crate **n'applique aucune limite** (courant, énergie, enveloppe,
//! arrêt) et n'impose aucune séquence de commutation : ces choix appartiennent
//! aux couches supérieures. La protection interne du circuit (OCP, arrêt
//! thermique) ne protège pas la charge. nSLEEP / nFAULT ne sont pas gérés.
//!
//! Les deux entrées sont écrites séparément : une transition traverse un état
//! intermédiaire pendant la durée d'une écriture. [`write_order`] choisit
//! l'ordre qui évite toute excitation en sens opposé au départ et à l'arrivée
//! (une inversion passe par la roue libre ; une sortie de décroissance lente
//! descend d'abord le canal modulé). Seules les transitions roue libre ↔
//! freinage imposent une brève excitation : si cela compte, utiliser une
//! commande matérielle simultanée des deux broches côté intégration. Après une
//! écriture en erreur, l'état est déclaré inconnu (`state() == None`) ; la
//! commande suivante repasse d'abord par la roue libre pour retrouver un état
//! connu, sauf si c'est elle qui est demandée.

#![no_std]

use embedded_hal::digital::OutputPin;
use embedded_hal::pwm::SetDutyCycle;

/// État statique d'un pont.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Drive {
    /// IN1 = 0, IN2 = 0 : roue libre, décroissance rapide.
    #[default]
    Coast,
    /// IN1 = 1, IN2 = 0 : excitation directe.
    Forward,
    /// IN1 = 0, IN2 = 1 : excitation inverse.
    Reverse,
    /// IN1 = 1, IN2 = 1 : freinage, décroissance lente.
    Brake,
}

impl Drive {
    /// Niveaux logiques (IN1, IN2).
    #[must_use]
    pub const fn levels(self) -> (bool, bool) {
        match self {
            Self::Coast => (false, false),
            Self::Forward => (true, false),
            Self::Reverse => (false, true),
            Self::Brake => (true, true),
        }
    }
}

/// Pont commandé par deux sorties logiques.
#[derive(Debug)]
pub struct HBridge<IN1, IN2> {
    in1: IN1,
    in2: IN2,
    state: Option<Drive>,
}

impl<IN1, IN2, E> HBridge<IN1, IN2>
where
    IN1: OutputPin<Error = E>,
    IN2: OutputPin<Error = E>,
{
    /// Prend possession des deux sorties et les place en [`Drive::Coast`].
    ///
    /// # Errors
    ///
    /// Erreur d'écriture d'une sortie.
    pub fn new(mut in1: IN1, mut in2: IN2) -> Result<Self, E> {
        in1.set_low()?;
        in2.set_low()?;
        Ok(Self {
            in1,
            in2,
            state: Some(Drive::Coast),
        })
    }

    /// État des sorties, ou `None` s'il est inconnu (écriture en erreur).
    #[must_use]
    pub const fn state(&self) -> Option<Drive> {
        self.state
    }

    /// Applique un état, dans l'ordre d'écriture choisi par
    /// [`write_order`].
    ///
    /// # Errors
    ///
    /// Erreur d'écriture : l'état réel des broches est alors inconnu,
    /// [`Self::state`] vaut `None` et c'est à l'appelant de décider de la
    /// suite (nouvelle tentative, arrêt matériel).
    ///
    /// Depuis un état inconnu, toute commande autre que [`Drive::Coast`]
    /// passe d'abord par [`Drive::Coast`] (les deux entrées à 0) pour repartir
    /// d'un état connu.
    pub fn set(&mut self, drive: Drive) -> Result<(), E> {
        if self.state.is_none() && drive != Drive::Coast {
            self.set(Drive::Coast)?;
        }
        let old = self.state.map(|d| levels_as_duties(d.levels()));
        let new = levels_as_duties(drive.levels());
        let (a, b) = drive.levels();
        self.state = None;
        match write_order(old, new) {
            Order::In1First => {
                set_level(&mut self.in1, a)?;
                set_level(&mut self.in2, b)?;
            }
            Order::In2First => {
                set_level(&mut self.in2, b)?;
                set_level(&mut self.in1, a)?;
            }
        }
        self.state = Some(drive);
        Ok(())
    }

    /// Met le pont en roue libre et rend les sorties.
    ///
    /// # Errors
    ///
    /// Erreur d'écriture d'une sortie.
    pub fn release(mut self) -> Result<(IN1, IN2), E> {
        self.set(Drive::Coast)?;
        Ok((self.in1, self.in2))
    }
}

fn set_level<P: OutputPin>(p: &mut P, high: bool) -> Result<(), P::Error> {
    if high { p.set_high() } else { p.set_low() }
}

const fn levels_as_duties((a, b): (bool, bool)) -> (Duty, Duty) {
    (
        if a { Duty::FULL } else { Duty::ZERO },
        if b { Duty::FULL } else { Duty::ZERO },
    )
}

/// Ordre d'écriture des deux entrées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// IN1 puis IN2 : état intermédiaire (IN1 nouveau, IN2 ancien).
    In1First,
    /// IN2 puis IN1 : état intermédiaire (IN1 ancien, IN2 nouveau).
    In2First,
}

/// Commande nette d'une paire de rapports cycliques : positive en sens direct,
/// négative en sens inverse, nulle en roue libre ou freinage.
const fn net((d1, d2): (Duty, Duty)) -> i32 {
    d1.0 as i32 - d2.0 as i32
}

/// Choisit l'ordre d'écriture des deux entrées pour passer de `old` à `new`.
///
/// Les deux entrées ne changeant pas simultanément, la paire traverse un état
/// intermédiaire. Critères, dans l'ordre :
///
/// 1. l'intermédiaire ne commande pas un sens opposé à la fois à l'état de
///    départ et à l'état d'arrivée (pas d'excitation inverse parasite) ;
/// 2. sa commande nette s'écarte le moins de l'intervalle [départ, arrivée] ;
/// 3. il est le moins énergétique (roue libre plutôt que freinage).
///
/// Quand aucun intermédiaire ne respecte 1 (roue libre ↔ freinage), une brève
/// excitation est inévitable sans écriture simultanée des deux broches. Si
/// `old` est inconnu, la paire la plus basse est écrite en premier.
#[must_use]
pub fn write_order(old: Option<(Duty, Duty)>, new: (Duty, Duty)) -> Order {
    let Some(old) = old else {
        return if new.0.0 <= new.1.0 {
            Order::In1First
        } else {
            Order::In2First
        };
    };
    if old.0.0 == new.0.0 || old.1.0 == new.1.0 {
        return Order::In1First;
    }
    let a = (new.0, old.1);
    let b = (old.0, new.1);
    if rank(a, old, new) <= rank(b, old, new) {
        Order::In1First
    } else {
        Order::In2First
    }
}

/// (inversion parasite, écart à l'intervalle, énergie) d'un intermédiaire.
const fn rank(x: (Duty, Duty), old: (Duty, Duty), new: (Duty, Duty)) -> (bool, u32, u32) {
    let (n, no, nn) = (net(x), net(old), net(new));
    let s = n.signum();
    let reverses = s != 0 && s != no.signum() && s != nn.signum();
    let (lo, hi) = if no < nn { (no, nn) } else { (nn, no) };
    let gap = if n < lo {
        n.abs_diff(lo)
    } else if n > hi {
        n.abs_diff(hi)
    } else {
        0
    };
    (reverses, gap, x.0.0 as u32 + x.1.0 as u32)
}

/// Sens d'excitation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Courant OUT1 → OUT2.
    Forward,
    /// Courant OUT2 → OUT1.
    Reverse,
}

/// Mode de décroissance pendant la phase « off » du PWM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decay {
    /// Off = roue libre (0, 0).
    Fast,
    /// Off = freinage (1, 1).
    Slow,
}

/// Rapport cyclique, en fraction de `u16::MAX` (0 = jamais excité,
/// `u16::MAX` = excitation permanente).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Duty(pub u16);

impl Duty {
    /// 0 %.
    pub const ZERO: Self = Self(0);
    /// 100 %.
    pub const FULL: Self = Self(u16::MAX);

    /// Complément (100 % − d).
    #[must_use]
    pub const fn complement(self) -> Self {
        Self(u16::MAX - self.0)
    }
}

/// Commande d'un pont piloté en PWM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Excitation {
    /// Roue libre permanente.
    Coast,
    /// Freinage permanent.
    Brake,
    /// Excitation hachée.
    Pwm {
        /// Sens du courant pendant la phase active.
        direction: Direction,
        /// Comportement pendant la phase inactive.
        decay: Decay,
        /// Fraction de la période passée en excitation.
        duty: Duty,
    },
}

impl Excitation {
    /// Rapports cycliques (IN1, IN2) correspondants.
    ///
    /// | Sens | Décroissance | IN1 | IN2 |
    /// |---|---|---|---|
    /// | Directe | Rapide | d | 0 |
    /// | Directe | Lente | 1 | 1 − d |
    /// | Inverse | Rapide | 0 | d |
    /// | Inverse | Lente | 1 − d | 1 |
    #[must_use]
    pub const fn duties(self) -> (Duty, Duty) {
        match self {
            Self::Coast => (Duty::ZERO, Duty::ZERO),
            Self::Brake => (Duty::FULL, Duty::FULL),
            Self::Pwm {
                direction,
                decay,
                duty,
            } => match (direction, decay) {
                (Direction::Forward, Decay::Fast) => (duty, Duty::ZERO),
                (Direction::Forward, Decay::Slow) => (Duty::FULL, duty.complement()),
                (Direction::Reverse, Decay::Fast) => (Duty::ZERO, duty),
                (Direction::Reverse, Decay::Slow) => (duty.complement(), Duty::FULL),
            },
        }
    }
}

/// Pont commandé par deux canaux PWM.
///
/// Les deux canaux doivent partager fréquence et phase (même timer) pour que
/// les tableaux de [`Excitation::duties`] aient le sens attendu : c'est à
/// l'intégration de le garantir.
#[derive(Debug)]
pub struct PwmHBridge<P1, P2> {
    in1: P1,
    in2: P2,
    state: Option<Excitation>,
}

impl<P1, P2, E> PwmHBridge<P1, P2>
where
    P1: SetDutyCycle<Error = E>,
    P2: SetDutyCycle<Error = E>,
{
    /// Prend possession des deux canaux et les place en roue libre.
    ///
    /// # Errors
    ///
    /// Erreur d'écriture d'un canal.
    pub fn new(mut in1: P1, mut in2: P2) -> Result<Self, E> {
        in1.set_duty_cycle_fully_off()?;
        in2.set_duty_cycle_fully_off()?;
        Ok(Self {
            in1,
            in2,
            state: Some(Excitation::Coast),
        })
    }

    /// Excitation appliquée, ou `None` si l'état est inconnu (écriture en
    /// erreur).
    #[must_use]
    pub const fn state(&self) -> Option<Excitation> {
        self.state
    }

    /// Applique une excitation, dans l'ordre d'écriture choisi par
    /// [`write_order`] (jamais d'excitation inverse parasite quand elle est
    /// évitable).
    ///
    /// # Errors
    ///
    /// Erreur d'écriture : l'état réel des canaux est alors inconnu,
    /// [`Self::state`] vaut `None` et c'est à l'appelant de décider de la
    /// suite (nouvelle tentative, arrêt matériel).
    ///
    /// Depuis un état inconnu, toute excitation autre que
    /// [`Excitation::Coast`] passe d'abord par la roue libre (les deux canaux
    /// à 0) pour repartir d'un état connu.
    pub fn apply(&mut self, excitation: Excitation) -> Result<(), E> {
        if self.state.is_none() && excitation != Excitation::Coast {
            self.apply(Excitation::Coast)?;
        }
        let old = self.state.map(Excitation::duties);
        let (d1, d2) = excitation.duties();
        self.state = None;
        match write_order(old, (d1, d2)) {
            Order::In1First => {
                write(&mut self.in1, d1)?;
                write(&mut self.in2, d2)?;
            }
            Order::In2First => {
                write(&mut self.in2, d2)?;
                write(&mut self.in1, d1)?;
            }
        }
        self.state = Some(excitation);
        Ok(())
    }

    /// Met le pont en roue libre et rend les canaux.
    ///
    /// # Errors
    ///
    /// Erreur d'écriture d'un canal.
    pub fn release(mut self) -> Result<(P1, P2), E> {
        self.apply(Excitation::Coast)?;
        Ok((self.in1, self.in2))
    }
}

fn write<P: SetDutyCycle>(p: &mut P, d: Duty) -> Result<(), P::Error> {
    match d.0 {
        0 => p.set_duty_cycle_fully_off(),
        u16::MAX => p.set_duty_cycle_fully_on(),
        n => p.set_duty_cycle_fraction(n, u16::MAX),
    }
}

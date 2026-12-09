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
//! intermédiaire pendant la durée d'écriture d'une sortie. L'ordre retenu
//! (descendre avant de monter) fait passer une inversion de sens par
//! [`Drive::Coast`], jamais par [`Drive::Brake`]. En sortie de [`Drive::Brake`],
//! l'état intermédiaire est une brève excitation : si cela compte, utiliser une
//! commande matérielle simultanée des deux broches côté intégration.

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
    state: Drive,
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
            state: Drive::Coast,
        })
    }

    /// Dernier état appliqué avec succès.
    #[must_use]
    pub const fn state(&self) -> Drive {
        self.state
    }

    /// Applique un état. Les sorties qui descendent sont écrites avant celles
    /// qui montent.
    ///
    /// # Errors
    ///
    /// Erreur d'écriture : l'état réel des broches est alors indéterminé et
    /// [`Self::state`] n'est pas mis à jour.
    pub fn set(&mut self, drive: Drive) -> Result<(), E> {
        let (a, b) = drive.levels();
        if !a {
            self.in1.set_low()?;
        }
        if !b {
            self.in2.set_low()?;
        }
        if a {
            self.in1.set_high()?;
        }
        if b {
            self.in2.set_high()?;
        }
        self.state = drive;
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
    state: Excitation,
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
            state: Excitation::Coast,
        })
    }

    /// Dernière excitation appliquée avec succès.
    #[must_use]
    pub const fn state(&self) -> Excitation {
        self.state
    }

    /// Applique une excitation. Le canal dont le rapport cyclique baisse est
    /// écrit en premier.
    ///
    /// # Errors
    ///
    /// Erreur d'écriture : [`Self::state`] n'est alors pas mis à jour.
    pub fn apply(&mut self, excitation: Excitation) -> Result<(), E> {
        let (old1, _) = self.state.duties();
        let (d1, d2) = excitation.duties();
        if d1 < old1 {
            write(&mut self.in1, d1)?;
            write(&mut self.in2, d2)?;
        } else {
            write(&mut self.in2, d2)?;
            write(&mut self.in1, d1)?;
        }
        self.state = excitation;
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

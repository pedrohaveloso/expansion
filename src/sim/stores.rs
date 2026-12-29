//! What ships load: magazines that hold several munitions, and what each class accepts.

use super::arms::{Belt, Missile, Slug};
use super::fit::Fit;
use super::spec::{ShipClass, spec};
use serde::{Deserialize, Serialize};

/// Rounds of several kinds, in the order the crew chose.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Store<T> {
    pub lots: Vec<(T, u32)>,
}

impl<T: Copy + PartialEq> Store<T> {
    pub fn new(lots: &[(T, u32)]) -> Self {
        Self { lots: lots.into() }
    }

    pub fn total(&self) -> u32 {
        self.lots.iter().map(|(_, count)| count).sum()
    }

    /// Kind that would be fired: the one asked for, or whatever is left.
    pub fn next(&self, pick: u8) -> Option<T> {
        let asked = self.lots.get(usize::from(pick));
        asked
            .filter(|(_, count)| *count > 0)
            .or_else(|| self.lots.iter().find(|(_, count)| *count > 0))
            .map(|(kind, _)| *kind)
    }

    /// Takes one round out.
    pub fn draw(&mut self, pick: u8) -> Option<T> {
        let kind = self.next(pick)?;
        let lot = self.lots.iter_mut().find(|(other, _)| *other == kind)?;
        lot.1 -= 1;
        Some(kind)
    }

    /// Loses a share of everything.
    pub fn lose(&mut self, share: f64) {
        for (_, count) in &mut self.lots {
            *count -= (f64::from(*count) * share.clamp(0.0, 1.0)).ceil() as u32;
        }
    }

    /// Refills a share of what a full store holds.
    pub fn top_up(&mut self, full: &Self, share: f64) {
        for ((_, count), (_, most)) in self.lots.iter_mut().zip(&full.lots) {
            *count = (*most)
                .max(*count)
                .min(*count + (f64::from(*most) * share).ceil() as u32);
        }
    }

    /// Keeps the mixture and changes how much of it there is.
    pub fn set_total(&mut self, total: u32) {
        let before = self.total();
        let mut left = total;
        let last = self.lots.len().saturating_sub(1);
        for (index, (_, count)) in self.lots.iter_mut().enumerate() {
            let share = if index == last {
                left
            } else if before > 0 {
                (u64::from(total) * u64::from(*count) / u64::from(before)) as u32
            } else {
                0
            };
            *count = share.min(left);
            left -= *count;
        }
    }
}

/// Room an interceptor takes in the magazine.
const INTERCEPTOR: f64 = 0.5;

/// What a ship takes into battle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loadout {
    pub missiles: Store<Missile>,
    pub slugs: Store<Slug>,
    pub belt: Belt,
    /// Craft each flight of a carrier is made of.
    #[serde(default)]
    pub flights: Option<[ShipClass; 2]>,
    /// Missiles that only go for other missiles.
    #[serde(default)]
    pub interceptors: u32,
    /// Parts swapped in the workshop.
    #[serde(default)]
    pub fit: Fit,
}

/// What a class can be given.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// The one it was designed around comes first.
    pub missiles: &'static [Missile],
    pub slugs: &'static [Slug],
    pub belt: Belt,
}

impl Loadout {
    /// As it leaves the yard: mostly what the class was made for, and some of the next kind.
    pub fn standard(class: ShipClass) -> Self {
        let (options, ship) = (options(class), spec(class));
        let room = Self::room(class);
        let mut missiles: Vec<(Missile, u32)> =
            options.missiles.iter().map(|kind| (*kind, 0)).collect();
        let main = options.missiles[0].spec().bulk;
        let side = if missiles.len() > 1 && ship.torpedoes >= 8 {
            (room * 0.2 / options.missiles[1].spec().bulk) as u32
        } else {
            0
        };
        if side > 0 {
            missiles[1].1 = side;
        }
        let interceptors = if ship.torpedoes >= 6 && !class.is_craft() {
            (room * 0.08 / INTERCEPTOR).round().min(12.0) as u32
        } else {
            0
        };
        let taken = f64::from(side) * options.missiles.get(1).map_or(0.0, |m| m.spec().bulk)
            + f64::from(interceptors) * INTERCEPTOR;
        missiles[0].1 = ((room - taken) / main + 1e-6) as u32;
        let mut slugs: Vec<(Slug, u32)> = options.slugs.iter().map(|kind| (*kind, 0)).collect();
        let second = if slugs.len() > 1 {
            ship.rail_slugs / 4
        } else {
            0
        };
        if second > 0 {
            slugs[1].1 = second;
        }
        slugs[0].1 = ship.rail_slugs - second;
        Self {
            missiles: Store { lots: missiles },
            slugs: Store { lots: slugs },
            belt: options.belt,
            flights: Self::usual_flights(class),
            interceptors,
            fit: Fit::default(),
        }
    }

    /// One flight to strike and one to keep others away; only carriers have any.
    fn usual_flights(class: ShipClass) -> Option<[ShipClass; 2]> {
        let [strike, interceptor, _] = ShipClass::craft(class.faction());
        (spec(class).wing > 0).then_some([strike, interceptor])
    }

    /// Room for missiles, in units of `MissileSpec::bulk`.
    pub fn room(class: ShipClass) -> f64 {
        let ship = spec(class);
        f64::from(ship.torpedoes) * ship.arms.missile.spec().bulk
    }

    /// Slugs that fit, which depends on the gun they are for.
    pub fn slug_room(&self, class: ShipClass) -> u32 {
        self.fit.build(class).rail_slugs
    }

    /// Swaps parts, and keeps the magazines as full as they were.
    pub fn set_fit(&mut self, class: ShipClass, fit: Fit) {
        let before = self.slug_room(class).max(1);
        self.fit = fit;
        let share = f64::from(self.slugs.total()) / f64::from(before);
        let room = self.slug_room(class);
        self.slugs
            .set_total(((f64::from(room) * share).round() as u32).min(room));
    }

    pub fn bulk(&self) -> f64 {
        let lots = self.missiles.lots.iter();
        lots.map(|(kind, count)| kind.spec().bulk * f64::from(*count))
            .sum::<f64>()
            + f64::from(self.interceptors) * INTERCEPTOR
    }

    /// Whether a class can carry it: only its own munitions, and no more than fit.
    pub fn fits(&self, class: ShipClass) -> bool {
        if !self.fit.suits(class) {
            return false;
        }
        let (options, ship) = (options(class), spec(class));
        let known = |lots: usize, most: usize| lots <= most;
        known(self.missiles.lots.len(), options.missiles.len())
            && known(self.slugs.lots.len(), options.slugs.len())
            && self
                .missiles
                .lots
                .iter()
                .all(|(kind, count)| options.missiles.contains(kind) && *count <= 1_000)
            && self
                .slugs
                .lots
                .iter()
                .all(|(kind, count)| options.slugs.contains(kind) && *count <= 10_000)
            && self.interceptors <= Self::most_interceptors(class)
            && self.bulk() <= Self::room(class) + 1e-6
            && self.slugs.total() <= self.slug_room(class)
            && self.flights.is_none_or(|flights| {
                let hangar = ShipClass::craft(class.faction());
                ship.wing > 0 && flights.iter().all(|craft| hangar.contains(craft))
            })
    }

    /// The same, or the standard one when this class cannot carry it.
    #[must_use]
    pub fn or_standard(mut self, class: ShipClass) -> Self {
        if self.fits(class) {
            self.flights = self.flights.or(Self::usual_flights(class));
            self
        } else {
            Self::standard(class)
        }
    }

    /// Adds or removes missiles, as far as there is room.
    pub fn change_missile(&mut self, class: ShipClass, slot: usize, change: i32) {
        let spare = Self::room(class) - self.bulk();
        if let Some((kind, count)) = self.missiles.lots.get_mut(slot) {
            let most = *count + (spare / kind.spec().bulk + 1e-6).max(0.0) as u32;
            *count = count.saturating_add_signed(change).min(most);
        }
    }

    /// Interceptors a class may bring: none for craft and for ships without a magazine.
    pub fn most_interceptors(class: ShipClass) -> u32 {
        if class.is_craft() {
            return 0;
        }
        (Self::room(class) / INTERCEPTOR) as u32
    }

    pub fn change_interceptors(&mut self, class: ShipClass, change: i32) {
        let spare = (Self::room(class) - self.bulk()).max(0.0);
        let most = self.interceptors + (spare / INTERCEPTOR + 1e-6) as u32;
        let wanted = self.interceptors.saturating_add_signed(change);
        self.interceptors = wanted.min(most).min(Self::most_interceptors(class));
    }

    pub fn change_slug(&mut self, class: ShipClass, slot: usize, change: i32) {
        let spare = self.slug_room(class).saturating_sub(self.slugs.total());
        if let Some((_, count)) = self.slugs.lots.get_mut(slot) {
            let most = *count + spare;
            *count = count.saturating_add_signed(change).min(most);
        }
    }
}

/// Munitions of a class. Ship by ship: a patrol boat has no use for a siege missile, a
/// sniper lives off long rods, and whoever has to get close brings what burns.
#[expect(
    clippy::match_same_arms,
    reason = "a table read ship by ship, where two of them may agree"
)]
pub fn options(class: ShipClass) -> Options {
    use Belt::{Mixed, Proximity as Prox, Tungsten as Solid};
    use Missile::{
        Arpao, Aspide, Avalanche, Basilisco, BateEstaca, Brisa, Broca, Calmaria, Cascalho, Harmata,
        Jararaca, Marreta, Minuano, Mistral, Naja, Picareta, Quimera, Rebite, Serpe, Siroco,
        Surucucu, Tufao, Urutu, Zonda,
    };
    use ShipClass as C;
    use Slug::{Dart as D, Frangible as F, Incendiary as I, Lance as L};
    let (missiles, slugs, belt): (&[Missile], &[Slug], Belt) = match class {
        // Coalition escorts keep the sky clean: short missiles, bursting belts.
        C::Bering => (&[Brisa], &[D, F], Prox),
        C::Dover => (&[Brisa, Minuano], &[D, F], Prox),
        C::Skagerrak => (&[Minuano, Zonda], &[D, F], Prox),
        // Alone and far from home: reach above everything.
        C::Cook => (&[Mistral, Zonda], &[D, L], Mixed),
        C::Hormuz => (&[Minuano, Brisa, Zonda], &[D, F], Prox),
        C::Malacca => (&[Zonda, Brisa], &[D, F], Prox),
        C::Sunda => (&[Zonda, Minuano, Brisa], &[D, F, L], Prox),
        C::Tasman => (&[Harmata, Zonda, Brisa], &[D, L, F], Prox),
        // Gunnery: the choice of slug is the choice of prey.
        C::Bass => (&[Brisa], &[D, L, F], Mixed),
        C::Torres => (&[Brisa, Minuano], &[D, L, F], Mixed),
        C::Bosporus => (&[Minuano, Brisa], &[D, L, I], Mixed),
        C::Drake => (&[Minuano, Mistral], &[D, L, F], Mixed),
        C::Marmara => (&[Minuano, Mistral], &[D, L, F, I], Mixed),
        C::Caspian => (&[Minuano, Mistral], &[L, D, I], Mixed),
        C::Indian => (&[Mistral, Minuano], &[L, D, I], Mixed),
        C::Austral => (&[Zonda, Mistral], &[L, D, F, I], Mixed),
        // Missile ships: magazines with a plan.
        C::Palk => (&[Brisa, Minuano], &[D], Mixed),
        C::Corinth => (&[Minuano, Brisa, Mistral], &[D], Mixed),
        C::Magellan => (&[Minuano, Mistral, Zonda], &[D, F], Mixed),
        C::Bahama => (&[Mistral, Minuano, Siroco], &[D, F], Mixed),
        C::Andaman => (&[Zonda, Mistral, Minuano], &[D, F], Prox),
        C::Coral => (&[Siroco, Minuano, Harmata], &[D, I], Mixed),
        C::Sargasso => (&[Calmaria, Harmata, Zonda, Siroco], &[D, L], Prox),
        C::Pacific => (&[Tufao, Harmata, Mistral, Zonda], &[D, L], Prox),
        C::Gibraltar => (&[Brisa, Minuano], &[D, F], Mixed),
        C::Baltic => (&[Minuano, Brisa], &[D, F, I], Mixed),
        C::Aegean => (&[Minuano, Brisa, Zonda], &[D, L, F], Mixed),
        C::Ionian => (&[Zonda, Minuano], &[D, L, F], Mixed),
        C::Adriatic => (&[Siroco, Minuano, Zonda], &[D, L, I], Mixed),
        C::Caribbean => (&[Siroco, Zonda, Mistral], &[D, L, F, I], Mixed),
        C::Arctic => (&[Zonda, Siroco, Mistral], &[D, L, I], Mixed),
        C::Atlantic => (&[Harmata, Siroco, Zonda], &[L, D, F, I], Mixed),
        // Assault: what works at two kilometres.
        C::Kiel => (&[Brisa], &[F, D, I], Solid),
        C::Dardanelles => (&[Minuano, Brisa], &[F, D, I], Solid),
        C::Suez => (&[Minuano, Siroco], &[D, F, I], Solid),
        C::Panama => (&[Siroco, Minuano], &[D, I, F], Solid),
        C::Bengal => (&[Siroco, Minuano], &[D, I, F], Solid),
        C::Weddell => (&[Siroco, Zonda], &[D, I, F], Solid),
        C::Ross => (&[Siroco, Harmata], &[D, F, I], Solid),
        C::Barents => (&[Siroco, Harmata, Zonda], &[D, F, I, L], Solid),
        C::Celebes => (&[Zonda, Harmata, Brisa], &[D, F, L], Prox),
        C::Okhotsk => (&[Harmata, Zonda, Brisa], &[D, F, L], Prox),
        C::Beaufort => (&[Zonda, Mistral], &[L, D, F, I], Mixed),
        C::Laptev => (&[Mistral, Zonda], &[L, D, F, I], Mixed),
        C::Arafura => (&[Harmata, Mistral, Zonda], &[D, L], Prox),
        C::Mirovia => (&[Harmata, Siroco, Mistral, Zonda], &[D, L], Prox),
        C::Levantine => (&[Harmata, Siroco, Zonda], &[D, L, F, I], Mixed),
        C::Panthalassa => (&[Harmata, Siroco, Zonda, Mistral], &[L, D, F, I], Mixed),
        C::Amundsen => (&[Siroco, Harmata], &[D, F, I], Solid),
        C::Rheic => (&[Siroco, Harmata, Zonda], &[D, F, I, L], Solid),
        C::Biscay => (&[Zonda, Harmata, Mistral], &[D, L], Prox),
        C::Asteria => (&[Aspide, Basilisco, Naja], &[D, F, L], Prox),
        C::Penthesilea => (&[Basilisco, Aspide, Naja], &[D, L, F], Prox),
        C::Devana => (&[Aspide, Basilisco], &[L, D, F], Mixed),
        C::Parvati => (&[Basilisco, Surucucu], &[L, D, I], Mixed),
        C::Louhi => (&[Surucucu, Basilisco, Serpe], &[D, L], Prox),
        C::Tahmina => (&[Surucucu, Basilisco, Serpe, Aspide], &[D, L], Prox),
        C::Lachesis => (&[Basilisco, Surucucu, Aspide], &[D, L, F], Mixed),
        C::Atropos => (&[Basilisco, Surucucu, Aspide], &[L, D, F, I], Mixed),
        C::Ulfrun => (&[Surucucu, Aspide], &[D, F, I], Solid),
        C::Nemesis => (&[Surucucu, Basilisco], &[D, F, I, L], Solid),
        C::Moira => (&[Basilisco, Serpe, Aspide], &[D, L], Prox),
        C::Aegaeon => (&[Cascalho, Arpao, Rebite], &[D, F], Prox),
        C::Eggther => (&[Cascalho, Arpao, Rebite], &[D, F, L], Prox),
        C::Geirrod => (&[Arpao, Marreta], &[L, D, F, I], Mixed),
        C::Thiazzi => (&[Arpao, Picareta, Marreta], &[L, D, F, I], Mixed),
        C::Beli => (&[Picareta, Cascalho, Arpao], &[D, F], Mixed),
        C::Mundilfari => (&[Picareta, Marreta, Cascalho, Arpao], &[D, F], Mixed),
        C::Bebhionn => (&[Picareta, Arpao, Broca], &[D, F, I], Mixed),
        C::Alvaldi => (&[Picareta, Broca, Marreta, Arpao], &[L, D, F, I], Mixed),
        C::Gridr => (&[Broca, Marreta], &[D, F, I], Solid),
        C::Skrymir => (&[Broca, Marreta, Picareta], &[D, F, I, L], Solid),
        C::Jarnsaxa => (&[Cascalho, Picareta, Arpao], &[D, F], Prox),
        // Directorate: speed and stealth first.
        C::Sif => (&[Naja, Serpe], &[D], Mixed),
        C::Akna => (&[Naja, Urutu], &[D, F], Prox),
        C::Dali => (&[Naja], &[D, F], Prox),
        C::Leda => (&[Serpe, Naja], &[D, L], Prox),
        C::Ushas => (&[Naja, Urutu], &[D, F], Prox),
        C::Aino => (&[Urutu, Naja], &[D, F], Prox),
        C::Niobe => (&[Aspide, Urutu], &[D, I, F], Mixed),
        C::Atalanta => (&[Basilisco, Aspide, Naja], &[D, F, L], Prox),
        // Snipers: long rods from the start.
        C::Rusalka => (&[Naja], &[L, D], Mixed),
        C::Nokomis => (&[Naja, Serpe], &[L, D], Mixed),
        C::Freyja => (&[Urutu, Naja], &[L, D, F], Mixed),
        C::Themis => (&[Urutu, Basilisco], &[L, D], Mixed),
        C::Diana => (&[Urutu, Aspide], &[L, D, F], Mixed),
        C::Latona => (&[Aspide, Basilisco], &[L, D, F], Mixed),
        C::Sekhmet => (&[Basilisco, Aspide], &[L, D, I], Mixed),
        C::Aphrodite => (&[Basilisco, Surucucu], &[L, D, F], Mixed),
        C::Kali => (&[Naja, Urutu], &[D], Mixed),
        C::Innini => (&[Serpe, Naja], &[D], Mixed),
        C::Hecate => (&[Urutu, Aspide, Serpe], &[D, F], Mixed),
        C::Lavinia => (&[Aspide, Urutu, Basilisco], &[D, F], Mixed),
        C::Sedna => (&[Serpe, Basilisco], &[D, L], Prox),
        C::Fortuna => (&[Jararaca, Basilisco, Aspide, Urutu], &[D, L], Prox),
        C::Tellus => (&[Surucucu, Basilisco, Aspide], &[D, L], Prox),
        C::Lada => (&[Quimera, Surucucu, Basilisco, Serpe], &[D, L], Prox),
        C::Artemis => (&[Naja, Urutu], &[D, F], Mixed),
        C::Eistla => (&[Urutu, Naja], &[D, F], Mixed),
        C::Thetis => (&[Urutu, Aspide], &[D, L, F], Mixed),
        C::Guinevere => (&[Aspide, Urutu], &[D, L, F], Mixed),
        C::Danu => (&[Aspide, Basilisco, Urutu], &[D, L, I], Mixed),
        C::Lakshmi => (&[Basilisco, Aspide], &[D, L, F, I], Mixed),
        C::Ishtar => (&[Basilisco, Surucucu, Aspide], &[D, L, I], Mixed),
        C::Ovda => (&[Basilisco, Surucucu, Serpe], &[L, D, F, I], Mixed),
        C::Gula => (&[Naja], &[F, D], Solid),
        C::Maat => (&[Naja, Urutu], &[F, D, I], Solid),
        C::Anat => (&[Urutu, Naja], &[F, D, I], Solid),
        C::Hathor => (&[Urutu, Aspide], &[D, F, I], Solid),
        C::Ozza => (&[Aspide, Urutu], &[D, F, I], Solid),
        C::Theia => (&[Surucucu, Aspide], &[D, F, I], Solid),
        C::Nike => (&[Surucucu, Aspide], &[D, F, I], Solid),
        C::Atla => (&[Surucucu, Basilisco], &[D, F, I, L], Solid),
        // Free Front: numbers, and tools that were never meant for war.
        C::Pan => (&[Rebite], &[D], Mixed),
        C::Atlas => (&[Rebite, Arpao], &[D, F], Prox),
        C::Telesto => (&[Arpao, Rebite], &[D, F], Prox),
        C::Helene => (&[Arpao, Rebite], &[D, F], Prox),
        C::Polydeuces => (&[Arpao, Cascalho], &[D, F], Prox),
        C::Calypso => (&[Arpao, Rebite, Cascalho], &[D, I], Prox),
        C::Janus => (&[Cascalho, Arpao], &[D, F, I], Prox),
        C::Epimetheus => (&[Cascalho, Arpao, Marreta], &[D, F, I], Prox),
        C::Methone => (&[Rebite], &[D, F], Mixed),
        C::Anthe => (&[Rebite, Arpao], &[D, F, I], Mixed),
        C::Pallene => (&[Arpao, Broca], &[D, L], Mixed),
        C::Narvi => (&[Arpao, Picareta], &[D, F, I], Mixed),
        C::Kiviuq => (&[Arpao, Picareta], &[L, D, I], Mixed),
        C::Enceladus => (&[Broca, Arpao], &[D, L, I], Mixed),
        C::Skathi => (&[Broca, Picareta], &[D, L, F], Mixed),
        C::Fornjot => (&[Broca, Picareta], &[L, D, I], Mixed),
        C::Daphnis => (&[Rebite, Arpao], &[D], Mixed),
        C::Prometheus => (&[Arpao, Rebite], &[D, I], Mixed),
        C::Paaliaq => (&[Cascalho, Arpao, Rebite], &[D], Mixed),
        C::Hyperion => (&[Rebite, Arpao, Cascalho], &[D], Mixed),
        C::Tarvos => (&[Marreta, Arpao, Picareta], &[D, F], Prox),
        C::Iapetus => (&[Picareta, Cascalho, Marreta], &[D, F], Prox),
        C::Ymir => (&[BateEstaca, Cascalho, Marreta, Rebite], &[D, I], Prox),
        C::Fenrir => (
            &[Avalanche, Picareta, Rebite, Cascalho, Marreta],
            &[D, F],
            Prox,
        ),
        C::Pandora => (&[Rebite, Arpao], &[D, F], Mixed),
        C::Albiorix => (&[Arpao, Rebite], &[D, F], Mixed),
        // A refinery knows how to burn things.
        C::Siarnaq => (&[Arpao, Broca], &[I, D], Mixed),
        C::Erriapus => (&[Broca, Arpao], &[D, F, I], Mixed),
        C::Dione => (&[Broca, Arpao, Cascalho], &[D, F], Mixed),
        C::Ijiraq => (&[Marreta, Broca, Arpao], &[D, F, I], Prox),
        C::Titan => (&[Cascalho, Marreta, Picareta], &[D, F, I], Prox),
        C::Surtur => (&[Picareta, Broca, Marreta], &[I, D, L, F], Mixed),
        // A breaker fires buckshot, whatever it is made of.
        C::Loge => (&[Rebite], &[D, I], Solid),
        C::Hati => (&[Arpao, Rebite], &[D, I], Solid),
        C::Mimas => (&[Arpao, Broca], &[D, I], Solid),
        C::Skoll => (&[Broca, Arpao], &[D, I], Solid),
        C::Bestla => (&[Broca, Marreta], &[D, F, I], Solid),
        C::Bergelmir => (&[Marreta, Broca], &[D, I], Solid),
        C::Thrymr => (&[Marreta, Broca], &[D, F, I], Solid),
        C::Aegir => (&[Marreta, Picareta, Broca], &[D, F, I], Solid),
        // Carriers defend themselves; their craft do the rest.
        C::Labrador => (&[Zonda, Mistral], &[D, F], Prox),
        C::Mediterranean => (&[Zonda, Harmata, Mistral], &[D, L], Prox),
        C::Juno => (&[Urutu, Serpe], &[D, F], Prox),
        C::Vesta => (&[Basilisco, Serpe], &[D, L], Prox),
        C::Farbauti => (&[Arpao, Cascalho], &[D, F], Prox),
        C::Hyrrokkin => (&[Cascalho, Picareta, Rebite], &[D, F], Prox),
        C::Petrel | C::Swallow => (&[Brisa], &[D], Mixed),
        C::Albatross => (&[Siroco], &[D], Mixed),
        C::Harpy | C::Sylph => (&[Naja], &[D], Mixed),
        C::Erinys => (&[Surucucu], &[D], Mixed),
        C::Tick | C::Hornet => (&[Rebite], &[D], Mixed),
        C::Beetle => (&[Marreta], &[D], Mixed),
        C::Hauler => (&[Rebite], &[D], Mixed),
        C::Depot => (&[Arpao, Broca, Marreta], &[D, F], Prox),
        // The fleet train: enough to defend itself while others fight.
        C::Tyrrhenian => (&[Zonda, Minuano], &[D, F], Prox),
        C::Hudson => (&[Minuano, Brisa], &[D, F], Prox),
        C::Metis => (&[Serpe, Urutu], &[D, L], Prox),
        C::Hestia => (&[Urutu, Naja], &[D, F], Prox),
        C::Tarqeq => (&[Arpao, Cascalho], &[D, F], Prox),
        C::Suttung => (&[Rebite, Arpao], &[D, F], Prox),
        C::Tanker | C::Liner => (&[Rebite], &[D], Mixed),
        C::Station => (&[Marreta, Broca, Arpao], &[D, F], Prox),
    };
    Options {
        missiles,
        slugs,
        belt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_loads_its_own_munitions() {
        for class in ShipClass::EVERY {
            let (options, ship) = (options(class), spec(class));
            assert_eq!(options.missiles[0], ship.arms.missile, "{class:?}");
            for kind in options.missiles {
                assert_eq!(kind.spec().faction, ship.faction, "{class:?} {kind:?}");
                let copies = options.missiles.iter().filter(|other| *other == kind);
                assert_eq!(copies.count(), 1, "{class:?} {kind:?}");
            }
            assert!(options.slugs.contains(&Slug::Dart), "{class:?}");
            let standard = Loadout::standard(class);
            assert!(standard.fits(class), "{class:?}");
            assert_eq!(standard.slugs.total(), ship.rail_slugs, "{class:?}");
            let full = standard.bulk() + 3.3 > Loadout::room(class);
            assert!(full, "{class:?} leaves half empty");
        }
    }

    #[test]
    fn a_magazine_never_holds_more_than_it_can() {
        let class = ShipClass::Adriatic;
        let mut loadout = Loadout::standard(class);
        loadout.change_missile(class, 1, 500);
        loadout.change_slug(class, 1, 500);
        assert!(loadout.fits(class));
        loadout.change_missile(class, 0, -500);
        loadout.change_missile(class, 1, 500);
        assert!(loadout.fits(class) && loadout.missiles.lots[0].1 == 0);
        // Lighter missiles mean more of them.
        assert!(loadout.missiles.total() > spec(class).torpedoes);
        let mut stuffed = loadout.clone();
        stuffed.missiles.lots[1].1 += 9;
        assert!(!stuffed.fits(class));
        assert_eq!(stuffed.or_standard(class), Loadout::standard(class));
        let foreign = Loadout::standard(ShipClass::Akna);
        assert!(!foreign.fits(class));
    }

    #[test]
    fn interceptors_take_room_from_the_other_missiles() {
        let class = ShipClass::Adriatic;
        let mut loadout = Loadout::standard(class);
        assert!(loadout.interceptors > 0);
        let packed = loadout.interceptors;
        loadout.change_interceptors(class, 1);
        assert!(loadout.interceptors <= packed + 1);
        loadout.change_missile(class, 0, -2);
        loadout.change_interceptors(class, 2);
        assert!(loadout.interceptors >= packed + 2 && loadout.fits(class));
        loadout.interceptors = u32::MAX;
        assert!(!loadout.fits(class));
        let craft = ShipClass::craft(class.faction())[0];
        let mut loadout = Loadout::standard(craft);
        loadout.change_interceptors(craft, 5);
        assert_eq!(loadout.interceptors, 0);
    }

    #[test]
    fn stores_fall_back_to_what_is_left() {
        let mut store = Store::new(&[(Slug::Dart, 1), (Slug::Lance, 2)]);
        assert_eq!(store.draw(1), Some(Slug::Lance));
        assert_eq!(store.draw(0), Some(Slug::Dart));
        assert_eq!(store.draw(0), Some(Slug::Lance));
        assert_eq!(store.draw(0), None);
        store = Store::new(&[(Slug::Dart, 30), (Slug::Lance, 10)]);
        store.set_total(20);
        assert_eq!(store.lots, [(Slug::Dart, 15), (Slug::Lance, 5)]);
        store.lose(1.0);
        assert_eq!(store.total(), 0);
        store.set_total(4);
        assert_eq!(store.total(), 4);
    }
}

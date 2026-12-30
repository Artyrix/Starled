//! Faux état de jeu pour la page de test. Passe par la même lecture que la vraie télémétrie.
use sc_telemetry_proto::v1::*;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Simu {
    pub vaisseau: bool,
    pub allume: bool,
    pub mode: i32,
    pub siege: i32,
    pub coque: f32,
    pub boucliers: [f32; 4],
    pub boucliers_coupes: bool,
    pub leurres: u32,
    pub brouilleurs: u32,
    pub arme: String,
    pub groupe: u32,
    pub tir: bool,
    /// Arme alimentée mais vide.
    pub a_sec: bool,
    pub autodestruction: bool,
    pub missile: bool,
    pub proximite: bool,
    pub boost: bool,
    pub reserve: f32,
    pub train: i32,
    pub pose: bool,
    pub decouple: bool,
    pub hydrogene: f32,
    pub oxygene: f32,
    pub crime: u32,
    pub argent: i64,
    pub qt: i32,
    pub qt_charge: f32,
    pub qt_calibration: f32,
    pub qt_trajet: f32,
    pub classe: String,
    pub vitesse: f32,
}

impl Default for Simu {
    fn default() -> Self {
        Self {
            vaisseau: false, allume: false, mode: 2, siege: 3, coque: 1.0, boucliers: [1.0; 4],
            boucliers_coupes: false, leurres: 50, brouilleurs: 50, arme: "Laser Repeater".into(),
            groupe: 0, tir: false, a_sec: false, autodestruction: false, missile: false, proximite: false,
            boost: false, reserve: 1.0, train: 1, pose: false, decouple: false, hydrogene: 1.0,
            oxygene: 1.0, crime: 0, argent: 10_000, qt: 2, qt_charge: 0.0, qt_calibration: 0.0,
            qt_trajet: 0.0, classe: "AEGS_Gladius".into(), vitesse: 0.0,
        }
    }
}

impl Simu {
    pub fn trame(&self) -> TelemetryStreamResponse {
        let on = |b: bool| if b { 5 } else { 1 };
        let marche = self.vaisseau && self.allume;
        let etat = VehicleState {
            name: "Vaisseau de test".into(),
            class_name: self.classe.clone(),
            health: Some(self.coque),
            shields: Some(VehicleShields {
                level: self.boucliers.iter().sum::<f32>() / 4.0,
                faces: self.boucliers.map(|b| if self.allume && !self.boucliers_coupes { b } else { 0.0 }).to_vec(),
            }),
            power: Some(VehiclePowerState {
                powerplants: self.allume,
                weapons: self.allume,
                shield_generators: self.allume && !self.boucliers_coupes,
                ..Default::default()
            }),
            annunciators: Some(VehicleAnnunciator {
                misl: on(self.missile),
                prox: on(self.proximite),
                ..Default::default()
            }),
            master_mode: Some(VehicleMasterModeState { mode: self.mode, spooled: true }),
            flight: Some(VehicleFlight {
                state: Some(VehicleFlightState { is_landed: self.pose, gear: Some(self.train), ..Default::default() }),
                settings: Some(VehicleFlightSettings {
                    ifcs_coupled: Some(Availability { enabled: true, active: !self.decouple }),
                    ..Default::default()
                }),
                instruments: Some(VehicleFlightInstruments {
                    speed: self.vitesse,
                    hydrogen_fuel: self.hydrogene,
                    boost: Some(VehicleThrusterBoost {
                        engaged: self.boost,
                        reserves: self.reserve,
                        critical: self.reserve < 0.05,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
            }),
            quantum_travel: Some(VehicleQuantumTravel {
                state: self.qt,
                spool_ratio: self.qt_charge,
                calibration_ratio: self.qt_calibration,
                remaining_distance_m: (self.qt == 4).then_some(1e9 * (1.0 - self.qt_trajet as f64)),
                ..Default::default()
            }),
            ..Default::default()
        };
        let cm = |t, amount| Countermeasures { r#type: t, amount };
        TelemetryStreamResponse {
            game: Some(GameFrame { state: 3, ..Default::default() }),
            vehicle: self.vaisseau.then_some(VehicleFrame { state: Some(etat) }),
            weapons: self.vaisseau.then(|| WeaponsFrame {
                preset_index: self.groupe,
                weapons: vec![WeaponState {
                    name: self.arme.clone(),
                    is_powered: marche,
                    ready_to_fire: marche && !self.a_sec,
                    contained_in_preset: true,
                }],
                countermeasures: vec![cm(1, self.leurres), cm(2, self.brouilleurs)],
                ..Default::default()
            }),
            actor: Some(ActorFrame {
                vitals: Some(ActorVitals {
                    oxygen: Some(Gauge { current: self.oxygene, max: 1.0 }),
                    heart_rate: 75.0,
                    ..Default::default()
                }),
                state: Some(ActorState {
                    locomotion: if self.vaisseau { 3 } else { 1 },
                    operator_mode: self.vaisseau.then_some(self.siege),
                    crime_stat: self.crime,
                    uec_balance: self.argent,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
}

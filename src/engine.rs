//! Synthetic plant. Gauge spans describe the display, not operating limits.
use serde_json::{json, Value};

const ETP: usize = 0;
const DYE: usize = 1;
const BOILER: usize = 2;
const AIR: usize = 3;
const WATER: usize = 4;
const POWER: usize = 5;
const UNITS: [(&str, &str, &str); 6] = [
    ("etp", "Effluent Treatment", "Aerator drive tripped"),
    ("dye", "Dye Vessel", "Circulation pump tripped"),
    ("boiler", "Steam Boiler", "Burner lockout"),
    ("compressor", "Air Compressor", "Motor overload"),
    ("softener", "Water Softener", "Inlet valve jammed"),
    ("power", "Power Distribution", "Main breaker tripped"),
];

fn gauge(key: &str, label: &str, value: f64, unit: &str, max: f64) -> Value {
    json!({"key":key,"label":label,"value":(value*100.0).round()/100.0,"unit":unit,"min":0,"max":max})
}

pub struct Engine {
    time: f64,
    phase: f64,
    outage: bool,
    enabled: [bool; 6],
    faults: [bool; 6],
    steam: f64,
    air: f64,
    bath: f64,
    oxygen: f64,
    oil: f64,
    cycle: f64,
}
impl Engine {
    pub fn new(seed: u64) -> Self {
        let phase = ((seed.wrapping_mul(0x9e3779b97f4a7c15) >> 11) as f64) * std::f64::consts::TAU
            / 9007199254740992.0;
        Self {
            time: 0.,
            phase,
            outage: false,
            enabled: [true; 6],
            faults: [false; 6],
            steam: 8.,
            air: 7.,
            bath: 82.,
            oxygen: 3.4,
            oil: 74.,
            cycle: 0.25,
        }
    }

    /// Simulated seconds since the start.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// A trip masks the run request until the fault is reset.
    pub fn control(&mut self, input: Value) -> Result<(), String> {
        let obj = input.as_object().ok_or("expected a command object")?;
        if obj.len() == 1 && obj.contains_key("outage") {
            self.outage = input["outage"].as_bool().ok_or("outage must be boolean")?;
            return Ok(());
        }
        let id = input["machine"].as_str().ok_or("machine ID required")?;
        let i = UNITS
            .iter()
            .position(|u| u.0 == id)
            .ok_or("unknown machine")?;
        match (
            obj.len(),
            input["running"].as_bool(),
            input["fault"].as_bool(),
        ) {
            (2, Some(run), None) => self.enabled[i] = run,
            (2, None, Some(trip)) => self.faults[i] = trip,
            _ => return Err("provide exactly one boolean: running or fault".into()),
        }
        Ok(())
    }
    fn alarm(&self, i: usize) -> &'static str {
        if self.outage {
            return "Site outage";
        }
        if self.faults[i] {
            return UNITS[i].2;
        }
        if !self.enabled[i] {
            return "";
        }
        if !self.active(POWER) {
            return "No supply power";
        }
        match i {
            ETP if self.oxygen < 2. => "Low dissolved oxygen",
            DYE if self.air < 4.5 => "Low instrument air",
            DYE if self.steam < 4. => "Low steam pressure",
            BOILER if !self.active(WATER) => "Makeup water unavailable",
            _ => "",
        }
    }

    /// Integrate in one-second slices, coarsening only for large fast-forwards.
    pub fn step(&mut self, seconds: f64) {
        let end = self.time + seconds;
        if seconds <= 0. || !end.is_finite() {
            return;
        }
        let steps = seconds.ceil().min(86400.) as usize;
        let dt = seconds / steps as f64;
        let lag = |current: f64, target: f64, tau: f64| {
            target + (current - target) * libm::exp(-dt / tau)
        };
        for _ in 0..steps {
            self.time = (self.time + dt).min(end);
            let w = self.wave(17.);
            let steam_target = if self.active(BOILER) {
                8. + 0.25 * w
            } else {
                0.
            };
            self.steam = lag(self.steam, steam_target, 35.);
            let compressor = self.active(AIR);
            self.air = lag(self.air, if compressor { 7. + 0.3 * w } else { 0. }, 18.);
            self.oil = lag(self.oil, if compressor { 74. + 2. * w } else { 28. }, 95.);
            self.oxygen = lag(
                self.oxygen,
                if self.active(ETP) { 3.4 + 0.2 * w } else { 0.2 },
                65.,
            );
            // A batch holds on loss of utilities. Residual heat dissipates even when stopped.
            let processing = self.active(DYE) && self.air >= 4.5 && self.steam >= 4.;
            let target = if processing {
                self.cycle = (self.cycle + dt / 1800.).fract();
                match self.cycle {
                    c if c < 0.35 => 40. + c * 160.,
                    c if c < 0.7 => 96.,
                    c => 96. - (c - 0.7) * 56. / 0.3,
                }
            } else {
                28.
            };
            self.bath = lag(self.bath, target, if processing { 45. } else { 300. });
        }
        self.time = end;
    }

    fn active(&self, i: usize) -> bool {
        !self.outage
            && self.enabled[POWER]
            && !self.faults[POWER]
            && self.enabled[i]
            && !self.faults[i]
    }
    fn wave(&self, scale: f64) -> f64 {
        libm::sin(self.phase + self.time / scale)
    }
    pub fn snapshot(&self) -> Value {
        let [etp, dye, boiler, air, water, power] =
            std::array::from_fn(|i| if self.active(i) { 1. } else { 0. });
        let w = self.wave(8.);
        let slow = self.wave(47.);
        let rpm = dye * (860. + 22. * w);
        let steam = boiler * (510. + dye * 620. + 40. * slow);
        let flow = water * (2. + dye * 9. + steam / 1000. + 0.5 * w);
        let air_kw = air * (25. + dye * 12. + 2. * w);
        let kw = power * (12. + etp * 21. + rpm * 0.035 + boiler * 14. + air_kw + flow * 0.38);
        let volts = power * (410. + 3. * slow - kw * 0.08);
        let pf = power * (0.93 + 0.01 * w);
        let amps = if volts > 0. {
            1000. * kw / (3_f64.sqrt() * volts * pf)
        } else {
            0.
        };
        let metrics = [
            vec![
                gauge("ph", "Outlet pH", 7.3 + 0.16 * slow, "pH", 14.),
                gauge("do_mg_l", "Dissolved oxygen", self.oxygen, "mg/L", 10.),
                gauge(
                    "flow_m3_h",
                    "Inlet flow",
                    etp * (8. + dye * 17. + w),
                    "m³/h",
                    45.,
                ),
                gauge(
                    "cod_mg_l",
                    "Outlet COD",
                    73. + (3.4 - self.oxygen) * 45. + 3. * w,
                    "mg/L",
                    300.,
                ),
                gauge(
                    "turbidity_ntu",
                    "Turbidity",
                    10. + (3.4 - self.oxygen) * 2. + w,
                    "NTU",
                    30.,
                ),
            ],
            vec![
                gauge("temp_c", "Bath temperature", self.bath, "°C", 130.),
                gauge(
                    "pressure_bar",
                    "Vessel pressure",
                    (self.bath - 30.).max(0.) * 0.023,
                    "bar",
                    4.,
                ),
                gauge("pump_rpm", "Pump speed", rpm, "rpm", 1500.),
                gauge("flow_l_min", "Circulation", rpm * 0.64, "L/min", 1000.),
                gauge(
                    "progress_pct",
                    "Batch progress",
                    100. * self.cycle,
                    "%",
                    100.,
                ),
            ],
            vec![
                gauge("pressure_bar", "Steam pressure", self.steam, "bar", 12.),
                gauge(
                    "temp_c",
                    "Drum temperature",
                    28. + 147. * (self.steam / 8.).sqrt(),
                    "°C",
                    220.,
                ),
                gauge("steam_kg_h", "Steam generation", steam, "kg/h", 1800.),
                gauge("gas_m3_h", "Gas consumption", steam * 0.079, "m³/h", 150.),
                gauge("level_pct", "Drum level", 62. + 2. * slow, "%", 100.),
            ],
            vec![
                gauge("pressure_bar", "Receiver pressure", self.air, "bar", 10.),
                gauge("oil_temp_c", "Oil temperature", self.oil, "°C", 120.),
                gauge("flow_m3_min", "Air delivery", air_kw * 0.15, "m³/min", 9.),
                gauge("power_kw", "Motor power", air_kw, "kW", 55.),
                gauge(
                    "vibration_mm_s",
                    "Vibration",
                    air * (2.1 + 0.22 * w),
                    "mm/s",
                    8.,
                ),
            ],
            vec![
                gauge("flow_m3_h", "Product flow", flow, "m³/h", 25.),
                gauge("hardness_ppm", "Outlet hardness", 4. + slow, "ppm", 50.),
                gauge(
                    "inlet_bar",
                    "Inlet pressure",
                    water * (3.8 + 0.1 * w),
                    "bar",
                    6.,
                ),
                gauge(
                    "outlet_bar",
                    "Outlet pressure",
                    water * (3.8 + 0.1 * w) - flow * 0.036,
                    "bar",
                    6.,
                ),
                gauge("brine_pct", "Brine level", 68. + slow, "%", 100.),
            ],
            vec![
                gauge("power_kw", "Active power", kw, "kW", 180.),
                gauge("voltage_v", "Line voltage", volts, "V", 480.),
                gauge("current_a", "Line current", amps, "A", 300.),
                gauge(
                    "frequency_hz",
                    "Frequency",
                    power * (50. + 0.04 * w),
                    "Hz",
                    60.,
                ),
                gauge("power_factor", "Power factor", pf, "PF", 1.),
            ],
        ];
        let machines:Vec<_>=metrics.into_iter().enumerate().map(|(i,metrics)|{
 let (id,name,_)=UNITS[i];
 json!({"id":id,"name":name,"running":self.active(i),"fault":self.faults[i],"alarm":self.alarm(i),"metrics":metrics})
 }).collect();
        json!({"time_s":self.time,"outage":self.outage,"machines":machines})
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn healthy_start() {
        let s = Engine::new(5).snapshot();
        let machines = s["machines"].as_array().unwrap();
        assert_eq!(machines.len(), 6);
        for m in machines {
            assert_eq!(m["running"], true);
            assert_eq!(m["alarm"], "");
            let readings = m["metrics"].as_array().unwrap();
            assert!(readings.len() >= 5);
            for r in readings {
                assert!((r["min"].as_f64().unwrap()..=r["max"].as_f64().unwrap())
                    .contains(&r["value"].as_f64().unwrap()));
            }
        }
    }

    #[test]
    fn trips_preserve_run_requests() {
        let mut e = Engine::new(8);
        for bad in [
            json!({"machine":"x","fault":true}),
            json!({"outage":1}),
            json!({"machine":"power","fault":true,"running":true}),
        ] {
            assert!(e.control(bad).is_err());
        }
        e.control(json!({"machine":"dye","running":false})).unwrap();
        e.control(json!({"machine":"boiler","fault":true})).unwrap();
        e.control(json!({"outage":true})).unwrap();
        assert!(e.snapshot()["machines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["running"] == false && m["alarm"] != ""));
        e.control(json!({"outage":false})).unwrap();
        let s = e.snapshot();
        assert_eq!(s["machines"][DYE]["running"], false);
        assert_eq!(s["machines"][BOILER]["fault"], true);
        assert_eq!(s["machines"][AIR]["running"], true);
    }

    #[test]
    fn repeatable_dynamics() {
        let mut a = Engine::new(0);
        let mut b = Engine::new(0);
        assert_ne!(a.snapshot(), Engine::new(1).snapshot());
        for dt in [-2., f64::NAN, f64::INFINITY, 0.] {
            a.step(dt);
        }
        assert_eq!(a.snapshot(), b.snapshot());
        a.step(60.);
        for _ in 0..60 {
            b.step(1.);
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.snapshot()["time_s"], 60.);
        a.control(json!({"machine":"compressor","fault":true}))
            .unwrap();
        a.step(90.);
        assert_eq!(a.snapshot()["machines"][DYE]["alarm"], "Low instrument air");
        a.control(json!({"machine":"compressor","fault":false}))
            .unwrap();
        a.step(90.);
        assert_eq!(a.snapshot()["machines"][DYE]["alarm"], "");
    }
}

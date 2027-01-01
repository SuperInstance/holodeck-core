//! Stub: combat engine — extracted to holodeck-combat crate
//!
//! This module provides minimal stubs so the core MUD engine compiles
//! without the full combat system. Replace with the full crate when needed.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::gauge::{Gauge, GaugeStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatScript {
    pub name: String,
    pub conditions: Vec<ScriptCondition>,
    pub actions: Vec<ScriptAction>,
    pub priority: u32,
    pub generation: u32,
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptCondition {
    pub gauge_name: String,
    pub operator: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptAction {
    pub action_type: String,
    pub target: String,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AlertLevel {
    Green,
    Yellow,
    Red,
}

impl std::fmt::Display for AlertLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AlertLevel::Green => write!(f, "GREEN"),
            AlertLevel::Yellow => write!(f, "YELLOW"),
            AlertLevel::Red => write!(f, "RED"),
        }
    }
}

pub struct TickResult {
    pub alerts: Vec<String>,
    pub scripts_fired: Vec<String>,
}

#[derive(Default)]
pub struct CombatEngine {
    pub tick_count: u64,
    pub scripts: Vec<CombatScript>,
    pub active_alerts: HashMap<String, AlertLevel>,
}

impl CombatEngine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Raises an alert for each gauge in the room that is yellow or red, and
    /// fires each script whose conditions all hold there. The room's alert
    /// level is replaced by what was found. A script alert counts as yellow.
    pub fn tick(&mut self, room_id: &str, gauges: &HashMap<String, Gauge>) -> TickResult {
        self.tick_count = self.tick_count.saturating_add(1);
        let mut alerts = Vec::new();
        let mut scripts_fired = Vec::new();
        let mut level = AlertLevel::Green;

        let mut names: Vec<&String> = gauges.keys().collect();
        names.sort();
        for name in names {
            let found = match gauges[name].status() {
                GaugeStatus::Red => AlertLevel::Red,
                GaugeStatus::Yellow => AlertLevel::Yellow,
                GaugeStatus::Green | GaugeStatus::Unknown => continue,
            };
            if found == AlertLevel::Red || level == AlertLevel::Green {
                level = found;
            }
            alerts.push(format!("{room_id}: {name} is {found}"));
        }

        let mut order: Vec<&CombatScript> = self.scripts.iter().collect();
        order.sort_by_key(|s| std::cmp::Reverse(s.priority));
        for script in order {
            let holds = |c: &ScriptCondition| {
                gauges.get(&c.gauge_name).is_some_and(|g| {
                    if g.status() == GaugeStatus::Unknown {
                        return false;
                    }
                    match c.operator.as_str() {
                        ">" => g.value > c.value,
                        ">=" => g.value >= c.value,
                        "<" => g.value < c.value,
                        "<=" => g.value <= c.value,
                        "==" => g.value == c.value,
                        _ => false,
                    }
                })
            };
            if script.conditions.is_empty() || !script.conditions.iter().all(holds) {
                continue;
            }
            scripts_fired.push(script.name.clone());
            for action in script.actions.iter().filter(|a| a.action_type == "alert") {
                alerts.push(format!("{room_id}: {}", action.message));
                if level == AlertLevel::Green {
                    level = AlertLevel::Yellow;
                }
            }
        }

        if level == AlertLevel::Green {
            self.active_alerts.remove(room_id);
        } else {
            self.active_alerts.insert(room_id.to_string(), level);
        }
        TickResult {
            alerts,
            scripts_fired,
        }
    }

    pub fn fleet_alert_level(&self) -> AlertLevel {
        if self.active_alerts.values().any(|l| *l == AlertLevel::Red) {
            AlertLevel::Red
        } else if self
            .active_alerts
            .values()
            .any(|l| *l == AlertLevel::Yellow)
        {
            AlertLevel::Yellow
        } else {
            AlertLevel::Green
        }
    }

    pub fn add_script(&mut self, script: CombatScript) {
        self.scripts.push(script);
    }
}

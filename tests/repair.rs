use holodeck_core::combat::*;
use holodeck_core::gauge::{Gauge, GaugeStatus};
use holodeck_core::*;

struct Ship {
    rooms: RoomGraph,
    comms: CommsSystem,
    combat: CombatEngine,
    manuals: ManualLibrary,
    agent: Agent,
}

impl Ship {
    fn new(room: &str) -> Self {
        let mut rooms = RoomGraph::new();
        rooms.build_default_ship();
        Ship {
            rooms,
            comms: CommsSystem::new(),
            combat: CombatEngine::new(),
            manuals: ManualLibrary::new(),
            agent: Agent::new("a", room),
        }
    }
    fn run(&mut self, command: &str) -> String {
        self.agent
            .handle_command(
                command,
                &mut self.rooms,
                &mut self.comms,
                &mut self.combat,
                &mut self.manuals,
                &[],
            )
            .0
    }
    fn gauge(&self, room: &str, name: &str) -> &Gauge {
        &self.rooms.get_room(room).unwrap().gauges[name]
    }
}

#[test]
fn gauges_alarm_the_right_way_round() {
    let mut s = Ship::new("guardian");
    s.run("gauge fleet_health 100");
    assert_eq!(
        s.gauge("guardian", "fleet_health").status(),
        GaugeStatus::Green
    );
    s.run("gauge fleet_health 10");
    assert_eq!(
        s.gauge("guardian", "fleet_health").status(),
        GaugeStatus::Red
    );
    s.run("gauge active_agents 3");
    assert_eq!(
        s.gauge("guardian", "active_agents").status(),
        GaugeStatus::Green
    );
    assert!(!s
        .rooms
        .get_room("navigation")
        .unwrap()
        .look()
        .contains("CRITICAL"));
}

#[test]
fn a_reading_that_is_not_a_number_is_refused() {
    let mut s = Ship::new("engineering");
    s.run("gauge cpu 95");
    assert!(s.run("gauge cpu nan").contains("Invalid"));
    assert!(s.run("gauge cpu inf").contains("Invalid"));
    assert_eq!(s.gauge("engineering", "cpu").value, 95.0);
}

#[test]
fn scripts_fire_on_tick() {
    let mut s = Ship::new("engineering");
    s.rooms.get_room_mut("engineering").unwrap().boot("a");
    s.run("script cooling needed");
    s.run("gauge cpu 95");
    let out = s.run("tick");
    assert!(
        out.contains("1 scripts fired") && out.contains("cooling needed"),
        "{out}"
    );
    assert_eq!(s.combat.fleet_alert_level(), AlertLevel::Red);
    s.run("gauge cpu 10");
    s.run("tick");
    assert_eq!(s.combat.fleet_alert_level(), AlertLevel::Green);
}

#[test]
fn an_exit_to_a_missing_room_keeps_the_agent_in_place() {
    let mut s = Ship::new("harbor");
    s.rooms.connect("harbor", "void", "nowhere");
    s.run("go void");
    assert_eq!(s.agent.room_id, "harbor");
}

#[test]
fn room_and_gauge_permissions_are_enforced() {
    let mut s = Ship::new("harbor");
    s.rooms.get_room_mut("bridge").unwrap().min_permission = PermissionLevel::Captain;
    s.run("go bridge");
    assert_eq!(s.agent.room_id, "harbor");
    let mut s = Ship::new("engineering");
    s.agent.permission = PermissionLevel::Greenhorn;
    s.run("gauge cpu 95");
    assert_eq!(s.gauge("engineering", "cpu").value, 0.0);
}

#[test]
fn map_shows_every_room_and_input_is_trimmed() {
    let mut s = Ship::new("harbor");
    let map = s.run("  map\n");
    assert!(
        map.contains("Engineering") && map.contains("Sensor Bay"),
        "{map}"
    );
}

#[test]
fn ratings_outside_one_to_five_are_refused() {
    let mut s = Ship::new("harbor");
    assert!(!s.run("feedback 0 bad").contains("recorded"));
    assert!(!s.run("feedback 9 good").contains("recorded"));
}

#[test]
fn a_mailbox_that_was_read_takes_mail_again() {
    use holodeck_core::{Agent, CombatEngine, CommsSystem, ManualLibrary};
    let mut rooms = holodeck_core::room::RoomGraph::new();
    rooms.build_default_ship();
    let mut comms = CommsSystem::new();
    let mut combat = CombatEngine::new();
    let mut manuals = ManualLibrary::new();
    let mut a = Agent::new("a", "harbor");
    let mut b = Agent::new("b", "harbor");
    let mut run = |agent: &mut Agent, text: &str| {
        agent
            .handle_command(text, &mut rooms, &mut comms, &mut combat, &mut manuals, &[])
            .0
    };
    for _ in 0..1000 {
        run(&mut a, "tell b hi");
    }
    assert!(run(&mut a, "tell b more").contains("full"));
    run(&mut b, "mail");
    assert!(run(&mut a, "tell b again").starts_with("You tell"));
    assert!(run(&mut b, "mail").contains("again"));
}

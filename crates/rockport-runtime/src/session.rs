//! Explicit 120 Hz lifecycle. No wall-clock debt is retained across pause/resume.
use bevy_ecs::{prelude::*, schedule::ExecutorKind};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, SceneUpdate};
use rockport_document::Document;
use std::collections::BTreeMap;
use uuid::Uuid;

pub const FIXED_DT: f64 = 1.0 / 120.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionState {
    Running,
    Paused,
    Stopped,
}
#[derive(Resource, Default)]
struct Tick(u64);
#[derive(Resource, Default)]
struct PendingInput(DrivingInput);
struct Host<D: Driver>(D);
#[derive(Component)]
pub struct PersistentIdentity(pub Uuid);
#[derive(Component)]
pub struct AuthoredEntity(pub rockport_document::Entity);

fn step<D: Driver>(
    mut host: NonSendMut<Host<D>>,
    input: Res<PendingInput>,
    mut tick: ResMut<Tick>,
) {
    host.0.step(input.0, FIXED_DT as f32);
    tick.0 += 1;
}
pub struct RuntimeSession<D: Driver> {
    _driver: std::marker::PhantomData<D>,
    world: World,
    schedule: Schedule,
    state: SessionState,
    accumulator: f64,
    identities: BTreeMap<Uuid, bevy_ecs::entity::Entity>,
    generation: Uuid,
    shifts: std::collections::VecDeque<i8>,
}
#[derive(Clone, Debug)]
pub struct RuntimeInspectionSnapshot {
    pub generation: Uuid,
    pub ticks: u64,
    pub simulated_seconds: f64,
    pub state: SessionState,
    pub entities: usize,
}
impl<D: Driver> RuntimeSession<D> {
    pub fn new(mut driver: D, document: &Document) -> Result<Self, String> {
        document.validate()?;
        driver.presentation_started();
        let mut world = World::new();
        world.insert_non_send_resource(Host(driver));
        world.insert_resource(Tick::default());
        world.insert_resource(PendingInput::default());
        let mut identities = BTreeMap::new();
        for layer in document.layers.values().filter(|l| l.include_in_play) {
            for entity in &layer.entities {
                let id = world
                    .spawn((
                        PersistentIdentity(entity.id),
                        AuthoredEntity(entity.clone()),
                    ))
                    .id();
                identities.insert(entity.id, id);
            }
        }
        let mut schedule = Schedule::default();
        schedule.set_executor_kind(ExecutorKind::SingleThreaded);
        schedule.add_systems(step::<D>);
        Ok(Self {
            _driver: std::marker::PhantomData,
            world,
            schedule,
            state: SessionState::Running,
            accumulator: 0.,
            identities,
            generation: Uuid::new_v4(),
            shifts: std::collections::VecDeque::new(),
        })
    }
    pub fn pause(&mut self) {
        if self.state == SessionState::Running {
            self.state = SessionState::Paused;
            self.accumulator = 0.;
            self.shifts.clear();
            self.world.resource_mut::<PendingInput>().0 = DrivingInput::default();
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .presentation_paused(true);
        }
    }
    pub fn resume(&mut self) {
        if self.state == SessionState::Paused {
            self.accumulator = 0.;
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .presentation_paused(false);
            self.state = SessionState::Running;
        }
    }
    pub fn stop(&mut self) {
        if self.state != SessionState::Stopped {
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .presentation_paused(true);
            self.world.remove_non_send_resource::<Host<D>>();
            self.world.clear_entities();
            self.identities.clear();
            self.state = SessionState::Stopped;
            self.accumulator = 0.;
        }
    }
    pub fn advance(&mut self, elapsed: f64, mut input: DrivingInput) -> u32 {
        if self.state != SessionState::Running {
            return 0;
        }
        if input.shift_delta != 0 {
            self.shifts.push_back(input.shift_delta);
        }
        self.accumulator += if elapsed.is_finite() {
            elapsed.clamp(0., 0.1)
        } else {
            0.
        };
        let mut count = 0;
        while self.accumulator + 1e-10 >= FIXED_DT && count < 12 {
            input.shift_delta = self.shifts.pop_front().unwrap_or(0);
            self.world.resource_mut::<PendingInput>().0 = input;
            self.schedule.run(&mut self.world);
            input.shift_delta = 0;
            self.accumulator = (self.accumulator - FIXED_DT).max(0.);
            count += 1;
        }
        if count == 12 {
            self.accumulator = 0.;
        }
        count
    }
    pub fn step_once(&mut self) -> Result<(), String> {
        if self.state != SessionState::Paused {
            return Err("Step requires Pause".into());
        }
        self.world.resource_mut::<PendingInput>().0 = DrivingInput::default();
        self.schedule.run(&mut self.world);
        Ok(())
    }
    /// Called after the renderer has admitted streaming updates, once per frame.
    pub fn present(&mut self, ticks: u32) {
        if self.state == SessionState::Running || (self.state == SessionState::Paused && ticks > 0) {
            let fraction = if self.state == SessionState::Paused { 1. } else { (self.accumulator / FIXED_DT) as f32 };
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .present_interpolated(ticks as f32 * FIXED_DT as f32, fraction);
        }
    }
    pub fn scene_updates(&mut self) -> Vec<SceneUpdate> {
        if self.state == SessionState::Stopped {
            Vec::new()
        } else {
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .take_scene_updates()
        }
    }
    pub fn sectors_ready(&mut self, ids: &[u32]) {
        if self.state != SessionState::Stopped {
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .sectors_ready(ids);
        }
    }
    pub fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.world
            .get_non_send_resource::<Host<D>>()
            .map(|host| host.0.residency_scene_updates())
            .unwrap_or_default()
    }
    pub fn rendered_props(&mut self, instances: &[(u32, usize)]) {
        if self.state != SessionState::Stopped {
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .rendered_props(instances);
        }
    }
    pub fn weather_audio(&mut self, sample: nfsmw_render::weather::WeatherSample) {
        if self.state == SessionState::Running {
            self.world
                .non_send_resource_mut::<Host<D>>()
                .0
                .weather_audio(sample);
        }
    }
    pub fn frame(&self) -> Option<DrivingFrame> {
        self.world
            .get_non_send_resource::<Host<D>>()
            .map(|d| d.0.frame())
    }
    pub fn hud_assets(&self) -> Option<nfsmw_render::hud::HudAssets> {
        self.world
            .get_non_send_resource::<Host<D>>()
            .and_then(|d| d.0.hud_assets())
    }
    pub fn hud_frame(&self) -> nfsmw_render::hud::HudState {
        self.world
            .get_non_send_resource::<Host<D>>()
            .map(|d| d.0.hud_frame())
            .unwrap_or_default()
    }
    pub fn inspect(&self) -> RuntimeInspectionSnapshot {
        let ticks = self.world.resource::<Tick>().0;
        RuntimeInspectionSnapshot {
            generation: self.generation,
            ticks,
            simulated_seconds: ticks as f64 * FIXED_DT,
            state: self.state,
            entities: self.identities.len(),
        }
    }
}
impl<D: Driver> Drop for RuntimeSession<D> {
    fn drop(&mut self) {
        self.stop();
    }
}

fn observe_career(mut host: NonSendMut<Host<crate::drive::Drive>>, mut trial: NonSendMut<crate::career::Trial>) {
    trial.tick(&mut host.0);
}

impl RuntimeSession<crate::drive::Drive> {
    pub fn cinematic_meshes(&self) -> Vec<Vec<usize>> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .map(|host|host.0.cinematic_meshes()).unwrap_or_default()
    }
    pub fn attach_career(&mut self, trial: crate::career::Trial) -> Result<(), String> {
        if self.inspect().ticks != 0 || self.career().is_some() {
            return Err("Attach a career only once, before the first simulation tick".into());
        }
        self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>()
            .ok_or("No live driver")?.0.attach_career(&trial)?;
        self.world.insert_non_send_resource(trial);
        self.schedule.add_systems(observe_career.after(step::<crate::drive::Drive>));
        Ok(())
    }
    pub fn career(&self) -> Option<&crate::career::Trial> {
        self.world.get_non_send_resource::<crate::career::Trial>()
    }
    pub fn set_stream_horizon(&mut self, seconds: f32) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.set_stream_horizon(if seconds.is_finite() { seconds.clamp(2., 5.) } else { 3. });
        }
    }
    /// Share the camera and bridge navigator. Event guidance always takes priority.
    pub fn set_waypoint(&mut self, position: Option<glam::Vec3>) -> Result<(), String> {
        let mut t = self.world.get_non_send_resource_mut::<crate::career::Trial>()
            .ok_or("No active drive")?;
        if !matches!(t.activity, crate::career::Activity::Roam(_))
            || position.is_some_and(|v| !v.is_finite()) {
            return Err("Choose a destination in free roam".into());
        }
        t.waypoint = position;
        Ok(())
    }
    /// Advance the ledger at a free-roam checkpoint without replacing the
    /// driver's world, pending HUD summary, traffic or vehicle dynamics.
    pub fn continue_roam(&mut self, book:&crate::career::Book, profile:&crate::career::Profile) -> Result<(), String> {
        use crate::career::Activity;
        let previous=self.career().ok_or("No active drive")?;
        if !matches!(previous.activity, Activity::Roam(_)) || !previous.report.as_ref().is_some_and(|r|r.won) {
            return Err("No free roam checkpoint".into());
        }
        let mut next=profile.launch(book,Activity::Roam(None))?;
        next.waypoint = previous.waypoint;
        next.after_escape();
        self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>()
            .ok_or("No live driver")?.0.attach_career(&next)?;
        self.world.insert_non_send_resource(next);
        Ok(())
    }
    pub fn streaming_ready(&self) -> bool {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .is_some_and(|host| host.0.streaming_ready())
    }
    pub fn in_post_race_chase(&self) -> bool {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .is_some_and(|host| host.0.in_post_race_chase())
    }
    pub fn race_status(&self) -> Option<crate::racing::Status> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.race_status()
    }

    pub fn reset_race(&mut self) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            if host.0.race.is_some() {
                host.0.reset();
                self.shifts.clear();
            }
        }
    }

    pub fn modern_chase(&self) -> bool {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .is_some_and(|host| host.0.modern_chase())
    }

    pub fn set_modern_chase(&mut self, enabled: bool) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.set_modern_chase(enabled);
        }
    }

    pub fn set_submix(&mut self, engine: f32, effects: f32, scanner: f32) {
        if let Some(host) = self.world.get_non_send_resource::<Host<crate::drive::Drive>>() {
            host.0.set_submix(engine, effects, scanner);
        }
    }

    pub fn stabilize_camera(&mut self, enabled: bool) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.stabilize_camera(enabled);
        }
    }

    pub fn pursuit_diagnostics(&self) -> Option<crate::pursuit_director::Diagnostics> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.pursuit_diagnostics()
    }

    pub fn force_heat_escalation(&mut self) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.force_heat_escalation();
        }
    }

    pub fn request_reinforcement(&mut self) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.request_reinforcement();
        }
    }

    pub fn ambient_police_status(&self) -> Option<crate::police_spawn::Status> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.ambient_police_status()
    }

    pub fn police_debug(&self) -> impl Iterator<Item = crate::police_driving::DebugView<'_>> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .into_iter().flat_map(|host| host.0.police_debug())
    }

    pub fn pursuit_status(&self) -> Option<crate::pursuit_grounds::Status> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.pursuit_status()
    }

    pub fn reset_pursuit_vehicle(&mut self) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            if host.0.pursuit_status().is_some() || host.0.police_debug().next().is_some() {
                host.0.reset();
                self.shifts.clear();
            }
        }
    }

    pub fn set_pursuit_equipment(&mut self, lights: bool, siren: bool) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.set_pursuit_equipment(lights, siren);
        }
    }

    pub fn traffic_models(&self) -> impl Iterator<Item = crate::traffic_population::ModelStats> + '_ {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .into_iter().flat_map(|host| host.0.traffic_models())
    }

    pub fn traffic_region(&self) -> Option<&str> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.traffic_region()
    }
    pub fn traffic_population(&self) -> crate::traffic_population::Diagnostics {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .map_or_else(Default::default, |host| host.0.traffic_population())
    }

    pub fn traffic_decisions(&self) -> impl Iterator<Item = crate::npc_motion::TrafficDecision> + '_ {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()
            .into_iter().flat_map(|host| host.0.traffic_decisions())
    }

    pub fn traffic_effect_controls(&self) -> Option<(bool, bool)> {
        self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?.0.traffic_effect_controls()
    }

    pub fn set_traffic_effects(&mut self, audio: bool, visuals: bool, action: crate::traffic_grounds::EffectPreview) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.set_traffic_effects(audio, visuals, action);
        }
    }

    pub fn civilian_trajectory(&self) -> Option<[glam::Vec3; 3]> {
        let host = self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?;
        let target = host.0.civilian_target()?;
        let state = host.0.vehicle.state;
        Some([state.position, state.position + state.velocity * 0.75, target.point])
    }

    pub fn civilian_inspection(&self) -> Option<(bool, Option<crate::npc_motion::RouteTarget>, String)> {
        let host = self.world.get_non_send_resource::<Host<crate::drive::Drive>>()?;
        Some((host.0.civilian_autonomy()?, host.0.civilian_target(), host.0.telemetry()))
    }

    pub fn set_civilian_autonomy(&mut self, autonomous: bool) {
        if let Some(mut host) = self.world.get_non_send_resource_mut::<Host<crate::drive::Drive>>() {
            host.0.set_civilian_autonomy(autonomous);
        }
    }
    pub fn impact_snapshot(&self) -> Option<serde_json::Value> {
        self.world
            .get_non_send_resource::<Host<crate::drive::Drive>>()?
            .0
            .props
            .impact_snapshot()
    }

    pub fn prop_inspection(&self) -> Vec<String> {
        self.world
            .get_non_send_resource::<Host<crate::drive::Drive>>()
            .map(|host| host.0.props.inspection())
            .unwrap_or_default()
    }
    /// Snapshot the isolated runtime without advancing its schedule, including while paused.
    pub fn collision_inspection(
        &self,
        geometry: bool,
        radius: f32,
    ) -> crate::collision_inspection::CollisionInspection {
        let Some(host) = self
            .world
            .get_non_send_resource::<Host<crate::drive::Drive>>()
        else {
            return Default::default();
        };
        let mut snapshot = if geometry {
            crate::collision_inspection::CollisionInspection::geometry(
                &host.0.world,
                host.0.vehicle.state.position,
                radius,
            )
        } else {
            Default::default()
        };
        snapshot.capture_vehicle(&host.0.vehicle);
        snapshot
    }
}

/// Adapts the legacy desktop host to the same isolated ECS session as the editor.
/// The desktop already supplies fixed ticks; this adapter adds no wall-clock debt.
pub struct SessionDriver<D: Driver> {
    session: RuntimeSession<D>,
    pending_presentation_ticks: u32,
}
impl<D: Driver> SessionDriver<D> {
    pub fn new(driver: D, document: &Document) -> Result<Self, String> {
        Ok(Self {
            session: RuntimeSession::new(driver, document)?,
            pending_presentation_ticks: 0,
        })
    }

    fn driver(&self) -> &D {
        &self.session.world.non_send_resource::<Host<D>>().0
    }
}
impl<D: Driver> Driver for SessionDriver<D> {
    fn toggle_chase_camera(&mut self) {
        self.session.world.non_send_resource_mut::<Host<D>>().0.toggle_chase_camera();
    }
    fn player_name(&self) -> &'static str {
        self.driver().player_name()
    }
    fn player_meshes(&self) -> std::ops::Range<usize> {
        self.driver().player_meshes()
    }
    fn player_suspension_rest(&self) -> f32 {
        self.driver().player_suspension_rest()
    }
    fn career(&self) -> Option<nfsmw_render::menu::Career> {
        self.driver().career()
    }
    fn reset(&mut self) {
        self.session
            .world
            .non_send_resource_mut::<Host<D>>()
            .0
            .reset();
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        debug_assert_eq!(dt, FIXED_DT as f32);
        self.pending_presentation_ticks += self.session.advance(FIXED_DT, input);
    }
    fn frame(&self) -> DrivingFrame {
        self.session.frame().expect("active desktop session")
    }
    fn presentation_paused(&mut self, paused: bool) {
        self.pending_presentation_ticks = 0;
        if paused {
            self.session.pause();
        } else {
            self.session.resume();
        }
    }
    fn update_visuals(&mut self, dt: f32) {
        self.present_interpolated(dt, 1.);
    }
    fn present_interpolated(&mut self, _dt: f32, fraction: f32) {
        if self.session.state == SessionState::Running {
            let ticks = std::mem::take(&mut self.pending_presentation_ticks);
            self.session.world.non_send_resource_mut::<Host<D>>().0
                .present_interpolated(ticks as f32 * FIXED_DT as f32, fraction);
        }
    }
    fn hud_assets(&self) -> Option<nfsmw_render::hud::HudAssets> {
        self.session.hud_assets()
    }
    fn hud_frame(&self) -> nfsmw_render::hud::HudState {
        self.session.hud_frame()
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.session.sectors_ready(ids);
    }
    fn rendered_props(&mut self, instances: &[(u32, usize)]) {
        self.session.rendered_props(instances);
    }
    fn weather_audio(&mut self, sample: nfsmw_render::weather::WeatherSample) {
        self.session.weather_audio(sample);
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        self.session.scene_updates()
    }
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.session.residency_scene_updates()
    }
    fn telemetry(&self) -> String {
        self.driver().telemetry()
    }
    fn status(&self) -> &'static str {
        self.driver().status()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};
    #[derive(Default)]
    struct State {
        ticks: u64,
        visual_time: f32,
        rain: f32,
        paused: bool,
        inputs: Vec<DrivingInput>,
        drops: u32,
    }
    struct Mock(Rc<RefCell<State>>);
    impl Drop for Mock {
        fn drop(&mut self) {
            self.0.borrow_mut().drops += 1;
        }
    }
    impl Driver for Mock {
        fn reset(&mut self) {}
        fn step(&mut self, input: DrivingInput, dt: f32) {
            assert_eq!(dt, 1. / 120.);
            let mut s = self.0.borrow_mut();
            s.ticks += 1;
            s.inputs.push(input);
        }
        fn frame(&self) -> DrivingFrame {
            panic!("not needed by lifecycle tests")
        }
        fn update_visuals(&mut self, dt: f32) {
            self.0.borrow_mut().visual_time += dt;
        }
        fn presentation_paused(&mut self, p: bool) {
            self.0.borrow_mut().paused = p;
        }
        fn weather_audio(&mut self, sample: nfsmw_render::weather::WeatherSample) {
            self.0.borrow_mut().rain = sample.intensity;
        }
    }
    #[test]
    fn desktop_weather_publication_follows_session_lifecycle() {
        let state = Rc::new(RefCell::new(State::default()));
        let mut host = SessionDriver::new(Mock(state.clone()), &Document::default()).unwrap();
        let sample = |intensity| nfsmw_render::weather::WeatherSample {
            intensity,
            ..Default::default()
        };
        host.weather_audio(sample(0.5));
        host.presentation_paused(true);
        host.weather_audio(sample(0.1));
        assert_eq!(state.borrow().rain, 0.5);
        host.presentation_paused(false);
        host.weather_audio(sample(0.9));
        host.session.stop();
        host.weather_audio(sample(0.));
        assert_eq!(state.borrow().rain, 0.9);
    }
    #[test]
    fn exactly_one_hundred_neutral_steps_and_no_pause_debt() {
        let state = Rc::new(RefCell::new(State::default()));
        let mut session = RuntimeSession::new(Mock(state.clone()), &Document::default()).unwrap();
        session.pause();
        assert_eq!(session.advance(60., DrivingInput::default()), 0);
        for _ in 0..100 {
            session.step_once().unwrap();
            session.present(1);
        }
        assert_eq!(session.inspect().ticks, 100);
        assert!(state.borrow().paused);
        assert!(state
            .borrow()
            .inputs
            .iter()
            .all(|i| i.throttle == 0. && i.shift_delta == 0));
        session.resume();
        assert_eq!(session.advance(0., DrivingInput::default()), 0);
        assert!(!state.borrow().paused);
        session.stop();
        assert_eq!(state.borrow().drops, 1);
        assert!(session.frame().is_none());
    }
    #[test]
    fn twenty_sessions_release_the_driver() {
        let state = Rc::new(RefCell::new(State::default()));
        for _ in 0..20 {
            let _session = RuntimeSession::new(Mock(state.clone()), &Document::default()).unwrap();
        }
        assert_eq!(state.borrow().drops, 20);
    }
}

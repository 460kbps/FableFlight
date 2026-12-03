//! The world's smaller touches with real data behind them: the
//! lighthouses (lighthouses.rs), the floodlit stadiums and pitches
//! (stadiums.rs) and the harvest on the fields (harvest.rs) round the
//! camera, their census, and the camera helper for looking at them
//! (--detail-view).

use crate::*;

impl Game {
    pub(crate) fn details_level(&self) -> graphics::Level {
        self.details_level.unwrap_or(self.gfx_eff.details)
    }

    /// Gathers the lighthouses and the stadiums round the camera and stands
    /// them on the ground (`dt`: wall-clock seconds, as the terrain streams
    /// in while the game is held or paused).
    pub(crate) fn step_details(&mut self, dt: f64) {
        let level = self.details_level();
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| (g.h, g.water));
        self.lighthouses.step(dt, self.prev_cam, level, &ground);
        let ground_h = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        let dark = geo::enu(self.prev_cam).2.dot(self.sun_dir()) < 0.02;
        self.stadiums.step(dt, self.prev_cam, level, &self.src, dark, self.doy, self.utc, &ground_h);
    }

    /// The farming year at `p` as the terrain shader has it (season.rs `fields`).
    pub(crate) fn field_year(&self, p: DVec3) -> [f32; 4] {
        let (la, lo, _) = geo::pos_to_lla(p);
        season::fields(la.to_degrees(), lo.to_degrees(), self.doy, self.utc, self.details_level() != graphics::Level::Off)
    }

    /// The combines and ploughs at work on the fields round the camera (`dt` game seconds).
    pub(crate) fn step_harvest(&mut self, dt: f64) {
        let level = self.details_level();
        let fields = self.field_year(self.prev_cam);
        let (world, wx, time) = (&self.world, &self.wx, self.time);
        let rain = |p: DVec3| wx.rain_at(p, 0.0, time);
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        self.harvest.step(dt, self.prev_cam, level, &self.src, fields, &rain, &ground);
    }

    /// The farm machines in view, their lamps at dusk, and the fields' work
    /// done for the terrain (Globals `harvest`).
    pub(crate) fn harvest_instances(&mut self, cam: DVec3, sun_up: f64, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>, globals: &mut [[f32; 4]; 3 * harvest::SLOTS]) {
        let level = self.details_level();
        if level == graphics::Level::Off {
            return;
        }
        // (Dust off a dry field: no rain about, and none lately.)
        let dry = self.wx.rain_at(cam, 0.0, self.time) < 0.01 && self.wx.deck < 0.05;
        let world = &self.world;
        let ground = |la: f64, lo: f64| world.terrain_ground(la, lo).map(|g| g.h);
        self.harvest.instances(cam, level, sun_up < 0.1, dry, &|rel, r| world.in_view(rel, r), &ground, insts, lights);
        self.harvest.globals(cam, globals);
    }

    /// The towers and masts in view and their lights (`sun_up`: sine of the
    /// sun's elevation at the camera); the stadiums' floodlights that light
    /// the ground go to `stadium_floods`.
    pub(crate) fn detail_instances(&mut self, cam: DVec3, sun_up: f64, insts: &mut Vec<(u32, render::Inst)>, lights: &mut Vec<airfield::Light>) {
        let level = self.details_level();
        let mut floods = std::mem::take(&mut self.stadium_floods);
        floods.clear();
        if level != graphics::Level::Off {
            let world = &self.world;
            self.lighthouses.instances(cam, self.time, level, sun_up < 0.05, &|rel, r| world.in_view(rel, r), insts, lights);
            self.stadiums.instances(cam, level, &|rel, r| world.in_view(rel, r), insts, lights, &mut floods);
        }
        self.stadium_floods = floods;
    }

    /// The census for each scripted shot.
    pub(crate) fn log_details(&self) {
        if self.night_cars > 0 {
            log::info!("car lights at night: {} sprites", self.night_cars);
        }
        let (sn, slit) = self.stadiums.census();
        if sn > 0 {
            log::info!("stadiums and floodlit pitches {sn} near, {slit} lit ({} masts drawn, {} ground floodlights)", self.stadiums.drawn.2, self.stadium_floods.len());
        }
        let (fields, worked) = self.harvest.count();
        if fields > 0 {
            let d = self.harvest.drawn;
            let (dh, dp, hr) = self.harvest.due;
            log::info!("harvest: {fields} fields near, {dh} to harvest and {dp} to plough today (from {hr:.1} h), {worked} strips at work ({} combines, {} tractors drawn, nearest {:.0} m)", d.2, d.3, if d.4 < 1e9 { d.4 } else { -1.0 });
        }
        let (n, standing, nearest) = self.lighthouses.census(self.prev_cam);
        if n > 0 {
            log::info!("lighthouses {n} near ({standing} standing, nearest {nearest:.0} m; {} towers and {} lights drawn)", self.lighthouses.drawn.0, self.lighthouses.drawn.1);
        }
    }

    /// --detail-view: where to look from and at, and which way is up, for
    /// the nearest of a kind (0 a lighthouse's lamp, 1 a stadium's or a
    /// floodlit pitch's middle, 2 a stop line at traffic signals, 3 a combine
    /// at work, 4 a tractor ploughing).
    pub(crate) fn detail_view_target(&mut self) -> Option<(DVec3, DVec3, DVec3)> {
        let [kind, yaw, pitch, dist] = self.detail_view?;
        // (The nearest to where the aircraft is when one is first found;
        // then the camera stays on it as the aircraft flies on.)
        let from = self.detail_at.unwrap_or(self.plane.pos);
        let at = match kind as i32 {
            0 => self.lighthouses.view_target(from).map(|(p, _)| p)?,
            1 => self.stadiums.view_target(from, false).map(|(p, _)| p)?,
            2 => self.world.nearest_signal(from).map(|(p, _)| p)?,
            k @ (3 | 4) => {
                let world = &self.world;
                let work = if k == 3 { harvest::Work::Harvest } else { harvest::Work::Plough };
                // (This one follows the machine as it works.)
                let p = self.harvest.view_target(from, work, &|la, lo| world.terrain_ground(la, lo).map(|g| g.h))?;
                let (e, n, u) = geo::enu(p);
                let (y, pt) = (yaw.to_radians(), pitch.to_radians());
                let cam = p + (e * y.sin() * pt.cos() + n * y.cos() * pt.cos() + u * pt.sin()) * dist;
                return Some((cam, (p - cam).normalize(), u));
            }
            _ => return None,
        };
        self.detail_at = Some(at);
        let (e, n, u) = geo::enu(at);
        let (y, p) = (yaw.to_radians(), pitch.to_radians());
        let cam = at + (e * y.sin() * p.cos() + n * y.cos() * p.cos() + u * p.sin()) * dist;
        Some((cam, (at - cam).normalize(), u))
    }
}

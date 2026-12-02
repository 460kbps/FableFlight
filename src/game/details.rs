//! The world's smaller touches with real data behind them: the
//! lighthouses (lighthouses.rs) and the floodlit stadiums and pitches
//! (stadiums.rs) round the camera, their census, and the camera helper for
//! looking at them (--detail-view).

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
        let (n, standing, nearest) = self.lighthouses.census(self.prev_cam);
        if n > 0 {
            log::info!("lighthouses {n} near ({standing} standing, nearest {nearest:.0} m; {} towers and {} lights drawn)", self.lighthouses.drawn.0, self.lighthouses.drawn.1);
        }
    }

    /// --detail-view: where to look from and at, and which way is up, for
    /// the nearest of a kind (0 a lighthouse's lamp, 1 a stadium's or a
    /// floodlit pitch's middle, 2 a stop line at traffic signals).
    pub(crate) fn detail_view_target(&mut self) -> Option<(DVec3, DVec3, DVec3)> {
        let [kind, yaw, pitch, dist] = self.detail_view?;
        // (The nearest to where the aircraft is when one is first found;
        // then the camera stays on it as the aircraft flies on.)
        let from = self.detail_at.unwrap_or(self.plane.pos);
        let at = match kind as i32 {
            0 => self.lighthouses.view_target(from).map(|(p, _)| p)?,
            1 => self.stadiums.view_target(from, false).map(|(p, _)| p)?,
            2 => self.world.nearest_signal(from).map(|(p, _)| p)?,
            _ => return None,
        };
        self.detail_at = Some(at);
        let (e, n, u) = geo::enu(at);
        let (y, p) = (yaw.to_radians(), pitch.to_radians());
        let cam = at + (e * y.sin() * p.cos() + n * y.cos() * p.cos() + u * p.sin()) * dist;
        Some((cam, (at - cam).normalize(), u))
    }
}

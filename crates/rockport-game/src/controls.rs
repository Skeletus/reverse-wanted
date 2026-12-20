use super::*;
fn cycle(i: usize, d: isize, n: usize) -> usize {
    (i as isize + d).rem_euclid(n.max(1) as isize) as usize
}
fn grid(i: usize, n: usize, cols: usize, nav: Nav) -> usize {
    if n == 0 {
        return 0;
    }
    match nav {
        Nav::Left => cycle(i, -1, n),
        Nav::Right => cycle(i, 1, n),
        Nav::Up | Nav::Down => {
            let row = cycle(
                i / cols,
                if nav == Nav::Down { 1 } else { -1 },
                n.div_ceil(cols),
            );
            (row * cols + i % cols).min(n - 1)
        }
        _ => i,
    }
}
impl Game {
    pub fn execute(&mut self, cmd: Cmd) {
        if let Err(e) = self.command(cmd) {
            self.message(e)
        }
    }
    fn move_to(&mut self, i: usize) {
        if i != self.focus {
            self.focus = i;
            self.moved = self.time;
            self.settings.cue(Cue::Move);
            if self.page == Page::Map {
                if let Some(map) = &mut self.map {
                    if let Some((j, _)) = map
                        .marks
                        .iter()
                        .enumerate()
                        .filter(|(_, m)| m.matches(map.filter))
                        .nth(i)
                    {
                        map.select(j);
                    }
                }
            }
        }
    }
    fn command(&mut self, cmd: Cmd) -> Result<(), String> {
        use Cmd::*;
        if self.settings.binding() {
            if matches!(cmd, Back) {
                self.settings.capture(KeyCode::Escape);
            }
            return Ok(());
        }
        if self.dialog.is_some() {
            match cmd {
                Back => {
                    self.dialog = None;
                    self.settings.cue(Cue::Back);
                }
                Choose(i) | Move(i) => {
                    self.dialog.as_mut().unwrap().yes = i == 1;
                    if matches!(cmd, Choose(_)) {
                        self.command(Accept)?;
                    }
                }
                Accept => {
                    let d = self.dialog.take().unwrap();
                    if d.yes {
                        if let Some(c) = d.accept {
                            self.settings.cue(Cue::Select);
                            self.command(c)?;
                        }
                    }
                }
                _ => (),
            }
            return Ok(());
        }
        match cmd {
            Open(p) => self.open(p),
            Back => {
                self.settings.cue(Cue::Back);
                self.back()?;
            }
            Move(i) => self.move_to(i),
            Choose(i) => {
                self.move_to(i);
                self.command(Accept)?;
            }
            Accept => {
                let Some(row) = self.rows().get(self.focus).cloned() else {
                    return self.back();
                };
                if !row.enabled {
                    if matches!(self.page, Page::Garage(_)) && !row.help.is_empty() {
                        // A disabled garage row already shows the reason next to the car.
                        self.settings.cue(Cue::Back);
                    } else if !row.help.is_empty() {
                        self.toast(row.help)
                    } else {
                        self.toast("Unavailable during this chapter or drive")
                    };
                    return Ok(());
                }
                self.settings.cue(Cue::Select);
                if let Some(question) = row.confirm {
                    self.ask(question, row.cmd);
                } else {
                    self.command(row.cmd)?;
                }
            }
            Tab(i) => {
                let p = match self.page {
                    Page::Hub(_) => Page::Hub(i),
                    Page::Settings(_) => Page::Settings(i),
                    _ => return Ok(()),
                };
                self.settings.cue(Cue::Move);
                self.change(p, 0);
            }
            Pick(n, series) => {
                self.load(&n)?;
                if series {
                    self.root_page(Page::Main);
                    self.open(Page::Challenges);
                } else {
                    self.hub();
                }
            }
            Create(series) => {
                let n = self.text.trim().to_owned();
                let mut slot = Slot::new(&self.dir, &n)?;
                let p = Profile::new(&self.book, n, uuid::Uuid::new_v4().as_u128() as u64);
                slot.save(&self.book, &p)?;
                self.slot = Some(slot);
                self.profile = p;
                self.names = names(&self.dir)?;
                if series {
                    self.root_page(Page::Main);
                    self.open(Page::Challenges);
                } else {
                    self.hub();
                    self.start(Activity::Story, false)?;
                }
            }
            Erase => {
                self.text.pop();
            }
            Letter(c) => {
                if self.text.len() < 24 && (c.is_ascii_alphanumeric() || matches!(c, '_' | '-')) {
                    self.text.push(c);
                }
            }
            Unlock => {
                let next = self.profile.act(
                    &self.book,
                    rockport_runtime::career::Action::Unlock(self.text.clone()),
                )?;
                self.commit(next, None)?;
                self.back()?;
                self.toast("Challenge unlocked");
            }
            Run(a) => self.start(a, false)?,
            Marker(i) => {
                let m = &self.map.as_ref().ok_or("Map unavailable")?.marks[i];
                self.start(m.activity.clone(), false)?;
            }
            Filter(i) => {
                if let Some(m) = &mut self.map {
                    m.filter = i;
                    self.focus = 0;
                    self.moved = self.time;
                }
            }
            Waypoint => {
                let row = self
                    .rows()
                    .get(self.focus)
                    .cloned()
                    .ok_or("Choose a destination")?;
                let Marker(i) = row.cmd else { return Ok(()) };
                if !row.enabled {
                    return Err("Destination is locked".into());
                }
                let pos = self.map.as_ref().unwrap().marks[i].position;
                let clear = self.waypoint.as_ref().is_some_and(|(_, p)| pos == *p);
                if self.roam() {
                    self.session
                        .as_mut()
                        .unwrap()
                        .set_waypoint((!clear).then_some(pos))?;
                    self.resume();
                } else {
                    self.start(Activity::Roam(None), false)?;
                    self.loading.as_mut().unwrap().trial.set_destination(pos)?;
                }
                self.waypoint = (!clear).then_some((row.title, pos));
            }
            Read(id) => {
                if !self.profile.read_messages.contains(&id) {
                    let next = self
                        .profile
                        .act(&self.book, rockport_runtime::career::Action::Read(id))?;
                    self.commit(next, None)?;
                }
                self.open(Page::Letter(id))
            }
            Action(a) => {
                let manage = matches!(self.page, Page::Garage(garage::Page::Manage(_)));
                let tuning = matches!(self.page, Page::Garage(garage::Page::Tuning));
                let chosen = if let rockport_runtime::career::Action::Choose(k) = &a {
                    self.book
                        .rank(self.profile.rank)
                        .and_then(|r| r.rewards.get(*k))
                        .map(menu::prize)
                } else {
                    None
                };
                let next = self.profile.act(&self.book, a)?;
                let hub =
                    self.profile.stage != next.stage && !matches!(next.stage, Stage::Markers(_));
                self.commit(next, None)?;
                // A new loadout invalidates the paused world's immutable vehicle and wallet.
                self.session = None;
                self.waypoint = None;
                if hub {
                    self.hub();
                } else {
                    if manage {
                        self.back()?;
                    }
                    self.focus = self.focus.min(self.rows().len().saturating_sub(1));
                }
                if !tuning {
                    self.toast(
                        chosen.map_or_else(
                            || "Garage saved".into(),
                            |s| format!("Claimed   /   {s}"),
                        ),
                    );
                }
            }
            SkipSong => self.settings.skip_song(),
            Edit if self.page == Page::Settings(settings::TRAX) => self.settings.listen(self.focus),
            Edit | Adjust(_) => {
                let delta = match cmd {
                    Adjust(d) => d,
                    _ => 0,
                };
                if self.page.browsing_cars() {
                    self.showroom_angle =
                        cycle(self.showroom_angle as usize, delta as isize, 8) as u8;
                    self.settings.cue(Cue::Move);
                } else if let Page::Garage(garage::Page::Tuning) = self.page {
                    if self.rows().get(self.focus).is_some_and(|row| row.enabled) {
                        if let Some(a) = self
                            .profile
                            .current()
                            .and_then(|ride| garage::adjust(ride, self.focus, delta))
                        {
                            self.command(Action(a))?;
                            self.settings.cue(Cue::Move);
                        }
                    }
                } else if let Page::Settings(tab) = self.page {
                    self.settings.adjust(tab, self.focus, delta);
                    self.apply = true;
                } else if let Page::Map = self.page {
                    if let Some(m) = &mut self.map {
                        m.scale(delta as f32);
                    }
                }
            }
            Stop => self.stop(),
            Resume => self.resume(),
            Home => {
                self.session = None;
                self.waypoint = None;
                self.media.skip();
                self.root_page(Page::Main);
                self.names = names(&self.dir)?;
            }
            Again => {
                let a = self.trial().ok_or("No active event")?.activity.clone();
                self.start(a, true)?;
            }
            Save => self.settle(),
            Next => self.start(Activity::Story, false)?,
            Call(id) => self.call(id),
            Credits => self.media.play("credits")?,
            Quit => self.exit = true,
            Inspect(s) => self.message(s),
        }
        Ok(())
    }
    pub fn nav(&mut self, a: Nav) {
        if self.media.screening() {
            if matches!(a, Nav::Select | Nav::Back) {
                self.media.skip();
                self.clear();
            }
            return;
        }
        if self.settings.binding() {
            if a == Nav::Back {
                self.settings.capture(KeyCode::Escape);
            }
            return;
        }
        if self.page == Page::Loading {
            return;
        }
        if self.dialog.is_some() {
            let d = self.dialog.as_ref().unwrap();
            self.execute(match a {
                Nav::Select => Cmd::Accept,
                Nav::Back => Cmd::Back,
                _ => Cmd::Move(usize::from(!d.yes)),
            });
            return;
        }
        if self.page == Page::Drive {
            if a == Nav::Back {
                self.pause();
            } else if a == Nav::Select {
                if let Some(site) = self.trial().and_then(Trial::at_site) {
                    let kind = site.kind;
                    self.stop();
                    match kind {
                        SiteKind::Safehouse => (),
                        SiteKind::Dealer => self.open(Page::Garage(garage::Page::Lot)),
                        SiteKind::Shop => self.open(Page::Garage(garage::Page::Performance)),
                    }
                }
            }
            return;
        }
        match a {
            Nav::NextTab | Nav::PreviousTab => {
                let d = if a == Nav::NextTab { 1 } else { -1 };
                match self.page {
                    Page::Hub(i) => self.execute(Cmd::Tab(cycle(i, d, menu::TABS.len()))),
                    Page::Settings(i) => {
                        self.execute(Cmd::Tab(cycle(i, d, settings::CATEGORIES.len())))
                    }
                    Page::Map => {
                        if let Some(m) = &self.map {
                            self.execute(Cmd::Filter(cycle(m.filter, d, atlas::FILTERS.len())))
                        }
                    }
                    _ => self.move_to(cycle(self.focus, 8 * d, self.rows().len())),
                }
            }
            Nav::Back => self.execute(Cmd::Back),
            Nav::Select => self.execute(Cmd::Accept),
            Nav::Left | Nav::Right
                if self.page.browsing_cars()
                    || matches!(
                        self.page,
                        Page::Settings(_) | Page::Map | Page::Garage(garage::Page::Tuning)
                    ) =>
            {
                self.execute(Cmd::Adjust(if a == Nav::Left { -1 } else { 1 }))
            }
            _ => self.move_to(grid(self.focus, self.rows().len(), self.page.cols(), a)),
        }
    }
    fn can_hang_up(&self) -> bool {
        self.media.call_active()
            && !self.settings.binding()
            && self.dialog.is_none()
            && !matches!(self.page, Page::Name(_) | Page::Code)
    }
    pub fn key(&mut self, key: KeyCode, text: Option<&str>, pressed: bool, repeat: bool) {
        use KeyCode::*;
        if !self.focused {
            return;
        }
        if self.media.screening() {
            if pressed && !repeat && matches!(key, Escape | Enter | Space) {
                self.nav(Nav::Back)
            }
            return;
        }
        if key == Backspace && pressed && !repeat && self.can_hang_up() {
            self.media.end_call();
            return;
        }
        if matches!(key, F8 | MediaTrackNext) && !self.settings.binding() {
            if pressed && !repeat && self.page != Page::Loading {
                self.settings.skip_song();
            }
            return;
        }
        if self.page == Page::Drive {
            if key == Escape && pressed && !repeat {
                self.pause();
            } else if key == Enter && pressed && !repeat {
                self.nav(Nav::Select);
            } else if key == KeyM && pressed && !repeat && self.roam() {
                self.pause();
                self.open(Page::Map);
            } else {
                self.input.key(self.settings.key(key), pressed, repeat);
            }
            return;
        }
        if !pressed || self.page == Page::Loading {
            return;
        }
        self.gamepad = false;
        if self.settings.binding() {
            if !repeat {
                self.settings.capture(key);
                self.apply = true;
            }
            return;
        }
        if matches!(self.page, Page::Name(_) | Page::Code) && self.dialog.is_none() {
            if key == Backspace {
                self.execute(Cmd::Erase);
                return;
            }
            if key == Enter && !repeat && !self.text.is_empty() {
                self.execute(Cmd::Choose(menu::KEYS.len() + 1));
                return;
            }
            if let Some(c) = text
                .and_then(|s| s.chars().next())
                .filter(|c| !c.is_control())
            {
                self.execute(Cmd::Letter(c));
                return;
            }
        }
        if self.page == Page::Map && self.dialog.is_none() {
            if key == KeyM {
                if !repeat {
                    self.execute(Cmd::Waypoint)
                }
                return;
            }
            if matches!(key, Minus | Equal | NumpadSubtract | NumpadAdd) {
                self.execute(Cmd::Adjust(if matches!(key, Minus | NumpadSubtract) {
                    -1
                } else {
                    1
                }));
                return;
            }
            let pan = match key {
                KeyW => (0., -1.),
                KeyS => (0., 1.),
                KeyA => (-1., 0.),
                KeyD => (1., 0.),
                _ => (0., 0.),
            };
            if pan != (0., 0.) {
                if let Some(m) = &mut self.map {
                    m.pan(egui::vec2(pan.0, pan.1) * 0.07);
                }
                return;
            }
        }
        let a = match key {
            ArrowUp | KeyW => Nav::Up,
            ArrowDown | KeyS => Nav::Down,
            ArrowLeft | KeyA => Nav::Left,
            ArrowRight | KeyD => Nav::Right,
            KeyQ => Nav::PreviousTab,
            KeyE => Nav::NextTab,
            Escape | Backspace if !repeat => Nav::Back,
            Enter | Space if !repeat => Nav::Select,
            _ => return,
        };
        self.nav(a);
    }
    pub fn controller(&mut self) {
        let Some(button) = self.pad.poll(Instant::now()) else {
            return;
        };
        if !self.focused {
            return;
        }
        self.gamepad = true;
        match button {
            Button::Start if self.media.screening() => self.nav(Nav::Back),
            Button::Navigate(a) if self.media.screening() => self.nav(a),
            Button::Navigate(Nav::Back) if self.can_hang_up() => {
                self.pad.consume_back();
                self.media.end_call();
            }
            Button::Start if self.page == Page::Drive => self.pause(),
            Button::Start
                if matches!(self.page, Page::Hub(_))
                    && self.session.is_some()
                    && self.dialog.is_none() =>
            {
                self.resume()
            }
            Button::Start if self.page == Page::Map && self.dialog.is_none() => {
                self.execute(Cmd::Waypoint)
            }
            Button::Navigate(a) if self.page != Page::Drive || a == Nav::Select => self.nav(a),
            _ => (),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ragged_grids_remain_reachable() {
        for (n, cols) in [(7, 4), (6, 2), (40, 10), (1, 1), (0, 1)] {
            for i in 0..n {
                for a in [Nav::Up, Nav::Down, Nav::Left, Nav::Right] {
                    assert!(grid(i, n, cols, a) < n);
                }
                assert_eq!(grid(grid(i, n, cols, Nav::Right), n, cols, Nav::Left), i);
            }
        }
    }
}

use super::*;
use trial::met;

impl Profile {
    /// Settle a completed attempt using the same keys and requirements as
    /// the launch path. Challenge loaners never touch the player's garage.
    pub fn settle(&self, b: &Book, t: &Trial) -> Result<Self, String> {
        let report = t.report.as_ref().ok_or("Event still running")?;
        let expected = self.launch(b, t.activity.clone())?;
        if expected.event != t.event
            || expected.ride != t.ride
            || expected.cash != t.cash
            || expected.bounty != t.bounty
        {
            return Err("Stale event result".into());
        }
        let mut p = self.clone();
        if matches!(t.activity, Activity::Bonus(..) | Activity::Quick(_)) {
            return Ok(p);
        }
        if let Activity::Challenge(n) = t.activity {
            if report.won
                && p.challenges.insert(n)
                && b.challenge(n).is_some_and(|c| c.unique_parts)
            {
                let packages: BTreeSet<_> = b
                    .cars
                    .iter()
                    .flat_map(|c| &c.upgrades)
                    .map(|u| u.part.clone())
                    .collect();
                p.parts.extend(packages);
            }
            return Ok(p);
        }
        if t.event.is_some() {
            if report.won && t.kill.is_none() {
                p.stats.wins += 1;
            } else {
                p.stats.losses += 1;
            }
        }
        p.stats.top_kmh = p.stats.top_kmh.max(report.top_kmh);
        // Evaluate each incident individually so single-pursuit goals cannot
        // be met by adding unrelated escapes together.
        for status in t.earlier_escapes.iter().copied().chain(report.pursuit) {
            p.incident(b, status, t.goal.as_ref());
        }
        if !matches!(self.stage, Stage::Intro(_) | Stage::Escape)
            && !report
                .pursuit
                .is_some_and(|s| matches!(s.summary, Some(Phase::Busted | Phase::Wrecked)))
        {
            for o in b
                .data
                .ranks
                .iter()
                .filter(|r| r.rank >= self.rank)
                .flat_map(|r| &r.objectives)
            {
                if o.camera.is_some() && report.cameras.contains(&o.id) {
                    p.complete_goal(o);
                }
            }
        }
        if report.won {
            if let Some(id) = &t.event {
                if p.won.insert(id.clone()) && t.kill.is_none() {
                    p.earn(b.races[id].cash);
                }
            }
            if t.activity == Activity::Story {
                match self.stage {
                    Stage::Intro(i) if i + 1 < b.data.intro.len() => p.stage = Stage::Intro(i + 1),
                    Stage::Intro(_) => {
                        p.cars.clear();
                        p.stage = Stage::Dealer;
                    }
                    Stage::Open | Stage::Showdown(_) => {
                        let r = b.rank(p.rank).ok_or("Missing showdown")?;
                        let step = if let Stage::Showdown(i) = self.stage {
                            i + 1
                        } else {
                            1
                        };
                        if step < r.showdown.len() {
                            p.stage = Stage::Showdown(step);
                        } else if p.rank > 1 {
                            p.stage = Stage::Markers(Vec::new());
                        } else {
                            p.rank = 0;
                            p.active = p.cars.len();
                            p.cars.push(Ride::bmw(&b.data.finale.preset));
                            p.stage = Stage::Escape;
                        }
                    }
                    Stage::Escape => {
                        p.earn(b.data.finale.cash);
                        p.stage = Stage::Complete;
                    }
                    _ => return Err("Unexpected story result".into()),
                }
            }
        } else if matches!(p.stage, Stage::Showdown(_)) {
            p.stage = Stage::Open;
        }
        p.validate(b)?;
        Ok(p)
    }
    fn complete_goal(&mut self, o: &Objective) {
        if self.milestones.insert(o.id.clone()) {
            self.stats.bounty += u64::from(o.bounty);
        }
    }
    fn incident(&mut self, b: &Book, s: Status, selected: Option<&Objective>) {
        self.stats.peak_heat = self.stats.peak_heat.max(s.peak_heat);
        self.stats.cost += u64::from(s.cost_to_state);
        self.stats.disabled += u64::from(s.disabled);
        self.stats.roadblocks += u64::from(s.roadblocks);
        self.stats.spikes += u64::from(s.spikes);
        self.stats.infractions += u64::from(s.infractions);
        self.stats.pursuit_seconds += u64::from(s.seconds);
        if matches!(self.stage, Stage::Intro(_) | Stage::Escape) {
            if self.stage == Stage::Escape && s.summary == Some(Phase::Escaped) {
                self.stats.escapes += 1;
                self.stats.bounty += u64::from(s.bounty);
            }
            return;
        }
        self.cars[self.active].heat = s.vehicle_heat.clamp(1., 7.);
        match s.summary {
            Some(Phase::Escaped) => {
                self.stats.escapes += 1;
                self.stats.bounty += u64::from(s.bounty);
                if let Some(o) = selected.filter(|o| met(o, s)) {
                    self.complete_goal(o);
                }
                if let Some(r) = b.rank(self.rank) {
                    for o in &r.objectives {
                        if met(o, s) {
                            self.complete_goal(o);
                        }
                    }
                }
            }
            Some(Phase::Busted | Phase::Wrecked) => {
                if s.summary == Some(Phase::Wrecked) {
                    self.stats.wrecks += 1;
                } else {
                    self.stats.arrests += 1;
                }
                let ride = &mut self.cars[self.active];
                ride.heat = 1.;
                if self.jail_free > 0 {
                    self.jail_free -= 1;
                    return;
                }
                let paid = self.cash.min(u64::from(s.fine));
                self.cash -= paid;
                self.stats.fines += paid;
                ride.strikes += 1;
                if paid < u64::from(s.fine) {
                    ride.strikes = ride.limit;
                }
                if ride.held() {
                    if let Some(i) = self.cars.iter().position(|c| !c.held()) {
                        self.active = i;
                    } else if self.releases > 0
                        || self.cash >= crate::pursuit_career::RELEASE_FEE as u64
                    {
                        if self.releases > 0 {
                            self.releases -= 1;
                        } else {
                            self.cash -= crate::pursuit_career::RELEASE_FEE as u64;
                            self.stats.spending += crate::pursuit_career::RELEASE_FEE as u64;
                        }
                        self.cars[self.active].strikes = 0;
                        self.stats.recovered += 1;
                    } else {
                        self.stage = Stage::Failed;
                    }
                }
            }
            _ => {}
        }
    }

    /// Isolated editor fixtures. No slot handles or disk writes here.
    pub fn simulate(
        &self,
        b: &Book,
        a: Activity,
        won: bool,
        status: Option<Status>,
    ) -> Result<Self, String> {
        let mut t = self.launch(b, a)?;
        let mut cameras = BTreeSet::new();
        if let Some(o) = t.goal.as_ref().filter(|o| o.camera.is_some() && won) {
            cameras.insert(o.id.clone());
        }
        t.report = Some(Report {
            won,
            reason: "Editor simulation",
            top_kmh: 0,
            pursuit: status,
            cameras,
        });
        self.settle(b, &t)
    }
    pub fn simulate_next(&self, b: &Book) -> Result<Self, String> {
        let sim = |a| self.simulate(b, a, true, None);
        match &self.stage {
            Stage::Dealer => {
                let car = b
                    .cars
                    .iter()
                    .filter(|c| c.unlock > self.rank)
                    .min_by_key(|c| c.price)
                    .ok_or("No starter car")?;
                self.act(b, Action::Purchase(car.model.clone()))
            }
            Stage::Open => {
                let r = b.rank(self.rank).ok_or("Missing rival")?;
                let (w, m) = self.counts(r);
                if w < r.wins.into() {
                    let id = r
                        .races
                        .iter()
                        .find(|id| !self.won.contains(*id))
                        .ok_or("Insufficient races")?;
                    sim(Activity::Race(id.clone()))
                } else if m < r.milestones.into() || self.stats.bounty < u64::from(r.bounty) {
                    let status = Status {
                        summary: Some(Phase::Escaped),
                        elapsed: 90.,
                        seconds: 90,
                        peak_heat: r.heat,
                        vehicle_heat: r.heat.into(),
                        bounty: u64::from(r.bounty).saturating_sub(self.stats.bounty) as u32,
                        cost_to_state: 1_000_000,
                        damaged: 100,
                        disabled: 50,
                        roadblocks: 50,
                        spikes: 50,
                        infractions: 8,
                        ..Default::default()
                    };
                    let mut next = self.simulate(b, Activity::Roam(None), true, Some(status))?;
                    if next.counts(r).1 == m && m < r.milestones.into() {
                        let o = r
                            .objectives
                            .iter()
                            .find(|o| !self.milestones.contains(&o.id))
                            .ok_or("Insufficient objectives")?;
                        if o.camera.is_some() {
                            next = sim(Activity::Objective(o.id.clone()))?;
                        } else {
                            let mut sample = status;
                            sample.seconds = o.target;
                            sample.elapsed = o.target as f32 - 0.1;
                            sample.bounty = sample.bounty.max(o.target);
                            next = self.simulate(
                                b,
                                Activity::Objective(o.id.clone()),
                                true,
                                Some(sample),
                            )?;
                        }
                    }
                    Ok(next)
                } else {
                    sim(Activity::Story)
                }
            }
            Stage::Markers(picks) => {
                let r = b.rank(self.rank).ok_or("Missing rival")?;
                let i = self
                    .markers(r)
                    .into_iter()
                    .find(|i| !picks.contains(i))
                    .ok_or("No marker available")?;
                self.act(b, Action::Choose(i))
            }
            Stage::Failed | Stage::Complete => Err("End of career".into()),
            _ => sim(Activity::Story),
        }
    }
    pub fn fixture(b: &Book, target: Stage, rank: u8) -> Result<Self, String> {
        let mut p = Self::new(b, "Testing".into(), 1);
        for _ in 0..512 {
            if p.stage == target && p.rank == rank {
                return Ok(p);
            }
            p = p.simulate_next(b)?;
        }
        Err("Unreachable career state".into())
    }
}

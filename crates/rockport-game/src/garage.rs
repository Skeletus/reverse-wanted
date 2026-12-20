//! The garage proposes commands to the same career transaction layer as the
//! editor. Browsing only changes the preview key, even for a locked item.
mod gauges;
mod loader;
mod performance;
pub use performance::adjust;
#[cfg(test)]
mod tests;
pub use gauges::Gauges;
pub use loader::Loader;
use rockport_assets::garage::{Car, Visual};
pub use rockport_runtime::garage::Preview;
use rockport_runtime::{
    career::{Action, Book, FinalDrive, Profile, Ride, Stage},
    pursuit_career::RELEASE_FEE,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Cars,
    Manage(usize),
    Custom,
    Performance,
    Packages(&'static str),
    Tuning,
    Lot,
    Parts(String),
}

impl Page {
    pub fn title(&self) -> String {
        match self {
            Self::Cars => "My cars",
            Self::Manage(_) => "Manage car",
            Self::Custom => "Customization",
            Self::Performance => "Performance",
            Self::Packages(part) => part_name(part),
            Self::Tuning => "Performance tuning",
            Self::Lot => "Car lot",
            Self::Parts(part) => part_name(part),
        }
        .to_uppercase()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Car,
    Front,
    Rear,
    Wheel,
    Roof,
    Side,
}

impl Focus {
    fn part(part: &str) -> Self {
        match part {
            "rims" | "tires" | "brakes" => Self::Wheel,
            "hood" | "engine" | "induction" => Self::Front,
            "spoiler" => Self::Rear,
            "roofscoop" => Self::Roof,
            "vinyls" | "chassis" => Self::Side,
            _ => Self::Car,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub help: String,
    pub enabled: bool,
    pub target: Option<Page>,
    pub action: Option<Action>,
    pub confirm: String,
    pub preview: Preview,
    pub focus: Focus,
    pub slider: Option<f32>,
}

impl Row {
    fn new(label: impl Into<String>, preview: Preview, focus: Focus) -> Self {
        Self {
            label: label.into(),
            value: String::new(),
            help: String::new(),
            enabled: false,
            target: None,
            action: None,
            confirm: String::new(),
            preview,
            focus,
            slider: None,
        }
    }

    fn offer(&mut self, command: Action, prompt: String) {
        self.enabled = true;
        self.action = Some(command);
        self.confirm = prompt;
    }

    fn price(&mut self, p: &Profile, cost: u32, unlock: Option<u8>, command: Action) {
        let amount = money(cost);
        self.value = amount.clone();
        if !matches!(p.stage, Stage::Dealer | Stage::Open | Stage::Complete) {
            self.help = "Finish the current sequence to use the shop.".into();
        } else if let Some(n) = unlock.filter(|n| *n <= p.rank) {
            self.value = format!("#{n}   /   {amount}");
            self.help = format!("Defeat Blacklist #{n} to unlock this item.");
        } else if unlock.is_none() {
            self.help = "This item is unavailable in the current career.".into();
        } else if matches!(command, Action::Purchase(_)) && p.lot_full() {
            self.help = "Safe house full. Sell a purchased car to make room.".into();
        } else if p.cash < u64::from(cost) {
            self.help = format!("Earn {} more to buy this.", money(cost - p.cash as u32));
        } else {
            let verb = if matches!(command, Action::Purchase(_)) {
                "Buy"
            } else {
                "Install"
            };
            self.offer(command, format!("{verb} {} for {amount}?", self.label));
            self.help = format!(
                "Balance after purchase   {}",
                money(p.cash - u64::from(cost))
            );
        }
    }
}

pub fn money(n: impl Into<u64>) -> String {
    let s = n.into().to_string();
    let mut out = String::from("$");
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn display_name(model: &str) -> &str {
    match model {
        "BMWM3GTRE46" => "BMW M3 GTR",
        "BMWM3GTR" => "BMW M3 GTR Street",
        "CORVETTEC6R" => "Corvette C6.R",
        "CARRERAGT" => "Carrera GT",
        "FORDGT" => "Ford GT",
        "GALLARDO" => "Gallardo",
        "MURCIELAGO" => "Murciélago",
        "SLR" => "SLR McLaren",
        "911GT2" => "911 GT2",
        "911TURBO" => "911 Turbo",
        "997S" => "911 Carrera S",
        "A3" => "Audi A3",
        "A4" => "Audi A4",
        "CAMARO" => "Camaro",
        "CAYMANS" => "Cayman S",
        "CLIO" => "Clio",
        "CLK500" => "CLK 500",
        "COBALTSS" => "Cobalt SS",
        "CORVETTE" => "Corvette",
        "CTS" => "Cadillac CTS",
        "DB9" => "Aston Martin DB9",
        "ECLIPSEGT" => "Eclipse GT",
        "ELISE" => "Lotus Elise",
        "GTI" => "Golf GTI",
        "GTO" => "Pontiac GTO",
        "IMPREZAWRX" => "Impreza WRX",
        "IS300" => "Lexus IS 300",
        "LANCEREVO8" => "Lancer Evo VIII",
        "MONARO" => "Monaro",
        "MUSTANGGT" => "Mustang GT",
        "PUNTO" => "Fiat Punto",
        "RX7" => "Mazda RX-7",
        "RX8" => "Mazda RX-8",
        "RX8SPEEDT" => "Mazda RX-8 Speed T",
        "SL500" => "SL 500",
        "SL65" => "SL 65",
        "SUPRA" => "Supra",
        "TT" => "Audi TT",
        "VIPER" => "Viper",
        _ => model,
    }
}

pub fn part_name(part: &str) -> &str {
    match part {
        "engine" => "Engine",
        "transmission" => "Transmission",
        "chassis" => "Suspension",
        "tires" => "Tires",
        "brakes" => "Brakes",
        "induction" => "Forced induction",
        "nitrous" => "Nitrous",
        "roofscoop" => "Roof scoops",
        "bodykit" => "Body kits",
        "hud" => "Gauge faces",
        "rims" => "Wheels",
        "hood" => "Hoods",
        "spoiler" => "Spoilers",
        _ => part,
    }
}

pub fn rows(page: &Page, book: &Book, p: &Profile) -> Vec<Row> {
    let mut out = Vec::new();
    let open = matches!(p.stage, Stage::Open | Stage::Complete);
    match page {
        Page::Cars => {
            for (i, ride) in p.cars.iter().enumerate() {
                let name = display_name(&ride.model);
                let mut row = Row::new(name, Preview::ride(ride), Focus::Car);
                row.help = format!(
                    "Heat {:.1}   /   Strikes {} of {}   /   {} packages   /   {} Junkman",
                    ride.heat,
                    ride.strikes,
                    ride.limit,
                    ride.upgrades.len(),
                    ride.junkman.len()
                );
                row.value = if ride.held() {
                    "Impounded"
                } else if p.active == i {
                    "Current"
                } else {
                    "Select"
                }
                .into();
                row.enabled = true;
                row.target = Some(Page::Manage(i));
                out.push(row);
            }
        }
        Page::Manage(i) => {
            if let Some(ride) = p.cars.get(*i) {
                let i = *i;
                let name = display_name(&ride.model);
                let mut row = Row::new("Drive this car", Preview::ride(ride), Focus::Car);
                if ride.held() {
                    row.label = "Release from impound".into();
                    let fee = if p.releases > 0 {
                        "a release marker".into()
                    } else {
                        money(RELEASE_FEE as u32)
                    };
                    row.value = "Impounded".into();
                    row.help = format!(
                        "Release for {fee}. You have {} release markers.",
                        p.releases
                    );
                    if open && (p.releases > 0 || p.cash >= RELEASE_FEE as u64) {
                        row.offer(Action::Release(i), format!("Release {name} for {fee}?"));
                    }
                } else if p.active == i {
                    row.value = "Current".into();
                    row.help =
                        "This car is already selected for career races and free roam.".into();
                } else if open {
                    row.value = "Switch".into();
                    row.help = format!("Use the {name} in career races and free roam.");
                    row.offer(Action::Select(i), format!("Switch to {name}?"));
                }
                out.push(row);
                let mut sale = Row::new("Sell car", Preview::ride(ride), Focus::Rear);
                match p.sale_price(book, i) {
                    Ok(value) => {
                        sale.value = money(value);
                        sale.help = format!(
                            "Half the stock price. Parts are lost. Balance after sale   {}",
                            money(p.cash.saturating_add(value.into()))
                        );
                        sale.offer(
                            Action::Sell(i),
                            format!(
                                "Sell {name} for {}? All fitted parts will be lost.",
                                sale.value
                            ),
                        );
                    }
                    Err(reason) => sale.help = reason,
                }
                out.push(sale);
                if open && p.active == i && book.cars.iter().any(|car| car.model == ride.model) {
                    let mut shop = Row::new("Performance", Preview::ride(ride), Focus::Car);
                    shop.help = "View fitted parts, install upgrades and tune this car.".into();
                    shop.value = format!("{} packages", ride.upgrades.len());
                    shop.enabled = true;
                    shop.target = Some(Page::Performance);
                    out.push(shop);
                }
            }
        }
        Page::Lot => {
            for car in &book.cars {
                let mut row = Row::new(
                    display_name(&car.model),
                    Preview::stock(&car.model),
                    Focus::Car,
                );
                row.price(
                    p,
                    car.price,
                    Some(car.unlock),
                    Action::Purchase(car.model.clone()),
                );
                let owned = p.cars.iter().filter(|ride| ride.model == car.model).count();
                if owned > 0 {
                    row.help = format!("{owned} owned   /   {}", row.help);
                }
                out.push(row);
            }
        }
        _ => {
            if let Some(ride) = p.current() {
                if let Some(car) = book.cars.iter().find(|c| c.model == ride.model) {
                    match page {
                        Page::Performance => performance::categories(&mut out, p, ride, car, open),
                        Page::Packages(part) => {
                            performance::packages(&mut out, book, p, ride, car, part)
                        }
                        Page::Tuning => performance::controls(&mut out, ride, car, open),
                        Page::Custom => categories(&mut out, p, ride, car),
                        Page::Parts(part) => parts(&mut out, book, p, ride, car, part, open),
                        _ => unreachable!(),
                    }
                } else {
                    let mut row =
                        Row::new(display_name(&ride.model), Preview::ride(ride), Focus::Car);
                    row.value = "Fixed".into();
                    row.help = "This vehicle has a fixed loadout.".into();
                    out.push(row);
                }
            }
        }
    }
    out
}

fn categories(out: &mut Vec<Row>, p: &Profile, ride: &Ride, car: &Car) {
    for part in [
        "paint",
        "vinyls",
        "bodykit",
        "rims",
        "spoiler",
        "hood",
        "roofscoop",
        "hud",
    ] {
        let count = car.store.iter().filter(|v| v.part == part).count();
        let backroom =
            p.parts.iter().any(|s| s == part) && car.visuals.iter().any(|v| v.part == part);
        if count == 0 && !backroom {
            continue;
        }
        let mut row = Row::new(part_name(part), Preview::ride(ride), Focus::part(part));
        row.value = if backroom {
            "Backroom".into()
        } else {
            format!("{count} options")
        };
        row.help = match ride.visuals.get(part).and_then(|key| {
            car.store
                .iter()
                .chain(&car.visuals)
                .find(|v| v.part == part && v.key == *key)
        }) {
            Some(item) => format!("Fitted   /   {}", part_label(item)),
            None => "Browse compatible parts and finishes.".into(),
        };
        row.target = Some(Page::Parts(part.into()));
        row.enabled = true;
        out.push(row);
    }
}

fn part_label(item: &Visual) -> String {
    // Use the installed style identifier, dropping internal level and fitment
    // codes. A style's folder may use a different number from its display name.
    let name = item.name.as_str();
    match item.part.as_str() {
        "paint" => {
            if let Some((finish, code)) = name.split_once("_L") {
                if let Some((_, number)) = code.split_once("_COLOR") {
                    return format!("{finish} / {number}");
                }
            }
            if let Some(pearl) = name
                .strip_prefix("PEARL")
                .and_then(|n| n.strip_suffix("_PAINT"))
            {
                return format!("Pearl / {pearl}");
            }
        }
        "rims" => {
            if let Some((brand, size)) = name.strip_suffix(" 25").and_then(|s| s.rsplit_once(' ')) {
                return format!("{brand} / {size} in");
            }
        }
        "vinyls" => {
            let art = name.trim_end_matches(|c: char| c.is_ascii_digit());
            if !art.is_empty() && art.len() < name.len() {
                return format!(
                    "{} / {}",
                    art.replace("BODY", "BODY ").trim(),
                    &name[art.len()..]
                );
            }
        }
        "bodykit" => return name.replace("BODY_", "Body kit "),
        "hud" => return name.replace("HUD_", "Gauge face "),
        _ => {}
    }
    item.name.replace('_', " ")
}

fn visual_choices<'a>(
    p: &Profile,
    car: &'a Car,
    part: &'a str,
) -> impl Iterator<Item = (&'a Visual, Option<usize>)> + 'a {
    let marker = p.parts.iter().position(|s| s == part);
    let unique = car
        .visuals
        .iter()
        .filter(move |v| marker.is_some() && v.part == part)
        .map(move |v| (v, marker));
    let regular = car
        .store
        .iter()
        .filter(move |v| v.part == part)
        .map(|v| (v, None));
    unique.chain(regular)
}

fn parts(
    out: &mut Vec<Row>,
    book: &Book,
    p: &Profile,
    ride: &Ride,
    car: &Car,
    part: &str,
    open: bool,
) {
    for (v, marker) in visual_choices(p, car, part) {
        let preview = Preview::ride(ride).with_visual(part, v.key);
        let mut row = Row::new(part_label(v), preview, Focus::part(part));
        if ride.visuals.get(part) == Some(&v.key) {
            row.value = "Fitted".into();
            row.help = "Already fitted to this vehicle.".into();
        } else if let Some(i) = marker {
            row.value = "Backroom".into();
            row.help = "Use your reward to fit this part at no charge.".into();
            if open {
                row.offer(
                    Action::UseVisual(i, v.key),
                    format!("Spend a marker on {}?", row.label),
                );
            }
        } else {
            row.price(
                p,
                v.price,
                book.part_unlock(part, v.level),
                Action::BuyVisual(part.into(), v.key),
            );
        }
        out.push(row);
    }
}

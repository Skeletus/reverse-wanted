use super::*;
use rockport_runtime::career::{package_name, Tuning};

const GROUPS: [(&str, &str); 7] = [
    ("engine", "Increase engine torque across the rev range."),
    (
        "transmission",
        "Change the gear ratios and power delivery at the wheels.",
    ),
    (
        "chassis",
        "Upgrade the suspension and unlock chassis tuning.",
    ),
    (
        "tires",
        "Improve traction under acceleration and in corners.",
    ),
    (
        "brakes",
        "Increase braking force and unlock front to rear bias.",
    ),
    (
        "induction",
        "Build boost under throttle and tune the power band.",
    ),
    (
        "nitrous",
        "Hold the nitrous control to boost. Drive at speed to refill the tank.",
    ),
];

pub(super) fn categories(out: &mut Vec<Row>, p: &Profile, ride: &Ride, car: &Car, open: bool) {
    let mut tune = Row::new("Performance tuning", Preview::ride(ride), Focus::Car);
    tune.value = "Set up".into();
    tune.help =
        "Adjust the fitted parts for this car. Changes are saved for races and free roam.".into();
    tune.enabled = open;
    tune.target = Some(Page::Tuning);
    out.push(tune);
    for (part, description) in GROUPS {
        let mut row = Row::new(part_name(part), Preview::ride(ride), Focus::part(part));
        row.help = description.into();
        row.value = package_name(part, ride.upgrades.get(part).copied().unwrap_or(0)).into();
        if ride.junkman.contains(part) {
            row.value.push_str(" + Junkman");
        } else if p.parts.iter().any(|v| v == part) {
            row.value.push_str(" / Marker");
        }
        if car.upgrades.iter().any(|u| u.part == part) {
            row.enabled = open;
            row.target = Some(Page::Packages(part));
        } else {
            row.help = "This car has no compatible packages in this category.".into();
        }
        out.push(row);
    }
}

pub(super) fn packages(
    out: &mut Vec<Row>,
    book: &Book,
    p: &Profile,
    ride: &Ride,
    car: &Car,
    part: &str,
) {
    let preview = Preview::ride(ride);
    let current = ride.upgrades.get(part).copied().unwrap_or_default();
    for u in car.upgrades.iter().filter(|u| u.part == part) {
        let mut row = Row::new(
            format!("{} / {}", part_name(part), package_name(part, u.level)),
            preview.clone(),
            Focus::part(part),
        );
        if current >= u.level {
            row.value = if current == u.level {
                "Fitted"
            } else {
                "Passed"
            }
            .into();
            row.help = format!(
                "The {} package is already fitted.",
                package_name(part, current)
            );
        } else {
            row.price(
                p,
                u.price,
                book.part_unlock(part, u.level),
                Action::Install(part.into(), u.level),
            );
        }
        out.push(row);
    }
    let mut row = Row::new("Junkman", preview, Focus::part(part));
    if ride.junkman.contains(part) {
        row.value = "Fitted".into();
        row.help = "This upgrade stays on the car when you fit a higher stage.".into();
    } else if let Some(i) = p.parts.iter().position(|s| s == part) {
        let action = Action::UsePart(i);
        row.value = "Reward marker".into();
        match p.act(book, action.clone()) {
            Ok(_) => {
                row.help =
                    "Adds a permanent bonus to this car. Regular packages stay fitted.".into();
                row.offer(
                    action,
                    format!(
                        "Use a Junkman marker for {} on the {}?",
                        part_name(part),
                        display_name(&ride.model)
                    ),
                );
            }
            Err(reason) => row.help = reason,
        }
    } else {
        row.value = "Locked".into();
        row.help = "Win a matching performance marker to install this unique part.".into();
    }
    out.push(row);
}

struct Slider {
    field: &'static str,
    label: &'static str,
    part: &'static str,
    help: &'static str,
    value: fn(&mut Tuning) -> &mut i8,
}

const SLIDERS: [Slider; 7] = [
    Slider {
        field: "steering",
        label: "Steering",
        part: "chassis",
        help: "Left slows the steering response. Right turns the wheels more quickly.",
        value: |t| &mut t.steering,
    },
    Slider {
        field: "handling",
        label: "Handling",
        part: "chassis",
        help: "Left allows more slide. Right adds grip through corners.",
        value: |t| &mut t.handling,
    },
    Slider {
        field: "brakes",
        label: "Brake bias",
        part: "brakes",
        help: "Left sends more brake force to the rear. Right shifts it to the front.",
        value: |t| &mut t.brakes,
    },
    Slider {
        field: "ride_height",
        label: "Ride height",
        part: "chassis",
        help: "Left lowers the car. Right adds clearance for uneven streets.",
        value: |t| &mut t.ride_height,
    },
    Slider {
        field: "aerodynamics",
        label: "Aerodynamics",
        part: "chassis",
        help: "Left reduces drag. Right adds downforce at the cost of top speed.",
        value: |t| &mut t.aerodynamics,
    },
    Slider {
        field: "nitrous",
        label: "Nitrous",
        part: "nitrous",
        help: "Left extends the boost. Right delivers more power in a shorter burst.",
        value: |t| &mut t.nitrous,
    },
    Slider {
        field: "turbo",
        label: "Forced induction",
        part: "induction",
        help: "Left spreads boost across the rev range. Right favors high RPM.",
        value: |t| &mut t.turbo,
    },
];

pub(super) fn controls(out: &mut Vec<Row>, ride: &Ride, car: &Car, open: bool) {
    for slider in &SLIDERS {
        let mut row = Row::new(slider.label, Preview::ride(ride), Focus::part(slider.part));
        if ride.can_tune(car, slider.field) {
            let mut tuning = ride.tuning;
            let value = *(slider.value)(&mut tuning);
            row.value = format!("{value:+}");
            row.slider = Some((value + 5) as f32 / 10.);
            row.help = slider.help.into();
            row.enabled = open;
        } else {
            row.value = "Locked".into();
            row.help = format!(
                "Fit a {} package to unlock this setting.",
                part_name(slider.part)
            );
        }
        out.push(row);
    }
    let mut drive = Row::new("Final drive", Preview::ride(ride), Focus::Car);
    drive.value = match ride.final_drive {
        FinalDrive::Short => "Short",
        FinalDrive::Factory => "Standard",
        FinalDrive::Tall => "Tall",
    }
    .into();
    drive.help = "Short gearing increases wheel torque. Tall gearing lowers cruising RPM.".into();
    drive.enabled = open;
    out.push(drive);
}

/// Enter recenters a single control. Directional input moves one detent.
pub fn adjust(ride: &Ride, i: usize, delta: i32) -> Option<Action> {
    let step = delta.signum() as i8;
    if let Some(slider) = SLIDERS.get(i) {
        let mut tuning = ride.tuning;
        let v = (slider.value)(&mut tuning);
        *v = if step == 0 {
            0
        } else {
            (*v + step).clamp(-5, 5)
        };
        (tuning != ride.tuning).then_some(Action::Adjust(tuning))
    } else if i == SLIDERS.len() {
        use FinalDrive::*;
        let setting = match (ride.final_drive, step) {
            (Short | Factory, -1) => Short,
            (Tall | Factory, 1) => Tall,
            _ => Factory,
        };
        (setting != ride.final_drive).then_some(Action::Tune(setting))
    } else {
        None
    }
}

use super::*;
use rockport_runtime::{career::Slot, garage::Showroom};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

pub(super) fn root() -> PathBuf {
    std::env::var_os("NFS_MW_ROOT")
        .expect("set NFS_MW_ROOT")
        .into()
}

#[test]
fn formats_dealer_prices() {
    assert_eq!(money(0u32), "$0");
    assert_eq!(money(26_000u32), "$26,000");
    assert_eq!(money(1_000_000u32), "$1,000,000");
}

#[test]
fn loader_returns_only_the_latest_target_and_can_stop_mid_request() {
    let mut loader = Loader::new("missing-vehicle-root".into());
    for _ in 0..100 {
        loader.request(&Preview::stock("GTI"));
        loader.request(&Preview::stock("COBALTSS"));
    }
    let wanted = Preview::default();
    loader.request(&wanted);
    let limit = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some((key, result)) = loader.poll() {
            assert_eq!(key, wanted);
            assert!(result.is_err());
            break;
        }
        assert!(Instant::now() < limit);
        std::thread::sleep(Duration::from_millis(5));
    }
    loader.request(&Preview::stock("GTI"));
}

#[test]
#[ignore = "assembles each installed GTI exterior option through the showroom"]
fn installed_exterior_preview_sweep() -> Result<(), String> {
    let root = root();
    let book = Book::load(&root)?;
    let mut showroom = Showroom::new(root);
    let car = book
        .cars
        .iter()
        .find(|c| c.model == "GTI")
        .ok_or("No GTI")?;
    let base = Preview::stock(&car.model);
    let mut count = 0;
    for v in car
        .store
        .iter()
        .chain(&car.visuals)
        .filter(|v| v.part != "hud")
    {
        let preview = base.clone().with_visual(&v.part, v.key);
        assert_ne!(preview, base);
        let scene = showroom
            .load(&preview)
            .map_err(|e| format!("{} ({e})", v.name))?;
        assert!(!scene.meshes.is_empty());
        count += 1;
    }
    assert!(count > 0);
    eprintln!("Loaded {count} regular and backroom exterior previews");
    Ok(())
}

#[test]
#[ignore = "requires local game data"]
fn installed_garage_purchase_release_customize_and_reload() -> Result<(), Box<dyn std::error::Error>>
{
    let root = root();
    let book = Book::load(&root)?;
    let dealer = Profile::fixture(&book, Stage::Dealer, 15)?;
    let lot = rows(&Page::Lot, &book, &dealer);
    assert_eq!(lot.len(), book.cars.len());
    assert_eq!(lot.iter().filter(|r| r.enabled).count(), 3);
    let mut showroom = Showroom::new(root.clone());
    assert_eq!(Preview::player(Some(&dealer)), Preview::default());
    assert!(!showroom.load(&Preview::default())?.meshes.is_empty());
    for item in lot {
        assert_eq!(item.enabled, item.action.is_some());
        if let Some(action) = item.action {
            let next = dealer.act(&book, action)?;
            assert_eq!(next.stage, Stage::Open);
            assert_eq!(item.preview, Preview::player(Some(&next)));
            assert!(!item.confirm.is_empty());
            assert!(dealer.cars.is_empty());
        }
    }
    let mut p = Profile::fixture(&book, Stage::Open, 1)?;
    p.cash = 2_000_000;
    p = p.act(&book, Action::Purchase("GTI".into()))?;
    let car = &p.cars[0];
    assert_ne!(p.active, 0);
    let mut held = car.clone();
    held.strikes = held.limit;
    p.cars[0] = held;
    p.releases = 1;
    let manage = rows(&Page::Cars, &book, &p).remove(0).target.unwrap();
    let release = rows(&manage, &book, &p).remove(0);
    let next = p.act(&book, release.action.unwrap())?;
    assert_eq!(next.releases, 0);
    assert_eq!(next.cash, p.cash);
    assert!(!next.cars[0].held());
    let select = rows(&manage, &book, &next).remove(0);
    assert_eq!(next.act(&book, select.action.unwrap())?.active, 0);
    p = next;

    let categories = rows(&Page::Custom, &book, &p);
    assert_eq!(categories.len(), 8);
    for category in categories {
        let page = category.target.unwrap();
        let choices = rows(&page, &book, &p);
        assert!(!choices.is_empty());
        let item = choices
            .iter()
            .find(|r| matches!(r.action, Some(Action::BuyVisual(..))))
            .ok_or_else(|| format!("No unlocked parts for {page:?}"))?;
        let before = Preview::player(Some(&p));
        let now = Instant::now();
        let scene = showroom.load(&item.preview)?;
        eprintln!(
            "{page:?}  {} options  {} meshes  {:?}",
            choices.len(),
            scene.meshes.len(),
            now.elapsed()
        );
        assert!(!scene.meshes.is_empty());
        assert_eq!(Preview::player(Some(&p)), before);
        let action = item.action.clone().unwrap();
        let next = p.act(&book, action.clone())?;
        assert!(next.act(&book, action).is_err());
        assert!(next.cash < p.cash);
        assert_eq!(item.preview, Preview::player(Some(&next)));
        p = next;
    }

    p.parts.push("paint".into());
    let free = rows(&Page::Parts("paint".into()), &book, &p)
        .into_iter()
        .find(|v| matches!(v.action, Some(Action::UseVisual(..))))
        .unwrap();
    let installed = p.act(&book, free.action.unwrap())?;
    assert_eq!(installed.cash, p.cash);
    assert_eq!(installed.parts.len() + 1, p.parts.len());
    assert_eq!(free.preview, Preview::player(Some(&installed)));
    p = installed;
    for row in rows(&Page::Performance, &book, &p)
        .into_iter()
        .filter(|r| r.enabled)
    {
        let page = row.target.unwrap();
        let shop = rows(&page, &book, &p);
        assert!(!shop.is_empty());
        if matches!(page, Page::Packages(_)) {
            for item in shop.into_iter().filter(|r| r.enabled) {
                assert!(!item.confirm.is_empty());
                p.act(&book, item.action.unwrap())?;
            }
        }
    }
    let upgrade = rows(&Page::Packages("engine"), &book, &p)
        .into_iter()
        .find(|r| matches!(r.action, Some(Action::Install(..))))
        .unwrap();
    p = p.act(&book, upgrade.action.unwrap())?;
    p = p.act(&book, Action::Tune(FinalDrive::Tall))?;
    assert_eq!(p.cars[0].final_drive, FinalDrive::Factory);
    let dir = std::env::temp_dir().join(format!("rockport-garage-{}", uuid::Uuid::new_v4()));
    let mut slot = Slot::new(&dir, &p.name)?;
    slot.save(&book, &p)?;
    let reloaded = Slot::new(&dir, &p.name)?.load(&book)?;
    for extension in ["json", "lock"] {
        let stem = format!("profile-{}", p.name.to_ascii_lowercase());
        std::fs::remove_file(dir.join(stem).with_extension(extension))?;
    }
    std::fs::remove_dir(&dir)?;
    assert_eq!(reloaded, p);
    assert_eq!(reloaded.current().unwrap().final_drive, FinalDrive::Tall);
    assert!(!showroom
        .load(&Preview::player(Some(&reloaded)))?
        .meshes
        .is_empty());
    Ok(())
}

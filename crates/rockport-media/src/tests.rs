use super::*;
use rockport_runtime::career::{Book, Profile, Stage};

fn root() -> PathBuf {
    PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap())
}
#[test]
fn speech_cues_unique_and_addressable() {
    let mut visited = BTreeSet::new();
    for (chapter, bank) in cues::BANKS.iter().enumerate() {
        for (slot, &id) in bank.iter().enumerate() {
            if id != 0 {
                assert!(visited.insert(id));
                assert_eq!(cues::cue(id), Some((chapter as u8, slot as u8)));
            }
        }
    }
    assert_eq!(visited.len(), 97);
    assert_eq!(cues::cue(96), Some((1, 7)));
    assert_eq!(cues::cue(10), Some((16, 0)));
    assert_eq!(cues::cue(123), None);
    assert_eq!(cues::cue(0), None);
}

#[test]
fn standalone_phone_hit_testing_consumes_only_the_popup() {
    let mut media = Media::load(
        &std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
        MasterGain::new(0.),
    );
    let panel = Rect::from_min_max(Pos2::new(120., 40.), Pos2::new(320., 80.));
    let end = Rect::from_min_max(Pos2::new(240., 48.), Pos2::new(310., 72.));
    media.phone_hit = Some((panel, end));
    assert!(!media.phone_pointer(Pos2::new(120., 81.), true));
    assert!(media.phone_pointer(panel.center(), true));
    assert!(media.phone_pointer(end.center(), false));
    assert!(media.phone_pointer(end.center(), true));
    assert!(!media.phone_pointer(end.center(), true));
}

#[test]
fn missing_assets_and_path_input_are_safe() {
    let mut media = Media::load(
        &std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()),
        MasterGain::new(0.),
    );
    assert!(media.movies.is_empty());
    assert!(media.play("../anything").is_err());
    assert!(media.play("credits").is_err());
    assert!(media.call(0).is_err());
    assert!(media.messages.is_empty());
    assert!(captions(&[0; 7], &[]).is_empty());
}

#[test]
#[ignore = "requires installed PC game data"]
fn installed_languages_are_independent_and_bounded() {
    let root = root();
    let mut media = Media::load(&root, MasterGain::new(0.));
    let (text, audio) = locales(&root);
    println!("Career text: {text:?}, movies: {audio:?}");
    assert!(text.contains(&"English") && audio.contains(&"English"));
    let original = media.movies.clone();
    for language in text {
        media.set_language(language, "English");
        assert_eq!(media.text_locale, language);
        assert!(media.message(10).is_some());
        assert_eq!(media.movies, original);
        media.play("credits").unwrap();
        media.skip();
    }
    for language in audio {
        media.set_language("English", language);
        assert_eq!(media.text_locale, "English");
        let movie = &media.movies["storyfmv_rac01"];
        assert!(movie.file_name().unwrap().to_string_lossy().to_ascii_lowercase().contains(&language.to_ascii_lowercase()));
    }
    media.set_language("../../bad", "../bad");
    assert_eq!(media.text_locale, "English");
}

#[test]
#[ignore = "requires installed PC game data"]
fn supplied_text_and_movie_links() {
    let root = root();
    let mut media = Media::load(&root, MasterGain::new(0.));
    assert_eq!(media.messages.len(), 95);
    assert_eq!(
        media
            .messages
            .keys()
            .filter(|&&id| cues::cue(id).is_some())
            .count(),
        78
    );
    assert!(media
        .messages
        .values()
        .all(|msg| !msg.body.is_empty() && !msg.from.is_empty()));
    assert_eq!(media.movies.len(), 32);
    let text = fs::read(root.join("SUBTITLES/storyfmv_rac01")).unwrap();
    let cues = captions(&text, &media.language);
    assert_eq!(cues.len(), 11);
    assert_eq!(cues[0].0, 0);
    assert!(!cues[0].1.is_empty());
    assert_eq!(cues[1], (35, String::new()));
    assert_eq!(cues.iter().filter(|(_, s)| !s.is_empty()).count(), 7);
    media.play("credits").unwrap();
    assert!(matches!(&media.showing,Some(Showing::Roll(_,lines)) if lines.len()>500));

    let book = Book::load(&root).unwrap();
    let mut p = Profile::new(&book, "Media".to_string(), 1);
    let mut triggered = BTreeSet::new();
    for _ in 0..512 {
        if p.stage == Stage::Complete {
            break;
        }
        let next = p.simulate_next(&book).unwrap();
        let event = next.won.difference(&p.won).next().map(String::as_str);
        if event.is_some() || p.stage == Stage::Escape {
            triggered.extend(before(&book, &p, event));
        }
        triggered.extend(after(&book, &p, &next, event));
        let ids = delivered(&book, &p, false);
        assert!(!ids.contains(&96));
        if p.stage == Stage::Escape {
            assert!(ids.contains(&95));
            assert!(delivered(&book, &p, true).contains(&96));
        }
        p = next;
    }
    assert_eq!(p.stage, Stage::Complete);
    assert!(triggered.contains("credits"));
    for name in triggered.iter().filter(|n| n.as_str() != "credits") {
        assert!(media.movies.contains_key(name), "{name}");
    }
    for name in media
        .movies
        .keys()
        .filter(|n| n.starts_with("storyfmv") || n.starts_with("blacklist"))
    {
        assert!(triggered.contains(name), "{name} never triggered");
    }
}

#[test]
#[ignore = "requires ROCKPORT_FFMPEG and original PC movie"]
fn movie_starts_and_can_be_skipped_in_egui() {
    let mut media = Media::load(&root(), MasterGain::new(0.));
    let ctx = egui::Context::default();
    media.play("storyfmv_rac01").unwrap();
    let started = Instant::now();
    loop {
        let _ = ctx.run(Default::default(), |ctx| {
            assert!(media.overlay(ctx));
        });
        if let Some(Showing::Clip(movie, _)) = &media.showing {
            if movie.seconds() > 0.2 {
                assert_eq!(movie.texture.as_ref().unwrap().size(), [1024, 512]);
                break;
            }
        }
        assert!(started.elapsed() < Duration::from_secs(15));
        std::thread::sleep(Duration::from_millis(15));
    }
    let mut input = egui::RawInput::default();
    input.events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    });
    let _ = ctx.run(input, |ctx| {
        assert!(media.overlay(ctx));
    });
    assert!(media.showing.is_none());
}

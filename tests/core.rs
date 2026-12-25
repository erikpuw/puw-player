use puw_player::{
    artwork::fit_cover,
    i18n::{self, Language},
    lyrics::{active_line, parse_lrc},
    queue::{Queue, RepeatMode},
};

#[test]
fn cover_preserves_aspect_and_never_upscales() {
    assert_eq!(fit_cover(400, 200, 256), Some((256, 128)));
    assert_eq!(fit_cover(200, 400, 256), Some((128, 256)));
    assert_eq!(fit_cover(100, 100, 256), Some((100, 100)));
    assert_eq!(fit_cover(0, 200, 256), None);
}

#[test]
fn queue_repeat_respects_selected_playlist() {
    let mut q = Queue::new(vec![11, 22], 0);
    assert_eq!(q.advance(false), Some(22));
    assert_eq!(q.advance(false), None);
    q.repeat = RepeatMode::All;
    assert_eq!(q.advance(false), Some(11));
    q.repeat = RepeatMode::One;
    assert_eq!(q.advance(false), Some(11));
    assert_eq!(q.advance(true), Some(22));
    assert_eq!(Queue::new(vec![], 9).advance(false), None);
}

#[test]
fn shuffle_has_no_duplicates_and_previous_uses_history() {
    let mut q = Queue::new(vec![1, 2, 3, 4], 0);
    q.set_shuffle(true);
    let mut played = vec![q.current().unwrap()];
    while let Some(id) = q.advance(false) {
        played.push(id);
    }
    assert_eq!(played.len(), 4);
    let mut unique = played.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 4);
    assert_eq!(q.previous(), Some(played[2]));
    assert_eq!(q.advance(true), Some(played[3]));
}

#[test]
fn shuffle_from_middle_still_plays_every_track() {
    let mut q = Queue::new(vec![1, 2, 3, 4, 5], 3);
    q.set_shuffle(true);
    assert_eq!(q.current(), Some(4));
    let mut played = vec![4];
    while let Some(id) = q.advance(false) {
        played.push(id);
    }
    played.sort();
    assert_eq!(played, vec![1, 2, 3, 4, 5]);
}

#[test]
fn single_track_shuffle_and_repeat_are_bounded() {
    let mut q = Queue::new(vec![7], 0);
    q.set_shuffle(true);
    assert_eq!(q.advance(false), None);
    q.repeat = RepeatMode::All;
    assert_eq!(q.advance(false), Some(7));
}

#[test]
fn lyrics_parse_multiple_times_offset_and_malformed_lines() {
    let lines = parse_lrc(
        "[ar:Test]\n[offset:100]\n[00:01.00][00:03.5]Một câu\n[broken]Bỏ qua\n[00:02.00]Câu hai\n[00:03.50]Câu cùng lúc",
    );
    assert_eq!(lines.len(), 4);
    assert_eq!(lines[0].time_ms, 1100);
    assert_eq!(lines[2].time_ms, 3600);
    assert_eq!(active_line(&lines, 1099, 0), None);
    assert_eq!(active_line(&lines, 1100, 0), Some(0));
    assert_eq!(active_line(&lines, 2200, -200), Some(0));
    assert_eq!(active_line(&lines, 3700, 0), Some(3));
    assert_eq!(active_line(&lines, 1200, 0), Some(0));
}

#[test]
fn interface_language_switches_text() {
    let saved = ["Lưu", "Save", "保存", "저장", "保存", "บันทึก"];
    for (language, expected) in Language::ALL.into_iter().zip(saved) {
        i18n::set_language(language);
        assert_eq!(i18n::tr("Lưu", "Save"), expected);
        assert_eq!(Language::from_code(language.code()), language);
    }
    i18n::set_language(Language::default());
    assert_eq!(Language::from_code("xx"), Language::Vietnamese);
}

fn placeholders(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .split('{')
        .skip(1)
        .filter_map(|part| part.split('}').next())
        .collect();
    found.sort();
    found
}

fn string_literal(source: &str) -> Option<(&str, &str)> {
    let rest = source.trim_start().strip_prefix('"')?;
    rest.split_once('"')
}

#[test]
fn every_interface_text_is_translated() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pairs = 0;
    for (file, call) in [
        ("ui/player.slint", "I18n.t("),
        ("src/library.rs", "tr("),
        ("src/lyrics.rs", "tr("),
        ("src/main.rs", "tr("),
        ("src/media_keys.rs", "tr("),
        ("src/playback.rs", "tr("),
    ] {
        let source = std::fs::read_to_string(root.join(file)).unwrap();
        for after in source.split(call).skip(1) {
            let Some((vi, rest)) = string_literal(after) else {
                continue;
            };
            let Some((en, _)) = rest.trim_start().strip_prefix(',').and_then(string_literal) else {
                continue;
            };
            pairs += 1;
            for language in &Language::ALL[2..] {
                let text = i18n::translate(*language, vi, en);
                assert_ne!(text, en, "{file}: missing {} text", language.code());
                assert_eq!(placeholders(text), placeholders(en), "{file}: {en}");
            }
        }
    }
    assert!(pairs > 100, "only {pairs} texts were checked");
}

#[test]
fn removing_from_queue_keeps_the_current_song_in_place() {
    let mut q = Queue::new(vec![1, 2, 3, 4], 2);
    q.remove(1);
    assert_eq!(q.current(), Some(3));
    assert_eq!(q.neighbor(-1), Some(2));
    q.remove(4);
    assert_eq!(q.advance(true), None);
    q.remove(3);
    assert_eq!(q.ids(), &[2]);
    assert_eq!(q.current(), Some(2));
}

#[test]
fn latin_text_leaves_the_language_font() {
    for text in [
        "Cát Trắng Chậm",
        "Hồ Giăng",
        "Mưa",
        "Tra\u{306}ng",
        "Hiên Nhà",
        "Playlist",
        "Mưa 曲",
    ] {
        assert!(i18n::uses_latin_font(text), "{text}");
    }
    for text in ["曲を検索", "내 음악", "เพลง", "Love 曲"] {
        assert!(!i18n::uses_latin_font(text), "{text}");
    }
}

use assert_cmd::Command;
use morphema::{
    MorphemaEngine, Morpheme, MorphemeTable, MorphemeType, TransferAttempt, VocabularyWord,
};
use predicates::prelude::*;

#[test]
fn cli_segments_default_biology() {
    let mut cmd = Command::cargo_bin("morphema").unwrap();
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("bio = life"))
        .stdout(predicate::str::contains("logy = study or discourse"));
}

#[test]
fn cli_flags_false_friend() {
    let mut cmd = Command::cargo_bin("morphema").unwrap();
    cmd.args(["segment", "inflammable"])
        .assert()
        .success()
        .stdout(
            predicate::str::contains("False friend").or(predicate::str::contains("false friend")),
        );
}

#[test]
fn cli_prints_transfer_prompt() {
    let mut cmd = Command::cargo_bin("morphema").unwrap();
    cmd.args(["prompt", "biography"])
        .assert()
        .success()
        .stdout(predicate::str::contains("what might 'biography' mean"))
        .stdout(predicate::str::contains("life"));
}

#[test]
fn cli_prints_study_sheet() {
    let mut cmd = Command::cargo_bin("morphema").unwrap();
    cmd.args(["sheet", "biology,study of life", "audible,able to hear"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Morpheme Study Sheet"))
        .stdout(predicate::str::contains("biology"));
}

#[test]
fn library_supports_custom_morpheme_tables() {
    let mut table = MorphemeTable::new();
    table.insert(Morpheme::new("chron", MorphemeType::Root, "time"));
    table.insert(Morpheme::new("ic", MorphemeType::Suffix, "related to"));
    let mut engine = MorphemaEngine::new(table);
    let seg = engine.segment("chronic");
    assert!(seg.literal_construction.contains("time"));
    assert!(seg.literal_construction.contains("related to"));
}

#[test]
fn library_generates_mastery_map_after_segmentation() {
    let mut engine = MorphemaEngine::starter();
    engine.add_word(VocabularyWord::new("biology", "study of life"));
    engine.add_word(VocabularyWord::new("biography", "life writing"));
    let map = engine.mastery_map();
    assert!(map.get("bio").unwrap().contains(&"biology".to_string()));
}

#[test]
fn library_prioritizes_low_accuracy_morphemes() {
    let mut engine = MorphemaEngine::starter();
    engine.add_word(VocabularyWord::new("biology", "study of life"));
    engine.record_transfer_attempt(TransferAttempt {
        prompt_word: "biome".into(),
        known_parts_used: vec!["bio".into()],
        inferred_meaning: "book".into(),
        confidence: 0.7,
        correct: false,
        trap_type: Some("overgeneralization".into()),
    });
    let suggestions = engine.high_yield_suggestions(5);
    assert!(suggestions.iter().any(|s| s.morpheme == "bio"));
}

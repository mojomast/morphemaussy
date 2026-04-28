//! Morphema: a deterministic morphology engine for vocabulary transfer.
//!
//! The crate treats vocabulary words as reusable meaning-bearing pieces:
//! prefixes, roots, suffixes, inflections, compound parts, and traps.
//! It is intentionally offline and dependency-light so it can back CLIs,
//! PWAs, tutor worksheets, or classroom tools.

use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MorphemeType {
    Prefix,
    Root,
    Suffix,
    Inflection,
    CompoundPart,
    Unknown,
    FalseSplit,
}

impl MorphemeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Prefix => "prefix",
            Self::Root => "root",
            Self::Suffix => "suffix",
            Self::Inflection => "inflection",
            Self::CompoundPart => "compound_part",
            Self::Unknown => "unknown",
            Self::FalseSplit => "false_split",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Morpheme {
    pub form: String,
    pub normalized_form: String,
    pub kind: MorphemeType,
    pub gloss: String,
    pub variants: Vec<String>,
    pub language_origin: String,
    pub productivity_rank: f32,
    pub caution_notes: Vec<String>,
    examples: BTreeSet<String>,
    attempts: u32,
    successes: u32,
    false_alarms: u32,
}

impl Morpheme {
    pub fn new(form: &str, kind: MorphemeType, gloss: &str) -> Self {
        Self {
            form: form.to_lowercase(),
            normalized_form: normalize_surface(form),
            kind,
            gloss: gloss.to_string(),
            variants: Vec::new(),
            language_origin: "unknown".to_string(),
            productivity_rank: 0.5,
            caution_notes: Vec::new(),
            examples: BTreeSet::new(),
            attempts: 0,
            successes: 0,
            false_alarms: 0,
        }
    }

    pub fn with_variants(mut self, variants: &[&str]) -> Self {
        self.variants = variants.iter().map(|v| v.to_lowercase()).collect();
        self
    }

    pub fn with_origin(mut self, origin: &str) -> Self {
        self.language_origin = origin.to_string();
        self
    }

    pub fn with_caution(mut self, note: &str) -> Self {
        self.caution_notes.push(note.to_string());
        self
    }

    pub fn with_productivity(mut self, rank: f32) -> Self {
        self.productivity_rank = rank.clamp(0.0, 1.0);
        self
    }

    pub fn add_example(&mut self, word: &str) {
        self.examples.insert(word.to_lowercase());
    }

    pub fn examples(&self) -> Vec<String> {
        self.examples.iter().cloned().collect()
    }

    pub fn record_attempt(&mut self, correct: bool, false_alarm: bool) {
        self.attempts += 1;
        if correct {
            self.successes += 1;
        }
        if false_alarm {
            self.false_alarms += 1;
        }
        let accuracy = if self.attempts == 0 {
            0.0
        } else {
            self.successes as f32 / self.attempts as f32
        };
        let penalty = self.false_alarms as f32 * 0.08;
        let evidence = (self.examples.len() as f32 / 6.0).min(1.0) * 0.15;
        self.productivity_rank = (0.25 + accuracy * 0.65 + evidence - penalty).clamp(0.0, 1.0);
    }

    pub fn accuracy(&self) -> f32 {
        if self.attempts == 0 {
            0.0
        } else {
            self.successes as f32 / self.attempts as f32
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularyWord {
    pub text: String,
    pub source: String,
    pub domain_tag: String,
    pub user_definition: String,
    pub familiarity_rank: u8,
    pub active: bool,
}

impl VocabularyWord {
    pub fn new(text: &str, definition: &str) -> Self {
        Self {
            text: text.to_lowercase(),
            source: String::new(),
            domain_tag: String::new(),
            user_definition: definition.to_string(),
            familiarity_rank: 0,
            active: true,
        }
    }

    pub fn tagged(mut self, tag: &str) -> Self {
        self.domain_tag = tag.to_string();
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub text: String,
    pub normalized: String,
    pub kind: MorphemeType,
    pub gloss: String,
    pub confidence: f32,
    pub warnings: Vec<String>,
}

impl Segment {
    pub fn unknown(text: &str) -> Self {
        Self {
            text: text.to_string(),
            normalized: normalize_surface(text),
            kind: MorphemeType::Unknown,
            gloss: "unknown piece".to_string(),
            confidence: 0.1,
            warnings: vec!["not found in morpheme table".to_string()],
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Segmentation {
    pub word: String,
    pub ordered_parts: Vec<Segment>,
    pub confidence: f32,
    pub ambiguity_flags: Vec<String>,
    pub literal_construction: String,
}

impl Segmentation {
    pub fn known_part_count(&self) -> usize {
        self.ordered_parts
            .iter()
            .filter(|p| p.kind != MorphemeType::Unknown)
            .count()
    }

    pub fn has_warning_containing(&self, needle: &str) -> bool {
        let n = needle.to_lowercase();
        self.ambiguity_flags
            .iter()
            .any(|w| w.to_lowercase().contains(&n))
            || self
                .ordered_parts
                .iter()
                .flat_map(|p| &p.warnings)
                .any(|w| w.to_lowercase().contains(&n))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransferAttempt {
    pub prompt_word: String,
    pub known_parts_used: Vec<String>,
    pub inferred_meaning: String,
    pub confidence: f32,
    pub correct: bool,
    pub trap_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TransferPrompt {
    pub word: String,
    pub visible_parts: Vec<String>,
    pub question: String,
    pub expected_hint: String,
    pub trap_warning: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WordFamily {
    pub base_morpheme: String,
    pub members: Vec<String>,
    pub derivation_paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StudySuggestion {
    pub morpheme: String,
    pub reason: String,
    pub priority: f32,
}

#[derive(Clone, Debug, Default)]
pub struct MorphemeTable {
    by_form: HashMap<String, Morpheme>,
    alias_to_form: HashMap<String, String>,
}

impl MorphemeTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn starter_english() -> Self {
        let mut t = Self::new();
        let entries = vec![
            Morpheme::new("bio", MorphemeType::Root, "life")
                .with_origin("Greek")
                .with_productivity(0.92),
            Morpheme::new("graph", MorphemeType::Root, "write or record")
                .with_origin("Greek")
                .with_productivity(0.86),
            Morpheme::new("photo", MorphemeType::Root, "light")
                .with_origin("Greek")
                .with_productivity(0.88),
            Morpheme::new("spect", MorphemeType::Root, "look or observe")
                .with_variants(&["spec", "spic"])
                .with_origin("Latin")
                .with_productivity(0.82),
            Morpheme::new("aud", MorphemeType::Root, "hear")
                .with_origin("Latin")
                .with_productivity(0.80),
            Morpheme::new("bene", MorphemeType::Prefix, "good or well")
                .with_origin("Latin")
                .with_productivity(0.76),
            Morpheme::new("mal", MorphemeType::Prefix, "bad or poorly")
                .with_origin("Latin")
                .with_productivity(0.78),
            Morpheme::new("anti", MorphemeType::Prefix, "against")
                .with_origin("Greek")
                .with_productivity(0.86),
            Morpheme::new("in", MorphemeType::Prefix, "not or into")
                .with_variants(&["im", "il", "ir"])
                .with_origin("Latin")
                .with_caution("Can mean not OR into; inflammable is a false friend.")
                .with_productivity(0.55),
            Morpheme::new("re", MorphemeType::Prefix, "again or back")
                .with_origin("Latin")
                .with_productivity(0.84),
            Morpheme::new("ology", MorphemeType::Suffix, "study of")
                .with_origin("Greek")
                .with_productivity(0.90),
            Morpheme::new("logy", MorphemeType::Suffix, "study or discourse")
                .with_origin("Greek")
                .with_productivity(0.76),
            Morpheme::new("ist", MorphemeType::Suffix, "person who practices")
                .with_origin("Greek")
                .with_productivity(0.79),
            Morpheme::new("ic", MorphemeType::Suffix, "related to")
                .with_origin("Greek/Latin")
                .with_productivity(0.73),
            Morpheme::new("able", MorphemeType::Suffix, "capable of being")
                .with_origin("Latin")
                .with_productivity(0.82),
            Morpheme::new("ed", MorphemeType::Inflection, "past tense")
                .with_origin("English")
                .with_productivity(0.95),
            Morpheme::new("s", MorphemeType::Inflection, "plural or third person")
                .with_origin("English")
                .with_productivity(0.95),
            Morpheme::new(
                "awful",
                MorphemeType::FalseSplit,
                "semantic drift: no longer simply full of awe",
            )
            .with_caution("Treat as a whole word; modern meaning drifted."),
            Morpheme::new(
                "inflammable",
                MorphemeType::FalseSplit,
                "burns easily; in- is not negating here",
            )
            .with_caution("False friend: inflammable means flammable."),
        ];
        for e in entries {
            t.insert(e);
        }
        t
    }

    pub fn insert(&mut self, morpheme: Morpheme) {
        let canonical = morpheme.form.clone();
        self.alias_to_form
            .insert(canonical.clone(), canonical.clone());
        self.alias_to_form
            .insert(morpheme.normalized_form.clone(), canonical.clone());
        for v in &morpheme.variants {
            self.alias_to_form
                .insert(v.to_lowercase(), canonical.clone());
            self.alias_to_form
                .insert(normalize_surface(v), canonical.clone());
        }
        self.by_form.insert(canonical, morpheme);
    }

    pub fn get(&self, form: &str) -> Option<&Morpheme> {
        let key = form.to_lowercase();
        self.alias_to_form
            .get(&key)
            .or_else(|| self.alias_to_form.get(&normalize_surface(form)))
            .and_then(|c| self.by_form.get(c))
    }

    pub fn get_mut(&mut self, form: &str) -> Option<&mut Morpheme> {
        let key = form.to_lowercase();
        let canonical = self
            .alias_to_form
            .get(&key)
            .or_else(|| self.alias_to_form.get(&normalize_surface(form)))
            .cloned()?;
        self.by_form.get_mut(&canonical)
    }

    pub fn forms_by_length_desc(&self) -> Vec<String> {
        let mut forms: Vec<String> = self.alias_to_form.keys().cloned().collect();
        forms.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
        forms.dedup();
        forms
    }

    pub fn iter(&self) -> impl Iterator<Item = &Morpheme> {
        self.by_form.values()
    }
}

#[derive(Clone, Debug, Default)]
pub struct MorphemaEngine {
    pub table: MorphemeTable,
    words: BTreeMap<String, VocabularyWord>,
    attempts: Vec<TransferAttempt>,
}

impl MorphemaEngine {
    pub fn new(table: MorphemeTable) -> Self {
        Self {
            table,
            words: BTreeMap::new(),
            attempts: Vec::new(),
        }
    }

    pub fn starter() -> Self {
        Self::new(MorphemeTable::starter_english())
    }

    pub fn add_word(&mut self, word: VocabularyWord) {
        self.words.insert(word.text.clone(), word);
    }

    pub fn words(&self) -> Vec<&VocabularyWord> {
        self.words.values().collect()
    }

    pub fn segment(&mut self, word: &str) -> Segmentation {
        let lower = normalize_word(word);
        if let Some(false_entry) = self
            .table
            .get(&lower)
            .filter(|m| m.kind == MorphemeType::FalseSplit)
        {
            return Segmentation {
                word: lower.clone(),
                ordered_parts: vec![Segment {
                    text: lower.clone(),
                    normalized: false_entry.normalized_form.clone(),
                    kind: MorphemeType::FalseSplit,
                    gloss: false_entry.gloss.clone(),
                    confidence: 0.95,
                    warnings: false_entry.caution_notes.clone(),
                }],
                confidence: 0.95,
                ambiguity_flags: vec![
                    "false friend or semantic drift: do not over-segment".to_string()
                ],
                literal_construction: false_entry.gloss.clone(),
            };
        }

        let forms = self.table.forms_by_length_desc();
        let mut i = 0usize;
        let chars: Vec<char> = lower.chars().collect();
        let mut parts = Vec::new();
        while i < chars.len() {
            let remaining: String = chars[i..].iter().collect();
            let mut matched: Option<String> = None;
            for form in &forms {
                if form.len() < 2 {
                    continue;
                }
                if remaining.starts_with(form) {
                    matched = Some(form.clone());
                    break;
                }
            }
            if let Some(surface) = matched {
                let entry = self
                    .table
                    .get(&surface)
                    .expect("alias points to entry")
                    .clone();
                let mut warnings = entry.caution_notes.clone();
                if surface.len() <= 2 && entry.kind != MorphemeType::Inflection {
                    warnings.push("short match: verify it contributes meaning".to_string());
                }
                let text: String = chars[i..i + surface.len()].iter().collect();
                if let Some(m) = self.table.get_mut(&entry.form) {
                    m.add_example(&lower);
                }
                parts.push(Segment {
                    text,
                    normalized: entry.normalized_form,
                    kind: entry.kind,
                    gloss: entry.gloss,
                    confidence: (0.45 + entry.productivity_rank * 0.5).clamp(0.0, 1.0),
                    warnings,
                });
                i += surface.len();
            } else {
                let start = i;
                i += 1;
                while i < chars.len() {
                    let rem: String = chars[i..].iter().collect();
                    if forms.iter().any(|f| f.len() >= 2 && rem.starts_with(f)) {
                        break;
                    }
                    i += 1;
                }
                let unk: String = chars[start..i].iter().collect();
                parts.push(Segment::unknown(&unk));
            }
        }

        let mut flags = Vec::new();
        for p in &parts {
            flags.extend(p.warnings.iter().cloned());
        }
        if parts.iter().any(|p| p.kind == MorphemeType::Inflection)
            && parts
                .iter()
                .filter(|p| {
                    matches!(
                        p.kind,
                        MorphemeType::Root | MorphemeType::Prefix | MorphemeType::Suffix
                    )
                })
                .count()
                == 1
        {
            flags.push("mostly inflection: may not be a new vocabulary item".to_string());
        }
        if parts
            .iter()
            .filter(|p| p.kind == MorphemeType::Unknown)
            .count()
            > 0
        {
            flags.push(
                "contains unknown pieces; add or correct morphemes before trusting inference"
                    .to_string(),
            );
        }

        let confidence = if parts.is_empty() {
            0.0
        } else {
            parts.iter().map(|p| p.confidence).sum::<f32>() / parts.len() as f32
        };
        let literal_construction = parts
            .iter()
            .map(|p| format!("{} = {}", p.text, p.gloss))
            .collect::<Vec<_>>()
            .join(" + ");
        Segmentation {
            word: lower,
            ordered_parts: parts,
            confidence,
            ambiguity_flags: flags,
            literal_construction,
        }
    }

    pub fn record_transfer_attempt(&mut self, attempt: TransferAttempt) {
        for part in &attempt.known_parts_used {
            if let Some(m) = self.table.get_mut(part) {
                m.record_attempt(attempt.correct, attempt.trap_type.is_some());
            }
        }
        self.attempts.push(attempt);
    }

    pub fn transfer_prompt(&mut self, word: &str) -> TransferPrompt {
        let seg = self.segment(word);
        let visible_parts: Vec<String> = seg
            .ordered_parts
            .iter()
            .filter(|p| p.kind != MorphemeType::Unknown)
            .map(|p| p.text.clone())
            .collect();
        let trap_warning =
            if seg.has_warning_containing("false") || seg.has_warning_containing("drift") {
                Some("Watch for a false friend or semantic drift.".to_string())
            } else {
                None
            };
        TransferPrompt {
            word: seg.word.clone(),
            visible_parts,
            question: format!(
                "Given the parts [{}], what might '{}' mean?",
                seg.literal_construction, seg.word
            ),
            expected_hint: seg
                .ordered_parts
                .iter()
                .filter(|p| p.kind != MorphemeType::Unknown)
                .map(|p| p.gloss.clone())
                .collect::<Vec<_>>()
                .join("; "),
            trap_warning,
        }
    }

    pub fn word_family(&mut self, base: &str) -> WordFamily {
        let canonical = self
            .table
            .get(base)
            .map(|m| m.form.clone())
            .unwrap_or_else(|| normalize_surface(base));
        let keys: Vec<String> = self.words.keys().cloned().collect();
        let mut members = Vec::new();
        let mut paths = Vec::new();
        for w in keys {
            let seg = self.segment(&w);
            if seg
                .ordered_parts
                .iter()
                .any(|p| p.normalized == canonical || p.text == canonical)
            {
                members.push(w.clone());
                paths.push(format!("{}: {}", w, seg.literal_construction));
            }
        }
        members.sort();
        WordFamily {
            base_morpheme: canonical,
            members,
            derivation_paths: paths,
        }
    }

    pub fn high_yield_suggestions(&mut self, limit: usize) -> Vec<StudySuggestion> {
        let word_keys: Vec<String> = self.words.keys().cloned().collect();
        for w in word_keys {
            let _ = self.segment(&w);
        }
        let mut suggestions = Vec::new();
        for m in self.table.iter() {
            if m.kind == MorphemeType::FalseSplit || m.kind == MorphemeType::Unknown {
                continue;
            }
            let unlocks = m.examples.len() as f32;
            let fragility = 1.0 - m.accuracy();
            let caution = if m.caution_notes.is_empty() { 0.0 } else { 0.2 };
            let priority =
                unlocks * 0.45 + fragility * 0.35 + (1.0 - m.productivity_rank) * 0.2 + caution;
            if unlocks > 0.0 || !m.caution_notes.is_empty() {
                suggestions.push(StudySuggestion {
                    morpheme: m.form.clone(),
                    reason: format!(
                        "unlocks {} word(s), productivity {:.0}%, transfer accuracy {:.0}%",
                        unlocks,
                        m.productivity_rank * 100.0,
                        m.accuracy() * 100.0
                    ),
                    priority,
                });
            }
        }
        suggestions.sort_by(|a, b| {
            b.priority
                .partial_cmp(&a.priority)
                .unwrap()
                .then(a.morpheme.cmp(&b.morpheme))
        });
        suggestions.truncate(limit);
        suggestions
    }

    pub fn mastery_map(&mut self) -> BTreeMap<String, Vec<String>> {
        let keys: Vec<String> = self.words.keys().cloned().collect();
        for w in keys {
            let _ = self.segment(&w);
        }
        let mut map = BTreeMap::new();
        for m in self.table.iter() {
            let ex = m.examples();
            if !ex.is_empty() {
                map.insert(m.form.clone(), ex);
            }
        }
        map
    }

    pub fn study_sheet(&mut self) -> String {
        let mut out = String::from("# Morpheme Study Sheet\n\n");
        let keys: Vec<String> = self.words.keys().cloned().collect();
        for w in keys {
            let def = self
                .words
                .get(&w)
                .map(|x| x.user_definition.clone())
                .unwrap_or_default();
            let seg = self.segment(&w);
            out.push_str(&format!("## {}\n", w));
            if !def.is_empty() {
                out.push_str(&format!("Modern meaning: {}\n", def));
            }
            out.push_str(&format!(
                "Literal construction: {}\n",
                seg.literal_construction
            ));
            if !seg.ambiguity_flags.is_empty() {
                out.push_str(&format!("Cautions: {}\n", seg.ambiguity_flags.join("; ")));
            }
            out.push('\n');
        }
        out
    }

    pub fn import_plaintext(&mut self, text: &str) -> usize {
        let mut count = 0;
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (word, def) = trimmed.split_once(',').unwrap_or((trimmed, ""));
            self.add_word(VocabularyWord::new(word.trim(), def.trim()));
            count += 1;
        }
        count
    }
}

pub fn normalize_surface(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect()
}

pub fn normalize_word(s: &str) -> String {
    normalize_surface(s)
}

pub fn explain_allomorph(prefix: &str, following: &str) -> String {
    let p = prefix.to_lowercase();
    let next = following
        .chars()
        .next()
        .unwrap_or('\0')
        .to_ascii_lowercase();
    if p == "in" && ['b', 'm', 'p'].contains(&next) {
        "in- assimilates to im- before labial sounds".to_string()
    } else if p == "in" && next == 'l' {
        "in- assimilates to il- before l".to_string()
    } else if p == "in" && next == 'r' {
        "in- assimilates to ir- before r".to_string()
    } else if p.ends_with('e') {
        "final-e may drop before vowel-initial suffixes".to_string()
    } else {
        "no common allomorph rule detected".to_string()
    }
}

pub fn classify_practice_mix(attempts: &[TransferAttempt]) -> &'static str {
    if attempts.is_empty() {
        return "needs first transfer attempt";
    }
    let inferential = attempts
        .iter()
        .filter(|a| !a.known_parts_used.is_empty())
        .count() as f32
        / attempts.len() as f32;
    if inferential >= 0.80 {
        "transfer-heavy"
    } else if inferential >= 0.50 {
        "balanced"
    } else {
        "rote-heavy"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_contains_common_roots_and_affixes() {
        let t = MorphemeTable::starter_english();
        assert_eq!(t.get("bio").unwrap().gloss, "life");
        assert_eq!(t.get("im").unwrap().form, "in");
        assert_eq!(t.get("ology").unwrap().kind, MorphemeType::Suffix);
    }

    #[test]
    fn normalizes_surface_noise() {
        assert_eq!(normalize_surface(" Bio-logy! "), "biology");
    }

    #[test]
    fn greedy_segments_longest_suffix() {
        let mut engine = MorphemaEngine::starter();
        let seg = engine.segment("biology");
        assert!(seg.literal_construction.contains("bio = life"));
        assert!(seg
            .literal_construction
            .contains("logy = study or discourse"));
        assert_eq!(seg.known_part_count(), 2);
    }

    #[test]
    fn catches_false_friend_whole_word() {
        let mut engine = MorphemaEngine::starter();
        let seg = engine.segment("inflammable");
        assert_eq!(seg.ordered_parts[0].kind, MorphemeType::FalseSplit);
        assert!(seg.has_warning_containing("false"));
    }

    #[test]
    fn flags_unknown_pieces() {
        let mut engine = MorphemaEngine::starter();
        let seg = engine.segment("xylophone");
        assert!(seg
            .ordered_parts
            .iter()
            .any(|p| p.kind == MorphemeType::Unknown));
        assert!(seg.has_warning_containing("unknown"));
    }

    #[test]
    fn transfer_attempt_updates_productivity() {
        let mut engine = MorphemaEngine::starter();
        let before = engine.table.get("bio").unwrap().productivity_rank;
        engine.record_transfer_attempt(TransferAttempt {
            prompt_word: "biome".into(),
            known_parts_used: vec!["bio".into()],
            inferred_meaning: "life region".into(),
            confidence: 0.8,
            correct: true,
            trap_type: None,
        });
        let after = engine.table.get("bio").unwrap().productivity_rank;
        assert!(after >= before - 0.1);
        assert!(engine.table.get("bio").unwrap().accuracy() > 0.99);
    }

    #[test]
    fn transfer_prompt_exposes_known_parts() {
        let mut engine = MorphemaEngine::starter();
        let prompt = engine.transfer_prompt("biography");
        assert!(prompt.visible_parts.contains(&"bio".to_string()));
        assert!(prompt.expected_hint.contains("life"));
    }

    #[test]
    fn builds_word_family() {
        let mut engine = MorphemaEngine::starter();
        engine.add_word(VocabularyWord::new("biology", "study of life"));
        engine.add_word(VocabularyWord::new("biography", "life writing"));
        engine.add_word(VocabularyWord::new("audible", "able to be heard"));
        let family = engine.word_family("bio");
        assert_eq!(
            family.members,
            vec!["biography".to_string(), "biology".to_string()]
        );
    }

    #[test]
    fn high_yield_suggestions_rank_seen_morphemes() {
        let mut engine = MorphemaEngine::starter();
        engine.import_plaintext(
            "biology,study of life\nbiography,life story\nantibiotic,against life microbes",
        );
        let suggestions = engine.high_yield_suggestions(3);
        assert!(!suggestions.is_empty());
        assert!(suggestions.iter().any(|s| s.morpheme == "bio"));
    }

    #[test]
    fn study_sheet_is_printable_without_app() {
        let mut engine = MorphemaEngine::starter();
        engine.add_word(VocabularyWord::new("audible", "able to be heard"));
        let sheet = engine.study_sheet();
        assert!(sheet.contains("# Morpheme Study Sheet"));
        assert!(sheet.contains("Modern meaning"));
        assert!(sheet.contains("aud"));
    }

    #[test]
    fn import_plaintext_accepts_csv_like_lines() {
        let mut engine = MorphemaEngine::starter();
        assert_eq!(
            engine.import_plaintext("biology,study of life\nphotosynthesis,light putting together"),
            2
        );
        assert_eq!(engine.words().len(), 2);
    }

    #[test]
    fn allomorph_explanations_cover_in_prefix() {
        assert!(explain_allomorph("in", "possible").contains("im-"));
        assert!(explain_allomorph("in", "legal").contains("il-"));
        assert!(explain_allomorph("in", "regular").contains("ir-"));
    }

    #[test]
    fn practice_mix_classifies_transfer_heavy() {
        let attempts = vec![TransferAttempt {
            prompt_word: "biology".into(),
            known_parts_used: vec!["bio".into()],
            inferred_meaning: "life study".into(),
            confidence: 0.9,
            correct: true,
            trap_type: None,
        }];
        assert_eq!(classify_practice_mix(&attempts), "transfer-heavy");
    }
}

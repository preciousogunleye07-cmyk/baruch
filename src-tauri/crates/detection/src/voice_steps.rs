//! Spoken directions, wherever they fall in a sentence: "next verse", "go back
//! two verses", "last verse of the chapter", "next chapter", "go to 24".

use crate::direct::parser::parse_spoken_number;
use crate::direct::versification::max_verse;
use crate::types::{Detection, VerseRef};

/// A way to move from the verse on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    /// Forward or back this many verses.
    Verses(i32),
    /// Forward or back this many chapters, to verse 1.
    Chapters(i32),
    /// A verse of this chapter, by number alone.
    Verse(i32),
    FirstVerse,
    /// Counted from the end: 1 is the last verse, 2 the one before it.
    LastVerse(i32),
    FirstChapter,
    LastChapter,
}

/// One direction and the index of the word that completed it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceStep {
    pub go: Move,
    pub word: usize,
}

fn words(text: &str) -> Vec<String> {
    let mut w: Vec<String> = text
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != ':')
        .filter(|w| !w.is_empty())
        .map(ToString::to_string)
        .collect();
    // Speech-to-text often writes "next verse" as one word: "Lexus". Only in
    // a short command, so "he drove a Lexus" in a story is left alone.
    if w.len() <= 4 {
        let joined = ["lexus", "lexis", "nexus", "nexis", "lexu", "nextverse", "nexverse", "lexverse", "nexvers"];
        if let Some(i) = w.iter().position(|x| joined.contains(&x.as_str())) {
            w.splice(i..=i, ["next".to_string(), "verse".to_string()]);
        }
    }
    // "Neck's verse", "lex verse", "nest verse".
    if let Some(i) = w.windows(3).position(|p| p[0] == "neck" && p[1] == "s" && is_verse(&p[2])) {
        w.remove(i + 1);
    }
    for i in 0..w.len().saturating_sub(1) {
        if matches!(w[i].as_str(), "neck" | "necks" | "nex" | "lex" | "nest" | "nets" | "lets") && is_verse(&w[i + 1]) {
            if w[i] != "lets" || w.len() <= 3 {
                w[i] = "next".to_string();
            }
        }
    }
    w
}

/// "Verse", or what speech-to-text writes for it right after "next".
fn is_verse(w: &str) -> bool {
    matches!(w, "verse" | "verses" | "vers" | "vase" | "vest" | "vess" | "versus" | "bus" | "first" | "fast")
}

fn is_previous(w: &str) -> bool {
    matches!(w, "previous" | "previously" | "prev" | "preview" | "previews")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unit {
    Verse,
    Chapter,
}

fn unit(w: &str) -> Option<Unit> {
    match w {
        "verse" | "verses" | "vers" | "vase" | "vest" | "vess" | "versus" => Some(Unit::Verse),
        "chapter" | "chapters" | "chapta" | "charter" => Some(Unit::Chapter),
        _ => None,
    }
}

fn count(w: &str) -> Option<i32> {
    match w {
        "a" | "an" | "one" => Some(1),
        "couple" => Some(2),
        _ => w.parse().ok().or_else(|| parse_spoken_number(w)).filter(|n| (1..=50).contains(n)),
    }
}

/// Words that ask for something to be done, not only talked about.
const ASKING: &[&str] = &[
    "go", "move", "jump", "skip", "take", "show", "display", "open", "read", "turn", "see", "scroll", "run", "bring",
    "put", "project", "check", "come", "give", "start", "back", "drop", "rush", "land", "quickly", "quick", "fast",
];

/// Politeness and small words around a command.
const FILLER: &[&str] = &[
    "okay", "ok", "please", "let", "s", "us", "lets", "go", "to", "the", "and", "now", "move", "on", "one", "oya",
    "abeg", "make", "we", "sir", "ma", "media", "kindly", "just", "can", "you", "take", "me", "it", "quickly", "quick",
    "fast", "faster", "so", "then", "alright", "church", "brother", "sister", "step", "come", "scroll", "read", "for",
];

fn by(unit: Unit, n: i32) -> Move {
    match unit {
        Unit::Verse => Move::Verses(n),
        Unit::Chapter => Move::Chapters(n),
    }
}

/// Every direction in `text`, in the order spoken. `finished` is false while
/// the sentence may still grow; then only unmistakable commands count, so a
/// move is never made on half a phrase.
pub fn voice_steps(text: &str, finished: bool) -> Vec<VoiceStep> {
    let w = words(text);
    let at = |i: usize| w.get(i).map_or("", String::as_str);
    let asked = w.len() <= 5 || w.iter().any(|x| ASKING.contains(&x.as_str()));
    // "The last verse of that hymn" is not in the Bible.
    let singing = w.iter().any(|x| matches!(x.as_str(), "hymn" | "song" | "stanza" | "chorus" | "lyrics"));
    let mut steps: Vec<VoiceStep> = Vec::new();
    let mut i = 0;
    while i < w.len() {
        if let Some((go, len)) = direction(&w, i, finished, asked, singing) {
            steps.push(VoiceStep { go, word: i + len - 1 });
            i += len;
        } else {
            i += 1;
        }
    }
    if steps.is_empty() && finished && !w.is_empty() {
        let core: Vec<&str> = w.iter().map(String::as_str).filter(|x| !FILLER.contains(x)).collect();
        let joined = w.join(" ");
        let says = |phrases: &[&str]| phrases.iter().any(|p| joined.ends_with(p));
        let go = match core.as_slice() {
            ["next" | "forward" | "front" | "continue" | "proceed" | "following" | "another" | "more" | "down"]
            | ["continue" | "keep", "reading"] => Move::Verses(1),
            [] if says(&["read on", "go on"]) => Move::Verses(1),
            ["carry"] if says(&["carry on"]) => Move::Verses(1),
            ["back" | "backward" | "backwards" | "up"] => Move::Verses(-1),
            [x] if is_previous(x) => Move::Verses(-1),
            [n] if matches!(at(0), "go" | "jump" | "move" | "skip" | "let" | "lets" | "take") && joined.contains(" to ") => {
                match n.parse().ok().or_else(|| parse_spoken_number(n)) {
                    Some(n) => Move::Verse(n),
                    None => return steps,
                }
            }
            ["jump", n] if joined.contains(" to ") => match n.parse().ok().or_else(|| parse_spoken_number(n)) {
                Some(n) => Move::Verse(n),
                None => return steps,
            },
            _ => return steps,
        };
        steps.push(VoiceStep { go, word: w.len() - 1 });
    }
    steps
}

/// The direction starting at word `i`, and how many words it takes.
fn direction(w: &[String], i: usize, finished: bool, asked: bool, singing: bool) -> Option<(Move, usize)> {
    let at = |i: usize| w.get(i).map_or("", String::as_str);
    let before = |n: usize| i.checked_sub(n).map_or("", at);
    let this = at(i);
    let next = at(i + 1);
    // "Your next chapter" and "the next chapter of your life" are preaching.
    let chapter_ok = |end: usize| {
        finished && asked && at(end) != "of" && !matches!(before(1), "your" | "my" | "his" | "her" | "their" | "our" | "new")
    };
    let relative = |unit: Unit, n: i32, len: usize| {
        (unit == Unit::Verse || chapter_ok(i + len)).then_some((by(unit, n), len))
    };

    if matches!(this, "next" | "following") {
        // "Skip the next verse" lands on the one after it.
        let extra = i32::from(before(1) == "skip" || (before(1) == "the" && before(2) == "skip"));
        if is_verse(next) {
            return Some((Move::Verses(1 + extra), 2));
        }
        if let Some(u) = unit(next) {
            return relative(u, 1 + extra, 2);
        }
        // "The next two verses" begin with the next one.
        if count(next).is_some() && unit(at(i + 2)) == Some(Unit::Verse) {
            return Some((Move::Verses(1), 3));
        }
    }
    if is_previous(this) {
        if is_verse(next) || next == "one" {
            return Some((Move::Verses(-1), 2));
        }
        if let Some(u) = unit(next) {
            return relative(u, -1, 2);
        }
    }
    if this == "skip" {
        let j = i + 1 + usize::from(matches!(next, "the" | "this" | "that"));
        if let Some(u) = unit(at(j)).filter(|_| j > i + 1) {
            return relative(u, 1, j + 1 - i);
        }
        if let (Some(n), Some(u)) = (count(at(j)), unit(at(j + 1))) {
            return relative(u, n, j + 2 - i);
        }
    }
    let going = |n: usize| matches!(before(n), "go" | "move" | "come" | "scroll" | "step" | "jump" | "skip" | "going");
    let way = match this {
        "back" | "backward" | "backwards" => -1,
        "up" if going(1) => -1,
        "forward" | "forwards" | "ahead" => 1,
        "down" | "front" | "on" if going(1) => 1,
        _ => 0,
    };
    if way != 0 {
        let j = i + 1 + usize::from(next == "by");
        if let (Some(n), Some(u)) = (count(at(j)), unit(at(j + 1))) {
            return relative(u, way * n, j + 2 - i);
        }
    }
    if let (Some(n), Some(u)) = (count(this), unit(next)) {
        let (way, sure) = match at(i + 2) {
            "back" | "backward" | "backwards" => (-1, true),
            "forward" | "forwards" | "ahead" => (1, true),
            "before" | "up" | "earlier" | "above" => (-1, false),
            "after" | "down" | "later" | "further" | "below" => (1, false),
            _ => (0, false),
        };
        let told = going(1) || going(2) || w.len() <= 4;
        if way != 0 && (sure || (finished && told)) {
            return relative(u, way * n, 3);
        }
    }
    if (this == "another" || (this == "one" && next == "more")) && asked {
        let j = i + 1 + usize::from(this == "one");
        if let Some(u) = unit(at(j)) {
            return relative(u, 1, j + 1 - i);
        }
    }
    if finished && this == "verse" && matches!(before(1), "the" | "a" | "one") && at(i + 2) != "us" {
        match next {
            "before" | "above" => return Some((Move::Verses(-1), 2)),
            "after" | "below" | "following" => return Some((Move::Verses(1), 2)),
            _ => {}
        }
    }
    if !finished || !asked || singing {
        return None;
    }

    // The two ends of a chapter or a book.
    let last = match this {
        "last" | "final" | "end" | "ending" | "bottom" | "closing" => true,
        "first" | "beginning" | "start" | "top" | "opening" => false,
        _ => return None,
    };
    if matches!(this, "last" | "final" | "closing" | "first" | "opening") {
        // "The last two verses" begin with the second from the end.
        let n = count(next).filter(|_| unit(at(i + 2)) == Some(Unit::Verse));
        let j = i + 1 + usize::from(n.is_some());
        // "The last verse we read" asks for that one again.
        if matches!(at(j + 1), "we" | "you" | "i" | "that" | "he" | "she") {
            return None;
        }
        return match (unit(at(j))?, last) {
            (Unit::Verse, true) => Some((Move::LastVerse(n.unwrap_or(1)), j + 1 - i)),
            (Unit::Verse, false) => Some((Move::FirstVerse, j + 1 - i)),
            (Unit::Chapter, true) => Some((Move::LastChapter, j + 1 - i)),
            (Unit::Chapter, false) => Some((Move::FirstChapter, j + 1 - i)),
        };
    }
    // "End of the chapter", "beginning of Genesis": needs a verb, because
    // "at the end of the chapter we see" only describes.
    let told = w[..i].iter().any(|x| ASKING.contains(&x.as_str()));
    if next != "of" || !(told || w.len() <= 5) || matches!(before(2), "at" | "in" | "by") {
        return None;
    }
    let scripture = w[i + 2..].iter().take(4).any(|x| unit(x) == Some(Unit::Chapter) || x == "book" || is_book(x));
    scripture.then_some((if last { Move::LastVerse(1) } else { Move::FirstVerse }, 2))
}

fn is_book(w: &str) -> bool {
    crate::direct::books::BOOKS.iter().any(|b| b.name.to_lowercase().split(' ').any(|part| part.len() > 2 && part == w))
}

/// A Bible version asked for by voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionAsk {
    Named(&'static str),
    /// "Another version": whichever comes next.
    Another,
}

impl VersionAsk {
    /// The abbreviation, or `None` for the next version.
    pub fn abbreviation(self) -> Option<&'static str> {
        match self {
            Self::Named(a) => Some(a),
            Self::Another => None,
        }
    }
}

/// How versions are spoken. Longer names come first, so "New King James" is
/// not taken for "King James".
const VERSIONS: &[(&str, &[&str])] = &[
    ("NKJV", &["new king james", "nkjv", "n k j v"]),
    ("KJV", &["king james", "kjv", "k j v", "kjb", "authorised version", "authorized version"]),
    ("NIV", &["niv", "n i v", "new international"]),
    ("NLT", &["nlt", "n l t", "new living"]),
    ("ESV", &["esv", "e s v", "english standard"]),
    ("NASB", &["nasb", "new american standard"]),
    ("AMP", &["amplified", "amp version"]),
    ("MSG", &["message version", "message translation", "message bible", "msg"]),
    ("CSB", &["csb", "christian standard"]),
    ("GNT", &["good news", "gnt"]),
    ("BSB", &["berean", "bsb", "b s b"]),
    ("ASV", &["american standard", "asv"]),
    ("NHEB", &["new heart", "nheb"]),
    ("BBE", &["basic english", "bbe"]),
    ("YLT", &["young s literal", "youngs literal", "young literal", "ylt"]),
];

/// "Change to NIV", "read it in the King James", "another version please".
pub fn version_ask(text: &str) -> Option<VersionAsk> {
    let w = words(text);
    let joined = format!(" {} ", w.join(" "));
    let has = |p: &str| joined.contains(&format!(" {p} "));
    let asking = w.len() <= 6
        || [
            "change", "switch", "use", "give", "show", "read", "put", "display", "project", "bring", "version",
            "translation", "in", "oya", "abeg", "have", "want", "need", "let", "go",
        ]
        .iter()
        .any(|c| w.iter().any(|x| x == c));
    if asking {
        if let Some((abbreviation, _)) = VERSIONS.iter().find(|(_, names)| names.iter().any(|n| has(n))) {
            return Some(VersionAsk::Named(abbreviation));
        }
    }
    let another = ["another", "different", "next", "other", "change", "switch"]
        .iter()
        .any(|a| ["version", "translation"].iter().any(|v| has(&format!("{a} {v}")) || has(&format!("{a} the {v}"))));
    another.then_some(VersionAsk::Another)
}

/// "Media team, where is that scripture?" Thanking them is not a call.
pub fn calls_media(text: &str) -> bool {
    let w = words(text);
    let has = |options: &[&str]| w.iter().any(|x| options.contains(&x.as_str()));
    if has(&["thank", "thanks", "appreciate", "appreciating", "celebrate", "clap", "bless", "join", "joining", "social"]) {
        return false;
    }
    let team = w.windows(2).any(|p| {
        matches!(p[0].as_str(), "media" | "projection" | "projector" | "screen" | "multimedia")
            && matches!(p[1].as_str(), "team" | "people" | "department" | "crew" | "guys" | "unit" | "please" | "abeg" | "where")
    });
    let joined = w.join(" ");
    team || matches!(joined.as_str(), "media" | "hello media" | "media media" | "please media")
        || [
            "where is the scripture", "where is the verse", "where is that scripture", "where is that verse",
            "it is not showing", "it s not showing", "not showing on the screen", "not on the screen",
            "wrong scripture", "wrong verse", "that is not the verse", "that s not the verse",
            "put it on the screen", "show it on the screen", "scripture on the screen", "verse on the screen",
        ]
        .iter()
        .any(|p| joined.contains(p))
}

/// Where a direction leads. `at` is the verse on screen, or the chapter named
/// in the same breath; `whole_book` when only a book was named.
pub fn land(go: Move, at: (i32, i32, i32), whole_book: bool) -> Option<(i32, i32, i32)> {
    let (book, mut chapter, mut verse) = at;
    let chapters = (1..).take_while(|&c| max_verse(book, c).is_some()).last()?;
    match go {
        Move::Verses(n) => {
            verse += n;
            while verse < 1 {
                chapter -= 1;
                verse += max_verse(book, chapter)?;
            }
            while verse > max_verse(book, chapter)? {
                verse -= max_verse(book, chapter)?;
                chapter += 1;
            }
        }
        Move::Chapters(n) => (chapter, verse) = (chapter + n, 1),
        Move::Verse(n) => verse = n,
        Move::FirstVerse => (chapter, verse) = (if whole_book { 1 } else { chapter }, 1),
        Move::LastVerse(n) => {
            if whole_book {
                chapter = chapters;
            }
            verse = (max_verse(book, chapter)? - n + 1).max(1);
        }
        Move::FirstChapter => (chapter, verse) = (1, 1),
        Move::LastChapter => (chapter, verse) = (chapters, 1),
    }
    (1..=max_verse(book, chapter)?).contains(&verse).then_some((book, chapter, verse))
}

/// Whether `text` is about moving and gives no verse number to go to.
pub fn only_moves(text: &str) -> bool {
    let w = words(text);
    let numbered = w.windows(2).any(|p| unit(&p[0]) == Some(Unit::Verse) && count(&p[1]).is_some());
    !numbered && !voice_steps(text, true).is_empty()
}

/// Whether `text` gives a chapter number of its own.
pub fn names_chapter(text: &str) -> bool {
    let w = words(text);
    w.windows(2).any(|p| {
        let number = p[1].starts_with(|c: char| c.is_ascii_digit()) || parse_spoken_number(&p[1]).is_some();
        number && (unit(&p[0]) == Some(Unit::Chapter) || is_book(&p[0]))
    })
}

/// What has already been acted on while one sentence is still being heard.
/// Online services resend the whole sentence with every new word, so without
/// this an earlier verse or command would be obeyed again and again.
#[derive(Debug, Default)]
pub struct Utterance {
    refs: Vec<VerseRef>,
    last: Option<VerseRef>,
    steps: usize,
    /// A direction already opened the chapter this sentence names.
    pub opened: bool,
    called: bool,
    versioned: bool,
}

fn same(a: &VerseRef, b: &VerseRef) -> bool {
    (a.book_number, a.chapter, a.verse_start) == (b.book_number, b.chapter, b.verse_start)
}

impl Utterance {
    /// Keeps only the references not yet acted on. A finished sentence also
    /// brings back its final reference if a wrong one was shown on the way.
    pub fn new_refs(&mut self, found: Vec<Detection>, finished: bool) -> Vec<Detection> {
        let Some(target) = found.last().map(|d| d.verse_ref.clone()) else {
            return found;
        };
        let correct = finished && !self.last.as_ref().is_some_and(|l| same(l, &target));
        let new: Vec<Detection> = found
            .into_iter()
            .filter(|d| {
                !self.refs.iter().any(|r| same(r, &d.verse_ref)) || (correct && same(&d.verse_ref, &target))
            })
            .collect();
        if let Some(d) = new.last() {
            self.last = Some(d.verse_ref.clone());
        }
        self.refs.extend(new.iter().map(|d| d.verse_ref.clone()));
        new
    }

    /// The steps in `text` not yet taken. After a reference heard in the same
    /// pass, only steps spoken after it count.
    pub fn new_steps(&mut self, text: &str, finished: bool, after_reference: bool) -> Vec<Move> {
        let all = voice_steps(text, finished);
        let mut from = self.steps.min(all.len());
        if after_reference {
            let end = last_number_word(text).unwrap_or(0);
            from = from.max(all.iter().filter(|s| s.word < end).count());
        }
        self.steps = self.steps.max(all.len());
        all[from..].iter().map(|s| s.go).collect()
    }

    /// A change of Bible version asked for in this sentence, once.
    pub fn version_ask(&mut self, text: &str) -> Option<VersionAsk> {
        if self.versioned {
            return None;
        }
        let ask = version_ask(text)?;
        self.versioned = true;
        Some(ask)
    }

    /// True once per sentence, when the preacher asks the media team for help.
    pub fn calls_media(&mut self, text: &str) -> bool {
        let first = !self.called && calls_media(text);
        self.called |= first;
        first
    }

    /// Whether any direction in this sentence has been followed.
    pub fn moved(&self) -> bool {
        self.steps > 0
    }
}

/// Index of the last number in `text`, which is where a reference ends.
pub fn last_number_word(text: &str) -> Option<usize> {
    words(text).iter().rposition(|w| {
        w.starts_with(|c: char| c.is_ascii_digit()) || parse_spoken_number(w).is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moves(text: &str, finished: bool) -> Vec<Move> {
        voice_steps(text, finished).iter().map(|s| s.go).collect()
    }

    /// Verse steps only; any other direction fails the test.
    fn steps(text: &str, finished: bool) -> Vec<i32> {
        moves(text, finished).iter().map(|m| match m { Move::Verses(n) => *n, other => panic!("{text}: {other:?}") }).collect()
    }

    #[test]
    fn pastors_move_in_many_ways() {
        use Move::*;
        for (text, go) in [
            ("skip two verses", Verses(2)), ("go back 3 verses", Verses(-3)), ("two verses back", Verses(-2)),
            ("let's move forward by two verses", Verses(2)), ("read the next two verses", Verses(1)),
            ("skip the next verse", Verses(2)), ("go down one verse", Verses(1)), ("one more verse", Verses(1)),
            ("abeg make we go back one verse", Verses(-1)), ("another verse please", Verses(1)),
            ("the verse after that", Verses(1)), ("continue reading", Verses(1)), ("continue", Verses(1)),
            ("read on", Verses(1)), ("oya next", Verses(1)), ("go front", Verses(1)), ("carry on", Verses(1)),
            ("next chapter", Chapters(1)), ("let us go to the previous chapter", Chapters(-1)),
            ("go back two chapters", Chapters(-2)), ("skip this chapter", Chapters(1)),
            ("Move to the last verse in Genesis chapter 22", LastVerse(1)), ("last verse", LastVerse(1)),
            ("let's go to the end of the chapter", LastVerse(1)), ("Now let's move to the end of Genesis", LastVerse(1)),
            ("read the last two verses", LastVerse(2)), ("quickly the first verse", FirstVerse),
            ("take us to the beginning of the chapter", FirstVerse), ("go to the top of the chapter", FirstVerse),
            ("open the last chapter of Revelation", LastChapter), ("go to the first chapter", FirstChapter),
            ("go to 24", Verse(24)), ("let's jump to twelve", Verse(12)),
        ] {
            assert_eq!(moves(text, true), [go], "{text}");
        }
    }

    #[test]
    fn hears_a_version_asked_for() {
        use VersionAsk::*;
        for (text, ask) in [
            ("change to NIV", Named("NIV")), ("can I have the New King James", Named("NKJV")),
            ("read it in the King James", Named("KJV")), ("switch to n l t please", Named("NLT")),
            ("abeg give us the amplified", Named("AMP")), ("let us use the new american standard", Named("NASB")),
            ("another version", Another), ("can I have a different translation", Another),
            ("change the version", Another), ("ESV", Named("ESV")),
        ] {
            assert_eq!(version_ask(text), Some(ask), "{text}");
        }
        for text in ["the message of the cross is foolishness to them that perish", "I want to share a message with you this morning about faith and love", "the next verse"] {
            assert_eq!(version_ask(text), None, "{text}");
        }
        let mut u = Utterance::default();
        assert!(u.version_ask("change to NIV").is_some() && u.version_ask("change to NIV please").is_none());
    }

    #[test]
    fn hears_a_call_for_the_media_team() {
        for text in ["media team please", "Media team, where is that scripture", "it's not showing", "projection people", "media"] {
            assert!(calls_media(text), "{text}");
        }
        for text in ["we thank God for the media team", "follow us on social media people", "the media lies", "join the media team"] {
            assert!(!calls_media(text), "{text}");
        }
        let mut u = Utterance::default();
        assert_eq!([u.calls_media("media"), u.calls_media("media team"), u.calls_media("media team please")], [true, false, false]);
    }

    #[test]
    fn next_verse_heard_as_one_word() {
        for text in ["Lexus", "Lexus please", "okay Lexus", "nexus", "neck's verse", "lex verse"] {
            assert_eq!(steps(text, true), [1], "{text}");
        }
        assert!(steps("he drove a brand new Lexus to church", true).is_empty());
    }

    #[test]
    fn landing_places() {
        let abraham = (1, 22, 1);
        assert_eq!(land(Move::LastVerse(1), abraham, false), Some((1, 22, 24)));
        assert_eq!(land(Move::LastVerse(1), abraham, true), Some((1, 50, 26)));
        assert_eq!(land(Move::Verses(-2), abraham, false), Some((1, 21, 33)));
        assert_eq!(land(Move::Verses(30), abraham, false), Some((1, 23, 7)));
        assert_eq!(land(Move::Chapters(1), abraham, false), Some((1, 23, 1)));
        assert_eq!(land(Move::LastChapter, abraham, false), Some((1, 50, 1)));
        assert_eq!(land(Move::Verse(40), abraham, false), None);
        assert_eq!(land(Move::Verses(-1), (1, 1, 1), false), None);
        assert_eq!(land(Move::Chapters(1), (66, 22, 1), false), None);
    }

    #[test]
    fn chapters_named_in_the_same_breath() {
        assert!(names_chapter("the last verse in Genesis chapter 22") && names_chapter("end of Genesis 22"));
        assert!(!names_chapter("the end of Genesis") && !names_chapter("last verse"));
    }

    #[test]
    fn hears_steps_inside_a_sentence() {
        assert_eq!(steps("next verse", false), [1]);
        assert_eq!(steps("Okay, next verse. Next verse!", false), [1, 1]);
        assert_eq!(steps("next verse let's go to the previous one", false), [1, -1]);
        assert_eq!(steps("can we see the previous verse please", false), [-1]);
        assert_eq!(steps("let’s go to the next vest", false), [1]);
        assert_eq!(steps("the verse before", true), [-1]);
    }

    #[test]
    fn short_commands_wait_for_the_end() {
        for (text, by) in [("next", 1), ("okay go back", -1), ("the next one", 1), ("previous", -1)] {
            assert_eq!(steps(text, false), [0; 0], "{text}");
            assert_eq!(steps(text, true), [by], "{text}");
        }
    }

    #[test]
    fn ordinary_speech_is_left_alone() {
        for text in [
            "the next day he saw John", "next week we will continue", "he went back to the city",
            "who is next to the king", "a precious gift", "God is opening the next chapter of your life",
            "this is your next chapter", "at the end of the chapter we see that God is faithful",
            "the last verse says that God is love and he never fails", "in the last days perilous times shall come",
            "let us sing the last verse of that hymn", "give me the end of the matter", "he went up two times",
            "I will go to school and come back", "from the beginning of the year God has been good",
            "the first verse we read this morning", "we go up to Jerusalem", "back in the day two people came",
        ] {
            assert_eq!(steps(text, true), [0; 0], "{text}");
        }
    }

    #[test]
    fn a_growing_sentence_is_obeyed_once() {
        let mut detector = crate::DirectDetector::new();
        let mut u = Utterance::default();
        let mut hear = |text: &str, finished: bool| {
            let refs = u.new_refs(detector.detect(text), finished);
            let steps = u.new_steps(text, finished, !refs.is_empty());
            (refs.iter().map(|d| d.verse_ref.verse_start).collect::<Vec<_>>(), steps)
        };
        assert_eq!(hear("Matthew chapter 1 verse 3", false), (vec![3], vec![]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next", false), (vec![], vec![]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse", false), (vec![], vec![Move::Verses(1)]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse next verse", false), (vec![], vec![Move::Verses(1)]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse next verse previous verse", true), (vec![], vec![Move::Verses(-1)]));
    }

    #[test]
    fn a_whole_sentence_at_once_is_obeyed_in_order() {
        let mut u = Utterance::default();
        let refs = u.new_refs(crate::DirectDetector::new().detect("next verse John 3:16 next verse"), true);
        assert_eq!(refs.len(), 1);
        assert_eq!(u.new_steps("next verse John 3:16 next verse", true, true), [Move::Verses(1)]);
    }

    #[test]
    fn a_corrected_reference_wins() {
        let mut detector = crate::DirectDetector::new();
        let mut u = Utterance::default();
        let mut verse = |text: &str, finished| u.new_refs(detector.detect(text), finished).last().map(|d| d.verse_ref.verse_start);
        assert_eq!(verse("John 3:16", false), Some(16));
        assert_eq!(verse("John 3:17", false), Some(17));
        assert_eq!(verse("John 3:16", true), Some(16));
    }

    #[test]
    fn finds_where_the_reference_ends() {
        assert_eq!(last_number_word("Matthew chapter 1 verse 3 next verse"), Some(4));
        assert_eq!(last_number_word("next verse"), None);
    }
}

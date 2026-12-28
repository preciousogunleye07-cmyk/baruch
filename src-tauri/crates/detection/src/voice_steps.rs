//! "Next verse" and "previous verse", wherever they fall in a sentence.

use crate::types::{Detection, VerseRef};

/// One spoken step: +1 for next, -1 for previous.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceStep {
    pub by: i32,
    /// Index of the word that completed the command.
    pub word: usize,
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != ':')
        .filter(|w| !w.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// "Verse", or what speech-to-text writes for it right after "next".
fn is_verse(w: &str) -> bool {
    matches!(w, "verse" | "verses" | "vers" | "vase" | "vest" | "vess" | "versus" | "bus" | "first" | "fast")
}

fn is_previous(w: &str) -> bool {
    matches!(w, "previous" | "previously" | "prev" | "preview" | "previews")
}

/// Every step in `text`, in the order spoken. `finished` is false while the
/// sentence may still grow; then only unmistakable commands count, so a step
/// is never taken on half a phrase.
pub fn voice_steps(text: &str, finished: bool) -> Vec<VoiceStep> {
    let w = words(text);
    let at = |i: usize| w.get(i).map_or("", String::as_str);
    let mut steps = Vec::new();
    for word in 1..w.len() {
        let (before, this) = (at(word - 1), at(word));
        let by = if matches!(before, "next" | "following") && is_verse(this) {
            1
        } else if is_previous(before) && (is_verse(this) || this == "one") {
            -1
        } else if finished && before == "verse" && this == "before" && word > 1 && matches!(at(word.wrapping_sub(2)), "the" | "a" | "one") {
            -1
        } else {
            continue;
        };
        steps.push(VoiceStep { by, word });
    }
    if steps.is_empty() && finished && !w.is_empty() {
        const FILLER: &[&str] =
            &["okay", "ok", "please", "let", "s", "us", "lets", "go", "to", "the", "and", "now", "move", "on", "one"];
        let core: Vec<&str> = w.iter().map(String::as_str).filter(|x| !FILLER.contains(x)).collect();
        let by = match core.as_slice() {
            ["next"] => 1,
            ["back"] => -1,
            [x] if is_previous(x) => -1,
            _ => return steps,
        };
        steps.push(VoiceStep { by, word: w.len() - 1 });
    }
    steps
}

/// What has already been acted on while one sentence is still being heard.
/// Online services resend the whole sentence with every new word, so without
/// this an earlier verse or command would be obeyed again and again.
#[derive(Debug, Default)]
pub struct Utterance {
    refs: Vec<VerseRef>,
    last: Option<VerseRef>,
    steps: usize,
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
    pub fn new_steps(&mut self, text: &str, finished: bool, after_reference: bool) -> Vec<i32> {
        let all = voice_steps(text, finished);
        let mut from = self.steps.min(all.len());
        if after_reference {
            let end = last_number_word(text).unwrap_or(0);
            from = from.max(all.iter().filter(|s| s.word < end).count());
        }
        self.steps = self.steps.max(all.len());
        all[from..].iter().map(|s| s.by).collect()
    }
}

/// Index of the last number in `text`, which is where a reference ends.
pub fn last_number_word(text: &str) -> Option<usize> {
    words(text).iter().rposition(|w| {
        w.starts_with(|c: char| c.is_ascii_digit()) || crate::direct::parser::parse_spoken_number(w).is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(text: &str, finished: bool) -> Vec<i32> {
        voice_steps(text, finished).iter().map(|s| s.by).collect()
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
            "next chapter", "who is next to the king", "the first verse", "a precious gift",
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
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse", false), (vec![], vec![1]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse next verse", false), (vec![], vec![1]));
        assert_eq!(hear("Matthew chapter 1 verse 3 next verse next verse previous verse", true), (vec![], vec![-1]));
    }

    #[test]
    fn a_whole_sentence_at_once_is_obeyed_in_order() {
        let mut u = Utterance::default();
        let refs = u.new_refs(crate::DirectDetector::new().detect("next verse John 3:16 next verse"), true);
        assert_eq!(refs.len(), 1);
        assert_eq!(u.new_steps("next verse John 3:16 next verse", true, true), [1]);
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

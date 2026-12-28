//! Repairs words that speech-to-text commonly mishears in accented English,
//! before a transcript reaches the reference detector.
//!
//! Every rule needs a Bible-shaped neighbour (a book name, "chapter", "verse"
//! or a number), so ordinary sentences pass through unchanged.

use super::misheard::{numbered, MISHEARD, ORDINALS};

/// Single words that are, or end, a canonical book name.
const BOOK_WORDS: &[&str] = &[
    "genesis", "exodus", "leviticus", "numbers", "deuteronomy", "joshua", "judges", "ruth",
    "samuel", "kings", "chronicles", "ezra", "nehemiah", "esther", "job", "psalms", "psalm",
    "proverbs", "ecclesiastes", "solomon", "isaiah", "jeremiah", "lamentations", "ezekiel",
    "daniel", "hosea", "joel", "amos", "obadiah", "jonah", "micah", "nahum", "habakkuk",
    "zephaniah", "haggai", "zechariah", "malachi", "matthew", "mark", "luke", "john", "acts",
    "romans", "corinthians", "galatians", "ephesians", "philippians", "colossians",
    "thessalonians", "timothy", "titus", "philemon", "hebrews", "james", "peter", "jude",
    "revelation",
];

const UNITS: &[&str] = &[
    "times", "time", "days", "day", "years", "year", "people", "minutes", "minute", "hours",
    "hour", "weeks", "months", "men", "women", "children", "naira", "percent", "things",
];

const NUMBER_WORDS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven",
    "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "hundred",
];

/// Misheard numbers that are rarely anything else next to a book.
fn hard_number(w: &str) -> Option<&'static str> {
    Some(match w {
        "won" | "wan" | "wun" => "1",
        "tree" | "tri" | "thre" => "3",
        "fife" | "faif" | "fyve" => "5",
        "sis" => "6",
        "sevin" | "sevun" => "7",
        "ate" => "8",
        "nain" | "nein" | "nyne" => "9",
        "leven" | "elevin" | "alevin" => "11",
        "twelf" | "twelv" | "twef" | "twelfth" => "12",
        "tatin" | "tirteen" | "tertin" | "thirtin" => "13",
        "fotin" | "forteen" | "fortin" => "14",
        "fiftin" | "fiveteen" => "15",
        "sistin" | "sixtin" | "sixten" => "16",
        "seventin" | "sevintin" => "17",
        "eitin" | "aitin" | "eightin" => "18",
        "nainteen" | "ninetin" | "naintin" => "19",
        "twenti" | "twenny" | "tuenti" => "20",
        "tirty" | "terty" | "thirti" => "30",
        "foty" | "forti" | "fourty" => "40",
        "fifti" => "50",
        "sixti" | "sisti" => "60",
        "seventi" => "70",
        "eity" | "eighti" => "80",
        "nainty" | "ninty" => "90",
        _ => return None,
    })
}

/// Everyday words that may be a number, used only beside a certain number.
fn soft_number(w: &str) -> Option<&'static str> {
    Some(match w {
        "to" | "too" | "tu" | "chew" => "2",
        "free" => "3",
        "for" | "fore" | "fort" => "4",
        "fight" | "fire" | "fie" => "5",
        "sick" | "sex" | "seeks" => "6",
        "heaven" => "7",
        "hate" | "aid" => "8",
        "line" | "nigh" => "9",
        "den" | "tin" => "10",
        _ => return None,
    })
}

fn bare(w: &str) -> String {
    w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

fn is_number(w: &str) -> bool {
    let b = bare(w);
    !b.is_empty() && (b.chars().all(|c| c.is_ascii_digit()) || NUMBER_WORDS.contains(&b.as_str()))
}

fn is_certain(w: &str) -> bool {
    is_number(w) || hard_number(&bare(w)).is_some()
}

fn is_colon_ref(w: &str) -> bool {
    bare(w).split_once(':').is_some_and(|(a, b)| {
        !a.is_empty() && !b.is_empty() && a.chars().all(|c| c.is_ascii_digit())
            && b.chars().next().is_some_and(|c| c.is_ascii_digit())
    })
}

fn is_chapter(w: &str) -> bool {
    matches!(bare(w).as_str(), "chapter" | "chapters" | "chapta" | "chaptas" | "chapeter")
}

fn sounds_like_verse(w: &str) -> bool {
    matches!(bare(w).as_str(), "vase" | "vest" | "vess" | "vers" | "versus" | "vas" | "bus" | "first" | "fast" | "birth"
        | "force" | "virus" | "versed" | "birds" | "bird" | "vast" | "worse" | "verb" | "verbs" | "fares" | "fairs" | "purse" | "burst")
}

/// Said between a book and a number, these can only be "chapter".
fn sounds_like_chapter(w: &str) -> bool {
    matches!(
        bare(w).as_str(),
        "chatter" | "charter" | "captor" | "capture" | "shutter" | "chap" | "chapped" | "chapel" | "chaptered"
            | "shatter" | "chapa" | "chaptah" | "chopter" | "chopper" | "scepter" | "helicopter" | "sharper"
    )
}

/// Does a chapter or verse number start at `i`? "chapter 3", "3:16", "3 verse 16".
fn reference_follows(w: &[String], i: usize) -> bool {
    let at = |k: usize| w.get(k).map_or("", String::as_str);
    let verse = |x: &str| sounds_like_verse(x) || matches!(bare(x).as_str(), "verse" | "verses");
    is_colon_ref(at(i))
        || ((is_chapter(at(i)) || sounds_like_chapter(at(i))) && as_number(at(i + 1)).is_some())
        || (is_certain(at(i)) && verse(at(i + 1)) && as_number(at(i + 2)).is_some())
}

/// Swap misheard book names, and the number before "Corinthians" and the like.
fn repair_books(w: &mut Vec<String>) {
    let mut i = 0;
    while i < w.len() {
        // Longest first, so "have a cook" is tried before "have".
        let found = (1..=5usize.min(w.len() - i)).rev().find_map(|n| {
            if !reference_follows(w, i + n) {
                return None;
            }
            let said = w[i..i + n].iter().map(|x| bare(x)).collect::<Vec<_>>().join(" ");
            if i > 0 && is_ordinal(&w[i - 1]) && matches!(said.as_str(), "sam" | "some" | "summer") {
                return Some((n, "Samuel"));
            }
            MISHEARD
                .iter()
                .find(|(_, forms)| forms.split(", ").any(|f| f == said))
                .map(|(book, _)| (n, *book))
        });
        if let Some((n, book)) = found {
            w.splice(i..i + n, book.split(' ').map(ToString::to_string));
            i += book.split(' ').count() - 1;
        }
        if i > 0 && reference_follows(w, i + 1) && numbered(&title(&bare(&w[i]))) {
            let before = bare(&w[i - 1]);
            if let Some((_, n)) = ORDINALS.iter().find(|(heard, _)| *heard == before) {
                if *n != "3" || bare(&w[i]) == "john" {
                    w[i - 1] = (*n).to_string();
                }
            }
        }
        i += 1;
    }
}

fn is_ordinal(w: &str) -> bool {
    let b = bare(w);
    matches!(b.as_str(), "1" | "2" | "first" | "second" | "1st" | "2nd") || ORDINALS.iter().any(|(h, _)| *h == b)
}

fn title(w: &str) -> String {
    let mut c = w.chars();
    c.next().map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
}

/// Turn a word into its number, if it can be one.
fn as_number(w: &str) -> Option<String> {
    let b = bare(w);
    if is_number(w) {
        return Some(b);
    }
    hard_number(&b).or_else(|| soft_number(&b)).map(ToString::to_string)
}

/// Rewrite likely mishearings. Returns the text unchanged when nothing applies.
pub fn repair(text: &str) -> String {
    let mut w: Vec<String> = text.split_whitespace().map(ToString::to_string).collect();
    let original = w.clone();
    let get = |w: &Vec<String>, i: usize| w.get(i).cloned().unwrap_or_default();

    repair_books(&mut w);

    // 1. "chapta tree" -> "chapter 3", "chapter 3 vase 16" -> "chapter 3 verse 16"
    for i in 0..w.len() {
        let next = get(&w, i + 1);
        let after_book = i > 0 && BOOK_WORDS.contains(&bare(&w[i - 1]).as_str());
        if (is_chapter(&w[i]) || (after_book && sounds_like_chapter(&w[i]))) && as_number(&next).is_some() {
            w[i] = "chapter".into();
        }
        if i > 0 && sounds_like_verse(&w[i]) && is_certain(&w[i - 1]) && as_number(&next).is_some()
            && ((0..i).any(|k| is_chapter(&w[k])) || (i > 1 && BOOK_WORDS.contains(&bare(&w[i - 2]).as_str()))) && !BOOK_WORDS.contains(&bare(&get(&w, i + 2)).as_str())
        {
            w[i] = "verse".into();
        }
        if matches!(bare(&w[i]).as_str(), "chapter" | "verse") && !is_number(&next) {
            // "the verse for today" is not verse 4.
            let plain = i > 0 && matches!(bare(&w[i - 1]).as_str(), "the" | "a" | "this" | "that" | "our" | "my" | "your" | "one");
            let ends = get(&w, i + 2).is_empty()
                || matches!(bare(&get(&w, i + 2)).as_str(), "chapter" | "verse" | "verses" | "to" | "and" | "through")
                || sounds_like_verse(&get(&w, i + 2));
            if let Some(n) = hard_number(&bare(&next))
                .map(ToString::to_string)
                .or_else(|| as_number(&next).filter(|_| ends && !plain))
            {
                w[i + 1] = n;
            }
        }
    }

    // 2. After a book: "John won one", "John 1 on 1", "John 1-1", "Romans ate 28"
    let mut i = 0;
    while i < w.len() {
        let known = BOOK_WORDS.contains(&bare(&w[i]).as_str())
            || matches!(bare(&w[i]).as_str(), "jon" | "joan" | "mathew" | "matthews");
        if !known {
            i += 1;
            continue;
        }
        let (x, y, z) = (get(&w, i + 1), get(&w, i + 2), get(&w, i + 3));
        let dash = bare(&x);
        if let Some((a, b)) = dash.split_once(['-', '–', '/']) {
            if is_number(a) && is_number(b) {
                w[i + 1] = format!("{a} {b}");
            }
        } else if is_certain(&x) && bare(&y) == "on" && is_certain(&z) {
            w[i + 1] = as_number(&x).unwrap_or(x);
            w[i + 3] = as_number(&z).unwrap_or(z);
            w.remove(i + 2);
        } else if is_certain(&x) && is_certain(&y) {
            w[i + 1] = as_number(&x).unwrap_or(x);
            w[i + 2] = as_number(&y).unwrap_or(y);
        } else if let (Some(a), true) = (as_number(&x), is_number(&y)) {
            // "Ephesians too 8", but not "John for 5 minutes"
            if !UNITS.contains(&bare(&z).as_str()) {
                w[i + 1] = a;
            }
        }
        i += 1;
    }

    if w == original { text.to_string() } else { w.join(" ") }
}

#[cfg(test)]
mod tests {
    use super::repair;

    #[test]
    fn repairs_misheard_references() {
        for (heard, want) in [
            ("john won one", "john 1 one"),
            ("john 1 on 1", "john 1 1"),
            ("John 1-1", "John 1 1"),
            ("john chapter tree verse sixteen", "john chapter 3 verse sixteen"),
            ("look chapter 15 verse 11", "Luke chapter 15 verse 11"),
            ("look 15:11", "Luke 15:11"),
            ("Filipinos chapter 4 verse 13", "Philippians chapter 4 verse 13"),
            ("romans chapter 8 vase 28", "romans chapter 8 verse 28"),
            ("romans ate 28", "romans 8 28"),
            ("ephesians too 8", "ephesians 2 8"),
        ] {
            assert_eq!(repair(heard), want, "heard: {heard}");
        }
    }

    #[test]
    fn leaves_ordinary_speech_alone() {
        for s in [
            "look at 5 things God did", "he went to John for 5 minutes", "I met John 3 times",
            "some people came to look", "he ate 28 pieces", "the first 3 men", "act now",
            "God  is good", "John 3:16", "Genesis 1:1-3", "Mark my words",
        ] {
            assert_eq!(repair(s), s);
        }
    }
}

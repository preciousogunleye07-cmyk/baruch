//! Decides, on this computer, whether words are worth sending to Gemini.
//! Greetings, prayers, announcements and testimonies are not, and free keys
//! only allow a few hundred questions a day.

/// Names, places and story words that point to a passage on their own.
const STRONG: &[&str] = &[
    // Books, as they are spoken
    "genesis", "exodus", "leviticus", "deuteronomy", "joshua", "judges", "ruth", "samuel", "kings", "chronicles",
    "ezra", "nehemiah", "esther", "job", "psalm", "psalms", "proverbs", "ecclesiastes", "isaiah", "jeremiah",
    "lamentations", "ezekiel", "daniel", "hosea", "joel", "amos", "obadiah", "jonah", "micah", "nahum", "habakkuk",
    "zephaniah", "haggai", "zechariah", "malachi", "matthew", "mark", "luke", "acts", "romans", "corinthians",
    "galatians", "ephesians", "philippians", "colossians", "thessalonians", "timothy", "titus", "philemon",
    "hebrews", "james", "jude", "revelation", "revelations", "scripture", "scriptures", "bible", "verse", "chapter",
    // People
    "adam", "eve", "cain", "abel", "noah", "abraham", "abram", "sarah", "sarai", "hagar", "ishmael", "isaac",
    "rebekah", "rebecca", "jacob", "esau", "rachel", "leah", "joseph", "benjamin", "judah", "levi", "moses",
    "aaron", "miriam", "pharaoh", "caleb", "rahab", "gideon", "samson", "delilah", "deborah", "naomi", "boaz",
    "hannah", "eli", "saul", "jonathan", "david", "goliath", "bathsheba", "uriah", "nathan", "solomon", "absalom",
    "elijah", "elisha", "jezebel", "ahab", "naaman", "hezekiah", "josiah", "nebuchadnezzar", "shadrach",
    "meshach", "abednego", "belshazzar", "darius", "mordecai", "haman", "lot", "melchizedek", "enoch",
    "methuselah", "nimrod", "potiphar", "jethro", "joshua", "achan", "barak", "jephthah", "nicodemus", "lazarus",
    "martha", "zacchaeus", "zaccheus", "bartimaeus", "pilate", "herod", "barabbas", "judas", "iscariot", "peter",
    "simon", "andrew", "thomas", "philip", "bartholomew", "matthias", "stephen", "saul", "paul", "barnabas",
    "silas", "apollos", "priscilla", "aquila", "lydia", "cornelius", "ananias", "sapphira", "dorcas", "tabitha",
    "eutychus", "zechariah", "elizabeth", "mary", "magdalene", "gabriel", "michael", "lucifer", "beelzebub",
    "jairus", "legion", "caiaphas", "onesimus", "festus", "agrippa", "felix", "gamaliel", "mephibosheth", "jabez",
    // Places
    "eden", "babel", "sodom", "gomorrah", "egypt", "canaan", "jericho", "jordan", "sinai", "horeb", "zion",
    "jerusalem", "bethlehem", "nazareth", "galilee", "capernaum", "bethany", "gethsemane", "golgotha",
    "calvary", "samaria", "samaritan", "judea", "babylon", "nineveh", "tarshish", "damascus", "antioch",
    "corinth", "ephesus", "philippi", "macedonia", "patmos", "emmaus", "shiloh", "bethel", "gilgal", "carmel",
    "goshen", "moab", "philistine", "philistines", "israelites", "pharisee", "pharisees", "sadducees",
    "disciples", "apostles", "apostle", "prophet", "levite", "gentiles", "tabernacle", "ark", "manger",
    "pentecost", "passover", "exile",
    // Stories and parables
    "parable", "sower", "prodigal", "goliath", "giant", "furnace", "lions", "den", "flood", "rainbow", "manna",
    "burning", "bush", "plagues", "commandments", "tablets", "golden", "calf", "walls", "sling", "whale",
    "fish", "loaves", "water", "wine", "wedding", "cana", "leper", "lepers", "blind", "lame", "paralytic",
    "paralysed", "paralyzed", "tomb", "stone", "cross", "crucified", "crucifixion", "resurrection", "risen",
    "rooster", "denied", "betrayed", "thirty", "silver", "storm", "boat", "nets", "talents", "virgins",
    "lamps", "vineyard", "mustard", "seed", "lost", "sheep", "coin", "shepherd", "well", "harlot", "adultery",
    "sycamore", "tax", "collector", "widow", "mite", "fig", "temple", "veil", "thorn", "thorns",
    // Old English of the King James
    "thee", "thou", "thy", "thine", "ye", "hath", "doth", "saith", "unto", "verily", "behold", "begat",
    "shalt", "wilt", "art", "hast", "spake", "cometh", "goeth", "lo", "yea", "nay", "thereof", "whosoever",
];

/// Words that suggest scripture only when several come together.
const WEAK: &[&str] = &[
    "god", "lord", "jesus", "christ", "holy", "spirit", "heaven", "father", "faith", "love", "sin", "sins", "grace",
    "salvation", "saved", "kingdom", "glory", "righteous", "righteousness", "wicked", "angel", "angels", "devil",
    "satan", "pray", "prayed", "fear", "strength", "mercy", "peace", "joy", "blessed", "soul", "heart", "light",
    "darkness", "life", "death", "eternal", "world", "son", "lamb", "blood", "fire", "word", "truth", "wisdom",
    "prosper", "weapon", "enemies", "trust", "wait", "eagles", "rejoice", "commandment", "law", "judgment",
];

/// Phrases a preacher uses just before scripture.
const INTRODUCTIONS: &[&str] = &[
    "the bible says", "bible says", "it is written", "the word says", "the scripture says", "scripture says",
    "jesus said", "jesus says", "jesus told", "the lord said", "god said", "god says", "thus says", "thus saith",
    "he said unto", "remember the story", "the story of", "in the book of", "the apostle", "the prophet",
    "as it is written", "in the beginning",
];

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// Whether `text` sounds like a Bible passage may be in it.
pub fn worth_asking(text: &str) -> bool {
    let w = words(text);
    let joined = format!(" {} ", w.join(" "));
    if INTRODUCTIONS.iter().any(|p| joined.contains(&format!(" {p} "))) {
        return true;
    }
    // Single words that are also ordinary English count only beside another clue.
    let common = ["well", "water", "fish", "stone", "lost", "seed", "boat", "storm", "giant", "golden", "walls",
        "burning", "blind", "art", "mark", "james", "job", "acts", "wine", "cross", "lot", "tax", "verse", "chapter"];
    let strong: std::collections::BTreeSet<&str> =
        w.iter().map(String::as_str).filter(|x| STRONG.contains(x)).collect();
    let weak: std::collections::BTreeSet<&str> =
        w.iter().map(String::as_str).filter(|x| WEAK.contains(x)).collect();
    // "Dwelleth", "believeth": the King James way of speaking.
    let old = w.iter().any(|x| x.len() >= 6 && x.ends_with("eth") && !x.ends_with("ieth"));
    let distinct = strong.iter().filter(|x| !common.contains(x)).count() + usize::from(old);
    distinct >= 1 || strong.len() >= 2 || (strong.len() == 1 && !weak.is_empty()) || weak.len() >= 3
}

/// Runs of five words to look up in the Bible text, skipping the ones made of
/// little words such as "and it was in the".
pub fn phrases(text: &str) -> Vec<String> {
    const LITTLE: &[&str] = &[
        "the", "a", "an", "and", "of", "to", "in", "is", "it", "that", "was", "for", "on", "with", "as", "be", "he",
        "she", "they", "we", "you", "i", "me", "my", "your", "his", "her", "our", "this", "at", "by", "so", "but",
        "not", "are", "have", "has", "will", "all", "what", "from", "or", "there", "were", "them", "if", "do", "said",
    ];
    let w = words(text);
    w.windows(5)
        .filter(|win| win.iter().filter(|x| x.len() > 3 && !LITTLE.contains(&x.as_str())).count() >= 2)
        .map(|win| win.join(" "))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biblical_words_are_sent() {
        for text in [
            "remember the woman at the well when Jesus asked her for water",
            "David faced that giant with only a sling",
            "the Bible says we should not worry",
            "he that dwelleth in the secret place",
            "Peter stepped out of the boat",
            "God is our refuge and strength a very present help in trouble the Lord is with us",
            "Jonah ran from God",
        ] {
            assert!(worth_asking(text), "{text}");
        }
    }

    #[test]
    fn ordinary_talk_is_not() {
        for text in [
            "good morning church you are welcome to the house of God",
            "ushers please come forward with the baskets",
            "last week my brother called me from Lagos about the job interview",
            "turn to your neighbour and say neighbour you look good today",
            "we will have choir rehearsal on Friday at six",
            "I went to the well-known shop near the market",
        ] {
            assert!(!worth_asking(text), "{text}");
        }
    }

    #[test]
    fn little_word_runs_are_skipped() {
        assert!(phrases("and it was in the house").is_empty());
        assert!(phrases("be still and know that I").contains(&"be still and know that".to_string()));
    }
}

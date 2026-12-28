//! What speech-to-text writes when it mishears a Bible book, book by book.
//!
//! Many are everyday words, so `accent::repair` only uses them when a chapter
//! or verse number follows. Add new ones here as churches report them; the
//! test below checks that each one leads to its book.

/// Book -> heard forms, separated by commas. For books that come in twos and
/// threes the name has no number; that is read from the word before.
pub(super) const MISHEARD: &[(&str, &str)] = &[
    ("Genesis", "jenesis, genisis, genesee, genius, genius is, janice, dennis, guinness, genes is, generous is, jenny says, jenesisi, gensis, jennysis, genesi, genesys"),
    ("Exodus", "xr, extra, exit, exodos, exes, exo, exudes, exotic, excess, exit us, exit this, x of us, ex of us, ex o dos, exeter, eksodu, eksodus, exodus's, exorders, exhaust us, egzodus"),
    ("Leviticus", "levi, levites, levitic, leviticas, levi tickets, levity cuss, levity cus, live it he cuts, leave it to cuss, levi ticus, lefitiku, levitikus, levitical, livid cuss"),
    ("Numbers", "number, lumber, lumbers, numb us, nambas, namba, numeri, nombers, nombas"),
    ("Deuteronomy", "deuteronomi, due to ronomy, duty ronomy, do to ronomy, detour on me, do to run on me, dutron me, do the ronomy, autonomy, the autonomy, deutronomy, detronomy, dutronomy, duteronomy, deutero, due to autonomy, do it on me"),
    ("Joshua", "joshwa, josh, joshuah, yoshua, josh you are, just war, josua, joshuas, jashua"),
    ("Judges", "judge, judgess, jujus, just is, jorges, judge's, jajis, george's"),
    ("Ruth", "roof, root, roots, rooth, rut, route, routes, rutu, rout, truth, ruths, rude"),
    ("Samuel", "samwell, samuels, sam well, some well, sam you l, samueli, simile, summer well, sammy, samwel, samuel's"),
    ("Kings", "king, keys, kins, keens, kinks, kings's, king's, kicks"),
    ("Chronicles", "chronicle, chronic, chronics, chronicals, coronicles, chronic goals, chronic cows, corona calls, kronika, chronicle's, cronicles, crony calls, chroniclers"),
    ("Ezra", "azra, ezrah, esra, as raw, is ra, as ra, izra, ezras, is raw, essra"),
    ("Nehemiah", "nehemia, nemiah, neomaya, near maya, knee maya, knee high maya, near higher, near my a, nemaya, nehemaya, nehimiah, need a maya, nia maya, near mayer"),
    ("Esther", "ester, easter, esta, astor, aster, esteri, estar, hester, estha, sta, s the"),
    ("Job", "jobe, joab, jop, jobs, joke, jove, jobu, job's, jab, jaw b"),
    ("Psalms", "some, sam, sums, sum, palms, palm, psalm, sams, sam's, sarm, sarms, saam, salms, salm, psams, thumbs, thumb, saamu, samson, psalter, sounds, songs, slams, psalm's, sales, charms"),
    ("Proverbs", "proverb, pro verbs, pro verb, problems, problem, provers, provokes, prover, proverbs's, probably, providers, provebs, prov"),
    ("Ecclesiastes", "ecclesiastics, ecclesiastic, ecclesia, ecclesiasts, ecclesiasticus, a clay siesta, eclesiastis, ecclesiast, a glacier stays, ecclesiastis, please yes this, eclesiastes"),
    ("Song of Solomon", "song of salmon, songs of salmon, songs of solomon, son of solomon, sons of solomon, sun of solomon, song of songs, songs of songs, song of simon, solomon's song"),
    ("Isaiah", "isaya, isaia, i say a, i say ah, i say yeah, eye sire, asia, isa, iza, i zaya, easier, azaya, eyes higher, isaiahs, is higher, ice higher, i sire, aisaya, i saya, icier"),
    ("Jeremiah", "jeremy, jeremia, jerry maya, jeremaya, jeremiahs, germania, jerry meyer, germ a year, jerimiah, jeremiya, jerry my a, geremia"),
    ("Lamentations", "lamentation, limitations, limitation, lamination, laminations, elementations, lamentation's, lamentations's, la mentations, mentations"),
    ("Ezekiel", "ezekial, ezekil, ezequiel, izikiel, azikiel, easy kill, easy kell, is a kill, easy clean, esekieli, izekiel, is he kill, a zekiel, easy kiel, seek ill, zeke, easy cure"),
    ("Daniel", "danielle, daniels, dan yell, denial, danny, dania, dannel, danieli, dan l, daniya, dan yale, daniel's"),
    ("Hosea", "jose, josea, hozier, hosanna, hose a, hose ear, ho sea, osea, hoshea, hossa, oh see a, hosier, josiah, hosia, who sia, rosea, ho zia"),
    ("Joel", "jewel, jewels, joe, joe l, jo el, jule, joeli, joels, jowl, jule's, dual, duel"),
    ("Amos", "a mouse, amuse, a moss, amus, moss, famous, amosi, emos, aimers, a most, amos's, animals, ammos"),
    ("Obadiah", "obadia, oh badaya, obama, abadiah, obadaya, oba dia, over dyer, obey dyer, obedia, oba daya, obediah, or badiah, o badiah, oh bad idea"),
    ("Jonah", "jona, jonas, joanna, jonna, johnna, jo nah, journal, jonah's, joner, giona, john a"),
    ("Micah", "mika, mica, mike, michael, maker, my car, mycah, meeka, micas, my kah, mike a, maika, mecca, mikah, my cow"),
    ("Nahum", "nahom, na hum, nehum, naham, nay hum, nahumu, neighbor, neighbour, name, nahoom, nay um, name them, now whom, naomi, nahun"),
    ("Habakkuk", "habakuk, habacuc, habakook, habacook, haba cook, have a cook, have a cup, have a kick, how back cook, hubba cook, habakuku, have a cock, habakuk's, abacus, abakuk, have a coke, haba kuk, a back cook"),
    ("Zephaniah", "zephania, zephaniya, zeffaniah, stephania, stephanie, sefania, sefaniah, zefania, seven i a, zephan, stefania, zeph and i a, zephyr"),
    ("Haggai", "hagai, hey guy, hi guy, how guy, haggard, hagia, hague, agai, hagi, hug guy, a guy, hag eye, haggis, hagee, hug i, heavy guy, hey gay"),
    ("Zechariah", "zachariah, zacharias, zechariya, zakaria, sakaria, zekariah, zachary, zach, zack, zakariya, sekariah, zack a riah, zechariahs, zachariya, secretariat"),
    ("Malachi", "malaki, malakai, malachy, mala key, malarkey, my lucky, mallachi, malachite, malaki's, mala kai, mama lucky, malawi, malaika"),
    ("Matthew", "matter, matters, matthews, mathew, mathews, mattew, matu, matteu, matiu, math you, mat you, ma chew, mac you, mature, mathieu, met you, matt, mattie, matchew, my few"),
    ("Mark", "max, mac, mack, marks, marc, marked, make, mork, maps, mock, marku, mak, market, marco, muck, map, mercy, mug, bark, mike's"),
    ("Luke", "look, looks, looked, luck, lukes, lucks, loop, duke, loke, luku, lu, luc, luca, lucas, lock, leuk, luke's, loot, lute, lucky"),
    ("John", "joan, jon, jones, johns, join, joins, joined, jean, jong, zone, gone, johnny, johanu, jaw, don, jawn, jhon, john's, june, jumping, chong, shawn, sean"),
    ("Acts", "axe, ax, axes, arts, art, act, ask, asks, hacks, facts, fact, axis, apps, app, ats, hearts, hats, x, eggs, ox, act's, axed, at's, aks, ass"),
    ("Romans", "romance, roman, rome, woman, women, ramen, romanus, omens, romu, romas, roma, roommates, romances, robots, romantic, woman's, ruminants, remains"),
    ("Corinthians", "corinthian, corinth, corinthia, corenthians, carinthians, coritians, korean things, quarantines, quarantine, korinti, corinthos, corn teens, corinthian's, corinthiance, korinthians, coronations, coronation, corinth ians, currencies, correct ians, corintians"),
    ("Galatians", "galicians, galations, galatian, galatia, galicia, gelatins, gelatin, gala chance, galacians, glaciers, gallons, galaxians, galacticans, gala shuns, garlations, galaxy ans, galaxies, galaxy"),
    ("Ephesians", "ephesian, efficiency, efficient, effusions, physicians, physician, fusions, ephesus, infusions, a fusion, if asians, efesu, efesians, a physician, officials, efficiencies, a phesians, ephisians, epicenters, appositions, if asian, epheseans, if he shuns"),
    ("Philippians", "filipinos, filipino, philippines, philippine, philippian, philippi, philip ians, philips, filipi, filippians, philipians, fill up ians, philistines, phillipians, philly pians, philippians's, philip, flippy ins"),
    ("Colossians", "collisions, collision, collations, collation, colossal, colossian, colosseum, coalitions, collusions, collusion, kolose, coalition, colocians, colossus, clauses, collections, collusion's, color shuns, close shuns, colossi, collossians, colosians"),
    ("Thessalonians", "thessalonian, thessalonica, thessaloniki, tessalonians, tesalonians, salonians, the salonians, tesla onions, vessel onions, tesalonika, thessalonia, desalonians, these salonians, the saloon ians, testimonials, testaloniaus, thessal onions, thesaloneans, the salon ians, thesalonians"),
    ("Timothy", "timoti, timmy, dimothy, temothy, timotheus, team of tea, timid tea, timoteu, timo t, timothys, tim, timothy's, timofy, tea mothy, timote, team othy"),
    ("Titus", "tito, titles, title, tight us, tighters, tidus, titu, titos, title's, tighter, titans, titan, tight as, taitus, thai tus, tie to us, tight, tightest, tyres, tires"),
    ("Philemon", "filemon, fileman, file mon, philemen, pheromone, phil lemon, file man, lemon, philomena, filemoni, philimon, file moon, fight lemon, phile mon, phylum on, fill a man, philamon"),
    ("Hebrews", "hebrew, he brews, hibrews, heebrews, he bruise, brews, heberu, hebros, he bros, hebrew's, he brew, he browse, ibrews, hippos, he brought, hebrus, february"),
    ("James", "games, jams, gems, chains, gem, game, jam, jamie, jakobu, james's, jane's, jims, jim, aims, jains, claims, names, jay's"),
    ("Peter", "pizza, pita, peters, pieter, pitta, peta, beta, petra, peteru, peter's, petals, pitter, bitter, pete, theatre, theater, pida, peterson"),
    ("Jude", "dude, jew, juice, jud, judy, chewed, juda, judea, jews, jewed, judith, jute, food, june's, dudes"),
    ("Revelation", "revelations, reservation, reservations, revolution, revolutions, elevation, relation, relations, rev, ifihan, reveal asian, revelation's, revalation, never lation, regulation, regulations, reverberation, relevation, revelacion, rebellation, revelation of john, reveals"),
];

/// Heard before a numbered book. "To" is missing on purpose: "turn to John".
pub(super) const ORDINALS: &[(&str, &str)] = &[
    ("one", "1"), ("won", "1"), ("wan", "1"), ("fest", "1"), ("fist", "1"), ("fast", "1"), ("force", "1"),
    ("forced", "1"), ("firs", "1"), ("fers", "1"), ("feast", "1"), ("thirst", "1"), ("burst", "1"),
    ("firstly", "1"), ("furst", "1"), ("two", "2"), ("sekon", "2"), ("seconds", "2"), ("secund", "2"),
    ("sekond", "2"), ("segun", "2"), ("seconded", "2"), ("reckoned", "2"), ("beckoned", "2"), ("three", "3"),
    ("tird", "3"), ("thirds", "3"), ("tad", "3"), ("turd", "3"), ("bird", "3"), ("heard", "3"), ("tired", "3"),
];

pub(super) fn numbered(book: &str) -> bool {
    matches!(
        book,
        "Samuel" | "Kings" | "Chronicles" | "Corinthians" | "Thessalonians" | "Timothy" | "Peter" | "John"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DirectDetector;

    fn heard(text: &str) -> Option<String> {
        DirectDetector::new().detect(text).first().map(|d| d.verse_ref.book_name.clone())
    }

    #[test]
    fn every_misheard_name_leads_to_its_book() {
        let mut wrong = Vec::new();
        let mut count = 0;
        for (book, forms) in MISHEARD {
            for form in forms.split(", ") {
                let many = numbered(book) && *book != "John";
                let want = if many { format!("1 {book}") } else { (*book).to_string() };
                let first = if many { "first " } else { "" };
                for text in [
                    format!("{first}{form} chapter 1 verse 1"),
                    format!("open to {first}{form} 1:1"),
                    format!("{first}{form} 1 verse 1"),
                ] {
                    count += 1;
                    let got = heard(&text);
                    if got.as_ref() != Some(&want) {
                        wrong.push(format!("{text} -> {got:?}, not {want}"));
                    }
                }
            }
        }
        assert!(count > 2000);
        assert!(wrong.is_empty(), "{} of {count} wrong:\n{}", wrong.len(), wrong.join("\n"));
    }

    #[test]
    fn misheard_book_numbers() {
        for (text, want) in [
            ("fest Corinthians chapter 13 verse 4", "1 Corinthians"),
            ("two Timothy chapter 3 verse 16", "2 Timothy"),
            ("sekond Kings 2:9", "2 Kings"),
            ("one John chapter 4 verse 8", "1 John"),
            ("turn to John chapter 3 verse 16", "John"),
            ("first Sam chapter 17 verse 4", "1 Samuel"),
        ] {
            assert_eq!(heard(text).as_deref(), Some(want), "{text}");
        }
    }

    #[test]
    fn everyday_sentences_do_not_become_verses() {
        for text in [
            "some of the women came", "we had pizza with 5 people", "look at chapter one of your life",
            "the truth will set you free", "make 3 copies", "the king had 7 sons", "ask for 2 things",
            "easter is on the 5th", "this is a verse for today", "that is the verse to remember",
            "she met you at 10", "he was gone 3 days", "it is easier for 1 man",
        ] {
            assert_eq!(heard(text), None, "{text}");
        }
    }
}

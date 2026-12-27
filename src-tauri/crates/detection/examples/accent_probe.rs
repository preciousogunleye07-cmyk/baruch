use rhema_detection::DirectDetector;
fn main(){for l in std::io::stdin().lines(){let l=l.unwrap();let mut d=DirectDetector::new();
let r:Vec<String>=d.detect(&l).iter().map(|x|format!("{} {}:{}",x.verse_ref.book_name,x.verse_ref.chapter,x.verse_ref.verse_start)).collect();println!("{l:<38} {}",if r.is_empty(){"-- nothing".into()}else{r.join(", ")});}}

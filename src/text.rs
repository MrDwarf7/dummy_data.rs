use crate::catalog::{
    CatalogEnum,
    CommonTld,
    CompanySuffix,
    ProductKind,
    RoleDomain,
    RoleLevel,
    RoleTitle,
    StreetSuffix,
    TagLabel,
};
use crate::random::RandomSource;

const LEADING_CLUSTERS: &[&str] = &[
    "b", "br", "c", "cl", "d", "dr", "f", "g", "gr", "k", "kr", "l", "m", "n", "p", "pr", "qu", "r", "s", "sh", "st",
    "t", "tr", "v", "z",
];

const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "ae", "ai", "ea", "io", "oa", "ou"];

const TRAILING_CLUSTERS: &[(u32, &str)] = &[
    (3, ""),
    (1, "n"),
    (1, "r"),
    (1, "s"),
    (1, "t"),
    (1, "l"),
    (1, "m"),
    (1, "nd"),
    (1, "nt"),
    (1, "rd"),
    (1, "rk"),
    (1, "st"),
    (1, "th"),
    (1, "ck"),
    (1, "ld"),
    (1, "ve"),
];

const PLACE_PREFIXES: &[&str] = &["North", "South", "New", "Lake", "Port", "Fort", "Mount", "West"];

const COMPANY_PREFIXES: &[&str] = &["Nova", "Apex", "Atlas", "Signal", "Bright", "Core", "Vertex", "Nimbus"];

const EMAIL_PROVIDERS: &[&str] = &["mail", "post", "relay", "signal", "cloud", "hub"];

/// Carries loose size intent so callers can ask for a family of outputs without
/// coupling themselves to one exact synthesis recipe.
#[derive(Debug, Clone, Copy)]
pub struct RangeShape {
    pub min: usize,
    pub max: usize,
}

impl RangeShape {
    #[must_use]
    pub const fn new(min: usize, max: usize) -> Self {
        Self { min, max }
    }
}

/// Encodes the caller's semantic intent so text production stays injectable
/// instead of collapsing into a large, method-per-value API.
#[derive(Debug, Clone, Copy)]
pub enum TextPattern {
    PersonName(RangeShape),
    CompanyName,
    Occupation,
    ProductName,
    EmailDomain,
    CityName,
    StreetName,
    Sentence(RangeShape),
    Tag,
}

/// Keeps call sites generic over "value from pattern" generation so new
/// backends can slot in without rewriting dataset assembly code.
pub trait ValueGenerator<Pattern> {
    type Output;

    fn generate(&mut self, pattern: Pattern) -> Self::Output;
}

/// Proves out the generator seam with procedural synthesis so the crate does
/// not depend on large baked-in string catalogs for open-ended text.
pub struct ProceduralTextGenerator<R> {
    random: RandomSource<R>,
}

impl<R> ProceduralTextGenerator<R> {
    pub fn new(random: RandomSource<R>) -> Self {
        Self { random }
    }
}

/// Keeps the proof-of-concept backend focused on one responsibility while the
/// higher-level generator stays written against the trait.
impl<R: rand::Rng> ValueGenerator<TextPattern> for ProceduralTextGenerator<R> {
    type Output = String;

    fn generate(&mut self, pattern: TextPattern) -> Self::Output {
        match pattern {
            TextPattern::PersonName(shape) => title_case(&self.ascii_word(shape)),
            TextPattern::CompanyName => {
                format!("{} {}", self.pick(COMPANY_PREFIXES), self.random.choose_choice::<CompanySuffix>().as_str())
            }
            TextPattern::Occupation => {
                format!(
                    "{} {} {}",
                    self.random.choose_choice::<RoleLevel>().as_str(),
                    self.random.choose_choice::<RoleDomain>().as_str(),
                    self.random.choose_choice::<RoleTitle>().as_str()
                )
            }
            TextPattern::ProductName => {
                format!(
                    "{} {}",
                    title_case(&self.ascii_word(RangeShape::new(1, 2))),
                    self.random.choose_choice::<ProductKind>().as_str()
                )
            }
            TextPattern::EmailDomain => {
                if self.random.chance(1, 3) {
                    format!(
                        "{}{}.{}",
                        self.pick(EMAIL_PROVIDERS),
                        self.ascii_word(RangeShape::new(1, 2)),
                        self.random.choose_choice::<CommonTld>().as_str()
                    )
                } else {
                    format!(
                        "{}.{}",
                        self.ascii_word(RangeShape::new(2, 3)),
                        self.random.choose_choice::<CommonTld>().as_str()
                    )
                }
            }
            TextPattern::CityName => {
                if self.random.chance(1, 4) {
                    format!("{} {}", self.pick(PLACE_PREFIXES), title_case(&self.ascii_word(RangeShape::new(1, 2))))
                } else {
                    title_case(&self.ascii_word(RangeShape::new(2, 3)))
                }
            }
            TextPattern::StreetName => {
                format!(
                    "{} {}",
                    title_case(&self.ascii_word(RangeShape::new(1, 2))),
                    self.random.choose_choice::<StreetSuffix>().as_str()
                )
            }
            TextPattern::Sentence(shape) => {
                let word_count = self.random.range(shape.min..=shape.max);
                let mut words = Vec::with_capacity(word_count);

                for index in 0..word_count {
                    let word_shape = if self.random.chance(1, 5) {
                        RangeShape::new(1, 1)
                    } else {
                        RangeShape::new(1, 3)
                    };
                    let word = self.ascii_word(word_shape);

                    if index == 0 {
                        words.push(title_case(&word));
                    } else {
                        words.push(word);
                    }
                }

                words.join(" ") + "."
            }
            TextPattern::Tag => {
                if self.random.chance(1, 2) {
                    self.random.choose_choice::<TagLabel>().as_str().to_string()
                } else {
                    format!(
                        "{}-{}",
                        self.random.choose_choice::<TagLabel>().as_str(),
                        self.ascii_word(RangeShape::new(1, 2))
                    )
                }
            }
        }
    }
}

impl<R: rand::Rng> ProceduralTextGenerator<R> {
    fn pick<'a>(&mut self, values: &'a [&'a str]) -> &'a str {
        self.random.choose(values)
    }

    /// Generates pronounceable-enough ASCII tokens because downstream formats
    /// and fixtures benefit from stable, portable text without shipping a
    /// dictionary-sized corpus.
    fn ascii_word(&mut self, shape: RangeShape) -> String {
        let syllable_count = self.random.range(shape.min..=shape.max);
        let mut word = String::new();

        for _ in 0..syllable_count {
            word.push_str(self.pick(LEADING_CLUSTERS));
            word.push_str(self.pick(VOWELS));
            word.push_str(self.random.weighted(TRAILING_CLUSTERS));
        }

        normalize_ascii_word(word)
    }
}

fn normalize_ascii_word(mut word: String) -> String {
    if word.len() < 3 {
        word.push_str("ra");
    }

    while word.contains("aaa") || word.contains("eee") || word.contains("iii") {
        word = word.replace("aaa", "aa");
        word = word.replace("eee", "ee");
        word = word.replace("iii", "ii");
    }

    word
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first_char) => first_char.to_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::{ProceduralTextGenerator, RangeShape, TextPattern, ValueGenerator};
    use crate::random::RandomSource;

    #[test]
    fn generated_text_is_ascii_and_non_empty() {
        let random = RandomSource::new(StdRng::seed_from_u64(5));
        let mut generator = ProceduralTextGenerator::new(random);

        let first_name = generator.generate(TextPattern::PersonName(RangeShape::new(1, 2)));
        let company = generator.generate(TextPattern::CompanyName);
        let domain = generator.generate(TextPattern::EmailDomain);

        assert!(first_name.is_ascii());
        assert!(company.is_ascii());
        assert!(domain.is_ascii());
        assert!(!first_name.is_empty());
        assert!(!company.is_empty());
        assert!(domain.contains('.'));
    }

    #[test]
    fn generated_sentences_have_terminal_punctuation() {
        let random = RandomSource::new(StdRng::seed_from_u64(13));
        let mut generator = ProceduralTextGenerator::new(random);
        let text = generator.generate(TextPattern::Sentence(RangeShape::new(4, 7)));

        assert!(text.ends_with('.'));
        assert!(text.is_ascii());
    }
}

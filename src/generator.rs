use crate::catalog::{CatalogEnum, Choice, CountryCode, CurrencyCode, RecordStatus};
use crate::model::{AccountStatus, CurrencyAmount, DummyRow};
use crate::random::RandomSource;
use crate::text::{RangeShape, TextPattern, ValueGenerator};

#[derive(Debug, Clone, Copy)]
enum EmailLocalStyle {
    FirstDotLast,
    FirstWithNumber,
    LastWithUnderscoreNumber,
    FirstInitialLast,
    FirstLastInitial,
    FirstLastNumber,
}

impl Choice for EmailLocalStyle {
    const ALL: &'static [Self] = &[
        Self::FirstDotLast,
        Self::FirstWithNumber,
        Self::LastWithUnderscoreNumber,
        Self::FirstInitialLast,
        Self::FirstLastInitial,
        Self::FirstLastNumber,
    ];
}

#[derive(Debug, Clone, Copy)]
enum SalaryBand {
    Entry,
    Mid,
    Senior,
    HighMultiplier,
    CompactMultiplier,
}

impl Choice for SalaryBand {
    const ALL: &'static [Self] = &[
        Self::Entry,
        Self::Mid,
        Self::Senior,
        Self::HighMultiplier,
        Self::CompactMultiplier,
    ];
}

#[derive(Debug, Clone, Copy)]
enum PhoneStyle {
    NorthAmerica,
    Uk,
    Germany,
    France,
    Japan,
    China,
    Mexico,
    Australia,
    Italy,
    GenericInternational,
}

impl Choice for PhoneStyle {
    const ALL: &'static [Self] = &[
        Self::NorthAmerica,
        Self::Uk,
        Self::Germany,
        Self::France,
        Self::Japan,
        Self::China,
        Self::Mexico,
        Self::Australia,
        Self::Italy,
        Self::GenericInternational,
    ];
}

#[derive(Debug, Clone, Copy)]
enum DateStyle {
    Iso,
    SlashShortYear,
    DotSeparated,
    YearFirstSlash,
    DayMonthAbbrev,
}

impl Choice for DateStyle {
    const ALL: &'static [Self] = &[
        Self::Iso,
        Self::SlashShortYear,
        Self::DotSeparated,
        Self::YearFirstSlash,
        Self::DayMonthAbbrev,
    ];
}

#[derive(Debug, Clone, Copy)]
enum ColorStyle {
    HexCompact,
    RgbSemicolon,
    Hsl,
    HexChannels,
}

impl Choice for ColorStyle {
    const ALL: &'static [Self] = &[Self::HexCompact, Self::RgbSemicolon, Self::Hsl, Self::HexChannels];
}

/// Keeps row assembly separate from RNG and text-generation policy so new
/// backends can be injected without rewriting dataset construction.
pub struct DatasetGenerator<R, T> {
    random: RandomSource<R>,
    text:   T,
}

impl<R: rand::Rng, T: ValueGenerator<TextPattern, Output = String>> DatasetGenerator<R, T> {
    pub fn new(random: RandomSource<R>, text: T) -> Self {
        Self { random, text }
    }

    pub fn generate_row(&mut self) -> DummyRow {
        let first_name = self.text.generate(TextPattern::PersonName(RangeShape::new(1, 2)));
        let last_name = self.text.generate(TextPattern::PersonName(RangeShape::new(2, 3)));
        let quantity = self.random.range(1..1000);
        let price = self.random.range(0.01..9999.99);

        DummyRow {
            id: self.random.sample(),
            uuid: self.random_uuid(),
            email: self
                .with_choice::<EmailLocalStyle, _>(|this, style| this.random_email(&first_name, &last_name, style)),
            first_name,
            last_name,
            age: self.random.range(16..95),
            salary: self.with_choice::<SalaryBand, _>(Self::salary_for_band),
            occupation: self.text.generate(TextPattern::Occupation),
            company: self.text.generate(TextPattern::CompanyName),
            address: self.random_address(),
            phone: self.with_choice::<PhoneStyle, _>(Self::phone_for_style),
            ip: self.random_ip(),
            balance: self.random_currency(),
            status: self.random.choose_choice::<RecordStatus>(),
            account_status: self.random_account_status(),
            registration_date: self.with_choice::<DateStyle, _>(Self::date_for_style),
            last_login: self.with_choice::<DateStyle, _>(Self::date_for_style),
            favorite_color: self.with_choice::<ColorStyle, _>(Self::color_for_style),
            product: self.text.generate(TextPattern::ProductName),
            quantity,
            price,
            discount: self.random_discount(),
            rating: self.random.range(1.0..5.1),
            votes: self.random.range(0..10000),
            views: self.random.range(0..1_000_000),
            bio: self.text.generate(TextPattern::Sentence(RangeShape::new(5, 20))),
            comment: self.text.generate(TextPattern::Sentence(RangeShape::new(3, 15))),
            note: self.random_note(),
            tags: self.random_tags(),
        }
    }

    /// Keeps enum-driven variation visible at the call site so callers can see
    /// which decision shape is in play instead of burying that choice inside a
    /// helper with hidden control flow.
    fn with_choice<C, O>(&mut self, f: impl FnOnce(&mut Self, C) -> O) -> O
    where
        C: Choice,
    {
        let choice = self.random.choose_choice::<C>();
        f(self, choice)
    }

    fn random_uuid(&mut self) -> String {
        format!(
            "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
            self.random.sample::<u32>(),
            self.random.range(0..0xffff),
            self.random.range(0..0xffff) & 0x0fff | 0x4000,
            self.random.range(0..0xffff) & 0x3fff | 0x8000,
            self.random.sample::<u64>() % 0xffff_ffff_ffff
        )
    }

    fn random_email(&mut self, first_name: &str, last_name: &str, style: EmailLocalStyle) -> String {
        let first_initial = first_name
            .chars()
            .next()
            .expect("generated first names must not be empty")
            .to_lowercase()
            .to_string();
        let last_initial = last_name
            .chars()
            .next()
            .expect("generated last names must not be empty")
            .to_lowercase()
            .to_string();

        let local_part = match style {
            EmailLocalStyle::FirstDotLast => {
                format!("{}.{}", first_name.to_lowercase(), last_name.to_lowercase())
            }
            EmailLocalStyle::FirstWithNumber => {
                format!("{}{}", first_name.to_lowercase(), self.random.range(1..999))
            }
            EmailLocalStyle::LastWithUnderscoreNumber => {
                format!("{}_{}", last_name.to_lowercase(), self.random.range(10..99))
            }
            EmailLocalStyle::FirstInitialLast => {
                format!("{}{}", first_initial, last_name.to_lowercase())
            }
            EmailLocalStyle::FirstLastInitial => {
                format!("{}{}", first_name.to_lowercase(), last_initial)
            }
            EmailLocalStyle::FirstLastNumber => {
                format!("{}{}{}", first_name.to_lowercase(), last_name.to_lowercase(), self.random.range(1..99))
            }
        };

        format!("{local_part}@{}", self.text.generate(TextPattern::EmailDomain))
    }

    fn salary_for_band(&mut self, band: SalaryBand) -> f64 {
        match band {
            SalaryBand::Entry => self.random.range(20_000.0..80_000.0),
            SalaryBand::Mid => self.random.range(50_000.0..150_000.0),
            SalaryBand::Senior => self.random.range(100_000.0..500_000.0),
            SalaryBand::HighMultiplier => self.random.range(20.0..500.0) * 1000.0,
            SalaryBand::CompactMultiplier => self.random.range(10.0..250.0) * 100.0,
        }
    }

    fn random_address(&mut self) -> String {
        let house_number = self.random.range(1..9999);
        let street = self.text.generate(TextPattern::StreetName);
        let city = self.text.generate(TextPattern::CityName);
        let zip = self.random.range(10_000..999_999);
        let country = self.random.choose_choice::<CountryCode>();

        format!("{house_number} {street}, {city} {zip} {}", country.as_str())
    }

    fn phone_for_style(&mut self, style: PhoneStyle) -> String {
        match style {
            PhoneStyle::NorthAmerica => {
                format!(
                    "+1-{}-{}-{}",
                    self.random.range(200..999),
                    self.random.range(200..999),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::Uk => {
                format!(
                    "+44 {} {} {}",
                    self.random.range(1000..9999),
                    self.random.range(100_000..999_999),
                    self.random.range(100..999)
                )
            }
            PhoneStyle::Germany => {
                format!("+49 {} {}", self.random.range(100..999), self.random.range(1_000_000..9_999_999))
            }
            PhoneStyle::France => {
                format!(
                    "+33 {} {} {} {}",
                    self.random.range(1..10),
                    self.random.range(10..100),
                    self.random.range(10..100),
                    self.random.range(10..100)
                )
            }
            PhoneStyle::Japan => {
                format!(
                    "+81 {}-{}-{}",
                    self.random.range(10..100),
                    self.random.range(1000..9999),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::China => {
                format!(
                    "+86 {} {} {} {}",
                    self.random.range(10..100),
                    self.random.range(100..1000),
                    self.random.range(1000..9999),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::Mexico => {
                format!(
                    "+52 {} {} {}",
                    self.random.range(10..100),
                    self.random.range(100..1000),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::Australia => {
                format!(
                    "+61 {} {} {}",
                    self.random.range(1..10),
                    self.random.range(1000..9999),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::Italy => {
                format!(
                    "+39 {} {} {}",
                    self.random.range(10..100),
                    self.random.range(100..1000),
                    self.random.range(1000..9999)
                )
            }
            PhoneStyle::GenericInternational => {
                format!(
                    "+{}-{}-{}-{}",
                    self.random.range(100..999),
                    self.random.range(100..999),
                    self.random.range(1000..9999),
                    self.random.range(1000..9999)
                )
            }
        }
    }

    fn date_for_style(&mut self, style: DateStyle) -> String {
        let year = self.random.range(1990..2025);
        let month = self.random.range(1..13);
        let day = self.random.range(1..29);

        match style {
            DateStyle::Iso => format!("{year}-{month:02}-{day:02}"),
            DateStyle::SlashShortYear => format!("{month:02}/{day:02}/{:02}", year % 100),
            DateStyle::DotSeparated => format!("{day:02}.{month:02}.{year}"),
            DateStyle::YearFirstSlash => format!("{year}/{month:02}/{day:02}"),
            DateStyle::DayMonthAbbrev => format!("{day:02} {} {year}", month_abbreviation(month)),
        }
    }

    fn random_ip(&mut self) -> String {
        format!(
            "{}.{}.{}.{}",
            self.random.range(1..255),
            self.random.range(0..255),
            self.random.range(0..255),
            self.random.range(1..254)
        )
    }

    fn color_for_style(&mut self, style: ColorStyle) -> String {
        match style {
            ColorStyle::HexCompact => {
                format!("#{:06x}", self.random.range(0..0x00ff_ffff))
            }
            ColorStyle::RgbSemicolon => {
                let red = self.random.range(0..256);
                let green = self.random.range(0..256);
                let blue = self.random.range(0..256);
                format!("rgb({red};{green};{blue})")
            }
            ColorStyle::Hsl => {
                format!(
                    "hsl({};{}%;{}%)",
                    self.random.range(0..361),
                    self.random.range(0..101),
                    self.random.range(0..101)
                )
            }
            ColorStyle::HexChannels => {
                format!(
                    "#{:02x}{:02x}{:02x}",
                    self.random.range(0..256),
                    self.random.range(0..256),
                    self.random.range(0..256)
                )
            }
        }
    }

    fn random_currency(&mut self) -> CurrencyAmount {
        let code = self.random.choose_choice::<CurrencyCode>();
        let amount = match code {
            CurrencyCode::Jpy | CurrencyCode::Inr => self.random.range(0.0..100_000_000.0),
            CurrencyCode::Cny => self.random.range(0.0..10_000_000.0),
            _ => self.random.range(0.0..1_000_000.0),
        };

        CurrencyAmount { code, amount }
    }

    fn random_account_status(&mut self) -> AccountStatus {
        if self.random.chance(1, 2) {
            AccountStatus::Active
        } else {
            AccountStatus::Inactive
        }
    }

    fn random_discount(&mut self) -> f64 {
        if self.random.chance(1, 3) {
            self.random.range(0.0..0.5)
        } else {
            0.0
        }
    }

    fn random_note(&mut self) -> String {
        if self.random.chance(1, 3) {
            self.text.generate(TextPattern::Sentence(RangeShape::new(2, 10)))
        } else {
            String::new()
        }
    }

    fn random_tags(&mut self) -> Vec<String> {
        let tag_count = self.random.range(0..6);
        (0..tag_count).map(|_| self.text.generate(TextPattern::Tag)).collect()
    }
}

fn month_abbreviation(month: usize) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::DatasetGenerator;
    use crate::model::{DummyRow, OutputColumn};
    use crate::random::RandomSource;
    use crate::text::ProceduralTextGenerator;

    #[test]
    fn generated_rows_match_csv_header_width() {
        let row_random = RandomSource::new(StdRng::seed_from_u64(7));
        let text_random = RandomSource::new(StdRng::seed_from_u64(17));
        let text = ProceduralTextGenerator::new(text_random);
        let mut generator = DatasetGenerator::new(row_random, text);
        let record = generator.generate_row().into_record(OutputColumn::ALL);

        assert_eq!(record.len(), DummyRow::header(OutputColumn::ALL).len());
    }

    #[test]
    fn generated_rows_populate_core_fields() {
        let row_random = RandomSource::new(StdRng::seed_from_u64(11));
        let text_random = RandomSource::new(StdRng::seed_from_u64(19));
        let text = ProceduralTextGenerator::new(text_random);
        let mut generator = DatasetGenerator::new(row_random, text);
        let row = generator.generate_row();

        assert!(!row.uuid.is_empty());
        assert!(row.first_name.is_ascii());
        assert!(row.last_name.is_ascii());
        assert!(!row.email.is_empty());
        assert!(!row.address.is_empty());
        assert!(!row.phone.is_empty());
        assert!(!row.ip.is_empty());
        assert!(!row.company.is_empty());
        assert!(!row.occupation.is_empty());
        assert!((1.0..=5.1).contains(&row.rating));
    }
}

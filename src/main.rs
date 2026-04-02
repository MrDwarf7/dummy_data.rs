mod error;
mod prelude;

use csv::Writer;
use rand::{Rng, RngExt};

pub use crate::error::{Error, Result};

fn lorem_word(rng: &mut impl Rng) -> &'static str {
    let words = [
        "lorem",
        "ipsum",
        "dolor",
        "sit",
        "amet",
        "consectetur",
        "adipiscing",
        "elit",
        "sed",
        "do",
        "eiusmod",
        "tempor",
        "incididunt",
        "ut",
        "labore",
        "et",
        "dolore",
        "magna",
        "aliqua",
        "enim",
        "ad",
        "minim",
        "veniam",
        "quis",
        "nostrud",
        "exercitation",
        "ullamco",
        "laboris",
        "nisi",
        "aliquip",
        "ex",
        "ea",
        "commodo",
        "consequat",
        "duis",
        "aute",
        "irure",
        "in",
        "reprehenderit",
        "voluptate",
        "velit",
        "esse",
        "cillum",
        "fugiat",
        "nulla",
        "pariatur",
        "excepteur",
        "sint",
        "occaecat",
        "cupidatat",
        "non",
        "proident",
        "sunt",
        "culpa",
        "qui",
        "officia",
        "deserunt",
        "mollit",
        "anim",
        "id",
        "est",
        "laborum",
        "ac",
        "sf",
        "xyz",
        "alpha",
        "beta",
        "gamma",
        "delta",
        "omega",
        "sigma",
        "theta",
        "lambda",
    ];
    words[rng.random_range(0..words.len())]
}

fn lorem_sentence(rng: &mut impl Rng, min_words: usize, max_words: usize) -> String {
    let num_words = rng.random_range(min_words..=max_words);
    let mut words = Vec::with_capacity(num_words);
    for i in 0..num_words {
        let word = lorem_word(rng);
        if i == 0 {
            let mut chars = word.chars();
            if let Some(c) = chars.next() {
                words.push(c.to_uppercase().to_string() + chars.as_str());
            }
        } else {
            words.push(word.to_string());
        }
    }
    words.join(" ") + "."
}

fn random_uuid(rng: &mut impl Rng) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        rng.random::<u32>(),
        rng.random_range(0..0xffff),
        rng.random_range(0..0xffff) & 0x0fff | 0x4000,
        rng.random_range(0..0xffff) & 0x3fff | 0x8000,
        rng.random::<u64>() % 0xffffffffffff
    )
}

fn random_phone(rng: &mut impl Rng) -> String {
    match rng.random_range(0..10) {
        0 => {
            format!("+1-{}-{}-{}", rng.random_range(200..999), rng.random_range(200..999), rng.random_range(1000..9999))
        }
        1 => {
            format!(
                "+44 {} {} {}",
                rng.random_range(1000..9999),
                rng.random_range(100000..999999),
                rng.random_range(100..999)
            )
        }
        2 => format!("+49 {} {}", rng.random_range(100..999), rng.random_range(1000000..9999999)),
        3 => {
            format!(
                "+33 {} {} {} {}",
                rng.random_range(1..10),
                rng.random_range(10..100),
                rng.random_range(10..100),
                rng.random_range(10..100)
            )
        }
        4 => {
            format!(
                "+81 {}-{}-{}",
                rng.random_range(10..100),
                rng.random_range(1000..9999),
                rng.random_range(1000..9999)
            )
        }
        5 => {
            format!(
                "+86 {} {} {} {}",
                rng.random_range(10..100),
                rng.random_range(100..1000),
                rng.random_range(1000..9999),
                rng.random_range(1000..9999)
            )
        }
        6 => {
            format!(
                "+52 {} {} {}",
                rng.random_range(10..100),
                rng.random_range(100..1000),
                rng.random_range(1000..9999)
            )
        }
        7 => {
            format!("+61 {} {} {}", rng.random_range(1..10), rng.random_range(1000..9999), rng.random_range(1000..9999))
        }
        8 => {
            format!(
                "+39 {} {} {}",
                rng.random_range(10..100),
                rng.random_range(100..1000),
                rng.random_range(1000..9999)
            )
        }
        _ => {
            format!(
                "+{}-{}-{}-{}",
                rng.random_range(100..999),
                rng.random_range(100..999),
                rng.random_range(1000..9999),
                rng.random_range(1000..9999)
            )
        }
    }
}

fn random_date(rng: &mut impl Rng) -> String {
    let year = rng.random_range(1990..2025);
    let month = rng.random_range(1..13);
    let day = rng.random_range(1..29);
    match rng.random_range(0..5) {
        0 => format!("{}-{:02}-{:02}", year, month, day),
        1 => format!("{:02}/{:02}/{}", month, day, year % 100),
        2 => format!("{:02}.{:02}.{}", day, month, year),
        3 => format!("{}/{:02}/{:02}", year, month, day),
        _ => {
            format!(
                "{:02} {} {}",
                day,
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
                },
                year
            )
        }
    }
}

fn random_ip(rng: &mut impl Rng) -> String {
    format!(
        "{}.{}.{}.{}",
        rng.random_range(1..255),
        rng.random_range(0..255),
        rng.random_range(0..255),
        rng.random_range(1..254)
    )
}

fn random_color(rng: &mut impl Rng) -> String {
    match rng.random_range(0..6) {
        0 => format!("#{:06x}", rng.random_range(0..0xffffff)),
        1 => {
            let r = rng.random_range(0..256);
            let g = rng.random_range(0..256);
            let b = rng.random_range(0..256);
            format!("rgb({};{};{})", r, g, b)
        }
        2 => format!("hsl({};{}%;{}%)", rng.random_range(0..361), rng.random_range(0..101), rng.random_range(0..101)),
        _ => {
            format!("#{:02x}{:02x}{:02x}", rng.random_range(0..256), rng.random_range(0..256), rng.random_range(0..256))
        }
    }
}

fn random_currency(rng: &mut impl Rng) -> (String, f64) {
    match rng.random_range(0..8) {
        0 => ("USD".to_string(), rng.random_range(0.0..1000000.0)),
        1 => ("EUR".to_string(), rng.random_range(0.0..1000000.0)),
        2 => ("GBP".to_string(), rng.random_range(0.0..1000000.0)),
        3 => ("JPY".to_string(), rng.random_range(0.0..100000000.0)),
        4 => ("CNY".to_string(), rng.random_range(0.0..10000000.0)),
        5 => ("INR".to_string(), rng.random_range(0.0..100000000.0)),
        6 => ("BRL".to_string(), rng.random_range(0.0..1000000.0)),
        _ => ("CAD".to_string(), rng.random_range(0.0..1000000.0)),
    }
}

fn main() -> Result<()> {
    let mut rng = rand::rng();

    let first_names = [
        "Alice", "Bob", "Charlie", "Diana", "Eve", "Frank", "Grace", "Henry", "Ivy", "Jack", "Mohammed", "Fatima",
        "Raj", "Priya", "Wei", "Yuki", "Hans", "Greta", "Carlos", "Maria", "Bjorn", "Astrid", "Sven", "Lars", "Klaus",
        "Anna", "Heidi", "Otto", "Emil", "Rosa", "Ahmed", "Hassan", "Omar", "Zara", "Ali", "Nina", "Pavel", "Natasha",
        "Ivan", "Yuri",
    ];
    let last_names = [
        "Smith",
        "Johnson",
        "Williams",
        "Brown",
        "Jones",
        "Garcia",
        "Miller",
        "Davis",
        "Martinez",
        "Wilson",
        "Müller",
        "Schmidt",
        "Schneider",
        "Fischer",
        "Weber",
        "Meyer",
        "Wagner",
        "Becker",
        "Hoffmann",
        "Kim",
        "Park",
        "Lee",
        "Chen",
        "Wang",
        "Zhang",
        "Li",
        "Liu",
        "Yang",
        "Huang",
        "Zhao",
        "Singh",
        "Patel",
        "Sharma",
        "Kumar",
        "Gupta",
        "Tanaka",
        "Yamamoto",
        "Suzuki",
        "Watanabe",
        "Sato",
    ];
    let domains = [
        "gmail.com",
        "yahoo.com",
        "hotmail.com",
        "outlook.com",
        "proton.me",
        "icloud.com",
        "mail.com",
        "zoho.com",
        "fastmail.com",
        "hey.com",
        "gmx.com",
        "yandex.com",
        "tutanota.com",
        "disroot.org",
        "riseup.net",
        "posteo.de",
        "counchmail.com",
        "keemail.me",
        "cock.li",
        "protonmail.com",
    ];
    let cities = [
        "New York",
        "Los Angeles",
        "Chicago",
        "Houston",
        "Phoenix",
        "Philadelphia",
        "San Antonio",
        "San Diego",
        "Dallas",
        "San Jose",
        "Tokyo",
        "London",
        "Paris",
        "Berlin",
        "Sydney",
        "Mumbai",
        "Beijing",
        "Shanghai",
        "Hong Kong",
        "Singapore",
        "Toronto",
        "Vancouver",
        "Mexico City",
        "Sao Paulo",
        "Buenos Aires",
        "Moscow",
        "Dubai",
        "Seoul",
        "Bangkok",
        "Amsterdam",
        "Barcelona",
        "Rome",
        "Vienna",
        "Prague",
        "Stockholm",
        "Copenhagen",
        "Oslo",
        "Helsinki",
        "Dublin",
    ];
    let streets = [
        "Main St",
        "Oak Ave",
        "Maple Dr",
        "Cedar Ln",
        "Pine Rd",
        "Elm St",
        "Park Ave",
        "Lake Dr",
        "Hill Rd",
        "River St",
        "Broadway",
        "Market St",
        "Commerce Blvd",
        "Industrial Way",
        "Tech Park Dr",
        "Sunset Blvd",
        "Ocean Ave",
        "Mountain View",
        "Valley Rd",
        "Forest Ln",
        "Garden St",
        "Spring Blvd",
        "Autumn Dr",
        "Winter Ave",
        "Summer Ln",
        "Harbor Dr",
        "Bridge St",
        "Castle Rd",
        "Knight St",
        "Dragon Ave",
        "Wizard Ln",
        "Magic Blvd",
        "Crystal Dr",
        "Shadow St",
        "Light Ave",
        "Dark Rd",
    ];
    let occupations = [
        "Software Engineer",
        "Data Scientist",
        "Product Manager",
        "Designer",
        "Accountant",
        "Doctor",
        "Nurse",
        "Teacher",
        "Lawyer",
        "Architect",
        "Chef",
        "Photographer",
        "Writer",
        "Musician",
        "Artist",
        "Pilot",
        "Mechanic",
        "Electrician",
        "Plumber",
        "Carpenter",
        "Receptionist",
        "Manager",
        "Sales Rep",
        "HR Specialist",
        "Marketing Coord",
        "Project Manager",
        "Analyst",
        "Consultant",
        "Researcher",
        "Professor",
        "Veterinarian",
        "Dentist",
        "Pharmacist",
        "Therapist",
        "Firefighter",
        "Police Officer",
        "Security Guard",
        "Janitor",
        "Driver",
        "Farmer",
        "Fisherman",
        "Miner",
        "Welder",
        "Technician",
        "Operator",
    ];
    let companies = [
        "TechCorp",
        "DataFlow",
        "CloudNine",
        "ByteSize",
        "CodeBase",
        "DevShop",
        "StackWorks",
        "NodeNet",
        "PixelForge",
        "LogicLabs",
        "AlphaTech",
        "BetaWorks",
        "GammaSoft",
        "DeltaSys",
        "OmegaEnter",
        "QuantumLeap",
        "FutureNet",
        "NextGen",
        "PrimeSoft",
        "UltraCode",
        "MegaByte",
        "SuperStack",
        "HyperLink",
        "TurboData",
        "SpeedCode",
        "FlexTech",
        "SmartSys",
        "iTech",
        "WebWise",
        "AppCentral",
        "Goldman",
        "JPMorgan",
        "MorganS",
        "BlackRock",
        "Vanguard",
        "Fidelity",
        "PIMCO",
        "Bridgewater",
        "TwoSigma",
        "Citadel",
    ];
    let products = [
        "Widget",
        "Gadget",
        "Doohickey",
        "Thingamajig",
        "Gizmo",
        "Contraption",
        "Whatchamacallit",
        "Sprocket",
        "Gear",
        "Lever",
        "Spring",
        "Bolt",
        "Screw",
        "Nut",
        "Washer",
        "Bearing",
        "Seal",
        "Gasket",
        "Processor",
        "Memory",
        "Storage",
        "Network",
        "Interface",
        "Module",
        "Component",
        "Assembly",
        "System",
        "Platform",
    ];
    let statuses = [
        "pending",
        "active",
        "inactive",
        "suspended",
        "banned",
        "verified",
        "premium",
        "trial",
        "expired",
        "archived",
    ];
    let tag_pool = [
        "urgent",
        "important",
        "review",
        "pending",
        "done",
        "blocked",
        "hack",
        "TODO",
        "BUG",
        "FIX",
        "OPT",
    ];
    let countries = ["US", "UK", "DE", "FR", "JP", "CN", "IN", "BR", "CA", "AU"];

    let file = std::fs::File::create("dummy_data.csv").map_err(|e| Error::Generic(e.to_string()))?;
    let mut wtr = Writer::from_writer(file);

    wtr.write_record([
        "id",
        "uuid",
        "name",
        "email",
        "age",
        "salary",
        "occupation",
        "company",
        "address",
        "phone",
        "ip",
        "currency",
        "balance",
        "status",
        "account_status",
        "registration_date",
        "last_login",
        "favorite_color",
        "product",
        "quantity",
        "price",
        "total",
        "discount",
        "rating",
        "votes",
        "views",
        "bio",
        "comment",
        "note",
        "tags",
    ])
    .map_err(|e| Error::Generic(e.to_string()))?;

    for i in 0..1_000_000 {
        let id: u32 = rng.random();
        let uuid = random_uuid(&mut rng);
        let first = first_names[rng.random_range(0..first_names.len())];
        let last = last_names[rng.random_range(0..last_names.len())];

        let email_local = match rng.random_range(0..6) {
            0 => format!("{}.{}", first.to_lowercase(), last.to_lowercase()),
            1 => format!("{}{}", first.to_lowercase(), rng.random_range(1..999)),
            2 => format!("{}_{}", last.to_lowercase(), rng.random_range(10..99)),
            3 => format!("{}{}", first.chars().next().unwrap().to_lowercase(), last.to_lowercase()),
            4 => format!("{}{}", first.to_lowercase(), last.chars().next().unwrap().to_lowercase()),
            _ => format!("{}{}{}", first.to_lowercase(), last.to_lowercase(), rng.random_range(1..99)),
        };
        let email = format!("{}@{}", email_local, domains[rng.random_range(0..domains.len())]);

        let age: u8 = rng.random_range(16..95);
        let salary: f64 = match rng.random_range(0..5) {
            0 => rng.random_range(20000.0..80000.0),
            1 => rng.random_range(50000.0..150000.0),
            2 => rng.random_range(100000.0..500000.0),
            3 => rng.random_range(20.0..500.0) * 1000.0,
            _ => rng.random_range(10.0..250.0) * 100.0,
        };
        let occupation = occupations[rng.random_range(0..occupations.len())];
        let company = companies[rng.random_range(0..companies.len())];

        let city = cities[rng.random_range(0..cities.len())];
        let street = streets[rng.random_range(0..streets.len())];
        let house_num: u32 = rng.random_range(1..9999);
        let zip: u32 = rng.random_range(10000..999999);
        let country = countries[rng.random_range(0..countries.len())];
        let address = format!("{} #{} {} {} {}", house_num, street, city, zip, country);

        let (currency, balance) = random_currency(&mut rng);
        let is_active: bool = rng.random();
        let status = statuses[rng.random_range(0..statuses.len())];
        let account_status = if is_active { "active" } else { "inactive" };
        let registration_date = random_date(&mut rng);
        let last_login = random_date(&mut rng);

        let phone = random_phone(&mut rng);
        let ip = random_ip(&mut rng);
        let color = random_color(&mut rng);

        let product = products[rng.random_range(0..products.len())];
        let quantity: u32 = rng.random_range(1..1000);
        let price: f64 = rng.random_range(0.01..9999.99);
        let total = quantity as f64 * price;
        let discount: f64 = if rng.random_range(0..3) == 0 {
            rng.random_range(0.0..0.5)
        } else {
            0.0
        };

        let bio = lorem_sentence(&mut rng, 5, 20);
        let comment = lorem_sentence(&mut rng, 3, 15);
        let note = if rng.random_range(0..3) == 0 {
            lorem_sentence(&mut rng, 2, 10)
        } else {
            String::new()
        };

        let num_tags = rng.random_range(0..6);
        let tags: Vec<&str> = (0..num_tags)
            .map(|_| tag_pool[rng.random_range(0..tag_pool.len())])
            .collect();

        let rating: f64 = rng.random_range(1.0..5.1);
        let votes: u32 = rng.random_range(0..10000);
        let views: u32 = rng.random_range(0..1000000);

        wtr.write_record(&[
            id.to_string(),
            uuid,
            format!("{} {}", first, last),
            email,
            age.to_string(),
            format!("{:.2}", salary),
            occupation.to_string(),
            company.to_string(),
            address,
            phone,
            ip,
            currency,
            format!("{:.2}", balance),
            status.to_string(),
            account_status.to_string(),
            registration_date,
            last_login,
            color,
            product.to_string(),
            quantity.to_string(),
            format!("{:.2}", price),
            format!("{:.2}", total),
            format!("{:.2}", discount),
            format!("{:.1}", rating),
            votes.to_string(),
            views.to_string(),
            bio,
            comment,
            note,
            tags.join(","),
        ])
        .map_err(|e| Error::Generic(e.to_string()))?;

        if i % 100000 == 0 && i > 0 {
            eprintln!("Progress: {} lines generated...", i);
        }
    }

    wtr.flush().map_err(|e| Error::Generic(e.to_string()))?;

    println!("Generated 1,000,000 lines of dummy data");

    Ok(())
}

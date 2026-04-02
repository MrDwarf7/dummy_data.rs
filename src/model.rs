use std::str::FromStr;

use crate::catalog::{CatalogEnum, CurrencyCode, RecordStatus};

pub const DEFAULT_OUTPUT_COLUMNS: [OutputColumn; 30] = [
    OutputColumn::Id,
    OutputColumn::Uuid,
    OutputColumn::Name,
    OutputColumn::Email,
    OutputColumn::Age,
    OutputColumn::Salary,
    OutputColumn::Occupation,
    OutputColumn::Company,
    OutputColumn::Address,
    OutputColumn::Phone,
    OutputColumn::Ip,
    OutputColumn::Currency,
    OutputColumn::Balance,
    OutputColumn::Status,
    OutputColumn::AccountStatus,
    OutputColumn::RegistrationDate,
    OutputColumn::LastLogin,
    OutputColumn::FavoriteColor,
    OutputColumn::Product,
    OutputColumn::Quantity,
    OutputColumn::Price,
    OutputColumn::Total,
    OutputColumn::Discount,
    OutputColumn::Rating,
    OutputColumn::Votes,
    OutputColumn::Views,
    OutputColumn::Bio,
    OutputColumn::Comment,
    OutputColumn::Note,
    OutputColumn::Tags,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputColumn {
    Id,
    Uuid,
    Name,
    Email,
    Age,
    Salary,
    Occupation,
    Company,
    Address,
    Phone,
    Ip,
    Currency,
    Balance,
    Status,
    AccountStatus,
    RegistrationDate,
    LastLogin,
    FavoriteColor,
    Product,
    Quantity,
    Price,
    Total,
    Discount,
    Rating,
    Votes,
    Views,
    Bio,
    Comment,
    Note,
    Tags,
}

impl OutputColumn {
    pub const ALL: &'static [Self] = &DEFAULT_OUTPUT_COLUMNS;

    #[must_use]
    pub const fn header(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Uuid => "uuid",
            Self::Name => "name",
            Self::Email => "email",
            Self::Age => "age",
            Self::Salary => "salary",
            Self::Occupation => "occupation",
            Self::Company => "company",
            Self::Address => "address",
            Self::Phone => "phone",
            Self::Ip => "ip",
            Self::Currency => "currency",
            Self::Balance => "balance",
            Self::Status => "status",
            Self::AccountStatus => "account_status",
            Self::RegistrationDate => "registration_date",
            Self::LastLogin => "last_login",
            Self::FavoriteColor => "favorite_color",
            Self::Product => "product",
            Self::Quantity => "quantity",
            Self::Price => "price",
            Self::Total => "total",
            Self::Discount => "discount",
            Self::Rating => "rating",
            Self::Votes => "votes",
            Self::Views => "views",
            Self::Bio => "bio",
            Self::Comment => "comment",
            Self::Note => "note",
            Self::Tags => "tags",
        }
    }
}

impl FromStr for OutputColumn {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        let normalized = value.trim().to_ascii_lowercase().replace('-', "_");

        match normalized.as_str() {
            "id" => Ok(Self::Id),
            "uuid" => Ok(Self::Uuid),
            "name" | "full_name" => Ok(Self::Name),
            "email" => Ok(Self::Email),
            "age" => Ok(Self::Age),
            "salary" => Ok(Self::Salary),
            "occupation" => Ok(Self::Occupation),
            "company" => Ok(Self::Company),
            "address" => Ok(Self::Address),
            "phone" => Ok(Self::Phone),
            "ip" | "ip_address" => Ok(Self::Ip),
            "currency" => Ok(Self::Currency),
            "balance" => Ok(Self::Balance),
            "status" => Ok(Self::Status),
            "account_status" => Ok(Self::AccountStatus),
            "registration_date" => Ok(Self::RegistrationDate),
            "last_login" => Ok(Self::LastLogin),
            "favorite_color" | "favourite_color" => Ok(Self::FavoriteColor),
            "product" => Ok(Self::Product),
            "quantity" => Ok(Self::Quantity),
            "price" => Ok(Self::Price),
            "total" => Ok(Self::Total),
            "discount" => Ok(Self::Discount),
            "rating" => Ok(Self::Rating),
            "votes" => Ok(Self::Votes),
            "views" => Ok(Self::Views),
            "bio" => Ok(Self::Bio),
            "comment" => Ok(Self::Comment),
            "note" => Ok(Self::Note),
            "tags" => Ok(Self::Tags),
            _ => {
                Err(format!(
                    "unsupported column `{value}`. Use one of: {}",
                    Self::ALL
                        .iter()
                        .map(|column| column.header())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    Active,
    Inactive,
}

impl AccountStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CurrencyAmount {
    pub code:   CurrencyCode,
    pub amount: f64,
}

#[derive(Debug)]
pub struct DummyRow {
    pub id:                u32,
    pub uuid:              String,
    pub first_name:        String,
    pub last_name:         String,
    pub email:             String,
    pub age:               u8,
    pub salary:            f64,
    pub occupation:        String,
    pub company:           String,
    pub address:           String,
    pub phone:             String,
    pub ip:                String,
    pub balance:           CurrencyAmount,
    pub status:            RecordStatus,
    pub account_status:    AccountStatus,
    pub registration_date: String,
    pub last_login:        String,
    pub favorite_color:    String,
    pub product:           String,
    pub quantity:          u32,
    pub price:             f64,
    pub discount:          f64,
    pub rating:            f64,
    pub votes:             u32,
    pub views:             u32,
    pub bio:               String,
    pub comment:           String,
    pub note:              String,
    pub tags:              Vec<String>,
}

impl DummyRow {
    #[must_use]
    pub fn header(columns: &[OutputColumn]) -> Vec<&'static str> {
        columns.iter().map(|column| column.header()).collect()
    }

    #[must_use]
    pub fn into_record(self, columns: &[OutputColumn]) -> Vec<String> {
        let Self {
            id,
            uuid,
            first_name,
            last_name,
            email,
            age,
            salary,
            occupation,
            company,
            address,
            phone,
            ip,
            balance,
            status,
            account_status,
            registration_date,
            last_login,
            favorite_color,
            product,
            quantity,
            price,
            discount,
            rating,
            votes,
            views,
            bio,
            comment,
            note,
            tags,
        } = self;
        let rounded_price = round_to_cents(price);
        let total = round_to_cents(f64::from(quantity) * rounded_price);

        columns
            .iter()
            .map(|column| {
                match column {
                    OutputColumn::Id => id.to_string(),
                    OutputColumn::Uuid => uuid.clone(),
                    OutputColumn::Name => format!("{first_name} {last_name}"),
                    OutputColumn::Email => email.clone(),
                    OutputColumn::Age => age.to_string(),
                    OutputColumn::Salary => format!("{salary:.2}"),
                    OutputColumn::Occupation => occupation.clone(),
                    OutputColumn::Company => company.clone(),
                    OutputColumn::Address => address.clone(),
                    OutputColumn::Phone => phone.clone(),
                    OutputColumn::Ip => ip.clone(),
                    OutputColumn::Currency => balance.code.as_str().to_string(),
                    OutputColumn::Balance => format!("{:.2}", balance.amount),
                    OutputColumn::Status => status.as_str().to_string(),
                    OutputColumn::AccountStatus => account_status.as_str().to_string(),
                    OutputColumn::RegistrationDate => registration_date.clone(),
                    OutputColumn::LastLogin => last_login.clone(),
                    OutputColumn::FavoriteColor => favorite_color.clone(),
                    OutputColumn::Product => product.clone(),
                    OutputColumn::Quantity => quantity.to_string(),
                    OutputColumn::Price => format!("{rounded_price:.2}"),
                    OutputColumn::Total => format!("{total:.2}"),
                    OutputColumn::Discount => format!("{discount:.2}"),
                    OutputColumn::Rating => format!("{rating:.1}"),
                    OutputColumn::Votes => votes.to_string(),
                    OutputColumn::Views => views.to_string(),
                    OutputColumn::Bio => bio.clone(),
                    OutputColumn::Comment => comment.clone(),
                    OutputColumn::Note => note.clone(),
                    OutputColumn::Tags => tags.join(","),
                }
            })
            .collect()
    }
}

fn round_to_cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::{AccountStatus, CurrencyAmount, DummyRow, OutputColumn};
    use crate::catalog::{CurrencyCode, RecordStatus};

    fn sample_row() -> DummyRow {
        DummyRow {
            id:                7,
            uuid:              "sample-uuid".to_string(),
            first_name:        "Ada".to_string(),
            last_name:         "Lovelace".to_string(),
            email:             "ada@example.com".to_string(),
            age:               36,
            salary:            123_456.78,
            occupation:        "Principal Systems Engineer".to_string(),
            company:           "Analytical Engines".to_string(),
            address:           "12 Byron Road, London 12345 UK".to_string(),
            phone:             "+44 1234 567890".to_string(),
            ip:                "127.0.0.1".to_string(),
            balance:           CurrencyAmount {
                code:   CurrencyCode::Gbp,
                amount: 9_876.54,
            },
            status:            RecordStatus::Active,
            account_status:    AccountStatus::Active,
            registration_date: "2024-01-01".to_string(),
            last_login:        "2024-01-02".to_string(),
            favorite_color:    "#00ffaa".to_string(),
            product:           "Nimbus Widget".to_string(),
            quantity:          3,
            price:             10.0,
            discount:          0.5,
            rating:            4.5,
            votes:             10,
            views:             100,
            bio:               "Invented things.".to_string(),
            comment:           "Still useful.".to_string(),
            note:              "Prototype".to_string(),
            tags:              vec!["math".to_string(), "history".to_string()],
        }
    }

    #[test]
    fn selected_headers_follow_requested_order() {
        let columns = [OutputColumn::Email, OutputColumn::Name, OutputColumn::Tags];

        assert_eq!(DummyRow::header(&columns), vec!["email", "name", "tags"]);
    }

    #[test]
    fn selected_records_follow_requested_columns() {
        let row = sample_row();
        let columns = [OutputColumn::Name, OutputColumn::Total, OutputColumn::Tags];

        assert_eq!(
            row.into_record(&columns),
            vec![
                "Ada Lovelace".to_string(),
                "30.00".to_string(),
                "math,history".to_string()
            ]
        );
    }

    #[test]
    fn total_matches_displayed_price_times_quantity() {
        let row = DummyRow {
            price: 1.005,
            quantity: 3,
            ..sample_row()
        };
        let columns = [OutputColumn::Price, OutputColumn::Total];

        assert_eq!(row.into_record(&columns), vec!["1.00".to_string(), "3.00".to_string()]);
    }
}

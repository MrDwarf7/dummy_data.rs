use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use csv::{Reader, StringRecord};

use crate::Result;
use crate::catalog::{CatalogEnum, Choice, CurrencyCode, RecordStatus};

/// Keeps review failures structured so the sanity tool and tests can report
/// data-contract problems without re-parsing free-form stderr text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewIssue {
    pub row_number: usize,
    pub column:     String,
    pub detail:     String,
}

impl std::fmt::Display for ReviewIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "row {} column `{}`: {}", self.row_number, self.column, self.detail)
    }
}

/// Reads a small preview from a generated CSV so review tooling can show
/// concrete examples instead of only pass/fail output.
///
/// # Errors
///
/// Returns an error when the CSV file cannot be opened or read.
pub fn sample_rows(path: &Path, limit: usize, columns: &[&str]) -> Result<Vec<BTreeMap<String, String>>> {
    let mut reader = Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let index = header_index(&headers);
    let mut rows = Vec::new();

    for record in reader.records().take(limit) {
        let record = record?;
        let mut sample = BTreeMap::new();

        for column in columns {
            if let Some(value) = field(&index, &record, column) {
                sample.insert((*column).to_string(), value.to_string());
            }
        }

        rows.push(sample);
    }

    Ok(rows)
}

/// Validates generated CSV rows against the serialized conventions that
/// downstream consumers are likely to rely on.
///
/// # Errors
///
/// Returns an error when the CSV file cannot be opened or parsed.
pub fn validate_csv(path: &Path) -> Result<Vec<ReviewIssue>> {
    let mut reader = Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let index = header_index(&headers);
    let allowed_status = RecordStatus::ALL
        .iter()
        .map(|status| status.as_str())
        .collect::<std::collections::HashSet<_>>();
    let allowed_currency = CurrencyCode::ALL
        .iter()
        .map(|currency| currency.as_str())
        .collect::<std::collections::HashSet<_>>();
    let allowed_account_status = ["active", "inactive"]
        .into_iter()
        .collect::<std::collections::HashSet<_>>();
    let mut issues = Vec::new();

    for (offset, record) in reader.records().enumerate() {
        let row_number = offset + 2;
        let record = record?;

        validate_integer_range(&mut issues, row_number, &index, &record, "age", 16, 94);
        validate_integer_range(&mut issues, row_number, &index, &record, "quantity", 1, 999);
        validate_integer_range(&mut issues, row_number, &index, &record, "votes", 0, 9_999);
        validate_integer_range(&mut issues, row_number, &index, &record, "views", 0, 999_999);
        validate_decimal_range(&mut issues, row_number, &index, &record, "discount", 0.0, 0.5);
        validate_decimal_range(&mut issues, row_number, &index, &record, "rating", 1.0, 5.1);
        validate_membership(&mut issues, row_number, &index, &record, "status", &allowed_status);
        validate_membership(&mut issues, row_number, &index, &record, "currency", &allowed_currency);
        validate_membership(&mut issues, row_number, &index, &record, "account_status", &allowed_account_status);
        validate_email(&mut issues, row_number, &index, &record);
        validate_uuid(&mut issues, row_number, &index, &record);
        validate_ip(&mut issues, row_number, &index, &record);
        validate_date(&mut issues, row_number, &index, &record, "registration_date");
        validate_date(&mut issues, row_number, &index, &record, "last_login");
        validate_color(&mut issues, row_number, &index, &record);
        validate_total(&mut issues, row_number, &index, &record);
    }

    Ok(issues)
}

fn header_index(headers: &StringRecord) -> HashMap<String, usize> {
    headers
        .iter()
        .enumerate()
        .map(|(index, header)| (header.to_string(), index))
        .collect()
}

fn field<'a>(index: &HashMap<String, usize>, record: &'a StringRecord, name: &str) -> Option<&'a str> {
    index.get(name).and_then(|position| record.get(*position))
}

fn push_issue(issues: &mut Vec<ReviewIssue>, row_number: usize, column: &str, detail: impl Into<String>) {
    issues.push(ReviewIssue {
        row_number,
        column: column.to_string(),
        detail: detail.into(),
    });
}

fn validate_integer_range(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
    column: &str,
    min: i64,
    max: i64,
) {
    let Some(value) = field(index, record, column) else {
        return;
    };

    match value.parse::<i64>() {
        Ok(parsed) if (min..=max).contains(&parsed) => {}
        Ok(parsed) => {
            push_issue(
                issues,
                row_number,
                column,
                format!("value {parsed} is outside the expected range {min}..={max}"),
            );
        }
        Err(error) => push_issue(issues, row_number, column, format!("failed to parse integer: {error}")),
    }
}

fn validate_decimal_range(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
    column: &str,
    min: f64,
    max: f64,
) {
    let Some(value) = field(index, record, column) else {
        return;
    };

    match value.parse::<f64>() {
        Ok(parsed) if (min..=max).contains(&parsed) => {}
        Ok(parsed) => {
            push_issue(
                issues,
                row_number,
                column,
                format!("value {parsed} is outside the expected range {min}..={max}"),
            );
        }
        Err(error) => push_issue(issues, row_number, column, format!("failed to parse decimal: {error}")),
    }
}

fn validate_membership(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
    column: &str,
    allowed: &std::collections::HashSet<&str>,
) {
    let Some(value) = field(index, record, column) else {
        return;
    };

    if !allowed.contains(value) {
        push_issue(issues, row_number, column, format!("unexpected value `{value}`"));
    }
}

fn validate_email(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
) {
    let Some(value) = field(index, record, "email") else {
        return;
    };
    let Some((local_part, domain)) = value.split_once('@') else {
        push_issue(issues, row_number, "email", format!("missing @ separator in `{value}`"));
        return;
    };

    if local_part.is_empty() || domain.is_empty() || !domain.contains('.') {
        push_issue(issues, row_number, "email", format!("invalid email shape `{value}`"));
    }
}

fn validate_uuid(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
) {
    let Some(value) = field(index, record, "uuid") else {
        return;
    };
    let segments: Vec<_> = value.split('-').collect();
    let expected_lengths = [8, 4, 4, 4, 12];

    let valid = segments.len() == expected_lengths.len()
        && segments
            .iter()
            .zip(expected_lengths)
            .all(|(segment, expected)| segment.len() == expected && segment.chars().all(|ch| ch.is_ascii_hexdigit()));

    if !valid {
        push_issue(issues, row_number, "uuid", format!("invalid uuid shape `{value}`"));
    }
}

fn validate_ip(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
) {
    let Some(value) = field(index, record, "ip") else {
        return;
    };
    let segments: Vec<_> = value.split('.').collect();

    if segments.len() != 4 {
        push_issue(issues, row_number, "ip", format!("expected four octets in `{value}`"));
        return;
    }

    for octet in segments {
        match octet.parse::<u16>() {
            Ok(number) if number <= 255 => {}
            Ok(number) => {
                push_issue(issues, row_number, "ip", format!("octet `{number}` is outside 0..=255"));
                return;
            }
            Err(error) => {
                push_issue(issues, row_number, "ip", format!("failed to parse octet `{octet}`: {error}"));
                return;
            }
        }
    }
}

fn validate_date(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
    column: &str,
) {
    let Some(value) = field(index, record, column) else {
        return;
    };

    if !(is_iso_date(value)
        || is_short_slash_date(value)
        || is_dot_date(value)
        || is_year_slash_date(value)
        || is_day_month_abbrev_date(value))
    {
        push_issue(issues, row_number, column, format!("unexpected date shape `{value}`"));
    }
}

fn validate_color(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
) {
    let Some(value) = field(index, record, "favorite_color") else {
        return;
    };

    if is_hex_color(value) || is_rgb_color(value) || is_hsl_color(value) {
        return;
    }

    push_issue(issues, row_number, "favorite_color", format!("unexpected color shape `{value}`"));
}

fn validate_total(
    issues: &mut Vec<ReviewIssue>,
    row_number: usize,
    index: &HashMap<String, usize>,
    record: &StringRecord,
) {
    let (Some(quantity), Some(price), Some(total)) =
        (field(index, record, "quantity"), field(index, record, "price"), field(index, record, "total"))
    else {
        return;
    };

    let quantity = match quantity.parse::<f64>() {
        Ok(value) => value,
        Err(error) => {
            push_issue(issues, row_number, "quantity", format!("failed to parse quantity: {error}"));
            return;
        }
    };
    let price = match price.parse::<f64>() {
        Ok(value) => value,
        Err(error) => {
            push_issue(issues, row_number, "price", format!("failed to parse price: {error}"));
            return;
        }
    };
    let total = match total.parse::<f64>() {
        Ok(value) => value,
        Err(error) => {
            push_issue(issues, row_number, "total", format!("failed to parse total: {error}"));
            return;
        }
    };

    let expected_total = round_to_cents(quantity * price);
    if (total - expected_total).abs() > 0.000_001 {
        push_issue(
            issues,
            row_number,
            "total",
            format!("displayed total {total:.2} does not match quantity * displayed price {expected_total:.2}"),
        );
    }
}

fn is_iso_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('-').collect();
    parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts.iter().all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_short_slash_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('/').collect();
    parts.len() == 3
        && parts[0].len() == 2
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts.iter().all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_dot_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('.').collect();
    parts.len() == 3
        && parts[0].len() == 2
        && parts[1].len() == 2
        && parts[2].len() == 4
        && parts.iter().all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_year_slash_date(value: &str) -> bool {
    let parts: Vec<_> = value.split('/').collect();
    parts.len() == 3
        && parts[0].len() == 4
        && parts[1].len() == 2
        && parts[2].len() == 2
        && parts.iter().all(|part| part.chars().all(|ch| ch.is_ascii_digit()))
}

fn is_day_month_abbrev_date(value: &str) -> bool {
    let parts: Vec<_> = value.split(' ').collect();
    parts.len() == 3
        && parts[0].len() == 2
        && parts[0].chars().all(|ch| ch.is_ascii_digit())
        && matches!(
            parts[1],
            "Jan" | "Feb" | "Mar" | "Apr" | "May" | "Jun" | "Jul" | "Aug" | "Sep" | "Oct" | "Nov" | "Dec"
        )
        && parts[2].len() == 4
        && parts[2].chars().all(|ch| ch.is_ascii_digit())
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|ch| ch.is_ascii_hexdigit())
}

fn is_rgb_color(value: &str) -> bool {
    if !value.starts_with("rgb(") || !value.ends_with(')') {
        return false;
    }

    let body = &value[4..value.len() - 1];
    let parts: Vec<_> = body.split(';').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| part.parse::<u16>().is_ok_and(|number| number <= 255))
}

fn is_hsl_color(value: &str) -> bool {
    if !value.starts_with("hsl(") || !value.ends_with(')') {
        return false;
    }

    let body = &value[4..value.len() - 1];
    let parts: Vec<_> = body.split(';').collect();
    if parts.len() != 3 {
        return false;
    }

    let hue_ok = parts[0].parse::<u16>().is_ok_and(|number| number <= 360);
    let sat_ok = parts[1]
        .strip_suffix('%')
        .and_then(|value| value.parse::<u16>().ok())
        .is_some_and(|number| number <= 100);
    let light_ok = parts[2]
        .strip_suffix('%')
        .and_then(|value| value.parse::<u16>().ok())
        .is_some_and(|number| number <= 100);

    hue_ok && sat_ok && light_ok
}

fn round_to_cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

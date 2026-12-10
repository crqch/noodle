use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CivilDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CivilDate {
    pub fn today_utc() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        Self::from_unix_secs(secs)
    }

    pub fn from_unix_secs(secs: i64) -> Self {
        let days = secs.div_euclid(SECONDS_PER_DAY);
        civil_from_days(days)
    }

    pub fn to_days(self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AcademicYear {
    /// Starting calendar year of the academic year (e.g. `2025` for `2025/2026`).
    pub start_year: i32,
}

impl AcademicYear {
    pub fn from_date(date: CivilDate) -> Self {
        // Academic year starts in September/October (month >= 9).
        let start_year = if date.month >= 9 {
            date.year
        } else {
            date.year - 1
        };
        Self { start_year }
    }

    pub fn label(self) -> String {
        format!("{}/{}", self.start_year, self.start_year + 1)
    }
}

/// Determines the academic year for a course by first parsing its name/shortname
/// (supporting `2025/2026`, `2025/26`, `(25/26)`, `2026`, plus semester hints like
/// `letni`/`zimowy`/`L`/`Z`) and falling back to Moodle's internal `startdate` metadata.
pub fn detect_course_year(
    fullname: &str,
    shortname: &str,
    startdate: Option<i64>,
    today: CivilDate,
) -> Option<AcademicYear> {
    let combined = format!("{fullname} {shortname}");
    if let Some(year) = parse_academic_year_from_text(&combined, startdate, today) {
        return Some(year);
    }
    startdate
        .filter(|ts| *ts > 0)
        .map(|ts| AcademicYear::from_date(CivilDate::from_unix_secs(ts)))
}

fn parse_academic_year_from_text(
    text: &str,
    startdate: Option<i64>,
    today: CivilDate,
) -> Option<AcademicYear> {
    // 1. Explicit slash/hyphen academic year ranges:
    //    `2025/2026`, `2025/26`, `(25/26)`, `2025-2026`, `2025-26`
    for token in text.split(|ch: char| {
        ch.is_whitespace() || matches!(ch, '(' | ')' | '[' | ']' | ',' | ';' | ':')
    }) {
        if let Some(ay) = parse_year_pair_token(token) {
            return Some(ay);
        }
    }

    // 2. Single 4-digit year token (e.g. `2026`, `AiSD-2026`, `2026L`, `2026Z`)
    let lower = text.to_lowercase();
    let is_summer = lower.contains("letni")
        || lower.contains("spring")
        || lower.contains("summer")
        || has_semester_suffix(&lower, 'l');
    let is_winter = lower.contains("zimow")
        || lower.contains("winter")
        || lower.contains("autumn")
        || lower.contains("fall")
        || has_semester_suffix(&lower, 'z');

    if let Some(year) = extract_single_four_digit_year(text) {
        if is_summer {
            return Some(AcademicYear {
                start_year: year - 1,
            });
        }
        if is_winter {
            return Some(AcademicYear { start_year: year });
        }
        // Use Moodle's internal `startdate` to disambiguate single-year courses if it matches.
        if let Some(ts) = startdate.filter(|t| *t > 0) {
            let sd = CivilDate::from_unix_secs(ts);
            if sd.year == year {
                return Some(AcademicYear::from_date(sd));
            }
        }
        // Otherwise align with current academic year if `year` matches either boundary.
        let current = AcademicYear::from_date(today);
        if year == current.start_year {
            return Some(current);
        }
        if year == current.start_year + 1 && today.month <= 8 {
            return Some(current);
        }
        return Some(AcademicYear { start_year: year });
    }

    None
}

fn parse_year_pair_token(token: &str) -> Option<AcademicYear> {
    let trimmed = token.trim_matches(|ch: char| !ch.is_ascii_digit());
    let sep = if trimmed.contains('/') {
        '/'
    } else if trimmed.contains('-') {
        '-'
    } else {
        return None;
    };
    let mut parts = trimmed.split(sep);
    let first = parts.next()?;
    let second = parts.next()?;
    if parts.next().is_some() {
        return None;
    }

    match (first.len(), second.len()) {
        // 2025/2026
        (4, 4) => {
            let y1: i32 = first.parse().ok()?;
            let y2: i32 = second.parse().ok()?;
            if (2000..=2099).contains(&y1) && y2 == y1 + 1 {
                Some(AcademicYear { start_year: y1 })
            } else {
                None
            }
        }
        // 2025/26
        (4, 2) => {
            let y1: i32 = first.parse().ok()?;
            let y2: i32 = second.parse().ok()?;
            if (2000..=2099).contains(&y1) && y2 == (y1 + 1) % 100 {
                Some(AcademicYear { start_year: y1 })
            } else {
                None
            }
        }
        // 25/26
        (2, 2) => {
            let y1: i32 = first.parse().ok()?;
            let y2: i32 = second.parse().ok()?;
            if (10..=99).contains(&y1) && y2 == (y1 + 1) % 100 {
                Some(AcademicYear {
                    start_year: 2000 + y1,
                })
            } else {
                None
            }
        }
        _ => None,
    }
}

fn extract_single_four_digit_year(text: &str) -> Option<i32> {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let slice = &bytes[i..i + 4];
        if slice.iter().all(u8::is_ascii_digit) {
            let before_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
            let after_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_digit();
            if before_ok
                && after_ok
                && let Ok(s) = std::str::from_utf8(slice)
                && let Ok(year) = s.parse::<i32>()
                && (2005..=2099).contains(&year)
            {
                return Some(year);
            }
        }
        i += 1;
    }
    None
}

fn has_semester_suffix(lower: &str, suffix: char) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if bytes[i..i + 4].iter().all(u8::is_ascii_digit) && bytes[i + 4] == suffix as u8 {
            let after_ok = i + 5 == bytes.len() || !bytes[i + 5].is_ascii_alphabetic();
            if after_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

pub fn format_unix_datetime(secs: i64) -> String {
    if secs <= 0 {
        return "—".to_owned();
    }
    let date = CivilDate::from_unix_secs(secs);
    let rem = secs.rem_euclid(SECONDS_PER_DAY);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02} UTC",
        date.year, date.month, date.day, hour, minute
    )
}

pub fn format_unix_date(secs: i64) -> String {
    if secs <= 0 {
        return "—".to_owned();
    }
    let date = CivilDate::from_unix_secs(secs);
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

pub fn format_relative_due(due_secs: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    format_relative_delta(due_secs - now)
}

fn format_relative_delta(delta: i64) -> String {
    let abs = delta.unsigned_abs();
    let days = abs / 86_400;
    let hours = (abs % 86_400) / 3600;
    let mins = (abs % 3600) / 60;
    let span = if days > 0 {
        if hours > 0 {
            format!("{days}d {hours}h")
        } else {
            format!("{days}d")
        }
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    };
    if delta >= 0 {
        format!("in {span}")
    } else {
        format!("{span} ago")
    }
}

/// Returns true if a section corresponds to the current week, either via Moodle's
/// weekly course format (`course_format == Some("weeks")` + `course_startdate`) or
/// by parsing a date / date range from the section's title.
pub fn is_current_week_section(
    course_format: Option<&str>,
    course_startdate: Option<i64>,
    section_num: u32,
    section_name: &str,
    today: CivilDate,
) -> bool {
    if course_format == Some("weeks")
        && section_num >= 1
        && let Some(start_ts) = course_startdate
        && start_ts > 0
    {
        let start_day = CivilDate::from_unix_secs(start_ts).to_days();
        let week_start = start_day + i64::from(section_num - 1) * 7;
        let week_end = week_start + 6;
        let today_day = today.to_days();
        if today_day >= week_start && today_day <= week_end {
            return true;
        }
    }

    if let Some((start_day, end_day)) = parse_section_date_range(section_name, today) {
        let today_day = today.to_days();
        return today_day >= start_day && today_day <= end_day;
    }

    false
}

/// Attempts to parse a date or date range from a Moodle section name.
/// Supports:
/// - ISO dates: `2026-12-07`, `2026-12-07 - 2026-12-13`
/// - Dotted dates: `7.12`, `07.12 - 13.12`, `07.12.2026 - 13.12.2026`
/// - English or Polish month names: `7 December - 13 December`, `7 grudnia - 13 grudnia`,
///   `30 Nov - 6 Dec`, `7 gru - 13 gru`
pub fn parse_section_date_range(name: &str, today: CivilDate) -> Option<(i64, i64)> {
    let dates = extract_dates(name, today.year);
    match dates.as_slice() {
        [] => None,
        [single] => {
            let start = single.to_days();
            // A single dated section represents that 7-day week starting on `single`.
            Some((start, start + 6))
        }
        [first, second, ..] => {
            let mut start = *first;
            let mut end = *second;
            // Handle year wraparound like "29 December - 4 January" when year was inferred.
            if end.to_days() < start.to_days() {
                if today.month == 1 && start.month == 12 {
                    start.year -= 1;
                } else {
                    end.year += 1;
                }
            }
            Some((start.to_days(), end.to_days()))
        }
    }
}

fn extract_dates(text: &str, default_year: i32) -> Vec<CivilDate> {
    let mut found = Vec::new();
    let tokens: Vec<&str> = text
        .split(|ch: char| {
            ch.is_whitespace() || matches!(ch, ',' | ';' | '(' | ')' | '[' | ']' | '–' | '—')
        })
        .filter(|t| !t.is_empty())
        .collect();

    let mut i = 0;
    while i < tokens.len() {
        let token = tokens[i];

        // 1. ISO date: YYYY-MM-DD
        if let Some(date) = parse_iso_date(token) {
            found.push(date);
            i += 1;
            continue;
        }

        // 2. Numeric dotted/slashed date: DD.MM.YYYY, DD.MM, DD/MM/YYYY, DD/MM
        // Also handle compact range without spaces like "07.12-13.12"
        if token.contains('-') && !token.starts_with('-') {
            let parts: Vec<&str> = token.split('-').filter(|p| !p.is_empty()).collect();
            if parts.len() == 2
                && let (Some(a), Some(b)) = (
                    parse_numeric_date(parts[0], default_year),
                    parse_numeric_date(parts[1], default_year),
                )
            {
                found.push(a);
                found.push(b);
                i += 1;
                continue;
            }
        }

        if let Some(date) = parse_numeric_date(token, default_year) {
            found.push(date);
            i += 1;
            continue;
        }

        // 3. Day + Month (+ optional Year), e.g. "7 grudnia" or "7 December 2026"
        if let Some(day) = parse_day(token)
            && i + 1 < tokens.len()
            && let Some(month) = parse_month_name(tokens[i + 1])
        {
            let (year, advance) = if i + 2 < tokens.len() {
                if let Some(y) = parse_year(tokens[i + 2]) {
                    (y, 3)
                } else {
                    (default_year, 2)
                }
            } else {
                (default_year, 2)
            };
            if is_valid_date(year, month, day) {
                found.push(CivilDate { year, month, day });
                i += advance;
                continue;
            }
        }

        // 4. Month + Day (+ optional Year), e.g. "Dec 7" or "December 7 2026"
        if let Some(month) = parse_month_name(token)
            && i + 1 < tokens.len()
            && let Some(day) = parse_day(tokens[i + 1])
        {
            let (year, advance) = if i + 2 < tokens.len() {
                if let Some(y) = parse_year(tokens[i + 2]) {
                    (y, 3)
                } else {
                    (default_year, 2)
                }
            } else {
                (default_year, 2)
            };
            if is_valid_date(year, month, day) {
                found.push(CivilDate { year, month, day });
                i += advance;
                continue;
            }
        }

        i += 1;
    }

    found
}

fn parse_iso_date(token: &str) -> Option<CivilDate> {
    let trimmed = token.trim_end_matches('.');
    let mut parts = trimmed.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u8 = parts.next()?.parse().ok()?;
    let day: u8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1970..=2100).contains(&year) || !is_valid_date(year, month, day)
    {
        return None;
    }
    Some(CivilDate { year, month, day })
}

fn parse_numeric_date(token: &str, default_year: i32) -> Option<CivilDate> {
    let trimmed = token.trim_end_matches('.');
    let sep = if trimmed.contains('.') {
        '.'
    } else if trimmed.contains('/') {
        '/'
    } else {
        return None;
    };
    let parts: Vec<&str> = trimmed.split(sep).collect();
    match parts.as_slice() {
        [d, m] => {
            let day: u8 = d.parse().ok()?;
            let month: u8 = m.parse().ok()?;
            is_valid_date(default_year, month, day).then_some(CivilDate {
                year: default_year,
                month,
                day,
            })
        }
        [d, m, y] => {
            let day: u8 = d.parse().ok()?;
            let month: u8 = m.parse().ok()?;
            let year = parse_year(y)?;
            is_valid_date(year, month, day).then_some(CivilDate { year, month, day })
        }
        _ => None,
    }
}

fn parse_day(token: &str) -> Option<u8> {
    let cleaned = token.trim_end_matches('.');
    let day: u8 = cleaned.parse().ok()?;
    (1..=31).contains(&day).then_some(day)
}

fn parse_year(token: &str) -> Option<i32> {
    let cleaned = token.trim_end_matches('.');
    if cleaned.len() != 4 {
        return None;
    }
    let year: i32 = cleaned.parse().ok()?;
    (1970..=2100).contains(&year).then_some(year)
}

fn parse_month_name(token: &str) -> Option<u8> {
    let lower = token.trim_end_matches('.').to_lowercase();
    match lower.as_str() {
        "jan" | "january" | "sty" | "styczeń" | "styczen" | "stycznia" => Some(1),
        "feb" | "february" | "lut" | "luty" | "lutego" => Some(2),
        "mar" | "march" | "marzec" | "marca" => Some(3),
        "apr" | "april" | "kwi" | "kwiecień" | "kwiecien" | "kwietnia" => Some(4),
        "may" | "maj" | "maja" => Some(5),
        "jun" | "june" | "cze" | "czerwiec" | "czerwca" => Some(6),
        "jul" | "july" | "lip" | "lipiec" | "lipca" => Some(7),
        "aug" | "august" | "sie" | "sierpień" | "sierpien" | "sierpnia" => Some(8),
        "sep" | "sept" | "september" | "wrz" | "wrzesień" | "wrzesien" | "września"
        | "wrzesnia" => Some(9),
        "oct" | "october" | "paź" | "paz" | "październik" | "pazdziernik" | "października"
        | "pazdziernika" => Some(10),
        "nov" | "november" | "lis" | "listopad" | "listopada" => Some(11),
        "dec" | "december" | "gru" | "grudzień" | "grudzien" | "grudnia" => Some(12),
        _ => None,
    }
}

fn is_valid_date(year: i32, month: u8, day: u8) -> bool {
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if leap { 29 } else { 28 }
        }
        _ => return false,
    };
    day <= max_day
}

/// Howard Hinnant's algorithm: days since 1970-01-01 to civil date.
fn civil_from_days(z: i64) -> CivilDate {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)) as i32;
    CivilDate {
        year,
        month: m as u8,
        day: d as u8,
    }
}

/// Howard Hinnant's algorithm: civil date to days since 1970-01-01.
fn days_from_civil(year: i32, month: u8, day: u8) -> i64 {
    let y = i64::from(year) - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_date_roundtrip() {
        let date = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        };
        assert_eq!(civil_from_days(date.to_days()), date);
    }

    #[test]
    fn detects_polish_and_english_date_ranges() {
        let today = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        };
        assert!(is_current_week_section(
            None,
            None,
            1,
            "7 grudnia - 13 grudnia",
            today
        ));
        assert!(is_current_week_section(
            None,
            None,
            1,
            "7 December - 13 December",
            today
        ));
        assert!(!is_current_week_section(
            None,
            None,
            1,
            "30 listopada - 6 grudnia",
            today
        ));
    }

    #[test]
    fn detects_numeric_and_iso_dates() {
        let today = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        };
        assert!(is_current_week_section(
            None,
            None,
            2,
            "Wykład 9 (07.12 - 13.12)",
            today
        ));
        assert!(is_current_week_section(
            None,
            None,
            2,
            "Week 10 — 2026-12-07",
            today
        ));
        assert!(!is_current_week_section(
            None,
            None,
            2,
            "Week 1 — 2026-10-05",
            today
        ));
    }

    #[test]
    fn detects_moodle_weekly_course_format() {
        let start = CivilDate {
            year: 2026,
            month: 12,
            day: 7,
        };
        let start_ts = start.to_days() * SECONDS_PER_DAY;
        let today = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        };
        assert!(is_current_week_section(
            Some("weeks"),
            Some(start_ts),
            1,
            "Week 1",
            today
        ));
        assert!(!is_current_week_section(
            Some("weeks"),
            Some(start_ts),
            2,
            "Week 2",
            today
        ));
    }

    #[test]
    fn formats_unix_dates_and_relative_deltas() {
        let ts = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        }
        .to_days()
            * SECONDS_PER_DAY
            + 14 * 3600
            + 30 * 60;
        assert_eq!(format_unix_date(ts), "2026-12-10");
        assert_eq!(format_unix_datetime(ts), "2026-12-10 14:30 UTC");
        assert_eq!(format_relative_delta(3 * 86_400 + 2 * 3600), "in 3d 2h");
        assert_eq!(format_relative_delta(-3600 - 15 * 60), "1h 15m ago");
    }

    #[test]
    fn detects_course_academic_years_from_name_patterns_and_metadata() {
        let today = CivilDate {
            year: 2026,
            month: 12,
            day: 10,
        };
        assert_eq!(
            detect_course_year("Algorytmy 2025/2026", "AiSD", None, today),
            Some(AcademicYear { start_year: 2025 })
        );
        assert_eq!(
            detect_course_year("Systemy Operacyjne 2025/26", "SO", None, today),
            Some(AcademicYear { start_year: 2025 })
        );
        assert_eq!(
            detect_course_year("Programowanie Funkcyjne (25/26)", "PF", None, today),
            Some(AcademicYear { start_year: 2025 })
        );
        assert_eq!(
            detect_course_year("Sieci Komputerowe", "SK-2026", None, today),
            Some(AcademicYear { start_year: 2026 })
        );
        assert_eq!(
            detect_course_year("Bazy Danych 2026 letni", "BD", None, today),
            Some(AcademicYear { start_year: 2025 })
        );
        // Fallback to Moodle startdate metadata (Oct 2024 -> 2024/2025)
        let oct_2024 = CivilDate {
            year: 2024,
            month: 10,
            day: 1,
        }
        .to_days()
            * SECONDS_PER_DAY;
        assert_eq!(
            detect_course_year("Discrete Mathematics", "MD", Some(oct_2024), today),
            Some(AcademicYear { start_year: 2024 })
        );
    }
}

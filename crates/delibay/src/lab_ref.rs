use chrono::{NaiveDate, NaiveDateTime, Timelike};
use dy::{
    FromDYBlock, ParseResult,
    error::{ParseError, ParseErrorType},
    location::{Position, Range},
    parse_with_spec,
    parser::Block,
    spec::{DYSpec, KeySpec, ValidDYSpec, ValueType},
};
use serde::Serialize;

#[derive(Serialize, Default, Debug, PartialEq)]
pub struct DYLabRef {
    pub folder: String,
    /// The string is a valid date
    pub deadline: Option<chrono::NaiveDateTime>,
}
const DEADLINE_KEYSPEC: &KeySpec = &KeySpec {
    id: "deadline",
    desc: "The date of the last day to submit this lab, in local time and format YYYY-MM-DD.",
    subkeys: &[],
    vt: ValueType::SingleLine,
    once: true,
    required: false,
};
const LAB_KEYSPEC: &KeySpec = &KeySpec {
    id: "lab",
    desc: "A reference to a lab, short for laboratory, also called practical work, references a concrete lab. The value is the relative path to the folder containing the lab.dy.",
    subkeys: &[DEADLINE_KEYSPEC],
    vt: ValueType::SingleLine,
    once: false,
    required: true,
};
pub const LABS_SPEC: &DYSpec = &[LAB_KEYSPEC];

impl<'a> FromDYBlock<'a> for DYLabRef {
    fn from_block_with_validation(block: &Block<'a>) -> (Vec<ParseError>, Self) {
        let mut errors = Vec::new();
        let mut lab_ref = Self::default();

        lab_ref.folder = block
            .text
            .first()
            .map(ToString::to_string)
            .unwrap_or_default();

        for subblock in block.subblocks.iter() {
            let id = subblock.key.id;
            if id == DEADLINE_KEYSPEC.id {
                let raw_date = subblock
                    .text
                    .first()
                    .map(ToString::to_string)
                    .unwrap_or_default();

                match parse_date(&raw_date) {
                    Ok(date) => {
                        lab_ref.deadline = Some(date);
                    }
                    Err(err) => {
                        errors.push(ParseError {
                            range: Range {
                                start: Position {
                                    line: subblock.range.start.line,
                                    // Skip the key in the error range
                                    character: subblock.range.start.character
                                        + subblock.key.id.len() as u32
                                        + 1,
                                },
                                end: subblock.range.end,
                            },
                            error: ParseErrorType::ValidationError(err),
                        });
                    }
                }
            }
        }
        (errors, lab_ref)
    }
}

pub fn parse_labs(some_file: &Option<String>, content: &str) -> ParseResult<DYLabRef> {
    parse_with_spec(
        &ValidDYSpec::new(LABS_SPEC).expect("LABS_SPEC is invalid !"),
        some_file,
        content,
    )
}

const DATE_FORMAT_FULL: &str = "%Y-%m-%d %H:%M";
const DATE_FORMAT_SHORT: &str = "%Y-%m-%d";

pub fn parse_date(raw_date: &str) -> Result<NaiveDateTime, String> {
    let raw_date = raw_date.trim();
    // We have to separate parsing when time is also provided.
    // Otherwise the ParseResult give us "not long enough" and doesn't seem to have a way to setup default 23:59 before parsing.
    if raw_date.contains(" ") {
        NaiveDateTime::parse_from_str(&raw_date, DATE_FORMAT_FULL)
            .map_err(|e| format!("Failed to parse date with time: {e}. Expected either format: {DATE_FORMAT_SHORT} or {DATE_FORMAT_FULL}"))
    } else {
        match NaiveDate::parse_from_str(&raw_date, "%Y-%m-%d") {
            Ok(date) => Ok(NaiveDateTime::from(date)
                .with_hour(23)
                .expect("23 hours must be a valid time")
                .with_minute(59)
                .expect("59 minutes must be a valid time")),
            Err(e) => Err(format!(
                "Failed to parse date with time: {e}. Expected either format: {DATE_FORMAT_SHORT} or {DATE_FORMAT_FULL}"
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use dy::{
        ParseResult,
        error::{
            ParseError,
            ParseErrorType::{DuplicatedKey, MissingRequiredValue, ValidationError},
        },
        range_on_line_part,
    };

    use crate::{
        LABS_FILE,
        lab::{DYLabRef, parse_date, parse_labs},
    };

    use pretty_assertions::assert_eq;

    #[test]
    fn test_dates_are_validated() {
        assert_eq!(
            parse_date("2026-12-07"),
            Ok(NaiveDate::from_ymd_opt(2026, 12, 07)
                .unwrap()
                .and_hms_opt(23, 59, 0)
                .unwrap())
        );
        assert_eq!(
            parse_date("  2026-12-07 "),
            Ok(NaiveDate::from_ymd_opt(2026, 12, 07)
                .unwrap()
                .and_hms_opt(23, 59, 0)
                .unwrap())
        );
        assert_eq!(
            parse_date("2026-12-07 19:32"),
            Ok(NaiveDate::from_ymd_opt(2026, 12, 07)
                .unwrap()
                .and_hms_opt(19, 32, 0)
                .unwrap())
        );
        assert_eq!(
            parse_date("2022-03-30 00:09"),
            Ok(NaiveDate::from_ymd_opt(2022, 3, 30)
                .unwrap()
                .and_hms_opt(0, 9, 0)
                .unwrap())
        );
    }

    #[test]
    fn test_can_parse_simple_skills() {
        let text = "
// List of labs with deadlines
lab lab1-fictive
lab lab2-fictive
deadline 2026-12-06
lab lab3-fictive
deadline 2026-12-09
lab subfolder/very/deep/lab4-fictive
deadline 2027-02-12 17:00
";
        let some_file = &Some(LABS_FILE.to_string());
        assert_eq!(
            parse_labs(some_file, text),
            ParseResult {
                some_file_path: some_file.clone(),
                some_file_content: None,
                items: vec![
                    DYLabRef {
                        folder: "lab1-fictive".into(),
                        deadline: None,
                    },
                    DYLabRef {
                        folder: "lab2-fictive".into(),
                        deadline: Some(
                            NaiveDate::from_ymd_opt(2026, 12, 6)
                                .unwrap()
                                .and_hms_opt(23, 59, 0)
                                .unwrap()
                        )
                    },
                    DYLabRef {
                        folder: "lab3-fictive".into(),
                        deadline: Some(
                            NaiveDate::from_ymd_opt(2026, 12, 9)
                                .unwrap()
                                .and_hms_opt(23, 59, 0)
                                .unwrap()
                        )
                    },
                    DYLabRef {
                        folder: "subfolder/very/deep/lab4-fictive".into(),
                        deadline: Some(
                            NaiveDate::from_ymd_opt(2027, 2, 12)
                                .unwrap()
                                .and_hms_opt(17, 0, 0)
                                .unwrap()
                        )
                    },
                ],
                errors: vec![]
            }
        )
    }

    #[test]
    fn test_can_detect_issues() {
        let text = "
// No lab folder
lab
lab lab2-fictive
// Invalid date
deadline tomorrow
// Impossible date value
lab lab3-fictive
deadline 2026-12-45
// Incomplete date format
lab lab4-fictive
deadline 2026-12-45 19

// Multiple deadlines
lab lab5-fictive
deadline 2026-12-07
deadline 2026-12-09
";
        let some_file = &Some(LABS_FILE.to_string());
        assert_eq!(
            parse_labs(some_file, text),
            ParseResult {
                some_file_path: some_file.clone(),
                some_file_content: Some(text.to_string()),
                items: vec![
                    DYLabRef {
                        folder: "".into(),
                        deadline: None,
                    },
                    DYLabRef {
                        folder: "lab2-fictive".into(),
                        deadline: None,
                    },
                    DYLabRef {
                        folder: "lab3-fictive".into(),
                        deadline: None,
                    },
                    DYLabRef {
                        folder: "lab4-fictive".into(),
                        deadline: None,
                    },
                    DYLabRef {
                        folder: "lab5-fictive".into(),
                        deadline: Some(
                            NaiveDate::from_ymd_opt(2026, 12, 7) // first date parsed
                                .unwrap()
                                .and_hms_opt(23, 59, 0)
                                .unwrap()
                        )
                    },
                ],
                errors: vec![
                    ParseError {
                        range: range_on_line_part(2, 3, 3),
                        error: MissingRequiredValue("lab".into()),
                    },
                    ParseError {
                        range: range_on_line_part(5, 9, 17),
                        error: ValidationError(
                            "Failed to parse date with time: input contains invalid characters. Expected either format: %Y-%m-%d or %Y-%m-%d %H:%M".into()
                        ),
                    },
                    ParseError {
                        range: range_on_line_part(8, 9, 19),
                        error: ValidationError(
                            "Failed to parse date with time: input is out of range. Expected either format: %Y-%m-%d or %Y-%m-%d %H:%M".into()
                        ),
                    },
                    ParseError {
                        range: range_on_line_part(11, 9, 22),
                        error: ValidationError(
                            "Failed to parse date with time: input is out of range. Expected either format: %Y-%m-%d or %Y-%m-%d %H:%M".into()
                        ),
                    },
                    ParseError {
                        range: range_on_line_part(16, 0, 8),
                        error: DuplicatedKey("deadline".into(), 1)
                    },
                ],
            }
        )
    }
}

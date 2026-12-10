use dy::FILE_EXTENSION;
use std::path::PathBuf;

use dy::{
    FromDYBlock, ParseResult,
    error::{ParseError, ParseErrorType},
    parse_with_spec,
    parser::Block,
    spec::{DYSpec, KeySpec, ValidDYSpec, ValueType},
};
use serde::Serialize;

#[derive(Serialize, Default, Debug, Eq, PartialEq, Clone)]
#[typeshare::typeshare]
pub struct DYLab {
    pub title: String,
    pub steps: Vec<DYStep>,
}
#[derive(Serialize, Default, Debug, Eq, PartialEq, Clone)]
#[typeshare::typeshare]
pub struct DYStep {
    /// Path to the Markdown file, relative to current file
    pub path: PathBuf,
    pub exos: Vec<DYExoRef>,
}
#[derive(Serialize, Default, Debug, Eq, PartialEq, Clone)]
#[typeshare::typeshare]
pub struct DYExoRef {
    /// Path to the DY file, relative to current file
    pub path: PathBuf,
}

pub const DOC_FILE_EXTENSION: &str = "md";
const INVALID_PATH_TO_STEP_FILE: &str =
    "Path to step instruction must be a Markdown file ending in .md";
const REQUIRED_PATH_FOR_EXO: &str = "Missing path to an exo file ending in .dy";

const EXOREF_KEYSPEC: &KeySpec = &KeySpec {
    id: "exo",
    desc: "A reference to an exercise file in .dy format",
    subkeys: &[],
    vt: ValueType::SingleLine,
    once: false,
    required: false,
};

const STEP_KEYSPEC: &KeySpec = &KeySpec {
    id: "step",
    desc: "A step is one part of a lab and contains instructions in a Markdown file. A step can be only theory, or contain one or more exercises.",
    subkeys: &[EXOREF_KEYSPEC],
    vt: ValueType::SingleLine,
    once: false,
    required: true,
};
const LAB_KEYSPEC: &KeySpec = &KeySpec {
    id: "lab",
    desc: "A lab, short for laboratory, also called practical work. The value is the title of the lab.",
    subkeys: &[STEP_KEYSPEC],
    vt: ValueType::SingleLine,
    once: true,
    required: true,
};
pub const LAB_SPEC: &DYSpec = &[LAB_KEYSPEC];

impl<'a> FromDYBlock<'a> for DYLab {
    fn from_block_with_validation(block: &Block<'a>) -> (Vec<ParseError>, Self) {
        let mut errors = Vec::new();
        let mut lab = Self::default();
        lab.title = block.get_joined_text();

        for subblock in block.subblocks.iter() {
            if subblock.key.id == STEP_KEYSPEC.id {
                let mut new_step = DYStep::default();
                let step_path = subblock.get_joined_text();
                let mut step_is_valid = !step_path.is_empty();
                if !step_path.is_empty() // Do not generate an extra error
                    && !step_path.ends_with(&format!(".{DOC_FILE_EXTENSION}"))
                {
                    errors.push(ParseError {
                        range: subblock.range.exclude_prefix(subblock.key.id),
                        error: ParseErrorType::ValidationError(
                            INVALID_PATH_TO_STEP_FILE.to_string(),
                        ),
                    });
                    step_is_valid = false;
                } else {
                    new_step.path = PathBuf::from(step_path);
                }

                // Look for blocks under the step block
                for step_subblock in subblock.subblocks.iter() {
                    if step_subblock.key.id == EXOREF_KEYSPEC.id {
                        let exo_path = step_subblock.get_joined_text();
                        if exo_path.is_empty() {
                            errors.push(ParseError {
                                range: step_subblock
                                    .range
                                    .empty_range_after_prefix(step_subblock.key.id),
                                error: ParseErrorType::ValidationError(
                                    REQUIRED_PATH_FOR_EXO.to_string(),
                                ),
                            });
                        } else if !exo_path.ends_with(&format!(".{FILE_EXTENSION}")) {
                            errors.push(ParseError {
                                range: step_subblock.range.exclude_prefix(step_subblock.key.id),
                                error: ParseErrorType::ValidationError(
                                    REQUIRED_PATH_FOR_EXO.to_string(),
                                ),
                            });
                        } else {
                            new_step.exos.push(DYExoRef {
                                path: PathBuf::from(exo_path),
                            });
                        }
                    }
                }

                if step_is_valid {
                    lab.steps.push(new_step);
                }
            }
        }
        (errors, lab)
    }
}

pub fn parse_lab(some_file: &Option<String>, content: &str) -> ParseResult<DYLab> {
    parse_with_spec(
        &ValidDYSpec::new(LAB_SPEC).expect("LAB_SPEC is invalid !"),
        some_file,
        content,
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use dy::{
        ParseResult,
        error::{
            ParseError,
            ParseErrorType::{InvalidMultilineContent, MissingRequiredValue, ValidationError},
        },
        range_on_line_part,
    };

    use pretty_assertions::assert_eq;

    use crate::{
        LAB_FILE,
        lab::{
            DYExoRef, DYLab, DYStep, INVALID_PATH_TO_STEP_FILE, REQUIRED_PATH_FOR_EXO, parse_lab,
        },
    };

    #[test]
    fn test_can_parse_simple_lab() {
        let text = "
lab Mega Battleship
step data-structures.md
step show-grid.md
exo grid/empty-grid.dy
exo grid/filled-grid.dy
step user-inputs.md
exo user-inputs.dy
step game.md
exo game.dy
";
        let some_file = &Some(LAB_FILE.to_string());
        assert_eq!(
            parse_lab(some_file, text),
            ParseResult {
                some_file_path: some_file.clone(),
                some_file_content: None,
                items: vec![DYLab {
                    title: "Mega Battleship".into(),
                    steps: vec![
                        DYStep {
                            path: PathBuf::from("data-structures.md"),
                            exos: vec![]
                        },
                        DYStep {
                            path: PathBuf::from("show-grid.md"),
                            exos: vec![
                                DYExoRef {
                                    path: PathBuf::from("grid/empty-grid.dy")
                                },
                                DYExoRef {
                                    path: PathBuf::from("grid/filled-grid.dy")
                                }
                            ]
                        },
                        DYStep {
                            path: PathBuf::from("user-inputs.md"),
                            exos: vec![DYExoRef {
                                path: PathBuf::from("user-inputs.dy")
                            },]
                        },
                        DYStep {
                            path: PathBuf::from("game.md"),
                            exos: vec![DYExoRef {
                                path: PathBuf::from("game.dy")
                            },]
                        }
                    ]
                },],
                errors: vec![]
            },
        )
    }

    #[test]
    fn test_can_detect_issues_in_lab() {
        let text = "
lab Super lab !
// multiline not possible
This is pretty easy
// Invalid format
step test.html
// Empty step path
step
// Not a .md path
step Cool
// No path provided
exo 
// Path must end with .dy
exo yep.md
";
        let some_file = &Some(LAB_FILE.to_string());
        assert_eq!(
            parse_lab(some_file, text),
            ParseResult {
                some_file_path: some_file.clone(),
                some_file_content: Some(text.to_string()),
                items: vec![DYLab {
                    title: "Super lab !".into(),
                    steps: vec![]
                }],
                errors: vec![
                    ParseError {
                        range: range_on_line_part(3, 0, 19),
                        error: InvalidMultilineContent("lab".into()),
                    },
                    ParseError {
                        range: range_on_line_part(5, 5, 14),
                        error: ValidationError(INVALID_PATH_TO_STEP_FILE.into()),
                    },
                    ParseError {
                        range: range_on_line_part(7, 4, 4),
                        error: MissingRequiredValue("step".into()),
                    },
                    ParseError {
                        range: range_on_line_part(9, 5, 9),
                        error: ValidationError(INVALID_PATH_TO_STEP_FILE.into()),
                    },
                    ParseError {
                        range: range_on_line_part(11, 3, 3),
                        error: ValidationError(REQUIRED_PATH_FOR_EXO.into()),
                    },
                    ParseError {
                        range: range_on_line_part(13, 4, 10),
                        error: ValidationError(REQUIRED_PATH_FOR_EXO.into()),
                    },
                ],
            },
        )
    }
}

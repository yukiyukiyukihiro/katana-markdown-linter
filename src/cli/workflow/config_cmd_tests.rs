use super::*;
use std::io::{BufWriter, Cursor};

#[test]
fn prompt_accepts_empty_yes_and_rejects_other_answers() {
    for answer in ["\n", "Y\n", "yes\n"] {
        assert!(prompt_unsafe_confirmation(&mut Cursor::new(answer), &mut Vec::new()).unwrap());
    }
    assert!(!prompt_unsafe_confirmation(&mut Cursor::new(""), &mut Vec::new()).unwrap());
    assert!(!prompt_unsafe_confirmation(&mut Cursor::new("no\n"), &mut Vec::new()).unwrap());
    assert!(
        !prompt_unsafe_confirmation(&mut Cursor::new(Vec::<u8>::new()), &mut Vec::new()).unwrap()
    );
}

#[test]
fn prompt_propagates_writer_and_reader_failures() {
    let mut short = [0u8; 1];
    assert!(prompt_unsafe_confirmation(&mut Cursor::new("yes"), &mut &mut short[..]).is_err());
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut read_only = BufWriter::new(std::fs::File::open(file.path()).unwrap());
    assert!(prompt_unsafe_confirmation(&mut Cursor::new("yes"), &mut read_only).is_err());
    let mut invalid = Cursor::new(vec![0xff]);
    let read_error = prompt_unsafe_confirmation(&mut invalid, &mut Vec::new());
    assert!(read_error.is_err());
}

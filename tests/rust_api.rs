use std::io::Cursor;
use std::path::PathBuf;
use x2md::{ConversionError, FileFormat, Ocr, Source, convert, convert_to, iter_markdown};

#[test]
fn missing_handler_does_not_consume_input_or_touch_output() {
    let mut input = Cursor::new(b"input");
    let mut output = b"existing output".to_vec();
    let result = convert_to(
        Source::Reader(&mut input),
        FileFormat::Pdf,
        Ocr::default(),
        &mut output,
    );
    assert!(matches!(
        result,
        Err(ConversionError::UnsupportedFormat(FileFormat::Pdf))
    ));
    assert_eq!(input.position(), 0);
    assert_eq!(output, b"existing output");
    assert!(matches!(
        convert("missing.pdf", FileFormat::Pdf, Ocr::default()),
        Err(ConversionError::UnsupportedFormat(FileFormat::Pdf))
    ));
    assert!(matches!(
        iter_markdown(b"bytes".as_slice(), FileFormat::Pdf, Ocr::default()),
        Err(ConversionError::UnsupportedFormat(FileFormat::Pdf))
    ));
}

#[test]
fn batch_leaves_later_inputs_unrequested_after_an_error() {
    let mut requested = 0;
    let jobs = std::iter::repeat_with(|| {
        requested += 1;
        (PathBuf::from("missing.pdf"), FileFormat::Pdf)
    });
    {
        let mut batch = x2md::convert_many(jobs, Ocr::default());
        assert!(batch.next().unwrap().is_err());
        assert!(batch.next().is_none());
    }
    assert_eq!(requested, 1);
}

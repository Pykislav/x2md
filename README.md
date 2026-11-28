# x2md

x2md is a Rust library for converting documents and ebooks to Markdown. A worker can
link the crate directly. The API is in development. Built-in format handlers are planned.

## Rust API

A Rust worker can use this checkout as a Cargo path dependency:

```toml
[dependencies]
x2md = { path = "../x2md" }
```

```rust
use std::io::Write;
use std::path::Path;
use x2md::{convert_to, ConversionError, ConversionReport, FileFormat, Ocr};

fn convert_job(input: &Path, output: &mut impl Write) -> Result<ConversionReport, ConversionError> {
    convert_to(input, FileFormat::Pdf, Ocr::default(), output)
}
```

Pass a borrowed path, an owned `PathBuf`, a byte slice, or a borrowed binary
reader (`Source::Reader`). Readers must implement `Read + Send` so the chunk
iterator can move between threads.

The caller selects the format and owns the output. Supply `Ocr { mode, languages }`
to override the default. A missing handler returns `ConversionError::UnsupportedFormat`
before reading input or writing output.

- `convert_to` writes fragments in order and retains all warnings for the final report.
  The caller flushes buffered writers. An error after a write can leave partial output.
- `iter_markdown` exposes fragments, page numbers and warnings. Dropping the iterator
  stops requesting more fragments. Each handler chooses how much work a fragment requires.
- `convert` collects a complete `MarkdownDocument` in memory.
- `convert_many` reads jobs lazily, in order, and stops after the first error. For
  custom error handling or writing large documents, call `convert_to` in a loop.

The API is synchronous and requires only the standard library. In an async worker,
run conversion on the worker's blocking thread pool.

## Development

Run `just ci` to check formatting, run Clippy and tests, and build the release crate.
See [Contributing](CONTRIBUTING.md#checks) for individual commands.

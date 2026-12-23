use std::io::{self, Write};

use serde::Serialize;

/// Sends one message as one line.
pub(crate) fn write_line(writer: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    writeln!(writer, "{}", serde_json::to_string(message)?)
}

#[cfg(test)]
mod tests {
    use std::io::{self, Write};

    use serde_json::json;

    use super::write_line;

    #[derive(Default)]
    struct Writes(Vec<Vec<u8>>);

    impl Write for Writes {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.push(bytes.to_vec());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_message_and_its_line_end_are_one_write() {
        let mut writes = Writes::default();

        write_line(&mut writes, &json!({ "id": 1 })).expect("a writer with no limit");

        assert_eq!(writes.0, [b"{\"id\":1}\n"]);
    }
}

use std::io::{self, BufRead, BufReader};
use std::net::TcpStream;
use std::time::Instant;

/// Reads one line before the deadline, with a size limit. A time limit for each read is not
/// sufficient, because the other side can send one byte at a time.
pub fn read_line_before(
    reader: &mut BufReader<TcpStream>,
    deadline: Instant,
    max_bytes: u64,
) -> io::Result<Vec<u8>> {
    let mut line = Vec::new();
    loop {
        let time_left = deadline
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or(io::ErrorKind::TimedOut)?;
        reader.get_ref().set_read_timeout(Some(time_left))?;
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(line);
        }
        let end = available.iter().position(|&byte| byte == b'\n');
        let used = end.map_or(available.len(), |index| index + 1);
        line.extend_from_slice(&available[..used]);
        reader.consume(used);
        if line.len() as u64 > max_bytes {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if end.is_some() {
            return Ok(line);
        }
    }
}

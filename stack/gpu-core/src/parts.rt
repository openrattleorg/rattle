// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Independent parts of a calculation, with one host thread per device.

use std::io::{self, BufReader, BufWriter, Read, Write};
use std::thread;

/// Give each device its starting index and a disjoint slice of the output.
/// The first devices take one extra item each when the division isn't exact.
/// Create the GPU inside `work` so the context stays on its own thread.
/// All workers finish before return. On error discard the partial output.
pub fn distribute<D: Sync, T: Send>(
    devices: &[D],
    output: &mut [T],
    work: impl Fn(&D, usize, &mut [T]) -> io::Result<()> + Sync,
) -> io::Result<()> {
    if devices.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "no devices"));
    }
    let (size, extra) = (output.len() / devices.len(), output.len() % devices.len());
    thread::scope(|scope| {
        let mut workers = Vec::new();
        let mut rest = output;
        let mut start = 0;
        let work = &work;
        for (i, device) in devices.iter().enumerate() {
            if rest.is_empty() {
                break;
            }
            let count = size + usize::from(i < extra);
            let (part, tail) = rest.split_at_mut(count);
            workers.push(scope.spawn(move || work(device, start, part)));
            rest = tail;
            start += count;
        }
        for worker in workers {
            worker.join().unwrap()?;
        }
        Ok(())
    })
}

// One connection carries one part. Both directions start with its offset
// and length in words. Only data crosses the connection, never PTX.
fn write_words(out: &mut impl Write, words: &[f32]) -> io::Result<()> {
    for word in words {
        out.write_all(&word.to_le_bytes())?;
    }
    Ok(())
}

fn read_words(input: &mut impl Read, words: &mut [f32]) -> io::Result<()> {
    for word in words {
        let mut bytes = [0; 4];
        input.read_exact(&mut bytes)?;
        *word = f32::from_le_bytes(bytes);
    }
    Ok(())
}

fn header(start: u32, count: u32) -> [u8; 8] {
    let mut bytes = [0; 8];
    bytes[..4].copy_from_slice(&start.to_le_bytes());
    bytes[4..].copy_from_slice(&count.to_le_bytes());
    bytes
}

/// Send two equally sized parts to a trusted worker and read their result
/// into the corresponding part of the output. Use a fresh stream for each call.
pub fn request(
    mut stream: impl Read + Write,
    start: u32,
    a: &[f32],
    b: &[f32],
    output: &mut [f32],
) -> io::Result<()> {
    if a.len() != output.len() || b.len() != output.len() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "part lengths differ"));
    }
    let count = u32::try_from(output.len()).map_err(io::Error::other)?;
    let part = header(start, count);
    {
        let mut out = BufWriter::new(&mut stream);
        out.write_all(&part)?;
        write_words(&mut out, a)?;
        write_words(&mut out, b)?;
        out.flush()?;
    }
    let mut input = BufReader::new(stream);
    let mut reply = [0; 8];
    input.read_exact(&mut reply)?;
    if reply != part {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "wrong part returned"));
    }
    read_words(&mut input, output)
}

/// Read one request, bounded by the worker's local limit, and send its result.
/// The caller supplies the operation and closes the stream on failure.
pub fn serve(
    mut stream: impl Read + Write,
    limit: u32,
    work: impl FnOnce(&[f32], &[f32], &mut [f32]) -> io::Result<()>,
) -> io::Result<()> {
    let mut part = [0; 8];
    stream.read_exact(&mut part)?;
    let count = u32::from_le_bytes(part[4..].try_into().unwrap());
    if count > limit {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "part exceeds worker limit"));
    }
    let mut a = vec![0.0; count as usize];
    let mut b = vec![0.0; count as usize];
    let mut input = BufReader::new(&mut stream);
    read_words(&mut input, &mut a)?;
    read_words(&mut input, &mut b)?;
    let mut output = vec![0.0; count as usize];
    work(&a, &b, &mut output)?;
    let mut out = BufWriter::new(stream);
    out.write_all(&part)?;
    write_words(&mut out, &output)?;
    out.flush()
}

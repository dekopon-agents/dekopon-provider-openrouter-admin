use crate::fail::Failed;
use dekopon_provider_sdk::asset::{Encoding, Handle, Writer};
use dekopon_provider_sdk::provider::{Assets, Stdout};
use serde_json::{Value, json};
use std::io::{self, Read, Write};

pub const PIECE: usize = 16 * 1024;

pub fn name(reference: &str, media: &str) -> String {
    let kind = essence(media);
    let extension = match kind.as_str() {
        "application/octet-stream" => "bin",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/ogg" => "ogg",
        "audio/webm" | "video/webm" => "webm",
        "video/mp4" => "mp4",
        "audio/mp4" | "audio/x-m4a" => "m4a",
        "audio/wav" | "audio/x-wav" => "wav",
        "image/jpeg" => "jpg",
        "text/plain" => "txt",
        "text/markdown" => "md",
        "audio/pcm" => "pcm",
        _ => mime_guess::get_mime_extensions_str(&kind)
            .and_then(|extensions| extensions.first().copied())
            .unwrap_or("bin"),
    };
    format!("{}.{extension}", reference.replace(':', "-"))
}

pub fn essence(media: &str) -> String {
    media
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

pub struct Reader<'a>(&'a Handle, u64);

impl<'a> Reader<'a> {
    pub fn new(handle: &'a Handle) -> Self {
        Self(handle, 0)
    }
}

impl Read for Reader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read_at(self.1, buf).map_err(io::Error::other)?;
        self.1 += n as u64;
        Ok(n)
    }
}

pub fn contains(file: &Handle, edge: &[u8]) -> Result<bool, Failed> {
    let mut buffer = vec![0; PIECE];
    let mut offset = 0;
    loop {
        let n = file
            .read_at(offset, &mut buffer)
            .map_err(|error| Failed::words(error.to_string()))?;
        if n < edge.len() {
            return Ok(false);
        }
        if buffer[..n].windows(edge.len()).any(|part| part == edge) {
            return Ok(true);
        }
        offset += (n - edge.len() + 1) as u64;
    }
}

pub fn copy(
    mut source: impl Read,
    mut sink: impl FnMut(&[u8]) -> Result<(), Failed>,
) -> Result<(), Failed> {
    let mut buf = vec![0; PIECE];
    loop {
        let n = source.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        sink(&buf[..n])?;
    }
}

pub fn save(body: &Handle, media: &str, assets: &Assets, out: &mut Stdout) -> Result<(), Failed> {
    let media = if media.is_empty() {
        "application/octet-stream"
    } else {
        media
    };
    let mut file = Attachment::new(assets, media)?;
    copy(Reader::new(body), |bytes| file.append(bytes))?;
    file.finish(out, None)
}

pub struct Attachment<'a> {
    assets: &'a Assets,
    media: &'a str,
    writer: Writer,
    bytes: u64,
}

impl<'a> Attachment<'a> {
    pub fn new(assets: &'a Assets, media: &'a str) -> Result<Self, Failed> {
        Ok(Self {
            assets,
            media,
            writer: assets.allocate(media, Encoding::Identity)?,
            bytes: 0,
        })
    }

    pub fn append(&mut self, bytes: &[u8]) -> Result<(), Failed> {
        self.writer.write_all(bytes)?;
        self.bytes += bytes.len() as u64;
        Ok(())
    }

    pub fn attach(self) -> Result<(), Failed> {
        self.assets.attach(self.writer)?;
        Ok(())
    }

    pub fn finish(self, out: &mut Stdout, timings: Option<Vec<Value>>) -> Result<(), Failed> {
        let mut receipt = json!({"content_type": self.media, "bytes": self.bytes, "saved": true});
        self.attach()?;
        if let Some(timings) = timings {
            receipt["timings"] = timings.into();
        }
        writeln!(out, "{receipt}")?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn forty_mib_moves_one_piece_at_a_time() {
        const TOTAL: usize = 40 * 1024 * 1024;
        struct Generated<'a>(&'a Cell<usize>, usize);
        impl Read for Generated<'_> {
            fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
                assert_eq!(self.0.get(), self.1);
                assert!(bytes.len() <= PIECE);
                let n = bytes.len().min(TOTAL - self.1);
                bytes[..n].fill((self.1 / PIECE) as u8);
                self.1 += n;
                Ok(n)
            }
        }
        let written = Cell::new(0);
        copy(Generated(&written, 0), |bytes| {
            assert!(bytes.len() <= PIECE);
            let expected = (written.get() / PIECE) as u8;
            assert!(bytes.iter().all(|byte| *byte == expected));
            written.set(written.get() + bytes.len());
            Ok(())
        })
        .unwrap();
        assert_eq!(written.get(), TOTAL);
    }
}

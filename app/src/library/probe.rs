use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

pub struct Probe {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub audio: Vec<String>,
}

pub fn read(path: &Path) -> io::Result<Probe> {
    let movie = movie(&mut File::open(path)?)?;
    let mut probe = Probe {
        duration: 0.0,
        width: 0,
        height: 0,
        audio: Vec::new(),
    };
    for (kind, body) in boxes(&movie) {
        match kind {
            b"mvhd" => probe.duration = duration(body).unwrap_or(0.0),
            b"trak" => track(body, &mut probe),
            _ => {}
        }
    }
    Ok(probe)
}

fn movie(file: &mut File) -> io::Result<Vec<u8>> {
    loop {
        let mut header = [0; 8];
        file.read_exact(&mut header)?;
        let size = u64::from(u32::from_be_bytes(
            header[..4].try_into().expect("four bytes"),
        ));
        let (size, header_size) = match size {
            1 => {
                let mut large = [0; 8];
                file.read_exact(&mut large)?;
                (u64::from_be_bytes(large), 16)
            }
            _ => (size, 8),
        };
        if size < header_size {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "not an MP4 file",
            ));
        }
        if &header[4..] == b"moov" {
            let mut body = vec![0; (size - header_size) as usize];
            file.read_exact(&mut body)?;
            return Ok(body);
        }
        file.seek(SeekFrom::Current((size - header_size) as i64))?;
    }
}

fn boxes(data: &[u8]) -> impl Iterator<Item = (&[u8; 4], &[u8])> {
    let mut rest = data;
    std::iter::from_fn(move || {
        let size = u32::from_be_bytes(rest.get(..4)?.try_into().ok()?) as usize;
        let kind = rest.get(4..8)?.try_into().ok()?;
        let body = rest.get(8..size)?;
        rest = &rest[size..];
        Some((kind, body))
    })
}

fn duration(header: &[u8]) -> Option<f64> {
    let (timescale, duration) = match header.first()? {
        1 => (
            u32_at(header, 20)?,
            u64::from_be_bytes(header.get(24..32)?.try_into().ok()?),
        ),
        _ => (u32_at(header, 12)?, u64::from(u32_at(header, 16)?)),
    };
    (timescale > 0).then(|| duration as f64 / f64::from(timescale))
}

fn track(body: &[u8], probe: &mut Probe) {
    let mut size = None;
    let mut handler = None;
    for (kind, child) in boxes(body) {
        match kind {
            b"tkhd" if child.len() >= 8 => {
                let end = child.len();
                size = Some((
                    u32_at(child, end - 8).unwrap_or(0) >> 16,
                    u32_at(child, end - 4).unwrap_or(0) >> 16,
                ));
            }
            b"mdia" => {
                handler = boxes(child)
                    .find(|(kind, _)| *kind == b"hdlr")
                    .map(|(_, hdlr)| hdlr)
            }
            _ => {}
        }
    }
    let Some(handler) = handler.filter(|handler| handler.len() >= 24) else {
        return;
    };
    match &handler[8..12] {
        b"vide" => (probe.width, probe.height) = size.unwrap_or_default(),
        b"soun" => {
            let name = &handler[24..];
            let name = &name[..name
                .iter()
                .position(|byte| *byte == 0)
                .unwrap_or(name.len())];
            probe.audio.push(String::from_utf8_lossy(name).into_owned());
        }
        _ => {}
    }
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_be_bytes(
        data.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

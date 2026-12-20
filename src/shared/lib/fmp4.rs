//! Fragmented MP4 as go2rtc streams it: an init (`ftyp` and `moov`), then one fragment (`moof` and `mdat`)
//! after another. [Splitter] cuts the stream into pieces that each start with a video key frame, so every piece
//! plays after the init alone. Only the boxes the cut needs are read: the rest passes through as bytes.

/// The largest box the splitter takes: far above any frame of a camera, low enough that a broken stream can't
/// make it hold gigabytes.
const MAX_BOX: u64 = 64 * 1024 * 1024;

/// The init of a stream: the bytes every piece needs in front, and what the cut reads from it.
#[derive(Debug, Clone)]
pub struct Init {
    pub bytes: Vec<u8>,
    pub video_track: u32,
    /// Ticks of the video track in a second.
    pub timescale: u32,
}

/// Fragments from one video key frame to the next cut.
#[derive(Debug)]
pub struct Piece {
    pub bytes: Vec<u8>,
    /// The decode time of the first video frame, in ticks of [Init::timescale].
    pub start: u64,
    /// The decode time right after the last video frame.
    pub end: u64,
}

/// What [Splitter::push] found.
#[derive(Debug)]
pub enum Output {
    Init(Init),
    Piece(Piece),
}

pub struct Splitter {
    /// Bytes of a box not yet whole.
    buffer: Vec<u8>,
    ftyp: Option<Vec<u8>>,
    init: Option<Init>,
    /// A `moof` waiting for its `mdat`, with what it says about the video.
    moof: Option<(Vec<u8>, Option<Video>)>,
    piece: Vec<u8>,
    piece_start: Option<u64>,
    /// The decode time right after the last video frame of the piece.
    video_end: u64,
    /// A piece ends at the first key frame this many ticks after its start.
    min_ticks: u64,
    min_ms: u64,
}

/// The video part of one fragment.
#[derive(Debug, Clone, Copy)]
struct Video {
    time: u64,
    duration: u64,
    key: bool,
}

impl Splitter {
    /// Cuts at the first key frame at least `min_ms` after a piece's start.
    pub fn new(min_ms: u64) -> Self {
        Self {
            buffer: Vec::new(),
            ftyp: None,
            init: None,
            moof: None,
            piece: Vec::new(),
            piece_start: None,
            video_end: 0,
            min_ticks: 0,
            min_ms,
        }
    }

    /// Takes the next bytes of the stream and returns the init and the pieces they complete.
    pub fn push(&mut self, data: &[u8]) -> Result<Vec<Output>, String> {
        self.buffer.extend_from_slice(data);
        let mut out = Vec::new();
        let mut at = 0;
        while let Some((kind, size)) = header(&self.buffer[at..])? {
            if self.buffer.len() - at < size {
                break;
            }
            let boxed = self.buffer[at..at + size].to_vec();
            at += size;
            self.take(kind, boxed, &mut out)?;
        }
        self.buffer.drain(..at);
        Ok(out)
    }

    /// The piece so far, when the stream ends or breaks: it starts with a key frame, so it plays.
    pub fn finish(&mut self) -> Option<Piece> {
        let start = self.piece_start.take()?;
        let bytes = std::mem::take(&mut self.piece);
        Some(Piece { bytes, start, end: self.video_end.max(start) })
    }

    pub fn init(&self) -> Option<&Init> {
        self.init.as_ref()
    }

    fn take(&mut self, kind: [u8; 4], boxed: Vec<u8>, out: &mut Vec<Output>) -> Result<(), String> {
        match &kind {
            b"ftyp" => self.ftyp = Some(boxed),
            b"moov" => {
                let (video_track, timescale) = video_track(&boxed[8..]).ok_or("the stream's moov has no video track")?;
                let mut bytes = self.ftyp.take().unwrap_or_default();
                bytes.extend_from_slice(&boxed);
                self.min_ticks = self.min_ms * u64::from(timescale) / 1000;
                let init = Init { bytes, video_track, timescale };
                self.init = Some(init.clone());
                out.push(Output::Init(init));
            }
            b"moof" => {
                let Some(init) = &self.init else { return Ok(()) };
                let video = video_of(&boxed[8..], init.video_track);
                self.moof = Some((boxed, video));
            }
            b"mdat" => {
                let Some((moof, video)) = self.moof.take() else { return Ok(()) };
                if let Some(video) = video {
                    let due = self.piece_start.is_some_and(|start| video.time >= start + self.min_ticks);
                    if video.key && due {
                        out.extend(self.finish().map(Output::Piece));
                    }
                    if video.key && self.piece_start.is_none() {
                        self.piece_start = Some(video.time);
                    }
                    if self.piece_start.is_some() {
                        self.video_end = video.time + video.duration;
                    }
                }
                // Until the first key frame nothing plays: those fragments go.
                if self.piece_start.is_some() {
                    self.piece.extend_from_slice(&moof);
                    self.piece.extend_from_slice(&boxed);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The type and the whole size of the box at the start of `data`, once its header is there.
fn header(data: &[u8]) -> Result<Option<([u8; 4], usize)>, String> {
    if data.len() < 8 {
        return Ok(None);
    }
    let kind: [u8; 4] = data[4..8].try_into().expect("four bytes");
    let size = match u32_at(data, 0) {
        1 if data.len() < 16 => return Ok(None),
        1 => u64_at(data, 8),
        0 => return Err(format!("box {} runs to the end of the stream", String::from_utf8_lossy(&kind))),
        size => u64::from(size),
    };
    if !(8..=MAX_BOX).contains(&size) {
        return Err(format!("box {} has a size of {size} bytes", String::from_utf8_lossy(&kind)));
    }
    Ok(Some((kind, size as usize)))
}

/// The boxes inside `data`, each as its type and its body.
fn children(data: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = data.get(at..)?;
        let (kind, size) = header(rest).ok()??;
        let header_len = if u32_at(rest, 0) == 1 { 16 } else { 8 };
        let body = rest.get(header_len..size)?;
        at += size;
        Some((kind, body))
    })
}

fn child<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    children(data).find(|(found, _)| found == kind).map(|(_, body)| body)
}

/// The ID and the timescale of the first video track of a `moov`.
fn video_track(moov: &[u8]) -> Option<(u32, u32)> {
    children(moov).filter(|(kind, _)| kind == b"trak").find_map(|(_, trak)| {
        let tkhd = child(trak, b"tkhd")?;
        let id = if tkhd.first()? == &1 { u32_at(tkhd, 20) } else { u32_at(tkhd, 12) };
        let mdia = child(trak, b"mdia")?;
        if child(mdia, b"hdlr")?.get(8..12)? != b"vide" {
            return None;
        }
        let mdhd = child(mdia, b"mdhd")?;
        let timescale = if mdhd.first()? == &1 { u32_at(mdhd, 20) } else { u32_at(mdhd, 12) };
        Some((id, timescale))
    })
}

/// The video track's part of a `moof`: its decode time, its duration, and whether it starts with a key frame.
fn video_of(moof: &[u8], track: u32) -> Option<Video> {
    children(moof).filter(|(kind, _)| kind == b"traf").find_map(|(_, traf)| {
        let tfhd = child(traf, b"tfhd")?;
        if tfhd.len() < 8 || u32_at(tfhd, 4) != track {
            return None;
        }
        let tfhd_flags = u32_at(tfhd, 0) & 0x00ff_ffff;
        let mut at = 8;
        if tfhd_flags & 0x1 != 0 {
            at += 8;
        }
        if tfhd_flags & 0x2 != 0 {
            at += 4;
        }
        let default_duration = if tfhd_flags & 0x8 != 0 {
            let value = u32_at(tfhd, at);
            at += 4;
            Some(value)
        } else {
            None
        };
        if tfhd_flags & 0x10 != 0 {
            at += 4;
        }
        let mut sample_flags = (tfhd_flags & 0x20 != 0).then(|| u32_at(tfhd, at));

        let tfdt = child(traf, b"tfdt")?;
        let time = if tfdt.first()? == &1 { u64_at(tfdt, 4) } else { u64::from(u32_at(tfdt, 4)) };

        let mut duration = 0u64;
        if let Some(trun) = child(traf, b"trun") {
            let flags = u32_at(trun, 0) & 0x00ff_ffff;
            let count = u32_at(trun, 4) as usize;
            let mut at = 8;
            if flags & 0x1 != 0 {
                at += 4;
            }
            if flags & 0x4 != 0 {
                sample_flags = Some(u32_at(trun, at));
                at += 4;
            }
            let per_sample = [0x100, 0x200, 0x400, 0x800].iter().filter(|bit| flags & **bit != 0).count() * 4;
            for index in 0..count {
                let mut field = at + index * per_sample;
                let sample_duration = if flags & 0x100 != 0 {
                    let value = u32_at(trun, field);
                    field += 4;
                    value
                } else {
                    default_duration.unwrap_or(0)
                };
                if flags & 0x200 != 0 {
                    field += 4;
                }
                if index == 0 && flags & 0x400 != 0 && flags & 0x4 == 0 {
                    sample_flags = Some(u32_at(trun, field));
                }
                duration += u64::from(sample_duration);
            }
        }
        // sample_is_non_sync_sample: set on every frame but a key frame.
        let key = sample_flags.is_some_and(|flags| flags & 0x0001_0000 == 0);
        Some(Video { time, duration, key })
    })
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    data.get(at..at + 4).map_or(0, |bytes| u32::from_be_bytes(bytes.try_into().expect("four bytes")))
}

fn u64_at(data: &[u8], at: usize) -> u64 {
    data.get(at..at + 8).map_or(0, |bytes| u64::from_be_bytes(bytes.try_into().expect("eight bytes")))
}

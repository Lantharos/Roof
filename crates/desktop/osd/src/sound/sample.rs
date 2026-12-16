use std::fs::{self, File};
use std::path::Path;

use lewton::inside_ogg::OggStreamReader;
use libpulse_binding::sample::{Format, Spec};

pub(super) struct Sample {
    pub(super) spec: Spec,
    pub(super) bytes: Vec<u8>,
}

pub(super) fn decode(path: &Path) -> Option<Sample> {
    if path.extension().is_some_and(|extension| extension == "wav") {
        return wav(&fs::read(path).ok()?);
    }
    let mut reader = OggStreamReader::new(File::open(path).ok()?).ok()?;
    let spec = Spec {
        format: Format::S16NE,
        rate: reader.ident_hdr.audio_sample_rate,
        channels: reader.ident_hdr.audio_channels,
    };
    let mut bytes = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl().ok()? {
        bytes.extend(packet.iter().flat_map(|sample| sample.to_ne_bytes()));
    }
    Some(Sample { spec, bytes })
}

fn wav(data: &[u8]) -> Option<Sample> {
    let read16 = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?));
    let read32 = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    if data.get(..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut at = 12;
    let mut spec = None;
    while at + 8 <= data.len() {
        let size = read32(at + 4)? as usize;
        let body = at + 8;
        match data.get(at..at + 4)? {
            b"fmt " if read16(body)? == 1 && read16(body + 14)? == 16 => {
                spec = Some(Spec {
                    format: Format::S16le,
                    rate: read32(body + 4)?,
                    channels: read16(body + 2)? as u8,
                });
            }
            b"data" => {
                return Some(Sample {
                    spec: spec?,
                    bytes: data.get(body..body + size)?.to_vec(),
                });
            }
            _ => {}
        }
        at = body + size + size % 2;
    }
    None
}

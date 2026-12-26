use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{self, Read};
use std::sync::{Arc, LazyLock, Mutex, Weak};
use std::time::SystemTime;

use super::{FRAME_BYTES, RATE};
use crate::decoder::Decoder;

const SECOND: usize = RATE as usize * FRAME_BYTES;
const LONGEST_KEPT: usize = 60 * SECOND;

type File = (String, SystemTime, u64);

static KEPT: LazyLock<Mutex<HashMap<File, Weak<[u8]>>>> = LazyLock::new(Mutex::default);

enum Source {
    Decoding {
        decoder: Decoder,
        round: Option<Vec<u8>>,
    },
    Kept {
        samples: Arc<[u8]>,
        at: usize,
    },
    Ended,
}

pub struct Track {
    file: File,
    repeat: bool,
    source: Source,
    ahead: VecDeque<u8>,
}

impl Track {
    pub fn open(path: String, repeat: bool) -> io::Result<Self> {
        let metadata = fs::metadata(&path)?;
        let file = (path, metadata.modified()?, metadata.len());
        let source = match kept(&file).filter(|_| repeat) {
            Some(samples) => Source::Kept { samples, at: 0 },
            None => Source::Decoding {
                decoder: Decoder::start(&file.0)?,
                round: repeat.then(Vec::new),
            },
        };
        Ok(Self {
            file,
            repeat,
            source,
            ahead: VecDeque::new(),
        })
    }

    pub fn fill(&mut self, block: &mut [u8]) -> io::Result<usize> {
        self.read_ahead(block.len())?;
        let mut filled = self.ahead.len().min(block.len());
        self.ahead.read_exact(&mut block[..filled])?;
        while let Source::Kept { samples, at } = &mut self.source
            && filled < block.len()
        {
            let count = (block.len() - filled).min(samples.len() - *at);
            block[filled..filled + count].copy_from_slice(&samples[*at..*at + count]);
            filled += count;
            *at = (*at + count) % samples.len();
        }
        Ok(filled)
    }

    fn read_ahead(&mut self, needed: usize) -> io::Result<()> {
        let mut bytes = [0; 16384];
        while let Source::Decoding { decoder, round } = &mut self.source
            && self.ahead.len() < SECOND
            && (self.ahead.len() < needed || decoder.ready()?)
        {
            let count = decoder.read(&mut bytes)?;
            if count == 0 {
                self.start_round()?;
                continue;
            }
            self.ahead.extend(&bytes[..count]);
            if let Some(samples) = round {
                samples.extend_from_slice(&bytes[..count]);
                if samples.len() > LONGEST_KEPT {
                    *round = None;
                }
            }
        }
        Ok(())
    }

    fn start_round(&mut self) -> io::Result<()> {
        let Source::Decoding { decoder, round } =
            std::mem::replace(&mut self.source, Source::Ended)
        else {
            return Ok(());
        };
        let whole = decoder.finish()?;
        if !self.repeat || !whole {
            return Ok(());
        }
        self.source = match round {
            Some(samples) if samples.is_empty() => Source::Ended,
            Some(samples) => Source::Kept {
                samples: keep(&self.file, samples),
                at: 0,
            },
            None => Source::Decoding {
                decoder: Decoder::start(&self.file.0)?,
                round: None,
            },
        };
        Ok(())
    }
}

fn kept(file: &File) -> Option<Arc<[u8]>> {
    KEPT.lock().expect("never poisoned").get(file)?.upgrade()
}

fn keep(file: &File, samples: Vec<u8>) -> Arc<[u8]> {
    let mut kept = KEPT.lock().expect("never poisoned");
    kept.retain(|_, samples| samples.strong_count() > 0);
    if let Some(samples) = kept.get(file).and_then(Weak::upgrade) {
        return samples;
    }
    let samples = Arc::from(samples);
    kept.insert(file.clone(), Arc::downgrade(&samples));
    samples
}

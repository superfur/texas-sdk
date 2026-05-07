use crate::infoset::InfoSetStore;
use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};

#[derive(Serialize, Deserialize)]
pub struct StrategyFile {
    pub version: u32,
    pub num_entries: usize,
    pub entries: Vec<(u64, Vec<f32>)>,
}

impl StrategyFile {
    pub fn from_store(store: &InfoSetStore) -> Self {
        Self {
            version: 1,
            num_entries: store.len(),
            entries: store
                .iter()
                .map(|(key, is)| (*key, is.average_strategy()))
                .collect(),
        }
    }

    pub fn serialize_to_writer(&self, writer: &mut impl Write) -> io::Result<()> {
        let encoded = bincode::serialize(self)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
        writer.write_all(&encoded)
    }

    pub fn deserialize_from_reader(reader: &mut impl Read) -> io::Result<Self> {
        let mut buf = Vec::new();
        reader.read_to_end(&mut buf)?;
        bincode::deserialize(&buf)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
    }

    pub fn to_bytes(&self) -> io::Result<Vec<u8>> {
        bincode::serialize(self)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
    }

    pub fn from_bytes(data: &[u8]) -> io::Result<Self> {
        bincode::deserialize(data)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))
    }
}

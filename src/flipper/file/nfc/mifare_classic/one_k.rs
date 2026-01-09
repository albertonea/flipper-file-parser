use crate::flipper::file::nfc::mifare_classic::defs::{Block, Sector};
use crate::flipper::file::nfc::mifare_classic::MifareClassic;
use crate::flipper::file::ParseError;

pub struct MifareClassicOneK {
    pub(crate) sectors: [Sector; 16],
}
impl MifareClassicOneK {
    pub fn from_mifare_classic(mifare_classic: &MifareClassic) -> Result<MifareClassicOneK, ParseError> {
        let sectors = Self::parse_sectors(&mifare_classic.blocks)?;

        Ok(MifareClassicOneK {
            sectors,
        })
    }

    fn parse_sectors(blocks: &Vec<Block>) -> Result<[Sector; 16], ParseError> {
        if blocks.len() != 64 {
            return Err(ParseError::InvalidFormat("Expected mifare classic 4K to have 256 blocks".to_string()))
        }

        let mut sectors: [Sector; 16] = Default::default();
        for (i, chunk) in blocks.chunks_exact(4).enumerate() {
            let sector: Sector = chunk.to_vec().try_into()?;
            sectors[i] = sector;
        }

        Ok(sectors)
    }
}

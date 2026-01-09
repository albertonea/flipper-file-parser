use crate::flipper::file::nfc::mifare_classic::defs::{Block, LargeSector, Sector};
use crate::flipper::file::nfc::mifare_classic::MifareClassic;
use crate::flipper::file::ParseError;

pub struct MifareClassicFourK {
    pub(crate) small_sectors: [Sector; 32],
    pub(crate) large_sectors: [LargeSector; 8],
}

impl MifareClassicFourK {
    pub fn from_mifare_classic(mifare_classic: &MifareClassic) -> Result<MifareClassicFourK, ParseError> {
        let small_sectors = Self::parse_small_sectors(&mifare_classic.blocks)?;
        let large_sectors = Self::parse_large_sectors(&mifare_classic.blocks)?;
        Ok(MifareClassicFourK {
            small_sectors,
            large_sectors,
        })
    }

    fn parse_small_sectors(blocks: &Vec<Block>) -> Result<[Sector; 32], ParseError> {
        if blocks.len() != 256 {
            return Err(ParseError::InvalidFormat("Expected mifare classic 4K to have 256 blocks".to_string()))
        }

        let mut small_sectors: [Sector; 32] = Default::default();
        for (i, chunk) in blocks[..128].chunks_exact(4).enumerate() {
            let sector: Sector = chunk.to_vec().try_into()?;
            small_sectors[i] = sector;
        }
        Ok(small_sectors)
    }

    fn parse_large_sectors(blocks: &Vec<Block>) -> Result<[LargeSector; 8], ParseError> {
        if blocks.len() != 256 {
            return Err(ParseError::InvalidFormat("Expected mifare classic 4K to have 256 blocks".to_string()))
        }

        let mut large_sectors: [LargeSector; 8] = Default::default();
        for (i, chunk) in blocks[128..].chunks_exact(16).enumerate() {
            let sector: LargeSector = chunk.to_vec().try_into()?;
            large_sectors[i] = sector;
        }

        Ok(large_sectors)
    }
}
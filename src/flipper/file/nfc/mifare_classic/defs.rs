use crate::flipper::file::ParseError;

#[derive(Clone, Default)]
pub struct Block([u8; 16]);

impl TryFrom<Vec<u8>> for Block {
    type Error = ParseError;
    fn try_from(vec: Vec<u8>) -> Result<Self, Self::Error> {
        match vec.try_into() {
            Ok(arr) => Ok(Block(arr)),
            Err(vec) => Err(ParseError::InvalidFormat("Expected block to have length 16".to_string()))
        }
    }
}
#[derive(Default)]
pub struct Sector([Block; 4]);
impl TryFrom<Vec<Block>> for Sector {
    type Error = ParseError;
    fn try_from(vec: Vec<Block>) -> Result<Self, Self::Error> {
        match vec.try_into() {
            Ok(arr) => Ok(Sector(arr)),
            Err(vec) => Err(ParseError::InvalidFormat("Expected sector to have length 4".to_string()))
        }
    }
}

#[derive(Default)]
pub struct LargeSector([Block; 16]);
impl TryFrom<Vec<Block>> for LargeSector {
    type Error = ParseError;
    fn try_from(vec: Vec<Block>) -> Result<Self, Self::Error> {
        match vec.try_into() {
            Ok(arr) => Ok(LargeSector(arr)),
            Err(vec) => Err(ParseError::InvalidFormat("Expected sector to have length 16".to_string()))
        }
    }
}

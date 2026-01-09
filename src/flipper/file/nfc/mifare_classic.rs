use std::fmt::Display;
use std::ops::Index;
use crate::flipper::file::{parse_byte_string, FlipperField, ParseError};
use crate::flipper::file::nfc::{NfcDevice};
use crate::flipper::file::nfc::mifare_classic::defs::Block;

pub mod one_k;
pub mod four_k;
mod defs;

pub enum MifareClassicFormat {
    OneK,
    FourK
}

impl Display for MifareClassicFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            MifareClassicFormat::OneK => write!(f, "1K"),
            MifareClassicFormat::FourK => write!(f, "4K"),
        }
    }
}

pub struct MifareClassic {
    pub(crate) atqa: Vec<u8>,
    pub(crate) sak: Vec<u8>,
    pub(crate) format: MifareClassicFormat,
    pub(crate) format_version: u32,
    pub(crate) blocks: Vec<Block>,
}

impl MifareClassic {
    pub fn from_flipper_nfc_device(nfc_device: &NfcDevice) -> Result<MifareClassic, ParseError> {
        let atqa = Self::parse_atqa(&nfc_device.fields)?;
        let sak = Self::parse_sak(&nfc_device.fields)?;
        let format = Self::parse_format(&nfc_device.fields)?;
        let format_version = Self::parse_format_version(&nfc_device.fields)?;
        let blocks = Self::parse_blocks(&nfc_device.fields)?;

        Ok(MifareClassic {
            atqa,
            sak,
            format,
            format_version,
            blocks
        })
    }

    fn parse_atqa(fields: &Vec<FlipperField>) -> Result<Vec<u8>, ParseError> {
        let uid = &fields[0];

        if uid.key != "ATQA" {
            return Err(ParseError::InvalidFormat("ATQA not found, should be ATQA: <atqa>".to_string()));
        }

        Ok(parse_byte_string(uid.value.as_str())?)
    }

    fn parse_sak(fields: &Vec<FlipperField>) -> Result<Vec<u8>, ParseError> {
        let uid = &fields[1];

        if uid.key != "SAK" {
            return Err(ParseError::InvalidFormat("SAK not found, should be SAK: <sak>".to_string()));
        }

        Ok(parse_byte_string(uid.value.as_str())?)
    }

    fn parse_format(fields: &Vec<FlipperField>) -> Result<MifareClassicFormat, ParseError> {
        let format = &fields[2];
        if format.key != "Mifare Classic type" {
            return Err(ParseError::InvalidFormat("Mifare Classic format no found, should be Mifare Classic type: <format>".to_string()));
        }

        match format.value.as_str() {
            "1K" => Ok(MifareClassicFormat::OneK),
            "4K" => Ok(MifareClassicFormat::FourK),
            _ => Err(ParseError::InvalidFormat("Mifare classic format unknown".to_string()))
        }
    }

    fn parse_format_version(fields: &Vec<FlipperField>) -> Result<u32, ParseError> {
        let format = &fields[3];
        if format.key != "Data format version" {
            return Err(ParseError::InvalidFormat("Data format version not found, should be Data format version: <version>".to_string()));
        }

        Ok(format.value.parse::<u32>().unwrap())
    }

    fn parse_blocks(fields: &Vec<FlipperField>) -> Result<Vec<Block>, ParseError> {
        let fields_containing_blocks = &fields[4..];
        let mut blocks: Vec<Block> = Vec::new();

        for field in fields_containing_blocks {
            let block: Block = parse_byte_string(&field.value)?.try_into()?;
            blocks.push(block);
        }

        Ok(blocks)
    }
}
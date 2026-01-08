pub mod mifare_classic;

use std::fmt::Display;
use crate::flipper::file::{parse_byte_string, FlipperField, FlipperFile, ParseError};

pub enum DeviceType {
    MifareClassic,
}

impl Display for DeviceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            DeviceType::MifareClassic => write!(f, "MifareClassic"),
        }
    }
}

pub struct NfcDevice {
    pub device_type: DeviceType,
    pub uid: Vec<u8>,
    pub fields: Vec<FlipperField>
}

impl NfcDevice {
    pub fn from_flipper_file(flipper_file: &FlipperFile) -> Result<NfcDevice, ParseError> {
        let device_type = Self::parse_device_type(&flipper_file.fields)?;
        let uid = Self::parse_uid(&flipper_file.fields)?;
        let fields = Self::parse_fields(&flipper_file.fields)?;

        Ok(NfcDevice {
            device_type,
            uid,
            fields
        })
    }

    fn parse_device_type(fields: &Vec<FlipperField>) -> Result<DeviceType, ParseError> {
        let device_type = &fields[0];
        if device_type.key != "Device type" {
            return Err(ParseError::InvalidFormat("Device type not found, should be Device type: <type>".to_string()));
        }

        match device_type.value.as_str() {
            "Mifare Classic" => Ok(DeviceType::MifareClassic),
            _ => return Err(ParseError::InvalidFormat("Device type not found".to_string()))
        }
    }

    fn parse_uid(fields: &Vec<FlipperField>) -> Result<Vec<u8>, ParseError> {
        let uid = &fields[1];

        if uid.key != "UID" {
            return Err(ParseError::InvalidFormat("UID not found".to_string()));
        }

        Ok(parse_byte_string(uid.value.as_str())?)
    }



    fn parse_fields(fields: &Vec<FlipperField>) -> Result<Vec<FlipperField>, ParseError> {
        let rest_of_fields = &fields[2..];
        Ok(rest_of_fields.to_vec())
    }
}

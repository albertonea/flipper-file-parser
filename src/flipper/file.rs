pub mod nfc;
use std::{fs, io};
use std::fmt::Display;
use std::io::{BufRead, BufReader, Lines, Read};
use std::path::Path;
use crate::flipper::file::nfc::DeviceType;

#[derive(Debug)]
pub enum ParseError {
    Io(io::Error),
    InvalidFormat(String),
    MissingRequiredField(String),
    InvalidValue(String),
}

impl From<io::Error> for ParseError {
    fn from(err: io::Error) -> Self {
        ParseError::Io(err)
    }
}
// pub enum FlipperValue {
//     String(String),
//     Integer(i64),
//     Hex(Vec<u8>),
//     Boolean(bool),
//     Data(Vec<u8>),
// }
#[derive(Clone)]
pub struct FlipperField {
    pub(crate) key: String,
    pub(crate) value: String,
}

impl FlipperField {
    pub fn new(key: String, value: String) -> Self {
        FlipperField {
            key,
            value
        }
    }
}
pub enum FlipperFileType {
    NFC
}

impl Display for FlipperFileType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            FlipperFileType::NFC => write!(f, "Flipper NFC device"),
        }
    }
}
pub struct FlipperFile {
    pub(crate) filetype: FlipperFileType,
    pub(crate) version: u32,
    pub(crate) fields: Vec<FlipperField>
}

impl FlipperFile {
    pub fn parse_from_path<P: AsRef<Path>>(path: P) -> Result<Self, ParseError> {
        let file = fs::File::open(path)?;
        Self::parse_from_reader(BufReader::new(file))
    }

    pub fn parse_from_string(content: &String) -> Result<FlipperFile, ParseError> {
        Self::parse_from_reader(content.as_bytes())
    }

    fn parse_from_reader<R: Read>(reader: R) -> Result<FlipperFile, ParseError> {
        let mut lines = BufReader::new(reader).lines();
        let filetype = Self::parse_file_type(&mut lines)?;
        let version = Self::parse_version(&mut lines)?;
        let fields = Self::parse_fields(&mut lines)?;

        Ok(FlipperFile {
            filetype,
            version,
            fields
        })
    }

    fn parse_file_type<R: BufRead>(lines: &mut Lines<R>) -> Result<FlipperFileType, ParseError> {
        let line = lines
            .next()
            .ok_or_else(|| ParseError::InvalidFormat("No header found".to_string()))??;

        if !line.starts_with("Filetype: ") {
            return Err(ParseError::InvalidFormat("Invalid first line found, should be Filetype: <filetype>".to_string()));
        }

        match line[10..].trim() {
            "Flipper NFC device" => Ok(FlipperFileType::NFC),
            _ => Err(ParseError::InvalidFormat("Filetype not supported yet".to_string()))
        }
    }

    fn parse_version<R: BufRead>(lines: &mut Lines<R>) -> Result<u32, ParseError> {
        let line = lines
            .next()
            .ok_or_else(|| ParseError::InvalidFormat("No version found".to_string()))??;

        if !line.starts_with("Version: ") {
            return Err(ParseError::InvalidFormat("Invalid second line found, should be Version: <version>".to_string()));
        }

        Ok(line[9..]
            .parse::<u32>()
            .map_err(|_| ParseError::InvalidValue("Invalid version number expected u32".to_string()))?)
    }

    fn parse_fields<R: BufRead>(
        lines: &mut Lines<R>,
    ) -> Result<Vec<FlipperField>, ParseError> {
        let mut fields = Vec::new();

        while let Some(line_result) = lines.next() {
            let line = line_result?;
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(colon_pos) = line.find(": ") {
                let key = line[..colon_pos].trim().to_string();

                let value = line[colon_pos + 2..].trim().to_string();

                fields.push(FlipperField::new(key, value));

                continue;
            }
        }

        Ok(fields)
    }

    // fn parse_value(value_str: &str) -> Result<FlipperValue, ParseError> {
    //     let trimmed = value_str.trim();
    //
    //     // Try to parse as boolean
    //     if trimmed.eq_ignore_ascii_case("true") {
    //         return Ok(FlipperValue::Boolean(true));
    //     }
    //     if trimmed.eq_ignore_ascii_case("false") {
    //         return Ok(FlipperValue::Boolean(false));
    //     }
    //
    //     // Try to parse as integer
    //     if let Ok(num) = trimmed.parse::<i64>() {
    //         return Ok(FlipperValue::Integer(num));
    //     }
    //
    //     // Try to parse as hex (format: "01 02 03" or "010203")
    //     if trimmed.chars().all(|c| c.is_ascii_hexdigit() || c == ' ') && !trimmed.is_empty() {
    //         let hex_str = trimmed.replace(' ', "");
    //         if hex_str.len() % 2 == 0 {
    //             let mut bytes = Vec::new();
    //             for chunk in hex_str.as_bytes().chunks(2) {
    //                 if let Ok(byte_str) = std::str::from_utf8(chunk) {
    //                     if let Ok(byte) = u8::from_str_radix(byte_str, 16) {
    //                         bytes.push(byte);
    //                         continue;
    //                     }
    //                 }
    //                 // If hex parsing fails, treat as string
    //                 return Ok(FlipperValue::String(trimmed.to_string()));
    //             }
    //             return Ok(FlipperValue::Hex(bytes));
    //         }
    //     }
    //
    //
    //
    //     // Default to string
    //     Ok(FlipperValue::String(trimmed.to_string()))
    // }
    //
    // Helper to find a specific field by name
    pub fn find_field(&self, name: &str) -> Option<&FlipperField> {
        self.fields.iter().find(|b| b.key == name)
    }
}

pub fn parse_byte_string(
    byte_string: &str,
) -> Result<Vec<u8>, ParseError> {
    let mut data = Vec::new();

    let trimmed = byte_string.trim();

    // Parse hex bytes (format: "00 11 22 33" or "00112233")
    let hex_str = trimmed.replace(' ', "");

    if hex_str.is_empty() {
        return Ok(data);
    }

    for chunk in hex_str.as_bytes().chunks(2) {
        if chunk.len() == 2 {
            let byte_str = std::str::from_utf8(chunk)
                .map_err(|_| ParseError::InvalidValue("Invalid hex data".to_string()))?;
            let byte = u8::from_str_radix(byte_str, 16)
                .map_err(|_| ParseError::InvalidValue(format!("Invalid hex byte: {}", byte_str)))?;
            data.push(byte);
        }
    }

    Ok(data)
}
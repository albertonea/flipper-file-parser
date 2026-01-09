use std::env::args;

mod flipper;
mod print_bytes_to_utf8;

use flipper::file::nfc::{NfcDevice};
use flipper::file::{FlipperFile};
use crate::flipper::file::{FlipperFileType, ParseError};
use crate::flipper::file::nfc::DeviceType;
use crate::flipper::file::nfc::mifare_classic::{MifareClassic, MifareClassicFormat};
use crate::flipper::file::nfc::mifare_classic::four_k::MifareClassicFourK;
use crate::flipper::file::nfc::mifare_classic::one_k::MifareClassicOneK;
use crate::print_bytes_to_utf8::print_bytes_to_utf8;

fn main() {
    let args: Vec<String> = args().collect();

    let path = &args[1];
    // let contents = read_to_string(filename).unwrap();

    // let groups = split_groups(&contents);
    // for group in groups {
    //     println!("{} {}" ,group.0, group.1);
    // }

    match FlipperFile::parse_from_path(&path) {
        Ok(file) => {
            println!("Parsed Flipper File:");
            println!("  Filetype: {}", &file.filetype);
            println!("  Version: {}", &file.version);
            println!("  Fields: {}", &file.fields.len());

            match file.filetype {
                FlipperFileType::NFC => {
                    match NfcDevice::from_flipper_file(&file) {
                        Ok(nfc) => {
                            println!("\n\nParsed NFC Device:");
                            println!("  Type: {}", nfc.device_type);
                            println!("  UID: {}", hex_string(&nfc.uid));
                            println!("  Fields: {}", &nfc.fields.len());

                            match nfc.device_type {
                                DeviceType::MifareClassic => match MifareClassic::from_flipper_nfc_device(&nfc) {
                                    Ok(mifare) => {
                                        println!("\n\nParsed Mifare Device:");
                                        println!(" format: {}", mifare.format);

                                        match mifare.format {
                                            MifareClassicFormat::OneK => match MifareClassicOneK::from_mifare_classic(&mifare) {
                                                Ok(one_k) => {
                                                    println!("\n\nParsed Mifare Classic 1K");
                                                }
                                                Err(e) => {eprintln!("Failed to parse Mifare Classic 1K")}
                                            }
                                            MifareClassicFormat::FourK => match MifareClassicFourK::from_mifare_classic(&mifare) {
                                                Ok(four_k) => {
                                                    println!("\n\nParsed Mifare Classic 4K");
                                                }
                                                Err(e) => {eprintln!("Failed to parse Mifare Classic 4K")}
                                            }
                                        }
                                    }
                                    Err(e) => eprintln!("Failed to parse NFC device: {:?}", e)
                                },
                            }
                        }


                        Err(e) => eprintln!("Failed to parse NFC device: {:?}", e),
                    }
                }
            }
        }

        Err(e) => eprintln!("Parse error: {:?}", e),
    }
}

fn hex_string(hex: &Vec<u8>) -> String {
    hex.iter().fold(String::new(), |mut acc, byte| {
        acc.push_str(format!("{:02x}", byte).as_str());
        acc
    })
}

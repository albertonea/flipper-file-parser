use std::env::args;
use std::fs::FileType;

mod flipper;

use flipper::file::nfc::{NfcDevice};
use flipper::file::{FlipperFile};
use crate::flipper::file::FlipperFileType;
use crate::flipper::file::nfc::DeviceType;
use crate::flipper::file::nfc::mifare_classic::{MifareClassic};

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
                                        println!(" {} blocks of size {} bytes", mifare.blocks.len(), mifare.blocks[0].len());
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

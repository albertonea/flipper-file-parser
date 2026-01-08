use std::env::{args};
use std::fs::{read};
use std::fmt::Display;

pub struct Byte(pub u8);

impl Display for Byte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02X}", self.0)
    }
}

fn print_byte_group(bytes: &[u8], group_size: usize) {
    for byte in bytes.iter() {
        print!("{} ", Byte(*byte));
    }

    let padding = group_size - bytes.len();

    for _i in 0..padding {
        print!("   ")
    }
}

fn print_char_group(bytes: &[u8], group_size: usize) {
    for byte in bytes.iter() {
        let char = byte_to_char(*byte);

        print!("{}", char);
    }

    let padding = group_size - bytes.len();

    for _i in 0..padding {
        print!(" ")
    }
}

fn print_decimal_group(bytes: &[u8], group_size: usize) {
    let mut largest: usize = 0;

    for byte in bytes.iter() {
        if *byte as usize > largest {
            largest = *byte as usize;
        }
    }

    let largest_modulo = largest % 10;
    let largest_width = if largest_modulo == 0 {
        1
    } else if 1 <= largest_modulo && largest_modulo < 10 {
        2
    } else {
        3
    };
    print!("{} {} {}   ", largest, largest_modulo, largest_width);

    for byte in bytes.iter() {
        let modulo = byte % 10;
        let width = if modulo == 0 {
            1
        } else if 1 <= modulo && modulo < 10 {
            2
        } else {
            3
        };
        let padding = largest_width - width + 1;
        print!("{}", byte);
        for _i in 0..padding {
            print!(" ")
        }

    }

    let line_padding = group_size - bytes.len();

    for _i in 0..line_padding {
        for _i in 0..largest_width {
            print!(" ")
        }
    }
    print!(" ");
    println!();
}

fn print_group(bytes: &[u8], group_size: usize) {
    print_byte_group(bytes, group_size);
    print!("| ");
    print_char_group(bytes, group_size);
    // print!("| ");
    // print_decimal_group(bytes, group_size);


    println!()
}
fn byte_to_char(byte: u8) -> char {
    if 32 <= byte && byte <= 126 {
        return byte as char
    }

    '.'
}

pub fn print_bytes_to_utf8(contents: &Vec<u8>, group_size: usize) {
    let len = contents.len();
    let groups = len / group_size;
    let remainder = len % group_size;

    for i in 0..groups {
        let slice = &contents[i * group_size..(i + 1) * group_size];
        print_group(slice, group_size);
    }

    let remaining = &contents[group_size * groups..groups * group_size + remainder];
    print_group(remaining, group_size);
}
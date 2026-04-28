use std::cmp;
use std::marker::PhantomData;
use std::str::Utf8Error;
use crate::commands::parser::RespInteger;

pub const CRLF_BYTES: &[u8; 2]      = b"\r\n";
pub const BULK_STRING_INITIAL: u8   = b'$';
pub const CR: u8                    = b'\r';
pub const LF: u8                    = b'\n';
pub const CR_CHARACTER: char        = '\r';
pub const LF_CHARACTER: char        = '\n';
pub const MIN_MESSAGE_LENGTH: usize = 7;

const POWER_OF_TEN: [RespInteger; 10] = [
    0,
    1,
    10,
    100,
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000
];

pub type ByteSliceRef<'a> = &'a[u8];
pub type KiloByteBuffer<'a> = [u8; KiloByteSlice::CAPACITY];

pub struct KiloByteSlice<'a> {

    pub buffer: KiloByteBuffer<'a>,
    pub length: usize,
    pub phantom_data: &'a PhantomData<usize>

}

impl KiloByteSlice<'_> {

    const CAPACITY: usize = 1_024;

    pub fn new() -> Self {
        KiloByteSlice {
            buffer: [0; 1_024],
            length: 0,
            phantom_data: &PhantomData
        }
    }

    pub fn from(input: ByteSliceRef) -> Self {
        let mut byte_slice = Self::new();
        (&mut byte_slice).set_data(input);

        byte_slice
    }

    pub fn set_data(&mut self, data: ByteSliceRef) {
        let length = cmp::min(
            KiloByteSlice::CAPACITY,
            Self::byte_slice_utilization(data) as usize
        );


        self.length = length;

        for index in 0.. length {
            self.buffer[index] = data[index];
        }

        // Pad the rest with zeros
        for index in length..Self::CAPACITY {
            self.buffer[index] = 0;
        }
    }

    fn byte_slice_utilization(input: ByteSliceRef) -> u32 {
        for index in (0..input.len()).rev() {

            let byte = input[index];

            let byte_copy: [u8; 1] = [byte];
            let byte_str: &str = if byte < 33 {
                "NULL"
            } else {
                unsafe { str::from_utf8_unchecked(&byte_copy) }
            };

            println!("ByteSliceUtil index {}: '{}' [{}]", index, byte_str, byte);

            if byte != 0 {
                return (index + 1) as u32;
            }
        }

        0
    }

    pub fn buffer(&self) -> KiloByteBuffer {
        self.buffer
    }

    pub unsafe fn as_str_unchecked(&self) -> &str {

        str::from_utf8_unchecked(&self.buffer)

    }

    pub fn as_str(&self) -> Result<&str, Utf8Error>{

        str::from_utf8(&self.buffer)

    }
    
    pub fn as_bytes(&self) -> &[u8] {
        &self.buffer
    }

}


pub fn serialize_integer(input: RespInteger) -> KiloByteSlice<'static> {

    // Extract the individual decimal values from the parameter `input`
    // Begin with ones, and then divide the total by 10
    let mut integer_buffer = [0u8; 10];

    // Maximum amount of decimals is ten, since the maximum value is 512MB
    //       index     L    L-1  L-2  L-3  L-4
    //       divider   1    2    3    4    5    6
    // value(512)      2    1    5    -    -
    // value(4096)     6    9    0    4    -
    // value(15)       5    1    -    -    -
    //
    // The bytes should be reversed so, that
    // the most significant byte is at 1st index, and so on.
    // 123 -> 12

    let digit_count = RespInteger::ilog10(input) as usize + 1;
    for order_of_magnitude in 1..=digit_count {

        // Obtain the magnitude which is applied as the
        // divisor of the original input.
        let magnitude = POWER_OF_TEN[order_of_magnitude];
        let quotient  = input / magnitude;

        // The digit of interest is the quotient's least decimal digit.
        // -
        // One way to extract it is to drop the quotient's
        // precision and then subtracting the less precise value
        // from the original quotient.
        // The resulting difference is the value of the digit.
        // -
        // The precision loss can be achieved by dividing the quotient by ten
        // and then multiplyinglet  the result by the same amount.
        // -
        // Example:
        // Quotient's value is 153, we would want to extract
        //                       ^_ the leftmost decimal digit, `3`
        // -
        // Divide quotient by 10: 153 /  10 = 15
        // Multiply result by 10:  15 *  10 = 150
        // Finally subtract:      153 - 150 = 3

        // Drop the precision of the least decimal, `ones`
        let quotient_without_ones = quotient / 10 * 10;

        // And the difference reveals the digit that we wanted
        let mut digit= quotient - quotient_without_ones;

        println!(
            "Iter {}: {} - {} = digit `{}`",
            order_of_magnitude,
            quotient,
            quotient_without_ones,
            digit
        );

        // Determine the buffer index - the last iteration
        // should be at zero index, and the first iteration
        // should be at the other end:
        // The correct buffer index can be calculated
        // with `digit_count` and `divider` like:
        // ```
        // let buffer_index = digit_count - divider;
        // ```
        // -
        // Example:
        // The input value is `153`, so the buffer layout will become:
        // index 0    1    2
        // digit 1    5    3
        // -
        // `digit_count` is `3`, when divider is at `3`,
        // the selected digit is `1` from hundreds, and
        // its index in the target buffer will be correctly 0th.
        let buffer_index = digit_count - order_of_magnitude;

        integer_buffer[buffer_index] = b'0' + digit as u8;

    }

    println!("The final bytes {:?}", integer_buffer);

    KiloByteSlice::from(&integer_buffer)

}

//////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////
//
//
//  Unit Test Section
//
//
//////////////////////////////////////////////////////////////////////////////////
//////////////////////////////////////////////////////////////////////////////////


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialize_integer_test() {
        let input = 1_234_567i64;

        let result = serialize_integer(input);

        assert_eq!(result.length, 7);
        assert_eq!(
            result.buffer.chunks_exact(10).next().unwrap(),
            &[b'1', b'2', b'3', b'4', b'5', b'6', b'7', 0, 0, 0]
        );
    }
}
use std::iter::Enumerate;
use std::slice::Iter;
use std::str::Utf8Error;
use crate::commands::common::{serialize_integer, ByteSliceRef};
use crate::commands::parser::{is_rn_at_index_as_char, RespType};

const CRLF_BYTES: &[u8; 2]      = b"\r\n";
const BULK_STRING_INITIAL: u8   = b'$';
const R: u8                     = b'\r';
const N: u8                     = b'\n';

const INITIAL_CHARACTER: char   = '$';
const CR_CHARACTER: char        = '\r';
const LF_CHARACTER: char        = '\n';
const MIN_MESSAGE_LENGTH: usize = 7;
pub const MAX_STRING_LENGTH:  i32   = 512_000_000;

///
/// # RESP BulkString object
/// Field description:
/// - `length`  - Contains the content length in characters.
///               If the value is negative one, the object is considered
///               a *Null String*
/// - `content` - The string content. Empty in error cases
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct BulkStringResult {
    length:  i32,
    content: String
}

fn string_from_utf8_codepoints(codepoints: Vec<u32>) -> String {

    let mut result_string = String::with_capacity(codepoints.len());

    for (
        index,
        &codepoint
    ) in enumerate(&codepoints) { //.iter().enumerate() {

        if let Some(character) = std::char::from_u32(codepoint) {
            result_string.push(character);
            continue;
        }
            
        println!(
            "Index {}: The u32 {} is not a valid Unicode codepoint, inserting _ instead",
            index,
            codepoint
        );

        result_string.push('_');

    }

    result_string
}

fn enumerate<T>(list: &Vec<T>) -> Enumerate<Iter<T>> {
    list.iter().enumerate()
}

fn integer_from_digit_bytes(bytes: &Vec<u8>) -> i32 {

    let mut accumulator: i32 = 0;

    // We can safely assume that the bytes are valid digits,
    // since we have already checked that while collecting the bytes.

    for (
        index,
        byte
    ) in enumerate(bytes) {
        if index > 8 {
            println!("The length field is too long, it should be at most 9 characters long, but it is {} characters long", index + 1);
            return MAX_STRING_LENGTH;
        }

        let digit_value = (byte - b'0') as i32;

        accumulator = accumulator * 10 + digit_value;
    }

    std::cmp::min(accumulator, MAX_STRING_LENGTH)
}


fn is_rn_at_index(input: &[u8], index: usize) -> bool {

    input.len() > index
        &&
    input[index] == R
        &&
    input[index + 1] == N

}

/*
fn is_rn_at_index_as_char(input: &[char], index: usize) -> bool {

    let first_character = input[index];
    let does_first_match = CR_CHARACTER == first_character;

    if let Some(lf_value) = input.get(index + 1) {

        let does_second_match = LF_CHARACTER == *lf_value;

        return does_first_match
            && does_second_match;

    }

    false
}*/

pub fn parse_bulk(input: &[u8]) -> BulkStringResult {

    let input_characters = String::from_utf8_lossy(input)
        .chars()
        .collect::<Vec<char>>();
         
    let error_result = BulkStringResult {
        length:  -1,
        content: String::new()
    };

    println!("Input characters: {:?}, length: {}", input_characters, input_characters.len());
    input_characters.iter().enumerate().for_each(|(index, character)| {
        println!("'{}' (0x{:x}) at index {}", character, *character as u32, index);
    });
    // The minimum possible length of the bulk string
    // can  be counted by utilizing its format:
    // - Initial character $,        1
    // - Two \r\n sequences, 2 * 2,  4
    // - One character string,       1
    // - amount of characers in the
    //.  string length field '1',    1
    //
    // Total charactes amount is thus at least
    // seven characters. Example with string 'A':
    // $1\r\nA\r\n
    //
    // If the character amount is less than seven,
    // there is somthing wrong with the message.
    let byte_amount    = input.len();
    let message_length = input_characters.len();

    if message_length < MIN_MESSAGE_LENGTH {

        println!(
            "The message length should be at least {} characters, but only {} characters found.",
            MIN_MESSAGE_LENGTH,
            message_length
        );

        return error_result;
    }

    // The first byte should be a dollar sign
    // Let's confirm this, and after that
    // we will detect the length of the string
    // by parsing the subsequent digit
    let initial_character = input_characters[0];

    if initial_character != INITIAL_CHARACTER {

        println!("The first character of the input should be '$', now it is {}", initial_character);
        return error_result;

    }

    // Second RN should be at the end
    if !is_rn_at_index_as_char(&input_characters, message_length - 2) {
        
        println!("The two last characters are not the expected \\r and \\n");
        return error_result;

    }

    println!("\nThe input ends with the expected \\r\\n sequence\n\n");

    let mut length_buffer = Vec::<u8>::with_capacity(32);
    let mut first_rn_location: usize = 0;

    // First RN search
    // While looking for the first `\r\n` sequence,
    // We are collecting all the bytes, which we are
    // later using to form an integer.
    // The bytes should contain only digits, with one exception:
    // - The first byte can be a minus sign.
    //   In this case, the subsequent byte should always `1`, and there
    //   should be not more bytes representing digit values after that.
    //   The input should in this case be exactly seven characters long:
    //   ```
    //   $-1\r\n\r\n
    //   ```

    println!("CR_CHARACTER: {:x}, LF_CHARACTER: {:x}", CR_CHARACTER as u32, LF_CHARACTER as u32);

    if CR_CHARACTER.is_control() {
        println!("CR_CHARACTER is a control character");
    }

    for (
        index,
        &character
    ) in enumerate(&input_characters)
        .skip(1)
    {
        if is_rn_at_index_as_char(&input_characters, index) {
            first_rn_location = index;
            println!("Found the first \\r\\n sequence at index {}", index);
            break;
        }

        if character.is_digit(10) || character == '-' && index == 1 {
            println!("Index {}: character is a number", index);
            length_buffer.push(character as u8);
            continue;
        }

        println!("We should not be here. Index {}: 0x{:x}", index, character as u32);
        return error_result;
    }


    // If we are here, it means that we have found the first `\r\n` sequence,
    // and we have collected all the bytes representing the length of the string.
    // -
    // Let's check the only edge case, which is `-1`
    if length_buffer[0] == b'-' {

        if length_buffer.len() != 2 || length_buffer[1] != b'1' {
            println!(
                "The only valid negative length is -1, but the length field is {}",
                String::from_utf8_lossy(&length_buffer)
            );

            return error_result;
        }

        println!("The length field is -1, indicating a null bulk string");

        return error_result;
    }

    // Now, let's parse the bytes into an integer
    let claimed_bulk_string_length = integer_from_digit_bytes(&length_buffer);
    let string_content_start_index = first_rn_location + 2;
    let string_content_end_index   = string_content_start_index + claimed_bulk_string_length as usize;

    let mut bulk_string_characters = Vec::<char>::with_capacity(claimed_bulk_string_length.try_into().unwrap());
    
    // The string content end index should be at the third last position,
    // only followed by the terminating CRLF sequence
    if string_content_end_index != message_length - 2 {

        println!(
            "The claimed end index of the string content is {}, which should be two less than the last index. The actual end index is {}",
            string_content_end_index,
            message_length
        );

        // Attempt to parse the string content, even if the claimed length is wrong.
        // Begin from the start index, and read until the terminating `\r\n` sequence.

    }

    println!(
        "String content should start at index {}, and end at index {}\n\n",
        string_content_start_index,
        string_content_end_index
    );

    for (
        index,
        character
    ) in enumerate(&input_characters)
        .skip(string_content_start_index)
    {
        println!("Index {}: {} - 0x{:x}", index, character, *character as u32);
        if CR_CHARACTER == *character && is_rn_at_index_as_char(
            &input_characters,
            index
        ) {
            break;
        }

        bulk_string_characters.push(*character);
    }
    
    // Measured length
    let string_content = bulk_string_characters.into_iter().collect::<String>();
             
    println!("The string content: '{}'", string_content);

    // Finally, let's construct a proper BulkString result
    BulkStringResult {
        length:  claimed_bulk_string_length,
        content: string_content                                                                                               
    }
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
#[macro_use]
mod tests {

    use super::*;
    use parameterized::parameterized;

    const TEST_INPUT: [u8; 7] = [BULK_STRING_INITIAL, 3, R, N, b'A', R, N];

    #[test]
    fn is_rn_at_index_given_correct_locations_should_return_true() {


        // First \r\n location is at 2
        assert!(is_rn_at_index(&TEST_INPUT, 2));

        // Second \r\n location is at 5
        assert!(is_rn_at_index(&TEST_INPUT, 5));

    }

    #[test]
    fn is_rn_at_index_given_first_location_should_return_false() {

        // Tests the wrong index at the beginning
        assert!(!is_rn_at_index(&TEST_INPUT, 0));

    }

    #[test]
    fn is_rn_at_index_given_last_location_should_return_false() {

        // Tests the wrong index at the end,
        // Should be safe to test at the end, since
        // the second characters overflow will be
        // read with array::get()
        assert!(!is_rn_at_index(&TEST_INPUT, TEST_INPUT.len()));

    }

    //////////////////////////////////////////////////////////////////////////////////
    //
    // Unit tests for the integer_from_digit_bytes function
    //
    //////////////////////////////////////////////////////////////////////////////////

    #[parameterized(
        input = {
            /* `1` */           vec![b'1'],
            /* `12` */          vec![b'1', b'2'],
            /* `123` */         vec![b'1', b'2', b'3'],
            /* `1_234` */       vec![b'1', b'2', b'3', b'4'],
            /* `12_345` */      vec![b'1', b'2', b'3', b'4', b'5'],
            /* `123_456` */     vec![b'1', b'2', b'3', b'4', b'5', b'6'],
            /* `1_234_567` */   vec![b'1', b'2', b'3', b'4', b'5', b'6', b'7'],
            /* `12_345_678` */  vec![b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8'],
            /* `512_000_000` */ vec![b'5', b'1', b'2', b'0', b'0', b'0', b'0', b'0', b'0']
        },
        expected = {
            1,
            12,
            123,
            1234,
            12345,
            123456,
            1234567,
            12345678,
            512000000
        }
    )]
    fn integer_from_digit_bytes_given_positive_digits_should_return_correct_integer(
        input:    Vec<u8>,
        expected: i32
    ) {
        let integer_result = integer_from_digit_bytes(&input);

        println!("Integer result: {}", integer_result);
        assert_eq!(integer_result, expected);
    }

    #[test]
    fn integer_from_digit_bytes_given_double_too_large_input_should_return_max_integer() {
        let integer_result = integer_from_digit_bytes(&vec![b'1', b'0', b'2', b'4', b'0', b'0', b'0', b'0', b'0', b'0']);

        println!("Integer result: {}", integer_result);
        assert_eq!(integer_result, 512_000_000);
    }

    #[test]
    fn integer_from_digit_bytes_given_one_too_large_input_should_return_max_integer() {
        let integer_result = integer_from_digit_bytes(&vec![b'5', b'1', b'2', b'0', b'0', b'0', b'0', b'0', b'1']);

        println!("Integer result: {}", integer_result);
        assert_eq!(integer_result, 512_000_000);
    }

    //////////////////////////////////////////////////////////////////////////////////
    //
    // Unit tests: **string_from_utf8_codepoints**
    //
    //////////////////////////////////////////////////////////////////////////////////

    #[test]
    fn string_from_utf8_codepoints_given_valid_codepoints_should_return_correct_string() {
        let codepoints: Vec<u32> = vec![b'H' as u32, b'e' as u32, b'l' as u32, b'l' as u32, b'o' as u32];
        let string_result = string_from_utf8_codepoints(codepoints);

        assert_eq!(string_result, "Hello");
    }

    //////////////////////////////////////////////////////////////////////////////////
    //
    // Unit tests: **parse**
    //
    //////////////////////////////////////////////////////////////////////////////////

    #[test]
    fn parse_given_valid_serialized_bulk_string_should_return_correct_string() {
        let input_bytes = [b'$', b'3', b'\r', b'\n', b'A', b'b', b'c', b'\r', b'\n'];
        let bulk_string_result = parse_bulk(&input_bytes);

        assert_eq!(
            bulk_string_result,
            BulkStringResult {
                length:  3,
                content: "Abc".to_string()
            }
        );
    }

}
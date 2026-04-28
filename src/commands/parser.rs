use std::str::Utf8Error;
use crate::commands::common::{serialize_integer, ByteSliceRef, KiloByteSlice, CR, CR_CHARACTER, LF, LF_CHARACTER};
//use crate::commands::parser::RespError::{ParserPositionError, Utf8Error};



pub type RespInteger = i64;

pub type BufferSplit<'a> = (usize, usize, &'a str);

//pub type RespResult<'a> = Result<(usize, BufferSplit<'a>), RespError>;
pub type RespResult<'a> = Result<(usize, RespBufferSplit<'a>), RespError>;
type ParserFn    = fn(ByteSliceRef, usize) -> RespResult;

#[derive(Debug)]
pub enum RespError {
    IntegerParseError(String),
    BadArraySize(i64),
    BadSize(i64),
    UnknownInitialByte(u8),
    UndefinedError,
    RespUtf8Error(usize, String),
    ParserPositionError(usize, String)
}


#[derive(Debug, PartialEq, Clone)]
pub enum RespBufferSplit<'a> {
    Integer(&'a str),
    String(&'a str),
    BulkString(&'a str),
    Array(Vec<RespBufferSplit<'a>>),
    Error(BufferSplit<'static>),
    NullBulkString,
    NullArray,
}

#[derive(PartialEq, Clone)]
pub enum RespType<'a> {
    Error(ByteSliceRef<'a>),
    String(ByteSliceRef<'a>),
    Integer(RespInteger),
    BulkString(ParserFn),
    Array(ParserFn, Vec<RespType<'a>>),
    NullBulkString,
    NullArray,
    Undefined,
    UndefinedError,
}

pub fn is_rn_at_index_as_char(input: &[char], index: usize) -> bool {

    let first_character = input[index];
    let does_first_match = CR_CHARACTER == first_character;

    if let Some(lf_value) = input.get(index + 1) {

        let does_second_match =
             LF_CHARACTER == *lf_value;

        return does_first_match
            && does_second_match;

    }

    false
}

pub fn is_index_at_crlf(input: ByteSliceRef, position: usize) -> bool {

    input.len() > position + 1
        &&
    CR == input[position]
        &&
    LF == input[position + 1]

}

pub fn parse_bytes_to_utf8str(
    bytes:              ByteSliceRef,
    original_position:  usize,
    buffer_index:       usize,
) -> Result<(usize, (usize, usize, &str)), RespError>
{
    // Now we have the given position and
    // this position.
    // Let's deseralize the content between the positions.
    // We should now return the new position AFTER the CRLF
    // bytes, so that the next word parser won't stop
    // immediately there, rather, we'll begin at the
    // first byte of the next value, be it an integer or a string.
    // -
    // Step #1
    // Deserialize the content
    let content_view = &bytes[original_position..buffer_index];
    let new_position = buffer_index + 2;

    // Step #2
    // Return the result:
    // The String content of the buffer\t\n?
    // ^                               ^   ^
    // |__Position (Beginning)         |   |__ New position (After CRLF)
    //                                 |__ Buffer index (End)
    //
    // We will return
    // - new position (After CRLF)
    // - position (Beginning)
    // - buffer index (End)
    // - content (&str - a view of the buffer as a Utf8 encoded string)
    match str::from_utf8(content_view) {
        Ok(content) => {
            println!(
                "ParseWord: result: '{}', [{}..{}] new position: {}",
                content,
                original_position,
                buffer_index,
                new_position
            );

            Ok(
                (new_position,
                 (original_position, buffer_index, content)
                )
            )
        },
        Err(error) => Err(
            RespError::RespUtf8Error(buffer_index, error.to_string())
        )
    }
}


/// The parser works as follows:
/// It begins to collect characters
/// from the position it is given,
/// until CRLF is reached
///
/// ## Handled exceptional cases:
///
/// | Description                      | How to handle                       |
/// | ---------------------------------|-------------------------------------|
/// | End is reached without CRLF      | BadEndingError with collected data  |
/// | No data before CRLF              | Return empty string                 |
/// | Position is in the middle of CRLF| ParserPositionError                 |
/// | Position is beyond source length | ParserPositionError                 |
///
/// # Arguments
///
/// *  `buffer` &[u8]
/// *  `position` usize
///
pub fn parse_word(buffer: ByteSliceRef, position: usize) -> Result<(usize, BufferSplit), RespError> {
    // Check that the position is not beyond the
    // boundaries of the byte slice
    let buffer_byte_count = buffer.len();
    if position >= buffer_byte_count {
        return Err(
            RespError::ParserPositionError(
                position,
                format!(
                    "Position {} exceeds the buffer size {}",
                    position,
                    buffer_byte_count
                )
            )
        );
    }

    // Check if the position is at LF
    if buffer[position] == LF {
        println!(
            "ParseWord: the buffer pointer points at line feed: '\n', position {}",
            position,
        );
        return Err(
            RespError::ParserPositionError(
                position,
                format!(
                    "Position {} points to a line feed '\n'",
                    position
                )
            )
        );
    }

    // Check if the position is at the CR,
    // If so, return the position and an empty string
    if is_index_at_crlf(buffer, position) {
        let new_position = position + 2;
        println!(
            "ParseWord: Empty result: '', position {} new position: {}",
            position,
            new_position
        );
        return Ok(
            (new_position,
                (position, position, "")
            )
        );
    }

    // Scan until the upcoming CRLF
    // or the end of the slice is reached
    for buffer_index in position..buffer_byte_count {
        if is_index_at_crlf(buffer, buffer_index) {
            // Now we have bound the word delimiter - CRLF.
            // Let's deserialize the content between the positions.
            // We should now return the new position AFTER the CRLF
            // bytes, so that the next word parser won't stop
            // immediately there, rather, we'll begin at the
            // first byte of the next value, be it an integer or a string.
            return parse_bytes_to_utf8str(buffer, position, buffer_index)
                .and_then(
                    |(new_position,
                         (position, buffer_index, content)
                     )| {
                        Ok((new_position,
                            (position, buffer_index, content)
                        ))
                    });
        }
    }

    // If we are here, and there is some kind of parsing error,
    // or we have not received all bytes.
    // In this case, we should have a stateful stream reader
    // so that we are able to receive more chunks

    Err(
        RespError::ParserPositionError(
            position,
            format!(
                "Position {} exceeds the buffer character count{}",
                position,
                buffer_byte_count
            )
        )
    )
}

pub fn parse_string(bytes: ByteSliceRef, position: usize) -> RespResult {
    Ok(
        parse_word(bytes, position)
            .map(|(new_position, (_, _, content))| {
                return (new_position, RespBufferSplit::String(content));
            })?
    )
}

pub fn parse_bulk_string(bytes: ByteSliceRef, position: usize) -> RespResult {
    match parse_integer(bytes, position) {
        Ok((new_position, bulk_string_length)) => {
            if bulk_string_length == -1 {
                return Ok((new_position, RespBufferSplit::NullBulkString));
            }

            // We have the length of the bulk string,
            // We are making the assumption that the length that
            // We parsed is trustworthy -
            // Let's parse the content directly by applying the
            // using `new_position` as the starting point, and
            // we are reading exaclty `length` bytes into our source.
            parse_bytes_to_utf8str(
                bytes,
                new_position,
                new_position + bulk_string_length as usize,
            ).and_then(|(new_position, (_, _, content))| {
                Ok((new_position, RespBufferSplit::BulkString(content)))
            })
        }
        Err(error) => Err(error),
    }
}

pub fn parse_integer(bytes: ByteSliceRef, position: usize) -> Result<(usize, RespInteger), RespError> {
   match parse_word(bytes, position) {
       Ok((new_position, (_, _, word))) => {
           match word.parse::<i64>() {
               Ok(integer) => Ok(
                   (new_position, integer)
               ),
               Err(error) => Err(
                   RespError::IntegerParseError(error.to_string())
               ),
           }
       }
       Err(error) => Err(error)
   }
}

fn parse_resp_integer(bytes: ByteSliceRef, position: usize) -> RespResult {
    match parse_integer(bytes, position) {
        Ok((new_position, _)) => {
            parse_bytes_to_utf8str(
                bytes,
                position,
                new_position - 2,
            ).and_then(|(new_position, (_, _, content))| {
                Ok((new_position, RespBufferSplit::Integer(content)))
            })
        },
        Err(error) => Err(error)
    }
}

pub fn parse_array(bytes: ByteSliceRef, position: usize) -> RespResult {
    match parse_integer(bytes, position) {
        Ok((new_position, array_length)) => {
            println!(
                "ParseArray: array element amount: {}, new position: {}",
                array_length,
                new_position
            );

            if array_length == -1 {
                return Ok((new_position, RespBufferSplit::NullArray));
            }

            if array_length == 0 {
                return Err(RespError::BadArraySize(array_length));
            }

            let mut array_contents = Vec::<RespBufferSplit>::with_capacity(array_length as usize);

            let mut upcoming_position = new_position;
            for _ in 0..array_length {
                let resp_result = parse(bytes, upcoming_position);
                match resp_result {
                    Ok((new_position, resp_buffer_split)) => {
                        upcoming_position = new_position;
                        array_contents.push(resp_buffer_split)
                    },
                    Err(error) => return Err(error),
                }
            }

            Ok((upcoming_position, RespBufferSplit::Array(array_contents)))
        },
        Err(error) => Err(error)
    }
}


pub fn parse(bytes: ByteSliceRef, position: usize) -> RespResult {

    let resp_data_type_byte = bytes[position];

    let new_position = position + 1;
    match resp_data_type_byte {
        b'-' => parse_string(bytes, new_position),
        b'+' => parse_string(bytes, new_position),
        b':' => parse_resp_integer(bytes, new_position),
        b'$' => parse_bulk_string(bytes, new_position),
        b'*' => parse_array(bytes, new_position),
        _    => Err(RespError::UndefinedError),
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
mod tests {
    use super::*;

    #[test]
    fn parse_integer_should_parse_integer_correctly() {
        let input = [b':', b'1', b'0', b'2', b'4', b'\r', b'\n'];

        let (position, result_buffer_split) = parse(input.as_ref(), 0).unwrap();

        //let result_buffer_split: RespBufferSplit<&str> = result.1;
        println!("{:?}", result_buffer_split);
        assert_eq!(position, 7);
        assert_eq!(
            result_buffer_split,
            RespBufferSplit::Integer("1024")
            //[b'1', b'2', b'3', b'4', b'5', b'6', b'7', 0, 0, 0]
        );
    }

    #[test]
    fn parse_bulk_integer_should_parse_correctly() {
        let input = [b'$', b'3', b'\r', b'\n', b'H', b'e', b'y', b'\r', b'\n'];

        let (position, result_buffer_split) = parse(input.as_ref(), 0).unwrap();

        println!("{:?}", result_buffer_split);
        assert_eq!(position, 9);
        assert_eq!(
            result_buffer_split,
            RespBufferSplit::BulkString("Hey")
        );
    }

    #[test]
    fn parse_array_should_parse_correctly() {
        let input = [
            b'*', b'2', b'\r', b'\n',
            b'$', b'4', b'\r', b'\n', b'E', b'C', b'H', b'O', b'\r', b'\n',
            b'$', b'3', b'\r', b'\n', b'H', b'e', b'y', b'\r', b'\n'
        ];

        let (position, result_buffer_split) = parse(input.as_ref(), 0).unwrap();

        println!("{:?}", result_buffer_split);
        assert_eq!(position, 23);
        assert_eq!(
            result_buffer_split,
            RespBufferSplit::Array(vec![
                RespBufferSplit::BulkString("ECHO"),
                RespBufferSplit::BulkString("Hey")
            ])
        );
    }
}




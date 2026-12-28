/// The letters with the codes from 0x80. The codes without a letter are `None`.
const FROM_0X80: [Option<char>; 32] = [
    Some('€'),
    None,
    Some('‚'),
    Some('ƒ'),
    Some('„'),
    Some('…'),
    Some('†'),
    Some('‡'),
    Some('ˆ'),
    Some('‰'),
    Some('Š'),
    Some('‹'),
    Some('Œ'),
    None,
    Some('Ž'),
    None,
    None,
    Some('‘'),
    Some('’'),
    Some('“'),
    Some('”'),
    Some('•'),
    Some('–'),
    Some('—'),
    Some('˜'),
    Some('™'),
    Some('š'),
    Some('›'),
    Some('œ'),
    None,
    Some('ž'),
    Some('Ÿ'),
];

/// A question mark for letters that Windows-1252 does not have.
pub(super) fn code_of(letter: char) -> u8 {
    if let Some(i) = FROM_0X80.iter().position(|&l| l == Some(letter)) {
        return 0x80 + i as u8;
    }
    match u8::try_from(letter) {
        Ok(code) if !(0x80..0xA0).contains(&code) => code,
        _ => b'?',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_the_codes_of_windows_1252() {
        let codes: Vec<u8> = "Aü€„“’–œŸ".chars().map(code_of).collect();
        let expected = [0x41, 0xFC, 0x80, 0x84, 0x93, 0x92, 0x96, 0x9C, 0x9F];
        assert_eq!(codes, expected);
        assert_eq!(['Ω', '\u{80}'].map(code_of), [b'?'; 2]);
    }
}

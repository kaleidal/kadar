const START_CODE: [u8; 4] = [0, 0, 0, 1];

/// An RBSP bit writer with Exp-Golomb coding.
#[derive(Default)]
pub struct Writer {
    bytes: Vec<u8>,
    length: usize,
}

impl Writer {
    pub fn bits(&mut self, count: u32, value: u32) {
        for bit in (0..count).rev() {
            if self.length.is_multiple_of(8) {
                self.bytes.push(0);
            }
            let last = self.bytes.last_mut().expect("a partial byte is open");
            *last |= (((value >> bit) & 1) as u8) << (7 - self.length % 8);
            self.length += 1;
        }
    }

    pub fn flag(&mut self, value: bool) {
        self.bits(1, u32::from(value));
    }

    pub fn ue(&mut self, value: u32) {
        let coded = u64::from(value) + 1;
        let length = u64::BITS - coded.leading_zeros();
        self.bits(length - 1, 0);
        for bit in (0..length).rev() {
            self.bits(1, ((coded >> bit) & 1) as u32);
        }
    }

    pub fn se(&mut self, value: i32) {
        let mapped = if value > 0 {
            2 * value.unsigned_abs() - 1
        } else {
            2 * value.unsigned_abs()
        };
        self.ue(mapped);
    }

    /// Ends the RBSP with a stop bit and zero padding up to the next byte.
    pub fn trailing(&mut self) {
        self.flag(true);
        while !self.length.is_multiple_of(8) {
            self.flag(false);
        }
    }
}

/// Annex B NAL units ready to be handed to the driver as a packed header.
#[derive(Default)]
pub struct Packed {
    pub bytes: Vec<u8>,
    pub bit_length: u32,
}

impl Packed {
    pub fn push(&mut self, header: &[u8], payload: Writer) {
        self.bytes.extend_from_slice(&START_CODE);
        self.bytes.extend_from_slice(header);
        let mut zeros = 0;
        for &byte in &payload.bytes {
            if zeros >= 2 && byte <= 3 {
                self.bytes.push(3);
                zeros = 0;
            }
            zeros = if byte == 0 { zeros + 1 } else { 0 };
            self.bytes.push(byte);
        }
        let padding = (8 - payload.length % 8) % 8;
        self.bit_length = (self.bytes.len() * 8 - padding) as u32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_golomb_codes() {
        let mut writer = Writer::default();
        writer.ue(0);
        writer.ue(1);
        writer.ue(4);
        writer.se(1);
        writer.se(-1);
        writer.se(4);
        assert_eq!(writer.length, 1 + 3 + 5 + 3 + 3 + 7);
        assert_eq!(writer.bytes, [0b1010_0010, 0b1010_0110, 0b0010_0000]);
    }

    #[test]
    fn escapes_start_code_emulation() {
        let mut payload = Writer::default();
        for byte in [0, 0, 1, 0, 0, 0, 0, 0, 4] {
            payload.bits(8, byte);
        }
        let mut packed = Packed::default();
        packed.push(&[0x40, 0x01], payload);
        assert_eq!(
            packed.bytes,
            [0, 0, 0, 1, 0x40, 0x01, 0, 0, 3, 1, 0, 0, 3, 0, 0, 3, 0, 4]
        );
        assert_eq!(packed.bit_length, 18 * 8);
    }

    #[test]
    fn unaligned_payload_reports_exact_length() {
        let mut payload = Writer::default();
        payload.bits(11, 0x5ff);
        let mut packed = Packed::default();
        packed.push(&[0x65], payload);
        assert_eq!(packed.bytes, [0, 0, 0, 1, 0x65, 0xbf, 0xe0]);
        assert_eq!(packed.bit_length, 6 * 8 + 3);
    }
}

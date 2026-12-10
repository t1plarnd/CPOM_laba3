
const M: usize = 233;
const WORDS: usize = 4;
const POLY_WORDS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldElement {
    pub words: [u64; WORDS],
}

impl FieldElement {
    pub fn zero() -> Self {
        Self { words: [0; WORDS] }
    }

    pub fn one() -> Self {
        let mut result = Self::zero();
        result.words[0] = 1;
        result
    }

    pub fn from_u64(value: u64) -> Self {
        let mut result = Self::zero();
        result.words[0] = value;
        result
    }

    fn get_bit(&self, bit: usize) -> bool {
        let word = bit / 64;
        let position = bit % 64;

        (self.words[word] & (1u64 << position)) != 0
    }

    fn set_bit(value: &mut [u64; POLY_WORDS], bit: usize) {
        value[bit / 64] ^= 1u64 << (bit % 64);
    }

    fn polynomial_get_bit(value: &[u64; POLY_WORDS], bit: usize) -> bool {
        (value[bit / 64] & (1u64 << (bit % 64))) != 0
    }

    fn polynomial_degree(value: &[u64; POLY_WORDS]) -> i32 {
        for i in (0..POLY_WORDS).rev() {
            if value[i] != 0 {
                return (i * 64 + 63 - value[i].leading_zeros() as usize) as i32;
            }
        }

        -1
    }

    fn polynomial_shift_xor(
        target: &mut [u64; POLY_WORDS],
        source: &[u64; POLY_WORDS],
        shift: usize,
    ) {
        let word_shift = shift / 64;
        let bit_shift = shift % 64;

        for i in 0..POLY_WORDS {
            let position = i + word_shift;

            if position < POLY_WORDS {
                target[position] ^= source[i] << bit_shift;
            }

            if bit_shift != 0 && position + 1 < POLY_WORDS {
                target[position + 1] ^= source[i] >> (64 - bit_shift);
            }
        }
    }

    fn polynomial_mod(value: &mut [u64; POLY_WORDS]) {
        for degree in (M..POLY_WORDS * 64).rev() {
            if Self::polynomial_get_bit(value, degree) {
                Self::set_bit(value, degree);

                let shift = degree - M;

                Self::set_bit(value, shift);
                Self::set_bit(value, shift + 1);
                Self::set_bit(value, shift + 4);
                Self::set_bit(value, shift + 9);
            }
        }
    }

    pub fn from_hex(value: &str) -> Result<Self, String> {
        let mut text = value.trim();

        if text.starts_with("0x") || text.starts_with("0X") {
            text = &text[2..];
        }

        if text.is_empty() {
            return Err("Empty hexadecimal number".to_string());
        }

        if text.len() > 59 {
            return Err("Number exceeds 233 bits".to_string());
        }

        let mut result = Self::zero();

        for (i, character) in text.chars().rev().enumerate() {
            let digit = match character.to_digit(16) {
                Some(value) => value,
                None => return Err("Invalid hexadecimal digit".to_string()),
            };

            for j in 0..4 {
                if (digit & (1 << j)) != 0 {
                    let bit = i * 4 + j;

                    if bit >= M {
                        return Err("Number exceeds 233 bits".to_string());
                    }

                    result.words[bit / 64] |= 1u64 << (bit % 64);
                }
            }
        }

        Ok(result)
    }

    pub fn from_bits(bits: &str) -> Result<Self, String> {
        let bits = bits.trim();

        if bits.len() != M {
            return Err("Input must contain exactly 233 bits".to_string());
        }

        let mut result = Self::zero();

        for (i, character) in bits.chars().rev().enumerate() {
            if character == '1' {
                result.words[i / 64] |= 1u64 << (i % 64);
            } else if character != '0' {
                return Err("Input must contain only 0 and 1".to_string());
            }
        }

        Ok(result)
    }

    pub fn to_bits(&self) -> String {
        let mut result = String::new();

        for i in (0..M).rev() {
            if self.get_bit(i) {
                result.push('1');
            } else {
                result.push('0');
            }
        }

        result
    }

    pub fn to_hex(&self) -> String {
        let mut result = String::new();

        for i in (0..59).rev() {
            let mut digit = 0u8;

            for j in 0..4 {
                let bit = i * 4 + j;

                if bit < M && self.get_bit(bit) {
                    digit |= 1 << j;
                }
            }

            result.push(
                char::from_digit(digit as u32, 16)
                    .unwrap()
                    .to_ascii_uppercase()
            );
        }

        let result = result.trim_start_matches('0');

        if result.is_empty() {
            "0".to_string()
        } else {
            result.to_string()
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut result = Self::zero();

        for i in 0..WORDS {
            result.words[i] = self.words[i] ^ other.words[i];
        }

        result
    }

    pub fn multiply(&self, other: &Self) -> Self {
        let mut product = [0u64; POLY_WORDS];

        for i in 0..M {
            if self.get_bit(i) {
                for j in 0..M {
                    if other.get_bit(j) {
                        Self::set_bit(&mut product, i + j);
                    }
                }
            }
        }

        Self::polynomial_mod(&mut product);

        let mut result = Self::zero();

        for i in 0..WORDS {
            result.words[i] = product[i];
        }

        result
    }

    pub fn square(&self) -> Self {
        let mut product = [0u64; POLY_WORDS];

        for i in 0..M {
            if self.get_bit(i) {
                Self::set_bit(&mut product, i * 2);
            }
        }

        Self::polynomial_mod(&mut product);

        let mut result = Self::zero();

        for i in 0..WORDS {
            result.words[i] = product[i];
        }

        result
    }

    pub fn power(&self, exponent: &Self) -> Self {
        let mut result = Self::one();

        for i in (0..M).rev() {
            result = result.square();

            if exponent.get_bit(i) {
                result = result.multiply(self);
            }
        }

        result
    }

    fn polynomial_is_one(value: &[u64; POLY_WORDS]) -> bool {
        if value[0] != 1 {
            return false;
        }

        for i in 1..POLY_WORDS {
            if value[i] != 0 {
                return false;
            }
        }

        true
    }

    pub fn inverse(&self) -> Result<Self, String> {
        if *self == Self::zero() {
            return Err("Zero has no multiplicative inverse".to_string());
        }

        let mut u = [0u64; POLY_WORDS];
        let mut v = [0u64; POLY_WORDS];
        let mut g1 = [0u64; POLY_WORDS];
        let mut g2 = [0u64; POLY_WORDS];

        Self::set_bit(&mut u, 233);
        Self::set_bit(&mut u, 9);
        Self::set_bit(&mut u, 4);
        Self::set_bit(&mut u, 1);
        Self::set_bit(&mut u, 0);

        for i in 0..WORDS {
            v[i] = self.words[i];
        }

        g2[0] = 1;

        while !Self::polynomial_is_one(&v) {
            if Self::polynomial_degree(&v) < 0 {
                return Err("Inverse does not exist".to_string());
            }

            let mut shift =
                Self::polynomial_degree(&u) -
                Self::polynomial_degree(&v);

            if shift < 0 {
                let temp = u;
                u = v;
                v = temp;

                let temp = g1;
                g1 = g2;
                g2 = temp;

                shift =
                    Self::polynomial_degree(&u) -
                    Self::polynomial_degree(&v);
            }

            Self::polynomial_shift_xor(
                &mut u,
                &v,
                shift as usize
            );

            Self::polynomial_shift_xor(
                &mut g1,
                &g2,
                shift as usize
            );
        }

        Self::polynomial_mod(&mut g2);

        let mut result = Self::zero();

        for i in 0..WORDS {
            result.words[i] = g2[i];
        }

        result.words[3] &= (1u64 << 41) - 1;

        Ok(result)
    }

    pub fn trace(&self) -> u8 {
        let mut result = Self::zero();
        let mut current = *self;

        for _ in 0..M {
            result = result.add(&current);
            current = current.square();
        }

        (result.words[0] & 1) as u8
    }
}
    
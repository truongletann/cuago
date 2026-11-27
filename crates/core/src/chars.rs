//! Bảng ký tự tiếng Việt: ghép (chữ gốc + dấu mũ/móc + dấu thanh) ⇄ ký tự Unicode dựng sẵn (NFC).

/// Dấu phụ gắn vào chữ cái (không phải dấu thanh).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    None,
    /// â ê ô
    Hat,
    /// ă
    Breve,
    /// ơ ư
    Horn,
    /// đ
    Bar,
}

/// Dấu thanh, theo thứ tự cột trong bảng `VOWELS`.
pub const TONE_NONE: u8 = 0;
pub const TONE_SAC: u8 = 1;
pub const TONE_HUYEN: u8 = 2;
pub const TONE_HOI: u8 = 3;
pub const TONE_NGA: u8 = 4;
pub const TONE_NANG: u8 = 5;

/// Mỗi hàng: một nguyên âm với 6 thanh (không, sắc, huyền, hỏi, ngã, nặng).
const VOWELS: [(char, Mark, [char; 6]); 12] = [
    ('a', Mark::None, ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
    ('a', Mark::Breve, ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('a', Mark::Hat, ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', Mark::None, ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('e', Mark::Hat, ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', Mark::None, ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', Mark::None, ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('o', Mark::Hat, ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('o', Mark::Horn, ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', Mark::None, ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('u', Mark::Horn, ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', Mark::None, ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

pub fn is_vowel(base: char) -> bool {
    matches!(base, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Ghép chữ gốc (a–z thường) + dấu phụ + thanh thành 1 ký tự thường.
pub fn compose(base: char, mark: Mark, tone: u8) -> char {
    if base == 'd' && mark == Mark::Bar {
        return 'đ';
    }
    for (b, m, row) in VOWELS {
        if b == base && m == mark {
            return row[tone as usize];
        }
    }
    base
}

/// Tách 1 ký tự (thường hoặc hoa) thành (chữ gốc thường, dấu phụ, thanh, là chữ hoa).
pub fn decompose(c: char) -> Option<(char, Mark, u8, bool)> {
    let upper = c.is_uppercase();
    let lower = c.to_lowercase().next()?;
    if lower == 'đ' {
        return Some(('d', Mark::Bar, TONE_NONE, upper));
    }
    if lower.is_ascii_lowercase() {
        return Some((lower, Mark::None, TONE_NONE, upper));
    }
    for (b, m, row) in VOWELS {
        if let Some(t) = row.iter().position(|&x| x == lower) {
            return Some((b, m, t as u8, upper));
        }
    }
    None
}

pub fn to_upper(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

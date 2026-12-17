//! Keyboard shortcuts shared by the UI and the tests.
//!
//! The UI translates a platform key into [`KeyId`]. Mode decides which
//! letters and function keys are active, matching classic Calculator.

use super::statistics::Stat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Standard,
    Scientific,
    Programmer,
    Statistics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    History,
    Units,
    Date,
    Mortgage,
    Lease,
    Mpg,
    LitersPer100,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Mods {
    pub const NONE: Self = Self {
        ctrl: false,
        alt: false,
        shift: false,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyId {
    Char(char),
    Enter,
    Escape,
    Backspace,
    Delete,
    Space,
    F(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Digit(u8),
    Dot,
    Add,
    Sub,
    Mul,
    Div,
    Equals,
    Clear,
    ClearEntry,
    Backspace,
    Negate,
    Sqrt,
    Recip,
    Percent,
    MemClear,
    MemRecall,
    MemStore,
    MemAdd,
    MemSub,
    SetMode(Mode),
    SetPanel(Panel),
    ToggleGrouping,
    Copy,
    PasteRequest,
    ClearHistory,
    Sin,
    Cos,
    Tan,
    Sinh,
    Cosh,
    Tanh,
    Ln,
    Log,
    Square,
    Cube,
    CubeRoot,
    Pow,
    YRoot,
    TenPow,
    Fact,
    Mod,
    Exp,
    Pi,
    ToggleFe,
    Dms,
    Int,
    LParen,
    RParen,
    ToggleInv,
    ToggleHyp,
    Degrees,
    Radians,
    Grads,
    And,
    Or,
    Xor,
    Not,
    Lsh,
    Rsh,
    Rol,
    Ror,
    Hex,
    Dec,
    Oct,
    Bin,
    Qword,
    Dword,
    Word,
    Byte,
    ToggleSelectedBit,
    AddDatum,
    ClearData,
    Stat(Stat),
}

pub fn map_key(mods: Mods, key: KeyId, mode: Mode) -> Option<Command> {
    if mods.ctrl || mods.alt {
        return map_modified(mods, key, mode);
    }
    map_plain(key, mode)
}

fn map_modified(mods: Mods, key: KeyId, mode: Mode) -> Option<Command> {
    if mods.alt && !mods.ctrl {
        return match key {
            KeyId::Char('1') => Some(Command::SetMode(Mode::Standard)),
            KeyId::Char('2') => Some(Command::SetMode(Mode::Scientific)),
            KeyId::Char('3') => Some(Command::SetMode(Mode::Programmer)),
            KeyId::Char('4') => Some(Command::SetMode(Mode::Statistics)),
            _ => None,
        };
    }
    if !mods.ctrl {
        return None;
    }
    let ch = match key {
        KeyId::Char(ch) => ch.to_ascii_lowercase(),
        KeyId::F(4) if !mods.shift => return Some(Command::SetPanel(Panel::None)),
        _ => return None,
    };
    if mods.shift {
        return match ch {
            'd' => Some(Command::ClearHistory),
            _ => None,
        };
    }
    let common = match ch {
        'c' => Some(Command::Copy),
        'v' => Some(Command::PasteRequest),
        'h' => Some(Command::SetPanel(Panel::History)),
        'u' => Some(Command::SetPanel(Panel::Units)),
        'e' => Some(Command::SetPanel(Panel::Date)),
        'l' => Some(Command::MemClear),
        'r' => Some(Command::MemRecall),
        'm' => Some(Command::MemStore),
        'p' => Some(Command::MemAdd),
        'q' => Some(Command::MemSub),
        _ => None,
    };
    if common.is_some() {
        return common;
    }
    if mode != Mode::Scientific {
        return None;
    }
    match ch {
        's' => Some(Command::Sinh),
        'o' => Some(Command::Cosh),
        't' => Some(Command::Tanh),
        'y' => Some(Command::YRoot),
        'b' => Some(Command::CubeRoot),
        'g' => Some(Command::TenPow),
        _ => None,
    }
}

fn map_plain(key: KeyId, mode: Mode) -> Option<Command> {
    match key {
        KeyId::Enter => return Some(Command::Equals),
        KeyId::Escape => return Some(Command::Clear),
        KeyId::Delete => return Some(Command::ClearEntry),
        KeyId::Backspace => return Some(Command::Backspace),
        KeyId::Space if mode == Mode::Programmer => return Some(Command::ToggleSelectedBit),
        KeyId::F(9) => return Some(Command::Negate),
        KeyId::F(n) => return map_fn(n, mode),
        KeyId::Char(_) => {}
        _ => return None,
    }
    let KeyId::Char(ch) = key else {
        return None;
    };
    match ch {
        '0'..='9' => return Some(Command::Digit(ch.to_digit(10).unwrap() as u8)),
        '.' => return Some(Command::Dot),
        '+' => return Some(Command::Add),
        '-' => return Some(Command::Sub),
        '*' => return Some(Command::Mul),
        '/' => return Some(Command::Div),
        '=' => return Some(Command::Equals),
        _ => {}
    }
    if mode == Mode::Programmer {
        return map_programmer_char(ch);
    }
    if matches!(ch, '(' | ')') && mode == Mode::Scientific {
        return Some(if ch == '(' {
            Command::LParen
        } else {
            Command::RParen
        });
    }
    match ch {
        '%' => Some(Command::Percent),
        '@' => Some(Command::Sqrt),
        'r' | 'R' => Some(Command::Recip),
        _ => None,
    }
    .or_else(|| {
        if mode == Mode::Scientific {
            map_scientific_char(ch)
        } else {
            None
        }
    })
}

fn map_fn(n: u8, mode: Mode) -> Option<Command> {
    match mode {
        Mode::Scientific => match n {
            3 => Some(Command::Degrees),
            4 => Some(Command::Radians),
            5 => Some(Command::Grads),
            _ => None,
        },
        Mode::Programmer => match n {
            5 => Some(Command::Hex),
            6 => Some(Command::Dec),
            7 => Some(Command::Oct),
            8 => Some(Command::Bin),
            12 => Some(Command::Qword),
            2 => Some(Command::Dword),
            3 => Some(Command::Word),
            4 => Some(Command::Byte),
            _ => None,
        },
        _ => None,
    }
}

fn map_programmer_char(ch: char) -> Option<Command> {
    match ch {
        'a'..='f' | 'A'..='F' => Some(Command::Digit(ch.to_digit(16).unwrap() as u8)),
        '%' => Some(Command::Mod),
        '(' => Some(Command::LParen),
        ')' => Some(Command::RParen),
        '&' => Some(Command::And),
        '|' => Some(Command::Or),
        '^' => Some(Command::Xor),
        '~' => Some(Command::Not),
        '<' => Some(Command::Lsh),
        '>' => Some(Command::Rsh),
        'j' | 'J' => Some(Command::Rol),
        'k' | 'K' => Some(Command::Ror),
        _ => None,
    }
}

fn map_scientific_char(ch: char) -> Option<Command> {
    match ch {
        'i' | 'I' => Some(Command::ToggleInv),
        'h' | 'H' => Some(Command::ToggleHyp),
        'd' | 'D' => Some(Command::Mod),
        's' | 'S' => Some(Command::Sin),
        'o' | 'O' => Some(Command::Cos),
        't' | 'T' => Some(Command::Tan),
        'n' | 'N' => Some(Command::Ln),
        'l' | 'L' => Some(Command::Log),
        ';' => Some(Command::Int),
        'm' | 'M' => Some(Command::Dms),
        'p' | 'P' => Some(Command::Pi),
        'v' | 'V' => Some(Command::ToggleFe),
        'x' | 'X' => Some(Command::Exp),
        'q' | 'Q' => Some(Command::Square),
        'y' | 'Y' => Some(Command::Pow),
        '#' => Some(Command::Cube),
        '!' => Some(Command::Fact),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(key: KeyId, mode: Mode) -> Option<Command> {
        map_key(Mods::NONE, key, mode)
    }

    #[test]
    fn modes_memory_and_editing() {
        let alt = Mods {
            ctrl: false,
            alt: true,
            shift: false,
        };
        assert_eq!(
            map_key(alt, KeyId::Char('2'), Mode::Standard),
            Some(Command::SetMode(Mode::Scientific))
        );
        let ctrl = Mods {
            ctrl: true,
            alt: false,
            shift: false,
        };
        assert_eq!(
            map_key(ctrl, KeyId::Char('l'), Mode::Standard),
            Some(Command::MemClear)
        );
        assert_eq!(
            map_key(ctrl, KeyId::Char('H'), Mode::Standard),
            Some(Command::SetPanel(Panel::History))
        );
        assert_eq!(
            map_key(
                Mods {
                    ctrl: true,
                    alt: false,
                    shift: true,
                },
                KeyId::Char('d'),
                Mode::Standard
            ),
            Some(Command::ClearHistory)
        );
        assert_eq!(plain(KeyId::Escape, Mode::Standard), Some(Command::Clear));
        assert_eq!(
            plain(KeyId::Delete, Mode::Standard),
            Some(Command::ClearEntry)
        );
        assert_eq!(plain(KeyId::F(9), Mode::Programmer), Some(Command::Negate));
        assert_eq!(
            plain(KeyId::Char('r'), Mode::Standard),
            Some(Command::Recip)
        );
        assert_eq!(
            plain(KeyId::Char('@'), Mode::Statistics),
            Some(Command::Sqrt)
        );
    }

    #[test]
    fn scientific_and_programmer_keys_depend_on_mode() {
        assert_eq!(
            plain(KeyId::Char('s'), Mode::Scientific),
            Some(Command::Sin)
        );
        assert_eq!(plain(KeyId::F(4), Mode::Scientific), Some(Command::Radians));
        assert_eq!(plain(KeyId::Char('s'), Mode::Standard), None);
        assert_eq!(plain(KeyId::F(5), Mode::Programmer), Some(Command::Hex));
        assert_eq!(plain(KeyId::F(4), Mode::Programmer), Some(Command::Byte));
        assert_eq!(
            plain(KeyId::Char('A'), Mode::Programmer),
            Some(Command::Digit(10))
        );
        assert_eq!(plain(KeyId::Char('A'), Mode::Scientific), None);
        assert_eq!(
            plain(KeyId::Space, Mode::Programmer),
            Some(Command::ToggleSelectedBit)
        );
        let ctrl = Mods {
            ctrl: true,
            alt: false,
            shift: false,
        };
        assert_eq!(
            map_key(ctrl, KeyId::Char('y'), Mode::Scientific),
            Some(Command::YRoot)
        );
        assert_eq!(
            map_key(ctrl, KeyId::F(4), Mode::Scientific),
            Some(Command::SetPanel(Panel::None))
        );
    }
}

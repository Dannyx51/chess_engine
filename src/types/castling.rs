use core::fmt;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct CastlingRights(pub u8);

impl CastlingRights {
    pub const NONE: Self = Self(0);
    pub const WK: u8 = 0b0001;
    pub const WQ: u8 = 0b0010;
    pub const BK: u8 = 0b0100;
    pub const BQ: u8 = 0b1000;

    #[inline(always)]
    pub const fn has(self, flag: u8) -> bool {
        (self.0 & flag) != 0
    }
    
    #[inline(always)]
    pub const fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }
}

impl fmt::Display for CastlingRights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        if self.0 == 0 {
            write!(f, "-")
        } else {
            let mut cstr = String::new();
            if self.0 & Self::WK == 1 {
                cstr.push_str("K");
            }
            if self.0 & Self::WQ == 1 {
                cstr.push_str("Q");
            }
            if self.0 & Self::BK == 1 {
                cstr.push_str("k");
            }
            if self.0 & Self::BQ == 1 {
                cstr.push_str("q");
            }
            write!(f, "{}", cstr)
        }
    }
}
//! Named fields keep existing palettes readable as new characters join.
use serde::{Deserialize, Serialize};

macro_rules! cast {
    ($($(#[$attr:meta])* $id:ident $key:ident $rgb:literal $part:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
        #[serde(rename_all="lowercase")]
        pub enum Character { $($(#[$attr])* $id),+ }

        #[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
        #[serde(default)]
        pub struct Crew {
            pub selected: Character,
            $($key: Option<u32>),+
        }
        impl Character {
            pub const ALL: &'static [Self] = &[$(Self::$id),+];
            pub fn name(self) -> &'static str { match self { $(Self::$id=>stringify!($id)),+ } }
            pub fn part(self) -> &'static str { match self { $(Self::$id=>$part),+ } }
            pub fn original(self) -> u32 { match self { $(Self::$id=>$rgb),+ } }
        }
        impl Crew {
            pub fn dye(self) -> Option<u32> { match self.selected { $(Character::$id=>self.$key),+ } }
            pub fn dyed(mut self, value:Option<u32>)->Self {
                match self.selected { $(Character::$id=>self.$key=value),+ }
                self
            }
        }
    }
}
cast! {
    #[default] Wisp wisp 0x273764 "Cape",
    Kip kip 0xff7824 "Scarf",
    Luma luma 0x487deb "Wings",
    Byte byte 0xf58236 "Sneakers",
    Puff puff 0xf7872d "Jacket",
    Sol sol 0xffaf21 "Sunlight",
}

impl Crew {
    pub fn pick(mut self, character: Character) -> Self {
        self.selected = character;
        self
    }
    pub fn color(self) -> u32 {
        self.dye().unwrap_or(self.selected.original())
    }
    pub fn valid(self) -> bool {
        Character::ALL
            .iter()
            .all(|&id| self.pick(id).color() <= super::super::tokens::color::RGB_MAX)
    }
}

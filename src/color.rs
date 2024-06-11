use sdl2::pixels::Color;

// instead of keeping track of the colors we call them A B C D so we can change the colors later on
pub enum FourColor {
    A, // red
    B, // yellow
    C, // green
    D, // blue
}

// here we define the colors
// IBM colorblind safe palette
impl Into<Color> for FourColor {
    fn into(self) -> Color {
        match self {
            FourColor::A => Color::RGB(100, 143, 255), // ultramarine 40
            FourColor::B => Color::RGB(220, 38, 127),  // magenta 50
            FourColor::C => Color::RGB(254, 97, 0),    // orange 40
            FourColor::D => Color::RGB(255, 176, 0),   // gold 20
        }
    }
}

// https://commons.wikimedia.org/wiki/File:Constellations,_equirectangular_plot.svg
pub fn cons_shorthand_to_color(shorthand: &str) -> FourColor {
    use FourColor::*;
    match shorthand {
        "And" => C, // Andromeda
        "Ant" => C, // Antila
        "Aps" => B, // Apus
        "Aqr" => D, // Aquarius
        "Aql" => A, // Aquila
        "Ara" => C, // Ara
        "Ari" => B, // Aries
        "Aur" => B, // Auriga
        "Boo" => A, // Bootes
        "Cae" => D, // Caelum
        "Cam" => C, // Camelopardalis
        "Cnc" => B, // Cancer
        "CVn" => C, // Canes Venatici
        "CMa" => A, // Canis Major
        "CMi" => D, // Canis Minor
        "Cap" => B, // Capricornus
        "Car" => D, // Carina
        "Cas" => D, // Cassiopeia
        "Cen" => B, // Centaurus
        "Cep" => B, // Cepheus
        "Cet" => C, // Cetus
        "Cha" => A, // Chamaeleon
        "Cir" => A, // Circinus
        "Col" => B, // Columba
        "Com" => D, // Coma Berenices
        "CrA" => D, // Corona Australis
        "CrB" => B, // Corona Borealis
        "Crv" => C, // Corvus
        "Crt" => D, // Crater
        "Cru" => A, // Crux
        "Cyg" => C, // Cygnus
        "Del" => C, // Delphinus
        "Dor" => B, // Dorado
        "Dra" => D, // Draco
        "Equ" => A, // Equuleus
        "Eri" => B, // Eridanus
        "For" => A, // Fornax
        "Gem" => C, // Gemini
        "Gru" => A, // Grus
        "Her" => C, // Hercules
        "Hor" => C, // Horologium
        "Hya" => A, // Hydra
        "Hyi" => A, // Hydrus
        "Ind" => B, // Indus
        "Lac" => A, // Lacerta
        "Leo" => C, // Leo
        "LMi" => A, // Leo Minor
        "Lep" => C, // Lepus
        "Lib" => C, // Libra
        "Lup" => D, // Lupus
        "Lyn" => D, // Lynx
        "Lyr" => A, // Lyra
        "Men" => D, // Mensa
        "Mic" => D, // Microscopium
        "Mon" => B, // Monoceros
        "Mus" => C, // Musca
        "Nor" => B, // Norma
        "Oct" => C, // Octans
        "Oph" => B, // Ophiuchus
        "Ori" => A, // Orion
        "Pav" => D, // Pavo
        "Peg" => B, // Pegasus
        "Per" => A, // Perseus
        "Phe" => C, // Phoenix
        "Pic" => A, // Pictor
        "Psc" => A, // Pisces
        "PsA" => C, // Piscis Austrinus
        "Pup" => C, // Puppis
        "Pyx" => D, // Pyxis
        "Ret" => D, // Reticulum
        "Sge" => B, // Sagitta
        "Sgr" => C, // Sagittarius
        "Sco" => A, // Scorpius
        "Scl" => B, // Sculptor
        "Sct" => B, // Scutum
        "Ser" => D, // Serpens
        "Sex" => B, // Sextans
        "Tau" => D, // Taurus
        "Tel" => A, // Telescopium
        "Tri" => D, // Triangulum
        "TrA" => D, // Triangulum Australe
        "Tuc" => D, // Tucana
        "UMa" => B, // Ursa Major
        "UMi" => A, // Ursa Minor
        "Vel" => A, // Vela
        "Vir" => B, // Virgo
        "Vol" => C, // Volans
        "Vul" => D, // Vulpecula
        _ => panic!("Constellation abbreviation is not one of the 88"),
    }
}

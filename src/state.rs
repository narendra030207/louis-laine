use dioxus::prelude::*;

/// Garment silhouette archetypes simulated by the Verlet cloth engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Silhouette {
    Ballgown,
    BiasSlip,
    PleatedCape,
    Mermaid,
    ALineCoat,
    StructuredBlazer,
}

impl Silhouette {
    pub const ALL: [Silhouette; 6] = [
        Silhouette::Ballgown,
        Silhouette::BiasSlip,
        Silhouette::PleatedCape,
        Silhouette::Mermaid,
        Silhouette::ALineCoat,
        Silhouette::StructuredBlazer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ballgown => "Ballgown",
            Self::BiasSlip => "Bias Slip",
            Self::PleatedCape => "Pleated Cape",
            Self::Mermaid => "Mermaid",
            Self::ALineCoat => "A-Line Coat",
            Self::StructuredBlazer => "Atelier Blazer",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Ballgown => "Full crinoline sweep",
            Self::BiasSlip => "Liquid 45° drape",
            Self::PleatedCape => "Sculpted shoulders",
            Self::Mermaid => "Fitted flare train",
            Self::ALineCoat => "Tailored wool flare",
            Self::StructuredBlazer => "Architectural lapel",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ballgown => "LL-01",
            Self::BiasSlip => "LL-02",
            Self::PleatedCape => "LL-03",
            Self::Mermaid => "LL-04",
            Self::ALineCoat => "LL-05",
            Self::StructuredBlazer => "LL-06",
        }
    }
}

/// Physically inspired fabric shader & cloth dynamics presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FabricType {
    SilkCharmeuse,
    CrushedVelvet,
    MetallicBrocade,
    ChantillyLace,
    BoucleTweed,
    CoutureSequin,
}

impl FabricType {
    pub const ALL: [FabricType; 6] = [
        FabricType::SilkCharmeuse,
        FabricType::CrushedVelvet,
        FabricType::MetallicBrocade,
        FabricType::ChantillyLace,
        FabricType::BoucleTweed,
        FabricType::CoutureSequin,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::SilkCharmeuse => "Silk Charmeuse",
            Self::CrushedVelvet => "Crushed Velvet",
            Self::MetallicBrocade => "Gold Brocade",
            Self::ChantillyLace => "Chantilly Lace",
            Self::BoucleTweed => "Bouclé Tweed",
            Self::CoutureSequin => "Couture Sequin",
        }
    }

    pub fn weight_label(self) -> &'static str {
        match self {
            Self::SilkCharmeuse => "95 gsm • Fluid",
            Self::CrushedVelvet => "280 gsm • Lush",
            Self::MetallicBrocade => "340 gsm • Crisp",
            Self::ChantillyLace => "65 gsm • Sheer",
            Self::BoucleTweed => "420 gsm • Structured",
            Self::CoutureSequin => "390 gsm • Shimmer",
        }
    }

    /// Physical damping & stiffness defaults (stiffness, gravity_scale, sheen).
    pub fn physics_defaults(self) -> (f64, f64, f64) {
        match self {
            Self::SilkCharmeuse => (0.58, 0.85, 0.92),
            Self::CrushedVelvet => (0.72, 1.15, 0.65),
            Self::MetallicBrocade => (0.90, 1.05, 0.98),
            Self::ChantillyLace => (0.48, 0.72, 0.45),
            Self::BoucleTweed => (0.94, 1.25, 0.30),
            Self::CoutureSequin => (0.78, 1.18, 1.00),
        }
    }
}

/// Studio lighting rigs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightingPreset {
    ParisianNoir,
    GoldenHour,
    IceRunway,
    CrimsonEditorial,
}

impl LightingPreset {
    pub const ALL: [LightingPreset; 4] = [
        LightingPreset::ParisianNoir,
        LightingPreset::GoldenHour,
        LightingPreset::IceRunway,
        LightingPreset::CrimsonEditorial,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ParisianNoir => "Paris Noir",
            Self::GoldenHour => "Golden Hour",
            Self::IceRunway => "Ice Runway",
            Self::CrimsonEditorial => "Crimson Gala",
        }
    }

    pub fn key_color(self) -> (u8, u8, u8) {
        match self {
            Self::ParisianNoir => (255, 240, 214),
            Self::GoldenHour => (255, 206, 138),
            Self::IceRunway => (210, 232, 255),
            Self::CrimsonEditorial => (255, 165, 178),
        }
    }

    pub fn rim_color(self) -> (u8, u8, u8) {
        match self {
            Self::ParisianNoir => (212, 175, 106),
            Self::GoldenHour => (255, 150, 96),
            Self::IceRunway => (128, 198, 255),
            Self::CrimsonEditorial => (196, 62, 94),
        }
    }

    pub fn bg_top(self) -> &'static str {
        match self {
            Self::ParisianNoir => "#17131c",
            Self::GoldenHour => "#231710",
            Self::IceRunway => "#0d1624",
            Self::CrimsonEditorial => "#210d14",
        }
    }
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GarmentSize {
    XS,
    S,
    M,
    L,
    XL,
    XXL,
}

impl GarmentSize {
    pub const ALL: [GarmentSize; 6] = [
        GarmentSize::XS,
        GarmentSize::S,
        GarmentSize::M,
        GarmentSize::L,
        GarmentSize::XL,
        GarmentSize::XXL,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::XS => "XS",
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
            Self::XL => "XL",
            Self::XXL => "XXL",
        }
    }

    /// (bust_cm, waist_cm, hip_cm, grade_scale)
    pub fn measurements(self) -> (f64, f64, f64, f64) {
        match self {
            Self::XS => (80.0, 62.0, 88.0, 0.88),
            Self::S => (84.0, 66.0, 92.0, 0.94),
            Self::M => (88.0, 70.0, 96.0, 1.00),
            Self::L => (94.0, 76.0, 102.0, 1.07),
            Self::XL => (100.0, 82.0, 108.0, 1.14),
            Self::XXL => (108.0, 90.0, 116.0, 1.22),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwatchColor {
    pub name: &'static str,
    pub hex: &'static str,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

pub const COUTURE_SWATCHES: [SwatchColor; 8] = [
    SwatchColor {
        name: "Champagne",
        hex: "#d4af6a",
        r: 212,
        g: 175,
        b: 106,
    },
    SwatchColor {
        name: "Burgundy",
        hex: "#8e2940",
        r: 142,
        g: 41,
        b: 64,
    },
    SwatchColor {
        name: "Midnight",
        hex: "#1b2847",
        r: 27,
        g: 40,
        b: 71,
    },
    SwatchColor {
        name: "Emerald",
        hex: "#1c5e50",
        r: 28,
        g: 94,
        b: 80,
    },
    SwatchColor {
        name: "Alabaster",
        hex: "#ece2d2",
        r: 236,
        g: 226,
        b: 210,
    },
    SwatchColor {
        name: "Obsidian",
        hex: "#232028",
        r: 35,
        g: 32,
        b: 40,
    },
    SwatchColor {
        name: "Rosewood",
        hex: "#b86b77",
        r: 184,
        g: 107,
        b: 119,
    },
    SwatchColor {
        name: "Copper",
        hex: "#b5693c",
        r: 181,
        g: 105,
        b: 60,
    },
];

pub fn hex_to_rgb(hex: &str) -> (u8, u8, u8) {
    let clean = hex.trim_start_matches('#');
    if clean.len() == 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(212);
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(175);
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(106);
        (r, g, b)
    } else {
        (212, 175, 106)
    }
}

/// Complete reactive design state shared across Home, Atelier, Runway, and Pattern Lab.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignState {
    pub title: String,
    pub silhouette: Silhouette,
    pub fabric: FabricType,
    pub primary_hex: String,
    pub accent_hex: String,
    pub lighting: LightingPreset,
    pub size: GarmentSize,
    pub wind_strength: f64,    // 0.0 .. 1.0
    pub drape_stiffness: f64,  // 0.25 .. 0.98
    pub pleat_depth: f64,      // 0.0 .. 1.0
    pub sheen_intensity: f64,  // 0.0 .. 1.0
    pub particle_density: f64, // 0.0 .. 1.0
    pub skirt_length: f64,     // 0.55 .. 1.25
    pub show_wireframe: bool,
    pub show_mannequin: bool,
    pub show_seam_allowance: bool,
    pub runway_auto_wind: bool,
    pub paused: bool,
}

impl Default for DesignState {
    fn default() -> Self {
        Self {
            title: "Étoile du Soir".to_string(),
            silhouette: Silhouette::Ballgown,
            fabric: FabricType::SilkCharmeuse,
            primary_hex: "#8e2940".to_string(),
            accent_hex: "#d4af6a".to_string(),
            lighting: LightingPreset::ParisianNoir,
            size: GarmentSize::M,
            wind_strength: 0.38,
            drape_stiffness: 0.62,
            pleat_depth: 0.68,
            sheen_intensity: 0.88,
            particle_density: 0.65,
            skirt_length: 1.0,
            show_wireframe: false,
            show_mannequin: true,
            show_seam_allowance: true,
            runway_auto_wind: true,
            paused: false,
        }
    }
}

/// Curated lookbook entry rendered lazily with shimmer skeleton & staggered reveal.
#[derive(Debug, Clone, PartialEq)]
pub struct LookbookPreset {
    pub id: usize,
    pub code: &'static str,
    pub title: &'static str,
    pub collection: &'static str,
    pub description: &'static str,
    pub silhouette: Silhouette,
    pub fabric: FabricType,
    pub primary_hex: &'static str,
    pub accent_hex: &'static str,
    pub lighting: LightingPreset,
    pub pleat_depth: f64,
    pub wind_strength: f64,
    pub skirt_length: f64,
}

pub const LOOKBOOK_PRESETS: [LookbookPreset; 8] = [
    LookbookPreset {
        id: 0,
        code: "AW26-01",
        title: "Velours de Minuit",
        collection: "Nocturne Capsule",
        description: "Architectural crushed-velvet ballgown catching champagne rim light across 18 sculpted box pleats.",
        silhouette: Silhouette::Ballgown,
        fabric: FabricType::CrushedVelvet,
        primary_hex: "#8e2940",
        accent_hex: "#d4af6a",
        lighting: LightingPreset::CrimsonEditorial,
        pleat_depth: 0.82,
        wind_strength: 0.34,
        skirt_length: 1.08,
    },
    LookbookPreset {
        id: 1,
        code: "AW26-02",
        title: "Lumière Liquide",
        collection: "Soleil Doré",
        description: "Bias-cut silk charmeuse slip engineered for fluid wave propagation and razor-thin anisotropic sheen.",
        silhouette: Silhouette::BiasSlip,
        fabric: FabricType::SilkCharmeuse,
        primary_hex: "#d4af6a",
        accent_hex: "#f6f0e6",
        lighting: LightingPreset::GoldenHour,
        pleat_depth: 0.42,
        wind_strength: 0.48,
        skirt_length: 0.96,
    },
    LookbookPreset {
        id: 2,
        code: "AW26-03",
        title: "Cathédrale Bleue",
        collection: "Hiver Boréal",
        description: "Sweeping pleated cape crafted in metallic jacquard brocade with crisp architectural tension.",
        silhouette: Silhouette::PleatedCape,
        fabric: FabricType::MetallicBrocade,
        primary_hex: "#1b2847",
        accent_hex: "#d4af6a",
        lighting: LightingPreset::IceRunway,
        pleat_depth: 0.90,
        wind_strength: 0.62,
        skirt_length: 1.02,
    },
    LookbookPreset {
        id: 3,
        code: "AW26-04",
        title: "Sirène d'Émeraude",
        collection: "Jardin Secret",
        description: "Fitted emerald couture sequin silhouette exploding into a shimmering flare train under spotlight.",
        silhouette: Silhouette::Mermaid,
        fabric: FabricType::CoutureSequin,
        primary_hex: "#1c5e50",
        accent_hex: "#e7c985",
        lighting: LightingPreset::ParisianNoir,
        pleat_depth: 0.55,
        wind_strength: 0.40,
        skirt_length: 1.12,
    },
    LookbookPreset {
        id: 4,
        code: "AW26-05",
        title: "Ivoire Chantilly",
        collection: "Atelier Blanc",
        description: "Featherlight translucent Chantilly lace gown layered over a luminous alabaster bodice.",
        silhouette: Silhouette::Ballgown,
        fabric: FabricType::ChantillyLace,
        primary_hex: "#ece2d2",
        accent_hex: "#d4af6a",
        lighting: LightingPreset::GoldenHour,
        pleat_depth: 0.64,
        wind_strength: 0.56,
        skirt_length: 1.05,
    },
    LookbookPreset {
        id: 5,
        code: "AW26-06",
        title: "Tailleur Obsidienne",
        collection: "Rue Saint-Honoré",
        description: "Heavy bouclé tweed A-line coat with structured shoulder pads and brushed brass trim lines.",
        silhouette: Silhouette::ALineCoat,
        fabric: FabricType::BoucleTweed,
        primary_hex: "#232028",
        accent_hex: "#d4af6a",
        lighting: LightingPreset::ParisianNoir,
        pleat_depth: 0.30,
        wind_strength: 0.22,
        skirt_length: 0.90,
    },
    LookbookPreset {
        id: 6,
        code: "AW26-07",
        title: "Valse de Rose",
        collection: "Opéra Garnier",
        description: "Romantic rosewood silk bias gown tuned for ultra-soft drape physics and warm editorial glow.",
        silhouette: Silhouette::BiasSlip,
        fabric: FabricType::SilkCharmeuse,
        primary_hex: "#b86b77",
        accent_hex: "#f6e7d4",
        lighting: LightingPreset::CrimsonEditorial,
        pleat_depth: 0.52,
        wind_strength: 0.45,
        skirt_length: 1.00,
    },
    LookbookPreset {
        id: 7,
        code: "AW26-08",
        title: "Cuivre Impérial",
        collection: "Soleil Doré",
        description: "Sculpted copper-gold atelier blazer with sharp lapel geometry and metallic woven highlight.",
        silhouette: Silhouette::StructuredBlazer,
        fabric: FabricType::MetallicBrocade,
        primary_hex: "#b5693c",
        accent_hex: "#f0d399",
        lighting: LightingPreset::GoldenHour,
        pleat_depth: 0.25,
        wind_strength: 0.18,
        skirt_length: 0.72,
    },
];

pub fn apply_preset(state: &mut Signal<DesignState>, preset: &LookbookPreset) {
    let (stiffness, _, sheen) = preset.fabric.physics_defaults();
    state.with_mut(|s| {
        s.title = preset.title.to_string();
        s.silhouette = preset.silhouette;
        s.fabric = preset.fabric;
        s.primary_hex = preset.primary_hex.to_string();
        s.accent_hex = preset.accent_hex.to_string();
        s.lighting = preset.lighting;
        s.pleat_depth = preset.pleat_depth;
        s.wind_strength = preset.wind_strength;
        s.skirt_length = preset.skirt_length;
        s.drape_stiffness = stiffness;
        s.sheen_intensity = sheen;
    });
}

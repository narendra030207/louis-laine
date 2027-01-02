use dioxus::prelude::*;

/// Audience / department filter for the Category page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    All,
    Men,
    Women,
    Children,
    Adults,
}

#[allow(dead_code)]
impl Audience {
    pub const ALL: [Audience; 5] = [
        Audience::All,
        Audience::Men,
        Audience::Women,
        Audience::Children,
        Audience::Adults,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Men => "Men",
            Self::Women => "Women",
            Self::Children => "Children",
            Self::Adults => "Adults",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Men => "men",
            Self::Women => "women",
            Self::Children => "children",
            Self::Adults => "adults",
        }
    }
}

/// Readymade garment categories for the LOUIS LAINE B2C storefront.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    All,
    TShirts,
    HalfShirts,
    FullShirts,
    Jeans,
    Trousers,
    Jackets,
    Knitwear,
}

impl Category {
    pub const ALL: [Category; 8] = [
        Category::All,
        Category::TShirts,
        Category::HalfShirts,
        Category::FullShirts,
        Category::Jeans,
        Category::Trousers,
        Category::Jackets,
        Category::Knitwear,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::TShirts => "T-Shirts",
            Self::HalfShirts => "Half-Sleeve Shirts",
            Self::FullShirts => "Full-Sleeve Shirts",
            Self::Jeans => "Jeans",
            Self::Trousers => "Trousers",
            Self::Jackets => "Jackets",
            Self::Knitwear => "Hoodies & Polos",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::TShirts => "T-Shirts",
            Self::HalfShirts => "Half Shirts",
            Self::FullShirts => "Full Shirts",
            Self::Jeans => "Jeans",
            Self::Trousers => "Trousers",
            Self::Jackets => "Jackets",
            Self::Knitwear => "Knitwear",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::TShirts => "t-shirts",
            Self::HalfShirts => "half-shirts",
            Self::FullShirts => "full-shirts",
            Self::Jeans => "jeans",
            Self::Trousers => "trousers",
            Self::Jackets => "jackets",
            Self::Knitwear => "knitwear",
        }
    }
}

/// Visual silhouette archetype for each garment category.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GarmentKind {
    TShirt,
    HalfShirt,
    FullShirt,
    Jeans,
    Trousers,
    Jacket,
    Polo,
    Hoodie,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProductColor {
    pub name: &'static str,
    pub hex: &'static str,
    pub accent: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Product {
    pub id: usize,
    pub sku: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub category: Category,
    #[allow(dead_code)]
    pub kind: GarmentKind,
    pub image: Asset,
    pub price: u32,
    pub stock: u32,
    pub rating: f32,
    pub reviews: u32,
    pub badge: Option<&'static str>,
    pub description: &'static str,
    pub fabric: &'static str,
    pub fit: &'static str,
    pub care: &'static str,
    pub colors: &'static [ProductColor],
}

impl Product {
    pub fn matches_audience(&self, audience: Audience) -> bool {
        match audience {
            Audience::All | Audience::Adults => true,
            Audience::Men => matches!(
                self.category,
                Category::TShirts
                    | Category::HalfShirts
                    | Category::FullShirts
                    | Category::Jeans
                    | Category::Trousers
                    | Category::Jackets
                    | Category::Knitwear
            ),
            Audience::Women => {
                matches!(
                    self.category,
                    Category::TShirts
                        | Category::HalfShirts
                        | Category::FullShirts
                        | Category::Trousers
                        | Category::Jackets
                        | Category::Knitwear
                ) || self.id == 8
            }
            Audience::Children => {
                matches!(
                    self.category,
                    Category::TShirts | Category::Knitwear | Category::HalfShirts
                ) || self.id == 7
            }
        }
    }

    /// Matches category search queries including audience keywords (`men`, `women`, `children`,
    /// `adults`) without false substring hits such as `"men"` inside `"movement"`.
    pub fn search_matches(&self, raw_query: &str) -> bool {
        let trimmed = raw_query.trim().to_lowercase();
        if trimmed.is_empty() {
            return true;
        }
        trimmed.split_whitespace().all(|token| {
            let audience_match = match token {
                "men" | "mens" | "men's" | "man" => Some(Audience::Men),
                "women" | "womens" | "women's" | "woman" | "ladies" => Some(Audience::Women),
                "children" | "child" | "kids" | "kid" | "boys" | "girls" => {
                    Some(Audience::Children)
                }
                "adults" | "adult" | "unisex" => Some(Audience::Adults),
                _ => None,
            };
            if let Some(aud) = audience_match {
                return self.matches_audience(aud);
            }
            self.name.to_lowercase().contains(token)
                || self.subtitle.to_lowercase().contains(token)
                || self.category.label().to_lowercase().contains(token)
                || self.category.short_label().to_lowercase().contains(token)
                || self.fabric.to_lowercase().contains(token)
                || self.sku.to_lowercase().contains(token)
                || self.description.to_lowercase().contains(token)
                || self
                    .colors
                    .iter()
                    .any(|c| c.name.to_lowercase().contains(token))
        })
    }
}

pub const SIZES: [&str; 6] = ["XS", "S", "M", "L", "XL", "XXL"];

const TEE_COLORS: [ProductColor; 4] = [
    ProductColor {
        name: "Obsidian",
        hex: "#211f26",
        accent: "#d4af6a",
    },
    ProductColor {
        name: "Chalk",
        hex: "#ece5d8",
        accent: "#a89d8b",
    },
    ProductColor {
        name: "Slate Blue",
        hex: "#334763",
        accent: "#c7d4e6",
    },
    ProductColor {
        name: "Burgundy",
        hex: "#6e2736",
        accent: "#d9b199",
    },
];

const SHIRT_COLORS: [ProductColor; 4] = [
    ProductColor {
        name: "Ivory Linen",
        hex: "#ebe2d2",
        accent: "#b8a88d",
    },
    ProductColor {
        name: "Sage",
        hex: "#53685e",
        accent: "#d8cbb5",
    },
    ProductColor {
        name: "Midnight",
        hex: "#1f2a42",
        accent: "#d4af6a",
    },
    ProductColor {
        name: "Terracotta",
        hex: "#9b5642",
        accent: "#f0d399",
    },
];

const FULL_SHIRT_COLORS: [ProductColor; 4] = [
    ProductColor {
        name: "Crisp White",
        hex: "#f1ece4",
        accent: "#b5ac9d",
    },
    ProductColor {
        name: "Sky Oxford",
        hex: "#6d88a8",
        accent: "#e8eef5",
    },
    ProductColor {
        name: "Charcoal",
        hex: "#2c2b32",
        accent: "#d4af6a",
    },
    ProductColor {
        name: "Olive",
        hex: "#4d5540",
        accent: "#d7c9ab",
    },
];

const JEANS_COLORS: [ProductColor; 3] = [
    ProductColor {
        name: "Raw Indigo",
        hex: "#23344f",
        accent: "#c99a5b",
    },
    ProductColor {
        name: "Washed Black",
        hex: "#232327",
        accent: "#8c8992",
    },
    ProductColor {
        name: "Vintage Blue",
        hex: "#4a6687",
        accent: "#d4a96a",
    },
];

const TROUSER_COLORS: [ProductColor; 3] = [
    ProductColor {
        name: "Sandstone",
        hex: "#b8a78c",
        accent: "#6e614e",
    },
    ProductColor {
        name: "Espresso",
        hex: "#3b2f2a",
        accent: "#c9a675",
    },
    ProductColor {
        name: "Noir",
        hex: "#1f1e23",
        accent: "#d4af6a",
    },
];

const JACKET_COLORS: [ProductColor; 3] = [
    ProductColor {
        name: "Deep Noir",
        hex: "#1d1b22",
        accent: "#d4af6a",
    },
    ProductColor {
        name: "Camel",
        hex: "#9a7652",
        accent: "#e8d2b2",
    },
    ProductColor {
        name: "Forest",
        hex: "#243b34",
        accent: "#c9b386",
    },
];

const KNIT_COLORS: [ProductColor; 4] = [
    ProductColor {
        name: "Oatmeal",
        hex: "#cfc3b0",
        accent: "#8d806c",
    },
    ProductColor {
        name: "Coal",
        hex: "#28272d",
        accent: "#d4af6a",
    },
    ProductColor {
        name: "Pine",
        hex: "#26473d",
        accent: "#d8c9a8",
    },
    ProductColor {
        name: "Oxblood",
        hex: "#5c222e",
        accent: "#e6c697",
    },
];

const IMG_TSHIRT_BOXY: Asset = asset!("/public/products/tshirt-boxy.jpg");
const IMG_TSHIRT_SUPIMA: Asset = asset!("/public/products/tshirt-supima.jpg");
const IMG_HALFSHIRT_LINEN: Asset = asset!("/public/products/halfshirt-linen.jpg");
const IMG_HALFSHIRT_KNIT: Asset = asset!("/public/products/halfshirt-knit.jpg");
const IMG_FULLSHIRT_OXFORD: Asset = asset!("/public/products/fullshirt-oxford.jpg");
const IMG_FULLSHIRT_POPLIN: Asset = asset!("/public/products/fullshirt-poplin.jpg");
const IMG_JEANS_SELVEDGE: Asset = asset!("/public/products/jeans-selvedge.jpg");
const IMG_JEANS_SLIM_BLACK: Asset = asset!("/public/products/jeans-slim-black.jpg");
const IMG_TROUSERS_PLEATED: Asset = asset!("/public/products/trousers-pleated.jpg");
const IMG_JACKET_WOOL: Asset = asset!("/public/products/jacket-wool.jpg");
const IMG_POLO_MERINO: Asset = asset!("/public/products/polo-merino.jpg");
const IMG_HOODIE_HEAVY: Asset = asset!("/public/products/hoodie-heavy.jpg");

pub const CATALOG: [Product; 12] = [
    Product {
        id: 1,
        sku: "LL-TS-01",
        name: "LOUIS LAINE Heavyweight Boxy T-Shirt",
        subtitle: "280 GSM Combed Cotton • Couture Edition",
        category: Category::TShirts,
        kind: GarmentKind::TShirt,
        image: IMG_TSHIRT_BOXY,
        price: 11999,
        stock: 4,
        rating: 4.7,
        reviews: 412,
        badge: Some("Bestseller"),
        description: "Architectural drape meets haute everyday luxury. Cut from 280 GSM long-staple organic cotton with a reinforced rib collar, dropped shoulders, and double-needle artisan hems.",
        fabric: "100% Organic Long-Staple Cotton • 280 GSM",
        fit: "Relaxed Boxy Fit • True to size",
        care: "Machine wash cold inside-out • Lay flat to dry",
        colors: &TEE_COLORS,
    },
    Product {
        id: 2,
        sku: "LL-TS-02",
        name: "LOUIS LAINE Supima Essential Crew Tee",
        subtitle: "Silky Interlock Knit • Private Reserve",
        category: Category::TShirts,
        kind: GarmentKind::TShirt,
        image: IMG_TSHIRT_SUPIMA,
        price: 9999,
        stock: 6,
        rating: 4.3,
        reviews: 289,
        badge: Some("Essential"),
        description: "An ultra-soft luxury wardrobe foundation crafted from lustrous Supima cotton jersey. Breathable, refined, and tailored for effortless solo wear or layering beneath wool outerwear.",
        fabric: "100% Supima Cotton • 195 GSM",
        fit: "Tailored Classic Fit",
        care: "Machine wash cold • Tumble dry low",
        colors: &TEE_COLORS,
    },
    Product {
        id: 3,
        sku: "LL-HS-01",
        name: "LOUIS LAINE Cuban Collar Linen Half-Shirt",
        subtitle: "European Flax Linen • Riviera Capsule",
        category: Category::HalfShirts,
        kind: GarmentKind::HalfShirt,
        image: IMG_HALFSHIRT_LINEN,
        price: 16499,
        stock: 3,
        rating: 4.6,
        reviews: 198,
        badge: Some("New"),
        description: "Effortless Riviera tailoring in breathable washed Belgian linen. Features an open camp collar, tonal mother-of-pearl buttons, straight hem with side vents, and a relaxed short sleeve.",
        fabric: "100% Belgian Flax Linen • 165 GSM",
        fit: "Relaxed Resort Fit",
        care: "Cold gentle wash • Steam for crisp finish",
        colors: &SHIRT_COLORS,
    },
    Product {
        id: 4,
        sku: "LL-HS-02",
        name: "LOUIS LAINE Textured Knit Half-Sleeve Shirt",
        subtitle: "Mercerized Cotton Jacquard • Atelier Knit",
        category: Category::HalfShirts,
        kind: GarmentKind::HalfShirt,
        image: IMG_HALFSHIRT_KNIT,
        price: 17999,
        stock: 5,
        rating: 4.2,
        reviews: 134,
        badge: None,
        description: "Elevated short-sleeve shirting knitted with a subtle open-weave texture. Designed to move seamlessly from sunlit afternoons to evening dinners with refined matte buttons and ribbed trims.",
        fabric: "88% Mercerized Cotton, 12% Polyamide",
        fit: "Modern Regular Fit",
        care: "Hand wash cold or delicate cycle",
        colors: &SHIRT_COLORS,
    },
    Product {
        id: 5,
        sku: "LL-FS-01",
        name: "LOUIS LAINE Oxford Tailored Full-Sleeve Shirt",
        subtitle: "Crisp Two-Ply Cotton • Maison Signature",
        category: Category::FullShirts,
        kind: GarmentKind::FullShirt,
        image: IMG_FULLSHIRT_OXFORD,
        price: 21499,
        stock: 3,
        rating: 4.9,
        reviews: 356,
        badge: Some("Bestseller"),
        description: "A timeless full-sleeve dress shirt spun from dense two-ply Oxford cloth. Finished with a softly structured spread collar, curved mitered cuffs, locker loop, and clean single-needle tailoring.",
        fabric: "100% Two-Ply Oxford Cotton • 155 GSM",
        fit: "Tailored Slim-Regular Fit",
        care: "Machine wash warm • Iron lightly damp",
        colors: &FULL_SHIRT_COLORS,
    },
    Product {
        id: 6,
        sku: "LL-FS-02",
        name: "LOUIS LAINE Brushed Poplin Full-Sleeve Shirt",
        subtitle: "Egyptian Stretch Twill • Executive Edit",
        category: Category::FullShirts,
        kind: GarmentKind::FullShirt,
        image: IMG_FULLSHIRT_POPLIN,
        price: 19499,
        stock: 7,
        rating: 4.4,
        reviews: 171,
        badge: Some("New"),
        description: "Wrinkle-resistant full-sleeve elegance with a velvety peach-brushed hand feel. Subtle mechanical stretch ensures unrestricted comfort from morning engagements to late-night galas.",
        fabric: "97% Egyptian Cotton, 3% Elastane",
        fit: "Sharp Modern Fit",
        care: "Machine wash cold • Hang dry",
        colors: &FULL_SHIRT_COLORS,
    },
    Product {
        id: 7,
        sku: "LL-JN-01",
        name: "LOUIS LAINE Selvedge Tapered Jeans",
        subtitle: "13.5 oz Japanese Denim • Heritage Loom",
        category: Category::Jeans,
        kind: GarmentKind::Jeans,
        image: IMG_JEANS_SELVEDGE,
        price: 27999,
        stock: 2,
        rating: 4.8,
        reviews: 512,
        badge: Some("Bestseller"),
        description: "Cut from authentic 13.5 oz shuttle-loomed Japanese denim with a clean antique-brass button fly, chain-stitched hems, and subtle thigh easing that tapers cleanly down to the ankle.",
        fabric: "100% Cotton Japanese Selvedge • 13.5 oz",
        fit: "Mid-Rise Relaxed Taper",
        care: "Wash sparingly inside-out in cold water",
        colors: &JEANS_COLORS,
    },
    Product {
        id: 8,
        sku: "LL-JN-02",
        name: "LOUIS LAINE Midnight Slim Stretch Jeans",
        subtitle: "12 oz Comfort Denim • Noir Reserve",
        category: Category::Jeans,
        kind: GarmentKind::Jeans,
        image: IMG_JEANS_SLIM_BLACK,
        price: 23999,
        stock: 5,
        rating: 4.1,
        reviews: 274,
        badge: Some("Essential"),
        description: "Tailored luxury denim engineered for all-day movement. Deep vat-dyed hue resists fading, paired with matte black hardware and classic five-pocket artisan construction.",
        fabric: "98% Organic Cotton, 2% Elastane • 12 oz",
        fit: "Mid-Rise Slim Fit",
        care: "Machine wash cold • Do not bleach",
        colors: &JEANS_COLORS,
    },
    Product {
        id: 9,
        sku: "LL-TR-01",
        name: "LOUIS LAINE Pleated Wide-Leg Trousers",
        subtitle: "Brushed Cotton Gabardine • Tailored Line",
        category: Category::Trousers,
        kind: GarmentKind::Trousers,
        image: IMG_TROUSERS_PLEATED,
        price: 26499,
        stock: 4,
        rating: 4.6,
        reviews: 164,
        badge: Some("New"),
        description: "Fluid front double pleats create an elongated, effortless silhouette. Crafted in structured yet breathable Italian cotton twill with horn-effect buttons and deep slant pockets.",
        fabric: "98% Compact Cotton Twill, 2% Elastane",
        fit: "High-Rise Relaxed Wide Fit",
        care: "Machine wash cold • Press on low heat",
        colors: &TROUSER_COLORS,
    },
    Product {
        id: 10,
        sku: "LL-JK-01",
        name: "LOUIS LAINE Atelier Cropped Wool Jacket",
        subtitle: "Italian Wool Melton • Limited Edition",
        category: Category::Jackets,
        kind: GarmentKind::Jacket,
        image: IMG_JACKET_WOOL,
        price: 47999,
        stock: 2,
        rating: 4.9,
        reviews: 142,
        badge: Some("Limited"),
        description: "A signature haute outerwear piece in brushed Italian wool-blend melton. Detailed with a brushed champagne two-way zipper, pointed collar, welt pockets, and smooth satin lining.",
        fabric: "70% Virgin Wool, 30% Recycled Polyamide",
        fit: "Boxy Cropped Fit",
        care: "Dry clean only",
        colors: &JACKET_COLORS,
    },
    Product {
        id: 11,
        sku: "LL-KN-01",
        name: "LOUIS LAINE Merino Knit Polo Shirt",
        subtitle: "Extra-Fine 16-Gauge Wool • Heritage Knit",
        category: Category::Knitwear,
        kind: GarmentKind::Polo,
        image: IMG_POLO_MERINO,
        price: 21999,
        stock: 6,
        rating: 4.3,
        reviews: 203,
        badge: Some("Essential"),
        description: "Featherlight extra-fine merino wool spun to a silky matte finish. Features an open Johnny collar, clean tubular cuffs, and natural temperature regulation year-round.",
        fabric: "100% RWS Extra-Fine Merino Wool",
        fit: "Tailored Smart-Casual Fit",
        care: "Hand wash cold • Dry flat",
        colors: &KNIT_COLORS,
    },
    Product {
        id: 12,
        sku: "LL-KN-02",
        name: "LOUIS LAINE Loopback Heavyweight Hoodie",
        subtitle: "460 GSM French Terry • Signature Fleece",
        category: Category::Knitwear,
        kind: GarmentKind::Hoodie,
        image: IMG_HOODIE_HEAVY,
        price: 29499,
        stock: 3,
        rating: 4.7,
        reviews: 328,
        badge: Some("Bestseller"),
        description: "Plush 460 GSM loopback French terry with a double-lined structured hood, no-drawstring minimalist neckline, concealed kangaroo pocket, and wide ribbed cuffs.",
        fabric: "100% Organic Cotton French Terry • 460 GSM",
        fit: "Oversized Drop-Shoulder Fit",
        care: "Machine wash cold inside-out",
        colors: &KNIT_COLORS,
    },
];

pub fn find_product(id: usize) -> Option<&'static Product> {
    CATALOG.iter().find(|p| p.id == id)
}

#[derive(Debug, Clone, PartialEq)]
pub struct CartItem {
    pub product_id: usize,
    pub size: String,
    pub color_name: String,
    pub color_hex: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CountryInfo {
    pub code: &'static str,
    pub name: &'static str,
    pub currency_code: &'static str,
    pub currency_symbol: &'static str,
    #[allow(dead_code)]
    pub rate_from_usd: f64,
    pub states: &'static [&'static str],
}

pub const COUNTRIES: [CountryInfo; 9] = [
    CountryInfo {
        code: "US",
        name: "United States",
        currency_code: "USD",
        currency_symbol: "$",
        rate_from_usd: 1.0,
        states: &[
            "New York",
            "California",
            "Texas",
            "Florida",
            "Illinois",
            "Washington",
            "Massachusetts",
            "New Jersey",
            "Georgia",
            "Colorado",
        ],
    },
    CountryInfo {
        code: "IN",
        name: "India",
        currency_code: "INR",
        currency_symbol: "₹",
        rate_from_usd: 1.0,
        states: &[
            "Andhra Pradesh",
            "Arunachal Pradesh",
            "Assam",
            "Bihar",
            "Chhattisgarh",
            "Delhi (NCT)",
            "Goa",
            "Gujarat",
            "Haryana",
            "Himachal Pradesh",
            "Jharkhand",
            "Karnataka",
            "Kerala",
            "Madhya Pradesh",
            "Maharashtra",
            "Manipur",
            "Meghalaya",
            "Mizoram",
            "Nagaland",
            "Odisha",
            "Punjab",
            "Rajasthan",
            "Sikkim",
            "Tamil Nadu",
            "Telangana",
            "Tripura",
            "Uttar Pradesh",
            "Uttarakhand",
            "West Bengal",
        ],
    },
    CountryInfo {
        code: "GB",
        name: "United Kingdom",
        currency_code: "GBP",
        currency_symbol: "£",
        rate_from_usd: 1.0,
        states: &["England", "Scotland", "Wales", "Northern Ireland"],
    },
    CountryInfo {
        code: "FR",
        name: "France",
        currency_code: "EUR",
        currency_symbol: "€",
        rate_from_usd: 1.0,
        states: &[
            "Île-de-France",
            "Provence-Alpes-Côte d'Azur",
            "Auvergne-Rhône-Alpes",
            "Nouvelle-Aquitaine",
            "Occitanie",
            "Hauts-de-France",
            "Brittany",
        ],
    },
    CountryInfo {
        code: "DE",
        name: "Germany",
        currency_code: "EUR",
        currency_symbol: "€",
        rate_from_usd: 1.0,
        states: &[
            "Berlin",
            "Bavaria",
            "Hamburg",
            "Hesse",
            "North Rhine-Westphalia",
            "Baden-Württemberg",
            "Saxony",
        ],
    },
    CountryInfo {
        code: "CA",
        name: "Canada",
        currency_code: "CAD",
        currency_symbol: "CA$",
        rate_from_usd: 1.0,
        states: &[
            "Ontario",
            "Quebec",
            "British Columbia",
            "Alberta",
            "Manitoba",
            "Nova Scotia",
        ],
    },
    CountryInfo {
        code: "AU",
        name: "Australia",
        currency_code: "AUD",
        currency_symbol: "A$",
        rate_from_usd: 1.0,
        states: &[
            "New South Wales",
            "Victoria",
            "Queensland",
            "Western Australia",
            "South Australia",
            "Tasmania",
        ],
    },
    CountryInfo {
        code: "AE",
        name: "United Arab Emirates",
        currency_code: "AED",
        currency_symbol: "AED ",
        rate_from_usd: 1.0,
        states: &[
            "Dubai",
            "Abu Dhabi",
            "Sharjah",
            "Ajman",
            "Ras Al Khaimah",
            "Fujairah",
        ],
    },
    CountryInfo {
        code: "JP",
        name: "Japan",
        currency_code: "JPY",
        currency_symbol: "¥",
        rate_from_usd: 1.0,
        states: &[
            "Tokyo", "Osaka", "Kyoto", "Kanagawa", "Aichi", "Hokkaido", "Fukuoka",
        ],
    },
];

pub fn find_country(code: &str) -> &'static CountryInfo {
    COUNTRIES
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(code))
        .unwrap_or(&COUNTRIES[0])
}

fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

/// Live exchange rates anchored to 1 Indian Rupee (`INR`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveRates {
    pub usd: f64,
    pub gbp: f64,
    pub eur: f64,
    pub cad: f64,
    pub aud: f64,
    pub aed: f64,
    pub jpy: f64,
    pub is_live: bool,
}

impl Default for LiveRates {
    fn default() -> Self {
        Self {
            usd: 0.0119,
            gbp: 0.0094,
            eur: 0.0110,
            cad: 0.0162,
            aud: 0.0182,
            aed: 0.0437,
            jpy: 1.83,
            is_live: false,
        }
    }
}

impl LiveRates {
    pub fn rate_for(&self, currency_code: &str) -> f64 {
        match currency_code {
            "INR" => 1.0,
            "USD" => self.usd,
            "GBP" => self.gbp,
            "EUR" => self.eur,
            "CAD" => self.cad,
            "AUD" => self.aud,
            "AED" => self.aed,
            "JPY" => self.jpy,
            _ => self.usd,
        }
    }

    /// Returns how many units of `currency_code` equal 1 US Dollar (`USD`).
    #[allow(dead_code)]
    pub fn per_usd(&self, currency_code: &str) -> f64 {
        if self.usd > 0.0 {
            self.rate_for(currency_code) / self.usd
        } else {
            1.0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoreState {
    pub cart: Vec<CartItem>,
    pub wishlist: Vec<usize>,
    pub cart_open: bool,
    pub toast: Option<String>,
    pub last_order_id: Option<String>,
    pub country_code: String,
    pub currency_code: String,
    pub state_name: String,
    pub region_modal_open: bool,
    pub rates: LiveRates,
}

impl Default for StoreState {
    fn default() -> Self {
        Self {
            cart: Vec::new(),
            wishlist: Vec::new(),
            cart_open: false,
            toast: None,
            last_order_id: None,
            country_code: "IN".to_string(),
            currency_code: "INR".to_string(),
            state_name: "Maharashtra".to_string(),
            region_modal_open: false,
            rates: LiveRates::default(),
        }
    }
}

impl StoreState {
    pub fn country(&self) -> &'static CountryInfo {
        find_country(&self.country_code)
    }

    pub fn is_inr(&self) -> bool {
        self.currency_code.eq_ignore_ascii_case("INR")
    }

    pub fn currency_symbol(&self) -> &'static str {
        if self.is_inr() {
            "₹"
        } else {
            "$"
        }
    }

    pub fn active_currency_code(&self) -> &'static str {
        if self.is_inr() {
            "INR"
        } else {
            "USD"
        }
    }

    #[allow(dead_code)]
    pub fn currency_label(&self) -> &'static str {
        if self.is_inr() {
            "INR (₹)"
        } else {
            "US Dollar ($)"
        }
    }

    /// Converts a base INR price dynamically into the active currency (INR ₹ or USD $).
    pub fn format_price(&self, inr_amount: u32) -> String {
        let code = self.active_currency_code();
        let sym = self.currency_symbol();
        let rate = self.rates.rate_for(code);
        let converted = (inr_amount as f64 * rate).round() as u64;
        format!("{}{}", sym, format_with_commas(converted))
    }

    pub fn cart_count(&self) -> u32 {
        self.cart
            .iter()
            .fold(0u32, |acc, item| acc.saturating_add(item.quantity))
    }

    pub fn subtotal(&self) -> u32 {
        self.cart
            .iter()
            .filter_map(|i| find_product(i.product_id).map(|p| p.price.saturating_mul(i.quantity)))
            .fold(0u32, u32::saturating_add)
    }

    pub fn shipping(&self, _express: bool) -> u32 {
        0
    }

    pub fn total(&self, express: bool) -> u32 {
        self.subtotal().saturating_add(self.shipping(express))
    }

    pub fn is_wishlisted(&self, product_id: usize) -> bool {
        self.wishlist.contains(&product_id)
    }
}

/// Maps URL category slugs (case-insensitively with common singular/plural aliases) to [`Category`].
pub fn parse_category_slug(slug: &str) -> Category {
    let norm = slug.trim().to_lowercase();
    if let Some(exact) = Category::ALL.into_iter().find(|c| c.slug() == norm) {
        return exact;
    }
    match norm.as_str() {
        "tee" | "tees" | "tshirt" | "tshirts" | "t-shirt" => Category::TShirts,
        "half-shirt" | "halfshirt" | "halfshirts" => Category::HalfShirts,
        "shirt" | "shirts" | "full-shirt" | "fullshirt" | "fullshirts" => Category::FullShirts,
        "jean" | "denim" => Category::Jeans,
        "trouser" | "pants" => Category::Trousers,
        "jacket" | "outerwear" => Category::Jackets,
        "hoodie" | "hoodies" | "polo" | "polos" | "knitwear" => Category::Knitwear,
        _ => Category::All,
    }
}

/// Validates user-entered email addresses beyond bare `'@'` presence checks.
pub fn is_valid_email(raw: &str) -> bool {
    let email = raw.trim();
    if email.is_empty() || email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    if local.is_empty() || domain.is_empty() || domain.contains('@') {
        return false;
    }
    if domain.starts_with('.') || domain.ends_with('.') || domain.contains("..") {
        return false;
    }
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    !tld.is_empty()
}

/// Computes a deterministic 6-digit order reference without risking `u32` overflow on high bags.
pub fn order_code_for_subtotal(subtotal: u32) -> String {
    let order_num = (u64::from(subtotal)
        .saturating_mul(7919)
        .saturating_add(104729))
        % 999_999;
    format!("LL-{order_num:06}")
}

/// Escapes arbitrary strings for safe interpolation inside single-quoted JS string literals.
pub fn escape_js_str(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn add_to_cart(
    mut store: Signal<StoreState>,
    product_id: usize,
    size: String,
    color_name: String,
    color_hex: String,
    open_drawer: bool,
) {
    let prod_name = find_product(product_id).map(|p| p.name).unwrap_or("Item");
    store.with_mut(|s| {
        if let Some(existing) = s.cart.iter_mut().find(|item| {
            item.product_id == product_id && item.size == size && item.color_name == color_name
        }) {
            existing.quantity = existing.quantity.saturating_add(1).min(99);
        } else {
            s.cart.push(CartItem {
                product_id,
                size: size.clone(),
                color_name,
                color_hex,
                quantity: 1,
            });
        }
        if open_drawer {
            s.cart_open = true;
        }
        s.toast = Some(format!("Added {prod_name} ({size}) to bag"));
    });
}

pub fn toggle_wishlist(mut store: Signal<StoreState>, product_id: usize) {
    let prod_name = find_product(product_id).map(|p| p.name).unwrap_or("Item");
    store.with_mut(|s| {
        if let Some(pos) = s.wishlist.iter().position(|&id| id == product_id) {
            s.wishlist.remove(pos);
            s.toast = Some(format!("Removed {prod_name} from wishlist"));
        } else {
            s.wishlist.push(product_id);
            s.toast = Some(format!("Saved {prod_name} to wishlist"));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_integrity_and_charm_pricing() {
        assert_eq!(CATALOG.len(), 12);
        for p in CATALOG {
            assert!(!p.name.is_empty());
            assert!(!p.sku.is_empty());
            assert!(!p.image.to_string().is_empty());
            assert!(!p.colors.is_empty());
            assert_eq!(
                p.price % 100,
                99,
                "Product {} ({}) price {} should end in 99",
                p.id,
                p.name,
                p.price
            );
            assert!(find_product(p.id).is_some());
        }
        assert!(find_product(999).is_none());
    }

    #[test]
    fn active_currency_code_tracks_currency_not_country() {
        let s_gb_inr = StoreState {
            country_code: "GB".to_string(),
            currency_code: "INR".to_string(),
            ..Default::default()
        };
        assert_eq!(s_gb_inr.active_currency_code(), "INR");
        assert!(s_gb_inr.format_price(11999).starts_with('₹'));

        let s_in_usd = StoreState {
            country_code: "IN".to_string(),
            currency_code: "USD".to_string(),
            ..Default::default()
        };
        assert_eq!(s_in_usd.active_currency_code(), "USD");
        assert!(s_in_usd.format_price(11999).starts_with('$'));
    }

    #[test]
    fn search_matches_audience_and_text_accurately() {
        let women_hits: Vec<usize> = CATALOG
            .iter()
            .filter(|p| p.search_matches("women"))
            .map(|p| p.id)
            .collect();
        assert!(!women_hits.is_empty());
        assert!(!women_hits.contains(&7));

        let children_hits: Vec<usize> = CATALOG
            .iter()
            .filter(|p| p.search_matches("children"))
            .map(|p| p.id)
            .collect();
        assert!(!children_hits.is_empty());
        assert!(children_hits.contains(&7));

        // Searching "men" should match menswear via Audience::Men cleanly.
        assert!(find_product(1).unwrap().search_matches("men"));
        // Multi-word attribute + color search.
        assert!(find_product(3).unwrap().search_matches("sage linen"));
        assert!(!find_product(1).unwrap().search_matches("nonexistent-xyz"));
    }

    #[test]
    fn parse_category_slug_handles_case_and_aliases() {
        assert_eq!(parse_category_slug("T-Shirts"), Category::TShirts);
        assert_eq!(parse_category_slug("TEES"), Category::TShirts);
        assert_eq!(parse_category_slug("jeans"), Category::Jeans);
        assert_eq!(parse_category_slug("hoodies"), Category::Knitwear);
        assert_eq!(parse_category_slug("unknown-cat"), Category::All);
    }

    #[test]
    fn cart_math_and_order_codes_saturate_safely() {
        let s = StoreState {
            cart: vec![CartItem {
                product_id: 9, // Wool Jacket 47999
                size: "L".to_string(),
                color_name: "Camel".to_string(),
                color_hex: "#a47d53".to_string(),
                quantity: u32::MAX,
            }],
            ..Default::default()
        };
        assert_eq!(s.subtotal(), u32::MAX);
        assert_eq!(s.total(true), u32::MAX);
        assert_eq!(s.cart_count(), u32::MAX);
        assert_eq!(order_code_for_subtotal(575_988).len(), 9);
        assert!(order_code_for_subtotal(u32::MAX).starts_with("LL-"));
    }

    #[test]
    fn email_validation_rejects_malformed_inputs() {
        assert!(is_valid_email("client@louislaine.com"));
        assert!(is_valid_email(" a.b+1@sub.domain.co.in "));
        assert!(!is_valid_email(""));
        assert!(!is_valid_email("@"));
        assert!(!is_valid_email("user@localhost"));
        assert!(!is_valid_email(".@."));
        assert!(!is_valid_email("user@domain..com"));
        assert!(!is_valid_email("user@domain."));
        assert!(!is_valid_email("user name@domain.com"));
        assert!(!is_valid_email("a@@domain.com"));
    }

    #[test]
    fn js_string_escaping_neutralizes_quotes_and_controls() {
        let raw = "O'Reilly\\Dir\nLine\"2<script>&";
        let esc = escape_js_str(raw);
        assert_eq!(
            esc,
            "O\\'Reilly\\\\Dir\\nLine\\\"2\\u003cscript\\u003e\\u0026"
        );
    }
}

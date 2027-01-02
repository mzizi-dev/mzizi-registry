//! What a person can say they care about: 40 interests, each with the activities that belong to it.
//! One list for every Mukoko app, so a choice made in one means the same in the others.
//!
//! It is a copy, so a picker opens at once and works offline. The Servers API keeps the list
//! (`GET /v1/interests`): change it there first, then here and in `shared-interests.ts`. The two
//! here are held to one file, `interests.cases.json`.
//!
//! An activity is never an interest: `football` and `education` are the id of one of each, and a
//! person's two lists are saved apart.

/// Something to choose, and the words that show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    /// What the app knows it by.
    pub id: &'static str,
    /// What a person reads.
    pub label: &'static str,
}

/// An interest and its activities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Interest {
    /// What the app knows it by.
    pub id: &'static str,
    /// What a person reads.
    pub label: &'static str,
    /// Its activities, or none.
    pub activities: &'static [Choice],
}

const fn of(id: &'static str, label: &'static str, activities: &'static [Choice]) -> Interest {
    Interest {
        id,
        label,
        activities,
    }
}

const fn to(id: &'static str, label: &'static str) -> Choice {
    Choice { id, label }
}

/// The list, in the order a picker shows it.
pub const INTERESTS: &[Interest] = &[
    of(
        "technology",
        "Technology",
        &[to("drone-flying", "Drone Flying")],
    ),
    of("ai-machine-learning", "AI & Machine Learning", &[]),
    of("crypto-web3", "Crypto & Web3", &[]),
    of(
        "business",
        "Business",
        &[
            to("mining", "Mining"),
            to("manufacturing", "Manufacturing"),
            to("energy", "Energy & Utilities"),
            to("logistics", "Warehousing"),
        ],
    ),
    of("fintech-mobile-money", "Fintech & Mobile Money", &[]),
    of(
        "agriculture",
        "Agriculture",
        &[
            to("crop-farming", "Maize & Crop Farming"),
            to("livestock", "Cattle Herding & Livestock"),
            to("tobacco-farming", "Tobacco Farming"),
            to("cotton-farming", "Cotton Farming"),
            to("horticulture", "Horticulture & Market Gardening"),
            to("gardening", "Communal Gardening (Nhimbe)"),
            to("irrigation", "Irrigation"),
            to("planting", "Planting Season Prep"),
            to("harvest", "Harvest (Kukohwa)"),
            to("beekeeping", "Beekeeping (Mukoko)"),
            to("aquaculture", "Fish Farming"),
        ],
    ),
    of("investment", "Investment", &[]),
    of("real-estate", "Real Estate", &[]),
    of("music", "Music", &[]),
    of("film-tv", "Film & TV", &[]),
    of("gaming-esports", "Gaming & Esports", &[]),
    of("celebrity-pop-culture", "Celebrity & Pop Culture", &[]),
    of(
        "football",
        "Football",
        &[to("football", "Soccer (Football)")],
    ),
    of(
        "other-sports",
        "Other Sports",
        &[
            to("cycling", "Cycling"),
            to("netball", "Netball"),
            to("golf", "Golf"),
            to("cricket", "Cricket"),
            to("tennis", "Tennis"),
            to("rugby", "Rugby"),
            to("horse-riding", "Horse Riding"),
            to("athletics", "Athletics"),
            to("coaching", "Coaching & Training"),
        ],
    ),
    of(
        "fitness-wellness",
        "Fitness & Wellness",
        &[
            to("running", "Running"),
            to("swimming", "Swimming"),
            to("walking", "Walking"),
            to("health-wellness", "Health & Wellness"),
        ],
    ),
    of(
        "african-culture",
        "African Culture",
        &[
            to("outdoor-events", "Outdoor Events"),
            to("festivals", "Festivals (Mbira & Cultural)"),
        ],
    ),
    of("fashion-style", "Fashion & Style", &[]),
    of(
        "food-cuisine",
        "Food & Cuisine",
        &[
            to("barbecue", "Braai"),
            to("potjie", "Potjie (Three-Legged Pot)"),
            to("market-day", "Market Day (Musika)"),
            to("picnic", "Picnic"),
        ],
    ),
    of(
        "travel-tourism",
        "Travel & Tourism",
        &[
            to("safari", "Safari & Game Drives"),
            to("camping", "Camping"),
            to("fishing", "Fishing (Kariba)"),
            to("hiking", "Hiking"),
        ],
    ),
    of("politics-governance", "Politics & Governance", &[]),
    of("world-news", "World News", &[]),
    of("local-news", "Local News", &[]),
    of(
        "education",
        "Education",
        &[to("education", "School & Education")],
    ),
    of(
        "science-research",
        "Science & Research",
        &[to("stargazing", "Stargazing")],
    ),
    of("history", "History", &[]),
    of("languages-learning", "Languages & Learning", &[]),
    of(
        "relationships-family",
        "Relationships & Family",
        &[to("weddings", "Weddings & Ceremonies")],
    ),
    of("parenting", "Parenting", &[]),
    of(
        "spirituality-faith",
        "Spirituality & Faith",
        &[to("church-gathering", "Church Gathering")],
    ),
    of(
        "visual-arts",
        "Visual Arts",
        &[to("photography", "Photography")],
    ),
    of("literature-books", "Literature & Books", &[]),
    of("comedy-humour", "Comedy & Humour", &[]),
    of(
        "environment-climate",
        "Environment & Climate",
        &[to("forestry", "Forestry")],
    ),
    of("diaspora-migration", "Diaspora & Migration", &[]),
    of(
        "housing-urban-development",
        "Housing & Urban Development",
        &[to("construction", "Construction")],
    ),
    of(
        "wildlife-conservation",
        "Wildlife & Conservation",
        &[
            to("birdwatching", "Birdwatching"),
            to("conservation", "Conservation"),
            to("wildlife-research", "Wildlife Research"),
        ],
    ),
    of(
        "automotive-transport",
        "Automotive & Transport",
        &[
            to("driving", "Driving"),
            to("commuting", "Commuting"),
            to("flying", "Flying"),
            to("trucking", "Cross-Border Trucking"),
            to("shipping", "Marine & Ferry"),
        ],
    ),
    of("mental-health-wellness", "Mental Health & Wellness", &[]),
    of("african-identity", "African Identity", &[]),
    of("maker-culture-diy", "Maker Culture & DIY", &[]),
];

/// Whether the list has this interest. An id it does not have is never saved.
#[must_use]
pub fn is_interest(id: &str) -> bool {
    INTERESTS.iter().any(|interest| interest.id == id)
}

/// Whether the list has this activity.
#[must_use]
pub fn is_activity(id: &str) -> bool {
    INTERESTS
        .iter()
        .flat_map(|interest| interest.activities)
        .any(|activity| activity.id == id)
}

import type { IconName } from "./site-icons";

/*
 * The subjects a person can pick for a project: 40 of them, each with its own icon and a colour.
 *
 * The ids and names are Mukoko's interest categories, so a project about farming and an interest in
 * farming look the same in every app. Store `id` and `tone`, never the drawing or a hex value: the
 * icon is drawn from `site-icons` and the colour is a palette token, so both follow the theme.
 * An id is kept for good, because apps store it. Draw the folder icon for an id you do not know.
 */

/** The colours to choose from. Sodalite is Shamwari's own and copper is Bundu's, so neither is here. */
export const PROJECT_TONES = ["cobalt", "tanzanite", "malachite", "gold", "terracotta"] as const;

export type ProjectTone = (typeof PROJECT_TONES)[number];

export interface ProjectIcon {
  id: string;
  /** The English name, for the choice's label. */
  name: string;
  /** The glyph's name in `site-icons`. */
  icon: IconName;
  /** The colour it starts with. A person can choose another. */
  tone: ProjectTone;
}

export const PROJECT_ICONS: readonly ProjectIcon[] = [
  { id: "technology", name: "Technology", icon: "cpu", tone: "cobalt" },
  { id: "ai-machine-learning", name: "AI & Machine Learning", icon: "bot", tone: "cobalt" },
  { id: "crypto-web3", name: "Crypto & Web3", icon: "bitcoin", tone: "cobalt" },
  { id: "business", name: "Business", icon: "briefcase", tone: "cobalt" },
  { id: "fintech-mobile-money", name: "Fintech & Mobile Money", icon: "wallet", tone: "cobalt" },
  { id: "agriculture", name: "Agriculture", icon: "sprout", tone: "gold" },
  { id: "investment", name: "Investment", icon: "trending-up", tone: "cobalt" },
  { id: "real-estate", name: "Real Estate", icon: "home", tone: "cobalt" },
  { id: "music", name: "Music", icon: "music", tone: "tanzanite" },
  { id: "film-tv", name: "Film & TV", icon: "film", tone: "tanzanite" },
  { id: "gaming-esports", name: "Gaming & Esports", icon: "gamepad", tone: "tanzanite" },
  { id: "celebrity-pop-culture", name: "Celebrity & Pop Culture", icon: "star", tone: "tanzanite" },
  { id: "football", name: "Football", icon: "football", tone: "malachite" },
  { id: "other-sports", name: "Other Sports", icon: "trophy", tone: "malachite" },
  { id: "fitness-wellness", name: "Fitness & Wellness", icon: "dumbbell", tone: "malachite" },
  { id: "african-culture", name: "African Culture", icon: "drum", tone: "tanzanite" },
  { id: "fashion-style", name: "Fashion & Style", icon: "shirt", tone: "tanzanite" },
  { id: "food-cuisine", name: "Food & Cuisine", icon: "utensils", tone: "gold" },
  { id: "travel-tourism", name: "Travel & Tourism", icon: "plane", tone: "malachite" },
  { id: "politics-governance", name: "Politics & Governance", icon: "landmark", tone: "cobalt" },
  { id: "world-news", name: "World News", icon: "globe", tone: "cobalt" },
  { id: "local-news", name: "Local News", icon: "newspaper", tone: "cobalt" },
  { id: "education", name: "Education", icon: "graduation-cap", tone: "cobalt" },
  { id: "science-research", name: "Science & Research", icon: "flask", tone: "cobalt" },
  { id: "history", name: "History", icon: "scroll-text", tone: "cobalt" },
  { id: "languages-learning", name: "Languages & Learning", icon: "languages", tone: "cobalt" },
  { id: "relationships-family", name: "Relationships & Family", icon: "heart", tone: "terracotta" },
  { id: "parenting", name: "Parenting", icon: "baby", tone: "terracotta" },
  { id: "spirituality-faith", name: "Spirituality & Faith", icon: "flame", tone: "gold" },
  { id: "visual-arts", name: "Visual Arts", icon: "palette", tone: "tanzanite" },
  { id: "literature-books", name: "Literature & Books", icon: "book-open", tone: "tanzanite" },
  { id: "comedy-humour", name: "Comedy & Humour", icon: "laugh", tone: "tanzanite" },
  { id: "environment-climate", name: "Environment & Climate", icon: "leaf", tone: "malachite" },
  { id: "diaspora-migration", name: "Diaspora & Migration", icon: "route", tone: "cobalt" },
  { id: "housing-urban-development", name: "Housing & Urban Development", icon: "building", tone: "cobalt" },
  { id: "wildlife-conservation", name: "Wildlife & Conservation", icon: "paw-print", tone: "malachite" },
  { id: "automotive-transport", name: "Automotive & Transport", icon: "car", tone: "cobalt" },
  { id: "mental-health-wellness", name: "Mental Health & Wellness", icon: "brain", tone: "malachite" },
  { id: "african-identity", name: "African Identity", icon: "fingerprint", tone: "tanzanite" },
  { id: "maker-culture-diy", name: "Maker Culture & DIY", icon: "hammer", tone: "tanzanite" },
];

/** The project icon with this id, or undefined for one this version does not know. */
export const projectIcon = (id: string | undefined) => PROJECT_ICONS.find((one) => one.id === id);

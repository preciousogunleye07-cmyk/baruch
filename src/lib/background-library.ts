/** Backgrounds that come with Baruch, in public/backgrounds. */
export interface LibraryBackground {
  id: string
  name: string
  /** A bright picture, so the words on it should be dark. */
  light?: boolean
}

export const BACKGROUND_LIBRARY: LibraryBackground[] = [
  { id: "navy-gold-cross", name: "Gold cross on navy" },
  { id: "charcoal-cross", name: "Glowing cross" },
  { id: "light-cross", name: "Cross of light" },
  { id: "beam-cross", name: "Light on the cross" },
  { id: "purple-cross", name: "Purple and gold cross" },
  { id: "crown", name: "Crown on red" },
  { id: "crown-of-thorns", name: "Crown of thorns" },
  { id: "open-bible", name: "Open Bible" },
  { id: "three-crosses", name: "Three crosses" },
  { id: "hill-cross", name: "Cross on the hill" },
  { id: "stained-glass", name: "Stained glass" },
  { id: "fish", name: "Fish symbol" },
  { id: "sky-dove", name: "Dove in the sky", light: true },
  { id: "cream-dove", name: "Dove on cream", light: true },
  { id: "lamb", name: "Lamb", light: true },
  { id: "shepherd-staff", name: "Shepherd’s staff", light: true },
  { id: "empty-tomb", name: "Empty tomb", light: true },
  { id: "olive-branch", name: "Olive branch", light: true },
  { id: "wheat-cross", name: "Wheat and cross", light: true },
  { id: "window-cross", name: "Window cross", light: true },
  { id: "sunset-cross", name: "Cross at sunset", light: true },
  { id: "navy-rays", name: "Navy light rays" },
  { id: "charcoal", name: "Charcoal" },
  { id: "starry-night", name: "Starry night" },
  { id: "sea-dawn", name: "Sea at dawn" },
  { id: "mountain-lake", name: "Mountain lake" },
  { id: "golden-clouds", name: "Golden clouds" },
  { id: "candlelight", name: "Candlelight" },
  { id: "indigo-adire", name: "Indigo adire" },
  { id: "gold-marble", name: "Gold marble" },
  { id: "walnut-wood", name: "Dark wood" },
  { id: "rain-glass", name: "Rain on glass" },
  { id: "desert-dusk", name: "Desert dusk" },
  { id: "parchment", name: "Parchment", light: true },
  { id: "cream-light", name: "Cream light", light: true },
]

export const backgroundUrl = (id: string) => `/backgrounds/${id}.webp`
export const thumbnailUrl = (id: string) => `/backgrounds/thumbs/${id}.webp`

/**
 * Themes keep their pictures inside them, so a look still works when it is
 * copied to another computer or sent to OBS.
 */
export async function backgroundDataUrl(id: string): Promise<string> {
  const blob = await (await fetch(backgroundUrl(id))).blob()
  return await new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result))
    reader.onerror = () => reject(reader.error ?? new Error("Could not read the picture"))
    reader.readAsDataURL(blob)
  })
}

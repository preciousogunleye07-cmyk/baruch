import { useBroadcastStore } from "@/stores/broadcast-store"
import { pickThemeBackgroundImage } from "@/lib/theme-designer-files"
import { Slider } from "@/components/ui/slider"
import { Input } from "@/components/ui/input"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select"
import { Button } from "@/components/ui/button"
import { SurfaceControls } from "@/components/broadcast/surface-properties"
import { buildColorWithOpacity, parseColorOpacity } from "@/lib/color-utils"
import { useState } from "react"
import {
  ArrowDownLeftIcon,
  ArrowDownRightIcon,
  ArrowUpLeftIcon,
  ArrowUpRightIcon,
  BanIcon,
  CheckIcon,
  EyeIcon,
  EyeOffIcon,
  ImageUpIcon,
  LoaderCircleIcon,
  MoonIcon,
  PaletteIcon,
  PanelLeftIcon,
  PanelRightIcon,
  ScanIcon,
  SunIcon,
  Trash2Icon,
} from "lucide-react"
import { DEFAULT_LOGO } from "@/lib/verse-renderer"
import type { ThemeLogo } from "@/types/broadcast"
import { BACKGROUND_LIBRARY, backgroundDataUrl, thumbnailUrl } from "@/lib/background-library"

const LOGO_PLACES: { value: ThemeLogo["position"]; name: string; icon: typeof BanIcon }[] = [
  { value: "top-left", name: "Top left corner", icon: ArrowUpLeftIcon },
  { value: "top-right", name: "Top right corner", icon: ArrowUpRightIcon },
  { value: "bottom-left", name: "Bottom left corner", icon: ArrowDownLeftIcon },
  { value: "bottom-right", name: "Bottom right corner", icon: ArrowDownRightIcon },
  { value: "band-left", name: "On the band, left of the words", icon: PanelLeftIcon },
  { value: "band-right", name: "On the band, right of the words", icon: PanelRightIcon },
]

/** Small and see-through stays sharp on screen and keeps saving quick. */
async function shrinkLogo(file: File): Promise<string> {
  const url = URL.createObjectURL(file)
  try {
    const img = new Image()
    img.src = url
    await img.decode()
    const k = Math.min(1, 600 / Math.max(img.naturalWidth, img.naturalHeight))
    const canvas = document.createElement("canvas")
    canvas.width = Math.round(img.naturalWidth * k)
    canvas.height = Math.round(img.naturalHeight * k)
    canvas.getContext("2d")?.drawImage(img, 0, 0, canvas.width, canvas.height)
    return canvas.toDataURL("image/png")
  } finally {
    URL.revokeObjectURL(url)
  }
}

/** The church logo: uploaded once for every look, placed per look. */
function ChurchLogo() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const logo = useBroadcastStore((s) => s.churchLogo)
  const setLogo = useBroadcastStore((s) => s.setChurchLogo)
  const update = useBroadcastStore((s) => s.updateDraftNested)
  if (!draftTheme) return null
  const place = draftTheme.logo ?? DEFAULT_LOGO
  const setPlace = (change: Partial<ThemeLogo>) => update("logo", { ...place, ...change })
  const pick = (
    <label className="inline-flex cursor-pointer items-center gap-2 rounded-md border border-input px-3 py-2 text-sm hover:bg-accent">
      <ImageUpIcon className="size-4" />
      {logo ? "Replace" : "Upload church logo"}
      <input
        type="file"
        accept="image/png,image/jpeg,image/webp,image/svg+xml"
        className="sr-only"
        onChange={async (e) => {
          const file = e.target.files?.[0]
          e.target.value = ""
          if (file) setLogo(await shrinkLogo(file))
        }}
      />
    </label>
  )
  return (
    <div className="flex flex-col gap-3 border-b border-border pb-4">
      <p className="text-sm font-medium">Church logo</p>
      {!logo ? (
        <>
          {pick}
          <p className="text-xs text-muted-foreground">
            A PNG with a see-through background looks best. It is shared by all your looks.
          </p>
        </>
      ) : (
        <>
          <div className="flex items-center gap-2">
            <img src={logo} alt="Church logo" className="h-10 max-w-24 rounded bg-[repeating-conic-gradient(#3f3f46_0_25%,#27272a_0_50%)] [background-size:10px_10px] object-contain p-1" />
            {pick}
            <Button
              type="button"
              size="icon"
              variant={place.visible ? "default" : "outline"}
              aria-pressed={place.visible}
              aria-label={place.visible ? "Showing in this look" : "Hidden in this look"}
              title={place.visible ? "Showing in this look" : "Hidden in this look"}
              onClick={() => setPlace({ visible: !place.visible })}
            >
              {place.visible ? <EyeIcon /> : <EyeOffIcon />}
            </Button>
            <Button type="button" size="icon" variant="ghost" aria-label="Remove logo" title="Remove logo" onClick={() => setLogo(null)}>
              <Trash2Icon />
            </Button>
          </div>
          {place.visible && (
            <>
              <div className="flex flex-col gap-1.5">
                <label className="text-xs font-medium text-muted-foreground">Where</label>
                <div className="flex flex-wrap gap-1.5">
                  {LOGO_PLACES.map((p) => (
                    <Button
                      key={p.value}
                      type="button"
                      size="icon"
                      variant={place.position === p.value ? "default" : "outline"}
                      className={place.position === p.value ? "ring-2 ring-primary" : undefined}
                      aria-label={p.name}
                      title={p.name}
                      onClick={() => setPlace({ position: p.value })}
                    >
                      <p.icon />
                    </Button>
                  ))}
                </div>
              </div>
              <div className="flex flex-col gap-1.5">
                <div className="flex items-center justify-between">
                  <label className="text-xs font-medium text-muted-foreground">Size</label>
                  <span className="text-xs tabular-nums text-muted-foreground">{place.size}%</span>
                </div>
                <Slider min={3} max={30} step={1} value={[place.size]} onValueChange={([size]) => setPlace({ size })} />
              </div>
              <div className="flex flex-col gap-1.5">
                <div className="flex items-center justify-between">
                  <label className="text-xs font-medium text-muted-foreground">How solid</label>
                  <span className="text-xs tabular-nums text-muted-foreground">{Math.round(place.opacity * 100)}%</span>
                </div>
                <Slider min={10} max={100} step={5} value={[Math.round(place.opacity * 100)]} onValueChange={([v]) => setPlace({ opacity: v / 100 })} />
              </div>
            </>
          )}
        </>
      )}
    </div>
  )
}

/**
 * The band or box the words sit on, and a see-through background for OBS
 * and NDI: the quick controls for lower thirds.
 */
function BehindWords() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)
  if (!draftTheme) return null
  const box = draftTheme.textBox
  const seeThrough = draftTheme.background.type === "transparent"
  const setBox = (change: Partial<typeof box>) => update("textBox", { ...box, ...change })
  const band = !box.enabled ? "none" : box.color.toLowerCase() === "#000000" ? "dark" : box.color.toLowerCase() === "#ffffff" ? "light" : "colour"
  const choices = [
    { key: "none", name: "No band, words only", icon: BanIcon, apply: () => setBox({ enabled: false }) },
    { key: "dark", name: "Dark band", icon: MoonIcon, apply: () => setBox({ enabled: true, color: "#000000" }) },
    { key: "light", name: "Light band", icon: SunIcon, apply: () => setBox({ enabled: true, color: "#ffffff" }) },
  ]
  return (
    <div className="flex flex-col gap-3 border-b border-border pb-4">
      <div className="flex items-center justify-between gap-2">
        <div>
          <p className="text-sm font-medium">See-through background</p>
          <p className="text-xs text-muted-foreground">For lower thirds in OBS or over NDI video.</p>
        </div>
        <Button
          type="button"
          size="icon"
          variant={seeThrough ? "default" : "outline"}
          className={seeThrough ? "ring-2 ring-primary" : undefined}
          aria-pressed={seeThrough}
          aria-label="See-through background"
          title="See-through background"
          onClick={() => update("background.type", seeThrough ? "solid" : "transparent")}
        >
          <ScanIcon />
        </Button>
      </div>
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Band behind the words</label>
        <div className="flex items-center gap-1.5">
          {choices.map((c) => (
            <Button
              key={c.key}
              type="button"
              size="icon"
              variant={band === c.key ? "default" : "outline"}
              className={band === c.key ? "ring-2 ring-primary" : undefined}
              aria-label={c.name}
              title={c.name}
              onClick={c.apply}
            >
              <c.icon />
            </Button>
          ))}
          <label
            title="Band colour"
            className={`relative flex size-9 cursor-pointer items-center justify-center rounded-md border border-input ${band === "colour" ? "ring-2 ring-primary" : ""}`}
          >
            <PaletteIcon className="size-4" style={{ color: box.enabled ? box.color : undefined }} />
            <input
              type="color"
              aria-label="Band colour"
              className="absolute inset-0 cursor-pointer opacity-0"
              value={box.color.startsWith("#") && box.color.length === 7 ? box.color : "#000000"}
              onChange={(e) => setBox({ enabled: true, color: e.target.value })}
            />
          </label>
        </div>
      </div>
      {box.enabled && (
        <>
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <label className="text-xs font-medium text-muted-foreground">How solid</label>
              <span className="text-xs tabular-nums text-muted-foreground">{Math.round(box.opacity * 100)}%</span>
            </div>
            <Slider min={0} max={100} step={5} value={[Math.round(box.opacity * 100)]} onValueChange={([v]) => setBox({ opacity: v / 100 })} />
          </div>
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <label className="text-xs font-medium text-muted-foreground">Rounded corners</label>
              <span className="text-xs tabular-nums text-muted-foreground">{box.borderRadius}</span>
            </div>
            <Slider min={0} max={80} step={2} value={[box.borderRadius]} onValueChange={([v]) => setBox({ borderRadius: v })} />
          </div>
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <label className="text-xs font-medium text-muted-foreground">Space around the words</label>
              <span className="text-xs tabular-nums text-muted-foreground">{box.padding}</span>
            </div>
            <Slider min={0} max={120} step={4} value={[box.padding]} onValueChange={([v]) => setBox({ padding: v })} />
          </div>
        </>
      )}
    </div>
  )
}

/** Ready-made pictures, one click to use. Words change colour to stay readable. */
function BackgroundLibrary() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)
  const [chosen, setChosen] = useState<string | null>(null)
  const [loading, setLoading] = useState<string | null>(null)
  if (!draftTheme) return null

  const choose = async (id: string, light: boolean) => {
    setLoading(id)
    try {
      const url = await backgroundDataUrl(id)
      const image = draftTheme.background.image
      update("background.type", "image")
      update("background.image", {
        url,
        fit: "cover",
        blur: image?.blur ?? 0,
        brightness: image?.brightness ?? 100,
        tint: image?.tint ?? null,
      })
      const words = light ? "#1c1917" : "#ffffff"
      update("verseText.color", words)
      update("reference.color", light ? "#57534e" : "#f5f5f4")
      setChosen(id)
    } finally {
      setLoading(null)
    }
  }

  return (
    <div className="flex flex-col gap-1.5">
      <label className="text-xs font-medium text-muted-foreground">Baruch backgrounds</label>
      <div className="grid grid-cols-3 gap-1.5">
        {BACKGROUND_LIBRARY.map((b) => (
          <button
            key={b.id}
            type="button"
            title={b.name}
            aria-label={`Use ${b.name}`}
            onClick={() => void choose(b.id, Boolean(b.light))}
            className="relative aspect-video overflow-hidden rounded-md border border-border hover:ring-2 hover:ring-primary focus-visible:ring-2 focus-visible:ring-primary focus-visible:outline-none"
          >
            <img src={thumbnailUrl(b.id)} alt="" loading="lazy" className="size-full object-cover" />
            {(loading === b.id || chosen === b.id) && (
              <span className="absolute inset-0 flex items-center justify-center bg-black/40 text-white">
                {loading === b.id ? <LoaderCircleIcon className="size-4 animate-spin" /> : <CheckIcon className="size-4" />}
              </span>
            )}
          </button>
        ))}
      </div>
      <p className="text-xs text-muted-foreground">
        The words switch to dark or light to suit the picture. Your own fonts: install a font on this
        computer and restart Baruch, and it appears in the font list.
      </p>
    </div>
  )
}

function SolidSection() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)

  if (!draftTheme) return null

  return (
    <div className="flex flex-col gap-1.5">
      <label className="text-xs font-medium text-muted-foreground">Background Color</label>
      <div className="flex items-center gap-2">
        <input
          type="color"
          value={draftTheme.background.color}
          onChange={(e) => update("background.color", e.target.value)}
          className="h-7 w-8 cursor-pointer rounded border border-input bg-transparent p-0.5"
        />
        <Input
          value={draftTheme.background.color}
          onChange={(e) => {
            const v = e.target.value
            if (/^#[0-9a-fA-F]{6}$/.test(v)) {
              update("background.color", v)
            }
          }}
          className="w-24 font-mono"
        />
      </div>
    </div>
  )
}

function GradientSection() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)

  if (!draftTheme || !draftTheme.background.gradient) return null

  const gradient = draftTheme.background.gradient
  const stop0 = gradient.stops[0] ?? { color: "#000000", position: 0 }
  const stop1 = gradient.stops[1] ?? { color: "#ffffff", position: 100 }

  return (
    <div className="flex flex-col gap-3">
      {/* Gradient Type */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Gradient Type</label>
        <Select
          value={gradient.type}
          onValueChange={(v) => update("background.gradient.type", v)}
        >
          <SelectTrigger className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="linear">Linear</SelectItem>
            <SelectItem value="radial">Radial</SelectItem>
          </SelectContent>
        </Select>
      </div>

      {/* Angle (only for linear) */}
      {gradient.type === "linear" && (
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <label className="text-xs font-medium text-muted-foreground">Angle</label>
            <span className="text-xs tabular-nums text-muted-foreground">{gradient.angle}&deg;</span>
          </div>
          <Slider
            min={0}
            max={360}
            step={1}
            value={[gradient.angle]}
            onValueChange={([v]) => update("background.gradient.angle", v)}
          />
        </div>
      )}

      {/* Color Stop 1 */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Color Stop 1</label>
        <div className="flex items-center gap-2">
          <input
            type="color"
            value={stop0.color}
            onChange={(e) => update("background.gradient.stops.0.color", e.target.value)}
            className="h-7 w-8 cursor-pointer rounded border border-input bg-transparent p-0.5"
          />
          <Input
            value={stop0.color}
            onChange={(e) => {
              const v = e.target.value
              if (/^#[0-9a-fA-F]{6}$/.test(v)) {
                update("background.gradient.stops.0.color", v)
              }
            }}
            className="w-20 font-mono"
          />
        </div>
        <div className="flex items-center justify-between">
          <label className="text-xs font-medium text-muted-foreground">Position</label>
          <span className="text-xs tabular-nums text-muted-foreground">{stop0.position}%</span>
        </div>
        <Slider
          min={0}
          max={100}
          step={1}
          value={[stop0.position]}
          onValueChange={([v]) => update("background.gradient.stops.0.position", v)}
        />
      </div>

      {/* Color Stop 2 */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Color Stop 2</label>
        <div className="flex items-center gap-2">
          <input
            type="color"
            value={stop1.color}
            onChange={(e) => update("background.gradient.stops.1.color", e.target.value)}
            className="h-7 w-8 cursor-pointer rounded border border-input bg-transparent p-0.5"
          />
          <Input
            value={stop1.color}
            onChange={(e) => {
              const v = e.target.value
              if (/^#[0-9a-fA-F]{6}$/.test(v)) {
                update("background.gradient.stops.1.color", v)
              }
            }}
            className="w-20 font-mono"
          />
        </div>
        <div className="flex items-center justify-between">
          <label className="text-xs font-medium text-muted-foreground">Position</label>
          <span className="text-xs tabular-nums text-muted-foreground">{stop1.position}%</span>
        </div>
        <Slider
          min={0}
          max={100}
          step={1}
          value={[stop1.position]}
          onValueChange={([v]) => update("background.gradient.stops.1.position", v)}
        />
      </div>
    </div>
  )
}

function ImageSection() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)

  if (!draftTheme || !draftTheme.background.image) return null

  const image = draftTheme.background.image
  const tint = image.tint ? parseColorOpacity(image.tint) : { hex: "#000000", opacity: 50 }

  return (
    <div className="flex flex-col gap-3">
      {/* Image Source */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Background Image</label>
        <Button
          variant="outline"
          size="sm"
          className="w-full"
          onClick={() => {
            void (async () => {
              const dataUrl = await pickThemeBackgroundImage()
              if (dataUrl) update("background.image.url", dataUrl)
            })()
          }}
        >
          Change Image
        </Button>
      </div>

      {/* Fit Mode */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Fit Mode</label>
        <Select
          value={image.fit}
          onValueChange={(v) => update("background.image.fit", v)}
        >
          <SelectTrigger className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="cover">Cover</SelectItem>
            <SelectItem value="contain">Contain</SelectItem>
            <SelectItem value="stretch">Stretch</SelectItem>
          </SelectContent>
        </Select>
      </div>

      {/* Effects */}
      <div className="flex flex-col gap-3 border-t pt-3">
        <h4 className="text-xs font-semibold">Effects</h4>

        {/* Blur */}
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <label className="text-xs font-medium text-muted-foreground">Blur</label>
            <span className="text-xs tabular-nums text-muted-foreground">{image.blur}px</span>
          </div>
          <Slider
            min={0}
            max={50}
            step={1}
            value={[image.blur]}
            onValueChange={([v]) => update("background.image.blur", v)}
          />
        </div>

        {/* Brightness */}
        <div className="flex flex-col gap-1.5">
          <div className="flex items-center justify-between">
            <label className="text-xs font-medium text-muted-foreground">Brightness</label>
            <span className="text-xs tabular-nums text-muted-foreground">{image.brightness}%</span>
          </div>
          <Slider
            min={0}
            max={200}
            step={1}
            value={[image.brightness]}
            onValueChange={([v]) => update("background.image.brightness", v)}
          />
        </div>
      </div>

      {/* Color Overlay */}
      <div className="flex flex-col gap-3 border-t pt-3">
        <div className="flex items-center justify-between">
          <h4 className="text-xs font-semibold">Color Overlay</h4>
          <input
            type="checkbox"
            checked={image.tint !== null}
            onChange={(e) => {
              if (e.target.checked) {
                update("background.image.tint", buildColorWithOpacity("#000000", 50))
              } else {
                update("background.image.tint", null)
              }
            }}
            className="h-4 w-4 rounded border-input accent-primary"
          />
        </div>

        {image.tint !== null && (
          <div className="flex flex-col gap-1.5">
            <div className="flex items-center gap-2">
              <input
                type="color"
                value={tint.hex}
                onChange={(e) =>
                  update("background.image.tint", buildColorWithOpacity(e.target.value, tint.opacity))
                }
                className="h-7 w-8 cursor-pointer rounded border border-input bg-transparent p-0.5"
              />
              <Input
                value={tint.hex}
                onChange={(e) => {
                  const v = e.target.value
                  if (/^#[0-9a-fA-F]{6}$/.test(v)) {
                    update("background.image.tint", buildColorWithOpacity(v, tint.opacity))
                  }
                }}
                className="w-20 font-mono"
              />
            </div>
            <div className="flex items-center justify-between">
              <label className="text-xs font-medium text-muted-foreground">Opacity</label>
              <span className="text-xs tabular-nums text-muted-foreground">{tint.opacity}%</span>
            </div>
            <Slider
              min={0}
              max={100}
              step={1}
              value={[tint.opacity]}
              onValueChange={([v]) =>
                update("background.image.tint", buildColorWithOpacity(tint.hex, v))
              }
            />
          </div>
        )}
      </div>
    </div>
  )
}

function TransparentSection() {
  return (
    <div className="rounded-md border border-dashed p-3">
      <p className="text-xs text-muted-foreground">
        Background is transparent for NDI overlay mode
      </p>
    </div>
  )
}

export function BackgroundProperties() {
  const draftTheme = useBroadcastStore((s) => s.draftTheme)
  const update = useBroadcastStore((s) => s.updateDraftNested)

  if (!draftTheme) return null

  const bgType = draftTheme.background.type

  return (
    <div className="flex flex-col gap-3">
      {/* Background Type */}
      <div className="flex flex-col gap-1.5">
        <label className="text-xs font-medium text-muted-foreground">Background Type</label>
        <Select
          value={bgType}
          onValueChange={(v) => {
            update("background.type", v)
            // Initialize gradient/image if switching to those types
            if (v === "gradient" && !draftTheme.background.gradient) {
              update("background.gradient", {
                type: "linear",
                angle: 180,
                stops: [
                  { color: "#000000", position: 0 },
                  { color: "#ffffff", position: 100 },
                ],
              })
            }
            if (v === "image" && !draftTheme.background.image) {
              update("background.image", {
                url: "",
                fit: "cover",
                blur: 0,
                brightness: 100,
                tint: null,
              })
            }
          }}
        >
          <SelectTrigger className="w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="solid">Solid Color</SelectItem>
            <SelectItem value="gradient">Gradient</SelectItem>
            <SelectItem value="image">Image</SelectItem>
            <SelectItem value="transparent">Transparent</SelectItem>
          </SelectContent>
        </Select>
      </div>

      <ChurchLogo />
      <BehindWords />
      <BackgroundLibrary />

      {/* Conditional sections */}
      {bgType === "solid" && <SolidSection />}
      {bgType === "gradient" && <GradientSection />}
      {bgType === "image" && <ImageSection />}
      {bgType === "transparent" && <TransparentSection />}

      {/* The container the reference + verse sit in — always available. */}
      <SurfaceControls
        prefix="textBox"
        title="Text Container"
        description="The box the reference and verse sit in"
      />
    </div>
  )
}

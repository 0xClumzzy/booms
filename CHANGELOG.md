# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial release of booms v0.1.0
- Core framework: `App` event loop, `Grid` cell renderer, `Term` terminal backend, `layout` engine
- Built-in widgets: `Text`, `Block`, `Input`, `List`, `Scrollbar`, `MarkdownText`, `Asciify`, `Panel`
- Data widgets: `Gauge`, `LineGauge`, `Sparkline`, `BarChart`, `Tabs`, `Table`
- Orb animations: `PulseOrb`, `CrystalOrb`, `RingOrb`, `LiquidGooeyOrb`, `WaveOrb`, `SpinnerOrb`, `GlassOrb`, `NeonOrb`, `AuraOrb`, `CometOrb`, `HeartbeatOrb`, `ThinkingOrb`, `RippleOrb`, `MorphOrb`
- Animation primitives: `Anim` (eased), `Spring` (spring physics), `Easing` curves
- View transitions: `Fade`, `Slide`, `Cube` via `Transition`
- Markdown rendering: `render_markdown`, `MarkdownText` widget (GitHub-flavored)
- Asciify animations: `AsciifyEffect` (Wave, Fog, Orbits, Pulses) with Bayer dithering
- Panel features: 4 border types, wrap-around titles, opacity/transparency support
- Crisp transparency: `Style::opacity`, `App::set_canvas_colors` for theme-aware glass panels
- Starship-style prompt: `StarshipPrompt`, `StarshipInput` with capsules and clock
- Mouse + bracketed paste + focus events
- Optional feature `ratatui`: `RatatuiView` to embed real ratatui widgets
- Optional feature `gpu`: `GpuSurface` for headless wgpu plasma shader rendering
- AI agent harness example with streaming markdown, glass panels, orb indicators
- Theme system: `theme` module with Catppuccin (Mocha/Latte), Gruvbox, Nord, Rosé Pine, Tokyo Night and Solarized palettes, semantic `Theme` roles, and smooth RGB `gradient` / `Theme::aurora` helpers
- Looping `Oscillator` + `Wave` animation primitives for breathing and shimmer effects
- More `Easing` curves: `QuadIn/Out/InOut`, `CubicIn/Out/InOut`, `ExpoOut`, `BackOut`, `CircInOut`
- `Transition::bloom`: a soft radial reveal transition
- `TextAlign` for `Text`, `Rect::intersection`, `grid::truncate_width`
- `examples/cozy.rs`: a breathing aurora showcase
- Clean clippy, rustfmt, cargo audit

### Changed
- `Anim::update` now applies the easing curve to the stored value, so eased animations actually glide between values (previously only the returned progress was eased)
- Markdown rendering: word-aware wrapping, wrapped headings with level markers, nested blockquotes that repeat their bar, rounded and padded code blocks, `✗`/`✓` task markers
- Orbs now share aspect-correct shading helpers and render smoother edges and color gradients (`AuraOrb`, `GlassOrb`, `NeonOrb`, `RippleOrb`, `CometOrb`, `HeartbeatOrb`, `MorphOrb`, `WaveOrb`)
- `Fade` transition uses ordered Bayer dithering; slide transitions now all slide (previously left/up revealed)
- Data widgets: gauges use partial blocks and gradient fills, sparklines glow with height, tabs draw a selected pill, tables get a header separator, zebra rows and cell truncation
- `Panel` content honors embedded newlines; `Text` keeps blank lines and supports alignment
- `MorphOrb` interpolates between shapes instead of snapping
- `LiquidGooeyOrb` no longer reads the wall clock for its wobble

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- `App` reverse focus wrapped incorrectly (`wrapping_sub` modulo bug)
- `layout` could lose the remaining space when the last flex entry had zero weight
- `AuraOrb` was vertically off-center (aspect correction used the wrong origin)
- `Panel` titles containing spaces showed the border glyph between words
- `Text` and `Panel` silently dropped empty lines
- Gradients now blend named ANSI colors through their RGB values instead of snapping at the midpoint

### Performance
- The diff renderer no longer clones the whole grid every frame: unchanged rows are skipped, escape sequences are batched into one reused buffer, the cursor is only moved when needed, and the previous frame is updated in place
- `Grid::clear` and `Grid::fill_rect` use slice fills and clip to the grid; `set_str` resolves its style once
- Transition compositing reuses a scratch grid instead of cloning per frame

### Security
- N/A

---

## Release Notes Template

When releasing a new version, use this template:

```markdown
## [X.Y.Z] - YYYY-MM-DD

### Added
- ...

### Changed
- ...

### Deprecated
- ...

### Removed
- ...

### Fixed
- ...

### Security
- ...
```
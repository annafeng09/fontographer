<h1 align="center">Fontographer - Glyph Editor and Font Compiler for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-dc2626?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Fontographer - glyph outline editor, type design software, OpenType export, kerning pairs</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Fontographer on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Assistant</h2>

<p align="center">
  <a href="https://annafeng09.github.io/fontographer/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fontographer

Fontographer is a type design application from FontLab Ltd. for drawing glyph outlines, editing spacing and kerning, and generating finished font files. It targets typographers producing print and screen typefaces on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 16 GB |
| GPU | OpenGL 2.1 capable | Dedicated GPU with OpenGL 4.x |
| Storage | 500 MB free | 2 GB SSD free |
| Font formats | TrueType and Type 1 output | OpenType (CFF) and Variable Font export |

## Recipes

### Recipe 1: Draw a new glyph from an imported scan

Trace a drawn letterform into a clean outline.

1. Open `File > New Font` and set the UPM to 1000.
2. Choose `File > Import > Background Image` and load your scan at 300 dpi or higher.
3. Select the Pen tool, set the background to 40% opacity in the Layers panel, and trace the contour.
4. Close the path with `Contour > Close` and check direction with `Contour > Correct Direction`.

**Gotcha:** Background images are not embedded in the font file and are lost if you move the `.fog` document without copying the bitmap.

### Recipe 2: Set spacing and kerning for a full alphabet

Balance sidebearings before you touch individual pairs.
​
1. Open `Window > Metrics` and switch to the Metrics panel view.
2. Set the left and right sidebearings using the `HH` pair as your reference, then copy values with `Metrics > Copy Metrics`.
3. Open `Window > Kerning` and add pairs with the pair editor, entering values in font units.
4. Run `Metrics > Auto Kern` only on the pairs you have not tuned by hand.

**Gotcha:** Auto Kerning overwrites existing pair values without warning, so save a copy of the document first.

### Recipe 3: Rebuild a legacy PostScript Type 1 face

Convert an old Type 1 font into an editable project.

1. Choose `File > Open` and select the `.pfb` file along with its `.pfm` metrics file.
2. Confirm the encoding dialog matches the original character set.
3. Run `Tools > Check Paths` and repair overlapping or open contours.
4. Save as `.fog` and then generate TrueType with `File > Generate Font Files`.

**Gotcha:** Type 1 hint replacement data is discarded on import, so hinted stems must be re-added in the hint editor.

### Recipe 4: Export an OpenType font with kerning intact

Produce a finished `.otf` that keeps your pair data.

1. Open `File > Generate Font Files` and select OpenType (CFF) as the output.
2. In the Options dialog, tick `Include Kerning Pairs` and `Include Hinting`.
3. Set the family name, style name, and PostScript name fields to match your design.
4. Click Generate and open the result in `File > Open` to verify the kerning table loaded.

**Gotcha:** Family and style names must be unique in the system font folder, or Windows will substitute the older installed copy.

### Recipe 5: Build accented characters with composite glyphs

Derive lowercase accents from base glyphs without redrawing.

1. Open `Element > Add Glyphs` and add the accented range you need.
2. Select a target cell such as `aacute` and choose `Element > Make Composite`.
3. Point the base reference at `a` and the accent reference at `acute`, then adjust the offset in the composite dialog.
4. Repeat for each accented cell and confirm widths with `Window > Metrics`.
​
**Gotcha:** Editing the base glyph later updates every composite that references it, so lock the base before fine-tuning individual accents.

### Recipe 6: Round-trip a font through a PDF proof

Verify rendering before you ship the file.

1. Generate a TrueType build with `File > Generate Font Files`.
2. Install the build with `File > Install Font` or by copying it into the Fonts folder.
3. Open your proof document, apply the font, and print to PDF at 1200 dpi.
4. Compare the PDF output against the outline view and correct any contour errors back in Fontographer.

**Gotcha:** Windows caches font files, so uninstall the previous build and restart the proofing app before judging a revised version.

## FAQ

### How do I get Fontographer to show hinting values on screen?

Enable `View > Show Hints` and zoom past 200%, since hint markers only render at higher magnification.

### Can Fontographer generate variable fonts?

Variable font export is not available in Fontographer; it produces static TrueType, OpenType (CFF), Type 1, and bitmap builds.

### Where does Fontographer store kerning pair data inside a `.fog` file?

Kerning lives in the document's own kerning table and is only written into the font binary when you tick the include option at generation time.

### Why does my exported font show wrong glyph widths in other apps?

Widths come from the metrics window, not the outline bounding box. Recheck sidebearing values and regenerate.

## Notes

Fontographer is a registered trademark of FontLab Ltd. Windows is a trademark of Microsoft Corporation. This page is an independent reference for the Windows release; feature availability and dialog names may differ between versions.

<!-- m:e129d0ad49 -->


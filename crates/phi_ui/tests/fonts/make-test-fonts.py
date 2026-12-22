"""Writes the small test fonts. They have no cap height in their OS/2 table.

Run it with fontTools 4.46.0: python3 crates/phi_ui/tests/fonts/make-test-fonts.py
It writes the fonts next to itself.
"""

import struct
import zlib
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.misc.timeTools import timestampFromString
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import newTable
from fontTools.ttLib.tables.sbixGlyph import Glyph as SbixGlyph
from fontTools.ttLib.tables.sbixStrike import Strike

FOLDER = Path(__file__).resolve().parent
# A fixed time in the head table, so that each run writes the same bytes.
CREATED = timestampFromString("Sun Dec 20 00:00:00 2026")


def box(width, height):
    pen = TTGlyphPen(None)
    pen.moveTo((50, 0))
    pen.lineTo((50, height))
    pen.lineTo((width - 50, height))
    pen.lineTo((width - 50, 0))
    pen.closePath()
    return pen.glyph()


def red_png(size=8):
    """A small opaque red PNG, for a colour bitmap glyph."""

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    rows = b"".join(b"\0" + b"\xff\x00\x00\xff" * size for _ in range(size))
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


def write(path, family, glyphs, weight=400, style="Regular", colors=None, bitmaps=()):
    """A font of `glyphs` (name, character, height) with an OS/2 table of version 1. `colors`
    gives COLR layers, a glyph name and its colour, for each glyph that has them. `bitmaps`
    names the glyphs that also have a colour bitmap in an sbix table."""
    names = [".notdef"] + [name for name, _, _ in glyphs]
    builder = FontBuilder(1000, isTTF=True)
    builder.font.recalcTimestamp = False
    builder.setupHead(
        unitsPerEm=1000, created=CREATED, modified=CREATED, macStyle=2 if style == "Italic" else 0
    )
    builder.setupGlyphOrder(names)
    builder.setupCharacterMap({ord(char): name for name, char, _ in glyphs})
    outlines = {".notdef": box(500, 700)}
    outlines.update({name: box(600, height) for name, _, height in glyphs})
    builder.setupGlyf(outlines)
    builder.setupHorizontalMetrics({name: (600, 50) for name in names})
    builder.setupHorizontalHeader(ascent=900, descent=-200)
    builder.setupNameTable(
        {
            "familyName": family,
            "styleName": style,
            "fullName": f"{family} {style}",
            "psName": family.replace(" ", "") + "-" + style,
        }
    )
    # The italic bits of fsSelection and macStyle.
    italic = {"fsSelection": 1} if style == "Italic" else {}
    builder.setupOS2(version=1, usWeightClass=weight, **italic, sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200)
    builder.setupPost()
    if colors:
        builder.setupCPAL([[color for _, color in colors.values()]])
        builder.setupCOLR(
            {name: [(layer, index)] for index, (name, (layer, _)) in enumerate(colors.items())}
        )
    if bitmaps:
        sbix = newTable("sbix")
        strike = Strike(ppem=64, resolution=72)
        for name in bitmaps:
            strike.glyphs[name] = SbixGlyph(glyphName=name, graphicType="png ", imageData=red_png())
        sbix.strikes[64] = strike
        builder.font["sbix"] = sbix
    builder.save(FOLDER / path)


write("NoCapHeight-Regular.ttf", "No Cap Height", [("A", "A", 650), ("o", "o", 450)])
write("CapFromH-Regular.ttf", "Cap From H", [("H", "H", 640), ("o", "o", 450)])
# Hanken Grotesk has no Cyrillic, so a Zhe comes from one of these fonts.
zhe = [("H", "H", 640), ("Zhe", "\u0416", 640)]
write("FallbackOne-Regular.ttf", "Fallback One", zhe)
write("FallbackTwo-Regular.ttf", "Fallback Two", zhe)
write("FallbackBold-Bold.ttf", "Fallback Bold", zhe, weight=700, style="Bold")
# The first family of the Linux fallback of cosmic-text, with a Greek letter that Hanken Grotesk
# also has. It is italic, so it is a nearer match than Hanken Grotesk for an italic text.
write("NotoSans-Italic.ttf", "Noto Sans", [("H", "H", 640), ("alpha", "\u03b1", 450)], style="Italic")
# A colour glyph has COLR layers in place of curves to stroke, so it gets no outline.
write(
    "ColorGlyph-Regular.ttf",
    "Color Glyph",
    [("H", "H", 640), ("dot", "\u25cf", 640)],
    colors={"dot": ("H", (1.0, 0.2, 0.2, 1.0))},
)
# A colour bitmap glyph that also has curves gets no outline under its bitmap.
write(
    "ColorBitmap-Regular.ttf",
    "Color Bitmap",
    [("H", "H", 640), ("dot", "\u25cf", 640)],
    bitmaps=["dot"],
)

"""Writes the small test fonts that have no cap height in their OS/2 table.

Run it with fontTools 4: python3 make-test-fonts.py
"""

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen


def box(width, height):
    pen = TTGlyphPen(None)
    pen.moveTo((50, 0))
    pen.lineTo((50, height))
    pen.lineTo((width - 50, height))
    pen.lineTo((width - 50, 0))
    pen.closePath()
    return pen.glyph()


def write(path, family, glyphs):
    """A font of `glyphs` (name, character, height) with an OS/2 table of version 1."""
    names = [".notdef"] + [name for name, _, _ in glyphs]
    builder = FontBuilder(1000, isTTF=True)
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
            "styleName": "Regular",
            "fullName": f"{family} Regular",
            "psName": family.replace(" ", "") + "-Regular",
        }
    )
    builder.setupOS2(version=1, sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200)
    builder.setupPost()
    builder.save(path)


write("NoCapHeight-Regular.ttf", "No Cap Height", [("A", "A", 650), ("o", "o", 450)])
write("CapFromH-Regular.ttf", "Cap From H", [("H", "H", 640), ("o", "o", 450)])

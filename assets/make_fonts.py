# Titres : Rokkitt (OFL) grasse et condensée. python make_fonts.py <Rokkitt.ttf> <sortie>
import sys
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

src, out = sys.argv[1:3]
f = instantiateVariableFont(TTFont(src), {"wght": 900})
s = subset.Subsetter(subset.Options(layout_features=[], name_IDs=["*"], notdef_outline=True))
s.populate(unicodes=[*range(0x20, 0x7F), *range(0xA0, 0x180), 0x2019, 0x2026])
s.subset(f)
X, TRACK = .60, .024 * f["head"].unitsPerEm
gs, new = f.getGlyphSet(), {}
for g in f.getGlyphOrder():
    rec, pen = DecomposingRecordingPen(gs), TTGlyphPen(None)
    gs[g].draw(rec)
    rec.replay(TransformPen(pen, (X, 0, 0, 1, 0, 0)))
    new[g] = pen.glyph()
for g, v in new.items():
    f["glyf"][g] = v
    v.recalcBounds(f["glyf"])
    f["hmtx"][g] = (round(f["hmtx"][g][0] * X + TRACK), getattr(v, "xMin", 0))
for t in ("fpgm", "prep", "cvt ", "gasp"):
    if t in f:
        del f[t]
for r in f["name"].names:
    if r.nameID in (1, 3, 4, 6, 16):
        r.string = "FrontierTitre" if r.nameID == 6 else "Frontier Titre"
f.save(out + "/titre.ttf")

import math

from PIL import Image, ImageDraw

S = 2048
TOP = (20, 24, 30)
BOTTOM = (7, 8, 11)
MINT = (91, 231, 169, 255)
AMBER = (255, 179, 92, 255)

img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
for y in range(S):
    t = y / (S - 1)
    c = tuple(int(a + (b - a) * t) for a, b in zip(TOP, BOTTOM))
    gd.line([(0, y), (S, y)], fill=c + (255,))

mask = Image.new("L", (S, S), 0)
ImageDraw.Draw(mask).rounded_rectangle([26, 26, S - 26, S - 26], radius=430, fill=255)
img.paste(grad, (0, 0), mask)

border = Image.new("RGBA", (S, S), (0, 0, 0, 0))
ImageDraw.Draw(border).rounded_rectangle(
    [30, 30, S - 30, S - 30], radius=426, outline=(44, 50, 60, 255), width=4
)
img.alpha_composite(border)

mark = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(mark)
cx, cy = S // 2, S // 2
r = int(S * 0.265)
w = int(S * 0.084)
box = [cx - r, cy - r, cx + r, cy + r]

# Main ring with a gap at the top.
d.arc(box, start=288, end=612, fill=MINT, width=w)


def pt(deg, radius):
    a = math.radians(deg)
    return (cx + radius * math.cos(a), cy + radius * math.sin(a))


for deg in (288, 252):
    x, y = pt(deg, r)
    rr = w // 2
    d.ellipse([x - rr, y - rr, x + rr, y + rr], fill=MINT)

# Soft inner arc.
r2 = int(r * 0.56)
w2 = int(w * 0.4)
d.arc(
    [cx - r2, cy - r2, cx + r2, cy + r2],
    start=118,
    end=238,
    fill=(91, 231, 169, 92),
    width=w2,
)

# Amber beacon in the gap.
x, y = pt(270, r)
dr = int(S * 0.026)
d.ellipse([x - dr, y - dr, x + dr, y + dr], fill=AMBER)

img.alpha_composite(mark)
img = img.resize((1024, 1024), Image.LANCZOS)
img.save("app-icon.png")
print("wrote app-icon.png")

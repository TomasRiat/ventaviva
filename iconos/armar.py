"""Dibuja los íconos: una V que baja y vuelve a subir, con un punto «en vivo». Hace falta Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw

AQUI, G = Path(__file__).parent, 1024
FONDO, BLANCO, CELESTE = "#0B1F3A", "#FFFFFF", "#3FB4E6"


def icono(t):
    im = Image.new("RGBA", (G, G), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((8, 8, G - 8, G - 8), radius=230, fill=FONDO)
    w = 150 if t <= 32 else 118  # en chico, trazo más grueso para que se lea
    puntos = [(222, 300), (462, 740), (690, 336)]
    d.line(puntos, fill=BLANCO, width=w, joint="curve")
    for x, y in puntos:
        d.ellipse((x - w / 2, y - w / 2, x + w / 2, y + w / 2), fill=BLANCO)
    r = 112 if t <= 32 else 92
    d.ellipse((796 - r, 236 - r, 796 + r, 236 + r), fill=CELESTE, outline=FONDO, width=0)
    return im.resize((t, t), Image.LANCZOS)


icono(512).save(AQUI / "icono.png")
icono(32).save(AQUI.parent / "web" / "icono-32.png")
ims = [icono(t) for t in (256, 128, 64, 48, 40, 32, 24, 20, 16)]
ims[0].save(AQUI / "icono.ico", sizes=[i.size for i in ims], append_images=ims[1:])

#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL.

The artwork mirrors the real dark pedological UI (brown-gold accent,
parcel grid map + parcel card). Illustrative demo data only.
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

BG = (18, 13, 7)
CARD = (38, 29, 16)
EDGE = (120, 88, 40)
TEXT = (243, 229, 200)
MUTED = (201, 177, 138)
GOLD = (232, 179, 75)

CORES = {
    "Latosol": (168, 84, 42),
    "Argisol": (201, 143, 78),
    "Neosol": (217, 192, 138),
    "Gleysol": (93, 107, 74),
    "Cambisol": (138, 90, 51),
    "Planosol": (125, 106, 58),
}

# name, soil type, texture, land use, area ha, row, col, pH, moisture
PARCELAS = [
    ("Alto Café", "Latosol", "clay", "coffee", 18.5, 0, 0, 5.6, 62),
    ("Terraço Norte", "Argisol", "sandy clay", "pasture", 12.0, 0, 1, 5.9, 48),
    ("Mata Ciliar", "Gleysol", "silty", "forest", 9.4, 0, 2, 5.2, 81),
    ("Baixada Leste", "Planosol", "loamy", "vegetables", 7.8, 0, 3, 6.1, 70),
    ("Chapada Central", "Latosol", "clay", "soy", 24.6, 1, 0, 5.8, 55),
    ("Encosta Sul", "Cambisol", "loamy", "pasture", 11.3, 1, 1, 5.4, 44),
    ("Areal", "Neosol", "sandy", "fallow", 6.2, 1, 2, 5.0, 28),
    ("Horta do Vale", "Argisol", "loamy", "vegetables", 4.9, 1, 3, 6.4, 73),
    ("Pomar Velho", "Latosol", "sandy clay", "coffee", 10.7, 2, 0, 5.7, 58),
    ("Brejo", "Gleysol", "clay", "forest", 13.9, 2, 1, 5.1, 88),
    ("Pedreira Alta", "Neosol", "sandy", "pasture", 8.6, 2, 2, 5.3, 33),
    ("Várzea", "Planosol", "silty", "soy", 15.2, 2, 3, 6.0, 76),
]


def fonte(tamanho, bold=False):
    return ImageFont.truetype(BOLD if bold else FONT, tamanho)


def desenhar(destacada=4, largura=1200, altura=760):
    img = Image.new("RGB", (largura, altura), BG)
    d = ImageDraw.Draw(img, "RGBA")
    # warm glow top-left, like the page background
    for raio in range(420, 0, -30):
        d.ellipse([-raio, -raio // 2, raio, raio // 2], fill=(90, 58, 20, 10))
    d.text((36, 28), "ARA 1027 · Soil Atlas", font=fonte(38, True), fill=TEXT)
    d.text((36, 78), "Pedological map · 127.0.0.1:10270 · local & private",
           font=fonte(17), fill=MUTED)
    # language pills EN PT ES
    x = largura - 250
    d.rounded_rectangle([x, 30, x + 214, 74], 22, fill=CARD, outline=EDGE)
    for i, rotulo in enumerate(["EN", "PT", "ES"]):
        px = x + 8 + i * 68
        if i == 0:
            d.rounded_rectangle([px, 36, px + 60, 68], 16, fill=GOLD)
            d.text((px + 16, 42), rotulo, font=fonte(17, True), fill=(36, 23, 3))
        else:
            d.text((px + 16, 42), rotulo, font=fonte(17, True), fill=MUTED)
    # stat cards
    stats = [("143.1", "TOTAL AREA (HA)"), ("12", "PARCELS"),
             ("6", "SOIL TYPES"), ("24.6", "LARGEST (HA)")]
    cw = (largura - 72 - 36) // 4
    for i, (valor, rotulo) in enumerate(stats):
        x = 36 + i * (cw + 12)
        d.rounded_rectangle([x, 112, x + cw, 196], 18, fill=CARD, outline=EDGE)
        d.text((x + 18, 124), valor, font=fonte(34, True), fill=(255, 217, 138))
        d.text((x + 18, 166), rotulo, font=fonte(13), fill=MUTED)
    # parcel map (hero)
    mapa_x, mapa_y, mapa_w = 36, 216, 760
    tile_w = (mapa_w - 27) // 4
    tile_h = 132
    for i, (nome, tipo, textura, uso, area, linha, coluna, _ph, _um) in enumerate(PARCELAS):
        x = mapa_x + coluna * (tile_w + 9)
        y = mapa_y + linha * (tile_h + 9)
        cor = CORES[tipo]
        d.rounded_rectangle([x, y, x + tile_w, y + tile_h], 16, fill=cor)
        if i == destacada:
            d.rounded_rectangle([x - 3, y - 3, x + tile_w + 3, y + tile_h + 3],
                                18, outline=(255, 217, 138), width=4)
        d.text((x + 13, y + 11), nome, font=fonte(16, True), fill=(255, 247, 230))
        d.text((x + 13, y + 38), f"{tipo} · {textura}", font=fonte(13), fill=(255, 247, 230))
        d.text((x + 13, y + 58), uso, font=fonte(13), fill=(255, 247, 230))
        d.text((x + 13, y + tile_h - 36), f"{area:.1f} ha",
               font=fonte(19, True), fill=(255, 247, 230))
    # parcel card (detail)
    nome, tipo, textura, uso, area, linha, coluna, ph, umidade = PARCELAS[destacada]
    px = mapa_x + mapa_w + 20
    pw = largura - px - 36
    d.rounded_rectangle([px, mapa_y, px + pw, mapa_y + 3 * tile_h + 18], 18,
                        fill=CARD, outline=EDGE)
    d.text((px + 20, mapa_y + 18), "Parcel card", font=fonte(15), fill=MUTED)
    d.text((px + 20, mapa_y + 44), nome, font=fonte(25, True), fill=(255, 217, 138))
    linhas = [("Soil type", tipo), ("Texture", textura), ("Land use", uso),
              ("Area", f"{area:.1f} ha"),
              ("Grid", f"row {linha + 1} · column {coluna + 1}")]
    y = mapa_y + 96
    for rotulo, valor in linhas:
        d.text((px + 20, y), rotulo, font=fonte(14), fill=MUTED)
        tw = d.textlength(valor, font=fonte(15, True))
        d.text((px + pw - 20 - tw, y), valor, font=fonte(15, True), fill=TEXT)
        y += 34
    for rotulo, frac, valor in [("pH", ph / 14, f"{ph:.1f}"),
                                ("Moisture", umidade / 100, f"{umidade}%")]:
        d.text((px + 20, y + 8), f"{rotulo} · {valor}", font=fonte(14), fill=MUTED)
        d.rounded_rectangle([px + 20, y + 34, px + pw - 20, y + 45], 6,
                            fill=(255, 255, 255, 28))
        d.rounded_rectangle([px + 20, y + 34, px + 20 + (pw - 40) * frac, y + 45],
                            6, fill=GOLD)
        y += 58
    # legend
    x = 36
    y = altura - 52
    d.text((x, y), "Legend", font=fonte(14, True), fill=TEXT)
    x += 76
    for tipo, cor in CORES.items():
        d.rounded_rectangle([x, y + 2, x + 16, y + 18], 4, fill=cor)
        d.text((x + 22, y), tipo, font=fonte(14), fill=MUTED)
        x += 34 + int(d.textlength(tipo, font=fonte(14))) + 22
    return img


def main():
    ASSETS.mkdir(parents=True, exist_ok=True)
    desenhar(destacada=4).save(ASSETS / "print.png")
    quadros = []
    for i in (0, 4, 9, 2, 11, 7):
        quadro = desenhar(destacada=i)
        quadros.append(quadro.resize((900, 570), Image.LANCZOS))
    quadros[0].save(ASSETS / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=800, loop=0)
    print("assets/print.png and assets/demo.gif written")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) — fileira de dominós
causa→efeito com as 5 regras reais da demo do ARA 623. Requer Pillow."""
import math
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 820, 460
PECAS = [
    ("SE temp>28\nE umid.<40", "ligar_\nventilador"),
    ("SE temp > 32", "ligar_ar_\ncondicionado"),
    ("SE chuva", "fechar_janela"),
    ("SE hora>=22\nOU hora<6", "modo_\nsilencioso"),
    ("SE movimento\nE hora>=22", "acender_\nluz"),
]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"
    for pasta in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        caminho = os.path.join(pasta, nome)
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def peca(causa, efeito, numero):
    img = Image.new("RGBA", (132, 216), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([3, 3, 129, 213], 16, fill=(242, 234, 216), outline=(23, 17, 38), width=4)
    d.text((12, 12), f"regra {numero}", font=fonte(13), fill=(138, 122, 92))
    d.multiline_text((12, 38), causa, font=fonte(14, True), fill=(36, 27, 58), spacing=4)
    d.line([(10, 108), (122, 108)], fill=(36, 27, 58), width=4)
    d.ellipse([60, 102, 72, 114], fill=(36, 27, 58))
    d.multiline_text((12, 128), efeito, font=fonte(14, True), fill=(122, 45, 107), spacing=4)
    for cx, cy in ((30, 190), (66, 190), (102, 190)):
        d.ellipse([cx - 6, cy - 6, cx + 6, cy + 6], fill=(36, 27, 58))
    return img


def cena(quadro):
    img = Image.new("RGB", (W, H), (32, 26, 46))
    d = ImageDraw.Draw(img)
    d.text((36, 24), "ARA 623 — Regras Se-Então", font=fonte(34, True), fill=(242, 234, 216))
    d.text((36, 68), "cada regra é um dominó: causa em cima, efeito embaixo · 6 disparos na demo",
           font=fonte(17), fill=(185, 174, 214))
    d.rounded_rectangle([24, 108, 796, 410], 18, fill=(55, 42, 82), outline=(23, 17, 38), width=4)
    base = 392
    for i, (causa, efeito) in enumerate(PECAS):
        tile = peca(causa, efeito, i + 1)
        # queda em cascata: a peça i começa a cair no quadro i*2
        progresso = min(1.0, max(0.0, (quadro - i * 2) / 2.0))
        angulo = -68 * progresso
        girada = tile.rotate(angulo, resample=Image.BICUBIC, expand=True,
                             center=(66, 213))
        x = 52 + i * 148
        # ancora a base da peça girada no ponto (x+66, base)
        # centro de rotação dentro da imagem expandida:
        cx = girada.width / 2 + (66 - tile.width / 2) * math.cos(math.radians(angulo))
        img.paste(girada, (int(x + 66 - cx), base - girada.height + int(213 * (1 - math.cos(math.radians(angulo))))),
                  girada)
        if i < len(PECAS) - 1:
            d.text((x + 132, 250), "→", font=fonte(28, True), fill=(232, 182, 76))
    d.line([(40, base + 2), (780, base + 2)], fill=(23, 17, 38), width=5)
    d.text((36, 424), "127.0.0.1:6230 · simulação local rotulada · nenhuma ação é executada de verdade",
           font=fonte(16), fill=(185, 174, 214))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=260, loop=0)
    print("assets/print.png e assets/demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()

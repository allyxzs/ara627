#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460): o espelho de moldura
dourada refletindo a página congelada da demo. O brilho varre o vidro
e a plaquinha troca a página refletida a cada quadro."""
import os

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
PAGINAS = [
    ("index.html", "Padaria do Bairro — início", "435 bytes · 21 palavras · 5 referências"),
    ("cardapio.html", "Padaria do Bairro — cardápio", "351 bytes · 21 palavras · 3 referências"),
    ("guia__horarios.html", "Padaria do Bairro — horários", "302 bytes · 20 palavras · 2 referências"),
]


def fonte(tamanho, negrito=False):
    nome = "DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf"
    caminho = "/usr/share/fonts/truetype/dejavu/" + nome
    if os.path.exists(caminho):
        return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def cena(indice=0, brilho_x=-200):
    im = Image.new("RGB", (W, H), (46, 33, 20))
    d = ImageDraw.Draw(im, "RGBA")
    for r in range(300, 0, -20):  # halo de luz na parede
        d.ellipse([W // 2 - r * 2, 190 - r, W // 2 + r * 2, 190 + r],
                  fill=(90, 70, 50, 14))
    d.text((W // 2, 34), "ARA 627 · Espelho de Sites", font=fonte(26, True),
           fill=(242, 212, 146), anchor="mm")
    # moldura dourada com ornamentos nos cantos
    d.rounded_rectangle([150, 58, W - 150, 348], 26, fill=(184, 134, 11),
                        outline=(107, 77, 14), width=4)
    d.rounded_rectangle([166, 74, W - 166, 332], 18, fill=(212, 175, 55))
    for cx, cy in [(150, 58), (W - 150, 58), (150, 348), (W - 150, 348)]:
        d.ellipse([cx - 17, cy - 17, cx + 17, cy + 17], fill=(232, 199, 102),
                  outline=(107, 77, 14), width=3)
    d.polygon([(W // 2, 40), (W // 2 + 12, 58), (W // 2, 76),
               (W // 2 - 12, 58)], fill=(232, 199, 102),
              outline=(107, 77, 14))
    # vidro com a página congelada
    d.rounded_rectangle([182, 90, W - 182, 316], 12, fill=(253, 248, 234))
    arquivo, titulo, detalhe = PAGINAS[indice]
    d.text((W // 2, 128), titulo, font=fonte(21, True), fill=(58, 44, 28),
           anchor="mm")
    d.text((W // 2, 156), arquivo, font=fonte(14), fill=(122, 92, 46),
           anchor="mm")
    linhas = ["Pão quente toda manhã, desde 1987.", "",
              "cardapio.html · guia/horarios.html",
              "https://exemplo.org/mapa (externo)", "#topo (âncora)"]
    for i, linha in enumerate(linhas):
        d.text((W // 2, 192 + i * 24), linha, font=fonte(15),
               fill=(74, 52, 24), anchor="mm")
    d.text((W // 2, 300), detalhe, font=fonte(13), fill=(122, 92, 46),
           anchor="mm")
    # varredura de brilho no vidro
    d.polygon([(brilho_x, 316), (brilho_x + 90, 90), (brilho_x + 150, 90),
               (brilho_x + 60, 316)], fill=(255, 255, 255, 70))
    # plaquinha de latão
    d.rounded_rectangle([140, 364, W - 140, 404], 6, fill=(201, 162, 39),
                        outline=(107, 77, 14), width=2)
    d.text((W // 2, 384),
           "3 páginas · 1.088 bytes · 5 links internos ok · 1 quebrado",
           font=fonte(13, True), fill=(46, 33, 20), anchor="mm")
    d.text((W // 2, 432), "cópias navegáveis, verificáveis por SHA-256",
           font=fonte(15), fill=(216, 196, 154), anchor="mm")
    return im.convert("RGB")


def main():
    raiz = os.path.join(os.path.dirname(__file__), "..", "assets")
    os.makedirs(raiz, exist_ok=True)
    cena(0, 430).save(os.path.join(raiz, "print.png"))
    quadros = [cena(i // 4, 120 + i * 48) for i in range(12)]
    quadros[0].save(os.path.join(raiz, "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("assets gerados: print.png e demo.gif (12 quadros)")


if __name__ == "__main__":
    main()

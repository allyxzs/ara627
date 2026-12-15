# ARA 627 — Espelho de Sites

![Demonstração do Espelho de Sites](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 627">

**Cópias navegáveis de páginas, congeladas no seu disco.**

O Espelho de Sites guarda um site (uma pasta, um arquivo ou uma URL que
você indicar) como um conjunto de páginas locais que **continuam
navegáveis**: os links internos são reescritos para os nomes locais do
espelho, os externos ficam como estão, e cada cópia entra num manifesto
com **SHA-256** — depois, `verificar` prova que o reflexo não mudou.

> **Rede, só quando você manda.** A única hora em que ele acessa a rede é
> no `espelhar --url http://…` com o endereço que você indicou. Demo,
> análise, espelho de pasta e verificação são 100% offline. Nada é
> enviado para nuvem alguma.

![Espelho de moldura dourada do ARA 627](assets/print.png)

## O que ele faz

- **Análise de HTML** sem parser externo: título, palavras do texto limpo
  (fora script/style) e todas as referências (`a`, `img`, `link`,
  `script`) classificadas: interna, externa, âncora, e-mail, `data:`.
- **Espelho navegável**: pastas são achatadas (`guia/horarios.html` vira
  `guia__horarios.html`), links relativos (`../`) resolvidos e reescritos,
  fragmentos (`#secao`) preservados.
- **Links quebrados à mostra**: interno que aponta para página fora do
  espelho é listado, nunca fingido.
- **Manifesto `manifesto.json`** com arquivo, origem, título, bytes e
  SHA-256 de cada cópia; `verificar` confere hash a hash.
- **SHA-256 próprio** (a stdlib do Rust não traz), conferido contra os
  vetores oficiais nos testes.

## Exemplos reais (demo offline, valores conferidos)

Site embutido da “Padaria do Bairro”, 3 páginas ligadas:

| Página | Título | Bytes | Palavras | Referências |
|---|---|---|---|---|
| `index.html` | Padaria do Bairro — início | 435 | 21 | 5 |
| `cardapio.html` | Padaria do Bairro — cardápio | 351 | 21 | 3 |
| `guia/horarios.html` | Padaria do Bairro — horários | 302 | 20 | 2 |

- Espelho: **3 páginas · 1.088 bytes · 1 imagem · 5 links internos ok ·
  1 quebrado** (`cardapio.html -> encomendas.html`, de propósito).
- Externo preservado: `https://exemplo.org/mapa`; âncora `#topo` e
  `mailto:` classificados à parte.
- Nomes locais: `index.html`, `cardapio.html`, `guia__horarios.html`.
- SHA-256 da página inicial: `5cf3595a0d29…` (completo na saída da demo).

![Gráfico de referências por página](assets/grafico.svg)

## Como rodar

Só Rust (stdlib, nenhuma crate externa). O lançador usa o binário de
release ou compila com o cargo do sistema.

```bash
./bin/ara627 demo                                        # reflexo de demonstração
./bin/ara627 analisar exemplo/index.html                 # inventário de uma página
./bin/ara627 espelhar --pasta exemplo --saida espelho    # espelha a pasta
./bin/ara627 verificar espelho                           # confere o manifesto
./bin/ara627 espelhar --arquivo pagina.html --saida espelho
./bin/ara627 espelhar --url http://exemplo.org/ --saida espelho   # só a URL indicada
./bin/ara627 grafico                                     # regrava assets/grafico.svg
./bin/ara627 serve                                       # http://127.0.0.1:6270
```

## Interface web

Em `http://127.0.0.1:6270` (só localhost) fica o **espelho de moldura
dourada**: a página congelada refletida no vidro (com a varredura de
brilho), plaquinha de latão com o inventário do espelho, botões-página
para trocar o reflexo e um campo para analisar HTML colado, sem sair da
máquina.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | espelho da demo (páginas, quebrados, externos) |
| `GET /api/pagina?nome=guia/horarios.html` | página da demo + HTML |
| `POST /api/analisar` `{"html":"…"}` | análise de HTML colado |

Respostas 200/400/404/405 conforme o caso.

## Testes

```bash
make test   # ou: cargo test
```

15 testes de integração, todos offline: vetores oficiais de SHA-256,
classificação e resolução de links, reescrita (fragmento, colisão de
nomes), valores da demo, manifesto/verificação, gráfico byte a byte e o
roteamento HTTP (200/400/404/405). O CI roda em ubuntu-24.04, espelha a
pasta `exemplo/`, verifica o reflexo e confere o `grafico.svg` byte a byte.

## Estrutura

```
bin/ara627               lançador
src/
  nucleo.rs              SHA-256, análise de HTML, reescrita, espelho, manifesto
  exemplo.rs             site da demo (3 páginas) e relatório
  grafico.rs             grafico.svg determinístico
  json.rs                JSON mínimo (escapar/ler/montar)
  web.rs                 servidor 127.0.0.1:6270 e o espelho dourado
  main.rs                CLI demo/analisar/espelhar/verificar/grafico/serve
exemplo/                 site de exemplo (index, cardapio, guia/horarios)
tests/integracao.rs      testes offline
tools/make_assets.py     gera print.png e demo.gif da demo real
assets/                  logo, demo.gif, print.png, grafico.svg
```

## Limitações honestas

- `--url` busca **uma** página `http://` (a stdlib do Rust não tem TLS);
  para https ou site inteiro, salve as páginas e use `--pasta`.
- Imagens e folhas de estilo referenciadas são inventariadas, não
  baixadas nem copiadas — o espelho é das páginas e dos links entre elas.
- HTML é lido como texto: páginas que só existem depois de JavaScript
  aparecem como o servidor as entregou.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

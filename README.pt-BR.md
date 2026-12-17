# ARA 1027 — Atlas de Solo

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demonstração do Atlas de Solo](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do Atlas de Solo" width="96">

**Cada parcela da sua terra, mapeada pelo solo que está embaixo dela.**

O ARA 1027 é um atlas pedológico local e privado escrito em Rust só com a
biblioteca padrão — zero crates externas, sem nuvem, sem CDN, sem
telemetria. Ele mapeia parcelas de solo (tipo de solo, textura, uso da
terra, área em hectares, posição na grade, pH e umidade), filtra e calcula
estatísticas, tudo na sua máquina em `127.0.0.1:10270`.

A interface é trilíngue: **inglês como padrão**, com Português e Español a
um toque (seletor EN/PT/ES visível, preferência salva em `localStorage`).

![Interface do Atlas de Solo](assets/print.png)

## O que ele faz

- **Mapa pedológico (herói):** parcelas como blocos clicáveis numa grade,
  coloridas por tipo de solo (Latossolo, Argissolo, Neossolo, Gleissolo,
  Cambissolo e Planossolo na demo), cada bloco mostrando tipo, textura,
  uso e área.
- **Ficha da parcela:** clique numa parcela para ver a ficha completa —
  tipo de solo, textura, uso, área, posição na grade e medidores de pH e
  umidade.
- **Filtros:** por tipo de solo, uso da terra e textura, aplicados pela API
  JSON local; o mapa mantém as posições na grade, então os vazios ficam
  honestos.
- **Estatísticas:** área total, número de parcelas, diversidade de tipos
  de solo, maior parcela, área por tipo de solo, área por uso, pH e
  umidade médios ponderados pela área.
- **Seus próprios dados:** passe um arquivo JSON de parcelas (campos em
  inglês ou português) para a CLI ou para a API. Um parser JSON próprio
  cuida disso — sem dependências.
- **Demo e gráfico determinísticos:** dados ilustrativos fixos datados de
  2026-12-17 e um gráfico SVG gerado pelo próprio agente.

## Demo (saída real)

```console
$ ./bin/ara1027 demo --lang pt
{"agent":"ara1027","name":"Soil Atlas","date":"2026-12-17","lang":"pt","illustrative":true,"note":"Dados ilustrativos e locais; não substitui levantamento pedológico oficial.","filters":{"soil_type":null,"land_use":null,"texture":null},"total":12,"area_total_ha":143.1,"parcels":[{"name":"Alto Café","soil_type":"Latosol","texture":"clay","land_use":"coffee","area_ha":18.5,"row":0,"col":0,"ph":5.6,"moisture":62}, …],"stats":{"area_by_type":[{"label":"Latosol","area_ha":53.8,"parcels":3}, …],"largest":{"name":"Chapada Central", … "area_ha":24.6, …},"diversity_types":6, …}}
```

Filtrando o exemplo incluído só para parcelas de Latossolo:

```console
$ ./bin/ara1027 atlas exemplo/parcelas.json --tipo Latosol
{…"filters":{"soil_type":"latosol",…},"total":3,"area_total_ha":53.8,…}
```

![Área por tipo de solo](assets/grafico.svg)

## Como rodar

Requer toolchain Rust (`cargo`); nada é baixado — não há crates externas.

```console
./bin/ara1027 serve          # interface web em http://127.0.0.1:10270
./bin/ara1027 demo           # demo offline determinística (JSON)
./bin/ara1027 demo --lang pt # nota/ajuda da demo em português (en|pt|es)
./bin/ara1027 atlas exemplo/parcelas.json
./bin/ara1027 atlas exemplo/parcelas.json --tipo Latosol --uso coffee
./bin/ara1027 grafico assets/grafico.svg
./bin/ara1027 --version
make check                   # testes + demo + exemplo + diff do gráfico
```

### Formato do arquivo de parcelas

`{"parcels":[…]}` (ou um array puro). Chaves em português também funcionam
(`nome`, `tipo`, `textura`, `uso`, `linha`, `coluna`, `umidade`):

```json
{"parcelas": [
  {"nome": "Alto Café", "tipo": "Latossolo", "textura": "argilosa",
   "uso": "café", "area_ha": 18.5, "linha": 0, "coluna": 0,
   "ph": 5.6, "umidade": 62}
]}
```

A validação é honesta: área maior que 0, pH entre 0 e 14, umidade entre 0
e 100, índices da grade ≥ 0 e nome/tipo/textura/uso não vazios.

## API (só local, `127.0.0.1:10270`)

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN padrão, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1027","porta":10270}` |
| `GET /api/demo` | Atlas de demonstração determinístico (JSON) |
| `POST /api/atlas` | Filtros `{"soil_type":"Latosol","land_use":"coffee","texture":"clay"}` sobre a demo, ou `{"parcels":[…],"filters":{…}}` com seus dados |

## Testes

```console
make test    # cargo test
make check   # testes + demo + atlas no exemplo + diff byte a byte do grafico.svg
```

A suíte cobre o núcleo (filtros, estatísticas, ficha da parcela,
validação), o parser JSON, os payloads da API, o gráfico determinístico, a
página trilíngue (dicionários EN/PT/ES com o mesmo conjunto de chaves,
seletor, `localStorage`, inglês padrão) e os três READMEs se linkando.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:10270`,
sem nuvem, sem CDN, sem telemetria e sem crate externa. Seus arquivos de
parcelas nunca saem da sua máquina.

## Limites honestos

- As parcelas incluídas são **dados ilustrativos e locais**, inventados
  para a demo. Este atlas **não substitui levantamento pedológico
  oficial** — confirme classes de solo, pH e umidade com amostragem de
  campo e profissional qualificado antes de decisões agronômicas.
- O mapa é uma grade de parcelas, não um SIG: sem coordenadas, projeções
  ou imagens de satélite.
- As classes de solo da demo seguem nomes no estilo brasileiro (Latossolo,
  Argissolo, …); outros sistemas de classificação são só rótulos que você
  pode digitar no seu arquivo.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).

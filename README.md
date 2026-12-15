# ARA 623 — Regras Se-Então

![Demonstração das Regras Se-Então](assets/demo.gif)

<img src="assets/logo.svg" width="96" align="left" alt="Logo do ARA 623">

**Se isto, então aquilo — escrito como você fala, caindo como dominó.**

O Regras Se-Então lê automações em português, uma por linha, e diz
exatamente quais disparam diante de um conjunto de fatos — ou simula uma
linha do tempo inteira de eventos, com **disparo na borda**
(falso→verdadeiro, para não repetir a ação enquanto a condição continua
verdadeira) e **cooldown** por regra. Ele também aponta regras
**duplicadas** e **conflitos** (mesma condição chamando a mesma ação com
argumentos diferentes). Rust puro, só biblioteca padrão, nenhuma crate.

```text
SE temperatura > 28 E umidade < 40 ENTÃO ligar_ventilador; avisar("ar seco e quente")
SE chuva == true ENTÃO fechar_janela; recolher_roupa
SE NÃO (hora >= 22 OU hora < 6) ENTÃO tocar_campainha
```

Operadores: `>`, `>=`, `<`, `<=`, `==`, `!=` sobre números, textos e
`true/false`; conectivos `E`, `OU`, `NÃO` e parênteses (precedência
`NÃO` > `E` > `OU`); fato booleano solto (`SE chuva ENTÃO …`); ações com
argumentos separadas por `;`. Fato desconhecido ou tipo incompatível vira
erro claro, com o nome do fato — nunca um disparo silencioso errado.

> **Simulação local rotulada.** As ações são apenas **registradas** —
> nenhum serviço, aparelho ou API externa é acionado, com ou sem
> credencial, nesta versão. Demo, testes e interface são 100% offline.

![Interface das Regras Se-Então](assets/print.png)

## A queda dos dominós (demo offline, valores conferidos)

Cinco regras da casa (ver [`exemplo/regras.txt`](exemplo/regras.txt)) diante
de seis eventos ao longo de 50 minutos simulados
([`exemplo/eventos.json`](exemplo/eventos.json)):

| Tempo | Dominó que cai | Por quê |
|---|---|---|
| t=10min | regra 1 → `ligar_ventilador; avisar("ar seco e quente")` | 29 °C e umidade 38 |
| t=20min | regra 2 → `ligar_ar_condicionado` | temperatura bate 33 °C |
| t=30min | regra 3 → `fechar_janela; recolher_roupa` | começou a chover |
| t=30min | regra 4 → `modo_silencioso` | relógio chega às 22h |
| t=30min | regra 5 → `acender_luz_corredor` | movimento às 22h |
| t=50min | regra 1 de novo | voltou a 29 °C com umidade 30 |

Placar: **5 regras · 6 eventos · 6 disparos** (regra 1 cai 2 vezes, as
outras 1 cada). Note que em t=20min a regra 1 continua verdadeira mas
**não** redispara — é o disparo na borda trabalhando.

![Gráfico de disparos por regra](assets/grafico.svg)

## Como rodar

Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara623 demo                                                # demonstração offline
./bin/ara623 validar --regras exemplo/regras.txt                 # sintaxe, duplicadas, conflitos
./bin/ara623 avaliar --regras exemplo/regras.txt --fatos exemplo/fatos.json
./bin/ara623 simular --regras exemplo/regras.txt --eventos exemplo/eventos.json --cooldown 15
./bin/ara623 grafico                                             # regenera assets/grafico.svg
./bin/ara623 serve                                               # http://127.0.0.1:6230
```

Com os fatos de [`exemplo/fatos.json`](exemplo/fatos.json) (30 °C, umidade
35, chuva, 23h, movimento) disparam as regras **1, 3, 4 e 5** — só o
ar-condicionado (regra 2, acima de 32 °C) fica de pé.

## Interface web

Em `http://127.0.0.1:6230` (só localhost) fica a mesa de dominós: cada
regra é uma peça em pé com a causa na metade de cima e o efeito na de
baixo. O botão **“Empurrar o primeiro dominó”** derruba as peças na ordem
dos disparos da demo, e o formulário ao lado avalia regras escritas por
você contra fatos que você digitar — tudo local.

## API JSON

| Rota | O que faz |
|---|---|
| `GET /api/health` | saúde do agente |
| `GET /api/demo` | regras, registros e total de disparos da demo |
| `POST /api/avaliar` | `{regras: "SE … ENTÃO …", fatos: {...}}` → disparos e avisos |

## Testes

```bash
make test    # 9 testes: demo, precedência, tipos, erros, avisos,
             # borda+cooldown, JSON, gráfico, servidor
make check   # testes + demo + gráfico byte a byte
```

## Privacidade

Local e privado: servidor só em `127.0.0.1`, sem CDN, sem fonte externa,
sem telemetria e sem nenhuma chamada de rede de saída.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.

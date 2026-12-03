#!/usr/bin/env python3
"""Mede, pela tela, quanto um programa leva para responder a uma tecla dentro do Rust-DOS.

Manda a tecla pelo servidor de depuração do emulador e fica tirando capturas: anota quando a tela mudou pela
primeira vez e quando parou de mudar, em tempo emulado (o relógio do emulador, que a 25 mil ciclos anda junto com
o de parede). A resolução é o intervalo entre capturas, uns 20 a 40 ms.

    medir.py NOME tecla [tecla ...] [--porta 8087] [--ciclos 25000] [--pausa 6] [--regiao x0,y0,x1,y1]

Cada tecla é um passo medido (por exemplo: down down up up). --regiao limita onde olhar (padrão: a tela menos a
barra de tarefas, onde o relógio muda sozinho). Grava NOME-<n>.png do fim de cada passo em D:\\tmp\\w95\\medidas.
"""
import json
import os
import struct
import sys
import time
import urllib.request
import zlib

args = sys.argv[1:]


def opt(nome, padrao):
    if nome in args:
        i = args.index(nome)
        valor = args[i + 1]
        del args[i:i + 2]
        return valor
    return padrao


PORTA = int(opt("--porta", "8087"))
CICLOS = int(opt("--ciclos", "25000"))
PAUSA = float(opt("--pausa", "6"))
REGIAO = opt("--regiao", "")
ESTAVEL = float(opt("--estavel", "1.5"))
NOME, TECLAS = args[0], args[1:]
API = "http://127.0.0.1:%d" % PORTA
SAIDA = "/mnt/d/tmp/w95/medidas"
os.makedirs(SAIDA, exist_ok=True)


def chama(caminho, corpo=None, bruto=False):
    dados = json.dumps(corpo).encode() if corpo is not None else None
    req = urllib.request.Request(API + caminho, data=dados, headers={"Content-Type": "application/json"} if dados else {})
    with urllib.request.urlopen(req, timeout=30) as r:
        conteudo = r.read()
        return (conteudo, r.headers) if bruto else json.loads(conteudo)


def emulado():
    return chama("/api/status")["activity"]["emulated_ns"] / 1e6


def captura():
    dados, cab = chama("/api/screenshot?format=raw", bruto=True)
    return dados, int(cab["x-width"]), int(cab["x-height"])


def recorte(dados, w, h):
    if REGIAO:
        x0, y0, x1, y1 = map(int, REGIAO.split(","))
    else:
        x0, y0, x1, y1 = 0, 0, w, h - 30
    return b"".join(dados[(y * w + x0) * 3:(y * w + x1) * 3] for y in range(y0, y1))


def png(caminho, dados, w, h):
    linhas = b"".join(b"\0" + dados[y * w * 3:(y + 1) * w * 3] for y in range(h))
    def bloco(tipo, b):
        return struct.pack(">I", len(b)) + tipo + b + struct.pack(">I", zlib.crc32(tipo + b))
    with open(caminho, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + bloco(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + bloco(b"IDAT", zlib.compress(linhas, 1)) + bloco(b"IEND", b""))


chama("/api/speed", {"cycles": str(CICLOS)})
time.sleep(3)
print("%s: %d ciclos por ms" % (NOME, chama("/api/status").get("cycles_per_ms", CICLOS)))
resultados = []
for n, tecla in enumerate(TECLAS, 1):
    antes = recorte(*captura())
    partes = tecla.split("+")
    t0 = emulado()
    chama("/api/input/key?wait=false", {"key": partes[-1], "mods": partes[:-1]})
    primeira = ultima = None
    atual, mudancas, capturas = antes, 0, 0
    while True:
        dados, w, h = captura()
        agora = emulado()
        capturas += 1
        r = recorte(dados, w, h)
        if r != atual:
            atual = r
            mudancas += 1
            ultima = agora
            if primeira is None:
                primeira = agora
        if (ultima is not None and agora - ultima > ESTAVEL * 1000) or agora - t0 > 30000:
            break
    png("%s/%s-%d.png" % (SAIDA, NOME, n), dados, w, h)
    if primeira is None:
        print("  %d %-6s nada mudou em 30 s" % (n, tecla))
    else:
        passo = (agora - t0) / capturas
        print("  %d %-6s primeira mudança %5.0f ms, última %5.0f ms (%d mudanças vistas, uma captura a cada %.0f ms)" % (n, tecla, primeira - t0, ultima - t0, mudancas, passo))
        resultados.append((primeira - t0, ultima - t0))
    time.sleep(PAUSA)
if resultados:
    m = lambda i: sorted(r[i] for r in resultados)[len(resultados) // 2]
    print("  mediana: primeira mudança %.0f ms, pronto em %.0f ms (%d passos)" % (m(0), m(1), len(resultados)))
